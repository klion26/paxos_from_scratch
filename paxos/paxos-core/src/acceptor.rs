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

    pub fn on_prepare(&mut self, b: Ballot) -> Reply {
        let ret =  match self.promised {
            Some(ballot) => {
                if ballot >= b {
                    Reply::Nack { b, promised: ballot }
                } else {
                    self.promised = Some(b);
                    Reply::Promise { b, accepted: self.accepted.clone() }
                }
            },
            None => {
                self.promised = Some(b);
                Reply::Promise { b, accepted: None }
            }
        };

        self.check_invariant();

        ret
    }

    pub fn on_accept(&mut self, b: Ballot, v: Value) -> Reply {
        if let Some(ballot) = self.promised &&
            ballot > b {
            return Reply::Nack { b, promised: self.promised.unwrap() };
        }

        self.promised = Some(b);
        self.accepted = Some((b, v));

        self.check_invariant();

        Reply::Accepted {b}
    }

    fn check_invariant(&self) {
        debug_assert!(
            self.accepted.as_ref().map_or(true, |(b, _)| Some(*b) <= self.promised),
            "invariant broken: {self:?}"
        );
    }
}

