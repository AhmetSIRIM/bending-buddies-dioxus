use core_common::mapper::{BendingBuddyListMapper, BendingBuddyMapper};
use core_domain::entity::BendingBuddyEntity;
use core_presentation::model::home::HomeUiData;

#[derive(Clone, Copy, PartialEq)]
pub struct BendingBuddyHomeUiMapperImpl;

impl BendingBuddyMapper<Vec<BendingBuddyEntity>, Vec<HomeUiData>> for BendingBuddyHomeUiMapperImpl {
    fn map(&self, input: Option<Vec<BendingBuddyEntity>>) -> Vec<HomeUiData> {
        input
            .unwrap_or_default()
            .into_iter()
            .map(|entity| HomeUiData {
                name: entity.name,
                image_url: entity.image_url,
            })
            .collect()
    }
}

impl BendingBuddyListMapper<BendingBuddyEntity, HomeUiData> for BendingBuddyHomeUiMapperImpl {}
