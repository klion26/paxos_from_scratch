use std::collections::{HashMap, HashSet};

use crate::{Ballot, Msg, Reply, Value};
use crate::proposer::Phase::Idle;

pub fn choose_value<'a>(
    accepted: impl IntoIterator<Item = &'a Option<(Ballot, Value)>>,
    my_value: &Value,
) -> Value {
    accepted.into_iter()
        .flatten()
        .max_by_key(|(b, _)| *b)
        .map_or(my_value.clone(), |(_, v)|  v.clone())
}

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
    pub acceptor_count: usize,
    pub my_value: Value,
    pub max_round_seen: u64,
    pub phase: Phase,
}

impl Proposer {
    pub fn new(id: u64, n: usize, my_value: impl Into<Value>) -> Self {
        Self { id, acceptor_count: n, my_value: my_value.into(), max_round_seen: 0, phase: Phase::Idle }
    }

    pub fn majority(&self) -> usize {
        self.acceptor_count / 2 + 1
    }

    pub fn start_round(&mut self) -> Msg {
        let b = Ballot { round: self.max_round_seen + 1, id: self.id };
        self.max_round_seen = b.round;
        self.phase = Phase::Preparing { b, promises: HashMap::new() };
        Msg::Prepare { b }
    }

    pub fn on_reply(&mut self, from: usize, reply: Reply) -> Option<Msg> {
        let majority = self.majority();
        match (&mut self.phase, reply) {
            (Phase::Preparing {b, promises}, Reply::Promise {b: received_b, accepted}) => {
                if received_b!= *b {
                    return None;
                }
                promises.insert(from, accepted);

                // enough Promise, go to accept
                if promises.len() >= majority {
                    let bolt = b.clone();
                    let v = choose_value(promises.values(), &self.my_value);
                    self.phase = Phase::Accepting {b: bolt, v: v.clone(), acks: HashSet::new() };
                    Some(Msg::Accept { b: bolt, v })
                } else {
                    // not enough, promise, just log this
                    None
                }
            },
            (Phase::Accepting {b, v, acks}, Reply::Accepted {b: accepted}) => {
                if accepted != *b {
                    None
                } else {
                    acks.insert(from);
                    if acks.len() >= majority {
                        self.phase = Phase::Chosen(v.clone());
                    }
                    None
                }
            }
            (Phase::Preparing {b, ..}
                | Phase::Accepting {b, ..}, Reply::Nack { b: denied_b, promised}) => {
                self.max_round_seen = std::cmp::max(self.max_round_seen, promised.round);
                if *b == denied_b {
                    self.phase = Idle;
                }
                None
            }
            _ => None
        }
    }
}

