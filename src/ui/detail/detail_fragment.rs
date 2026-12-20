use dioxus::prelude::*;

use crate::ui::component::{BendingBuddyComponent, LayoutBendingBuddyBinding};
use crate::ui::detail::{DetailUiState, DetailViewModel};
use crate::ui::toast::Toaster;

#[derive(Clone, PartialEq, Props)]
pub struct DetailFragmentProps {
    pub name: String,
}

#[component]
pub fn DetailFragment(DetailFragmentProps { .. }: DetailFragmentProps) -> Element {
    let detail_view_model = use_context::<DetailViewModel>();
    let toaster = use_context::<Toaster>();
    let mut binding = use_signal(LayoutBendingBuddyBinding::default);
    use_drop(move || detail_view_model.on_cleared());

    let bending_buddy_detail_ui_state = detail_view_model.bending_buddy_detail_ui_state();
    use_effect(move || match &*bending_buddy_detail_ui_state.read() {
        None => {}
        Some(DetailUiState::Error { message }) => toaster.show(message),
        Some(DetailUiState::Loading) => toaster.show("Loading"),
        Some(DetailUiState::Success { detail_ui_data }) => binding
            .write()
            .set_bending_buddy_detail_data(detail_ui_data),
    });

    rsx! {
        div { class: "detail-fragment",
            div { class: "bending-buddy-detail",
                BendingBuddyComponent { binding: binding() }
            }
        }
    }
}
