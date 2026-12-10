# Salpakan hybrid architecture

## Ownership boundaries

- **Rust + Macroquad (Android application):** rendering, input, screens, board state, turn state, army setup, legal-move generation, combat resolution, win conditions, persistence, and validation.
- **Perl (AI strategy):** evaluates a list of legal move candidates and returns the chosen candidate index. Perl never mutates the board and cannot submit an illegal move.
- **JSON Lines protocol v1:** Rust serializes an AI request; Perl emits one response. Protocol fields are versioned so the strategy implementation can evolve independently.

## Request contract

The Rust engine sends `protocol_version`, `difficulty`, and `legal_moves`. Each candidate includes source/destination coordinates and engine-computed capture, position, mobility, and tie-breaker values.

Perl returns `selected_index` and an optional explanation. Rust must validate the index and revalidate the selected move against the current board before applying it.

## Runtime status and Android constraint

The Perl module and JSON Lines bridge are implemented as source. A process adapter is available for desktop development where a Perl executable exists. Android does not provide a Perl executable by default; the Android adapter deliberately returns an explicit runtime-unavailable error. A compatible embedded/bundled Perl runtime (NDK/ABI build, licensing review, packaging, startup and memory tests) is a separate required integration gate before Perl AI can run in an APK.

Do not silently replace Perl with Rust on Android while claiming hybrid AI is active. Until the Perl runtime is packaged, the app must report AI unavailable or use a separately labelled temporary fallback.

## Security and correctness

- Perl receives only engine-generated legal candidates, never raw authority to mutate game state.
- Treat all Perl output as untrusted; validate protocol version, JSON shape, index bounds, and move legality in Rust.
- Keep secrets and network dependencies out of the offline AI path.
- Test malformed JSON, empty candidate lists, invalid indices, Perl process failure, and runtime absence.
