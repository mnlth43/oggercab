# oggercab

**ogger.cab** is a vinyl-first music platform: physical records unlock digital listening, and the interface stays close to the hardware instead of another stack of apps.

It covers two linked pieces:

- **Ogger Stream** — a personal music player and library, built to play lossless files on real speakers and an analog amp chain.
- **Oggercode** — vinyl verification: a photo of a physical LP is meant to confirm ownership, identify the pressing, and unlock the matching digital stream or download.

The working prototype runs inside **awoken**, a custom desktop on Omarchy (Arch Linux) with Hyprland and Quickshell. The goal is a calm, low-friction setup: fewer interruptions, controls you can see and grab, and the record itself as the thing on screen.

This repository currently holds an earlier Rust terminal sketch of a music player. The README documents the live prototype. Application source for that prototype is not published here.

## Architecture

```mermaid
flowchart TB
  subgraph agents["Hybrid agent layer"]
    grok["Grok<br/>architecture, research, multi-step work"]
    local["Local Ollama<br/>nemotron-3.5-bolt:e4b<br/>Razer Blade 16"]
  end

  subgraph library["Audio and library layer"]
    fuse["Native read-only FUSE<br/>5,128 lossless tracks<br/>no Docker"]
    ma["Music Assistant"]
    fuse --> ma
  end

  subgraph hardware["Hardware and local APIs"]
    heston["Marshall Heston 120<br/>StreamSDK HTTP API"]
    heddon["Marshall Heddon"]
    orange["Orange analog studio chain<br/>via OMEC Teleport"]
  end

  subgraph ui["Tactile UI layer"]
    eq["Wayland / Quickshell<br/>3D Orange Two Stroke pedal<br/>1:1 five-band Heston EQ"]
    vinyl["Spinning vinyl desktop player<br/>vinyl-colors.json"]
    fenix["Garmin Fenix 8 47mm AMOLED<br/>Monkey C Jester Vinyl watchface<br/>standalone on the watch"]
  end

  grok --> local
  local --> ma
  local --> eq
  ma --> heston
  ma --> heddon
  ma --> orange
  heston --> eq
  ma --> vinyl
```

## Live prototype

- **Library.** Music Assistant serves a 5,128-track lossless library through a native read-only FUSE mount. No Docker.
- **Speakers and chain.** Playback goes to a Marshall Heston 120 and a Marshall Heddon, and into an Orange analog studio chain through an OMEC Teleport.
- **EQ.** The five Heston 120 EQ bands are mapped 1:1 through the local StreamSDK HTTP API onto an interactive 3D Orange Two Stroke pedal in Wayland/Quickshell.
- **Vinyl on the desktop.** A spinning LP player shows the pressing that is playing, including colorways recorded in `vinyl-colors.json` (splatter, silver, picture disc).
- **Fenix 8.** A custom Monkey C watchface draws the Jester vinyl with `drawBitmap2` rotation. It is deployed on a Garmin Fenix 8 47mm AMOLED. The watch renders that Jester record on its own; it does not receive a live vinyl-color sync from the desktop.
- **Agents.** Grok handles the heavier architecture and research. Local Ollama `nemotron-3.5-bolt:e4b` on the Razer Blade 16 handles routine desktop, widget, and music/EQ tasks.

## Screenshots

Connect IQ simulator captures of the Jester Vinyl watchface for the Fenix 8 47mm. Active face: battery at the top, the word-combination time in the center, date as `12\25` at the bottom. Always-on face: the same time, dimmed, on black.

| Active | Always-on |
| --- | --- |
| ![Jester Vinyl watchface, active, on the Fenix 8 47mm simulator](docs/assets/fenix8-jester-vinyl-active.png) | ![Jester Vinyl watchface, always-on, on the Fenix 8 47mm simulator](docs/assets/fenix8-jester-vinyl-aod.png) |

## Roadmap

Public MVP on **ogger.cab**:

- **Oggercode** vinyl-verification web app: photo of a physical record, pressing check, unlock of the digital copy.
- **Bring-your-own-files** streaming for a library the listener already owns.
- **Indie-label partnerships**, starting with a small pilot around metal and vinyl releases.
