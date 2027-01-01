<p align="center"><img src="launcher/assets/icone.png" width="96" alt="AURIX RX"></p>

<h1 align="center">AURIX RX</h1>
<p align="center"><b>by Pinex</b> · launcher and graphics layer tuned for <b>AMD Radeon RX</b> graphics cards</p>

<p align="center"><img src="docs/launcher-play.png" width="820" alt="AURIX RX launcher, Play page"></p>

## A note about AURIX

AURIX was born as a personal project, built to run better on my own PC.
I published it on GitHub, but I never promoted it. The community found it
there, started using it, and AURIX grew from there. Thank you to everyone
who uses and supports it.

AURIX has its own development. The optimizations and changes made here
are copyright of Pinex, and AURIX will keep moving forward on its own
path, with more and more technology of its own in each version.

AURIX also uses open source components under the GPL 3.0, and we thank
LumeGX-RDNA1 for its work. All authors are credited in the NOTICE file,
as the license requires.

Our focus stays the same: performance, smoothness and low input lag.

Pinex

AURIX RX brings smooth frame pacing, careful use of video memory and modern upscaling to AMD Radeon
RX cards, including the ones without mesh shaders or ray tracing. It is developed and measured on a
**Radeon RX 5700 XT (8 GB)**, and it tunes itself to the card it finds in your PC.

No game files are included. You need your own copy of the game.

## What AURIX brings
- **Tuned per card:** the launcher reads your graphics card, screen and RAM, and suggests the
  settings that fit them.
- **Elastic streaming:** when more streaming memory is needed at once and the card has room, the
  limit grows on the spot and goes back afterwards.
- **Less video memory lost on smaller cards:** under 10 GB, textures are kept in smaller blocks.
- **Faster textures:** decompression with AVX2 on the processor, with an automatic fallback.
- **Lighter uploads to the card** and **faster frame preparation**.
- **Upscalers:** AMD FSR, Intel XeSS and NVIDIA DLSS, each on the cards that support it.
- **Frame generation:** AMD FSR at 2×, 3× and 4× (AURIX makes the extra frames at 3× and 4×), MVFG
  (2×, 3× and 4× on any card) and Intel XeSS.
