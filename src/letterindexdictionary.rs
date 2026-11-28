use std::collections::HashMap;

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
struct LetterIndexDictionary {
    root: Option<HashMap<u8, LIDNode>>,
}


impl LetterIndexDictionary {
    fn new() -> LetterIndexDictionary {
        LetterIndexDictionary {
            root: Some(HashMap::new())
        }
    }

    fn insert(&mut self, input: &[u8]) {
        if input.len() == 0 {
            return
        }
        let letter = input[0];
        match self.root {
            None => {
                // create a new hashmap
                let mut tempmap = HashMap::new();
                // create an initial node
                let mut tempnode = LIDNode::new(letter, 0);
                tempnode.insert(input, 1);
                // insert our value into the hashmap
                tempmap.insert(letter, tempnode);
                self.root = Some(tempmap);
            },
            Some(ref mut r) => match r.get_mut(&letter) {
                None => {
                    let mut tempnode = LIDNode::new(letter, 0);
                    tempnode.insert(input, 1);
                    r.insert(letter, tempnode);
                },
                Some(n) => n.insert(input, 1),
            }
        }
    }
}

struct LIDNode {
    letter: u8,
    data: Option<HashMap<u8, LIDNode>>,
    index: usize,
}

impl LIDNode {
    fn new(letter: u8, index: usize) -> LIDNode {
        LIDNode {
            letter,
            data: None,
            index,
        }
    }

    fn insert(&mut self, input: &[u8], index: usize) {
        // in order to have arrived here, we are already aware
        // of what the current letter is
        // because of that, we're looking for the _next_ value
        // to insert, and are attempting to do that
        // within the `data` field of this node
        if index > input.len() {
            return
        }
        // get our next letter
        let letter: u8 = input[index];
        match self.data {
            None => {
                // create hashmap
                let tempmap = HashMap::new();
                // store next node locally for reasons (unkown)
                let tempnode = LIDNode::new(letter,index);
                // insert node
                tempmap.insert(
                    letter,
                    tempnode
                );
                tempnode
            },
            Some(n) => {
                match n.get(k)
            }
        }.insert(input, index + 1);
    }
}
