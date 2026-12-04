// Chapter 1: enable the acceptor module
// pub mod acceptor;
// pub use acceptor::Acceptor;

// Chapter 2: enable the proposer module
// pub use proposer::Proposer;
// pub mod proposer;

// Chapter 3: enable the sim module
// pub mod sim;

// Chapter 5: enable the learner module
// pub mod learner;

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
    /// Accept `accept(b, v)`
    Accepted { b: Ballot },
    /// Reject the `prepare/accept`, the reply message contains the request round `b` and `promised`
    Nack { b: Ballot, promised: Ballot },
}

/// The request message Proposer send to Acceptor
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// Request a `prepare` with the specified `Ballot`
    Prepare { b: Ballot },
    /// Request a `accept` with the specified `Ballot` and `Value`
    Accept { b: Ballot, v: Value },
}
