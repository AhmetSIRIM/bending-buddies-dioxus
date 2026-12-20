use crate::data::api::BendingBuddyApiImpl;

pub const BASE_URL: &str = "https://last-airbender-api.fly.dev/api/v1/";

pub fn provide_bending_buddy_api() -> Result<BendingBuddyApiImpl, reqwest::Error> {
    let client = reqwest::Client::builder().build()?;
    Ok(BendingBuddyApiImpl::new(client, BASE_URL.to_string()))
}
