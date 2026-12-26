# From a working grid to real iPad video

## Problem and setup

December 27, 2026. Switchblade used winit 0.30, wgpu 30 and FilmCraft
0.8.0 on an A17 Pro iPad mini running iPadOS 27.0.1. The host had Xcode
27.3. A 480-tile demo worked. A silent H.264 test pattern worked too.
The user's copied videos produced blank tiles, then playback felt slow.

## Find which step failed

1. **Discovery.** Enable UIFileSharingEnabled and
   LSSupportsOpeningDocumentsInPlace in the signed plist. Create a visible
   Videos directory under the app's Documents on startup. Scan Documents
   recursively on a worker. In Files look under On My iPad, then the app.
   A launch-time scan needs a full quit and relaunch after copying. Check
   `xcrun devicectl device info files` with the appDataContainer domain,
   the app bundle identifier and Documents as subdirectory. This separated
   transfer success from display failure without copying user videos back.
2. **Cache.** The device held 146 videos, 144 thumbnail JPEGs and only three
   metadata records. The decoder had produced images. The renderer needed
   width, height and rotation from separate records to use them. Match each
   input against both artifacts using the application's own key function.
   After repair all 146 matched 144 pairs. Two entries shared keys under
   the size and modification-second policy. Matching keys do not prove
   byte identity.
3. **Probe.** Desktop relied on an external ffprobe fallback when multiple
   tracks or edits made format duration uncertain. On iOS use the in-process
   inspector and the video presentation duration when appropriate. Do not
   guess pixel format to get valid geometry. Test with a one-second picture
   track and two seconds of audio. The iPad playback timeline is one second,
   the desktop format reference two. Reuse valid cached JPEGs while repairing
   metadata. A run ended with signal 9. One decode worker and cache reuse
   completed the repair. The signal alone did not establish memory pressure.
4. **Decoder.** The original iOS release lacked VTDecompressionSessionDecodeFrame
   in `nm -u`. A global hardware toggle was set but no factory had registered.
   Compiling the decoder source alone failed because the H.264 restart helper
   was also macOS-only. Fix the platform crate's target dependencies, factory,
   registration, capability checks and restart helper together. Keep encoding
   separate. The installed SDK marked hardware-required decoding available
   from iOS 17 and supplemental decoder registration from iOS 26.2. The port
   skipped the latter on iOS. Recheck the target SDK before changing the floor.

## Measure the real renderer

Stage a known silent fixture in the app's Library/Caches/SwitchbladeBench
directory as clip.mp4. Use devicectl launch with a fresh process and
SB_IOS_BENCH set to hardware or software. Keep resolution, build and device
fixed. Check the console for a frame returned by the hardware decoder after
registration. Hardware can decline a stream or fall back later. Copy
frames.csv out before the next launch, discard a partial trailing row and
return to a normal launch afterwards.

Each row records a render pass that presented. Select hires=1 and compute
successive differences in t_s, in milliseconds, within 1.5 through 7.0 s.
The table uses sorted gaps at zero-based index floor(0.95 × count) for p95.
One run per setting, hardware first. Sources were the ten-second Switchblade
fixtures h264_1080p30.mp4 and hevc_2160p60.mp4. The iPad app was configured
for a 640 × 360 video target. These are source resolutions.

| Source | Decoder | Video uploads | Median gap ms | p95 ms | Max ms |
|---|---|---:|---:|---:|---:|
| H.264 1080p30 | VideoToolbox | 165 | 33.3 | 33.6 | 34.3 |
| H.264 1080p30 | Software | 166 | 33.3 | 33.4 | 50.0 |
| HEVC 2160p60 | VideoToolbox | 330 | 16.7 | 17.1 | 17.5 |
| HEVC 2160p60 | Software | 325 | 16.7 | 17.3 | 33.4 |

Both hardware runs logged the first VideoToolbox frame with the correct codec.
The largest gaps were smaller in those runs. This measures the cadence of
video-bearing render passes. It cannot establish unique displayed pictures,
CPU savings, battery life, sustained thermal performance or behaviour across
a whole library.

## Where copies remain

FilmCraft's VideoToolbox copy_out locks CVPixelBuffer and copies planes to
CPU VideoFrame storage. Switchblade scales and converts to RGBA before
upload. A future zero-copy path would retain the native buffer through GPU
completion, import compatible plane textures into the renderer and handle
colour range and matrix in a shader. That path was not implemented or timed.

## Source

Switchblade `00d8b2f` (scene and touch), `e1ed089` (Files), `210374b`
(cache repair), and `9ceebe9` (hardware registration and benchmark).
[FilmCraft 9220a645](https://github.com/monomadic/filmcraft/commit/9220a645456ad023fbdca7abca24bc5a359d0a24)
contains the platform change on the fork's switchblade-mkv-zero-duration branch.
