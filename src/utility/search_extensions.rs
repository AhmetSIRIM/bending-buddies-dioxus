pub trait SearchExtensions {
    /// Whether the text has at least `bottom_bound` characters.
    fn ok_with(&self, bottom_bound: usize) -> bool;
}

impl SearchExtensions for str {
    fn ok_with(&self, bottom_bound: usize) -> bool {
        self.chars().count() >= bottom_bound
    }
}
