pub trait SearchExtensions {
    /// Whether the text has at least `bottom_bound` characters.
    fn is_length_greater_or_equal_to(&self, bottom_bound: usize) -> bool;

    /// The text up to its first space, with surrounding whitespace trimmed.
    fn trim_whitespace_after_space(&self) -> String;
}

impl SearchExtensions for str {
    fn is_length_greater_or_equal_to(&self, bottom_bound: usize) -> bool {
        self.chars().count() >= bottom_bound
    }

    fn trim_whitespace_after_space(&self) -> String {
        match self.find(' ') {
            Some(space_index) => &self[..space_index],
            None => self,
        }
        .trim()
        .to_string()
    }
}
