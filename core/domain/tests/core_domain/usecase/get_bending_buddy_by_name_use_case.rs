use core_common::NetworkResponseState;
use core_domain::usecase::{GetBendingBuddyByNameUseCase, GetBendingBuddyByNameUseCaseImpl};

use crate::domain_test_constant::{sample_bending_buddy_entity, KORRA_PARAMETER};
use crate::usecase::bending_buddy_repository_doubles::{
    SaboteurBendingBuddyRepository, StubBendingBuddyRepository,
};

/// Loading state test of get_bending_buddy_by_name_use_case with Korra input
#[tokio::test]
async fn when_loading_state_is_expected_from_get_bending_buddy_by_name_use_case_with_korra_input() {
    let get_bending_buddy_by_name_use_case_for_test =
        GetBendingBuddyByNameUseCaseImpl::new(StubBendingBuddyRepository);

    let mut states = Vec::new();
    get_bending_buddy_by_name_use_case_for_test
        .invoke(KORRA_PARAMETER, &mut |state| states.push(state))
        .await;

    assert!(matches!(states[..], [NetworkResponseState::Loading, ..]));
}

/// Success state test of get_bending_buddy_by_name_use_case with Korra input
#[tokio::test]
async fn when_success_state_is_expected_from_get_bending_buddy_by_name_use_case_with_korra_input() {
    let get_bending_buddy_by_name_use_case_for_test =
        GetBendingBuddyByNameUseCaseImpl::new(StubBendingBuddyRepository);

    let mut states = Vec::new();
    get_bending_buddy_by_name_use_case_for_test
        .invoke(KORRA_PARAMETER, &mut |state| states.push(state))
        .await;

    assert_eq!(
        states,
        [
            NetworkResponseState::Loading,
            NetworkResponseState::Success(vec![sample_bending_buddy_entity()])
        ]
    );
}

/// Error state test of get_bending_buddy_by_name_use_case with Korra input
#[tokio::test]
async fn when_error_state_is_expected_from_get_bending_buddy_by_name_use_case_with_korra_input() {
    let get_bending_buddy_by_name_use_case_for_test =
        GetBendingBuddyByNameUseCaseImpl::new(SaboteurBendingBuddyRepository);

    let mut states = Vec::new();
    get_bending_buddy_by_name_use_case_for_test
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
