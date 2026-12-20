use std::time::Duration;

use dioxus::core::Task;
use dioxus::prelude::*;

use crate::ui::component::{BendingBuddyComponent, LayoutBendingBuddyBinding};
use crate::ui::home::{HomeUiData, HomeUiState, HomeViewModel};
use crate::ui::strings::ENTER_CHARACTER_NAME;
use crate::ui::toast::Toaster;
use crate::utility::search_extensions::SearchExtensions;

const MINIMUM_SEARCH_LENGTH: usize = 2;
const SEARCH_DEBOUNCE_TIME_IN_MILLISECONDS: u64 = 300;

#[component]
pub fn HomeFragment() -> Element {
    let home_view_model = use_context::<HomeViewModel>();
    let toaster = use_context::<Toaster>();
    let mut adapter_items = use_signal(Vec::<HomeUiData>::new);
    let mut search_edit_text = use_signal(String::new);

    // Text changes pass a length filter, then a debounce, then drop a repeat of the
    // last searched text, in that order.
    let mut search_debounce_job = use_signal(|| None::<Task>);
    let last_searched_text = use_signal(|| None::<String>);
    let mut on_search_text_changed = move |text: String| {
        if !text.ok_with(MINIMUM_SEARCH_LENGTH) {
            return;
        }
        if let Some(job) = search_debounce_job.take() {
            job.cancel();
        }
        let mut last_searched_text = last_searched_text;
        search_debounce_job.set(Some(spawn(async move {
            tokio::time::sleep(Duration::from_millis(SEARCH_DEBOUNCE_TIME_IN_MILLISECONDS)).await;
            if last_searched_text.peek().as_ref() != Some(&text) {
                last_searched_text.set(Some(text.clone()));
                home_view_model.get_bending_buddy_by_name(text);
            }
        })));
    };
    use_hook(move || on_search_text_changed(search_edit_text.peek().clone()));

    let bending_buddy_home_ui_state = home_view_model.bending_buddy_home_ui_state();
    use_effect(move || match &*bending_buddy_home_ui_state.read() {
        None => {}
        Some(HomeUiState::Error { message }) => toaster.show(message),
        Some(HomeUiState::Loading) => toaster.show("Loading"),
        Some(HomeUiState::Success { home_ui_data_list }) => {
            adapter_items.set(home_ui_data_list.clone())
        }
    });

    use_hook(move || home_view_model.get_all_bending_buddies());

    rsx! {
        div { class: "home-fragment",
            div { class: "search-input-container",
                input {
                    id: "search-edit-text",
                    class: "search-edit-text",
                    r#type: "text",
                    // A blank placeholder lets the label tell an empty field by `:placeholder-shown`.
                    placeholder: " ",
                    initial_value: "{search_edit_text}",
                    oninput: move |event| {
                        let text = event.value();
                        search_edit_text.set(text.clone());
                        on_search_text_changed(text);
                    },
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
