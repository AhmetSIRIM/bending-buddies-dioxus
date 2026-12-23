use core_common::NetworkResponseState;
use core_data::di::mapper::provide_bending_buddy_list_mapper;
use core_data::di::repository::provide_bending_buddy_repository;
use core_data::dto::BendingBuddyResponseItem;
use core_data::source::RemoteDataSource;
use core_domain::repository::BendingBuddyRepository;

use crate::data_test_constant::{
    sample_bending_buddy_entity, sample_bending_buddy_response_item,
    sample_unknown_error_exception, KORRA_PARAMETER,
};

/// Answers the all-characters request, and the by-name request for
/// `bending_buddy_name` only, with `bending_buddies`. Any other name fails.
struct StubRemoteDataSource {
    bending_buddy_name: &'static str,
    bending_buddies: Vec<BendingBuddyResponseItem>,
}

impl RemoteDataSource for StubRemoteDataSource {
    async fn get_all_bending_buddies(&self) -> NetworkResponseState<Vec<BendingBuddyResponseItem>> {
        NetworkResponseState::Success(self.bending_buddies.clone())
    }

    async fn get_bending_buddy_by_name(
        &self,
        bending_buddy_name: &str,
    ) -> NetworkResponseState<Vec<BendingBuddyResponseItem>> {
        if bending_buddy_name == self.bending_buddy_name {
            NetworkResponseState::Success(self.bending_buddies.clone())
        } else {
            NetworkResponseState::Error(sample_unknown_error_exception())
        }
    }
}

/// Fails every request.
struct SaboteurRemoteDataSource;

impl RemoteDataSource for SaboteurRemoteDataSource {
    async fn get_all_bending_buddies(&self) -> NetworkResponseState<Vec<BendingBuddyResponseItem>> {
        NetworkResponseState::Error(sample_unknown_error_exception())
    }

    async fn get_bending_buddy_by_name(
        &self,
        _bending_buddy_name: &str,
    ) -> NetworkResponseState<Vec<BendingBuddyResponseItem>> {
        NetworkResponseState::Error(sample_unknown_error_exception())
    }
}

fn stub_remote_data_source() -> StubRemoteDataSource {
    StubRemoteDataSource {
        bending_buddy_name: KORRA_PARAMETER,
        bending_buddies: vec![sample_bending_buddy_response_item()],
    }
}

/// The repository the app runs with, over a test data source.
fn set_up_bending_buddy_repository(
    remote_data_source: impl RemoteDataSource,
) -> impl BendingBuddyRepository {
    provide_bending_buddy_repository(remote_data_source, provide_bending_buddy_list_mapper())
}

/// Loading state test of get_all_bending_buddies function
#[tokio::test]
async fn when_loading_state_is_expected_from_get_all_bending_buddies() {
    let bending_buddy_repository_for_test =
        set_up_bending_buddy_repository(stub_remote_data_source());

    let mut states = Vec::new();
    bending_buddy_repository_for_test
        .get_all_bending_buddies(&mut |state| states.push(state))
        .await;

    assert!(matches!(states[..], [NetworkResponseState::Loading, ..]));
}

/// Success state test of get_all_bending_buddies function
#[tokio::test]
async fn when_success_state_is_expected_from_get_all_bending_buddies() {
    let bending_buddy_repository_for_test =
        set_up_bending_buddy_repository(stub_remote_data_source());

    let mut states = Vec::new();
    bending_buddy_repository_for_test
        .get_all_bending_buddies(&mut |state| states.push(state))
        .await;

    assert_eq!(
        states,
        [
            NetworkResponseState::Loading,
            NetworkResponseState::Success(vec![sample_bending_buddy_entity()])
        ]
    );
}

/// Error state test of get_all_bending_buddies function
#[tokio::test]
async fn when_error_state_is_expected_from_get_all_bending_buddies() {
    let bending_buddy_repository_for_test =
        set_up_bending_buddy_repository(SaboteurRemoteDataSource);

    let mut states = Vec::new();
    bending_buddy_repository_for_test
        .get_all_bending_buddies(&mut |state| states.push(state))
        .await;

    assert!(matches!(
        states[..],
        [
            NetworkResponseState::Loading,
            NetworkResponseState::Error(_)
        ]
    ));
}

/// Loading state test of get_bending_buddy_by_name function with Korra input
#[tokio::test]
async fn when_loading_state_is_expected_from_get_bending_buddy_by_name_with_korra_input() {
    let bending_buddy_repository_for_test =
        set_up_bending_buddy_repository(stub_remote_data_source());

    let mut states = Vec::new();
    bending_buddy_repository_for_test
        .get_bending_buddy_by_name(KORRA_PARAMETER, &mut |state| states.push(state))
        .await;

    assert!(matches!(states[..], [NetworkResponseState::Loading, ..]));
}

/// Success state test of get_bending_buddy_by_name function with Korra input
#[tokio::test]
async fn when_success_state_is_expected_from_get_bending_buddy_by_name_with_korra_input() {
    let bending_buddy_repository_for_test =
        set_up_bending_buddy_repository(stub_remote_data_source());

    let mut states = Vec::new();
    bending_buddy_repository_for_test
        .get_bending_buddy_by_name(KORRA_PARAMETER, &mut |state| states.push(state))
        .await;

    assert_eq!(
        states,
        [
            NetworkResponseState::Loading,
            NetworkResponseState::Success(vec![sample_bending_buddy_entity()])
        ]
    );
}

/// Error state test of get_bending_buddy_by_name function with Korra input
#[tokio::test]
async fn when_error_state_is_expected_from_get_bending_buddy_by_name_with_korra_input() {
    let bending_buddy_repository_for_test =
        set_up_bending_buddy_repository(SaboteurRemoteDataSource);

    let mut states = Vec::new();
    bending_buddy_repository_for_test
        .get_bending_buddy_by_name(KORRA_PARAMETER, &mut |state| states.push(state))
        .await;

    assert!(matches!(
        states[..],
        [
            NetworkResponseState::Loading,
            NetworkResponseState::Error(_)
        ]
    ));
}
