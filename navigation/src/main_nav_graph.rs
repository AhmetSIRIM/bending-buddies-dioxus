#![expect(
    unreachable_code,
    reason = "dioxus-router's Routable derive wraps the Infallible parse error of a String segment"
)]

use dioxus::prelude::*;

#[derive(Clone, PartialEq, Routable)]
pub enum Route {
    #[route("/", HomeDestination)]
    HomeFragment {},
    #[route("/detail/:name", DetailDestination)]
    DetailFragment { name: String },
}

/// The screens behind the routes, provided as a context above the router.
///
/// The features depend on this crate to navigate, so it cannot name their screens; the
/// app, which knows both sides, fills them in.
#[derive(Clone)]
pub struct MainNavGraph {
    pub home_fragment: fn() -> Element,
    pub detail_fragment: fn(name: String) -> Element,
}

#[component]
fn HomeDestination() -> Element {
    (use_context::<MainNavGraph>().home_fragment)()
}

#[component]
fn DetailDestination(name: String) -> Element {
    (use_context::<MainNavGraph>().detail_fragment)(name)
}
