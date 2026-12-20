use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct BendingBuddyResponseItem {
    pub affiliation: Option<String>,
    pub allies: Option<Vec<Option<String>>>,
    pub enemies: Option<Vec<Option<String>>>,
    #[serde(rename = "_id")]
    pub id: Option<String>,
    pub name: Option<String>,
    #[serde(rename = "photoUrl")]
    pub photo_url: Option<String>,
}
