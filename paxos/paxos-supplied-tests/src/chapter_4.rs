use paxos_core::Msg;
use paxos_core::sim::{Durability, Envelope, Sim};
use crate::bl;

#[test]
fn flush_then_crash_keeps_state() {
    let mut sim = Sim::with_durability(0, 3, 1, Durability::ReplyBeforeFsync);
    let from = 0;
    sim.deliver(Envelope::ToAcceptor { from, to: 0, msg: Msg::Prepare { b: bl(7, 1) } });
    assert_eq!(sim.dirty[from], true);
    sim.flush(from);
    assert_eq!(sim.dirty[from], false);
    sim.crash_restart(from);
    assert_eq!(sim.crashes, 1);
    assert_eq!(sim.accs[0].promised, Some(bl(7, 1)));
}

#[test]
fn reply_before_fsync_is_caught() {
    for seed in 0..1000 {
        let mut sim = Sim::with_durability(seed, 3, 3, Durability::ReplyBeforeFsync);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sim.run(400)));
        if r.is_err() {
            println!("Caught error in mode(ReplyBeforeFsync) with seed {seed}");
            return;
        }
    }
    panic!("Did not caught error with 1000 seeds with mode(ReplyBeforeFsSync), need to make the checker/failure simulator more sensitive");
}

#[test]
fn restart_restores_from_disk() {
    let mut sim = Sim::new(0, 3, 1);
    sim.deliver(Envelope::ToAcceptor { from: 0, to: 0, msg: Msg::Prepare { b: bl(7, 1) } });
    sim.crash_restart(0);
    assert_eq!(sim.accs[0].promised, Some(bl(7, 1)), "promised should be restored from disk after crash");
}

#[test]
fn reply_before_fsync_forgets_promise() {
    let mut sim = Sim::with_durability(0, 3, 1, Durability::ReplyBeforeFsync);
    sim.deliver(Envelope::ToAcceptor { from: 0, to: 0, msg: Msg::Prepare { b: bl(7, 1) } });
    assert!(matches!(sim.net.last(), Some(Envelope::ToProposer { .. })), "the reply has been sent to the network");
    sim.crash_restart(0);
    assert_eq!(sim.accs[0].promised, None, "promised should be lost if not flushed before crash");
    assert!(!sim.dirty[0]);
}