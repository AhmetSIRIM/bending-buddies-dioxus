use crate::data::repository::{BendingBuddyRepository, BendingBuddyRepositoryImpl};
use crate::data::source::RemoteDataSource;

pub fn provide_bending_buddy_repository(
    remote_data_source: impl RemoteDataSource,
) -> impl BendingBuddyRepository {
    BendingBuddyRepositoryImpl::new(remote_data_source)
}
