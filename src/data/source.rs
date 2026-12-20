use std::future::Future;
use std::sync::Arc;

use crate::data::api::BendingBuddyApi;
use crate::data::dto::BendingBuddyResponseItem;
use crate::data::NetworkResponseState;

pub trait RemoteDataSource {
    fn get_all_bending_buddies(
        &self,
    ) -> impl Future<Output = NetworkResponseState<Vec<BendingBuddyResponseItem>>> + Send;

    fn get_bending_buddies_by_name(
        &self,
        bending_buddy_name: &str,
    ) -> impl Future<Output = NetworkResponseState<BendingBuddyResponseItem>> + Send;
}

pub struct RemoteDataSourceImpl {
    bending_buddy_api: BendingBuddyApi,
}

impl RemoteDataSourceImpl {
    pub fn new(bending_buddy_api: BendingBuddyApi) -> Self {
        Self { bending_buddy_api }
    }
}

impl RemoteDataSource for RemoteDataSourceImpl {
    async fn get_all_bending_buddies(&self) -> NetworkResponseState<Vec<BendingBuddyResponseItem>> {
        match self.bending_buddy_api.get_all_bending_buddies().await {
            Ok(response) => NetworkResponseState::Success(response),
            Err(exception) => NetworkResponseState::Error(Arc::new(exception)),
        }
    }

    async fn get_bending_buddies_by_name(
        &self,
        bending_buddy_name: &str,
    ) -> NetworkResponseState<BendingBuddyResponseItem> {
        match self
            .bending_buddy_api
            .get_bending_buddies_by_name(bending_buddy_name)
            .await
        {
            Ok(response) => NetworkResponseState::Success(Some(response)),
            Err(exception) => NetworkResponseState::Error(Arc::new(exception)),
        }
    }
}
