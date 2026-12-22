use core_common::mapper::BendingBuddyMapper;
use core_domain::entity::BendingBuddyEntity;
use core_presentation::model::detail::DetailUiData;

#[derive(Clone, Copy, PartialEq)]
pub struct BendingBuddyDetailUiMapperImpl;

impl BendingBuddyMapper<BendingBuddyEntity, DetailUiData> for BendingBuddyDetailUiMapperImpl {
    fn map(&self, input: Option<BendingBuddyEntity>) -> DetailUiData {
        match input {
            Some(entity) => DetailUiData {
                name: Some(entity.name),
                affiliation: Some(entity.affiliation),
                image_url: Some(entity.image_url),
            },
            None => DetailUiData {
                name: None,
                affiliation: None,
                image_url: None,
            },
        }
    }
}
