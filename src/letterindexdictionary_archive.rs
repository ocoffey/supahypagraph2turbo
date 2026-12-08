use std::collections::hash_map::Entry;
use rustc_hash::FxHashMap;
use std::str::Chars;

use crate::hyperedges::{ADJACENTLOWER, ADJACENTUPPER};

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
            root: FxHashMap::default(),
        }
    }

    pub fn insert(&mut self, mut input: Chars<'_>) {
            // changed form;
            // input is now an iterator over the characters
            match input.next() {
                Some(letter) if letter.is_ascii_alphabetic() => { self.root
                    .entry(letter.to_ascii_lowercase())
                    .or_insert(LIDNode::new(letter, 0))
                    .insert(input, 1);
                },
                Some(_) => eprintln!("Non-ascii-alphabetic characters detected; skipping"),
                None => (),
            }
        // check for letter already present
        // if not present, enter a new node at that value
    }

    pub fn lookup(&self, input: char) -> Option<&LIDNode> {
        match self.root.get(&input) {
            Some(node) => Some(&node),
            None => None,
        }
    }
}

#[derive(Clone)]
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
            Some(letter) if letter.is_ascii_alphabetic() => match self.children.entry(letter.to_ascii_lowercase()) {
                Entry::Occupied(mut o) => {
                    match o.get_mut().insert(input, depth + 1) {
                        true => {
                            self.num_children += 1;
                            true
                        },
                        false => false,
                    }
                } ,
                Entry::Vacant(v) => {
                    self.num_children += 1;
                    v.insert(LIDNode::new(letter, depth))
                        .insert(input, depth + 1);
                    true
                },
            },
            Some(_) => {
                eprintln!("Non-ascii-alphabetic characters detected; skipping");
                false
            },
            None => false,
        }
    }
}

// take ownership of the true dictionary
// record inputs as they arrive
// traverse the tree via various Nodes,
// incrementally recording their string inputs
// Store invalid strings elsewhere
pub struct IncrementalSearch<'n> {
    dictionary: LetterIndexDictionary,
    inputs: Vec<(char, Vec<char>)>,
    current_tree: LetterIndexDictionary,
    current_nodes: Vec<&'n LIDNode>,
    valid_results: FxHashMap<usize, Vec<String>>, // key is index, value is all valid strings at that key
    invalid_results: FxHashMap<usize, Vec<String>>,
}

impl<'n> IncrementalSearch<'n> {
    fn new(lid: LetterIndexDictionary) -> IncrementalSearch<'n> {
        IncrementalSearch {
            dictionary: lid,
            inputs: Vec::new(),
            current_tree: LetterIndexDictionary::new(),
            current_nodes: Vec::new(),
            valid_results: FxHashMap::default(),
            invalid_results: FxHashMap::default(),
        }
    }

    fn consume(self) -> (LetterIndexDictionary, Vec<(char, Vec<char>)>, LetterIndexDictionary, Vec<&'n LIDNode>, FxHashMap<usize, Vec<String>>, FxHashMap<usize, Vec<String>>) {
        (
            self.dictionary,
            self.inputs,
            self.current_tree,
            self.current_nodes,
            self.valid_results,
            self.invalid_results
        )
    }

    fn step(&'n mut self, mut letter: char) -> bool {
        if !letter.is_ascii_alphabetic() {
            return false
        }
        let upper = letter.is_uppercase();
        self.inputs.push((letter, match upper {
            true => ADJACENTUPPER,
            false => ADJACENTLOWER
        }
        .get(&letter)
        .unwrap()
        .clone()));

        // step() should handle adjacent letters
        // search() should only be for any particular letter
        // looking for adjacency is outside of search's scope

        if upper {
            letter.make_ascii_lowercase();
        }
    }

    // need to apply this to EACH current_node
    // then update current_node list
    fn search(&'n mut self, letter: char) -> bool {
        match (self.inputs.len(), self.current_nodes.len()) {
            (0, 0) => {
                for adjlet in [letter].iter().chain(ADJACENTLOWER.get(&letter).unwrap()) {
                    match self.dictionary.lookup(*adjlet) {
                        Some(node) => {
                            self.current_nodes.push(node);
                            self.current_tree.insert(letter.to_string().chars());
                        },
                        None => return false,
                    }
                }
                true
            }
            (1.., 0) => false,
            _ => {
                for adjlet in [letter].iter().chain(ADJACENTLOWER.get(&letter).unwrap()) {
                    match self.dictionary.lookup(*adjlet) {
                        Some(node) => {
                            self.current_nodes.push(node);
                            self.current_tree.insert(letter.to_string().chars());
                        },
                        None => return false,
                    }
                }
                true
            },
        }
    }
}
