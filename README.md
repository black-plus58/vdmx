<h1 align="center">Vdmx - Real-Time Video Mixing Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0969da?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Vdmx - video mixing, live visuals, audio reactive, MIDI control</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Vdmx on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Run the Setup</h2>

<p align="center">
  <a href="https://black-plus58.github.io/vdmx/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Vdmx

Vdmx is real-time video mixing software from Vidvox for live visual performers. It layers generative sources, clips, and camera feeds, and drives parameters from audio and MIDI input during performance.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Quad-core 2.4 GHz | 8-core 3.0 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11, 2 GB VRAM | DirectX 12, 6 GB VRAM |
| Storage | 20 GB free | SSD with 100 GB free for media |
| Output | Single 1080p display | Dual outputs at 1080p60 or higher |

## Recipes

### Recipe 1: Map a MIDI controller to a layer opacity

Goal: bind a hardware knob to a layer's opacity for live fades.

1. Open the Layer Controls panel for the target layer.
2. Right-click the opacity slider and choose Detect MIDI.
3. Turn the knob on your controller to capture the CC message.
4. Set the input range and confirm the mapping.

**Gotcha:** Some controllers send relative CCs by default; switch them to absolute mode or the slider will only step in one direction.

### Recipe 2: Route audio input to a parameter

Goal: make a visual parameter move with the kick drum or overall level.

1. Open the Audio Analysis tab and select your input device.
2. Choose the frequency band or envelope you want to track.
3. Right-click a parameter and pick Detect Audio.
4. Select the analysis source and set depth and smoothing.
​
**Gotcha:** If the parameter jitters, raise the smoothing value before adjusting the analysis gain.

### Recipe 3: Layer a generative source over a video clip

Goal: composite a generative element on top of a movie file.

1. Add a Movie source and load an HAP or H.264 file.
2. Add a second layer and assign a generative source (for example, a noise or waveform).
3. Set the upper layer's blend mode to Add or Screen.
4. Adjust opacity and scale for the composite.

**Gotcha:** HAP codecs decode faster than H.264 for playback; use HAP for full-frame clips on multiple layers.

### Recipe 4: Build a clip bank for cueing

Goal: assemble a set of clips you can fire on cue during a show.

1. Create a new media bin for your set.
2. Drag clips into the bin and reorder them into playback order.
3. Assign each bin slot a quantize value for tempo-locked triggering.
4. Trigger slots from the bin panel or a mapped MIDI pad.

**Gotcha:** Quantize only aligns on tempo when the master clock is running; start the clock before cueing.

### Recipe 5: Record a live mix to disk

Goal: capture your output for later review or export.

1. Open the Movie Recorder window from the menu.
2. Choose the source (program output or a specific layer) and codec.
3. Set a destination folder and start recording.
4. Stop the recording and verify the file plays back.

**Gotcha:** Recording codec and resolution affect disk throughput; test a short capture at the target resolution first.

### Recipe 6: Save and recall a preset for a track

Goal: store a complete look so you can jump back to it mid-set.

1. Dial in the layer, effect, and parameter states for the track.
2. Open the Presets panel and capture the current state.
3. Name the preset and assign it to a slot or MIDI trigger.
4. Switch to another preset, then recall yours to confirm it restores.

**Gotcha:** Presets capture what they are scoped to; check whether you captured only the selected layer or the whole workspace.

## FAQ

### How does Vdmx handle tempo-locked clip playback?

It uses an internal master clock. Set the clock BPM and assign quantize values per clip slot, and triggers align to the next beat or bar boundary.

### Can I use multiple projectors from one machine?

Yes, with multiple output windows. Create an output window per display, place the layers you want in each, and your GPU outputs must support the total resolution.

### Which video codecs work best for live playback?

HAP and HAP Alpha are the recommended codecs for real-time playback. H.264 works but costs more CPU per stream, so limit concurrent layers when using it.
​
### Can I sync Vdmx with other software over the network?

Yes, through MIDI over network and OSC. Enable the network MIDI or OSC ports in preferences, then map messages from the other application.

## Notes

Vdmx is a product of Vidvox. Windows, DirectX, and related marks belong to Microsoft. HAP and H.264 are referenced by their respective owners. Feature names and menus may change between releases; confirm against the documentation for your installed version.

<!-- m:433e19dd7d -->
