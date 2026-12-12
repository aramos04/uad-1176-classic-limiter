<h1 align="center">Uad 1176 Classic Limiter - FET Compressor Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-166534?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><i>Uad 1176 Classic Limiter - FET compressor, audio plugin, mixing tool, tracking compressor</i></p>

<p align="center"><img src="./assets/cover.png" alt="Uad 1176 Classic Limiter on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Download for Windows 10/11</h2>

<p align="center">
  <a href="https://aramos04.github.io/uad-1176-classic-limiter/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Uad 1176 Classic Limiter

Uad 1176 Classic Limiter is an audio plugin from Universal Audio that emulates the FET compression of the original 1176 hardware. It runs on Windows as a VST, VST3, or AAX plugin for tracking and mixing sessions in a compatible DAW.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel Core i5 or AMD equivalent | Intel Core i7 or AMD Ryzen 7 |
| RAM | 8 GB | 16 GB |
| GPU or network | Display at 1280x800, internet for activation | Display at 1920x1080, stable broadband |
| Storage | 2 GB free for plugin and UAD software | 10 GB free on an SSD |
| Product-specific | iLok account and UADx or UAD-2 authorization | iLok USB key for offline systems |

## Recipes
​
### Recipe 1: Insert the limiter on a vocal track

Set up the 1176 on a lead vocal for controlled dynamics.

1. Open your DAW and select the vocal track.
2. Add Uad 1176 Classic Limiter from the VST3 or AAX plugin list on the insert slot.
3. Set Input and Output so the meter shows 3 to 6 dB of gain reduction on peaks.
4. Choose a 4:1 or 8:1 ratio and adjust Attack to let consonants through.

**Gotcha:** Pushing Input too hard on a quiet take raises the noise floor, so gain-stage before the plugin instead.

### Recipe 2: Use the all-buttons mode on a drum bus

Get the aggressive FET character by engaging all ratio buttons at once.

1. Insert Uad 1176 Classic Limiter on the drum bus.
2. Click all four ratio buttons so they lock in together.
3. Lower the Attack control until the transient bite softens.
4. Trim Output to match the bypassed level.

**Gotcha:** All-buttons mode changes the ratio curve and can flatten a mix fast, so check against bypass often.

### Recipe 3: Parallel compress a bass DI

Blend a heavily compressed copy under the clean bass for weight.

1. Duplicate the bass DI track in your DAW.
2. Insert Uad 1176 Classic Limiter on the duplicate.
3. Set ratio to 20:1 and drive Input for 10 to 15 dB of gain reduction.
4. Pull the duplicate fader down until it thickens the clean signal.

**Gotcha:** Delay compensation must be on, or the parallel copy will smear the low end against the dry track.

### Recipe 4: Save a preset for a mix template

Store your go-to settings so new sessions start consistent.

1. Dial in your preferred ratio, attack, and release on Uad 1176 Classic Limiter.
2. Open the plugin preset menu and choose Save Preset.
3. Name the preset and save it to the default UAD preset folder.
4. Reopen the preset from the menu in a new session to confirm it loads.

**Gotcha:** Presets store knob positions, not input level, so the same preset reacts differently on hotter or colder sources.

### Recipe 5: Automate the release for a dynamic chorus
​
Change release time between song sections without reprinting audio.

1. Enable the automation lane for the Release parameter in your DAW.
2. Write a faster release for the verse and a slower one for the chorus.
3. Enable Read mode and play the section back.
4. Fine-tune the breakpoints until gain reduction tracks the vocal.

**Gotcha:** Some DAWs list plugin parameters by index number, so map Release to a named control before drawing curves.

### Recipe 6: Print through the limiter while tracking

Commit the 1176 sound to the recorded file for a performance feel.

1. Insert Uad 1176 Classic Limiter on the input channel in your DAW.
2. Set ratio to 4:1 and adjust Input for gentle 2 to 4 dB reduction.
3. Arm the track and record the take through the plugin.
4. Keep a dry safety track armed in parallel.
​
**Gotcha:** Printed compression cannot be undone, so always capture a clean duplicate for re-amping or re-mixing.

## FAQ

### Does Uad 1176 Classic Limiter need an iLok USB key?

It can authorize to an iLok account in the cloud or to a physical iLok key. A key is only required for machines that stay offline.

### Which plugin formats does Uad 1176 Classic Limiter install on Windows?

The installer places VST3 and AAX versions, and VST2 where your DAW expects it. Check your DAW's supported format list before installing.

### Can I run Uad 1176 Classic Limiter without UAD hardware?

Yes, the UADx native version runs on the CPU with no Apollo or UAD-2 device attached. Authorization still goes through iLok.

### Why does the gain reduction meter move with no audio playing?

Very low-level noise or DC offset at the input can trigger the FET detector. Trim the source or add a high-pass before the plugin.

## Notes

Uad 1176 Classic Limiter is a Universal Audio product, and 1176 is a trademark of its respective owner. This page is an independent guide and is not affiliated with or endorsed by Universal Audio. Plugin behavior and menus may differ between UAD software releases.

<!-- m:6683bf96ea -->
