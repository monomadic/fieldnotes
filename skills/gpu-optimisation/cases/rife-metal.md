# RIFE frame interpolation on Metal: 2.7 times faster with identical output

**Problem.** A Rust and MPSGraph port of RIFE 4.26 took about 88 ms per
generated 1080p frame at its highest tier. Real-time 30 to 60 fps needs
33.3 ms. The first proposal assumed the convolutions were the cost and
planned hand-written kernels.

**Setup.** 17 to 19 December 2026. Apple M4 Pro, 48 GiB, macOS 26.5, an
active desktop throughout (no idle baseline). No Metal System Trace was
available, so some per-operation costs stayed inferred.

## What worked

All figures are 1080p, highest tier, paired within one run. Output stayed
bit-identical to the original graph.

| Change | Effect |
|---|---|
| Baseline at the plugin call | 88.2 ms |
| Drop eight output channels of the last stage that nothing read | 3.9 ms saved |
| Resize each source before concatenating, not the concatenated tensor after | 34.6 ms saved, the largest single win, no new shaders |
| Pack a stage's inputs in a Metal kernel, not an MPSGraph concatenate | 18 to 20% more |
| Fuse each warp's nine dispatches into one | 2.8 ms saved |
| One kernel for shuffle, upsample, slice and accumulate | 18.7% more: 30.2 ms |
| A 4×4 stride-2 transposed convolution as four 2×2 convolutions | 10 to 17% more: 25.4 ms in a quiet run |
| 90-second HEVC export, decoded frames identical | 2.86 and 2.08 times faster in two runs |

How the wins were found:

- **An arithmetic budget.** About 80 GFLOP at a measured 6.5 TFLOPS is 12 ms,
  out of 80. That pointed at data movement.
- **Reading the graph, not the profiler.** Writing down the bytes each
  operation wrote showed 100 MB of concatenate writes per stage, against
  0.24 to 25 MB if resized first.
- **A copy control.** A plain Metal kernel moved the same bytes in about
  1.5 ms where the MPSGraph concatenate took about 10 ms.
- **A harness with three modes:** the bare call, the real plugin call, and a
  split mode with a wait after each section, used for attribution only.

## What failed

- **Summing split sections** gave 95 ms when uninterrupted runs measured 77
  to 85 ms. Every wait adds synchronisation.
- **Subtracting prefix timings** priced the concatenate at 14 ms. That figure
  never recurred; the compiler lays out each prefix differently.
- **Padding the first stage from 15 to 16 channels** changed 6,342 output
  bytes at 128×64. It passed at 1080p and 4K.
- **One grouped 3×3 convolution for the transposed convolution** passed
  impulse tests and changed 5,166 of 19,968 values on dense input.
- **The four 2×2 convolutions** failed on inputs of 2×3, 2×4 and 3×4, so
  they are used only where inputs are at least 4×4.
- **Measured alone, one change gave 44%; on top of an earlier change it gave
  3%.** Both removed the same traffic. Measure each change alone and
  cumulatively.

## Source

`rife-metal-rs`, `PROFILE.md` and `OPTIMISATION_PROPOSAL.md`, commits
`e6d51cb` to `53c2de9`. The full method, written as a prompt for an agent, is
`doc/optimisation-playbook.md` in `topaz-kit` (commit `978cd4d`).
