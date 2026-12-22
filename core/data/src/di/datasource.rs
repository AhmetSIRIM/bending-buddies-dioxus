use crate::api::BendingBuddyApiImpl;
use crate::source::{RemoteDataSource, RemoteDataSourceImpl};

pub fn provide_remote_data_source(bending_buddy_api: BendingBuddyApiImpl) -> impl RemoteDataSource {
    RemoteDataSourceImpl::new(bending_buddy_api)
}
