use core_common::NetworkResponseState;
use core_domain::usecase::GetAllBendingBuddiesUseCase;

use crate::domain_test_constant::NetworkResponseStateEnumForTest;
use crate::usecase::stub_get_all_bending_buddies_use_case::StubGetAllBendingBuddiesUseCase;

/// Loading state test of get_all_bending_buddies_use_case
#[tokio::test]
async fn when_loading_state_is_expected_from_get_all_bending_buddies_use_case() {
    let stub_get_all_bending_buddies_use_case = StubGetAllBendingBuddiesUseCase::new();

    let mut states = Vec::new();
    stub_get_all_bending_buddies_use_case
        .invoke(&mut |state| states.push(state))
        .await;

    assert!(matches!(states[..], [NetworkResponseState::Loading, ..]));
}

/// Success state test of get_all_bending_buddies_use_case
#[tokio::test]
async fn when_success_state_is_expected_from_get_all_bending_buddies_use_case() {
    let mut stub_get_all_bending_buddies_use_case = StubGetAllBendingBuddiesUseCase::new();
    stub_get_all_bending_buddies_use_case
        .set_network_response_state_for_test(NetworkResponseStateEnumForTest::Success);

    let mut states = Vec::new();
    stub_get_all_bending_buddies_use_case
        .invoke(&mut |state| states.push(state))
        .await;

    assert!(matches!(
        states[..],
        [
            NetworkResponseState::Loading,
            NetworkResponseState::Success(_)
        ]
    ));
}

/// Error state test of get_all_bending_buddies_use_case
#[tokio::test]
async fn when_error_state_is_expected_from_get_all_bending_buddies_use_case() {
    let mut stub_get_all_bending_buddies_use_case = StubGetAllBendingBuddiesUseCase::new();
    stub_get_all_bending_buddies_use_case
        .set_network_response_state_for_test(NetworkResponseStateEnumForTest::Error);

    let mut states = Vec::new();
    stub_get_all_bending_buddies_use_case
        .invoke(&mut |state| states.push(state))
        .await;

    assert!(matches!(
        states[..],
        [
            NetworkResponseState::Loading,
            NetworkResponseState::Error(_)
        ]
    ));
}
