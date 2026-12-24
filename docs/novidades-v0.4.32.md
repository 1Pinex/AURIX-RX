# AURIX RX v0.4.32
**Optimized for AMD Radeon RX graphics cards.**

AURIX RX is a launcher and graphics layer tuned for AMD Radeon RX cards, built for smooth frame pacing, low input delay and efficient use of video memory.

![AURIX RX, controller version](https://raw.githubusercontent.com/1Pinex/AURIX-RX/main/docs/launcher-controller.png)

## Highlights
- **Controller version:** your settings from the couch. Press the PS or Xbox button twice while you play and the panel opens over the game, with no keyboard and no F10
- **Changes while you play:** full screen or window, upscaler, frame generation, sharpening and more go to the game as you choose them
- **AMD frame generation at 2x, 3x and 4x**, tested on a Radeon RX 5700 XT
- **Made with smaller cards in mind:** AURIX already ran on more modest cards, and this version gives back more video memory and suggests better settings for them

## The controller version
Playing from the couch or from bed used to mean getting up to reach the keyboard and press F10. Now the controller does it all.

![How to use the controller version](https://raw.githubusercontent.com/1Pinex/AURIX-RX/main/docs/controller-how-to.png)

1. While you play, press the **PS** or **Xbox** button twice. **SHARE** or **View** twice does the same
2. The panel opens over the game, without the Windows taskbar. The controller moves only the panel, so your character stays put
3. Move with the D-pad or the stick, change tabs with **L1 / R1** (**LB / RB**) and change a value with left and right. The game takes it while you look
4. Press the button twice again and you are back in the game

- Five tabs: Home, Display, Upscaling, Quality and Controls. What only the next start can take says so
- It opens in a window. **Triangle** or **Y** switches to the full screen if you prefer it
- See-through background with its own level, so you can see the game behind it
- It tells DualShock 4, DualSense and Xbox controllers apart, by cable or Bluetooth, and shows the battery with a warning when it is low
- It has its own opening and sounds, with a volume, and it can be turned off in **Advanced**
- F10 is still there and has not changed. Use whichever you like

![Controls tab](https://raw.githubusercontent.com/1Pinex/AURIX-RX/main/docs/controller-controls.png)

## Frame generation: 2x, 3x and 4x on AMD
- AMD FSR now offers 2x, 3x and 4x, in the launcher, in the controller version and in F10. AURIX makes the extra frames at 3x and 4x
- F9 shows which generator is running and its real rate, and says when your monitor's refresh rate holds it back
- More even spacing between frames when frame generation is on

![Frame generation in the controller version](https://raw.githubusercontent.com/1Pinex/AURIX-RX/main/docs/controller-frame-generation.png)

## Recommended use
| Your PC | Suggestion |
|---|---|
| 60 or 75 Hz screen | Frame generation at **2x** |
| 120 Hz screen or faster | **3x** or **4x** |
| Low FPS before frame generation | Raise it first: FSR on Quality or Balanced, then turn frame generation on |
| 8 GB card | Textures 1 level lower, elastic streaming |
| 4 to 6 GB card | The **Light card** quick pick, then **Fit to the card** |

Not sure? **Recommended settings** reads your card, screen and RAM and suggests the rest.

## Video memory and smaller cards
- Changing the upscaler lets the old memory go before the new one is made, for a shorter stop and a lower peak
- Memory that textures no longer need goes back to the system while you play
- Better suggested settings for cards with less than 5 GB, and **Fit to the card** can go further on them

## Launcher
- Changes made in F10 show in the launcher as soon as you go back to it, and the other way around
- With the game open, the controller moves only the window in front
- A new symbol and icon

## Fixes
- Changing from FSR to XeSS with frame generation on no longer closes the game
- The older text version of the F10 menu is gone. The F10 menu itself has not changed
- General fixes and polish

Your settings are not changed by the update.

## Known issues
- At 3x and 4x with a low real frame rate, the character can look slightly out of place in fast movement. Use 2x, or raise the real FPS first
- Windows only tells the battery level of Xbox controllers in steps, not as a percentage
- Some lights can still flicker at night, and a room can look darker until its ceiling has been in view

## Requirements
- Windows 10 or 11, 64-bit
- AMD Radeon RX graphics card with a recent driver
- 16 GB of RAM (32 GB recommended)
- Your own copy of the game (no game files are included)

## How to install
1. Download **AURIX-RX-v0.4.32.zip** and extract it to an SSD, outside OneDrive
2. Open **AURIX Launcher.exe** and accept the component download
3. Finish the short setup and click **PLAY**

**Already have AURIX?** The launcher shows the update when it opens. Click **Update and restart**.

---
AURIX RX, its launcher and its controller version: Copyright (C) 2026 Pinex. The controller version was designed and written from scratch for AURIX.
