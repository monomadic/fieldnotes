# A diffusion upscaler port: 37.6 s to 13.5 s a frame by leaving tensors on the GPU

**Problem.** A Rust and Metal port of a one-step diffusion upscaler (a VAE
encoder, a 32-block transformer and a VAE decoder, tiled) took 37.6 s for a
warm 1080p frame. The vendor's PyTorch runtime took 19.1 s on the same
machine. The port matched the vendor bit for bit, and every change had to
keep that.

**Setup.** 2 to 4 December 2026. Apple M4 Pro, 14 cores, 48 GiB, macOS 26.5.
Synthetic 1920×1080 frames, warm frames from one process, compared by output
hash. The machine was often busy; noisy runs are named in the source.

## What worked

The first profile split each stage into GPU execution, copies between host
and device, and host arithmetic:

| VAE decode, 15 tiles | Seconds |
|---|---:|
| GPU graph execution | 4.7 |
| Host to device and back | 4.7 |
| Host arithmetic (normalisation, SiLU, checks) | 3.8 |
| Whole stage | 13.3 |
| Vendor, whole stage | 4.3 |

GPU execution alone was already close to the vendor's stage time. The port
returned every activation to host memory as float32 between operations.

| Step | Warm 1080p frame |
|---|---:|
| Start | 37.6 s |
| Normalisation, SiLU and convolution in one graph; tile activations and the transformer's streams kept on the device | 15.7 s (vendor 20.1 s in the same session) |
| Skip intermediate block readbacks, cache rotary tables | 13.73 s to 13.34 s |
| One graph per transformer block instead of five plus nine small ones | 0.29 s saved |
| Thread the host colour pass and drop unused copies | 0.27 s to 0.06 s for that pass |
| One graph per VAE residual block, then two graphs per tile | 0.13 s, then 0.24 s more |

Every step left all recorded output hashes unchanged.

Findings that transfer:

- **A graph launch is cheap, about 0.2 ms. A large tensor crossing between
  two runs is not:** 4.4 ms for an 8160×6912 tensor. Fuse where big tensors
  cross, not everywhere.
- **Keeping the loaded model between renders** took a second session from
  4.19 s to 0.20 s. The plugin had not implemented the host's reset hook, so
  every render reloaded the weights.
- **A code comment said a mean had to run in its own graph to keep its bits.**
  Tested, 0 of 32,640 values differed when fused. Test inherited constraints.

## What failed

- **Relaxed rounding or float16 was measured before being built, and not
  built.** The three matrix products per block were 6.0 s of the
  transformer's 7.85 s, running at about 3.5 trillion multiply-adds a second.
  The rounding steps they would have removed came to under 0.9 s. The
  float16 figure from this probe was later found to be wrong; see
  [the hybrid case](hybrid-screening.md).
- **Compiling the fused tile graph at the default level** made the first
  frame 7 s slower, because a whole tile is one large graph per shape.
  Compiling at `MPSGraphOptimizationLevel0` removed the cost with the same
  values and the same warm time.
- **A 16-pixel tile overlap** left visible seams (seam step 14% above the
  rest of the frame). A 32-pixel overlap saved 0.8 s and looked acceptable
  here, then failed a quality screen on another adapter.
- **Larger tiles bought nothing.** VAE time followed the pixel area
  processed, whatever the tile size.

After these steps the profile said the frame was bound by its matrix
products and convolutions. That was true of the plumbing and was read as
"nothing left". Three weeks later a smaller trained VAE cut export time by
29.5%.

## Source

`topaz-kit`, `doc/wonder3-stage-profile.md` and
`doc/wonder3-engine-benchmark.md` (commit `a38d10b`). The engine is in
`topaz-rs` (`src/wonder_metal`) on the `metal-bridge` crate. Weights and
captures stay on the test machine.
