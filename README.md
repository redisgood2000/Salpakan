# Salpakan — Rust + Perl hybrid Android game

Salpakan is an offline-first Game of the Generals implementation. The experimental native UI branch is `feature/rust-android-ui`; the existing Kotlin `main` branch remains unchanged.

## Selected architecture

- **Rust + Macroquad:** Android application, rendering, touch/input, board and turn state, legal-move generation, combat resolution, win conditions, and persistence.
- **Perl:** offline AI strategy evaluation. Perl receives only Rust-generated legal candidates and chooses among them; it never mutates game state.
- **JSON Lines v1:** versioned request/response boundary between Rust and Perl. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## AI integration status

The Perl strategy module is at `ai/Salpakan/AI.pm`, with a JSON Lines command bridge at `ai/bridge.pl`. Rust request/response types and a desktop Perl-process adapter are in `src/ai.rs`.

**Android runtime is not yet bundled.** Android does not ship with Perl. The Android adapter intentionally reports that the runtime is unavailable until an NDK/ABI-compatible embedded Perl runtime is built, packaged, and tested. Therefore the current UI prototype does not yet run the Perl AI and is not a completed playable game.

## Current UI

The Rust/Macroquad branch contains the first mobile UI scaffold: home, offline battle setup, 8 × 9 board presentation, rank guide, and settings. Piece interaction, legal movement, full rules, difficulty selection, AI turns, save/load, and APK export remain future implementation work.

## Build

The existing Kotlin APK workflow applies to the Kotlin project on `main`; it does not build this Rust branch. Rust Android packaging requires an Android NDK toolchain and a verified Perl runtime integration before an APK can be called hybrid-complete.
