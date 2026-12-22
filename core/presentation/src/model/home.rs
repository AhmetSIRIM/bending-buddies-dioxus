#[derive(Clone, Debug, PartialEq)]
pub struct HomeUiData {
    pub name: String,
    pub image_url: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HomeUiState {
    Loading,
    Success { home_ui_data_list: Vec<HomeUiData> },
    Error { message: &'static str },
}
