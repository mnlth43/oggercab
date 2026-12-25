# oggercab

**ogger.cab** is a vinyl-verified music platform and low-friction personal music OS: physical records unlock digital listening, real-pressing visuals, and live hardware EQ control — staying close to the hardware instead of another stack of apps.

It covers two tightly linked pieces:

- **Ogger Stream** — a personal, distraction-free music player and library built to play lossless files on real speakers and an analog studio amp chain.
- **Oggercode** — vinyl verification: a photo of a physical LP confirms ownership, identifies the exact pressing and colorway via Discogs, and unlocks the matching digital stream or download.

The working prototype runs live today inside **awoken**, a custom desktop on Omarchy (Arch Linux) with Hyprland and Quickshell. Under **nozs.me**, the UX is subtly rooted in neurodivergent/ADHD daily reality: replacing scattered apps and cognitive friction with calm, tactile interfaces, controls you can see and grab, and one-command automation that actually sticks.

This repository currently holds an earlier Rust terminal sketch of a music player. The README documents the live prototype and public roadmap. Application source for that prototype is not published here yet.

## Architecture

```mermaid
flowchart TB
  subgraph agents["Hybrid agent layer (og.gp / nozs.me)"]
    grok["Grok<br/>architecture, research, multi-step work"]
    local["Local Ollama (mnlth-local, cab-local)<br/>nemotron-3.5-bolt:e4b<br/>Razer Blade 16"]
  end

  subgraph library["Audio and library layer"]
    fuse["Native read-only FUSE<br/>5,128 lossless tracks<br/>no Docker"]
    ma["Music Assistant + custom dark frontend (:8096)"]
    fuse --> ma
  end

  subgraph hardware["Hardware and local APIs"]
    heston["Marshall Heston 120<br/>StreamSDK HTTP API"]
    heddon["Marshall Heddon"]
    orange["Orange analog studio chain<br/>Guitar Butler / Two Stroke / OMEC Teleport"]
  end

  subgraph ui["Tactile UI layer"]
    eq["Wayland / Quickshell<br/>3D Orange Two Stroke pedal<br/>1:1 five-band Heston EQ"]
    vinyl["Spinning vinyl desktop player<br/>vinyl-colors.json (Discogs pressings)"]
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

- **Library.** Music Assistant serves a 5,128-track lossless library through a native read-only FUSE mount (no Docker) to a custom dark web/desktop frontend (`:8096`).
- **Speakers and chain.** Playback routes directly to a Marshall Heston 120 and a Marshall Heddon, and into an Orange analog studio amp chain (Guitar Butler / Two Stroke) via an OMEC Teleport.
- **EQ.** The five Heston 120 EQ bands are mapped 1:1 through the local StreamSDK HTTP API onto an interactive 3D Orange Two Stroke pedal in Wayland/Quickshell.
- **Vinyl on the desktop.** Physical LPs are verified and logged with exact pressing colorways (`vinyl-colors.json`: splatter, silver, picture disc) and rendered as a spinning record across the desktop monitors.
- **Fenix 8.** A custom Monkey C watchface renders the spinning Jester vinyl (`drawBitmap2` rotation), simulator-verified and deployed live on a Garmin Fenix 8 47mm AMOLED. The watch renders that Jester record standalone on the watch.
- **Hybrid Cloud + Local Agents.** Grok handles deep architecture, multi-step research, and web/API automation, while local Ollama CLI specialists (`mnlth-local`, `cab-local` on `nemotron-3.5-bolt:e4b`, Razer Blade 16) handle routine desktop, widget, and music/EQ control.

## Roadmap (Next 30–60 Days)

Public MVP on **ogger.cab**:

- **Oggercode** vinyl-verification web app: photo of a physical record → automated Discogs pressing check → unlock of the digital copy.
- **Bring-your-own-files** streaming for a lossless library the listener already owns.
- **Indie-label pilot**, starting with independent metal and vinyl releases.

## Ecosystem & Contact

- **Product:** `ogger.cab` (Ogger Stream + Oggercode)
- **Design / Brand Frame:** `nozs.me`
- **Personal / Infra:** `og.gp`
- **Contact:** `cab@og.gp`

---

*Disclaimer: Independent personal project. Not affiliated with, endorsed by, or officially connected to Marshall, Orange Amplification, Garmin, Discogs, or any other third-party hardware or service mentioned. All product names and trademarks belong to their respective owners.*
