# Changelog

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project follows [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-26

### Added

- Character grid, search by name and detail screen, rebuilt from BendingBuddies commit by commit.
- System BACK support through a router history that follows the WebView.
- Lottie loading animation.
- Tests for the API client, data source, repository, use cases, view models and routes.

### Fixed

Flaws carried over from the original app:

- Search and the full list no longer depend on the API's default page size.
- Detail opens the character that was tapped.
- The loading animation ends when a request fails.
- A late answer no longer replaces a newer one.
- A search can be narrowed, widened or typed slowly.
- The keyboard stays open while a search runs.

[0.1.0]: https://github.com/AhmetSIRIM/bending-buddies-dioxus/releases/tag/v0.1.0
