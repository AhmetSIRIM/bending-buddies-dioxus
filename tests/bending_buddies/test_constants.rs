pub const SAMPLE_RESPONSE_FOR_GET_ALL_BENDING_BUDDIES: &str =
    include_str!("../fixtures/BendingBuddyResponse.JSON");
pub const GET_ALL_BENDING_BUDDIES_PATH: &str = "/characters?perPage=NUMBER&page=NUMBER";
pub const SAMPLE_RESPONSE_FOR_GET_BENDING_BUDDY_BY_NAME_WITH_KORRA_INPUT: &str =
    include_str!("../fixtures/BendingBuddyResponseComeByKorraParameter.JSON");
pub const GET_BENDING_BUDDY_BY_NAME_PATH_WITH_KORRA_INPUT: &str = "/characters?name=Korra";
pub const KORRA_PARAMETER: &str = "Korra";
