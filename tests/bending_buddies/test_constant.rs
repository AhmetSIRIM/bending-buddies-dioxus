use std::error::Error;
use std::io;
use std::sync::Arc;

use bending_buddies::data::dto::BendingBuddyResponseItem;

pub const SAMPLE_RESPONSE_FOR_GET_ALL_BENDING_BUDDIES: &str =
    include_str!("../fixtures/BendingBuddyResponse.JSON");
pub const GET_ALL_BENDING_BUDDIES_PATH: &str = "/characters?perPage=NUMBER&page=NUMBER";
pub const SAMPLE_RESPONSE_FOR_GET_BENDING_BUDDY_BY_NAME_WITH_KORRA_INPUT: &str =
    include_str!("../fixtures/BendingBuddyResponseReturnByKorraParameter.JSON");
pub const GET_BENDING_BUDDY_BY_NAME_PATH_WITH_KORRA_INPUT: &str = "/characters?name=Korra";
pub const KORRA_PARAMETER: &str = "Korra";

pub fn sample_bending_buddy_response_item() -> BendingBuddyResponseItem {
    BendingBuddyResponseItem {
        affiliation: None,
        allies: None,
        enemies: None,
        id: None,
        name: Some(KORRA_PARAMETER.to_string()),
        photo_url: None,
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
