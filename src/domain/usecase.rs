use std::future::Future;
use std::pin::Pin;

use crate::data::dto::BendingBuddyResponseItem;
use crate::data::mapper::BendingBuddyListMapper;
use crate::data::repository::BendingBuddyRepository;
use crate::data::NetworkResponseState;
use crate::domain::BendingBuddyEntity;

/// Emits `Loading` through `emit`, then `Success` or `Error` from one request.
///
/// The returned future is not `Send`; it runs on the UI's local executor.
pub trait GetAllBendingBuddiesUseCase {
    fn invoke<'a>(
        &'a self,
        emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) -> Pin<Box<dyn Future<Output = ()> + 'a>>;
}

pub struct GetAllBendingBuddiesUseCaseImpl<R, M> {
    bending_buddy_repository: R,
    bending_buddy_list_mapper: M,
}

impl<R, M> GetAllBendingBuddiesUseCaseImpl<R, M>
where
    R: BendingBuddyRepository,
    M: BendingBuddyListMapper<BendingBuddyResponseItem, BendingBuddyEntity>,
{
    pub fn new(bending_buddy_repository: R, bending_buddy_list_mapper: M) -> Self {
        Self {
            bending_buddy_repository,
            bending_buddy_list_mapper,
        }
    }
}

impl<R, M> GetAllBendingBuddiesUseCase for GetAllBendingBuddiesUseCaseImpl<R, M>
where
    R: BendingBuddyRepository,
    M: BendingBuddyListMapper<BendingBuddyResponseItem, BendingBuddyEntity>,
{
    fn invoke<'a>(
        &'a self,
        emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
        Box::pin(async move {
            emit(NetworkResponseState::Loading);

            match self
                .bending_buddy_repository
                .get_all_bending_buddies()
                .await
            {
                NetworkResponseState::Error(exception) => {
                    emit(NetworkResponseState::Error(exception))
                }

                NetworkResponseState::Loading => {}

                NetworkResponseState::Success(result) => emit(NetworkResponseState::Success(Some(
                    self.bending_buddy_list_mapper.map(result),
                ))),
            }
        })
    }
}

/// Emits `Loading` through `emit`, then `Success` or `Error` from one request.
///
/// The returned future is not `Send`; it runs on the UI's local executor.
pub trait GetBendingBuddyByNameUseCase {
    fn invoke<'a>(
        &'a self,
        bending_buddy_name: &'a str,
        emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) -> Pin<Box<dyn Future<Output = ()> + 'a>>;
}

pub struct GetBendingBuddyByNameUseCaseImpl<R, M> {
    bending_buddy_repository: R,
    bending_buddy_list_mapper: M,
}

impl<R, M> GetBendingBuddyByNameUseCaseImpl<R, M>
where
    R: BendingBuddyRepository,
    M: BendingBuddyListMapper<BendingBuddyResponseItem, BendingBuddyEntity>,
{
    pub fn new(bending_buddy_repository: R, bending_buddy_list_mapper: M) -> Self {
        Self {
            bending_buddy_repository,
            bending_buddy_list_mapper,
        }
    }
}

impl<R, M> GetBendingBuddyByNameUseCase for GetBendingBuddyByNameUseCaseImpl<R, M>
where
    R: BendingBuddyRepository,
    M: BendingBuddyListMapper<BendingBuddyResponseItem, BendingBuddyEntity>,
{
    fn invoke<'a>(
        &'a self,
        bending_buddy_name: &'a str,
        emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
        Box::pin(async move {
            emit(NetworkResponseState::Loading);

            match self
                .bending_buddy_repository
                .get_bending_buddy_by_name(bending_buddy_name)
                .await
            {
                NetworkResponseState::Error(exception) => {
                    emit(NetworkResponseState::Error(exception))
                }

                NetworkResponseState::Loading => {}

                NetworkResponseState::Success(result) => emit(NetworkResponseState::Success(Some(
                    self.bending_buddy_list_mapper.map(result),
                ))),
            }
        })
    }
}
