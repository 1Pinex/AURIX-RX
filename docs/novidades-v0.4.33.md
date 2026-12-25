# AURIX RX v0.4.33
**Optimized for AMD Radeon RX graphics cards.**

The largest refinement so far. Lower input lag, cleaner light indoors and at night, phone and television screens that look right, sharper textures, and better use of the video memory on 8 GB cards.

## Highlights
- **Less input lag** on controller, keyboard and mouse
- **Phone and televisions fixed:** clean pictures, with no broken or blocky image, in the street and indoors
- **Light reworked:** steadier rooms, no blown-out lights, and streets at night that keep their detail
- **Sharper textures:** near textures stay at full detail while your card has free video memory
- **Mouse and keyboard fixed** on PCs where only the controller worked
- **Suggested settings by real card power,** from the RX 5500 XT to the RX 9000 series

## Performance
- **Input lag:** when the game runs below the pace you chose in Smooth pacing, the controller, keyboard and mouse are read later in the frame. On an RX 5700 XT at about 30 FPS it went from 87 ms to 72 ms, at the same frame rate
- **Video memory:** about 100 MB no longer goes to waste on an 8 GB card, which leaves more room for textures
- **Textures while driving:** new ones are prepared before the frame that needs them, not in the middle of it
- A little less work for the graphics card in every frame
- Smooth pacing no longer holds the real frame rate below 30 when frame generation is on

## Graphics cards
- **RX 5000** (5500 XT, 5600 XT, 5700, 5700 XT): fewer missing objects in crowded scenes, and the video memory work above
- **RX 6000, 7000 and 9000:** each card gets a suggestion for its own speed and memory, not one for the whole series
- This version was developed and tested on an RX 5700 XT 8 GB

## Picture
- **Phone:** can be read indoors, about as bright as in the street, and the photos in its gallery are clean
- **Televisions:** a clean, stable picture
- **Rooms:** the light stays steady while you look around
- **Doors:** going in or out of a house by day, the picture settles much sooner
- **Night:** bright lights are no longer blown out, and dark streets and rooms keep a little light in their corners
- **Shadows:** no more shadow sweeping over the ground as the camera turns, fewer dark patches under and behind cars, and fewer stray dark squares in the sun's shadows
- **Textures:** near textures give up detail last, and only when video memory runs short
- Steadier light in shade when Global illumination is on Low
- The game's lamps light rooms and streets with an upscaler on too, as they already did at native resolution
- An object can no longer be drawn with the colour or place of the one before it

## Controls
- Mouse and keyboard answer again on every PC. Whatever you used last, controller or mouse and keyboard, takes over at once
- Controller version: **Load shaders** before you play, and **Restart** beside Stop, with the shaders' progress in a bar of its own
- Full screen in the Controls tab no longer covers the game with a white window

## Launcher and panels
- F9 shows Intel XeSS frame generation as well, and says why when it is not running yet
- **Support AURIX** and **Discord** are in the main window at every window size

Your settings are not changed by the update, and the shaders you already have are kept.

## Known issues
- Very busy streets can still drop below 25 FPS on an RX 5700 XT. In that case, use an upscaler and a lower crowd density
- On 8 GB cards, changing the image mode in F10 while playing, to native resolution above all, can leave the game very slow. Choose the mode in the launcher before you play, or restart the game after a change
- The sun's reflection on shallow water can flicker
- At 3x and 4x with a low real frame rate, the character can look slightly out of place in fast movement. Use 2x, or raise the real FPS first
- Suggested settings for cards we do not have here are estimates. Change them freely

## Requirements
- Windows 10 or 11, 64-bit
- AMD Radeon RX graphics card with a recent driver
- 16 GB of RAM (32 GB recommended)
- Your own copy of the game (no game files are included)

## How to install
1. Download **AURIX-RX-v0.4.33.zip** and extract it to an SSD, outside OneDrive
2. Open **AURIX Launcher.exe** and accept the component download
3. Finish the short setup and click **PLAY**

**Already have AURIX?** The launcher shows the update when it opens. Click **Update and restart**.

## Credits and license
AURIX RX is free software under the GNU GPL v3. It builds on LumeGX-RDNA1 and on other GPL projects, whose copyright stays with their authors. This version includes individual fixes by SonicRaT, Ticklect and gabztoo. The full list is in the NOTICE file.

AMD, Radeon and FidelityFX are trademarks of Advanced Micro Devices, Inc. Intel and XeSS are trademarks of Intel Corporation. AURIX RX is an independent project and is not affiliated with them or with the makers of the game.

---
**Copyright (C) 2026 Pinex.** AURIX RX, its launcher and its controller version. Redistributions must keep this notice and the project address, github.com/1Pinex/AURIX-RX.
