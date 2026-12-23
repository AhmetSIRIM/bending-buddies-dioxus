use std::error::Error;
use std::io;
use std::sync::Arc;

use core_data::dto::BendingBuddyResponseItem;
use core_domain::entity::BendingBuddyEntity;

pub const SAMPLE_RESPONSE_FOR_GET_ALL_BENDING_BUDDIES: &str =
    include_str!("../fixtures/BendingBuddyResponse.JSON");
pub const GET_ALL_BENDING_BUDDIES_PATH: &str = "/characters?perPage=1000";
pub const SAMPLE_RESPONSE_FOR_GET_BENDING_BUDDY_BY_NAME_WITH_KORRA_INPUT: &str =
    include_str!("../fixtures/BendingBuddyResponseReturnByKorraParameter.JSON");
pub const GET_BENDING_BUDDY_BY_NAME_PATH_WITH_KORRA_INPUT: &str =
    "/characters?name=Korra&perPage=1000";
pub const KORRA_PARAMETER: &str = "Korra";

pub fn sample_bending_buddy_response_item() -> BendingBuddyResponseItem {
    BendingBuddyResponseItem {
        affiliation: Some("Team Avatar".to_string()),
        allies: None,
        enemies: None,
        id: None,
        name: Some(KORRA_PARAMETER.to_string()),
        photo_url: Some("https://images.example/korra.png".to_string()),
    }
}

/// [`sample_bending_buddy_response_item`] as the domain layer sees it.
pub fn sample_bending_buddy_entity() -> BendingBuddyEntity {
    BendingBuddyEntity {
        name: KORRA_PARAMETER.to_string(),
        image_url: "https://images.example/korra.png".to_string(),
        affiliation: "Team Avatar".to_string(),
    }
}

pub fn sample_unknown_error_exception() -> Arc<dyn Error + Send + Sync> {
    Arc::new(io::Error::other("An unknown error occurred"))
}
