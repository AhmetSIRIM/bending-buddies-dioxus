use std::rc::Rc;

use crate::data::dto::BendingBuddyResponseItem;
use crate::data::mapper::{BendingBuddyListMapper, BendingBuddyMapper};
use crate::data::repository::BendingBuddyRepository;
use crate::domain::usecase::{
    GetAllBendingBuddiesUseCase, GetAllBendingBuddiesUseCaseImpl, GetBendingBuddyByNameUseCase,
    GetBendingBuddyByNameUseCaseImpl,
};
use crate::domain::BendingBuddyEntity;

pub fn provide_get_all_bending_buddies_use_case(
    bending_buddy_repository: impl BendingBuddyRepository + 'static,
    bending_buddy_list_mapper: impl BendingBuddyListMapper<BendingBuddyResponseItem, BendingBuddyEntity>
        + 'static,
) -> Rc<dyn GetAllBendingBuddiesUseCase> {
    Rc::new(GetAllBendingBuddiesUseCaseImpl::new(
        bending_buddy_repository,
        bending_buddy_list_mapper,
    ))
}

pub fn provide_get_bending_buddy_by_name_use_case(
    bending_buddy_repository: impl BendingBuddyRepository + 'static,
    bending_buddy_mapper: impl BendingBuddyMapper<BendingBuddyResponseItem, BendingBuddyEntity>
        + 'static,
) -> Rc<dyn GetBendingBuddyByNameUseCase> {
    Rc::new(GetBendingBuddyByNameUseCaseImpl::new(
        bending_buddy_repository,
        bending_buddy_mapper,
    ))
}
