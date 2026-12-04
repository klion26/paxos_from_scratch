#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use crate::core::{Acceptor, Msg, Reply};
    use crate::core::proposer::{choose_value, Proposer, Phase};
    use crate::{bl, v};

    fn deliver(accs: &mut [Acceptor], i: usize, msg: &Msg) -> Reply {
        match msg.clone() {
            Msg::Prepare { b } => accs[i].on_prepare(b),
            Msg::Accept { b, v } => accs[i].on_accept(b, v),
        }
    }

    #[test]
    fn choose_value_all_none_uses_mine() {
        assert_eq!(choose_value(&[None, None], &v("W")), v("W"));
    }

    #[test]
    fn choose_value_picks_highest_ballot() {
        let r = [Some((bl(5, 1), v("X"))), Some((bl(7, 2), v("Y")))];
        assert_eq!(choose_value(&r, &v("X")), v("Y"));
    }

    #[test]
    fn success_path_without_slowest() {
        let mut accs = vec![Acceptor::new(); 3];
        let mut p = Proposer::new(1, 3, "X");
        let prep = p.start_round();
        let r0 = deliver(&mut accs, 0, &prep);
        assert_eq!(p.on_reply(0, r0), None, "1 accept is not enough");
        let r1 = deliver(&mut accs, 1, &prep);
        let acc = p.on_reply(1, r1).expect("Enough accepts to move to Accept phase");
        assert_eq!(acc, Msg::Accept { b: bl(1, 1), v: v("X") });
        let a0 = deliver(&mut accs, 0, &acc);
        p.on_reply(0, a0);
        let a1 = deliver(&mut accs, 1, &acc);
        p.on_reply(1, a1);
        assert_eq!(p.phase, Phase::Chosen(v("X")));
    }

    #[test]
    fn adopts_highest_accepted_value() {
        let mut p = Proposer::new(8, 5, "W");
        let Msg::Prepare { b } = p.start_round() else { unreachable!() };
        assert_eq!(p.on_reply(0, Reply::Promise { b, accepted: Some((bl(2, 1), v("X"))) }), None);
        assert_eq!(p.on_reply(1, Reply::Promise { b, accepted: Some((bl(6, 3), v("Z"))) }), None);
        assert_eq!(
            p.on_reply(2, Reply::Promise { b, accepted: None }),
            Some(Msg::Accept { b, v: v("Z") })
        );
    }

    #[test]
    fn retry_after_conflict_adopts_y() {
        let mut accs = vec![
            Acceptor { promised: Some(bl(5, 1)), accepted: Some((bl(5, 1), v("X"))) },
            Acceptor { promised: Some(bl(7, 2)), accepted: Some((bl(7, 2), v("Y"))) },
            Acceptor { promised: Some(bl(7, 2)), accepted: Some((bl(7, 2), v("Y"))) },
        ];
        let mut p = Proposer::new(1, 3, "X");
        p.max_round_seen = 7;
        let prep = p.start_round();
        let r0 = deliver(&mut accs, 0, &prep);
        p.on_reply(0, r0);
        let r1 = deliver(&mut accs, 1, &prep);
        assert_eq!(p.on_reply(1, r1), Some(Msg::Accept { b: bl(8, 1), v: v("Y") }));
    }

    #[test]
    fn duplicate_promise_counts_once() {
        let mut p = Proposer::new(1, 3, "X");
        let Msg::Prepare { b } = p.start_round() else { unreachable!() };
        assert_eq!(p.on_reply(0, Reply::Promise { b, accepted: None }), None);
        assert_eq!(p.on_reply(0, Reply::Promise { b, accepted: None }), None, "Duplicate promises should not count towards a majority");
        assert!(p.on_reply(1, Reply::Promise { b, accepted: None }).is_some());
    }

    /// Similarly: duplicate Accepted messages should only count once.
    #[test]
    fn duplicate_accepted_counts_once() {
        let mut p = Proposer::new(1, 3, "X");
        let Msg::Prepare { b } = p.start_round() else { unreachable!() };
        p.on_reply(0, Reply::Promise { b, accepted: None });
        p.on_reply(1, Reply::Promise { b, accepted: None });
        p.on_reply(0, Reply::Accepted { b });
        p.on_reply(0, Reply::Accepted { b });
        assert!(matches!(p.phase, Phase::Accepting { .. }), "Only 1 Acceptor accepted, not enough to be chosen");
    }


    #[test]
    fn nack_bumps_round_and_aborts() {
        let mut p = Proposer::new(3, 3, "X");
        let Msg::Prepare { b } = p.start_round() else { unreachable!() };
        assert_eq!(p.on_reply(0, Reply::Nack { b, promised: bl(12, 1) }), None);
        assert_eq!(p.phase, Phase::Idle);
        assert_eq!(p.start_round(), Msg::Prepare { b: bl(13, 3) });
    }


    #[test]
    fn stale_promise_is_ignored() {
        let mut p = Proposer::new(1, 3, "X");
        let Msg::Prepare { b: old } = p.start_round() else { unreachable!() };
        let Msg::Prepare { b: new } = p.start_round() else { unreachable!() };
        assert!(new > old);
        assert_eq!(p.on_reply(0, Reply::Promise { b: old, accepted: None }), None);
        assert_eq!(p.on_reply(1, Reply::Promise { b: old, accepted: None }), None, "Old promises should be ignored");
        assert!(p.on_reply(2, Reply::Promise { b: new, accepted: None }).is_none());
    }


    #[test]
    fn accept_uses_same_ballot_as_prepare() {
        let mut p = Proposer::new(2, 3, "X");
        let Msg::Prepare { b } = p.start_round() else { unreachable!() };
        p.on_reply(0, Reply::Nack { b: bl(0, 9), promised: bl(40, 9) });
        p.on_reply(1, Reply::Promise { b, accepted: None });
        let acc = p.on_reply(2, Reply::Promise { b, accepted: None });
        assert_eq!(acc, Some(Msg::Accept { b, v: v("X") }));
        assert_eq!(p.max_round_seen, 40);
    }

    #[test]
    fn nack_during_accepting_aborts() {
        let mut p = Proposer::new(3, 3, "X");
        let Msg::Prepare { b} = p.start_round() else { unreachable!() };
        p.on_reply(0, Reply::Promise { b, accepted: None });
        let next = p.on_reply(1, Reply::Promise { b, accepted: None }).expect("should not be none");
        assert_eq!(next, Msg::Accept {b, v: v("X")});
        assert_eq!(p.phase, Phase::Accepting { b, v: v("X"), acks: HashSet::new() });
        // mock nack
        let replay = p.on_reply(0, Reply::Nack {b, promised: bl(10, 2)});
        assert!(replay.is_none(), "should be none and transfer to idle");
        assert_eq!(p.phase, Phase::Idle);
        // the `max_round_seen` has been updated
        assert_eq!(p.max_round_seen, 10);

    }
}
