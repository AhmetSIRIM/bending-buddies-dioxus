use dioxus::prelude::*;

use crate::ui::detail::DetailUiData;
use crate::ui::home::HomeUiData;

/// The content a character card shows: image, name and affiliation; set through the
/// `set_*` functions.
#[derive(Clone, Default, PartialEq)]
pub struct LayoutBendingBuddyBinding {
    pub bending_buddy_image: Option<String>,
    pub bending_buddy_name: Option<String>,
    pub bending_buddy_affiliation: Option<String>,
}

impl LayoutBendingBuddyBinding {
    pub fn set_bending_buddy_home_data(&mut self, home_ui_data: &HomeUiData) {
        self.bending_buddy_name = Some(home_ui_data.name.clone());
        self.bending_buddy_image = Some(home_ui_data.image_url.clone());
    }

    pub fn set_bending_buddy_detail_data(&mut self, detail_ui_data: &DetailUiData) {
        self.bending_buddy_name = detail_ui_data.name.clone();
        self.bending_buddy_name = detail_ui_data.affiliation.clone();
        if let Some(image_url) = &detail_ui_data.image_url {
            self.bending_buddy_image = Some(image_url.clone());
        }
    }
}

#[component]
pub fn BendingBuddyComponent(binding: LayoutBendingBuddyBinding) -> Element {
    let name = binding.bending_buddy_name.clone().unwrap_or_default();
    let affiliation = binding
        .bending_buddy_affiliation
        .clone()
        .unwrap_or_default();
    rsx! {
        div { class: "bending-buddy-card",
            div { class: "bending-buddy-image",
                if let Some(image_url) = &binding.bending_buddy_image {
                    img { src: "{image_url}" }
                }
            }
            div { class: "bending-buddy-name", "{name}" }
            div { class: "bending-buddy-affiliation", "{affiliation}" }
        }
    }
}
