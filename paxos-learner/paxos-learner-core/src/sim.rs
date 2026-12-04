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
    
    /// Return `ture` with chane `pct`, otherwise `false` 
    pub fn chance(&mut self, pct: u64) -> bool {
        self.next() % 100 < pct
    }
}

#[derive(Clone, Debug)]
pub enum Envelope {
    ToAcceptor { from: usize, to: usize, msg: Msg },
    ToProposer { from: usize, to: usize, reply: Reply },

    // Chapter 5 learner
    // ToLearner { from: usize, to: usize, b: Ballot, v: Value },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pacing {
    /// All proposers will prepare/accept individually.
    Contend,
    
    /// Chapter 6
    /// Proposer leader, timeout will pick leader to retry, with `misjudge_pct%` percent pick the no-leader
    /// Leader { misjudge_pct: usize },
}

/// Safety checker: it has the God's eye view.
///
pub struct Checker {
    pub n: usize,
    /// All the votes include the acceptors which accept it.
    pub votes: HashMap<Ballot, (Value, HashSet<usize>)>,
    /// All the `chosen` (at most once if there is no bug)
    pub chosen: HashSet<Value>,
}

impl Checker {
    pub fn new(n: usize) -> Self {
        Self { n, votes: HashMap::new(), chosen: HashSet::new() }
    }

    /// The `acc`-th acceptor accepted `(b, v)` now
    /// Need to do
    /// - update `votes`, the same acceptor with the same (b, v), record it only once
    /// - if there are two different values for the same ballot, panic
    /// - update `chosen` if there are enough votes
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
        todo!("ch3: whether it is safe according to the number of chosen.")
    }
}

/// Chapter 4 persist to disk
/// #[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// pub enum Durability {
///    FsyncBeforeReply,
///    ReplyBeforeFsync,
///}

pub struct Sim {
    pub rng: Rng,
    pub accs: Vec<Acceptor>,

    /// Chapter 4 Persist
    // Record whether the acceptor has been persisted to disk
    // reset to accs[i] = disks[i].clone after restart
    // pub disks: Vec<Acceptor>,
    // Flag for whether this acceptor is dirty(reply before persist)
    // pub dirty: Vec<bool>,
    // pub durability: Durability,
    // pub crashes: usize,

    pub props: Vec<Proposer>,

    /// Chapter 5: learner
    // pub learners: Vec<Learner>,

    /// Chapter 6,  proposer leader
    /// the leader(always be 0 for simplicity), no-leader will prepare with chance `misjudge_pct`
    // pub pacing: Pacing,
    // pub leader: usize,

    pub net: Vec<Envelope>,
    pub checker: Checker,
}

impl Sim {
    /// n_acc 个 Acceptor，n_prop 个 Proposer，第 i 个 Proposer 想提 "v{i}"。
    pub fn new(seed: u64, n_acc: usize, n_prop: usize) -> Self {

        Self::with_durability(
            seed,
            n_acc,
            n_prop

            // Chapter 4
            // ,Durability::FsyncBeforeReply
        )
    }

