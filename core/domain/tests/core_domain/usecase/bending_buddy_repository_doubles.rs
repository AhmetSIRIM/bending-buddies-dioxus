use core_common::NetworkResponseState;
use core_domain::entity::BendingBuddyEntity;
use core_domain::repository::BendingBuddyRepository;

use crate::domain_test_constant::{
    sample_bending_buddy_entity, sample_unknown_error_exception, KORRA_PARAMETER,
};

/// Answers the all-characters request, and the by-name request for [`KORRA_PARAMETER`]
/// only, with `Loading` and a success that holds the sample character. Any other name
/// fails.
pub struct StubBendingBuddyRepository;

impl BendingBuddyRepository for StubBendingBuddyRepository {
    async fn get_all_bending_buddies(
        &self,
        emit: &mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) {
        emit(NetworkResponseState::Loading);
        emit(NetworkResponseState::Success(vec![
            sample_bending_buddy_entity(),
        ]));
    }

    async fn get_bending_buddy_by_name(
        &self,
        bending_buddy_name: &str,
        emit: &mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) {
        emit(NetworkResponseState::Loading);
        emit(if bending_buddy_name == KORRA_PARAMETER {
            NetworkResponseState::Success(vec![sample_bending_buddy_entity()])
        } else {
            NetworkResponseState::Error(sample_unknown_error_exception())
        });
    }
}

/// Answers every request with `Loading`, then an error.
pub struct SaboteurBendingBuddyRepository;

impl BendingBuddyRepository for SaboteurBendingBuddyRepository {
    async fn get_all_bending_buddies(
        &self,
        emit: &mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) {
        emit(NetworkResponseState::Loading);
        emit(NetworkResponseState::Error(sample_unknown_error_exception()));
    }

    async fn get_bending_buddy_by_name(
        &self,
        _bending_buddy_name: &str,
        emit: &mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) {
        emit(NetworkResponseState::Loading);
        emit(NetworkResponseState::Error(sample_unknown_error_exception()));
    }
}
