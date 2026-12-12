use std::collections::HashMap;
use std::hash::Hash;
use termion::input::TermRead;
use console::Term;
mod hyperedges;
use crate::hyperedges::{ADJACENTUPPER, ADJACENTLOWER};
use trie_rs::{Trie, TrieBuilder, inc_search::{IncSearch, Answer}};
use louds_rs::LoudsNodeNum;
mod user_input;
use crate::user_input::UserInput;
mod potential_tracker;
use crate::potential_tracker::PotentialTracker;
use rayon::prelude::*;
use std::fs;

// mod letterindexdictionary;
// use crate::letterindexdictionary::{LetterIndexDictionary, LIDNode};

// load dictionary into trie
// run `query_until()` for the first letter input, _and_ for each adjacent letter
// upon new letter entry, `clone()` each existing letter's incremental search,
// then run the new letter, and each adjacent to _that_ letter with further `query_until()`

static BACK: char = '\\';

// alternate route: clone the LoudsNodeNum, then resume each within

// for each existing incremental search,
// perform additional searches based upon new inputs
//
//
// maybe have current_searches be IncSearch, instead of LoudsNodeNum??
// this way, no conversion/speedup
// can have a distinct function for serde if wanted
//
// could have this all within some struct??
//

// inputs refers to all the adjacent letters for a letter!
fn search_next_index(trie: &Trie<u8>, current_searches: &HashMap<String, LoudsNodeNum>, inputs: Vec<char>) -> HashMap<String, LoudsNodeNum> {
    current_searches// use par_iter() on each HashMap entry
        .iter()
        .map(
            |(key, position)|
            (key, IncSearch::resume(&trie.0, *position))) // resume our incsearch, incorporate inputs
        // .fold(|| String::new(),
        // |mut s: String, c: &char| { s.push(*c); s })
        .fold(
            Vec::new(), // I believe the || {} annotation is required because we are using a parallel iter
            |mut mapped: Vec<(String, IncSearch<'_, u8, ()>, String)>, (current_string, inc_search)| {
                mapped.extend(
                    inputs
                        .iter()
                        .map(|letter| (current_string.clone(), inc_search.clone(), letter.to_string()))
                );
                // inputs
                //     .iter()
                //     .for_each(|letter| mapped.push((current_string.clone(), inc_search.clone(), letter.to_string().clone())));
                mapped
        })
        .into_par_iter()
        .map(|(current_string, mut inc_search, letter)|
            match inc_search.query_until(letter.clone()) {
                Ok(_) => Some((current_string + &letter, LoudsNodeNum::from(inc_search))),
                Err(_) => None,
            }
        )
        .filter_map(|x| x) // drops any None, unwraps Some(val) to val
        .collect::<HashMap<String, LoudsNodeNum>>()

        // return the LoudsNodeNum
    // for each success, append the associated piece of UserInput to the corresponding key
    // collect it all together
}

