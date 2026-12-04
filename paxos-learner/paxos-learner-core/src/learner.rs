use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub struct Learner {
    pub n: usize,
    pub votes: HashMap<Ballot, (Value, HashSet<usize>)>,
    pub learned: Option<Value>,
}

impl Learner {
    pub fn new(n: usize) -> Self {
        Self { n, votes: HashMap::new(), learned: None }
    }

    /// Handle the Accepted(b, v) message from the `from`-th Acceptor.
    /// When a ballot reaches majority for the first time, record learned and return Some(v); otherwise return None.
    /// After learned, if another ballot reaches majority (must be the same value), do not return again.
    pub fn on_accepted(&mut self, from: usize, b: Ballot, v: Value) -> Option<Value> {
        todo!()
    }
}
