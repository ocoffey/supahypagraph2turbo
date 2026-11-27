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
    root: Option<HashMap<char, LIDNode>>,
}

struct LIDNode {
    letter: char,
    data: Option<HashMap<char, LIDNode>>,
    index: usize,
}

impl LIDNode {
    fn new(letter: char, index: usize) -> LIDNode {
        LIDNode {
            letter,
            data: None,
            index,
        }
    }

    fn insert(&mut self, input: String, index: usize) {
        // in order to have arrived here, we are already aware
        // of what the current letter is
        // because of that, we're looking for the _next_ value
        // to insert, and are attempting to do that
        // within the `data` field of this node
        if index > input.len() {
            return;
        }
        match self.data {
            None => {
                // create hashmap
                let tempmap = HashMap::new();
                // get our next letter
                let letter: char = input.chars().nth(index).unwrap();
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
