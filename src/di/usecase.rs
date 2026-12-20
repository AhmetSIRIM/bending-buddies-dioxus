use std::rc::Rc;

use crate::domain::repository::BendingBuddyRepository;
use crate::domain::usecase::{
    GetAllBendingBuddiesUseCase, GetAllBendingBuddiesUseCaseImpl, GetBendingBuddyByNameUseCase,
    GetBendingBuddyByNameUseCaseImpl,
};

pub fn provide_get_all_bending_buddies_use_case(
    bending_buddy_repository: impl BendingBuddyRepository + 'static,
) -> Rc<dyn GetAllBendingBuddiesUseCase> {
    Rc::new(GetAllBendingBuddiesUseCaseImpl::new(
        bending_buddy_repository,
    ))
}

pub fn provide_get_bending_buddy_by_name_use_case(
    bending_buddy_repository: impl BendingBuddyRepository + 'static,
) -> Rc<dyn GetBendingBuddyByNameUseCase> {
    Rc::new(GetBendingBuddyByNameUseCaseImpl::new(
        bending_buddy_repository,
    ))
}
