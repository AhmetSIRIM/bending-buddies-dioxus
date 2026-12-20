use crate::data::mapper::BendingBuddyMapper;
use crate::domain::entity::BendingBuddyEntity;
use crate::ui::detail::DetailUiData;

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
