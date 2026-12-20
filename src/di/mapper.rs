use crate::data::dto::BendingBuddyResponseItem;
use crate::data::mapper::{
    BendingBuddyListMapper, BendingBuddyListMapperImpl, BendingBuddyMapper, BendingBuddyMapperImpl,
};
use crate::domain::BendingBuddyEntity;
use crate::ui::detail::{BendingBuddyDetailUiMapperImpl, DetailUiData};
use crate::ui::home::{BendingBuddyHomeUiMapperImpl, HomeUiData};

pub fn provide_bending_buddy_mapper(
) -> impl BendingBuddyMapper<BendingBuddyResponseItem, BendingBuddyEntity> {
    BendingBuddyMapperImpl
}

pub fn provide_bending_buddy_list_mapper(
) -> impl BendingBuddyListMapper<BendingBuddyResponseItem, BendingBuddyEntity> {
    BendingBuddyListMapperImpl
}

pub fn provide_bending_buddy_home_ui_mapper(
) -> impl BendingBuddyListMapper<BendingBuddyEntity, HomeUiData> {
    BendingBuddyHomeUiMapperImpl
}

pub fn provide_bending_buddy_detail_ui_mapper(
) -> impl BendingBuddyMapper<BendingBuddyEntity, DetailUiData> {
    BendingBuddyDetailUiMapperImpl
}