// This should work by using `query_until()` in a stepwise manner
// `query_until()`, then compare index to next depth index, scrap if it doesn't match
// Ok(Answer::PrefixAndMatch)
// insert 'HELLO'
// query_until for EACH of 'H':'Y','U','J','N','B','G'
// a singular step
fn main() {

    let mut potentialtracker = PotentialTracker::new();

    // something that loads the dictionary into the tree
    // let trie: Trie<u8> = ["alt", "alter", "altered", "alteration", "alternative", "alternate", "alternator"].into_iter().collect();

    let mut tb = TrieBuilder::new();
    // extract from a known dictionary
    let file = fs::read_to_string("words_alpha.txt").unwrap(); // choose a different dictionary, this one has too many!!!
    for word in file.lines() {
        tb.push(word);
    }

    let trie = tb.build();

    // pretend the user enters sample inputs!
    // this should still find "hello"
    let typed_user_inputs: [char; 5] = ['h', 'E', 'l', 'K', 'o'];

    for input in typed_user_inputs {
        let input_adj = UserInput::from_char(input);
        if potentialtracker.is_empty() {
            let mut initial_searches: HashMap<String, LoudsNodeNum> = HashMap::new();
            for letter in input_adj.get_all() {
                let mut inc_search = trie.inc_search();
                inc_search.query_until(letter.to_string()).unwrap();
                let loud = LoudsNodeNum::from(inc_search);
                initial_searches.insert(letter.to_string(), loud);
            }
            potentialtracker.push(input_adj, initial_searches);
        } else {
            let (_, current_searches) = potentialtracker.get_newest().unwrap();
            let val = UserInput::from_char(input);
            let next = search_next_index(&trie, &current_searches, val.get_all());
            potentialtracker.push(val, next);
        }
    }

    if let Some(finals) = potentialtracker.get_current_searches() {
        for (potential_word, _) in finals.iter() {
            let mut temp = trie.inc_search();
            match temp.query_until(potential_word) {
                Ok(Answer::Match | Answer::PrefixAndMatch) => println!("This word is matched: {}", potential_word),
                _ => (),
            }
            //let mut inc_search = IncSearch::resume(&trie.0, *node);
            //let temp =  inc_search.prefix();
        }
        // if let Some((word, _)) = finals.iter().next() {
        //     println!("This word should be 'hello': {word}");
        // }
    };

    /*
     * for use later!!
     * insert all elements as lowercase versions
     *
    let sample_inputs: Vec<String> =
        .into_iter()
        .map(|s| s.to_string())
        .collect();

    let mut builder = TrieBuilder::new();
    for input in sample_inputs {
        builder.push(input);
    }

    let trie: Trie<u8> = builder.build();
    */

    // let first = UserInput::from_char('A');

    // println!("Found the word 'alt': {}", trie.exact_match("alt"));
    // println!("Found the word 'alte': {}", trie.exact_match("alte"));
    // let mut inc_search = trie.inc_search();
    // println!("Results from querying until 'al': {:?}", inc_search.query_until("al"));
    // println!("This should go a little further, checking for the 't': {:?}", inc_search.query_until("t"));

    // create a structure which keeps track of user inputs (and their associated hyperedges)
        // Vec of (letter, hyperedge members, capitalized)
    // create a structure (or join with previous), which holds each associated incremental search

/*
    // something with stdin().bytes().next() ?????
    let term = Term::stdout();
    while let Ok(letter) = term.read_char() {
        match (letter.is_ascii(), letter.is_alphabetic(), letter.is_uppercase()) {
            (true, true, true) => {
                if let Some(adjlet) = ADJACENTUPPER.get(&letter) {
                    // lookup current letter, and all adjlet
                    // within LID
                    // at this index
                } else {
                    panic!("Uppercase letter {} not represented within ADJACENTUPPER", letter);
                }
            },
            (true, true, false) => {
                if let Some(adjlet) = ADJACENTLOWER.get(&letter) {
                    // lookup current letter within LID at this index
                } else {
                    panic!("Lowercase letter {} not represented within ADJACENTLOWER", letter);
                }
            },
            (true, _, _) if letter == '\\' => (),// perform a backspace; removing one section of possibilities
            _ => panic!("Just break down crying"),
        }
    }
*/
    /*
    let some_val: Option<u8> = Some(10);

    match some_val {
        Some(k) => {
            k += 1;
            k >> 2;
            println!("{k}")
        },
        None => println!("We got nothing!"),
    }
    */
    /*
    // something that grabs user input from typing letters
    // we can grab it from distinct user keystrokes
    let mut astdin = termion::async_stdin().keys();

    // continuous loop stdin
    while let Some(Ok(termion::event::Key::Char(mut k))) = astdin.next() {
        // match letter
        match k {
            'A'..'Z' | 'a'..'z' => {
                k.make_ascii_uppercase(); // trivial if it's already uppercase
                // upon each new letter, clone our IncSearch for that letter
                // and each adjacent letter
            },
            '\\' => (), // backspace character, go back one step!
            _ => continue // skip??
        };
    }
    let mut inc_search = trie.inc_search();

    assert_eq!(inc_search.query_until("he"), Ok(Answer::Prefix));
    let position = LoudsNodeNum::from(inc_search);

    // inc_search is dropped.
    let mut inc_search2 = IncSearch::resume(&trie.0, position);
    assert_eq!(inc_search2.query_until("llo"), Ok(Answer::Match));
    */
}
