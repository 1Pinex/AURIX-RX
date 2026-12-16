# AURIX RX v0.4.1
**Higher frame rates on AMD Radeon RX cards, faster map and menus, and a new performance panel in the launcher.**

## What's new in v0.4.1

**Performance**
- Updated rendering engine with lighter shadows, lighting and materials on Radeon RX 5000 (RDNA 1) cards
- 1.5 to 2.5 more FPS in the busiest streets
- Lighter world settings by default on 8 GB cards
- The first launch rebuilds the shaders, so that one load takes longer

**Map and streaming**
- Faster map, pause menu and save/load screens
- Streets load in full instead of piece by piece
- Disk reads stay light while you play and speed up when the game asks for a lot at once

**Low-VRAM cards**
- Less wasted video memory on cards with under 10 GB
- Lighter recommended settings for the RX 5500 XT, RX 5300 and RX 400/500 series

**Graphics**
- Sharper textures on 8 GB cards, with automatic step-down if video memory runs out
- New **Texture filtering** option (4×, 8×, 16× or game default) for crisper roads and floors
- Softer shadow edges
- New **Indoor light at night** option for less dark rooms

**Launcher**
- New **performance panel**: estimated FPS for your settings, your last session's average and 1% low, live FPS while you play, and a video memory meter with **Trim to fit**
- Clearer advice on DLSS for AMD cards (HelixSR): Quality runs about as fast as FSR Balanced; Native is very slow
- One-click **Update and restart** from the update notice

## Requirements
- Windows 10 or 11, 64-bit, with a recent graphics driver
- 16 GB of RAM (32 GB recommended)
- Your own copy of the game: no game files are included

## How to install
1. Download **AURIX-RX-v0.4.1.zip** and extract it to an SSD, outside OneDrive
2. Open **AURIX Launcher.exe** and accept the component download
3. Choose your game folder and click **PLAY**

**Already have AURIX?** Tools > Check now > Update.

---
Work in progress. Tried it on another card? Open an issue with your card, CPU and the F9 FPS.
Open source (GPL-3.0), built on LumeGX-RDNA1 with parts of Vodka and VIctory Bogdy.
