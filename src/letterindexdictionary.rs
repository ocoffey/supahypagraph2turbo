use std::collections::hash_map::Entry;
use rustc_hash::FxHashMap;
use crate::hyperedges::ADJACENTLETTERS;

// kd-tree like structure
// each level refers to the increasing index of a letter within a word
//
// we use nested hashmaps, where each hashmap holds the form <key, value>,
// where each `key` corresponds to a letter that occurs at this index depth,
// and each `value` corresponds to the subtrees that branch off of the current `key`
//
// this structure is not as efficient as a trie, but it tells us important stepwise
// information that we want for our comparisons
//
// potential stretch goal: maintaining some form of live archive which contains subtrees
// previously pruned from our results
pub struct LetterIndexDictionary {
    root: FxHashMap<u8, LIDNode>,
}

impl LetterIndexDictionary {
    pub fn new() -> LetterIndexDictionary {
        LetterIndexDictionary {
            root: FxHashMap::default()
        }
    }

    pub fn insert(&mut self, input: &[u8]) {
        if input.len() == 0 {
            return
        }
        let letter = input[0];
        // check for letter already present
        // if not present, enter a new node at that value
        self.root
            .entry(letter)
            .or_insert(LIDNode::new(letter, 0))
            .insert(input, 1);
    }

    pub fn lookup(&self, input: u8) -> Option<&LIDNode> {
        self.root.get(&input)
    }
}

pub struct LIDNode {
    letter: u8,
    children: FxHashMap<u8, LIDNode>,
    num_children: usize,
    index: usize,
}

impl LIDNode {
    pub fn new(letter: u8, index: usize) -> LIDNode {
        LIDNode {
            letter,
            children: FxHashMap::default(),
            num_children: 0,
            index,
        }
    }

    pub fn insert(&mut self, input: &[u8], index: usize) -> bool {
        // in order to have arrived here, we are already aware
        // of what the current letter is
        // because of that, we're looking for the _next_ value
        // to insert, and are attempting to do that
        // within the `data` field of this node
        if index >= input.len() {
            return true
        }
        // get our next letter
        let letter: u8 = input[index];
        // check for data present,
        // add entry if not already
        match self.children
            .entry(letter) {
            Entry::Occupied(mut o) => {
                match o
                        .get_mut()
                        .insert(input, index + 1) {
                    true if index + 1 < input.len() => {
                        self.num_children += 1;
                        true
                    },
                    _ => false,
                }
            } ,
            Entry::Vacant(v) => {
                self.num_children += 1;
                v
                    .insert(LIDNode::new(letter, index))
                    .insert(input, index + 1)
            },
        }
    }
}

// take ownership of the true dictionary
// record inputs as they arrive
// traverse the tree via various Nodes,
// incrementally recording their string inputs
// Store invalid strings elsewhere
pub struct IncrementalSearch {
    dictionary: LetterIndexDictionary,
    inputs: Vec<u8>,
    current_tree: LetterIndexDictionary,
    current_nodes: Vec<LIDNode>,
    valid_results: FxHashMap<usize, Vec<String>>, // key is index, value is all valid strings at that key
    invalid_results: FxHashMap<usize, Vec<String>>,
}

impl IncrementalSearch {
    fn new(lid: LetterIndexDictionary) -> IncrementalSearch {
        IncrementalSearch {
            dictionary: lid,
            inputs: Vec::new(),
            current_tree: LetterIndexDictionary::new(),
            current_nodes: Vec::new(),
            valid_results: FxHashMap::default(),
            invalid_results: FxHashMap::default(),
        }
    }

    fn consume(self) -> (LetterIndexDictionary, Vec<u8>, LetterIndexDictionary, Vec<LIDNode>, FxHashMap<usize, Vec<String>>, FxHashMap<usize, Vec<String>>) {
        (
            self.dictionary,
            self.inputs,
            self.current_tree,
            self.current_nodes,
            self.valid_results,
            self.invalid_results
        )
    }

    fn search(&mut self, letter: u8) -> IncrementalSearch {
        match (self.inputs.len(), self.current_nodes.len()) {
            (0, 0) => {
                self.inputs.push(letter);
                for adjlet in ADJACENTLETTERS.get(&letter) {
                    match self.dictionary.lookup(adjlet) {
                        Some(n) => {
                            self.current_nodes.push(*n.clone());
                            self.current_tree.insert(&[letter]);
                        },

                    }
                }
                self
            }
            (1.., 0) => {
                self.inputs.push(letter);
                self
            },
        }
    }
}
