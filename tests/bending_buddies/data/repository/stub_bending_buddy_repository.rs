use bending_buddies::data::mapper::{BendingBuddyListMapperImpl, BendingBuddyMapper};
use bending_buddies::data::NetworkResponseState;
use bending_buddies::domain::entity::BendingBuddyEntity;
use bending_buddies::domain::repository::BendingBuddyRepository;

use crate::test_constant::{
    sample_bending_buddy_response_item, sample_unknown_error_exception,
    NetworkResponseStateEnumForTest,
};

/// Answers every request with `Loading`, then with the state chosen by
/// [`Self::set_network_response_state_for_test`], whatever name is asked for. A success
/// holds the sample character.
pub struct StubBendingBuddyRepository {
    bending_buddy_list_mapper_impl: BendingBuddyListMapperImpl,
    network_response_state_for_test: NetworkResponseStateEnumForTest,
}

impl StubBendingBuddyRepository {
    pub fn new(bending_buddy_list_mapper_impl: BendingBuddyListMapperImpl) -> Self {
        Self {
            bending_buddy_list_mapper_impl,
            network_response_state_for_test: NetworkResponseStateEnumForTest::Loading,
        }
    }

    pub fn set_network_response_state_for_test(
        &mut self,
        network_response_state_for_test: NetworkResponseStateEnumForTest,
    ) {
        self.network_response_state_for_test = network_response_state_for_test;
    }

    fn emit_network_response_states(
        &self,
        emit: &mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) {
        emit(NetworkResponseState::Loading);
        emit(match self.network_response_state_for_test {
            NetworkResponseStateEnumForTest::Error => {
                NetworkResponseState::Error(sample_unknown_error_exception())
            }
            NetworkResponseStateEnumForTest::Success => NetworkResponseState::Success(
                self.bending_buddy_list_mapper_impl
                    .map(Some(vec![sample_bending_buddy_response_item()])),
            ),
            NetworkResponseStateEnumForTest::Loading => NetworkResponseState::Loading,
        });
    }
}

impl BendingBuddyRepository for StubBendingBuddyRepository {
    async fn get_all_bending_buddies(
        &self,
        emit: &mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) {
        self.emit_network_response_states(emit);
    }

    async fn get_bending_buddy_by_name(
        &self,
        _bending_buddy_name: &str,
        emit: &mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) {
        self.emit_network_response_states(emit);
    }
}
