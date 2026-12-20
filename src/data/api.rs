use std::error::Error;
use std::future::Future;

use crate::data::dto::BendingBuddyResponseItem;

pub const CHARACTERS_PATH: &str = "characters";

/// The all-characters request, sent as written: `NUMBER` is a literal placeholder, not a
/// number. Observed server behaviour: this query returns the full list, where the bare
/// `CHARACTERS_PATH` returns 20 items.
pub const ALL_CHARACTERS_PATH: &str = "characters?perPage=NUMBER&page=NUMBER";

/// The character requests of the remote API. A failed request returns its error.
pub trait BendingBuddyApi {
    fn get_all_bending_buddies(
        &self,
    ) -> impl Future<
        Output = Result<Option<Vec<BendingBuddyResponseItem>>, Box<dyn Error + Send + Sync>>,
    > + Send;

    fn get_bending_buddy_by_name(
        &self,
        bending_buddy_name: &str,
    ) -> impl Future<
        Output = Result<Option<Vec<BendingBuddyResponseItem>>, Box<dyn Error + Send + Sync>>,
    > + Send;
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
    ) -> Result<Option<Vec<BendingBuddyResponseItem>>, Box<dyn Error + Send + Sync>> {
        Ok(self
            .client
            .get(format!("{}{}", self.base_url, ALL_CHARACTERS_PATH))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?)
    }

    async fn get_bending_buddy_by_name(
        &self,
        bending_buddy_name: &str,
    ) -> Result<Option<Vec<BendingBuddyResponseItem>>, Box<dyn Error + Send + Sync>> {
        Ok(self
            .client
            .get(format!("{}{}", self.base_url, CHARACTERS_PATH))
            .query(&[("name", bending_buddy_name)])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?)
    }
}
