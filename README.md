# Letter Replacement Using Keyboard Adjacency Hypergraph

The goal of this project is to augment letter replacement functionality within
the domain of spelling correction! We do this by the using information of
_letter adjacency_ from a US English keyboard layout!

As users type letters into the keyboard, we will perform progressive lookups
within a trie structure, while generating additional fuzzy lookups based upon
each adjacent letter that a user types!

The dictionary used is here: [https://github.com/dwyl/english-words](https://github.com/dwyl/english-words)

## Program Use

1. Download the repository
2. Have Command-Line Rust installed (Rust installation instructions are outside
   of scope for this explanation!)
3. If you run with `cargo run`, it will run with a default example word, `hElKo`
4. You can also run with `cargo run <word>`, where `<word>` is the (adjacently mistyped)
   word that you are trying to match against!

> Ex: Attempting to type `wawa`, but typing some adjacent letters 4 times (`qqqq`)
> will still obtain your intended result!

## Initial Definitions

### Vertex/Node

One of the two fundamental units upon which graphs are built. Vertices typically
represent some value, whether it be a number, letter, or more complex combination.
Vertices are connected to each other by Edges

### Edge

The other fundamental unit which builds graphs. Edges connect vertices together,
and can be either directed or undirected.

Suggesting we have a graph with each
node representing an event, a directed each between nodes would represent the sequence
of these events! By contrast, an undirected edge running between nodes would
represent those nodes having some connection, with the form of connection being
less known to us.

### Hyperedge

An edge that **simultaneously** connects multiple vertices. Since the connection
between all vertices is simultaneous and continuous, a Hyperedge can be thought
to "bound" these vertices!

The pure definition doesn't always make easy sense. An example of a Hyperedge
could be most forms of collection data structures! A named `Vec` is a Hyperedge,
where each element within is contained vertex.

In the case of this program, we use a `HashSet` to represent elements bounded
by a Hyperedge. This is because a `HashSet` will non-relationally bound each
element (each element has O(1) lookup speed, and lookups do not require relation
to other elements within the `HashSet`), whereas a `Vec` holds some form of
relation due to its indexed nature.

### Hypergraph

A Hypergraph is a collection of Hyperedges! It can be thought of as one hierarchical
level above the Hyperedges within.

An example of a Hypergraph would be a `HashMap`, with each `key` as a Hyperedge,
and each `value` being the vertex/vertices bounded by that Hyperedge! So if we had
`String`s as `key`s, each `value` could be a `Vec<some item>`.

## Design Overview

The problem space we seek to explore regards mistyped entries on a keyboard. Based
on the physical proximity of keyboard keys to each other, it is more likely that
when a user types an unintended letter, that their intended letter is one that
appears adjacent to the one typed `(<citation needed>)`

To explore this concept, we create a `hyperedge` for each letter on the keyboard,
where the entries within each `hyperedge` are the related letters adjacent to full
letter. These are stored within a `HashMap` for ease of lookup; this `HashMap` is
a `hypergraph` of adjacent letters.

As an example lookup, a user who types the letter `A` will receive the letters
`'Q', 'W', 'S', 'Z'` back.

We store an existing dictionary within a `trie` data structure. A `trie` is used
here for efficiency of space and time; it excels at storing redundant prefixed
data (in our use case, words from a dictionary, which share variable prefixes
with other entries from the dictionary).

We use this `trie` to perform `incremental search`es. Each `incremental search`
will _only_ query the `trie` at its next depth. In other words, performing an
`incremental search` will do a validity comparison against the children of our
'current' `node`. In the case of a valid comparison, the `incremental search` will
step into that `node`, and update that node as the new 'current' `node`.

## Design Implementation

This application seeks to unify these disparate ideas into one cohesive solution.

We first create our `trie`, populated with US English dictionary words.

- Upon the first `letter` of input, we lookup each adjacent `letter`
- For each of these letters (input _and_ adjacent), we create a new
  `incremental search` on our `trie`
  - Passing each `letter` to their own `incremental search`
- Each of these `incremental search`es are then combined
  - with their associated `letter`
  - _Along with_ a `counter`
    - Which is set to `0` for the `letter` the user typed
    - And `1` for each of the adjacent `letter`s
- These results are then collected as entries within a `HashMap`

Now, we have a `HashMap` of `incremental search`es for starting `node`s.

- Upon each subsequent `letter` of input, we lookup each adjacent `letter`
- For **each** of these `letter`s
  - We perform one further step of `incremental search`
    - Any valid results are combined in the form `(word_so_far, inc_search, num_adj_swaps)`
    - Any invalid results are discarded
- All valid results are then collected into a new `HashMap`, which represents
  the current valid `node`s at this depth within our `trie`

These steps are performed until either:

- We reach the end of the provided `word`
- We run out of valid `node`s
  - Which represents "a string that do not appear within our dictionary"

Suggesting we reach the end of our `word` and have a nonzero amount of valid
`node`s, we `sort` our current `node` list according to the least amount of
`adjacent letters` used, and print the results!

Entries that share the number of `adjacent letters` are printed in a random
order within their group.

## Particular Course Goals

### CSC 592 - Information Retrieval

Through the use of this Adjacency Hypergraph, we modify word autocomplete
functionality with slight semantic autocorrection with more information from our
input domain.

In considering adjacent letters on a US English keyboard layout, we
widen the scope of accepted inputs for user words based on the real-world interaction
potential of users mistakenly typing a letter with high proximity.

### CSC 546 - Algorithms for Big Data

The purpose of this project within the scope of this course is in trying to be _efficient_.

Typically, an autocomplete functionality will increase the scope of its edit distance
exponentially. This is because for each additional letter, it has to consider an
exponentially larger amount of edits that could occur within the word (whether `swapping`
elements, `deleting`, `inserting`, or `replacing`). These potential edits can quickly
cumbersome to the scope of the program.`(<citation needed>)`

By making use of adjacent `hyperedges` at each step, we are instead expanding the
lookup branches within _initial_ steps, but then _reducing_ the branches as our
word continues. This is because we don't consider `insertions`, `deletions`,
or `swapping` within a word; the `adjacency hyperedge` we consider at each step
can be considered a very limited pool of `replacement`.

With this being the case, the program should still maintain reasonable limits, based
on the fact that many `hyperedge` subtrees will be nonstarters. As an example, a
user entering the letter `A` generates potentials for the letters `'Q', 'W', 'S',
'Z'`, but the letter `Z` doesn't occur often in the US English dictionary, so in
most cases it would fail to generate a corresponding lookup.
