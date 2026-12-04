#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use crate::{bl, v};
    use crate::core::sim::{Checker, Sim};

    #[test]
    fn checker_counts_majority() {
        let mut c = Checker::new(3);
        c.on_accepted(0, bl(1, 1), &v("X"));
        assert!(c.chosen.is_empty(), "Only a single accept, no chosen yet.");
        c.on_accepted(1, bl(1, 1), &v("X"));
        assert_eq!(c.chosen, HashSet::from([v("X")]));
        assert!(c.is_safe());
    }

    #[test]
    fn checker_dedups_votes() {
        let mut c = Checker::new(3);
        c.on_accepted(0, bl(1, 1), &v("X"));
        c.on_accepted(0, bl(1, 1), &v("X"));
        assert!(c.chosen.is_empty());
    }

    #[test]
    fn chosen_is_history_not_snapshot() {
        let mut c = Checker::new(3);
        c.on_accepted(0, bl(4, 1), &v("X"));
        c.on_accepted(1, bl(4, 1), &v("X"));
        c.on_accepted(1, bl(8, 2), &v("X"));
        assert_eq!(c.chosen, HashSet::from([v("X")]));
    }

    #[test]
    fn checker_detects_two_values() {
        let mut c = Checker::new(3);
        c.on_accepted(1, bl(2, 2), &v("Y"));
        c.on_accepted(2, bl(2, 2), &v("Y"));
        c.on_accepted(0, bl(3, 3), &v("X"));
        c.on_accepted(1, bl(3, 3), &v("X"));
        assert!(!c.is_safe());
    }

    #[test]
    #[should_panic]
    fn checker_rejects_same_ballot_two_values() {
        let mut c = Checker::new(3);
        c.on_accepted(0, bl(5, 1), &v("X"));
        c.on_accepted(1, bl(5, 1), &v("Y"));
    }

    #[test]
    fn random_schedules_are_safe() {
        let mut live = 0;
        for seed in 0..1000 {
            let mut sim = Sim::new(seed, 3, 3);
            let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sim.run(400)));
            match ok {
                Ok(chosen) => live += chosen as usize,
                Err(_) => panic!("seed {seed} is not safe，reply with Sim::new({seed}, 3, 3)"),
            }
        }
        println!("{live} of 1000 seeds have `chosen` within 400 steps");
    }
}
