use crate::data::dto::BendingBuddyResponseItem;
use crate::data::mapper::BendingBuddyListMapper;
use crate::data::source::RemoteDataSource;
use crate::data::NetworkResponseState;
use crate::domain::entity::BendingBuddyEntity;
use crate::domain::repository::BendingBuddyRepository;

pub struct BendingBuddyRepositoryImpl<S, M> {
    remote_data_source: S,
    bending_buddy_list_mapper: M,
}

impl<S, M> BendingBuddyRepositoryImpl<S, M>
where
    S: RemoteDataSource,
    M: BendingBuddyListMapper<BendingBuddyResponseItem, BendingBuddyEntity>,
{
    pub fn new(remote_data_source: S, bending_buddy_list_mapper: M) -> Self {
        Self {
            remote_data_source,
            bending_buddy_list_mapper,
        }
    }
}

impl<S, M> BendingBuddyRepository for BendingBuddyRepositoryImpl<S, M>
where
    S: RemoteDataSource,
    M: BendingBuddyListMapper<BendingBuddyResponseItem, BendingBuddyEntity>,
{
    async fn get_all_bending_buddies(
        &self,
        emit: &mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) {
        emit(NetworkResponseState::Loading);
        match self.remote_data_source.get_all_bending_buddies().await {
            NetworkResponseState::Error(exception) => emit(NetworkResponseState::Error(exception)),
            NetworkResponseState::Loading => {}
            NetworkResponseState::Success(result) => emit(NetworkResponseState::Success(
                self.bending_buddy_list_mapper.map(Some(result)),
            )),
        }
    }

    async fn get_bending_buddy_by_name(
        &self,
        bending_buddy_name: &str,
        emit: &mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) {
        emit(NetworkResponseState::Loading);
        match self
            .remote_data_source
            .get_bending_buddy_by_name(bending_buddy_name)
            .await
        {
            NetworkResponseState::Error(exception) => emit(NetworkResponseState::Error(exception)),
            NetworkResponseState::Loading => {}
            NetworkResponseState::Success(result) => emit(NetworkResponseState::Success(
                self.bending_buddy_list_mapper.map(Some(result)),
            )),
        }
    }
}
