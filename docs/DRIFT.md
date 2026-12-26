# Drift log

Where this app differs from [BendingBuddies](https://github.com/AhmetSIRIM/BendingBuddies), and why. Measured with Dioxus 0.7.10 on an x86_64 emulator with API level 35, in debug builds.

## The platform behaves differently

**BACK closes the app.** The router keeps its history in memory. The WebView sees one page, so Android closes the activity from any screen. [`WebViewHistory`](../app/src/ui/web_view_history.rs) implements the router's `History` trait and repeats each push in the WebView's history. It assumes that nothing else writes to that history.

**Leaving a route destroys its state.** A native fragment stays on the back stack with its fields, and its view state is restored. A Dioxus route unmounts. The list, the search text and the scroll position are therefore kept in a context above the router. One effect is better than the original: its search collectors pile up on every return, while here they end with the route.

**Drawing needs the `INTERNET` permission.** The renderer opens a local TCP socket to the WebView. Without the permission the app panics at launch with `Failed to bind local TCP listener for edit socket: PermissionDenied`. The permission is therefore in the first commit, earlier than in the original.

**Some configuration changes crash the app.** A dark mode or font scale change recreates the activity, which Dioxus 0.7 does not survive. The custom manifest declares these changes, so the activity stays. The page does not follow the new setting.

**No icon, no splash screen.** No supported setting had an effect, so those original commits have no counterpart.

**A route must know its screen.** The original's navigation graph names fragments in XML, so its module needs no dependency on the features. A Rust route names a component, which would make the crates depend on each other in a circle. The app crate passes the screens in through `MainNavGraph`.

**A name is part of a path.** The router does not escape `/`, so "Dock/Xu/Bushi" broke the route. `NameSegment` escapes it. The original passes the name as an argument and has no such problem.

## The tools behave differently

- **Crash on an empty list:** `first()` throws in Kotlin and returns an `Option` in Rust. Where the original crashes, the mirror commits show an empty card and log a warning.
- **Error tests:** in the original they pass because Mockito returns `null` for a non-null type. Here a saboteur returns an error.
- **Lottie:** lottie-web does not pause a hidden animation, lottie-android does. The component pauses it.
- **Lint:** the `Routable` macro triggers a compiler warning for a text argument. The navigation crate declares it as expected, so the build says when it is no longer needed.
- **Text length** is counted in characters, not in UTF-16 units. An emoji counts as one.

## It looks different

- The toast is drawn in the page and does not look like the system's.
- The progress bar of the earlier commits is a CSS arc.
- Colours follow the light theme only.
- Images have no cache of their own beyond the WebView's.

## Fixed after the mirror

The mirror commits keep the original's flaws, so that both logs compare. These commits then fix them:

| Flaw in the original | Now |
|---|---|
| The page size is sent as the word `NUMBER`, and a search has none, so the API cuts it off at its default | A real page size on both requests |
| Detail shows the first match for the first word of a name; one Iroh can open the other | The character with the exact name |
| After an error the loading animation stays forever | It ends; the list keeps its items |
| Requests race, and a late answer can replace a newer one | A new request cancels the previous one |
| Whether a search runs depends on the length of the list, so typing slowly or narrowing a search does nothing | It depends on the text and on the latest request |
| Repository and use case tests check a fake that replaces the class under test | They run the real classes |
| The keyboard closes at every request | It closes on the search key or when the list is dragged |

## Known limits

- The API reads a name as a pattern. A search with `(` or `\` fails with a server error.
- Every error shows the same text.
- There is no retry button. A failed request runs again on the next change of the text, or on return from Detail.

## What was checked, and how

- **Mirror commits:** built and run on the emulator, including search, offline start and the BACK sequences. Commits that only add tests were checked by running the tests.
- **Fixes after the mirror:** every commit builds and passes its tests. On the emulator, only the keyboard behaviour and slow typing were tried. The other fixes rest on unit tests.
- **Not covered by a test or a run:** that the loading animation ends after a failed request, and the scroll position after the fixes.
- **Not tried at all:** a physical device, a release build and the ARM target.
