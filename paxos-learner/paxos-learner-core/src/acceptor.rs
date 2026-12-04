use crate::{Ballot, Reply, Value};

#[derive(Clone, Debug, Default)]
pub struct Acceptor {
    pub promised: Option<Ballot>,
    pub accepted: Option<(Ballot, Value)>,
}

impl Acceptor {
    pub fn new() -> Self {
        Self::default()
    }

    /// handle the prepare logic from proposer。
    pub fn on_prepare(&mut self, b: Ballot) -> Reply {
        todo!("implement the prepare logic for Acceptor")
    }

    /// handle the accept logic from proposer。
    // 1. implement the accept logic for Acceptor
    // 2. check the invariant: the accepted ballot should not be greater than the promised ballot.
    pub fn on_accept(&mut self, b: Ballot, v: Value) -> Reply {
        todo!("implement the accept logic for Acceptor")
    }

    /// check the invariant: the accepted ballot should not be greater than the promised ballot.
    fn check_invariant(&self) {
        todo!("implement the invariant check for Acceptor")
    }
}

