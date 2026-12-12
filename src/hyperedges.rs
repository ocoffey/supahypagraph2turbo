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
// exhaustively (we don'T need to perform lookups within the hyperedge
// elements; we just need them all returned)
pub static ADJACENTUPPER: LazyLock<FxHashMap<char, Vec<char>>> = LazyLock::new(||
    {
        let mut temp: FxHashMap<char, Vec<char>> = FxHashMap::default();
        temp.insert('A', Vec::from(['Q','W','S','Z']));
        temp.insert('B', Vec::from(['V','G','H','N']));
        temp.insert('C', Vec::from(['X','D','F','V']));
        temp.insert('D', Vec::from(['E','R','F','C','X','S']));
        temp.insert('E', Vec::from(['R','D','S','W']));
        temp.insert('F', Vec::from(['R','T','G','V','C','D']));
        temp.insert('G', Vec::from(['T','Y','H','B','V','F']));
        temp.insert('H', Vec::from(['Y','U','J','N','B','G']));
        temp.insert('I', Vec::from(['O','K','J','U']));
        temp.insert('J', Vec::from(['U','I','K','M','N','H']));
        temp.insert('K', Vec::from(['I','O','L','M','J']));
        temp.insert('L', Vec::from(['K','O','P']));
        temp.insert('M', Vec::from(['N','J','K']));
        temp.insert('N', Vec::from(['B','H','J','M']));
        temp.insert('O', Vec::from(['P','L','K','I']));
        temp.insert('P', Vec::from(['L','O']));
        temp.insert('Q', Vec::from(['W','A']));
        temp.insert('R', Vec::from(['T','F','D','E']));
        temp.insert('S', Vec::from(['W','E','D','X','Z','A']));
        temp.insert('T', Vec::from(['Y','G','F','R']));
        temp.insert('U', Vec::from(['I','J','H','Y']));
        temp.insert('V', Vec::from(['C','F','G','B']));
        temp.insert('W', Vec::from(['E','S','A','Q']));
        temp.insert('X', Vec::from(['Z','S','D','C']));
        temp.insert('Y', Vec::from(['U','H','G','T']));
        temp.insert('Z', Vec::from(['A','S','X']));
        temp
    }
);

pub static ADJACENTLOWER: LazyLock<FxHashMap<char, Vec<char>>> = LazyLock::new(||
    {
        let mut temp: FxHashMap<char, Vec<char>> = FxHashMap::default();
        temp.insert('a', Vec::from(['q','w','s','z']));
        temp.insert('b', Vec::from(['v','g','h','n']));
        temp.insert('c', Vec::from(['x','d','f','v']));
        temp.insert('d', Vec::from(['e','r','f','c','x','s']));
        temp.insert('e', Vec::from(['r','d','s','w']));
        temp.insert('f', Vec::from(['r','t','g','v','c','d']));
        temp.insert('g', Vec::from(['t','y','h','b','v','f']));
        temp.insert('h', Vec::from(['y','u','j','n','b','g']));
        temp.insert('i', Vec::from(['o','k','j','u']));
        temp.insert('j', Vec::from(['u','i','k','m','n','h']));
        temp.insert('k', Vec::from(['i','o','l','m','j']));
        temp.insert('l', Vec::from(['k','o','p']));
        temp.insert('m', Vec::from(['n','j','k']));
        temp.insert('n', Vec::from(['b','h','j','m']));
        temp.insert('o', Vec::from(['p','l','k','i']));
        temp.insert('p', Vec::from(['l','o']));
        temp.insert('q', Vec::from(['w','a']));
        temp.insert('r', Vec::from(['t','f','d','e']));
        temp.insert('s', Vec::from(['w','e','d','x','z','a']));
        temp.insert('t', Vec::from(['y','g','f','r']));
        temp.insert('u', Vec::from(['i','j','h','y']));
        temp.insert('v', Vec::from(['c','f','g','b']));
        temp.insert('w', Vec::from(['e','s','a','q']));
        temp.insert('x', Vec::from(['z','s','d','c']));
        temp.insert('y', Vec::from(['u','h','g','t']));
        temp.insert('z', Vec::from(['a','s','x']));
        temp
    }
);

/*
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
*/
