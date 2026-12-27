# Aero v0.5.0 — Hotfix

General-purpose Windows x64 compatibility and translation runtime for Xbox Series (GDK) titles.

 |  |  |  | [Credits and build lineage](CREDITS.md)

> **No proprietary title files or copyrighted game assets are included.** You must supply your own legally owned Xbox Series (GDK) title directory.

## Installation

Extract the package to a new folder on an NTFS drive and open
larp-launcher.exe. Native Setup opens when the game files are not ready yet.
1. Select Choose Source Folder and pick the title files you legally own.
2. Check the install folder and free space, then select Prepare to Play.
   Setup creates larp.exe in the install folder.
3. Let setup finish the texture packs, then press Play.
Settings unlock once the game files are ready.


## Source

The root workspace contains the runtime and shader baker. The desktop launcher is in [launcher](launcher/). The converter, texture baker, HAL and setup tools are in [tools](tools/). Run `git submodule update --init --recursive` before building the texture baker.

## Integrity and credits

`larp-frontier` is the base repository for `Aero` and was built by  under GPL-3.0-or-later. Additional v0.8.0 and v0.8.1 credits include **skodar** (NVIDIA Streamline Frame Generation), **Beer** (varied weather & raw reflection RR), **Vodka** (shader optimizations, fixes, KBM preset), **dualsense-ps5-compatibility / DualSense PS5 Parity / SAxense**, **RenoDX (`clshortfuse`)**, and community contributors (`alfredhermesthethird`, `EmanuelErnesto`, `plt-ops`, `Feroz`, `@Phantom`, `moistman7`, `clank`, `reium`, `dabiin`, `pawl`, `zecadinha`).

See [LICENSE](LICENSE), [CREDITS.md](CREDITS.md) and [THIRD-PARTY.txt](packaging/frontier-launcher/THIRD-PARTY.txt).
