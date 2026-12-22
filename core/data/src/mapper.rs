use core_common::mapper::{BendingBuddyListMapper, BendingBuddyMapper};
use core_domain::entity::BendingBuddyEntity;

use crate::dto::BendingBuddyResponseItem;

pub struct BendingBuddyListMapperImpl;

impl BendingBuddyMapper<Vec<BendingBuddyResponseItem>, Vec<BendingBuddyEntity>>
    for BendingBuddyListMapperImpl
{
    fn map(&self, input: Option<Vec<BendingBuddyResponseItem>>) -> Vec<BendingBuddyEntity> {
        input
            .unwrap_or_default()
            .into_iter()
            .map(|item| BendingBuddyEntity {
                name: item.name.unwrap_or_default(),
                image_url: item.photo_url.unwrap_or_default(),
                affiliation: item.affiliation.unwrap_or_default(),
            })
            .collect()
    }
}

impl BendingBuddyListMapper<BendingBuddyResponseItem, BendingBuddyEntity>
    for BendingBuddyListMapperImpl
{
}
