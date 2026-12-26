# A video inpainting model: convolution layout, weight memory and half precision

**Problem.** A Rust and MPSGraph port of a public video removal model (a
30-block transformer and a causal video VAE) had to run an 81-frame 832×480
clip on a 48 GiB machine. The PyTorch reference ran out of memory at 33
frames.

**Setup.** 9 to 10 December 2026. Apple M4 Pro, 48 GiB, macOS 26.5. Every
stage was first matched to the public source in float32, to a relative error
of about 1e-6, and each change below was checked against that.

## What worked

| Change | Effect |
|---|---|
| Run the VAE's 3D convolutions with temporal stride 1 as 2D convolutions, in a short graph per part of the VAE | Four frames encode in 1.4 s, was 10.3 s; a latent frame decodes in 2.3 s, was 11.0 s |
| Keep weights on the device only, in the float16 they are published in, and widen them inside the graph | One transformer pass peaks at 2.9 GB, was 9.4 GB; float32 result unchanged |
| Half-precision matrix products and attention, with normalisation and the token stream in float32 | Transformer 1.7 times faster at 14,040 tokens; no quality score moved |
| Half-precision VAE | 7 to 9 GB less memory; a pixel moves by up to two 8-bit levels |

- **Graph size trades against memory.** The 2D VAE as one graph took 38 GB.
  A graph per part took 16 GB and was faster as well.
- **The half-precision gain was in attention.** This model attends over all
  tokens, so attention is half of a pass. A model with windowed attention and
  large projections [saw no gain](hybrid-screening.md) from the same change.
  Do not carry the 1.7 times figure to another architecture.

## What failed

- **Keeping the tokens on the device between blocks** saved little here: 238 s
  to 227 s. Attention was the cost, not the copies.
- **The half-precision VAE alone was no faster** until the convolutions were
  2D; after that it was 1.3 times faster than float32.
- **The reference's sampler gave wrong results on the GPU** in PyTorch, in
  float16 and float32 alike. Moving only the sampler to the CPU fixed it.
  Test the sampler apart from the networks before blaming a network.

## Source

`topaz-kit`, `doc/minimax-remover.md` and `doc/methods-playbook.md`, commit
`a38d10b`; engine in `probes/minimax-remover`. The model's weights are
published under CC BY-NC 4.0 and are not copied here.
