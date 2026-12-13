<h1 align="center">Vizrt Viz Engine - Real-Time 3D Broadcast Graphics Renderer for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a65c2?style=flat" alt="Release 2026"></p>

<p align="center"><i>Vizrt Viz Engine - real-time 3D rendering, scene compositing, video I/O, broadcast graphics</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vizrt Viz Engine on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Click to Install</h2>

<p align="center">
  <a href="https://reyesbarbara1998.github.io/vizrt-viz-engine/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Vizrt Viz Engine

Vizrt Viz Engine is Vizrt's real-time 3D graphics renderer for broadcast television. It composites scenes, overlays, and video I/O into a live output signal, and runs as a standalone or clustered render node on Windows workstations and servers.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2) |
| CPU | 4-core Intel Xeon or Core i7 | 8-core Intel Xeon W or Core i9 |
| RAM | 16 GB | 32 GB or more |
| GPU | DirectX 11 card with 4 GB VRAM | NVIDIA RTX A4000 or Quadro RTX 5000 |
| Storage | 100 GB SSD | 500 GB NVMe SSD |
| Graphics API | DirectX 11 | DirectX 12 with SDI video card (AJA, Blackmagic) |

## Recipes
​
### Recipe 1: Create and save a new scene in Viz Artist

Start a blank scene to build graphics from scratch.

1. Launch Viz Artist and choose Scene, New from the menu bar.
2. Enter a scene name in the New Scene dialog and click OK.
3. Drag a Container from the Built Ins panel into the scene tree.
4. Choose Scene, Save to write the scene to your database.

**Gotcha:** Scene names with spaces or non-ASCII characters can fail to resolve when called from a control client; keep names alphanumeric.

### Recipe 2: Preview program output with a background video feed

Route live video into the renderer so graphics key over real footage.

1. Open the Video Input configuration panel and select your SDI or IP input as the source.
2. Set the input format to match the incoming signal (for example 1080i50 or 1080p60).
3. In Viz Artist, add the video input to the scene as a background layer.
4. Switch the scene to Program mode and confirm the feed shows behind your graphics.

**Gotcha:** Mismatched frame rates between input and output cause dropped frames; lock both to the same genlock reference.

### Recipe 3: Bind a text field to an external data feed

Drive on-screen text from a live data source instead of typing values by hand.

1. In the scene tree, select the text object and open its Field properties.
2. Set the field's source to the data channel or Excel feed you want to read from.
3. Map the column to the field name and save the scene.
4. Send an update from the control client and verify the text changes in Program.

**Gotcha:** Field names are case-sensitive; a mismatch between the data column and the field name silently leaves the old text on air.

### Recipe 4: Activate a director and cue scenes over the control protocol

Drive graphics playout from a rundown or automation system.

1. In the control client, connect to the render node and open the Scene panel.
2. Load the director that matches your show and set the target renderer.
3. Send a CUE command with the scene name to load it into the background.
4. Send an ANIMATE command to bring the scene on air.

**Gotcha:** Cueing a scene that is already on air reloads it and can flash the output; check the renderer state before every cue.

### Recipe 5: Configure a video output and key signal on an SDI card

Send the rendered output plus a fill and key pair to a downstream switcher.

1. Open the Video Output settings and select your SDI card and port.
2. Set the output resolution and frame rate to match the production format.
3. Enable fill and key output so both signals leave the card.
4. Apply the settings and verify the key signal on a downstream monitor.
​
**Gotcha:** The card must be genlocked to house reference; free-running output causes tearing once the switcher cuts to fill and key.

### Recipe 6: Profile render performance and reduce draw calls

Diagnose frame drops on a heavy scene before going to air.

1. Open the Renderer statistics overlay and note the frame time in Program mode.
2. Expand the scene tree and check which containers use the most geometry.
3. Merge repeated elements into a single container or use instancing where possible.
4. Save, re-run the scene, and compare the frame time against your target.

**Gotcha:** Hidden containers still consume render time unless their visibility flag is cleared in the tree, not just moved off screen.
​
## FAQ

### How does Viz Engine handle genlock for multi-node setups?
Each render node must receive the same house reference signal, typically black burst, so their outputs stay frame-aligned. Nodes without genlock drift and flicker when switched together.

### Can I run Viz Engine as a clustered render farm?
Yes. Multiple render nodes can be grouped behind a central control layer, with scenes synchronized across machines. Frame sync across the cluster depends on consistent genlock and identical scene databases on every node.

### What video card brands work with Viz Engine video output?
Dedicated SDI cards from AJA and Blackmagic Design are commonly used for fill and key output. The card and driver version must match the supported matrix for your Viz Engine release.

### How do I move a scene from one Viz Engine machine to another?
Save it to the shared Viz database rather than the local filesystem, then open it on the target machine from the same database. Copying scene files by hand skips linked assets and causes missing textures.

## Notes
​
Vizrt, Viz Engine, and Viz Artist are trademarks of Vizrt Group. This page describes usage on Windows 10 and 11 builds and is not affiliated with Vizrt. Feature names, menus, and supported hardware depend on your licensed version and installed graphics card.

<!-- m:2e5c3e0579 -->
