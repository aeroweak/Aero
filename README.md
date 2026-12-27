Aero v0.7.0

General-purpose Windows x64 compatibility and translation runtime for Xbox Series (GDK) titles.

"Credits and build lineage" (CREDITS.md)

«No proprietary title files or copyrighted game assets are included. You must supply your own legally owned Xbox Series (GDK) title directory.»

Installation

Extract the package to a new folder on an NTFS drive and open "larp-launcher.exe".

Native Setup opens automatically when the game files are not ready.

1. Select Choose Source Folder and choose the title files you legally own.
2. Check the installation folder and available disk space.
3. Select Prepare to Play.
4. Setup creates "larp.exe" in the installation folder.
5. Wait for texture pack processing to finish, then select Play.

Launcher settings become available once the game files are ready.

Texture Packs

All required ".txp" texture packs must be ready before playing.

The launcher displays the number of completed packs.

- Setup generates texture packs from your source folder.
- You can pause the baking process and continue later.
- Completed packs are not baked again.
- Existing packs can be reused if they are complete and match your source folder.

To reuse existing packs, place them inside the installation's "packs" folder, preserving their subfolder structure.

Setup processes only missing or incomplete packs.

Settings

The launcher stores user preferences in "lmb.toml", located beside the executable.

- Undo reverses the most recent settings change.
- Tools provides access to settings snapshots and restoration options.

Advanced Settings

"AdvancedSettings.ini", placed beside "larp-launcher.exe", provides additional configuration options:

- Draw distance
- Crowd density
- Traffic density
- Pipeline options
- Loading options

Values in "AdvancedSettings.ini" override the corresponding launcher settings.

Restart the game after editing this file for changes to take effect.

Optional Artwork

You can provide custom artwork by placing loose PNG or JPEG files in an "artwork" folder beside either the launcher or game executable.

Supported filenames:

- "portrait"
- "wide"
- "hero"
- "logo"
- "icon"

The launcher automatically uses its built-in artwork whenever a custom image is unavailable.

Problem Reports

To generate a diagnostic report:

1. Open Tools in the launcher.
2. Select Bug report.
3. A ZIP report is saved inside the "reports" folder.

Review the report before sharing it. Make sure it does not contain private or sensitive information.

Source

The root workspace contains the runtime and shader baker.

- "launcher/" — Desktop launcher.
- "tools/" — Converter, texture baker, HAL and setup tools.

Before building the texture baker, initialize the required Git submodules:

git submodule update --init --recursive

Credits

Aero is based on and is a fork of Larp More Better.

Larp More Better is licensed under GPL-3.0-or-later.

See the following files for licensing information, build lineage and third-party acknowledgements:

- "LICENSE"
- "CREDITS.md"
- "packaging/frontier-launcher/THIRD-PARTY.txt"

Notices

See "THIRD-PARTY.txt" for third-party software notices and "LICENSE" for licensing terms.
