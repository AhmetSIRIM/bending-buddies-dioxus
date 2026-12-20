#![expect(
    unreachable_code,
    reason = "dioxus-router's Routable derive wraps the Infallible parse error of a String segment"
)]

use dioxus::prelude::*;

use crate::ui::detail::DetailFragment;
use crate::ui::home::HomeFragment;

#[derive(Clone, PartialEq, Routable)]
pub enum Route {
    #[route("/")]
    HomeFragment {},
    #[route("/detail/:name")]
    DetailFragment { name: String },
}
