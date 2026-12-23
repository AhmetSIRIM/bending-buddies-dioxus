use core_common::NetworkResponseState;
use core_domain::usecase::{GetAllBendingBuddiesUseCase, GetAllBendingBuddiesUseCaseImpl};

use crate::domain_test_constant::sample_bending_buddy_entity;
use crate::usecase::bending_buddy_repository_doubles::{
    SaboteurBendingBuddyRepository, StubBendingBuddyRepository,
};

/// Loading state test of get_all_bending_buddies_use_case
#[tokio::test]
async fn when_loading_state_is_expected_from_get_all_bending_buddies_use_case() {
    let get_all_bending_buddies_use_case_for_test =
        GetAllBendingBuddiesUseCaseImpl::new(StubBendingBuddyRepository);

    let mut states = Vec::new();
    get_all_bending_buddies_use_case_for_test
        .invoke(&mut |state| states.push(state))
        .await;

    assert!(matches!(states[..], [NetworkResponseState::Loading, ..]));
}

/// Success state test of get_all_bending_buddies_use_case
#[tokio::test]
async fn when_success_state_is_expected_from_get_all_bending_buddies_use_case() {
    let get_all_bending_buddies_use_case_for_test =
        GetAllBendingBuddiesUseCaseImpl::new(StubBendingBuddyRepository);

    let mut states = Vec::new();
    get_all_bending_buddies_use_case_for_test
        .invoke(&mut |state| states.push(state))
        .await;

    assert_eq!(
        states,
        [
            NetworkResponseState::Loading,
            NetworkResponseState::Success(vec![sample_bending_buddy_entity()])
        ]
    );
}

/// Error state test of get_all_bending_buddies_use_case
#[tokio::test]
async fn when_error_state_is_expected_from_get_all_bending_buddies_use_case() {
    let get_all_bending_buddies_use_case_for_test =
        GetAllBendingBuddiesUseCaseImpl::new(SaboteurBendingBuddyRepository);

    let mut states = Vec::new();
    get_all_bending_buddies_use_case_for_test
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
