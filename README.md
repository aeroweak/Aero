# Aero v0.7.0-Beta

General-purpose Windows x64 compatibility and translation runtime for Xbox Series (GDK) titles.

Based on a fork of **Larp More Better**.

[Credits and build lineage](CREDITS.md) | [Release notes](RELEASE_NOTES.md) | [Contributing](CONTRIBUTING.md)

> **No proprietary title files or copyrighted game assets are included.** You must supply your own legally owned Xbox Series (GDK) title directory.

## Installation

Extract the package to a new folder on an NTFS drive and open `larp-launcher.exe`. Native Setup opens when the game files are not ready yet.

1. Select **Choose Source Folder** and pick the title files you legally own.
2. Check the install folder and free space, then select **Prepare to Play**.
3. Setup creates `larp.exe` in the install folder.
4. Let setup finish the texture packs, then press **Play**.

Settings unlock once the game files are ready.

## Texture Packs

All required `.txp` texture packs must be ready before playing. The launcher displays how many packs are ready.

- Setup bakes texture packs once from your source folder.
- You can pause the bake and continue later.
- Finished packs are not baked again.
- Existing packs can be reused if they are complete and match your source folder.

To reuse existing packs, place them in the installation's `packs` folder, preserving their subfolders. Setup bakes only missing or incomplete packs.

## Settings

The launcher saves preferences in `lmb.toml`, located beside the executable.

- **Undo** reverses the most recent settings change.
- **Tools** provides options to restore settings from a snapshot.

## Advanced Settings

`AdvancedSettings.ini`, placed beside `larp-launcher.exe`, configures:

- Draw distance
- Crowd density
- Traffic density
- Pipeline options
- Loading options

Its values override the launcher's settings. Restart the game after editing this file.

## Optional Artwork

Place loose PNG or JPEG files in an `artwork` folder beside the launcher or game executable.

Supported filenames: `portrait`, `wide`, `hero`, `logo`, `icon`

The launcher uses built-in artwork whenever a custom image is unavailable.

## Problem Reports

Select **Tools > Bug report** to save a diagnostic ZIP inside the `reports` folder. Review the ZIP before sharing it.

## Source Structure

The root Cargo workspace contains the runtime, core crates, and shader baker:

- `apps/larp/` — Main runtime application
- `apps/larp-shader-baker/` — Offline shader baking tool
- `crates/` — Core libraries (`larp-core`, `larp-deflate`, `larp-formats`, `larp-game`, `larp-gpu`)
- `launcher/` — Desktop launcher
- `tools/` — Converter, texture baker, HAL, and setup tools

Run the following command before building the texture baker:

```bash
git submodule update --init --recursive
