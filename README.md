# Aero v0.7.0

General-purpose Windows x64 compatibility and translation runtime for Xbox Series (GDK) titles.

[Credits and build lineage](CREDITS.md)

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

```ini
; Draw distance (multiplier: 0.75 = 75%, 1.00 = 100%, 1.25 = 125%, 1.50 = 150%)
LARP_LOD_SCALE_DEFAULT=1.00

; Crowd density (0..150 percent - default 100)
LARP_CROWD_DENSITY=100

; Traffic and parked vehicle density (0..150 percent - default 100)
LARP_TRAFFIC_DENSITY=100

; Graphics pipeline wait budget in ms (0 = off - default 8)
LARP_PIPELINE_WAIT_MS=8

; Faster pipeline compilation (low, medium, high, max, or 1..32)
LARP_PIPELINE_WORKERS=high

; Boost pipeline compile worker priority during gameplay (0 = off, 1 = on)
LARP_PIPELINE_IN_PLAY_BOOST=1

; Keep compiled graphics pipelines in RAM for faster reuse (0 = off, 1 = on)
LARP_KEEP_DRAWN_PIPELINES=1

; --- Low RAM (saves about 0.5-1 GB; may add some pop-in or load hitches) ---
; Prepare only the essential shaders before play
LARP_PREWARM_TIER=essential
; Do not keep blocking pipelines in RAM
LARP_KEEP_LASTING_PIPELINES=0
; Release shader bytecode from RAM
LARP_SHED_DXIL=1
; Queued texture upload limit in MB (64..1024; higher = less road blur, more RAM)
LARP_TEX_UPLOAD_BOUND_MB=512
; Return freed memory to Windows sooner (ms)
MIMALLOC_PURGE_DELAY=10

; Free other programs' RAM once when the game starts (0 = off, 1 = on; needs a rebuilt larp.exe)
LARP_RAM_OPTIMIZE_AT_START=1
