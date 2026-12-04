pub use paxos_core as core;
use paxos_core::{Ballot, Value};

#[cfg(test)]
mod chapter_1;
#[cfg(test)]
mod chapter_2;
#[cfg(test)]
mod chapter_3;
#[cfg(test)]
mod chapter_4;
#[cfg(test)]
mod chapter_5;
#[cfg(test)]
mod chapter_6;

fn bl(round: u64, id: u64) -> Ballot {
    Ballot { round, id }
}
fn v(s: &str) -> Value {
    s.to_string()
}