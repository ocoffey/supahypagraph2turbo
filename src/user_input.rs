use crate::hyperedges::ADJACENTLOWER;

#[derive(Clone)]
pub struct UserInput {
    typed: char,
    adjacent: Vec<char>,
    uppercase: bool
}

impl UserInput {
    pub fn from_char(mut typed: char) -> UserInput {
        if !typed.is_ascii_alphabetic() {
            panic!("Throw the plate against the wall, it's *OVER*");
        }
        let uppercase = typed.is_uppercase();
        typed.make_ascii_lowercase();
        UserInput {
            typed,
            adjacent: ADJACENTLOWER.get(&typed).unwrap().clone(),
            uppercase
        }
    }

    pub fn get_typed(&self) -> char {
        self.typed
    }

    pub fn get_typed_case(&self) -> char {
        match self.uppercase {
            true => self.typed.to_ascii_uppercase(),
            false => self.typed,
        }
    }

    pub fn get_adjacent(&self) -> Vec<char> {
        self.adjacent.clone()
    }

    pub fn get_adjacent_case(&self) -> Vec<char> {
        match self.uppercase {
            true => self.adjacent.iter().map(|letter| letter.to_ascii_uppercase()).collect(),
            false => self.adjacent.clone()
        }
    }

    pub fn get_all(&self) -> Vec<char> {
        vec![self.typed]
            .into_iter()
            .chain(self.adjacent.clone())
            .collect()
    }

    pub fn is_uppercase(&self) -> bool {
        self.uppercase
    }
}
