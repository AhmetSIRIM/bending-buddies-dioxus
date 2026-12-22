use core_common::mapper::BendingBuddyListMapper;
use core_domain::entity::BendingBuddyEntity;

use crate::dto::BendingBuddyResponseItem;
use crate::mapper::BendingBuddyListMapperImpl;

pub fn provide_bending_buddy_list_mapper(
) -> impl BendingBuddyListMapper<BendingBuddyResponseItem, BendingBuddyEntity> {
    BendingBuddyListMapperImpl
}
