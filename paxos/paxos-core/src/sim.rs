//! Simulate network
//!
//! network = a collection of message, move a step randomly
//! - pick any message(may mis-order, resend, pack-lost, etc)
//! - mock proposer timeout by requesting with the same `round`
//! Will get the deterministic steps with a given seed, so we can reproduce it if there are some error

use std::collections::{HashMap, HashSet};

use crate::acceptor::Acceptor;
use crate::learner::Learner;
use crate::proposer::{Phase, Proposer};
use crate::{Ballot, Msg, Reply, Value};

/// Use xorshift64 so we don't need to import any dependency
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// [0, n)
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub fn chance(&mut self, pct: u64) -> bool {
        self.next() % 100 < pct
    }
}

#[derive(Clone, Debug)]
pub enum Envelope {
    ToAcceptor { from: usize, to: usize, msg: Msg },
    ToProposer { from: usize, to: usize, reply: Reply },
    ToLearner { from: usize, to: usize, b: Ballot, v: Value },
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pacing {
    Contend,
    Leader { misjudge_pct: usize },
}

pub struct Checker {
    pub n: usize,
    pub votes: HashMap<Ballot, (Value, HashSet<usize>)>,
    pub chosen: HashSet<Value>,
}

impl Checker {
    pub fn new(n: usize) -> Self {
        Self { n, votes: HashMap::new(), chosen: HashSet::new() }
    }

    pub fn on_accepted(&mut self, acc: usize, b: Ballot, v: &Value) {
        if !self.votes.contains_key(&b) {
            self.votes.insert(b, (v.clone(), HashSet::new()));
        }

        if let Some((recorded_v, acks))= self.votes.get_mut(&b) {
            if !acks.contains(&acc) {
                if v != recorded_v {
                    panic!("Received different value from {acc} for {b:?}");
                }

                acks.insert(acc);
            }

            if acks.len() >= self.n / 2 + 1 {
                self.chosen.insert(v.clone());
            }
        }
    }

