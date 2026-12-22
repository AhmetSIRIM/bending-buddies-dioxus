use core_common::NetworkResponseState;
use core_domain::usecase::GetBendingBuddyByNameUseCase;

use crate::domain_test_constant::{NetworkResponseStateEnumForTest, KORRA_PARAMETER};
use crate::usecase::stub_get_bending_buddy_by_name_use_case::StubGetBendingBuddyByNameUseCase;

/// Loading state test of get_bending_buddy_by_name_use_case with Korra input
#[tokio::test]
async fn when_loading_state_is_expected_from_get_bending_buddy_by_name_use_case_with_korra_input() {
    let stub_get_bending_buddy_by_name_use_case = StubGetBendingBuddyByNameUseCase::new();

    let mut states = Vec::new();
    stub_get_bending_buddy_by_name_use_case
        .invoke(KORRA_PARAMETER, &mut |state| states.push(state))
        .await;

    assert!(matches!(states[..], [NetworkResponseState::Loading, ..]));
}

/// Success state test of get_bending_buddy_by_name_use_case with Korra input
#[tokio::test]
async fn when_success_state_is_expected_from_get_bending_buddy_by_name_use_case_with_korra_input() {
    let mut stub_get_bending_buddy_by_name_use_case = StubGetBendingBuddyByNameUseCase::new();
    stub_get_bending_buddy_by_name_use_case
        .set_network_response_state_for_test(NetworkResponseStateEnumForTest::Success);

    let mut states = Vec::new();
    stub_get_bending_buddy_by_name_use_case
        .invoke(KORRA_PARAMETER, &mut |state| states.push(state))
        .await;

    assert!(matches!(
        states[..],
        [
            NetworkResponseState::Loading,
            NetworkResponseState::Success(_)
        ]
    ));
}

/// Error state test of get_bending_buddy_by_name_use_case with Korra input
#[tokio::test]
async fn when_error_state_is_expected_from_get_bending_buddy_by_name_use_case_with_korra_input() {
    let mut stub_get_bending_buddy_by_name_use_case = StubGetBendingBuddyByNameUseCase::new();
    stub_get_bending_buddy_by_name_use_case
        .set_network_response_state_for_test(NetworkResponseStateEnumForTest::Error);

    let mut states = Vec::new();
    stub_get_bending_buddy_by_name_use_case
        .invoke(KORRA_PARAMETER, &mut |state| states.push(state))
        .await;

    assert!(matches!(
        states[..],
        [
            NetworkResponseState::Loading,
            NetworkResponseState::Error(_)
        ]
    ));
}
