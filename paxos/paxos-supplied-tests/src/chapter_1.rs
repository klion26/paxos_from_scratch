#[cfg(test)]
mod tests {
    use crate::core::{Ballot, Reply};
    use crate::core::Acceptor;
    use crate::v;

    fn b(round: u64) -> Ballot {
        Ballot { round, id: 1 }
    }

    // basic state machine transfer logic test from the lesson
    #[test]
    fn basic_logic_for_request() {
        let mut a = Acceptor::new();
        assert_eq!(a.on_prepare(b(2)), Reply::Promise { b: b(2), accepted: None });
        assert_eq!(a.on_prepare(b(4)), Reply::Promise { b: b(4), accepted: None });
        assert_eq!(a.on_accept(b(2), v("X")), Reply::Nack { b: b(2), promised: b(4) });
        assert_eq!(a.on_accept(b(4), v("Y")), Reply::Accepted { b: b(4) });
        assert_eq!(a.on_prepare(b(4)), Reply::Nack { b: b(4), promised: b(4) });
        assert_eq!(
            a.on_prepare(b(7)),
            Reply::Promise { b: b(7), accepted: Some((b(4), v("Y"))) }
        );
        assert_eq!(a.promised, Some(b(7)));
        assert_eq!(a.accepted, Some((b(4), v("Y"))));
    }

    #[test]
    fn accept_compares_with_promised_not_accepted() {
        let mut a = Acceptor { promised: Some(b(6)), accepted: Some((b(4), v("X"))) };
        assert_eq!(a.on_accept(b(5), v("Z")), Reply::Nack { b: b(5), promised: b(6) });
        assert_eq!(a.accepted, Some((b(4), v("X"))), "rejected accept should not change accepted value");
    }

    #[test]
    fn accept_raises_promised() {
        let mut a = Acceptor { promised: Some(b(6)), accepted: None };
        assert_eq!(a.on_accept(b(8), v("Z")), Reply::Accepted { b: b(8) });
        assert_eq!(a.promised, Some(b(8)));
    }

    #[test]
    fn fresh_acceptor_accepts() {
        let mut a = Acceptor::new();
        assert_eq!(a.on_accept(b(1), v("X")), Reply::Accepted { b: b(1) });
        assert_eq!(a.promised, Some(b(1)));
    }

    #[test]
    fn duplicate_accept_is_idempotent() {
        let mut a = Acceptor::new();
        a.on_prepare(b(3));
        assert_eq!(a.on_accept(b(3), v("X")), Reply::Accepted { b: b(3) });
        assert_eq!(a.on_accept(b(3), v("X")), Reply::Accepted { b: b(3) });
        assert_eq!(a.accepted, Some((b(3), v("X"))));
    }
}
