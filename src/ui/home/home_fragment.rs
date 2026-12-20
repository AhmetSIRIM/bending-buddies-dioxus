use dioxus::prelude::*;

use crate::ui::component::{BendingBuddyComponent, LayoutBendingBuddyBinding};
use crate::ui::home::{HomeUiData, HomeUiState, HomeViewModel};
use crate::ui::strings::ENTER_CHARACTER_NAME;
use crate::ui::toast::Toaster;

#[component]
pub fn HomeFragment() -> Element {
    let home_view_model = use_context::<HomeViewModel>();
    let toaster = use_context::<Toaster>();
    let mut adapter_items = use_signal(Vec::<HomeUiData>::new);

    let bending_buddy_home_ui_state = home_view_model.bending_buddy_home_ui_state();
    use_effect(move || match &*bending_buddy_home_ui_state.read() {
        None => {}
        Some(HomeUiState::Error { message }) => toaster.show(message),
        Some(HomeUiState::Loading) => toaster.show("Loading"),
        Some(HomeUiState::Success { home_ui_data_list }) => {
            adapter_items.set(home_ui_data_list.clone())
        }
    });

    rsx! {
        div { class: "home-fragment",
            div { class: "search-input-container",
                input {
                    id: "search-edit-text",
                    class: "search-edit-text",
                    r#type: "text",
                    // A blank placeholder lets the label tell an empty field by `:placeholder-shown`.
                    placeholder: " ",
                }
                label { class: "search-label", r#for: "search-edit-text", {ENTER_CHARACTER_NAME} }
            }
            div { class: "bending-buddy-list",
                for (position, home_ui_data) in adapter_items.read().iter().enumerate() {
                    div { key: "{position}", class: "adapter-bending-buddy-item",
                        BendingBuddyComponent {
                            binding: {
                                let mut binding = LayoutBendingBuddyBinding::default();
                                binding.set_bending_buddy_home_data(home_ui_data);
                                binding
                            },
                        }
                    }
                }
            }
        }
    }
}
