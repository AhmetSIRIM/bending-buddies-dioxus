use std::time::Duration;

use core_presentation::component::{BendingBuddyComponent, LayoutBendingBuddyBinding};
use core_presentation::lottie_animation_view::{LottieAnimationView, ANIMATION_LOADING};
use core_presentation::model::home::{HomeUiData, HomeUiState};
use core_presentation::strings::ENTER_CHARACTER_NAME;
use core_presentation::toast::Toaster;
use dioxus::core::Task;
use dioxus::html::geometry::PixelsVector2D;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use navigation::Route;

use crate::HomeViewModel;

const SEARCH_DEBOUNCE_TIME_IN_MILLISECONDS: u64 = 300;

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

    // Also runs when the route mounts: the view model outlives the route and starts a
    // request only when it is needed, so returning to a loaded list sends nothing.
    let mut search_debounce_job = use_signal(|| None::<Task>);
    let mut on_search_text_changed = move |input_text: String| {
        if let Some(job) = search_debounce_job.take() {
            job.cancel();
        }
        search_debounce_job.set(Some(spawn(async move {
            tokio::time::sleep(Duration::from_millis(SEARCH_DEBOUNCE_TIME_IN_MILLISECONDS)).await;
            home_view_model.search(&input_text);
        })));
    };
    use_hook(move || on_search_text_changed(search_edit_text.peek().clone()));

    let bending_buddy_home_ui_state = home_view_model.bending_buddy_home_ui_state();
    let mut is_bending_buddy_list_visible = use_signal(|| true);
    let mut is_animation_view_home_loading_visible = use_signal(|| false);
    use_effect(move || match &*bending_buddy_home_ui_state.read() {
        None => {}
        Some(HomeUiState::Error { message }) => {
            if home_view_model.take_failure_announcement() {
                toaster.show(message);
            }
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
                    enterkeyhint: "search",
                    // A blank placeholder lets the label tell an empty field by `:placeholder-shown`.
                    placeholder: " ",
                    initial_value: "{search_edit_text}",
                    oninput: move |event| {
                        let text = event.value();
                        search_edit_text.set(text.clone());
                        on_search_text_changed(text);
                    },
                    onkeydown: move |event| async move {
                        if event.key() == Key::Enter {
                            hide_keyboard().await;
                        }
                    },
                }
                label { class: "search-label", r#for: "search-edit-text", {ENTER_CHARACTER_NAME} }
            }
            div {
                class: "bending-buddy-list",
                visibility: if is_bending_buddy_list_visible() { "visible" } else { "hidden" },
                // Sent once per drag, when the WebView takes the touch over to scroll. The
                // scroll event would also follow a change of the items or of the offset.
                onpointercancel: move |_| hide_keyboard(),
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
                                    name: name.clone().into(),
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
