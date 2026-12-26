# bending-buddies-dioxus

> [!IMPORTANT]
> **Archived, December 2026**
>
> I built this to see how far Dioxus gets on Android, and it answered that.
>
> While I was finishing it, two new languages went public within a week: [Blood](https://github.com/anomalyco/blood), and [Rattle](https://github.com/anthropics/rattle) from Anthropic. Neither is ready for production, and Rattle does not target Android at all. Still, I do not expect mobile to move forward with frameworks built on the languages we already have. I tried this one in case it did.
>
> If the languages themselves can change this fast, a comparison like this one ages quickly. Sadly, I no longer expect it to be worth much, so I am not taking it further.

The Android app [BendingBuddies](https://github.com/AhmetSIRIM/BendingBuddies) (Kotlin, XML views), rebuilt in Rust with [Dioxus](https://dioxuslabs.com), one commit at a time.

The question behind it: how far does Dioxus get on Android, and where does it drift from a native app? The short answer is that the whole app works. The drift is not in the screens. It is in what Android gives a native app for free: BACK, state that survives navigation, and the app icon.

<p align="center">
  <img src="docs/demo.gif" alt="Screens of the app: loading animation, character grid, character details and search results" width="300">
</p>

## Read it side by side

The git log is the main artifact.

- **`Mirrors <hash>: <subject>`**: the commit adds what that commit of the original adds, its mistakes included.
- **`Departs from <hash>: <subject>`**: the commit fixes a flaw that the original commit introduced. These come after the mirror is complete.

Original commits about icons, the splash screen, Gradle, the IDE and docs have no counterpart. [docs/DRIFT.md](docs/DRIFT.md) lists what differs, why, and what was not tested.

## Main findings

| Topic | Native app | Dioxus 0.7 on Android |
|---|---|---|
| BACK | The Navigation Component handles it | BACK closes the app from any screen; this app adds its own [router history](app/src/ui/web_view_history.rs) |
| State | Fragment, ViewModel and view state survive navigation | A route's local state is lost when it closes; what must survive lives above the router |
| `INTERNET` permission | Needed for network calls | Needed to draw at all: the renderer talks to the WebView over a local socket |
| Dark mode or font scale change | The activity is recreated | The app crashes, unless the manifest declares those changes |
| App icon, splash screen | Resources and a theme | No supported setting found |
| Navigation module | The graph names screens in XML | A route needs its screen at compile time, so the app crate passes the screens in |

Three findings were reported upstream: [BACK](https://github.com/DioxusLabs/dioxus/issues/5155#issuecomment-7968286146), [app icon](https://github.com/DioxusLabs/dioxus/issues/3685#issuecomment-7888117393) and [a blank page in the 0.8 alpha](https://github.com/DioxusLabs/dioxus/pull/6081#issuecomment-7889223610), which is why this app stays on 0.7.

## Structure

The crates follow the modules of the original.

```
app                 entry point, dependency wiring, router history, CSS
navigation          routes
feature/home        character grid and search
feature/detail      character details
core/presentation   shared components, Lottie view, UI models
core/domain         entity, repository contract, use cases
core/data           API client, mapping, repository
core/common         response state, mapper contracts
```

| Original | Here |
|---|---|
| Fragments, XML layouts, ViewBinding | Dioxus components, CSS |
| ViewModel, LiveData | View model structs with signals, provided above the router |
| Flow | An `emit` callback |
| Hilt | Constructor injection through `provide_*` functions |
| Retrofit, Gson | reqwest, serde |
| Coil | `<img>` |
| lottie-android | lottie-web, bundled |
| MockWebServer, Mockito, Truth, Turbine | wiremock, hand-written stubs, `assert_eq!` |

## Build and test

You need Rust, the [Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started/), and the Android SDK and NDK.

```sh
rustup target add x86_64-linux-android
dx build --android --target x86_64-linux-android -p bending-buddies
cargo test --workspace --no-default-features
```

That target is for an x86_64 emulator, the only setup this app has run on. `--no-default-features` leaves the renderer out, so the tests need no Android or desktop libraries.

## Credits

Character data comes from the [Last Airbender API](https://last-airbender-api.fly.dev/). The characters and their images belong to their owners; this is a non-commercial learning project. [lottie-web](https://github.com/airbnb/lottie-web) is bundled under its [MIT license](core/presentation/assets/vendor/lottie-web.LICENSE).

## License

[MIT](LICENSE)
