pub mod usecase;

#[derive(Clone, Debug, PartialEq)]
pub struct BendingBuddyEntity {
    pub name: String,
    pub photo_url: String,
    pub affiliation: String,
}
