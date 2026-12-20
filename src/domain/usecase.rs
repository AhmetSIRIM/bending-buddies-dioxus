use std::future::Future;
use std::pin::Pin;

use crate::data::NetworkResponseState;
use crate::domain::entity::BendingBuddyEntity;
use crate::domain::repository::BendingBuddyRepository;

/// Emits `Loading` through `emit`, then `Success` or `Error` from one request.
///
/// The returned future is not `Send`; it runs on the UI's local executor.
pub trait GetAllBendingBuddiesUseCase {
    fn invoke<'a>(
        &'a self,
        emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) -> Pin<Box<dyn Future<Output = ()> + 'a>>;
}

pub struct GetAllBendingBuddiesUseCaseImpl<R> {
    bending_buddy_repository: R,
}

impl<R: BendingBuddyRepository> GetAllBendingBuddiesUseCaseImpl<R> {
    pub fn new(bending_buddy_repository: R) -> Self {
        Self {
            bending_buddy_repository,
        }
    }
}

impl<R: BendingBuddyRepository> GetAllBendingBuddiesUseCase for GetAllBendingBuddiesUseCaseImpl<R> {
    fn invoke<'a>(
        &'a self,
        emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
        Box::pin(self.bending_buddy_repository.get_all_bending_buddies(emit))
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

pub struct GetBendingBuddyByNameUseCaseImpl<R> {
    bending_buddy_repository: R,
}

impl<R: BendingBuddyRepository> GetBendingBuddyByNameUseCaseImpl<R> {
    pub fn new(bending_buddy_repository: R) -> Self {
        Self {
            bending_buddy_repository,
        }
    }
}

impl<R: BendingBuddyRepository> GetBendingBuddyByNameUseCase
    for GetBendingBuddyByNameUseCaseImpl<R>
{
    fn invoke<'a>(
        &'a self,
        bending_buddy_name: &'a str,
        emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
        Box::pin(
            self.bending_buddy_repository
                .get_bending_buddy_by_name(bending_buddy_name, emit),
        )
    }
}
