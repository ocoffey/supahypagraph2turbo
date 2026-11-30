use std::sync::LazyLock;
use rustc_hash::FxHashMap;

// This is efficient, but should these edges be stored within the Trie itself?
// Instead of holding particular letters at each stage, the Trie could the hyperedge
// related to the letter of input
// This might be more memory but could possibly help with lookups
//
// If done this way, they really should be Arc or something

// Each HyperEdge set is stored within a `Vec` instead of a `HashSet`
// because the elements bounded by each hyperedge will be used
// exhaustively (we donb'T need to perform lookups within the hyperedge
// elements; we just need them all returned)
pub static ADJACENTLETTERS: LazyLock<FxHashMap<u8, Vec<u8>>> = LazyLock::new(||
    {
        let mut temp: FxHashMap<u8, Vec<u8>> = FxHashMap::default();
        temp.insert(b'A', Vec::from([b'Q',b'W',b'S',b'Z']));
        temp.insert(b'B', Vec::from([b'V',b'G',b'H',b'N']));
        temp.insert(b'C', Vec::from([b'X',b'D',b'F',b'V']));
        temp.insert(b'D', Vec::from([b'E',b'R',b'F',b'C',b'X',b'S']));
        temp.insert(b'E', Vec::from([b'R',b'D',b'S',b'W']));
        temp.insert(b'F', Vec::from([b'R',b'T',b'G',b'V',b'C',b'D']));
        temp.insert(b'G', Vec::from([b'T',b'Y',b'H',b'B',b'V',b'F']));
        temp.insert(b'H', Vec::from([b'Y',b'U',b'J',b'N',b'B',b'G']));
        temp.insert(b'I', Vec::from([b'O',b'K',b'J',b'U']));
        temp.insert(b'J', Vec::from([b'U',b'I',b'K',b'M',b'N',b'H']));
        temp.insert(b'K', Vec::from([b'I',b'O',b'L',b'M',b'J']));
        temp.insert(b'L', Vec::from([b'K',b'O',b'P']));
        temp.insert(b'M', Vec::from([b'N',b'J',b'K']));
        temp.insert(b'N', Vec::from([b'B',b'H',b'J',b'M']));
        temp.insert(b'O', Vec::from([b'P',b'L',b'K',b'I']));
        temp.insert(b'P', Vec::from([b'L',b'O']));
        temp.insert(b'Q', Vec::from([b'W',b'A']));
        temp.insert(b'R', Vec::from([b'T',b'F',b'D',b'E']));
        temp.insert(b'S', Vec::from([b'W',b'E',b'D',b'X',b'Z',b'A']));
        temp.insert(b'T', Vec::from([b'Y',b'G',b'F',b'R']));
        temp.insert(b'U', Vec::from([b'I',b'J',b'H',b'Y']));
        temp.insert(b'V', Vec::from([b'C',b'F',b'G',b'B']));
        temp.insert(b'W', Vec::from([b'E',b'S',b'A',b'Q']));
        temp.insert(b'X', Vec::from([b'Z',b'S',b'D',b'C']));
        temp.insert(b'Y', Vec::from([b'U',b'H',b'G',b'T']));
        temp.insert(b'Z', Vec::from([b'A',b'S',b'X']));
        temp
    }
);
