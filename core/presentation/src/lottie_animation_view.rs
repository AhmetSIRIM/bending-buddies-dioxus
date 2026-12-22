use dioxus::core::spawn_forever;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;

/// lottie-web's light build (SVG renderer only), loaded once by the app's root.
pub const LOTTIE_LIGHT_JS: Asset = asset!("/assets/vendor/lottie_light.min.js");
pub const ANIMATION_LOADING: Asset = asset!("/assets/animation_loading.JSON");

/// A looping Lottie animation that fits its box, centered. It plays while visible and
/// pauses, keeping its frame, while hidden.
///
/// `id` must be unique among the mounted animations: it names both the container
/// element and the animation, so unmounting can destroy it.
#[component]
pub fn LottieAnimationView(
    id: String,
    class: String,
    animation: Asset,
    is_visible: bool,
) -> Element {
    let mut is_loaded = use_signal(|| false);
    let animation_path = animation.to_string();
    // lottie-web applies `autoplay` when the file arrives, which would override a pause
    // requested before that; playback starts from the visibility effect instead.
    let load_script = format!(
        r#"
        for (let attempt = 0; attempt < 100 && !window.lottie; attempt++) {{
            await new Promise((resolve) => setTimeout(resolve, 100));
        }}
        if (!window.lottie) {{
            throw new Error("lottie-web did not load");
        }}
        const container = document.getElementById({id:?});
        if (!container) {{
            return;
        }}
        const animation = lottie.loadAnimation({{
            container,
            name: {id:?},
            renderer: "svg",
            loop: true,
            autoplay: false,
            path: {animation_path:?},
        }});
        await new Promise((resolve, reject) => {{
            animation.addEventListener("DOMLoaded", resolve);
            animation.addEventListener("data_failed", () =>
                reject(new Error("the animation file did not load")));
            animation.addEventListener("error", (event) =>
                reject(new Error("the animation did not set up: " + event.nativeError)));
        }});
        "#
    );
    use_effect(use_reactive!(|id, is_visible| {
        if !is_loaded() {
            return;
        }
        let playback = if is_visible { "play" } else { "pause" };
        let playback_script = format!("lottie.{playback}({id:?});");
        spawn(async move {
            if let Err(error) = document::eval(&playback_script).await {
                warn!("The Lottie animation did not {playback}: {error:?}");
            }
        });
    }));

    let destroy_script = format!("window.lottie && lottie.destroy({id:?});");
    use_drop(move || {
        spawn_forever(async move {
            if let Err(error) = document::eval(&destroy_script).await {
                warn!("A Lottie animation kept running after its screen closed: {error:?}");
            }
        });
    });

    rsx! {
        div {
            id: "{id}",
            class: "{class}",
            visibility: if is_visible { "visible" } else { "hidden" },
            onmounted: move |_| {
                let load_script = load_script.clone();
                async move {
                    match document::eval(&load_script).await {
                        Ok(_) => is_loaded.set(true),
                        Err(error) => warn!("The Lottie animation did not load: {error:?}"),
                    }
                }
            },
        }
    }
}
