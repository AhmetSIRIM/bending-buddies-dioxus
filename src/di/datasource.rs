use crate::data::api::BendingBuddyApi;
use crate::data::source::{RemoteDataSource, RemoteDataSourceImpl};

pub fn provide_remote_data_source(bending_buddy_api: BendingBuddyApi) -> impl RemoteDataSource {
    RemoteDataSourceImpl::new(bending_buddy_api)
}
