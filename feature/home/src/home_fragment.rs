use std::time::Duration;

use core_presentation::component::{BendingBuddyComponent, LayoutBendingBuddyBinding};
use core_presentation::lottie_animation_view::{LottieAnimationView, ANIMATION_LOADING};
use core_presentation::model::home::{HomeUiData, HomeUiState};
use core_presentation::strings::ENTER_CHARACTER_NAME;
use core_presentation::toast::Toaster;
use core_presentation::utility::search_extensions::SearchExtensions;
use dioxus::core::Task;
use dioxus::html::geometry::PixelsVector2D;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use navigation::Route;

use crate::HomeViewModel;

const MINIMUM_SEARCH_LENGTH: usize = 2;
const SEARCH_DEBOUNCE_TIME_IN_MILLISECONDS: u64 = 300;
// A list shorter than this is taken for the result of a search by name, a longer one for
// the full list. A list of exactly this length is taken for neither.
const MAXIMUM_RESPONSE_LIST_LENGTH_FOR_REQUEST_WITH_SPECIFIC_NAME_INPUT: usize = 20;

/// What the Home screen keeps while another route is shown: the adapter's items, as a
/// fragment instance on the back stack keeps its fields, and the search text and the
/// list's scroll offset, as its saved view state does. Provide it above the router.
#[derive(Clone, Copy, PartialEq)]
pub struct HomeFragmentRetainedState {
    adapter_items: Signal<Vec<HomeUiData>>,
    search_edit_text: Signal<String>,
    list_scroll_top: Signal<f64>,
}

impl Default for HomeFragmentRetainedState {
    fn default() -> Self {
        Self {
            adapter_items: Signal::new(Vec::new()),
            search_edit_text: Signal::new(String::new()),
            list_scroll_top: Signal::new(0.0),
        }
    }
}

#[component]
pub fn HomeFragment() -> Element {
    let home_view_model = use_context::<HomeViewModel>();
    let toaster = use_context::<Toaster>();
    let navigator = use_navigator();
    let HomeFragmentRetainedState {
        mut adapter_items,
        mut search_edit_text,
        mut list_scroll_top,
    } = use_context();

    // Text changes pass a debounce, then drop a repeat of the last text that got
    // through; blank text loads all characters only while the list is shorter than the
    // maximum length above, long enough text searches by name only while it is longer.
    // At exactly that length neither request starts.
    let mut search_debounce_job = use_signal(|| None::<Task>);
    let last_searched_text = use_signal(|| None::<String>);
    let mut on_search_text_changed = move |input_text: String| {
        if let Some(job) = search_debounce_job.take() {
            job.cancel();
        }
        let mut last_searched_text = last_searched_text;
        search_debounce_job.set(Some(spawn(async move {
            tokio::time::sleep(Duration::from_millis(SEARCH_DEBOUNCE_TIME_IN_MILLISECONDS)).await;
            if last_searched_text.peek().as_ref() == Some(&input_text) {
                return;
            }
            last_searched_text.set(Some(input_text.clone()));
            if input_text.trim().is_empty()
                && adapter_items.peek().len()
                    < MAXIMUM_RESPONSE_LIST_LENGTH_FOR_REQUEST_WITH_SPECIFIC_NAME_INPUT
            {
                home_view_model.get_all_bending_buddies();
                hide_keyboard().await;
            } else if input_text.is_length_greater_or_equal_to(MINIMUM_SEARCH_LENGTH)
                && adapter_items.peek().len()
                    > MAXIMUM_RESPONSE_LIST_LENGTH_FOR_REQUEST_WITH_SPECIFIC_NAME_INPUT
            {
                home_view_model.get_bending_buddy_by_name(input_text);
                hide_keyboard().await;
            }
        })));
    };
    use_hook(move || on_search_text_changed(search_edit_text.peek().clone()));

    let bending_buddy_home_ui_state = home_view_model.bending_buddy_home_ui_state();
    let mut is_bending_buddy_list_visible = use_signal(|| true);
    let mut is_animation_view_home_loading_visible = use_signal(|| false);
    use_effect(move || match &*bending_buddy_home_ui_state.read() {
        None => {}
        Some(HomeUiState::Error { message }) => {
            toaster.show(message);
            is_bending_buddy_list_visible.set(true);
            is_animation_view_home_loading_visible.set(false);
        }
        Some(HomeUiState::Loading) => {
            is_bending_buddy_list_visible.set(false);
            is_animation_view_home_loading_visible.set(true);
        }
        Some(HomeUiState::Success { home_ui_data_list }) => {
            adapter_items.set(home_ui_data_list.clone());
            is_bending_buddy_list_visible.set(true);
            is_animation_view_home_loading_visible.set(false);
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
                    initial_value: "{search_edit_text}",
                    oninput: move |event| {
                        let text = event.value();
                        search_edit_text.set(text.clone());
                        on_search_text_changed(text);
                    },
                }
                label { class: "search-label", r#for: "search-edit-text", {ENTER_CHARACTER_NAME} }
            }
            div {
                class: "bending-buddy-list",
                visibility: if is_bending_buddy_list_visible() { "visible" } else { "hidden" },
                onscroll: move |event| list_scroll_top.set(event.scroll_top()),
                onmounted: move |event| async move {
                    let scroll_offset = PixelsVector2D::new(0.0, *list_scroll_top.peek());
                    if let Err(error) = event.scroll(scroll_offset, ScrollBehavior::Instant).await {
                        warn!("The Home list did not return to its scroll position: {error}");
                    }
                },
                for (position, home_ui_data) in adapter_items.read().iter().enumerate() {
                    div {
                        key: "{position}",
                        class: "adapter-bending-buddy-item",
                        onclick: {
                            let name = home_ui_data.name.clone();
                            move |_| {
                                navigator.push(Route::DetailFragment {
                                    name: name.clone(),
                                });
                            }
                        },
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
            LottieAnimationView {
                id: "animation-view-home-loading",
                class: "animation-view-home-loading",
                animation: ANIMATION_LOADING,
                is_visible: is_animation_view_home_loading_visible(),
            }
        }
    }
}

/// Hides the soft keyboard by taking the focus from the search field: the WebView shows
/// the keyboard only while a text field has the focus.
async fn hide_keyboard() {
    let blur_script = r#"document.getElementById("search-edit-text").blur();"#;
    if let Err(error) = document::eval(blur_script).await {
        warn!("The keyboard may still be open: {error:?}");
    }
}
