#![expect(
    unreachable_code,
    reason = "dioxus-router's Routable derive wraps the Infallible parse error of a String segment"
)]

use dioxus::prelude::*;

use crate::name_segment::NameSegment;

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[route("/", HomeDestination)]
    HomeFragment {},
    #[route("/detail/:name", DetailDestination)]
    DetailFragment { name: NameSegment },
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
fn DetailDestination(name: NameSegment) -> Element {
    (use_context::<MainNavGraph>().detail_fragment)(name.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_a_detail_route_is_written_and_read_back_the_name_is_the_same() {
        for name in [
            "Dock/Xu/Bushi",
            "Bumi (King of Omashu)",
            "Thod's",
            "100%?#%2F/",
        ] {
            let route = Route::DetailFragment {
                name: name.to_string().into(),
            };

            assert_eq!(route.to_string().parse::<Route>().ok(), Some(route));
        }
    }
}
