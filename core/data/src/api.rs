use std::error::Error;
use std::future::Future;

use crate::dto::BendingBuddyResponseItem;

const CHARACTERS_PATH: &str = "characters";

/// Asks for every match in one page: without a page size the server cuts off the answer,
/// for a search by name as well as for the full list.
const CHARACTERS_PER_PAGE: u32 = 1000;

/// The character requests of the remote API. A failed request returns its error.
pub trait BendingBuddyApi {
    fn get_all_bending_buddies(
        &self,
    ) -> impl Future<Output = Result<Vec<BendingBuddyResponseItem>, Box<dyn Error + Send + Sync>>> + Send;

    fn get_bending_buddy_by_name(
        &self,
        bending_buddy_name: &str,
    ) -> impl Future<Output = Result<Vec<BendingBuddyResponseItem>, Box<dyn Error + Send + Sync>>> + Send;
}

#[derive(Clone)]
pub struct BendingBuddyApiImpl {
    client: reqwest::Client,
    base_url: String,
}

impl BendingBuddyApiImpl {
    /// Creates the API for `base_url`, which must end with `/` so that request paths
    /// resolve beneath it.
    pub fn new(client: reqwest::Client, base_url: String) -> Self {
        Self { client, base_url }
    }
}

impl BendingBuddyApi for BendingBuddyApiImpl {
    async fn get_all_bending_buddies(
        &self,
    ) -> Result<Vec<BendingBuddyResponseItem>, Box<dyn Error + Send + Sync>> {
        Ok(self
            .client
            .get(format!("{}{}", self.base_url, CHARACTERS_PATH))
            .query(&[("perPage", CHARACTERS_PER_PAGE)])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?)
    }

    async fn get_bending_buddy_by_name(
        &self,
        bending_buddy_name: &str,
    ) -> Result<Vec<BendingBuddyResponseItem>, Box<dyn Error + Send + Sync>> {
        Ok(self
            .client
            .get(format!("{}{}", self.base_url, CHARACTERS_PATH))
            .query(&[("name", bending_buddy_name)])
            .query(&[("perPage", CHARACTERS_PER_PAGE)])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?)
    }
}
