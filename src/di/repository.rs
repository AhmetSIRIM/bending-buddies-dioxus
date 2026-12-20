use crate::data::dto::BendingBuddyResponseItem;
use crate::data::mapper::BendingBuddyListMapper;
use crate::data::repository::BendingBuddyRepositoryImpl;
use crate::data::source::RemoteDataSource;
use crate::domain::entity::BendingBuddyEntity;
use crate::domain::repository::BendingBuddyRepository;

pub fn provide_bending_buddy_repository(
    remote_data_source: impl RemoteDataSource,
    bending_buddy_list_mapper: impl BendingBuddyListMapper<BendingBuddyResponseItem, BendingBuddyEntity>,
) -> impl BendingBuddyRepository {
    BendingBuddyRepositoryImpl::new(remote_data_source, bending_buddy_list_mapper)
}
