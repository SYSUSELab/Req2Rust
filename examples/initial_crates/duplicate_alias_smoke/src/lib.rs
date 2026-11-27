use std::collections::HashSet;

pub struct Options {
    seen: HashSet<char>,
}

impl Options {
    pub fn new() -> Self {
        Self {
            seen: HashSet::new(),
        }
    }

    pub fn add(&mut self, short: char) -> Result<(), String> {
        // BUG for smoke: accepts duplicate aliases.
        self.seen.insert(short);
        Ok(())
    }
}