- **Shader preparation in the launcher:** a progress bar, before the game opens.
- **Video memory meter:** see what each setting costs before you play, and trim to fit in one click.
- **Performance panel (F9)** and a full **settings menu (F10)** while you play.
- **One-click updates:** the launcher shows the new version, installs it and opens again.
- **Controller version:** press the PS or Xbox button twice and change your settings from the couch,
  over the game, without the keyboard. [See how it works](#play-from-the-couch-the-controller-version).
- **Ten languages:** English, Português, Español, Français, Deutsch, Italiano, Русский, 简体中文,
  日本語 and 한국어.

<p align="center"><img src="docs/launcher-upscaling.png" width="820" alt="AURIX RX launcher, Upscaling page"></p>

## Play from the couch: the controller version
Playing from the couch or from bed used to mean getting up to reach the keyboard and press F10. The
controller version puts the same choices in your hands, over the game, while you play.

<p align="center"><img src="docs/launcher-controller.png" width="820" alt="AURIX RX, controller version, Home tab"></p>

<p align="center"><img src="docs/controller-how-to.png" width="820" alt="How to use the controller version in four steps"></p>

| Button | What it does |
|---|---|
| **PS** or **Xbox**, twice | Opens the panel over the game, and goes back to the game |
| **SHARE** or **View**, twice | The same |
| **L1 / R1** or **LB / RB** | Changes tabs: Home, Display, Upscaling, Quality, Controls |
| **D-pad** or **left stick** | Moves, and changes the value with left and right |
| **Triangle** or **Y** | Full screen or window |

- **The game takes the change as you choose it.** What only the next start can take says so.
- While the panel is open, the controller moves only the panel, and the Windows taskbar stays away.
- The background is see-through, with a level you choose, so the game stays in view.
- It knows DualShock 4, DualSense and Xbox controllers, by cable or Bluetooth, and shows the battery.
- F10 is still there. The controller version can be turned off in **Advanced**.

<p align="center"><img src="docs/controller-controls.png" width="820" alt="Controller version, Controls tab"></p>

## Frame generation: which one to use
<p align="center"><img src="docs/controller-frame-generation.png" width="820" alt="Controller version, frame generation at 4×"></p>

| Your screen | Suggestion |
|---|---|
| 60 or 75 Hz | **2×** |
| 120 Hz or faster | **3×** or **4×** |

The higher the real frame rate, the better the result: if it is low, raise it first with FSR on
Quality or Balanced. The F9 panel shows the generator in use and its real rate, and says when the
screen's refresh rate holds it back. 2×, 3× and 4× were tested on a Radeon RX 5700 XT.

## Requirements
- Windows 10 or 11, 64-bit, with a recent graphics driver
- RAM: **16 GB minimum**, **32 GB recommended** (two sticks preferred)
- An SSD

### Graphics cards
| Card | Status |
|---|---|
| AMD Radeon RX 5700 XT | Tested |
| AMD Radeon RX 5500 / 5600 (4 to 6 GB) | Runs with lower FPS; use the **Light card** preset |
| AMD Radeon RX 6000 / 7000 / 9000 | Expected to run, and faster; not measured yet |
| NVIDIA GeForce RTX 20 to 50 | Expected to run, with DLSS; not measured yet |
| GTX 16 / RX 500 / Vega and older | Probably not |

## Install
1. Download `AURIX-RX-vX.Y.Z.zip` from the [latest release](../../releases/latest).
2. Extract it to an SSD, outside OneDrive.
3. Open `AURIX Launcher.exe` and accept the component download (Microsoft DirectX 12 Agility SDK and
   AMD FSR, from their official sources, about 95 MB, once).
4. Finish the short setup the launcher shows and click **PLAY**. The first start takes longer, while
   the shaders are prepared.

On an 8 GB card, close animated wallpapers and browser video first: they use video memory that
would otherwise go to textures.

## Default settings
| Option | Value |
|---|---|
| Resolution | 1920 × 1080, in a window; full screen with Alt+Enter, F10 or the controller menu |
| Upscaler | Native anti-aliasing at full resolution; FSR and XeSS one click away |
| Textures | 1 level lower |
| Texture filtering | 8× |
| Streaming | Elastic |
| Draw distance | 60% |
| Pedestrians and traffic | 50% each |
| Indoor light | Soft |
| Frame generation | Off |

## Suggested settings per card
**Recommended settings** on the Play page adapts the options to your card, screen and RAM.

| Video memory | Textures | Streaming | Distance / pedestrians / traffic |
|---|---|---|---|
| 9 GB or more | Full | Elastic | 100% / 75% / 75% |
| 7 to 9 GB | 1 level lower | Elastic | 60% / 50% / 50% |
| 5 to 7 GB | 2 levels lower | 2500 MB | 50% / 40% / 40% |
| Under 5 GB | 2 levels lower | 2000 MB | 40% / 25% / 25% |

With less than 24 GB of RAM, distance stays at 60% or lower, and pedestrians and traffic at 40% or
lower. Only the 8 GB row has been measured so far (RX 5700 XT).

## Keys while playing
| Key | What it does |
|---|---|
| **F9** | Performance panel: FPS only, full (VRAM, RAM, GPU, upscaler), hidden |
| **F10** | Settings menu: graphics, upscaler, performance, controls |
| **PS** or **Xbox** button, twice | Controller version, over the game |

## Troubleshooting
- **Blurry ground or flickering streets:** the video memory is full. Set textures to 2 levels lower
  and close other programs.
- **Stutter after a driver update:** use **Prepare shaders only** in the PLAY menu.
- **Closed with an error:** the launcher offers a zip of the logs, with your Windows user name taken
  out.

## Source code
- `launcher/`: the AURIX Launcher (Rust, egui).
- `patches/`: AURIX's changes to the engine, applied in name order with `git apply` over the base
  named in `.github/workflows/release.yml`.
- `scripts/montar_release.ps1`: builds the release packages.

## License
AURIX RX: Copyright (C) 2026 Pinex. The controller version was designed and written from scratch for
AURIX. GPL-3.0-or-later. See [LICENSE](LICENSE). Third-party credits and notices are in [NOTICE](NOTICE).
