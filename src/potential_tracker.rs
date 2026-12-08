use std::collections::HashMap;
use louds_rs::LoudsNodeNum;
use crate::user_input::UserInput;

// each stored as a vec, so backspace character can just pop()
pub struct PotentialTracker {
    inputs: Vec<UserInput>,
    searches: Vec<HashMap<String, LoudsNodeNum>>, // key is the input which led to the successful search
}

impl PotentialTracker {
    pub fn new() -> Self {
        PotentialTracker { inputs: Vec::new(), searches: Vec::new() }
    }

    pub fn pop(&mut self) -> Option<(UserInput, HashMap<String, LoudsNodeNum>)> {
        match (self.inputs.pop(), self.searches.pop()) {
            (Some(input), Some(search)) => Some((input, search)),
            _ => None,
        }
    }

    pub fn push(&mut self, input: UserInput, search: HashMap<String, LoudsNodeNum>) {
        self.inputs.push(input);
        self.searches.push(search);
    }
}
