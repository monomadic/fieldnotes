# Native Metal waveform bars inside a Figleaf pass

**Problem.** Two scrolling waveforms needed hundreds of rectangles per
frame. Caching the static controls still left Figleaf preparing moving bars.
Cue marks, loop shading, text and playheads had to keep their paint order.

**Setup.** 2026-12-31, Apple M4 Pro, macOS 26.5, wgpu 30.0.2 and Figleaf
`8ba3ebb`. The release build used a 2720 × 1720 offscreen BGRA8Unorm target
and two synthetic tracks playing at 48 kHz.

**What worked.** Keep one wgpu device and queue. Request
`Features::PASSTHROUGH_SHADERS` on the Metal device and supply trusted MSL to
`create_shader_module_passthrough`. Use an explicit pipeline layout. The bar
shader reads only per-instance attributes, so its bind group layout list is
empty. A 56-byte instance carries the bar edges, clip edges, straight RGBA
and physical viewport size. Draw six vertices per instance.

Record each instance at the current foreground canvas length. Merge adjacent
instances only at the same boundary. For insertion counts 2, 2, 7, 7, 7,
draw Figleaf items `0..2`, instances `0..2`, items `2..7`, instances `2..5`
and finally items `7..end`. Rebind the bar pipeline and instance buffer
each time. The cached background needs a separate refresh pass only when
dirty. The background copy, bars and Figleaf overlays share one output pass.

Six runs per mode covered all orders of three renderers. Each ran for eight
seconds after three seconds of warm-up. Holding the background cache fixed,
switching the bars from Figleaf to MSL reduced median process CPU from
28.80% to 24.34% of one core. Mean GPU time per frame went from 2.22 to
2.10 ms and p95 redraw through GPU completion from 6.84 to 5.90 ms. This
measures bar preparation and drawing together. It excludes presentation.

**What failed.** Strict pixel identity held for cached Figleaf but failed
for Metal at antialiased bar edges. Across 64 frames, 26 differed by at
most one 8-bit level. Ordered hit targets matched. Check edge locations and
overlays before adopting that tolerance in a different app. The shader was
tested on non-sRGB targets. Broadlands keeps Figleaf bars on sRGB targets.

**Source.** Broadlands `917471d` contains the
[pass and pipeline](https://github.com/monomadic/broadlands/blob/917471d1016758cb38100d54978f192588b6e89f/crates/bl-app/src/scene.rs),
[MSL shader](https://github.com/monomadic/broadlands/blob/917471d1016758cb38100d54978f192588b6e89f/crates/bl-app/src/bars.metal)
and [benchmark method](https://github.com/monomadic/broadlands/blob/917471d1016758cb38100d54978f192588b6e89f/docs/rendering.md).
Use the [Rust examples and porting checklist](https://github.com/monomadic/broadlands/blob/110130b04be157590935f419bc40e54f5d930d98/docs/figleaf-metal.md)
for the exact shader interface and draw loop.
