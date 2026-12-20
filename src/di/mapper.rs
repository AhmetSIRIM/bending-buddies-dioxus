use crate::data::dto::BendingBuddyResponseItem;
use crate::data::mapper::{
    BendingBuddyListMapper, BendingBuddyListMapperImpl, BendingBuddyMapper, BendingBuddyMapperImpl,
};
use crate::domain::BendingBuddyEntity;

pub fn provide_bending_buddy_list_mapper(
) -> impl BendingBuddyListMapper<BendingBuddyResponseItem, BendingBuddyEntity> {
    BendingBuddyListMapperImpl
}

pub fn provide_bending_buddy_mapper(
) -> impl BendingBuddyMapper<BendingBuddyResponseItem, BendingBuddyEntity> {
    BendingBuddyMapperImpl
}
