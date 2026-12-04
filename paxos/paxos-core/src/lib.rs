
pub mod acceptor;
pub mod learner;
pub mod proposer;
pub mod sim;

// chapter 1
pub use acceptor::Acceptor;

// chapter 2
pub use proposer::Proposer;

/// The <round, id> collection for proposer, `Ord` will compare `round` then `id`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ballot {
    pub round: u64,
    pub id: u64,
}

/// Value used to propose
pub type Value = String;

/// The replay message which Acceptor send to Proposer
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Accept `prepare(b), would never accept any future prepare which `round` < b
    /// Send back the round `b` and the accepted value `Option<(Ballot, Value)>`
    Promise { b: Ballot, accepted: Option<(Ballot, Value)> },
    /// Accept `propose(b, v)`
    Accepted { b: Ballot },
    /// Rejct the `prepare/propose`, the reply message contains the request round `b` and `promised`
    Nack { b: Ballot, promised: Ballot },
}

/// The request message Proposer send to Acceptor
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// Request a `prepar
    Prepare { b: Ballot },
    Accept { b: Ballot, v: Value },
}
