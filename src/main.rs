use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        div {
            style: "display: flex; align-items: center; justify-content: center; height: 100vh;",
            "Hello World!"
        }
    }
}
