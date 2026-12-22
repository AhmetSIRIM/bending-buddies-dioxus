use core_common::mapper::BendingBuddyListMapper;
use core_domain::entity::BendingBuddyEntity;
use core_domain::repository::BendingBuddyRepository;

use crate::dto::BendingBuddyResponseItem;
use crate::repository::BendingBuddyRepositoryImpl;
use crate::source::RemoteDataSource;

pub fn provide_bending_buddy_repository(
    remote_data_source: impl RemoteDataSource,
    bending_buddy_list_mapper: impl BendingBuddyListMapper<BendingBuddyResponseItem, BendingBuddyEntity>,
) -> impl BendingBuddyRepository {
    BendingBuddyRepositoryImpl::new(remote_data_source, bending_buddy_list_mapper)
}
