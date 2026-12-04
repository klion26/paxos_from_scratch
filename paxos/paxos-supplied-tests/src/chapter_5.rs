#[cfg(test)]
mod tests {
    use paxos_core::learner::Learner;
    use paxos_core::sim::Sim;
    use crate::{bl, v};

    #[test]
    fn learns_by_ballot() {
        let mut l = Learner::new(5);
        // #3 only two votes
        assert_eq!(l.on_accepted(0, bl(3, 1), v("X")), None);
        assert_eq!(l.on_accepted(2, bl(3, 1), v("X")), None);
        // #7 three votes
        assert_eq!(l.on_accepted(1, bl(7, 2), v("Y")), None);
        assert_eq!(l.on_accepted(3, bl(7, 2), v("Y")), None);
        assert_eq!(l.on_accepted(4, bl(7, 2), v("Y")), Some(v("Y")));
        assert_eq!(l.learned, Some(v("Y")));
    }

    #[test]
    fn does_not_merge_ballots_with_same_value() {
        let mut l = Learner::new(3);
        assert_eq!(l.on_accepted(0, bl(3, 1), v("X")), None);
        assert_eq!(l.on_accepted(1, bl(5, 3), v("X")), None, "Different ballot has same vote, no chosen");
        assert_eq!(l.on_accepted(2, bl(4, 2), v("Y")), None);
        assert_eq!(l.learned, None);
    }

    #[test]
    fn duplicate_accepted_counts_once() {
        let mut l = Learner::new(3);
        l.on_accepted(0, bl(1, 1), v("X"));
        assert_eq!(l.on_accepted(0, bl(1, 1), v("X")), None);
        // Duplicate Accepted only counts once.
        assert_eq!(l.on_accepted(1, bl(1, 1), v("X")), Some(v("X")));
        assert_eq!(l.on_accepted(2, bl(1, 1), v("X")), None, "Already learned, no duplicate notification");
    }

    #[test]
    fn contend_learner_stats() {
        let (mut chosen, mut learned) = (0, 0);
        for seed in 0..1000 {
            let mut sim = Sim::new(seed, 3, 3);
            chosen += sim.run(400) as usize;
            learned += sim.learners.iter().all(|l| l.learned.is_some()) as usize;
        }
        println!("Contention: Out of 1000 seeds, {chosen} values were chosen, {learned} both Learners learned the value");
    }
}
