use std::collections::HashMap;
use std::env;
// use termion::input::TermRead;
// use console::Term;
mod hyperedges;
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

// static BACK: char = '\\';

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
fn search_next_index(trie: &Trie<u8>, current_searches: &HashMap<String, (LoudsNodeNum, usize)>, inputs: Vec<char>) -> HashMap<String, (LoudsNodeNum, usize)> {
    current_searches// use par_iter() on each HashMap entry
        .into_par_iter()
        .map(
            |(key, (position, num_adj))|
            (key, IncSearch::resume(&trie.0, *position), num_adj)) // resume our incsearch, incorporate inputs
        // .fold(|| String::new(),
        // |mut s: String, c: &char| { s.push(*c); s })
        .flat_map(|(current_string, inc_search, num_adj)| {
            let mut inputs = inputs.iter();
            let mut temp: Vec<(String, IncSearch<'_, u8, ()>, usize, String)> = Vec::new();
            temp.push((current_string.clone(), inc_search.clone(), *num_adj, inputs.next().unwrap().to_string()));
            temp.extend(
                inputs
                    .map(|letter| (current_string.clone(), inc_search.clone(), *num_adj + 1, letter.to_string()))
            );
            temp
        })
        .filter_map(|(current_string, mut inc_search, num_adj, letter)|
            match inc_search.query_until(letter.clone()) {
                Ok(_) => Some((current_string + &letter, (LoudsNodeNum::from(inc_search), num_adj))),
                Err(_) => None,
            }
        )
        .collect::<HashMap<String, (LoudsNodeNum, usize)>>()

        // .fold(
        //     Vec::new(), // I believe the || {} annotation is required because we are using a parallel iter
        //     |mut mapped: Vec<(String, IncSearch<'_, u8, ()>, usize, String)>, (current_string, inc_search, num_adj)| {
        //         let mut inputs = inputs.iter();
        //         mapped.push((current_string.clone(), inc_search.clone(), *num_adj, inputs.next().unwrap().to_string()));
        //         mapped.extend(
        //             inputs
        //                 .map(|letter| (current_string.clone(), inc_search.clone(), *num_adj + 1, letter.to_string()))
        //         );
        //         // inputs
        //         //     .iter()
        //         //     .for_each(|letter| mapped.push((current_string.clone(), inc_search.clone(), letter.to_string().clone())));
        //         mapped
        // })
        // .into_par_iter()

        // return the LoudsNodeNum
    // for each success, append the associated piece of UserInput to the corresponding key
    // collect it all together
}

fn initial_search(trie: &Trie<u8>, inputs: Vec<char>) -> HashMap<String, (LoudsNodeNum, usize)> {
    let inc_search = trie.inc_search();
    let mut temp: Vec<(String, (LoudsNodeNum, usize))> = Vec::new();
    let mut inputs = inputs.into_iter().map(|x| x.to_string());
    let first_let = inputs.next().unwrap();
    let mut first_search = inc_search.clone();
    first_search.query_until(first_let.clone()).unwrap();
    temp.push((first_let, (LoudsNodeNum::from(first_search), 0)));
    for query in inputs {
        let mut search = inc_search.clone();
        search.query_until(query.clone()).unwrap();
        temp.push((query, (LoudsNodeNum::from(search), 1)));
    }
    let mut tempmap = HashMap::new();
    tempmap.extend(temp.into_iter());
    tempmap
}

// This should work by using `query_until()` in a stepwise manner
// `query_until()`, then compare index to next depth index, scrap if it doesn't match
// Ok(Answer::PrefixAndMatch)
// insert 'HELLO'
// query_until for EACH of 'H':'Y','U','J','N','B','G'
// a singular step
fn main() {
    let mut tb = TrieBuilder::new();
    // extract from a known dictionary
    // let file = fs::read_to_string("words_alpha.txt").unwrap(); //  choose a different dictionary, this one has too many!!!
    // let file = fs::read_to_string("uk-us-dict.txt").unwrap();
    // smaller dictionary for more reasonable lookups
    let file = fs::read_to_string("dictionary.txt").unwrap();
    for word in file.lines() {
        tb.push(word);
    }
    let trie = tb.build();

    // tracks the typed inputs, in addition to *potential* letters at each stage
    let mut potentialtracker = PotentialTracker::new();

    // pretend the user enters sample inputs!

    // this should still find "hello"
    let default_word: [char; 5] = ['h', 'E', 'l', 'K', 'o'];

    // should fine "reformatted"
    // let default_word: [char; 11] = ['r', 'E', 'F', 'o', 'r', 'm', 'a', 't', 'r', 'e', 'e'];

    // if the user passes a word, we'll run our query on that! Otherwise, use some default word
    let typed_user_inputs: Vec<char> = match env::args().collect::<Vec<String>>().iter().nth(1) {
        Some(str) => str.chars().collect(),
        None => default_word.into_iter().collect(),
    };

    for input in typed_user_inputs {
        let input_adj = UserInput::from_char(input);
        if potentialtracker.is_empty() {
            let initial_searches = initial_search(&trie, input_adj.get_all());
            potentialtracker.push(input_adj, initial_searches);
        } else {
            let current_searches = potentialtracker.get_current_searches().unwrap();
            let val = UserInput::from_char(input);
            let next = search_next_index(&trie, &current_searches, val.get_all());
            potentialtracker.push(val, next);
        }
    }

    if let Some(finals) = potentialtracker.get_current_searches() {
        // println!("This program seeks to explore the relation between letters a user types on a keyboard,");
        // println!("and the letters that appear adjacent to their typed entries.");
        // println!("");
        // println!("We are considering these adjacent elements based on the observation that mistyped letters\nwere likely intended to be letters proximally close to them on the keyboard.\n");
        // println!("Given a \"word\" (a sequence of letters) that a user enters, we additionally consider the potential\nof each adjacent letter in performing lookups within our predefined US English dictionary.\n");
        // println!("- We start with beginner nodes, which each represent \"the first letter a user typed, and all adjacent letters\"");
        // println!("- Upon the next letter being typed, we:\n - Get each of its adjacent letters\n - Incrementally search each of these collected letters against our valid, existing nodes.");
        // println!(" - We only retain valid search results");
        // println!(" - Upon each new letter entry, we repeat this process.");
        // println!("- Although initially exponential, the self-pruning that occurs from invalid searches being dropped\n  drastically reduces the potential results as we increment typed entries.");
        // println!("");
        // println!("- The current words displayed reflect all current node entries which match to a valid word\n  (any node that is only at a prefix, is skipped)");
        // println!("- The 'number of replacements' represents the number of letters in the full result\n  which are making use of an adjacent letter, instead of a typed letter.");
        // println!("- These replacements lend themselves well to a form of natural 'weight'\n  - A user will type what they seek to type\n  - There is a lower change that the user will mistype multiple entries");
        // println!("- These results could be used as an additional featureset to augment existing word correction algorithms.");
        // println!("");

        println!("The typed query was \"{}\", which has been reformatted to \"{}\".", potentialtracker.get_inputs_with_case(), potentialtracker.get_inputs());
        // println!("The typed query was '{}'", potentialtracker.get_inputs());
        // let cases = potentialtracker.get_inputs_if_upper();
        let mut let_rep: Vec<(String, usize)> = finals.into_iter().map(|(s, (_, nrp))| (s, nrp)).collect();
        let_rep.par_sort_unstable_by_key(|(_, replacements)| *replacements);
        let_rep
            .into_iter()
            .filter_map(|(potential_word, num_replacements)| {
                match trie.inc_search().query_until(potential_word.clone()) {
                    Ok(Answer::Match | Answer::PrefixAndMatch) => Some(format!("Matched  \"{}\", with {num_replacements} replacement{}",
                        potential_word, match num_replacements { 1 => "", _ => "s"}
                    )),
                    // Ok(Answer::Prefix) => Some(format!("Prefix   \"{}\", with {num_replacements} replacement{}",
                    //     potential_word, match num_replacements { 1 => "", _ => "s"}
                    // )),
                    _ => None,
                }
            })
            .for_each(|val| println!("{val}"));

        // for (potential_word, num_replacements) in let_rep.into_iter() {
        //     let mut temp = trie.inc_search();
        //     match temp.query_until(potential_word.clone()) {
        //         Ok(Answer::Match | Answer::PrefixAndMatch) => println!("Matched \"{}\", with {num_replacements} replacement{}",
        //             potential_word,
        //             //     .chars()
        //             //     .zip(cases.clone())
        //             //     .map(|(letter, case)| match case { true => letter.to_ascii_uppercase(), false => letter})
        //             //     .collect::<String>(),
        //             match num_replacements { 1 => "", _ => "s"}
        //         ),
        //         _ => (), // matches that are only prefixes
        //     }
        // }
        // for (potential_word, (_, replacements)) in finals.iter() {
        //
        //     //let mut inc_search = IncSearch::resume(&trie.0, *node);
        //     //let temp =  inc_search.prefix();
        // }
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
