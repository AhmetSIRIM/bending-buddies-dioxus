use bending_buddies::data::mapper::BendingBuddyListMapperImpl;
use bending_buddies::data::NetworkResponseState;
use bending_buddies::domain::repository::BendingBuddyRepository;

use crate::test_constant::{NetworkResponseStateEnumForTest, KORRA_PARAMETER};

mod stub_bending_buddy_repository;

use stub_bending_buddy_repository::StubBendingBuddyRepository;

fn set_up_stub_bending_buddy_repository() -> StubBendingBuddyRepository {
    StubBendingBuddyRepository::new(BendingBuddyListMapperImpl)
}

/// Loading state test of get_all_bending_buddies function
#[tokio::test]
async fn when_loading_state_is_expected_from_get_all_bending_buddies() {
    let stub_bending_buddy_repository = set_up_stub_bending_buddy_repository();

    let mut states = Vec::new();
    stub_bending_buddy_repository
        .get_all_bending_buddies(&mut |state| states.push(state))
        .await;

    assert!(matches!(states[..], [NetworkResponseState::Loading, ..]));
}

/// Success state test of get_all_bending_buddies function
#[tokio::test]
async fn when_success_state_is_expected_from_get_all_bending_buddies() {
    let mut stub_bending_buddy_repository = set_up_stub_bending_buddy_repository();
    stub_bending_buddy_repository
        .set_network_response_state_for_test(NetworkResponseStateEnumForTest::Success);

    let mut states = Vec::new();
    stub_bending_buddy_repository
        .get_all_bending_buddies(&mut |state| states.push(state))
        .await;

    assert!(matches!(
        states[..],
        [
            NetworkResponseState::Loading,
            NetworkResponseState::Success(_)
        ]
    ));
}

/// Error state test of get_all_bending_buddies function
#[tokio::test]
async fn when_error_state_is_expected_from_get_all_bending_buddies() {
    let mut stub_bending_buddy_repository = set_up_stub_bending_buddy_repository();
    stub_bending_buddy_repository
        .set_network_response_state_for_test(NetworkResponseStateEnumForTest::Error);

    let mut states = Vec::new();
    stub_bending_buddy_repository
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
    let stub_bending_buddy_repository = set_up_stub_bending_buddy_repository();

    let mut states = Vec::new();
    stub_bending_buddy_repository
        .get_bending_buddy_by_name(KORRA_PARAMETER, &mut |state| states.push(state))
        .await;

    assert!(matches!(states[..], [NetworkResponseState::Loading, ..]));
}

/// Success state test of get_bending_buddy_by_name function with Korra input
#[tokio::test]
async fn when_success_state_is_expected_from_get_bending_buddy_by_name_with_korra_input() {
    let mut stub_bending_buddy_repository = set_up_stub_bending_buddy_repository();
    stub_bending_buddy_repository
        .set_network_response_state_for_test(NetworkResponseStateEnumForTest::Success);

    let mut states = Vec::new();
    stub_bending_buddy_repository
        .get_bending_buddy_by_name(KORRA_PARAMETER, &mut |state| states.push(state))
        .await;

    assert!(matches!(
        states[..],
        [
            NetworkResponseState::Loading,
            NetworkResponseState::Success(_)
        ]
    ));
}

/// Error state test of get_bending_buddy_by_name function with Korra input
#[tokio::test]
async fn when_error_state_is_expected_from_get_bending_buddy_by_name_with_korra_input() {
    let mut stub_bending_buddy_repository = set_up_stub_bending_buddy_repository();
    stub_bending_buddy_repository
        .set_network_response_state_for_test(NetworkResponseStateEnumForTest::Error);

    let mut states = Vec::new();
    stub_bending_buddy_repository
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
