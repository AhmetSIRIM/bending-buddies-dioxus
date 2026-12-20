use std::error::Error;

use bending_buddies::data::api::BendingBuddyApi;
use bending_buddies::data::dto::BendingBuddyResponseItem;
use bending_buddies::data::source::{RemoteDataSource, RemoteDataSourceImpl};
use bending_buddies::data::NetworkResponseState;

use crate::test_constant::sample_bending_buddy_item;

/// Answers every request with the list it was built with.
struct StubBendingBuddyApi {
    bending_buddies: Option<Vec<BendingBuddyResponseItem>>,
}

impl BendingBuddyApi for StubBendingBuddyApi {
    async fn get_all_bending_buddies(
        &self,
    ) -> Result<Option<Vec<BendingBuddyResponseItem>>, Box<dyn Error + Send + Sync>> {
        Ok(self.bending_buddies.clone())
    }

    async fn get_bending_buddy_by_name(
        &self,
        _bending_buddy_name: &str,
    ) -> Result<Option<Vec<BendingBuddyResponseItem>>, Box<dyn Error + Send + Sync>> {
        Ok(self.bending_buddies.clone())
    }
}

#[tokio::test]
async fn when_get_all_bending_buddies_return_state_is_success() {
    let bending_buddy_api_for_test = StubBendingBuddyApi {
        bending_buddies: Some(vec![sample_bending_buddy_item()]),
    };
    let remote_data_source_impl_for_test = RemoteDataSourceImpl::new(bending_buddy_api_for_test);

    let response = remote_data_source_impl_for_test
        .get_all_bending_buddies()
        .await;

    assert!(matches!(response, NetworkResponseState::Success(_)));
}
