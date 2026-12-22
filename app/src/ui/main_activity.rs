use std::error::Error;
use std::rc::Rc;

use core_data::di::datasource::provide_remote_data_source;
use core_data::di::mapper::provide_bending_buddy_list_mapper;
use core_data::di::network::provide_bending_buddy_api;
use core_data::di::repository::provide_bending_buddy_repository;
use core_domain::di::usecase::{
    provide_get_all_bending_buddies_use_case, provide_get_bending_buddy_by_name_use_case,
};
use core_presentation::lottie_animation_view::LOTTIE_LIGHT_JS;
use core_presentation::toast::{ToastHost, Toaster};
use dioxus::prelude::*;
use dioxus::router::components::HistoryProvider;
use feature_detail::{BendingBuddyDetailUiMapperImpl, DetailFragment, DetailViewModel};
use feature_home::{
    BendingBuddyHomeUiMapperImpl, HomeFragment, HomeFragmentRetainedState, HomeViewModel,
};
use navigation::{MainNavGraph, Route};

use crate::ui::web_view_history::use_web_view_history;

const MAIN_CSS: Asset = asset!("/assets/main.css");

#[component]
pub fn MainActivity() -> Element {
    use_context_provider(Toaster::default);
    let view_models = use_hook(|| {
        create_home_view_model()
            .and_then(|home_view_model| Ok((home_view_model, create_detail_view_model()?)))
            .map_err(|error| error.to_string())
    });

    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        document::Script { src: LOTTIE_LIGHT_JS }
        match view_models {
            Ok((home_view_model, detail_view_model)) => rsx! {
                ViewModelStoreOwner { home_view_model, detail_view_model }
            },
            Err(error) => rsx! {
                div { class: "startup-error", "{error}" }
            },
        }
        ToastHost {}
    }
}

/// Holds what must outlive route changes above the router: the view models, the Home
/// screen's retained state, the screens behind the routes and the router's history.
#[component]
fn ViewModelStoreOwner(
    home_view_model: HomeViewModel,
    detail_view_model: DetailViewModel,
) -> Element {
    use_context_provider(|| home_view_model);
    use_context_provider(|| detail_view_model);
    use_context_provider(HomeFragmentRetainedState::default);
    use_context_provider(|| MainNavGraph {
        home_fragment: || rsx! { HomeFragment {} },
        detail_fragment: |name| rsx! { DetailFragment { name } },
    });
    let web_view_history = use_web_view_history();
    rsx! {
        HistoryProvider {
            history: move |()| -> Rc<dyn History> { web_view_history.clone() },
            Router::<Route> {}
        }
    }
}

fn create_home_view_model() -> Result<HomeViewModel, Box<dyn Error>> {
    let bending_buddy_api = provide_bending_buddy_api()?;
    Ok(HomeViewModel::new(
        provide_get_all_bending_buddies_use_case(provide_bending_buddy_repository(
            provide_remote_data_source(bending_buddy_api.clone()),
            provide_bending_buddy_list_mapper(),
        )),
        provide_get_bending_buddy_by_name_use_case(provide_bending_buddy_repository(
            provide_remote_data_source(bending_buddy_api),
            provide_bending_buddy_list_mapper(),
        )),
        BendingBuddyHomeUiMapperImpl,
    ))
}

fn create_detail_view_model() -> Result<DetailViewModel, Box<dyn Error>> {
    Ok(DetailViewModel::new(
        provide_get_bending_buddy_by_name_use_case(provide_bending_buddy_repository(
            provide_remote_data_source(provide_bending_buddy_api()?),
            provide_bending_buddy_list_mapper(),
        )),
        BendingBuddyDetailUiMapperImpl,
    ))
}
