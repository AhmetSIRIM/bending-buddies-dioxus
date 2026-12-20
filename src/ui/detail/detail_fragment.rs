use dioxus::prelude::*;

use crate::ui::component::{BendingBuddyComponent, LayoutBendingBuddyBinding};
use crate::ui::detail::{DetailUiState, DetailViewModel};
use crate::ui::toast::Toaster;
use crate::utility::search_extensions::SearchExtensions;

const NAME_TEXT_SIZE_IN_SP: f32 = 24.0;
const AFFILIATION_TEXT_SIZE_IN_SP: f32 = 18.0;

#[component]
pub fn DetailFragment(name: String) -> Element {
    let detail_view_model = use_context::<DetailViewModel>();
    let toaster = use_context::<Toaster>();
    let mut binding = use_signal(LayoutBendingBuddyBinding::default);
    use_drop(move || detail_view_model.on_cleared());

    use_hook(move || {
        detail_view_model.get_bending_buddy_by_name(name.trim_whitespace_after_space())
    });

    let bending_buddy_detail_ui_state = detail_view_model.bending_buddy_detail_ui_state();
    use_effect(move || match &*bending_buddy_detail_ui_state.read() {
        None => {}
        Some(DetailUiState::Error { message }) => toaster.show(message),
        Some(DetailUiState::Loading) => toaster.show("Loading"),
        Some(DetailUiState::Success { detail_ui_data }) => {
            let mut binding = binding.write();
            binding.set_bending_buddy_detail_data(detail_ui_data);
            binding.set_name_text_size(NAME_TEXT_SIZE_IN_SP);
            binding.set_affiliation_text_size(AFFILIATION_TEXT_SIZE_IN_SP);
        }
    });

    rsx! {
        div { class: "detail-fragment",
            div { class: "bending-buddy-detail",
                BendingBuddyComponent { binding: binding() }
            }
        }
    }
}
