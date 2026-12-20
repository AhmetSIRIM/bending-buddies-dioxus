use std::collections::VecDeque;
use std::time::Duration;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

/// How long one message stays on screen, as Android's `Toast.LENGTH_LONG`.
const TOAST_LENGTH_LONG: Duration = Duration::from_millis(3500);

/// Shows short messages one after another, each for [`TOAST_LENGTH_LONG`], the way
/// Android queues toasts.
#[derive(Clone, Copy, PartialEq)]
pub struct Toaster {
    queue: Signal<VecDeque<String>>,
}

impl Default for Toaster {
    fn default() -> Self {
        Self {
            queue: Signal::new(VecDeque::new()),
        }
    }
}

impl Toaster {
    pub fn show(&self, text: &str) {
        let mut queue = self.queue;
        // Read without subscribing: callers run inside effects.
        let was_idle = queue.peek().is_empty();
        queue.write().push_back(text.to_string());
        if was_idle {
            spawn_forever(async move {
                loop {
                    tokio::time::sleep(TOAST_LENGTH_LONG).await;
                    let mut pending = queue.write();
                    pending.pop_front();
                    if pending.is_empty() {
                        break;
                    }
                }
            });
        }
    }
}

#[component]
pub fn ToastHost() -> Element {
    let toaster = use_context::<Toaster>();
    let queue = toaster.queue.read();
    match queue.front() {
        Some(text) => rsx! {
            div { class: "toast", "{text}" }
        },
        None => rsx! {},
    }
}
