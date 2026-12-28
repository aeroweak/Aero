# Aero v0.1.0

Performance and memory update over v0.6.0.

## Performance
- **Fewer background CPU spikes:** the D3D12 background shader threads now run at idle priority, also without Windows Developer Mode (from Darner).
- **GPU stays busy on black screens:** light compute work between scenes is meant to stop the card from dropping its clocks and stuttering afterwards (from Tequila).
- **One-time RAM clean-up at game start:** asks Windows to trim other processes' memory. Turn off with `LARP_RAM_OPTIMIZE_AT_START=0`.

## Memory and streaming
- DirectStorage staging buffer minimum lowered from 256/512 MB to 64/96 MB (depending on RAM).
- DirectStorage worker count is now chosen from installed RAM instead of being fixed at 12.
- Texture upload queue raised to 512 MB.

## New defaults in AdvancedSettings.ini
- Low RAM profile: essential shader prewarm only, shader bytecode released, faster memory return to Windows. This may add some pop-in or load hitches.
- Faster pipeline compilation (`high` workers, boost during gameplay, drawn pipelines kept in RAM).

## Fixes
- A saved 512 MB texture streaming budget (blurry textures) is now read as automatic.

## Turning things off
`LARP_D3D_BG_IDLE=0`, `LARP_CARD_AWAKE=0`, `LARP_RAM_OPTIMIZE_AT_START=0`

## Credits
Includes code from Darner and Tequila (GPL-3.0-or-later). See CREDITS.md.
