use crate::data::dto::BendingBuddyResponseItem;
use crate::domain::BendingBuddyEntity;

pub trait BendingBuddyMapper<Input, Output> {
    fn map(&self, input: Option<Input>) -> Output;
}

pub trait BendingBuddyListMapper<Input, Output>:
    BendingBuddyMapper<Vec<Input>, Vec<Output>>
{
}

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

pub struct BendingBuddyMapperImpl;

impl BendingBuddyMapper<BendingBuddyResponseItem, BendingBuddyEntity> for BendingBuddyMapperImpl {
    fn map(&self, input: Option<BendingBuddyResponseItem>) -> BendingBuddyEntity {
        match input {
            Some(item) => BendingBuddyEntity {
                name: item.name.unwrap_or_default(),
                image_url: item.photo_url.unwrap_or_default(),
                affiliation: item.affiliation.unwrap_or_default(),
            },
            None => BendingBuddyEntity {
                name: String::new(),
                image_url: String::new(),
                affiliation: String::new(),
            },
        }
    }
}
