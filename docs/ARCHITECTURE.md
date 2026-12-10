# Salpakan hybrid architecture

## Ownership boundaries

- **Rust + Macroquad (Android application):** rendering, input, screens, board state, turn state, army setup, legal-move generation, combat resolution, win conditions, persistence, and validation.
- **Perl (AI strategy):** evaluates a list of legal move candidates and returns the chosen candidate index. Perl never mutates the board and cannot submit an illegal move.
- **JSON Lines protocol v1:** Rust serializes an AI request; Perl emits one response. The protocol version is checked on both sides.

## Request contract

Rust sends `protocol_version`, `difficulty`, and `legal_moves`. Each candidate includes source/destination coordinates and engine-computed capture, position, mobility, and tie-breaker values.

Perl returns `protocol_version`, `selected_index`, and an optional explanation. Rust validates the version and index, then revalidates the selected move against the current board before applying it.

## Android runtime strategy

Android does not ship a Perl executable. Running a child executable from an app-writable directory is not an acceptable packaging assumption. The intended production integration is to build Perl as an Android-compatible native library for each shipped ABI, expose a small C/JNI wrapper around the Perl embedding API, and call that wrapper from Rust through a narrow FFI boundary. Perl's core runtime and required modules must be packaged in the app's private native/assets layout. Do not expose a general-purpose arbitrary-script execution API.

A documented Perl-cross route has been tested with Android NDK 24 and Perl 5.36 for AArch64, and current Perl documentation still describes Android cross-compilation. This is evidence that cross-compilation is feasible, not proof that this repository's runtime is built or packaged. References: `perlandroid` in the Perl documentation and the perl-cross Android target notes.

### Required integration gates

1. Pin a Perl source release and a reproducible perl-cross/NDK toolchain version.
2. Build for the first target ABI, `arm64-v8a` / `aarch64-linux-android`, using the NDK API level supported by the app.
3. Produce and inspect the Perl shared library and headers; record all runtime data files and required core modules.
4. Implement a minimal JNI/C wrapper that initializes Perl once, invokes only the fixed Salpakan strategy entry point, marshals UTF-8 JSON, and shuts down cleanly.
5. Add Rust FFI declarations and an Android implementation of `AiEngine`; keep the desktop process adapter for local development.
6. Package native libraries and Perl runtime data through the Android build, verify ABI alignment and Android linker dependencies, and test on an actual ARM64 device.
7. Measure cold-start time, steady-state move latency, memory use, repeated-call stability, and clean shutdown. Add malformed input and Perl runtime failure tests.
8. Add additional ABIs only when they are explicitly supported and tested.

Until these gates pass, the Android Rust adapter must return an explicit runtime-unavailable error. Never silently substitute a Rust AI while describing the build as Perl-powered.

## Current implementation status

- Perl strategy module: implemented.
- JSON Lines bridge: implemented for desktop process use.
- Rust protocol types and desktop process adapter: implemented.
- Protocol v1 checks, candidate validation, and Perl unit tests: committed.
- Android embedded Perl runtime, JNI wrapper, Rust Android FFI, APK packaging, and device tests: **not implemented / not verified**.
- The current Macroquad screen remains a UI scaffold, not a playable game.

## Security and correctness

- Perl receives only engine-generated legal candidates, never raw authority to mutate game state.
- Treat all Perl output as untrusted; validate protocol version, JSON shape, index bounds, and move legality in Rust.
- Keep secrets and network dependencies out of the offline AI path.
- Do not permit Perl to load arbitrary scripts, CPAN modules, or files from user-writable locations.
- Test malformed JSON, empty candidate lists, invalid indices, Perl process failure, protocol mismatch, and runtime absence.
