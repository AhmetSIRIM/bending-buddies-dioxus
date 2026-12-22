#[derive(Clone, Debug, PartialEq)]
pub struct DetailUiData {
    pub name: Option<String>,
    pub affiliation: Option<String>,
    pub image_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DetailUiState {
    Loading,
    Success { detail_ui_data: DetailUiData },
    Error { message: &'static str },
}
