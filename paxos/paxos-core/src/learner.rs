use std::collections::{HashMap, HashSet};

use crate::{Ballot, Value};

#[derive(Clone, Debug)]
pub struct Learner {
    pub n: usize,
    pub votes: HashMap<Ballot, (Value, HashSet<usize>)>,
    pub learned: Option<Value>,
}

impl Learner {
    pub fn new(n: usize) -> Self {
        Self { n, votes: HashMap::new(), learned: None }
    }

    pub fn on_accepted(&mut self, from: usize, b: Ballot, v: Value) -> Option<Value> {
        if !self.votes.contains_key(&b) {
            self.votes.insert(b, (v.clone(), HashSet::new()));
        }

        let Some((remembed_v, accs)) = self.votes.get_mut(&b) else { unreachable!() };

        if let Some(learned) = &self.learned
            && learned == &v {
            return None;
        }

        if !accs.contains(&from) {
            accs.insert(from);
        }

        if accs.len() >= self.n / 2 + 1 {
            self.learned = Some(remembed_v.clone());
            Some(remembed_v.clone())
        } else {
            None
        }
    }
}

