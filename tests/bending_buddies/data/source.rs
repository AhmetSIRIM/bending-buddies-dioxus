use std::error::Error;
use std::io;

use bending_buddies::data::api::BendingBuddyApi;
use bending_buddies::data::dto::BendingBuddyResponseItem;
use bending_buddies::data::source::{RemoteDataSource, RemoteDataSourceImpl};
use bending_buddies::data::NetworkResponseState;

use crate::test_constant::{sample_bending_buddy_response_item, KORRA_PARAMETER};

/// Answers the all-characters request, and the by-name request for
/// `bending_buddy_name` only, with `bending_buddies`. Any other name fails.
struct StubBendingBuddyApi {
    bending_buddy_name: &'static str,
    bending_buddies: Vec<BendingBuddyResponseItem>,
}

impl BendingBuddyApi for StubBendingBuddyApi {
    async fn get_all_bending_buddies(
        &self,
    ) -> Result<Vec<BendingBuddyResponseItem>, Box<dyn Error + Send + Sync>> {
        Ok(self.bending_buddies.clone())
    }

    async fn get_bending_buddy_by_name(
        &self,
        bending_buddy_name: &str,
    ) -> Result<Vec<BendingBuddyResponseItem>, Box<dyn Error + Send + Sync>> {
        if bending_buddy_name == self.bending_buddy_name {
            Ok(self.bending_buddies.clone())
        } else {
            Err(io::Error::other(format!("no response for {bending_buddy_name:?}")).into())
        }
    }
}

/// Fails every request.
struct SaboteurBendingBuddyApi;

impl BendingBuddyApi for SaboteurBendingBuddyApi {
    async fn get_all_bending_buddies(
        &self,
    ) -> Result<Vec<BendingBuddyResponseItem>, Box<dyn Error + Send + Sync>> {
        Err(io::Error::other("sabotaged request").into())
    }

    async fn get_bending_buddy_by_name(
        &self,
        _bending_buddy_name: &str,
    ) -> Result<Vec<BendingBuddyResponseItem>, Box<dyn Error + Send + Sync>> {
        Err(io::Error::other("sabotaged request").into())
    }
}

fn remote_data_source_with_sample_response() -> RemoteDataSourceImpl<StubBendingBuddyApi> {
    RemoteDataSourceImpl::new(StubBendingBuddyApi {
        bending_buddy_name: KORRA_PARAMETER,
        bending_buddies: vec![sample_bending_buddy_response_item()],
    })
}

/// Success path test of get_all_bending_buddies function of RemoteDataSourceImpl
#[tokio::test]
async fn when_get_all_bending_buddies_pass_the_try_block() {
    let remote_data_source_impl_for_test = remote_data_source_with_sample_response();

    let response = remote_data_source_impl_for_test
        .get_all_bending_buddies()
        .await;

    assert!(matches!(response, NetworkResponseState::Success(_)));
}

/// Error path test of get_all_bending_buddies function of RemoteDataSourceImpl
#[tokio::test]
async fn when_get_all_bending_buddies_can_not_pass_the_try_block() {
    let remote_data_source_impl_for_test = RemoteDataSourceImpl::new(SaboteurBendingBuddyApi);

    let response = remote_data_source_impl_for_test
        .get_all_bending_buddies()
        .await;

    assert!(matches!(response, NetworkResponseState::Error(_)));
}

/// Success path test of get_bending_buddy_by_name function of RemoteDataSourceImpl with Korra input
#[tokio::test]
async fn when_get_bending_buddy_by_name_with_korra_input_pass_the_try_block() {
    let remote_data_source_impl_for_test = remote_data_source_with_sample_response();

    let response = remote_data_source_impl_for_test
        .get_bending_buddy_by_name(KORRA_PARAMETER)
        .await;

    assert!(matches!(response, NetworkResponseState::Success(_)));
}

/// Error path test of get_bending_buddy_by_name function of RemoteDataSourceImpl with Korra input
#[tokio::test]
async fn when_get_bending_buddy_by_name_with_korra_input_can_not_pass_the_try_block() {
    let remote_data_source_impl_for_test = RemoteDataSourceImpl::new(SaboteurBendingBuddyApi);

    let response = remote_data_source_impl_for_test
        .get_bending_buddy_by_name(KORRA_PARAMETER)
        .await;

    assert!(matches!(response, NetworkResponseState::Error(_)));
}
