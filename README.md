# District Logos, every entry: a GTA VI mod

**A small mod DLL for GTA VI that shows a district's logo each time you enter a different district, not only the first time you discover it.**

![One drive, five location changes: without the mod the logo shows only on the first visit; with the mod it also shows each time you enter a different district you already know](docs/route.svg)

## In short

GTA VI's map of Leonida is split into districts, and each one has its own hand-made logo. When you discover a district, its logo appears as a 4-second banner. After that you never see it again in that playthrough: every later visit shows only the plain area name.

This mod brings the logo back each time you cross into a different district you have already discovered. Everything else stays as the game made it: first visits, discovery, progress and saves work exactly as before. The mod changes the game's code in memory only, and only after checking that the code is exactly the version it was made for.

## Why I made it

There are 44 of these logos, and each was drawn for its own district. That is a lot of careful design work, and you see each piece once, for four seconds. I found that a bit sad. I wanted to see them every time I drive into a district, so I made this mod.

*clemtho*

## About the logos

- **44 logos**, one for each district of the map, each a distinct piece of graphic design.
- Rockstar Games made them in-house. As far as I could find, no individual artist has been credited publicly.
- In the unmodded game, a logo appears only at the moment its district is first discovered, then never again in that playthrough. In December 2026, [a post by SourceVI on X](https://x.com/SourceVI/status/2128975851186168023) drew attention to this, and players [asked for a patch](https://x.com/samwrite/status/2128995188542431326) that shows the logos on every entry. This mod does that.

This repository contains none of the game's art or code. It holds only the mod's own source, plus the offsets and hashes it uses to recognise the game build.

## What you will see

| When you... | Without the mod | With the mod |
|---|---|---|
| enter a district for the first time | logo, district marked discovered | the same |
| enter a different district you already discovered | area name only | **logo** (nothing is marked or saved) |
| come back into the same district (out of a shop, an interior or an unnamed area) | area name only | the same |
| enter a district above about 40 m/s (144 km/h) | area name only, or the logo held back on a first visit | the same |
| are in a cutscene or a menu | no logo | the same |

The game's own checks still apply to every logo the mod shows, just as on a first visit: the HUD must be free, and the game's HUD setting is respected.

The mod remembers the last district you entered for as long as the game runs. After you start the game, the first district you enter counts as a new one.

## Install

You need:

- Windows 10 or 11, 64-bit.
- GTA VI, build **Series X 1.0.2.1**.
- A launcher that loads every `.dll` in a `mods` folder before it loads the game.

Steps:

1. Download the `.dll` file from the [latest release](https://github.com/clemthohere/district-logos_by-clemtho/releases/latest).
2. Create a folder named `mods` beside the launcher's main `.exe`, if it is not there yet.
3. Copy the file into `mods` and rename it to `district-logos.dll`. The log file takes the DLL's name, so this keeps it matching the steps below.
4. Start the game as usual.

To update, replace the file, keeping the name `district-logos.dll`. To uninstall, delete it. The next start runs the unmodded game.

## Check that it works

On start, the console shows:

```
District logos: on (a district's logo shows each time you enter a different district).
```

The mod also writes `district-logos.log` beside the DLL, cleared at each start:

| Log line | Meaning |
|---|---|
| `district-logos 1.0.0 (for Series X 1.0.2.1)` | The mod loaded. Always the first line. |
| `waiting for the title image` | Normal: the game is not loaded yet. |
| `patched the title image at 0x... (on load): ...` | **Working.** |
| `image at 0x... (N MiB, on load): not the Series X 1.0.2.1 code this mod patches; left unchanged` | A different game build: the mod changed nothing. |
| `image at 0x... (on load): not patched (...); left as it was` | It could not apply the patch safely, so it changed nothing. The console says so too. |
| `off: LARP_DISTRICT_LOGOS=0; nothing changed` | Switched off by the environment variable. |

## Turning it off

Delete the DLL. That always works.

The mod also stays off when the game starts with the environment variable `LARP_DISTRICT_LOGOS=0`. Some launchers set this variable themselves, so deleting the DLL is the sure way.

If your launcher has its own built-in district-logos option, use either that or this DLL. If both are active, whichever patches first wins: the other one finds the code already changed and leaves it alone, so nothing breaks.

## Safety

- **Memory only.** The mod never changes a game file or a save. The only file it writes is its own log.
- **Checks before it writes.** It first hashes three stretches of the game's code (106, 46 and 130 bytes, FNV-1a 64). If even one byte differs, it changes nothing.
- **Small change.** It rewrites 39 bytes in three places and adds one 8 KiB block next to the game's code: one page for the new decision code, and one page for the last district.
- **Nothing else.** It starts no threads, hooks no other functions and uses no network. It acts once, at the moment the game is loaded.
- **Saves stay clean.** A repeat visit never marks anything, so discovery and progress stay exactly as the game keeps them. Saves made with the mod load fine without it.

## How it works

Once a frame, the game's location tracker checks whether you moved into a new location. When you did, it looks up that location's district. An undiscovered district goes through a speed check, gets marked discovered, and shows its logo. A district already discovered goes straight to the area name.

The mod changes that last decision. A discovered district now also shows its logo, provided it is not the district you were last in and you pass the same speed check:

```mermaid
flowchart TD
    A["You enter a new location"] --> B{"Is it a district?"}
    B -- no --> N["Area name only"]
    B -- yes --> C{"Discovered before?"}
    C -- no --> F["First visit, as in the game:<br/>speed check, mark discovered, logo"]
    C -- yes --> D{"Same district as last time?"}
    D -- yes --> N
    D -- no --> S{"40 m/s or slower?"}
    S -- no --> N
    S -- yes --> L["Logo for 4 seconds<br/>nothing marked"]
    classDef mod fill:#e0a14b,stroke:#8a5a1c,color:#16120f
    class D,S,L mod
```

The orange steps are what the mod adds. Everything else is the game's own logic, untouched.

### Loading

```mermaid
sequenceDiagram
    participant Launcher
    participant Mod as district-logos.dll
    participant Windows as Windows loader
    Launcher->>Mod: load every DLL in mods
    Mod->>Windows: ask to be told when a module is mapped
    Launcher->>Windows: map the game's code
    Windows->>Mod: game code mapped (none of it has run yet)
    Mod->>Mod: hash the three code windows
    Mod->>Mod: write the decision code and three jumps
    Launcher->>Launcher: start the game
```

### The three patch sites

All addresses are offsets into the game's code for build Series X 1.0.2.1. Each site is replaced by a jump into the mod's decision code, padded to the original length.

| Offset | Bytes | In the game | With the mod |
|---|---|---|---|
| `0x3cba0bf` | 15 | On a location change: undiscovered goes to the speed check, discovered goes to the area name. | No district: area name. Undiscovered: speed check, as before. Discovered and the same as last time: area name. Discovered and different: speed check. |
| `0x3cb9f67` | 15 | When a first visit held back for speed is checked again. | The same decision as above. A district that passes goes straight on, since the speed check already passed. |
| `0x3cba17c` | 9 | Speed check result: too fast holds the logo back; otherwise mark and show the logo. | Too fast: hold back if undiscovered (as before), area name if discovered. Otherwise: mark and show the logo if undiscovered (as before), logo without marking if discovered. |

The last district is a 32-bit name hash, kept in the data page. It is updated whenever you enter a district different from the last one, or any undiscovered district. It starts empty at each game start.

The mod finds memory for its block within jump range of the game's code (it tries just below the game's code first, then just above). The code page is set to execute-read before any jump to it is written.

## Build from source

Needs Rust (stable) with the `x86_64-pc-windows-msvc` target.

```
cargo build --release
```

Copy `target\release\district_logos.dll` into `mods` as `district-logos.dll`. The log takes the DLL's name, so keep that name to match the steps above.

## Tests

```
cargo test
```

The tests run the mod's decisions on the CPU against stand-ins for the game code, with no game code and no game file needed. They cover a 17-step sequence through every case above, the disassembly of the generated code, and that each patched site ends exactly where the game's code continues.

To also test against the real game code, set `DL_EXE` to the path of the game's executable. The test then reads only the three code windows it verifies. It checks that one wrong byte makes the mod refuse and change nothing, and that the real code gets patched and passes the same 17 steps.

## Tools

The `tools` folder holds what was used to make and check the patch:

- `windows.py`: prints the hashes of the three checked code windows, and confirms no relocation or thread-local load falls inside them (`python -I tools/windows.py <exe>`).
- `loadcheck`: loads the mod, then maps the launcher's prepared game image the same way the launcher does, and reports whether the three sites were patched (`loadcheck <mod.dll> <prepared image.dll>`).
- `mods-of.ps1`: lists the modules of a running process that match a pattern, with their base address and size.

## License

[GPL-3.0](LICENSE). GTA VI, its district logos and its art belong to Rockstar Games. This is a fan-made mod, not affiliated with or endorsed by Rockstar Games, and this repository contains none of their art or code.
