<h1 align="center">Magix Vegas Pro 22 Edit - Timeline Editing and Color Grading on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-dc2626?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Magix Vegas Pro 22 Edit - timeline video editor, HDR color grading, Windows NLE, ACES workflow</i></p>

<p align="center"><img src="./assets/cover.png" alt="Magix Vegas Pro 22 Edit on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Setup Button</h2>

<p align="center">
  <a href="https://bradley-bozkurt203.github.io/magix-vegas-pro-22-edit/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added per-clip HDR tone mapping controls to the Color Grading panel, including an ACES 1.3 output transform option for Rec. 2100 HLG and PQ projects.
* Fixed timeline scrubbing stalls that occurred when a project contained more than 40 nested video tracks with GPU effects enabled.
* Improved 4K and 8K proxy generation speed in the Project Media window by roughly 30 percent on hardware encoders.
* Removed the legacy AVI capture driver from the capture tool, leaving ASIO and DV device paths active.
* Updated the bundled Dolby Vision metadata writer and the OpenFX host layer to version 1.11.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 22.4.2 | 2026-02-11 | HDR tone mapping panel, proxy generation speedup, scrubbing fix |
| 22.4.1 | 2026-01-20 | Crash fix on nested compound clips, ACES 1.3 update |
| 22.3.0 | 2025-11-18 | Color grading panel redesign, waveform cache rewrite |
| 22.2.1 | 2025-09-30 | MXF audio sync fix, faster timeline zoom redraw |
| 22.1.0 | 2025-08-05 | Multicam track creation, GPU render queue changes |

## Core features

* Edit multi-track video and audio on a non-destructive timeline with unlimited nested compound clips.
* Grade clips with lift, gamma, gain, curves, and LUT controls across Rec. 709, Rec. 2100 HLG, and PQ deliveries.
* Preview HDR footage on supported HDR monitors and export metadata to Dolby Vision and HDR10 files.
* Read and write common camera and delivery formats, including MXF, XAVC, AVC-Intra, ProRes, and HEVC.
* Apply OpenFX, VST3, and DirectX effects through the Plug-In Manager.
* Render via CPU, hardware encoder, or external GPU with a resumable render queue.
* Capture from DV and ASIO audio device sources in the capture utility.

## Migration from previous versions

Projects saved in Vegas Pro 21 open directly in version 22 with timeline layout and event FX chains intact, but the AVI capture driver and the old ACES 1.1 grading preset have been dropped. Legacy grading presets are not converted automatically, so any clip relying on the ACES 1.1 preset must be reassigned to an ACES 1.3 transform. Custom keyboard maps and render template folders moved from the Documents folder to `%APPDATA%\MAGIX\VEGAS` in this major version.

Before upgrading, export your custom render templates and keyboard mapping from Preferences, then back up the `%APPDATA%\MAGIX\VEGAS\21.0` folder. Install version 22 alongside version 21, copy the exported template files into the new profile folder, and reopen each project to confirm FX chains and preset reassignment before removing version 21 from the machine.

## FAQ

### Can I keep a Vegas Pro 21 project open while migrating presets?

Yes, as long as both versions are installed side by side and you copy export files rather than moving them. Version 21 remains readable after version 22 opens the same project, but version 22 saves in a newer project schema that version 21 cannot reopen.

### How does the ACES 1.3 change affect existing HDR projects?

Projects using the removed ACES 1.1 preset will show an unassigned transform when opened in version 22. Open the Color Grading panel, select the ACES 1.3 output transform, and check the scopes, since ACES 1.3 shifts highlight rolloff slightly.

### Where are custom render templates stored in version 22?

They live under `%APPDATA%\MAGIX\VEGAS\22.0\Render Templates`, with a matching folder for keyboard maps. Copy files from the exported version 21 backup into these locations, then restart the application to load them.

### Does the Dolby Vision export require an additional license?

No separate license is needed for the metadata writer, but HDR delivery still depends on your grading monitor and codec settings. Verify your export preset targets the Rec. 2100 PQ or HLG path and that the project color space matches.

## Notes

Magix Vegas Pro is a product of Magix Software GmbH. Windows is a trademark of Microsoft Corporation. Dolby Vision is a trademark of Dolby Laboratories. All other product names and trademarks belong to their respective owners.

<!-- m:1af3c9bae3 -->
