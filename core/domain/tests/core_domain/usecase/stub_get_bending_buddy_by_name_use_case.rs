use std::future::Future;
use std::pin::Pin;

use core_common::NetworkResponseState;
use core_domain::entity::BendingBuddyEntity;
use core_domain::usecase::GetBendingBuddyByNameUseCase;

use crate::domain_test_constant::{
    sample_bending_buddy_entity, sample_unknown_error_exception, NetworkResponseStateEnumForTest,
};

/// Answers with `Loading`, then with the state chosen by
/// [`Self::set_network_response_state_for_test`], whatever name is asked for.
/// A success holds the sample character.
pub struct StubGetBendingBuddyByNameUseCase {
    network_response_state_for_test: NetworkResponseStateEnumForTest,
}

impl StubGetBendingBuddyByNameUseCase {
    pub fn new() -> Self {
        Self {
            network_response_state_for_test: NetworkResponseStateEnumForTest::Loading,
        }
    }

    pub fn set_network_response_state_for_test(
        &mut self,
        network_response_state_for_test: NetworkResponseStateEnumForTest,
    ) {
        self.network_response_state_for_test = network_response_state_for_test;
    }
}

impl GetBendingBuddyByNameUseCase for StubGetBendingBuddyByNameUseCase {
    fn invoke<'a>(
        &'a self,
        _bending_buddy_name: &'a str,
        emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
        Box::pin(async move {
            emit(NetworkResponseState::Loading);
            emit(match self.network_response_state_for_test {
                NetworkResponseStateEnumForTest::Error => {
                    NetworkResponseState::Error(sample_unknown_error_exception())
                }
                NetworkResponseStateEnumForTest::Success => {
                    NetworkResponseState::Success(vec![sample_bending_buddy_entity()])
                }
                NetworkResponseStateEnumForTest::Loading => NetworkResponseState::Loading,
            });
        })
    }
}
