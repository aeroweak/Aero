# Aero v0.1.0

General-purpose Windows x64 compatibility and translation runtime for Xbox Series (GDK) titles.

[Credits and build lineage](CREDITS.md)

> **No proprietary title files or copyrighted game assets are included.** You must supply your own legally owned Xbox Series (GDK) title directory.

## Installation

Extract the package to a new folder on an NTFS drive and open `larp-launcher.exe`. Native Setup opens when the game files are not ready yet.

1. Select Choose Source Folder and pick the title files you legally own.
2. Check the install folder and free space, then select Prepare to Play.
   Setup creates `larp.exe` in the install folder.
3. Let setup finish the texture packs, then press Play.

Settings unlock once the game files are ready.

## Source

The root workspace contains the runtime and shader baker. The desktop launcher is in [launcher](launcher/). The converter, texture baker, HAL and setup tools are in [tools](tools/). Run `git submodule update --init --recursive` before building the texture baker.

## Credits

Aero is based on and a fork of **Larp More Better** (GPL-3.0-or-later).

See [LICENSE](LICENSE), [CREDITS.md](CREDITS.md) and [THIRD-PARTY.txt](packaging/frontier-launcher/THIRD-PARTY.txt).
