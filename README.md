# vibefm

[![CI](https://github.com/fm1-rust/vibefm/actions/workflows/vibefm.yml/badge.svg)](https://github.com/fm1-rust/vibefm/actions/workflows/vibefm.yml)

Rust wrapper for the VIBE FM C/Wasm SDK. Write a `no_std` instrument, build a
single WebAssembly module, and play it in the VIBE FM Playground or desktop
host. The crate works independently of any particular synthesizer or UI library.

## Play the example

The [Tone instrument](examples/tone/src/lib.rs) plays a 440 Hz triangle wave.
Hold a pad or key, or tap F1 to latch the tone. The screen and gate output
follow the playing state.

Install Rust 1.100.1 and Zig 0.13.0. From this repository's root, run

```sh
rustup toolchain install 1.100.1 --profile minimal --target wasm32-unknown-unknown
git clone https://github.com/Vibe-FM-SDK/vibe-fm-sdk.git ../vibe-fm-sdk
git -C ../vibe-fm-sdk checkout --detach bf4b58f8d85a8ead9baae9d456412a438deaa630
export VIBE_SDK_DIR="$(cd ../vibe-fm-sdk && pwd)"
cargo +1.100.1 build --locked --release -p tone --target wasm32-unknown-unknown
```

Load `target/wasm32-unknown-unknown/release/tone.wasm` in the
[Playground](https://play.thefirmwarehub.com/). To check it locally, install
Node.js and WABT, then run

```sh
node "$VIBE_SDK_DIR/tools/vibe-check.mjs" target/wasm32-unknown-unknown/release/tone.wasm \
    --manifest examples/tone/firmware.json
```

Rust 1.100.1 warns that the Wasm atomics target feature used for shared
memory is unstable. The SDK checker validates the linked module's features
and its support for parallel audio.

## Write an instrument

1. Create a library crate with `crate-type = ["cdylib"]` and add `vibefm` as a
   dependency. Copy this repository's [target settings](.cargo/config.toml)
   into your workspace's `.cargo/config.toml` and its
   [release profile](Cargo.toml) into your workspace manifest. The firmware
   build uses one `cdylib` with full LTO so Rust links `core` into the
   shared-memory module. For a crate that also produces an `rlib`, select the
   firmware explicitly with `cargo rustc --lib --release --target
   wasm32-unknown-unknown --crate-type cdylib`. Set `VIBE_SDK_DIR` to an **absolute**
   SDK checkout path and put `zig` on your path, or set `ZIG` to the executable.
2. Implement `Firmware`. Return your control and audio state from `init` at
   the host's sample rate. The host serializes `event` and `draw` and can call
   `audio` concurrently. Tone shares a single atomic gate flag. Its oscillator
   phase belongs exclusively to the audio callback.
3. Handle `Event` values in `event`. The default delivers raw key, pad and MIDI
   events. Set `Firmware::NOTES` to let the C SDK translate them to notes,
   retaining source, MIDI channel and velocity. The control callbacks can set
   CV in volts, gate level and encoder indicators through `ControlHost`.
4. Draw into a borrowed 480 × 320 RGB565 `Framebuffer`. The optional
   `embedded-graphics` feature implements `DrawTarget<Color = Rgb565>`.
   Fill both stereo slices in `audio`. Each callback receives 1–256 frames
   and an optional first audio input.
5. Invoke `vibefm::firmware!(YourInstrument)` once and provide a Wasm panic
   handler, as in Tone. Build from your workspace root. Cargo compiles and
   links the upstream C runtime and fonts into the module. For the desktop
   plugin bundle, package `<id>.wasm` and `<id>.json` with the SDK notices
   and the notices for your instrument's assets.

`cargo test --all-features` runs on the host without Zig or an SDK checkout.
Native instrument tests can implement `ControlHost` to inspect pitch, gate
and encoder changes. The initial API covers the main callbacks, note input,
panel controls, basic I/O and display. Additional SDK event kinds are
available through `Event::Other`.

## Sequencers and large instruments

SDK 31 is the minimum for the Wasm build. Existing `Firmware` implementations
keep control-side CV and gate. The host can now also drive pad and button
lights, set captions, and read and write named files. Finish writes during
`Event::Save`. A `ShiftCancelled` hands navigation to the host without
committing a pending selection.

Implement `InPlace` and register with `vibefm::firmware!(in_place Rack)`
for direct access to the previous control and audio slots. Both flows are
quiescent at startup. Drop the old borrowers before reusing shared storage.
Keep one `AudioOut` in the audio state, claim it at exclusive startup, and
call `begin_block` before processing events. A failed `send_at` requires
recovery if it could leave a note on. Control-side CV and gate are disabled
in this mode.

The render callback receives an optional transport snapshot for the first
sample of each block. An absent snapshot indicates a free clock. A present
snapshot can describe a stopped session. Follow host beat and tempo without
sending them back. Only request play or tempo changes on a user gesture.
SDK 31 forwards these requests to a participating Ableton Link session.
A DAW, MIDI clock, or browser may ignore them.

## License

The Rust wrapper is available under the [Apache License, Version 2.0](LICENSE-APACHE)
or the [MIT License](LICENSE-MIT). The linked C runtime and fonts carry their
own [upstream license and notices](https://github.com/Vibe-FM-SDK/vibe-fm-sdk/tree/1c7b938cc89b9ac505b376161244a4d4249eefec/sdk).
