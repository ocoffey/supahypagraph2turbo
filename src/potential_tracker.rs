use std::collections::HashMap;
use louds_rs::LoudsNodeNum;
use crate::user_input::UserInput;

// each stored as a vec, so backspace character can just pop()
pub struct PotentialTracker {
    inputs: Vec<UserInput>,
    searches: Vec<HashMap<String, (LoudsNodeNum, usize)>>, // key is the input which led to the successful search
}

impl PotentialTracker {
    pub fn new() -> Self {
        PotentialTracker { inputs: Vec::new(), searches: Vec::new() }
    }

    pub fn pop(&mut self) -> Option<(UserInput, HashMap<String, (LoudsNodeNum, usize)>)> {
        match (self.inputs.pop(), self.searches.pop()) {
            (Some(input), Some(search)) => Some((input, search)),
            _ => None,
        }
    }

    pub fn push(&mut self, input: UserInput, search: HashMap<String, (LoudsNodeNum, usize)>) {
        self.inputs.push(input);
        self.searches.push(search);
    }

    pub fn is_empty(&self) -> bool {
        self.inputs.is_empty() && self.searches.is_empty()
    }

    pub fn get_newest(&self) -> Option<(UserInput, HashMap<String, (LoudsNodeNum, usize)>)> {
        match self.inputs.is_empty() {
            true => None,
            false => {
                let max = self.inputs.len() - 1;
                Some((self.inputs[max].clone(), self.searches[max].clone()))
            }
        }
    }

    pub fn get_current_searches(&self) -> Option<HashMap<String, (LoudsNodeNum, usize)>> {
        match self.inputs.is_empty() {
            true => None,
            false => Some(self.searches[self.inputs.len() -1].clone())
        }
    }

    pub fn get_inputs(&self) -> String {
        self.inputs.iter().map(|x| x.get_typed()).collect()
    }

    pub fn get_inputs_with_case(&self) -> String {
        self.inputs.iter().map(|x| x.get_typed_case()).collect()
    }

    pub fn get_inputs_if_upper(&self) -> Vec<bool> {
        self.inputs.iter().map(|x| x.is_uppercase()).collect()
    }
}
