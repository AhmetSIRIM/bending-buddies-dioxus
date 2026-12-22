use std::error::Error;
use std::io;
use std::sync::Arc;

use core_domain::entity::BendingBuddyEntity;

pub const KORRA_PARAMETER: &str = "Korra";

pub fn sample_bending_buddy_entity() -> BendingBuddyEntity {
    BendingBuddyEntity {
        name: KORRA_PARAMETER.to_string(),
        image_url: "https://vignette.wikia.nocookie.net/avatar/images/c/ca/Korra.png/revision/latest?cb=20150406235047".to_string(),
        affiliation: " Fire Ferrets (formerly) Southern Water Tribe Tarrlok's task force (formerly) Team Avatar".to_string(),
    }
}

/// The state a stub emits after `Loading`.
#[derive(Clone, Copy)]
pub enum NetworkResponseStateEnumForTest {
    Error,
    Success,
    Loading,
}

pub fn sample_unknown_error_exception() -> Arc<dyn Error + Send + Sync> {
    Arc::new(io::Error::other("An unknown error occurred"))
}
