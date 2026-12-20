#[derive(Clone, Debug, PartialEq)]
pub struct HomeUiData {
    pub name: String,
    pub image_url: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HomeUiState {
    Loading,
    Success { data: Vec<HomeUiData> },
    Error { message: &'static str },
}
