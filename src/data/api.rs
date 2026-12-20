use crate::data::dto::BendingBuddyResponse;

pub const CHARACTERS_PATH: &str = "characters";

pub struct BendingBuddyApi {
    client: reqwest::Client,
    base_url: String,
}

impl BendingBuddyApi {
    /// Creates the API for `base_url`, which must end with `/` so that request paths
    /// resolve beneath it.
    pub fn new(client: reqwest::Client, base_url: String) -> Self {
        Self { client, base_url }
    }

    pub async fn get_all_bending_buddies(&self) -> Result<BendingBuddyResponse, reqwest::Error> {
        self.client
            .get(format!("{}{}", self.base_url, CHARACTERS_PATH))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }
}
