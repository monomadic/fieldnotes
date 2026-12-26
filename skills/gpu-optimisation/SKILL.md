---
name: gpu-optimisation
description: How to make AI model inference faster on a GPU (Metal, MPSGraph, Core ML, MLX), with measured cases. Load it when a model port, plugin or renderer is too slow, when you are asked for optimisation options, and before you say that something is already optimal, kernel-bound or at the hardware limit. Not for training, and not for CPU-only code.
---

# Making model inference faster on a GPU

The method below comes from four finished pieces of work on an Apple M4 Pro.
Each rule names the case that taught it. Open a case when you need its
numbers or its dead ends.

| Case | Open it when |
|---|---|
| [RIFE interpolation, 2.7 times faster](cases/rife-metal.md) | A convolutional model spends its time between the convolutions |
| [Diffusion upscaler, 37.6 s to 13.5 s](cases/wonder3-host-traffic.md) | A port is slower than the vendor's runtime, or holds tensors on the host between operations |
| [Hybrid plugin: screening twelve ideas](cases/hybrid-screening.md) | You have a list of candidate optimisations, or a precision change looks promising |
| [Video inpainting: layout and memory](cases/minimax-remover-video.md) | A video model uses 3D convolutions, or memory is the limit |

## Rules

These are rules. Each has cost real time when broken.

1. **Read what the project has already measured before proposing anything.**
   Look for a profile, an optimisation log and a list of rejected ideas, in
   this repo and its siblings. In the hybrid case an agent ranked six options
   from older documents; within a week the log showed two of them rejected and
   one estimate withdrawn.
2. **Measure where the user waits.** Name the boundary: the plugin call, the
   export, the preview request. A faster kernel that does not move that number
   is not a result.
3. **Find out whether the time is arithmetic or plumbing before choosing a
   technique.** Count the model's multiply-adds from its weight shapes and
   divide by the throughput you measure on one large product or convolution
   alone. On the M4 Pro that was about 6.5 to 9 TFLOPS (6.5 measured on
   convolutions; 7 and 9 worked out from recorded timings). RIFE's arithmetic
   explained 12 ms of 80; the diffusion port's VAE spent two thirds of its
   time outside GPU execution. Both were plumbing problems.
4. **Remove plumbing in this order:** work nobody reads, then reordering by
   exact identities (resize before concatenate), then keeping tensors on the
   device between operations, then fusing small graph runs, then replacing an
   operation with a cheaper exact equivalent. Hand-write a kernel last.
5. **Keep the original path as the default and the oracle.** Every candidate
   is opt-in until it is signed off. Where a change only rearranges work,
   require identical output bits, on tiny and odd sizes as well as the
   production size.
6. **When the arithmetic is all that is left, say what would still reduce
   it.** "Kernel-bound" closes the plumbing question only. The remaining
   levers are fewer pixels, a smaller network for one stage, fewer model
   calls, and work reused across frames. Each changes the output, so each
   needs a quality gate. In the hybrid case the VAE had been declared finished
   and a smaller trained VAE then cut export time by 29.5%.
7. **Set the quality gate before looking at the candidate.** Write the
   thresholds first (PSNR, mean difference, worst local block), then run.
8. **Compare variants only within one interleaved run, in both orders.**
   Never across runs. Report wins out of N and every sample. In the hybrid
   case one control run took twice as long as the next two for no cause that
   was found.
9. **A probe's control must be the path that ships.** Three probes of the
   same half-precision question gave "2.6 to 3.2 times slower", "9 to 18%
   faster" and "no difference". Only the third used the shipping precision as
   its control, held the feeds on the device and ran both orders.
10. **Record every rejected idea with its reason,** so nobody repeats it and
    somebody can retry it when the reason goes away.

## The user's preferences

These are preferences, not rules. A project's own AGENTS.md wins.

- **Quality comes before matching the vendor.** A change that improves output
  at the cost of vendor parity should be raised with the user, not dropped
  and not adopted silently.
- **Each improvement is its own named option with its measured effect.**
  Defaults change only after a review the user has seen.
- **Tooling is Rust.** Validators, comparisons and benchmarks are Rust; Python
  only where the reference itself is a Python runtime.

## Where the gains were

| Technique | Measured effect | Case |
|---|---|---|
| Resize each input before concatenating | 34.6 ms of 88 saved, bit-exact | RIFE |
| Keep activations on the device between operations | 37.6 s to 15.7 s a frame, bit-exact | Diffusion upscaler |
| A smaller trained network for one stage | 29.5% less export time, output 38 to 39 dB away | Hybrid |
| Keep the loaded model between preview requests | 5.6 s to 1.7 s a repeat request | Hybrid |
| 3D convolutions with temporal stride 1 run as 2D | 10.3 s to 1.4 s for four frames | Video inpainting |
| Fuse a chain of small dispatches into one kernel | About 2 times, on top of the above | RIFE |
| One graph per transformer block instead of fourteen | 0.29 s of 14 s | Diffusion upscaler |

The pattern: the large gains came from removing data movement and from
changing what work is done. Fusing graphs that were already on the device
gave a few percent.

## What did not work

Check the case before retrying any of these.

- **Half-precision matrix products** in place of BF16 on MPSGraph: no gain at
  transformer projection shapes (hybrid). They did help a model with full
  attention over 14,040 tokens (video inpainting).
- **Processing at reduced size and scaling up:** 3.4 times faster at half
  size, worse on every test image (hybrid).
- **A narrower tile overlap:** 5.4% faster, and it changed texture inside the
  tiles, not only at the seams (hybrid).
- **Compiling a large fused graph at the default optimisation level:** the
  first frame took 7 s longer (diffusion upscaler).
- **Padding a channel count or merging convolutions:** MPSGraph chose
  different arithmetic and the bits changed at small sizes (RIFE).
- **Summing separately timed sections,** or subtracting the timings of graph
  prefixes: both gave figures that never appeared in a real run (RIFE).

## Before you say it can't be made faster

Work through this list and report what you tried, what you measured and what
is left.

- [ ] Have you read this project's profile, optimisation log and rejected
      list, and those of sibling projects that share the engine?
- [ ] Do you have an arithmetic budget: multiply-adds divided by measured
      throughput, compared with wall time?
- [ ] Do tensors leave the device between operations? Count the readbacks and
      uploads per frame.
- [ ] Does any operation write an output nobody reads, or work at a larger
      size than its consumer needs?
- [ ] Is the model reloaded, or its graphs recompiled, between user actions?
- [ ] What does the first frame cost against a warm one, and does the user's
      workload pay the first-frame cost?
- [ ] Is there a smaller trained network for one stage: a newer release of
      the same family, a distilled decoder, a lighter tier?
- [ ] Can exact duplicate frames or unchanged regions skip the model?
- [ ] For a newer model in the same family, have you compared its weights
      with the one already ported? It may differ in one stage only.
- [ ] Is your "limit" a measurement on this hardware, or a figure carried over
      from another document?

If every box is checked, say "I found no further gain" and list what is
untried. Do not say there is none.
