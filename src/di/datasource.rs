use crate::data::api::BendingBuddyApiImpl;
use crate::data::source::{RemoteDataSource, RemoteDataSourceImpl};

pub fn provide_remote_data_source(bending_buddy_api: BendingBuddyApiImpl) -> impl RemoteDataSource {
    RemoteDataSourceImpl::new(bending_buddy_api)
}
