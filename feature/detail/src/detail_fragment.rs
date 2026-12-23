use core_presentation::component::{BendingBuddyComponent, LayoutBendingBuddyBinding};
use core_presentation::lottie_animation_view::{LottieAnimationView, ANIMATION_LOADING};
use core_presentation::model::detail::DetailUiState;
use core_presentation::toast::Toaster;
use dioxus::prelude::*;

use crate::DetailViewModel;

const NAME_TEXT_SIZE_IN_SP: f32 = 24.0;
const AFFILIATION_TEXT_SIZE_IN_SP: f32 = 18.0;

#[component]
pub fn DetailFragment(name: String) -> Element {
    let detail_view_model = use_context::<DetailViewModel>();
    let toaster = use_context::<Toaster>();
    let mut binding = use_signal(LayoutBendingBuddyBinding::default);
    use_drop(move || detail_view_model.on_cleared());

    use_hook(move || detail_view_model.get_bending_buddy_by_name(name));

    let bending_buddy_detail_ui_state = detail_view_model.bending_buddy_detail_ui_state();
    let mut is_bending_buddy_detail_visible = use_signal(|| true);
    let mut is_animation_view_detail_loading_visible = use_signal(|| false);
    use_effect(move || match &*bending_buddy_detail_ui_state.read() {
        None => {}
        Some(DetailUiState::Error { message }) => {
            toaster.show(message);
            is_bending_buddy_detail_visible.set(false);
            is_animation_view_detail_loading_visible.set(false);
        }
        Some(DetailUiState::Loading) => {
            is_bending_buddy_detail_visible.set(false);
            is_animation_view_detail_loading_visible.set(true);
        }
        Some(DetailUiState::Success { detail_ui_data }) => {
            {
                let mut binding = binding.write();
                binding.set_bending_buddy_detail_data(detail_ui_data);
                binding.set_name_text_size(NAME_TEXT_SIZE_IN_SP);
                binding.set_affiliation_text_size(AFFILIATION_TEXT_SIZE_IN_SP);
            }
            is_bending_buddy_detail_visible.set(true);
            is_animation_view_detail_loading_visible.set(false);
        }
    });

    rsx! {
        div { class: "detail-fragment",
            div {
                class: "bending-buddy-detail",
                visibility: if is_bending_buddy_detail_visible() { "visible" } else { "hidden" },
                BendingBuddyComponent { binding: binding() }
            }
            LottieAnimationView {
                id: "animation-view-detail-loading",
                class: "animation-view-detail-loading",
                animation: ANIMATION_LOADING,
                is_visible: is_animation_view_detail_loading_visible(),
            }
        }
    }
}