    pub fn is_safe(&self) -> bool {
        self.chosen.len() <= 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Durability {
    FsyncBeforeReply,
    ReplyBeforeFsync,
}

pub struct Sim {
    pub rng: Rng,
    pub accs: Vec<Acceptor>,
    pub disks: Vec<Acceptor>,
    pub dirty: Vec<bool>,
    pub durability: Durability,
    pub crashes: usize,
    pub props: Vec<Proposer>,
    pub learners: Vec<Learner>,
    pub pacing: Pacing,
    pub leader: usize,
    pub net: Vec<Envelope>,
    pub checker: Checker,
}

impl Sim {
    pub fn new(seed: u64, n_acc: usize, n_prop: usize) -> Self {
        Self::with_durability(seed, n_acc, n_prop, Durability::FsyncBeforeReply)
    }

    pub fn with_durability(seed: u64, n_acc: usize, n_prop: usize, durability: Durability) -> Self {
        let props = (0..n_prop)
            .map(|i| Proposer::new(i as u64 + 1, n_acc, format!("v{i}")))
            .collect();
        Self {
            rng: Rng::new(seed),
            accs: vec![Acceptor::new(); n_acc],
            disks: vec![Acceptor::new(); n_acc],
            dirty: vec![false; n_acc],
            durability,
            crashes: 0,
            props,
            learners: vec![Learner::new(n_acc); 2],
            pacing: Pacing::Contend,
            leader: 0,
            net: Vec::new(),
            checker: Checker::new(n_acc),
        }
    }

    fn broadcast(&mut self, from: usize, msg: Msg) {
        for to in 0..self.accs.len() {
            self.net.push(Envelope::ToAcceptor { from, to, msg: msg.clone() });
        }
    }

    pub fn deliver(&mut self, env: Envelope) {
        match env {
            Envelope::ToAcceptor { from, to, msg } => {
                let reply = match msg {
                    Msg::Prepare { b } => self.accs[to].on_prepare(b),
                    Msg::Accept { b, v } => {
                        let r = self.accs[to].on_accept(b, v.clone());
                        if matches!(r, Reply::Accepted { .. }) {
                            self.checker.on_accepted(to, b, &v);
                            for l in 0..self.learners.len() {
                                self.net.push(Envelope::ToLearner { from: to, to: l, b, v: v.clone() });
                            }
                        }
                        r
                    }
                };
                self.persist(to);
                self.net.push(Envelope::ToProposer { from: to, to: from, reply });
            }
            Envelope::ToProposer { from, to, reply } => {
                if let Some(msg) = self.props[to].on_reply(from, reply) {
                    self.broadcast(to, msg);
                }
            }
            Envelope::ToLearner { from, to, b, v } => {
                self.learners[to].on_accepted(from, b, v);
            }
        }
    }

    fn pick_timeout(&mut self) -> Option<usize> {
        match self.pacing {
            Pacing::Contend => Some(self.rng.below(self.props.len())),
            Pacing::Leader { misjudge_pct} => {
                if self.rng.below(100) < misjudge_pct {
                    // now 0 always be the leader, so the use this to simple the logic
                    // in production, we need to change this logic
                    Some(self.rng.below(self.props.len() - 1) + 1usize)
                } else {
                    // if !matches!(self.props[self.leader].phase, Phase::Idle) && self.rng.chance(80) {
                    if matches!(self.props[self.leader].phase, Phase::Accepting {..}) {
                        None
                    }else {
                        Some(self.leader)
                    }
                }
            }
        }
    }

    fn persist(&mut self, i: usize) {
        match self.durability {
            Durability::FsyncBeforeReply => {
                let acceptor = self.accs[i].clone();
                self.disks[i] = acceptor;
            }
            Durability::ReplyBeforeFsync => {
                self.dirty[i] = true;
            }
        }
    }


    pub fn crash_restart(&mut self, i: usize) {
        self.crashes += 1;
        self.accs[i] = self.disks[i].clone();
        self.dirty[i] = false;
    }

    fn wipe_disk(&mut self, i: usize) {
        self.crashes += 1;
        // wipe out disk content
        self.disks[i] = Acceptor::new();
        // restart the memory to refresh
        self.accs[i] = Acceptor::new();
    }

    pub fn flush(&mut self, i: usize) {
        if self.dirty[i] {
            self.disks[i] = self.accs[i].clone();
            self.dirty[i] = false;
        }
    }

    pub fn step(&mut self) {
        let roll = self.rng.below(100);
        if roll < 15 || self.net.is_empty() {
            // timeout, pick a proposer is not in `chosen` state
            if let Some(i) = self.pick_timeout() {
                if !matches!(self.props[i].phase, Phase::Chosen(_)) {
                    let msg = self.props[i].start_round();
                    self.broadcast(i, msg);
                }
            }
        } else if roll < 25 {
            // packet loss
            let k = self.rng.below(self.net.len());
            self.net.swap_remove(k);
        } else if roll < 28 {
            // acceptor crash and restart
            let i = self.rng.below(self.accs.len());
            self.crash_restart(i);
        } else if roll < 38 {
            // lazy fsync(only take effect in FsReplyBeforeFsync mode
            let i = self.rng.below(self.accs.len());
            self.flush(i);
        // } else if roll < 48 {
        //     acceptor restarted with empty disk
        // let i = self.rng.below(self.accs.len());
        // self.wipe_disk(i);
        // self.crash_restart(i);
        } else {
            // mis-order and resend
            let k = self.rng.below(self.net.len());
            let env = if self.rng.chance(20) {
                self.net[k].clone()
            } else {
                self.net.swap_remove(k)
            };
            self.deliver(env);
        }
    }

    pub fn run(&mut self, steps: usize) -> bool {
        for _ in 0..steps {
            self.step();
            assert!(self.checker.is_safe(), "safety violated: chosen = {:?}", self.checker.chosen);
            for l in &self.learners {
                if let Some(v) = &l.learned {
                    assert!(self.checker.chosen.contains(v), "learner learned a value which has not been chosen {v:?}");
                }
            }
        }
        !self.checker.chosen.is_empty()
    }
}
