use dioxus::prelude::*;

use crate::ui::home::HomeUiData;

/// What `layout_bending_buddy` currently shows; set through the `set_*` functions.
#[derive(Clone, Default, PartialEq)]
pub struct LayoutBendingBuddyBinding {
    pub bending_buddy_image: Option<String>,
    pub bending_buddy_name: Option<String>,
}

impl LayoutBendingBuddyBinding {
    pub fn set_bending_buddy_data(&mut self, home_ui_data: &HomeUiData) {
        self.bending_buddy_name = Some(home_ui_data.name.clone());
        self.bending_buddy_image = Some(home_ui_data.image_url.clone());
    }
}

#[component]
pub fn BendingBuddyComponent(binding: LayoutBendingBuddyBinding) -> Element {
    let name = binding.bending_buddy_name.clone().unwrap_or_default();
    rsx! {
        div { class: "bending-buddy-card",
            div { class: "bending-buddy-image",
                if let Some(image_url) = &binding.bending_buddy_image {
                    img { src: "{image_url}" }
                }
            }
            div { class: "bending-buddy-name", "{name}" }
        }
    }
}
