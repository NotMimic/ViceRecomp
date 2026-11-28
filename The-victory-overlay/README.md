# The-victory-overlay

A standalone Rust/egui preview of the VICTORY performance HUD concept.

## Run on Windows

1. Install the stable Rust toolchain using rustup.
2. Open PowerShell in this folder.
3. Run:

```powershell
cargo run --release
```

The first build downloads Rust crates and may take a few minutes.

## Controls

- `F3`: show/hide the HUD
- `Esc`: close the preview
- Bottom controls: adjust opacity, scale, and shader section visibility

## What is implemented

- 280 px target HUD width (scalable 80–120%)
- Vice City-inspired cyan/pink theme
- FPS and frame-time display with animated demo values
- CPU/GPU load, GPU temperature, VRAM and RAM display
- Expandable shader statistics panel
- Shader cache and translation-time display
- Opacity control and F3 visibility toggle

## Important: preview vs. live integration

This is a runnable UI prototype. The changing FPS and all hardware/shader figures are illustrative demo values. It does **not** read live VIctory, D3D12, Windows hardware sensors, or the game's shader pipeline yet.

The current VIctory source has useful instrumentation points: `pipeline.rs` times first-use shader translation, records whether the shader cache was used, and logs the shader stage/hash. It also has a pipeline cache API. These are good foundations for a later data bridge. The HUD must not label emulator console-reported memory as physical host VRAM.

## Integration plan for the VIctory source tree

1. Add a small `victory-profile` or `performance` module containing a thread-safe snapshot (`Arc<RwLock<PerformanceSnapshot>>` or atomics).
2. Instrument pipeline creation/binding and shader translation in `crates/victory-gpu/src/pipeline.rs`. Record counters by shader stage, cache hit/miss, translation duration, and failures. Use bounded counters/histograms; do not log every frame.
3. Record frame durations at the actual frame boundary. The existing frame pacing module alone should not be treated as a complete presentation/FPS source.
4. Add a host metrics provider for Windows CPU/GPU/memory data, clearly distinguishing unavailable values from zero.
5. Connect a renderer/window presentation path before drawing the HUD in the emulator. This prototype uses its own eframe window and is not an in-game overlay.
6. Keep UI rendering on its own UI thread and publish snapshots from emulator worker threads; avoid blocking the render path.

## Shader metric definitions

- **Pipelines seen**: unique pipeline objects observed by the instrumentation.
- **Pending pipelines**: pipeline builds still in progress, if the backend exposes a reliable state.
- **Shader stage counts**: unique shader hashes per stage, not a count of every bind.
- **Cache hit rate**: cache hits / (hits + misses); show `—` until there is data.
- **Translation time**: measured wall-clock duration for translation, with average and preferably p95.
- **Failures**: translation failures, separately from cache misses.

Numbers shown in the preview are placeholders and should not be used for performance diagnosis.
