use std::collections::hash_map::Entry;
use rustc_hash::FxHashMap;
use std::str::Chars;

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
    root: FxHashMap<char, LIDNode>,
}

impl LetterIndexDictionary {
    pub fn new() -> LetterIndexDictionary {
        LetterIndexDictionary {
            root: FxHashMap::default()
        }
    }

    pub fn insert(&mut self, mut input: Chars<'_>) {
        // changed form;
        // input is now an iterator over the characters
        match input.next() {
            Some(letter) => { self.root
                .entry(letter)
                .or_insert(LIDNode::new(letter, 0))
                .insert(input, 1); },
            None => (),
        }
        // check for letter already present
        // if not present, enter a new node at that value
    }

    pub fn lookup(&self, input: char) -> Option<&LIDNode> {
        self.root.get(&input)
    }
}

pub struct LIDNode {
    letter: char,
    children: FxHashMap<char, LIDNode>,
    num_children: usize,
    depth: usize,
}

impl LIDNode {
    pub fn new(letter: char, depth: usize) -> LIDNode {
        LIDNode {
            letter,
            children: FxHashMap::default(),
            num_children: 0,
            depth,
        }
    }

    pub fn insert(&mut self, mut input: Chars<'_>, depth: usize) -> bool {
        match input.next() {
            Some(letter) => match self.children
                .entry(letter) {
                Entry::Occupied(mut o) => {
                    match o
                            .get_mut()
                            .insert(input, depth + 1) {
                        true if depth + 1 < input.len() => {
                            self.num_children += 1;
                            true
                        },
                        _ => false,
                    }
                } ,
                Entry::Vacant(v) => {
                    self.num_children += 1;
                    v
                        .insert(LIDNode::new(letter, depth))
                        .insert(input, depth + 1)
                },
            },
            None => true,
        }

        /*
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
        */
    }
}

// take ownership of the true dictionary
// record inputs as they arrive
// traverse the tree via various Nodes,
// incrementally recording their string inputs
// Store invalid strings elsewhere
pub struct IncrementalSearch {
    dictionary: LetterIndexDictionary,
    inputs: Vec<char>,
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
