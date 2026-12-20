# AURIX RX v0.4.26
**Optimized for AMD Radeon RX graphics cards.**

AURIX RX is a launcher and graphics layer tuned for AMD Radeon RX cards, built for higher frame rates, smooth frame pacing and efficient use of video memory.

## What's new in v0.4.26
- Native resolution runs at full speed again on 8 GB cards: with the streaming budget at its default, the game's streaming memory is now sized to the graphics card, and it still grows when the card has room
- Better fit on 4 GB and 6 GB cards, for the same reason
- After changing graphics options during play, the memory of the earlier options is given back within seconds instead of half a minute
- Smoother frame generation with FSR and DLSS: the game's own frames now come at an even pace close to what the card can do, so the generated frames fall more evenly between them and fewer of the game's own frames are dropped
- Lower input lag with frame generation: the game reads the controller, keyboard and mouse closer to the moment its frame is drawn
- New **Smooth pace** option (Display, off by default): every frame comes at the same interval, in step with the screen's refresh, and the game reads the controller, keyboard and mouse right before it. **Automatic** picks the fastest pace your card keeps; a fixed rate can be chosen too
- Audio: every sound's buffer is refilled before anything is decoded ahead, and the game's compressed sound is decoded further ahead, to reduce dropouts with no added delay
- Lighter cards (4 GB and 6 GB) get the automatic streaming budget in the suggested settings instead of a fixed one that could overfill them
- The light in rooms follows where the camera looks at the same pace at any frame rate (about half a second), instead of taking seconds on slower cards or when the card runs short of memory
- Fewer ghost shadows on walls indoors: the bounce light no longer takes its colour from someone who stood in front of the wall a moment before
- Light hair no longer flickers with black pixels (the fix applies to hair only, so lighting and shadows stay as they were)
- The first start after the update prepares the shaders again and takes a few minutes longer
- An optional test setting for stray pixels along car outlines (`AURIX_ALIAS_COLOR_SPLIT=1` in the launcher's extra options)
- General cleanup and smaller fixes

## Requirements
- Windows 10 or 11, 64-bit
- AMD Radeon RX graphics card with a recent driver
- 16 GB of RAM (32 GB recommended)
- Your own copy of the game (no game files are included)

## How to install
1. Download **AURIX-RX-v0.4.26.zip** and extract it to an SSD, outside OneDrive
2. Open **AURIX Launcher.exe** and accept the component download
3. Finish the short setup and click **PLAY**

**Already have AURIX?** The launcher shows the update when it opens. Click **Update and restart**.