    pub fn with_durability(
        seed: u64,
        n_acc: usize,
        n_prop: usize

        // Chapter 4
        // ,durability: Durability
    ) -> Self {
        let props = (0..n_prop)
            .map(|i| Proposer::new(i as u64 + 1, n_acc, format!("v{i}")))
            .collect();
        Self {
            rng: Rng::new(seed),
            accs: vec![Acceptor::new(); n_acc],

            // Chapter 4
            // disks: vec![Acceptor::new(); n_acc],
            // dirty: vec![false; n_acc],
            // durability,
            // crashes: 0,

            props,

            // Chapter 5
            // pacing: Pacing::Contend,
            // leader: 0,

            // Chapter 6
            // learners: vec![Learner::new(n_acc); 2],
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

                            // Chapter 5
                            // for l in 0..self.learners.len() {
                            //     self.net.push(Envelope::ToLearner { from: to, to: l, b, v: v.clone() });
                            // }
                        }
                        r
                    }
                };

                // Chapter 4
                // self.persist(to);

                self.net.push(Envelope::ToProposer { from: to, to: from, reply });
            }
            Envelope::ToProposer { from, to, reply } => {
                if let Some(msg) = self.props[to].on_reply(from, reply) {
                    self.broadcast(to, msg);
                }
            }

            // Chapter 5 learner
            // Envelope::ToLearner { from, to, b, v } => {
            //     self.learners[to].on_accepted(from, b, v);
            // }
        }
    }

    /// Timeout: will chose another propser according to pacing, `None` indicate that none one needs to move.
    /// - Content: pick a random propser
    /// // chapter 6
    /// - Leader：will chose leader normally, but misjudge_pct% percent to chose a no-leader propser
    /// Attention: Please keep the steps deterministic within a single seed (usage of `Rng`)
    fn pick_timeout(&mut self) -> Option<usize> {
         match self.pacing {
             Pacing::Contend => todo!("ch3"),
             // Chapter 6
        //     Pacing::Leader { misjudge_pct} => {
        //      todo!("ch6")
        //     }
        }
    }

    // Chapter 4
    // The i-th acceptor will reply after this function returned
    // - FsyncBeforeReply: need to persist to disk in current function
    // - ReplayBeforeFsync: mark `dirty` and return
    // fn persist(&mut self, i: usize) {
    //     todo!("ch4")
    // }

    // Chapter 4
    // The i-th acceptor restarted and recover the state from `disk`
    // please make sure to clear the `dirty` and
    // pub fn crash_restart(&mut self, i: usize) {
    //   todo!("ch4")
    // }

    //Chapter 4
    // Wipe out the disk data and restart
    // fn wipe_disk(&mut self, i: usize) {
    //    todo!("ch4")
    //}

    // Chapter 4
    // In ReplyBeforeFsync mode, batch flush after reply
    // pub fn flush(&mut self, i: usize) {
    //     todo!("ch4")
    // }

    /// Make a random step
    pub fn step(&mut self) {
        let roll = self.rng.below(100);
        if roll < 15 || self.net.is_empty() {
            // timeout, chose the next proposer
            if let Some(i) = self.pick_timeout() {
                if !matches!(self.props[i].phase, Phase::Chosen(_)) {
                    let msg = self.props[i].start_round();
                    self.broadcast(i, msg);
                }
            }
        } else if roll < 25 {
            // package lost
            let k = self.rng.below(self.net.len());
            self.net.swap_remove(k);

        // Chapter 4
        // } else if roll < 28 {
        //     // acceptor restart after crash
        //     let i = self.rng.below(self.accs.len());
        //     self.crash_restart(i);
        // } else if roll < 38 {
        //     // lazy fsync, only take effect in ReplyBeforeFsync mode.
        //     let i = self.rng.below(self.accs.len());
        //     self.flush(i);
        // } else if roll < 48 {
        //     // accept restart with an empty disk
        //   let i = self.rng.below(self.accs.len());
        //   self.wipe_disk(i);
        //   self.crash_restart(i);

        } else {
            // 20% resend the same message
            let k = self.rng.below(self.net.len());
            let env = if self.rng.chance(20) {
                self.net[k].clone()
            } else {
                self.net.swap_remove(k)
            };
            self.deliver(env);
        }
    }

    /// Move `steps`, return true if there is a `chosen`, otherwise false
    pub fn run(&mut self, steps: usize) -> bool {
        for _ in 0..steps {
            self.step();
            assert!(self.checker.is_safe(), "safety violated: chosen = {:?}", self.checker.chosen);

            // Chapter 5
            // for l in &self.learners {
            //     if let Some(v) = &l.learned {
            //         assert!(self.checker.chosen.contains(v), "learner learned a value that is not a chosen {v:?}");
            //     }
            // }
        }
        !self.checker.chosen.is_empty()
    }
}
