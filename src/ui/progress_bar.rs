use dioxus::prelude::*;

/// An indeterminate circular progress indicator that fits, centered, into its parent's
/// content box.
#[component]
pub fn ProgressBar() -> Element {
    rsx! {
        svg { class: "progress-bar", view_box: "0 0 48 48",
            // Presentation attributes keep the ring hollow before the stylesheet loads.
            circle {
                class: "progress-bar-arc",
                cx: "24",
                cy: "24",
                r: "20",
                fill: "none",
                stroke: "#6750a4",
                stroke_width: "4",
            }
        }
    }
}
