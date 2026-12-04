pub use paxos_learner_core as core;
use paxos_learner_core::{Ballot, Value};
// Chapter 1
// #[cfg(test)]
// mod chapter_1;

// Chapter 2
// #[cfg(test)]
// mod chapter_2;

// Chapter 3
// #[cfg(test)]
// mod chapter_3;

// Chapter 4
// #[cfg(test)]
// mod chapter_4;

// Chapter 5
// #[cfg(test)]
// mod chapter_5;

// Chapter 6
// #[cfg(test)]
// mod chapter_6;

fn bl(round: u64, id: u64) -> Ballot {
    Ballot { round, id }
}
fn v(s: &str) -> Value {
    s.to_string()
}