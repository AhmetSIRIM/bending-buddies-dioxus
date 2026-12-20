use std::future::Future;

use crate::data::dto::BendingBuddyResponseItem;
use crate::data::source::RemoteDataSource;
use crate::data::NetworkResponseState;

pub trait BendingBuddyRepository {
    fn get_all_bending_buddies(
        &self,
    ) -> impl Future<Output = NetworkResponseState<Vec<BendingBuddyResponseItem>>> + Send;

    fn get_bending_buddy_by_name(
        &self,
        bending_buddy_name: &str,
    ) -> impl Future<Output = NetworkResponseState<Vec<BendingBuddyResponseItem>>> + Send;
}

pub struct BendingBuddyRepositoryImpl<S> {
    remote_data_source: S,
}

impl<S: RemoteDataSource> BendingBuddyRepositoryImpl<S> {
    pub fn new(remote_data_source: S) -> Self {
        Self { remote_data_source }
    }
}

impl<S: RemoteDataSource> BendingBuddyRepository for BendingBuddyRepositoryImpl<S> {
    fn get_all_bending_buddies(
        &self,
    ) -> impl Future<Output = NetworkResponseState<Vec<BendingBuddyResponseItem>>> + Send {
        self.remote_data_source.get_all_bending_buddies()
    }

    fn get_bending_buddy_by_name(
        &self,
        bending_buddy_name: &str,
    ) -> impl Future<Output = NetworkResponseState<Vec<BendingBuddyResponseItem>>> + Send {
        self.remote_data_source
            .get_bending_buddy_by_name(bending_buddy_name)
    }
}
