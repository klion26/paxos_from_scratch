use std::collections::{HashMap, HashSet};

use crate::{Ballot, Msg, Reply, Value};
use crate::proposer::Phase::Idle;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Preparing { b: Ballot, promises: HashMap<usize, Option<(Ballot, Value)>> },
    Accepting { b: Ballot, v: Value, acks: HashSet<usize> },
    Chosen(Value),
}

#[derive(Clone, Debug)]
pub struct Proposer {
    pub id: u64,
    pub n: usize,
    pub my_value: Value,
    pub max_round_seen: u64,
    pub phase: Phase,
}

pub fn choose_value<'a>(
    accepted: impl IntoIterator<Item = &'a Option<(Ballot, Value)>>,
    my_value: &Value,
) -> Value {
    todo!()
}

impl Proposer {
    pub fn new(id: u64, n: usize, my_value: impl Into<Value>) -> Self {
        Self { id, n, my_value: my_value.into(), max_round_seen: 0, phase: Phase::Idle }
    }

    pub fn majority(&self) -> usize {
        self.n / 2 + 1
    }

    // start a new round: choose a ballot number greater than any seen, enter phase 1, return Prepare to broadcast.
    pub fn start_round(&mut self) -> Msg {
        let b = Ballot { round: self.max_round_seen + 1, id: self.id };
        self.max_round_seen = b.round;
        self.phase = Phase::Preparing { b, promises: HashMap::new() };
        Msg::Prepare { b }
    }

    // handle the reply from the `from`-th Acceptor.
    // return Some(msg) to broadcast msg (Accept after majority promises).
    //
    // - Promise: only accept current round; after majority → choose value by `choose_value` → enter Accepting, return Accept
    // - Accepted: only accept current round; after majority → enter Chosen
    // - Nack: raise max_round_seen by promised; if current round rejected → back to Idle
    // - others (late reply of old round, phase mismatch, duplicate reply): ignore, return None
    pub fn on_reply(&mut self, from: usize, reply: Reply) -> Option<Msg> {
        todo!()
    }
}