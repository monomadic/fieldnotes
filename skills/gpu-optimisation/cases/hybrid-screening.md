# A hybrid upscaler plugin: twelve ideas screened, and a smaller VAE

**Problem.** A research plugin ran one vendor's tuning of a diffusion
transformer inside another model's single-frame pipeline. A warm 1080p frame
took about 14.5 s: about 8 s in the transformer and 6 s in the VAE. The
engine had just been through
[a round of plumbing removal](wonder3-host-traffic.md) and was described as
bound by its kernels. There is no vendor output for this combination, so
every change was judged against the current plugin and against clean
sources.

**Setup.** 19 to 26 December 2026. Apple M4 Pro, 48 GiB, macOS 26.5. Timings
at the plugin factory or the host's command-line export, one process per
arm, arms interleaved in both orders. Several runs were on battery with
other work on the machine; the source marks them.

## What worked

| Change | Effect | Status |
|---|---|---|
| Implement the host's session reset so the model stays loaded | Median repeat preview 5.618 s to 1.727 s | On |
| Restore the source's low-frequency colour after the render | Colour error down 28.3% over 50 cases | Opt-in |
| Reuse the result for exact duplicate frames | Skips the model for held frames | Opt-in |
| Replace the VAE with a smaller trained one from a newer release in the same family | Three-frame 1080p export 46.62 s to 32.87 s, 29.5% less; output 38 to 39 dB from the standard VAE | Opt-in, experimental |

How the smaller VAE was found and fitted:

- **Compare the new release's weights with the ported model first.** The new
  release shared its transformer files with the old one and differed only in
  the VAE. That turned a new port into a swap of one stage.
- **Substitute in steps and time each:** decoder only (4.2% less), encoder
  and decoder as dense weights (17.8%, a noisy run), then the decoder's
  grouped convolutions run as grouped (22.1% less than the installed plugin).
- **Check intermediate activations against the vendor before trusting a
  tile.** The first build used 32 normalisation groups everywhere and scored
  19.9 and 24.4 dB against the vendor's decoder. A sweep found 16 groups at
  64 and 128 channels; the corrected build scored 52.2 and 51.1 dB.
- **Time the interactive path separately.** The dense pair won the export
  and lost the preview edit (1.990 s against 1.732 s).

## What failed

- **A 32-pixel tile overlap.** It saved 5.4% of a warm frame. Three of four
  frames missed the 40 dB threshold set beforehand (33.5 to 40.5 dB), and
  texture changed inside tiles, not only in the seam bands. The switch was
  removed.
- **Processing at reduced size.** Half size took 0.49 s against 1.66 s at
  512×512, and every one of ten images scored worse against the clean
  source. At 75% two of ten improved.
- **Half-precision products.** See below.
- **Carrying fine detail along estimated motion to reduce flicker.** It
  measured well on panning stills and left streaks on a face that was
  uncovered during the shot. It stays off by default.
- **Weight packing formats and noise moved along the motion** were screened
  and rejected or left unimplemented; the source has the detail.

## Three probes, three answers

The question was whether float16 matrix products would beat the shipping
BF16 path at the transformer's projection shapes (8160 rows, 2560 to 6912
and similar).

| Probe | Result | What was wrong with it |
|---|---|---|
| Cast BF16 device tensors to float16 inside the timed graph | 2.6 to 3.2 times slower | It timed the casts |
| Native float16 feeds against a float32 control, best of eight, busy machine | 9 to 18% faster | The control was float32, not the shipping BF16 path; one order only |
| BF16 and float16 feeds both resident, one warm-up, eight calls, both orders | 45.7 ms against 45.8 ms: no difference | None found |

The second probe produced an estimate of 0.6 to 1.0 s a frame that went into
advice to the user and had to be withdrawn. A probe answers the question its
control asks. Use the path that ships as the control, keep feeds on the
device before timing, and run both orders.

## Other lessons

- **One control run took twice as long as the two that followed** (25.5 s
  against 12.6 s a warm frame) with no thermal warning and no cause found.
  It was kept in the receipt and excluded from the comparison. A single
  unpaired run can be that far off.
- **Recommendations made from older documents went stale within a week.**
  An agent ranked six options from the profile and quality notes; the
  optimisation log written afterwards rejected two and reversed a third.
  Check for a log dated after the documents you are reading.

## Source

`topaz-kit`, `doc/wonder-precise-optimisation.md` (the measurement log and
Pass 5) and `doc/starlight-fast3-assessment.md`, commit `a38d10b`. Engine
option in `topaz-rs` commit `490bacc`. Weights, captures and renders stay on
the test machine.
