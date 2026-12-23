# AURIX RX v0.4.31
**Optimized for AMD Radeon RX graphics cards.**

AURIX RX is a launcher and graphics layer tuned for AMD Radeon RX cards, built for smooth frame pacing, low input delay and efficient use of video memory.

## Highlights
- **Made with more PCs in mind:** tuned for the Radeon RX 5000 series, including cards such as the RX 5500 XT, for cards with less video memory and for modest processors
- **Lower input delay**
- **Improved lighting**, indoors and outdoors
- **A new look** for the launcher and the in-game panels

## What's new in v0.4.31

### Performance and compatibility
- Less video memory held in reserve, which leaves more room on 4, 6 and 8 GB cards
- Background work is spread better across the processor, to help slower ones in busy scenes
- Lower input delay: the controller is read closer to the picture you see
- Lighting shaders are prepared at the menu and kept between runs
- Better support for AMD Radeon RX cards, with fixes for the ones without mesh shaders

### Lighting
- Light settles faster when you turn the camera, look up or walk out of a building
- Rooms take their light from their own windows and doors, with less light leaking through walls
- Fewer light flashes and ghost shadows, and less flicker in distant windows at night

### Fixes and improvements
- Changing the upscaler with frame generation on is more reliable
- The game starts on PCs with an older Visual C++ runtime
- Steadier sound in busy scenes
- New look for the launcher, the F9 and F10 panels and the shader preparation screen, and a Discord button
- General fixes and polish

The first start after updating prepares the shaders again, once. Your settings are not changed by the update.

## Known issues
- Changing from FSR to XeSS while frame generation is on can close the game. Turn frame generation off before the change
- Some lights can still flicker at night, and a room can look darker until its ceiling has been in view

## Requirements
- Windows 10 or 11, 64-bit
- AMD Radeon RX graphics card with a recent driver
- 16 GB of RAM (32 GB recommended)
- Your own copy of the game (no game files are included)

## How to install
1. Download **AURIX-RX-v0.4.31.zip** and extract it to an SSD, outside OneDrive
2. Open **AURIX Launcher.exe** and accept the component download
3. Finish the short setup and click **PLAY**

**Already have AURIX?** The launcher shows the update when it opens. Click **Update and restart**.
