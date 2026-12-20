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
    /// Name text size in px; `None` keeps the stylesheet's size.
    pub bending_buddy_name_text_size: Option<f32>,
    /// Affiliation text size in px; `None` keeps the stylesheet's size.
    pub bending_buddy_affiliation_text_size: Option<f32>,
}

impl LayoutBendingBuddyBinding {
    pub fn set_bending_buddy_home_data(&mut self, home_ui_data: &HomeUiData) {
        self.bending_buddy_name = Some(home_ui_data.name.clone());
        self.bending_buddy_image = Some(home_ui_data.image_url.clone());
    }

    pub fn set_bending_buddy_detail_data(&mut self, detail_ui_data: &DetailUiData) {
        self.bending_buddy_name = detail_ui_data.name.clone();
        self.bending_buddy_affiliation = detail_ui_data.affiliation.clone();
        if let Some(image_url) = &detail_ui_data.image_url {
            self.bending_buddy_image = Some(image_url.clone());
        }
    }

    pub fn set_name_text_size(&mut self, value: f32) {
        self.bending_buddy_name_text_size = Some(value);
    }

    pub fn set_affiliation_text_size(&mut self, value: f32) {
        self.bending_buddy_affiliation_text_size = Some(value);
    }
}

fn font_size_style(text_size: Option<f32>) -> Option<String> {
    text_size.map(|text_size| format!("font-size: {text_size}px;"))
}

#[component]
pub fn BendingBuddyComponent(
    binding: LayoutBendingBuddyBinding,
    #[props(default)] children: Element,
) -> Element {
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
            div {
                class: "bending-buddy-name",
                style: font_size_style(binding.bending_buddy_name_text_size),
                "{name}"
            }
            div {
                class: "bending-buddy-affiliation",
                style: font_size_style(binding.bending_buddy_affiliation_text_size),
                "{affiliation}"
            }
            {children}
        }
    }
}
