pub mod usecase;

#[derive(Clone, Debug, PartialEq)]
pub struct BendingBuddyEntity {
    pub name: String,
    pub image_url: String,
    pub affiliation: String,
}
