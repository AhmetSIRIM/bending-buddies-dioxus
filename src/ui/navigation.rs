use dioxus::prelude::*;

use crate::ui::home::HomeFragment;

#[derive(Clone, PartialEq, Routable)]
pub enum Route {
    #[route("/")]
    HomeFragment {},
}
