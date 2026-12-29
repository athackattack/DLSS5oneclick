# DLSS5oneclick

Personal fork of [faisalkindi/DLSS5oneclick](https://github.com/faisalkindi/DLSS5oneclick). The original tool and its MIT license stay credited below.

This fork installs one setup: **ReShade with add-on support + the RenoDX DLSS 5 add-on** (`renodx-dlss5.addon64`) + the DLSS 5 model (`nvngx_dlssnr.dll`). It is a single Windows exe. Nothing third-party is bundled. Every component is downloaded from its upstream source at install time.

The RenoDX add-on is closed source and has no published license. This repository never contains `renodx-dlss5.addon64`.

## What it does

1. Pick a game.
2. Press **Install**.
3. Press **Remove** to take the files back out.

Install is offered only for a 64-bit DirectX 11 or DirectX 12 game that already ships DLSS, on an NVIDIA RTX card. The add-on hooks the game's own DLSS calls. A game with no DLSS of its own is refused.

On install the tool:

- Downloads ReShade 6.8.0 with add-on support from [reshade.me](https://reshade.me) and places the DLL as `dxgi.dll`. The DLL is pulled out of the official installer; the installer itself is not run.
- Downloads the newest `renodx-dlss5.addon64` from [RankFTW/rhi-repo](https://github.com/RankFTW/rhi-repo).
- Downloads `nvngx_dlssnr.dll` from the same releases. The `.SF` model build is preferred: it carries the RTX 50 FP8 path and the FP16 path used on older RTX cards. On an RTX 50 card the status line shows the FP8 tier.
- On a DirectX 11 game whose add-on build is older than 8, downloads [dlss5-bridge](https://github.com/NIGos/dlss5-bridge). Builds from 8 onward bridge DirectX 11 themselves, so a leftover bridge is removed.
- Writes the RenoDX settings in `ReShade.ini` (`NRHookPoint`, `NRPasses`, `NRDetailStability`) without overwriting values already there.
- In an RE Engine game, installs praydog's REFramework first, because ReShade otherwise crashes those games.
- On a laptop with both an integrated GPU and an NVIDIA GPU, sets the Windows graphics preference so the game starts on the NVIDIA card.

Remove deletes the files this tool placed. **Remove incl. ReShade** also takes ReShade out. A file this tool did not place is left alone.

The tool does not run PowerShell scripts. Downloads, file placement, and registry writes are done by the exe itself.

## Use

1. Build or copy `dlss5oneclick.exe` onto the Windows PC.
2. Run it. The Games page lists Steam, Epic, GOG, Xbox, EA, and Ubisoft installs. **Add a folder** covers anything else.
3. Open a game, check that it says **DLSS found**, then press **Install DLSS 5**.
4. In the game, press **Home**, open **Add-ons**, open **DLSS 5 Neural Rendering**, and enable it. **F6** turns the effect off and on.

Games this fork will not install into:

- No DLSS of its own
- 32-bit
- DirectX 9 or 10
- Vulkan
- AMD or non-RTX NVIDIA
- Easy Anti-Cheat, BattlEye, and the other anti-cheat markers the original tool already refused

If a game still has OptiScaler, the AIO add-on, or another leftover setup, press **Remove** first, then **Install**.

## What was left out, and why

The RenoDX add-on does not load these. They are separate engines, so this fork does not install them:

| Left out | Why the RenoDX path does not need it |
|---|---|
| OptiScaler / AMDNR | A different injector. It replaces `dxgi.dll` and cannot sit beside ReShade. |
| DLSS5-Feeder + LumeniteFX | Builds a fake DLSS contract for games that have none. The RenoDX add-on hooks a real DLSS call instead. |
| kibblerz DLSS5 ReShade AIO | A different neural add-on. Two neural consumers in one ReShade fight over the same frame. |
| ShortFuse `renodx-dlss.addon64` | Another RenoDX-family add-on. This fork installs the DLSS 5 add-on only. |
| RTX Encore, Universal RTXMFG, RTX 40 MFG unlock | Frame-generation or alternate neural engines, not part of the ReShade + RenoDX path. |
| dgVoodoo2 | Only needed to push DirectX 9 games up to DirectX 11 for the Feeder path. |

Kept because the RenoDX path uses them: game picking, DLSS detection, the DX11 bridge for older add-on builds, the model DLL, the `ReShade.ini` preset, REFramework for RE Engine games, the hybrid-GPU preference, and Remove.

## Build

Rust, Windows target. The original CI builds on Windows with the MSVC toolchain:

```
cargo test
cargo build --release
```

`renodx-dlss5.addon64` and `nvngx_dlssnr.dll` are gitignored. Do not add them to the repository.

## Credits

This fork only narrows [faisalkindi/DLSS5oneclick](https://github.com/faisalkindi/DLSS5oneclick). Credit for the original tool belongs to Faisal Bahashwan (faisalkindi).

The install still automates other people's work:

- [crosire](https://github.com/crosire) — [ReShade](https://reshade.me)
- [clshortfuse](https://github.com/clshortfuse) and the RenoDX community — [RenoDX](https://github.com/clshortfuse/renodx)
- [RankFTW](https://github.com/RankFTW) — [rhi-repo](https://github.com/RankFTW/rhi-repo), which hosts the DLSS 5 add-on and the NVIDIA model builds
- [NIGos](https://github.com/NIGos) — [dlss5-bridge](https://github.com/NIGos/dlss5-bridge)
- [praydog](https://github.com/praydog) — [REFramework](https://github.com/praydog/REFramework)
- NVIDIA — DLSS 5 and `nvngx_dlssnr.dll`
- [emilk](https://github.com/emilk) — egui / eframe

## License

MIT for this tool, same as the original. See [LICENSE](LICENSE). Copyright (c) 2026 Faisal Bahashwan.

Each downloaded component keeps its own license. ReShade is BSD-3. dlss5-bridge is MIT. `renodx-dlss5.addon64` is closed source with no license published. NVIDIA runtimes are under NVIDIA's terms.
