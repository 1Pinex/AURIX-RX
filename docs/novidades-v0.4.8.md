# AURIX RX v0.4.8
**Optimized for AMD Radeon RX graphics cards.**

AURIX RX is a launcher and graphics layer tuned for AMD Radeon RX cards, built for higher frame rates, smooth frame pacing and efficient use of video memory.

## What's new in v0.4.8
- Cleaner frame generation in motion: generated frames are built from the scene without the on-screen interface, which is then placed back unmoved, so the HUD no longer smears or leaves trails
- Fewer double images and streaks when running, driving or turning the camera: where the two source frames disagree, the generator now picks one instead of blending both
- XeSS frame generation also receives the scene without the interface when the driver accepts it
- Steadier lighting on Radeon RX cards without hardware ray tracing: bounce light no longer jumps when the sun or a bright patch of sky moves in and out of view as the camera tilts
- Bounce light follows the camera when turning, so it no longer trails behind the scene
- Rooms keep a little light in corners the screen-space lighting cannot reach, instead of black patches
- The F10 menu now shows the same frame generation and upscaler choices as the launcher, including XeSS frame generation and the FSR version, applied on the next start
- Clearer graphics card name in the logs
- General cleanup and smaller fixes

## Requirements
- Windows 10 or 11, 64-bit
- AMD Radeon RX graphics card with a recent driver
- 16 GB of RAM (32 GB recommended)
- Your own copy of the game (no game files are included)

## How to install
1. Download **AURIX-RX-v0.4.8.zip** and extract it to an SSD, outside OneDrive
2. Open **AURIX Launcher.exe** and accept the component download
3. Finish the short setup and click **PLAY**

**Already have AURIX?** The launcher shows the update when it opens. Click **Update and restart**.
