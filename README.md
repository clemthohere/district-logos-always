# District Logos, Every Entry

**See GTA VI's hand-crafted district logos every time you cross into a new neighborhood, not just once in an entire playthrough.**

![Stockyard district logo appearing over the skyline at sunset](docs/screenshots/stockyard.jpg)

---

## Why I made this

Leonida is split into **44 districts**, and every single one has its own custom-designed logo made in-house by Rockstar Games. In the unmodded game, each logo only flashes on screen for four seconds the very first time you discover that district, and then you never see it again for the rest of your playthrough. Every later visit just shows plain text.

That felt like a real shame for how much art went into them. Back in December 2026, [a post by SourceVI on X](https://x.com/SourceVI/status/2128975851186168023) pointed this out and players [asked for a way](https://x.com/samwrite/status/2128995188542431326) to see the logos on every entry. I wanted the same thing whenever I'm cruising around the map, so I built this small mod to bring them back.

*clemtho*

## Screenshots

Every shot below is taken in-game with the mod running.

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/balsero.jpg" alt="Balsero district logo appearing over a highway bridge at sunset" />
      <br /><sub><b>Balsero</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/downtown.jpg" alt="Downtown district logo appearing on a sunny city street" />
      <br /><sub><b>Downtown</b></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/decor-district.jpg" alt="Decor District logo in front of a reflective geometric building" />
      <br /><sub><b>Decor District</b></sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/bayside.jpg" alt="Bayside district logo along a palm-lined avenue" />
      <br /><sub><b>Bayside</b></sub>
    </td>
  </tr>
</table>

**Proof on repeat visits:** Here is **Crosstown** popping up twice during the same playthrough: once on an earlier daytime drive, and again later at sunset after the district was already discovered:

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/crosstown-day.jpg" alt="Crosstown district logo during a daytime drive" />
      <br /><sub><b>Crosstown</b> (earlier daytime drive)</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/crosstown-sunset.jpg" alt="Crosstown district logo appearing again at sunset on a repeat visit" />
      <br /><sub><b>Crosstown</b> (back again at sunset, logo still shows)</sub>
    </td>
  </tr>
</table>

## Quick Install

### What you need

So far, this mod works on **LARP-based compatibility layers** running the **Xbox build** of GTA VI (**Xbox Series X|S, build `1.0.2.1`**). Both Series X and Series S console profiles use the exact same `1.0.2.1` executable, so the mod works on both out of the box.

- **Windows 10 or 11** (64-bit)
- **GTA VI Xbox build** (Xbox Series X|S, build `1.0.2.1`)
- A **LARP-based compatibility layer / launcher** that automatically loads `.dll` files from a `mods` folder before starting the game

### Setup (takes 30 seconds)
1. Download the `.dll` from the **[latest release](https://github.com/clemthohere/district-logos_by-clemtho/releases/latest)**.
2. Create a folder named `mods` next to your launcher's main `.exe` (if it doesn't exist yet).
3. Drop the downloaded file into `mods` and rename it to **`district-logos.dll`**.
   *(The log file uses the DLL's filename, so keeping this name makes it easy to check later.)*
4. Launch the game as usual and go for a drive!

**Updating or uninstalling:**
- **Update:** Replace the file with the new release, keeping the name `district-logos.dll`.
- **Uninstall:** Just delete `district-logos.dll`. Your next launch is completely vanilla.
- **Temporarily disable:** Starting the game with the environment variable `LARP_DISTRICT_LOGOS=0` also turns the mod off (though some launchers manage this variable themselves, so deleting the DLL is always the sure way).
- **Already using a launcher with a built-in district logos toggle?** Use either that or this DLL. If both are turned on by accident, whichever patches first wins and the other backs off safely, so nothing breaks.

## How it behaves in-game

The mod is designed to feel like a natural part of the game. You won't get logo spam just walking in and out of a store, and all of Rockstar's original rules still apply.

![One drive, five location changes: without the mod the logo shows only on the first visit; with the mod it also shows each time you enter a different district you already know](docs/route.svg)

| Situation | Vanilla game | With this mod |
| :--- | :--- | :--- |
| Entering a district for the **first time** | Shows logo & marks discovered | Same as vanilla |
| Crossing into a **different** district you've already visited | Plain area name only | **Shows the 4-second logo** *(nothing marked or saved)* |
| Leaving a shop, interior, or unnamed spot back into the **same** district | Plain area name only | Same as vanilla *(no spam!)* |
| Flying through above ~144 km/h (90 mph / 40 m/s) | Area name only (or held back on first visit) | Same as vanilla |
| Inside a cutscene, menu, or with HUD turned off | No logo | Same as vanilla |

The mod keeps track of your last district for the current play session. Each time you start the game fresh, the first district you enter counts as a new one.

## Checking that it's working

When the game starts, you should see this line in the console:

```text
District logos: on (a district's logo shows each time you enter a different district).
```

The mod also creates a fresh `district-logos.log` right next to the DLL every time you launch:

| Log line | What it means |
| :--- | :--- |
| `district-logos 1.0.0 (for Xbox Series X\|S 1.0.2.1)` | Mod loaded (always the first line; v1.0 release prints `for Series X 1.0.2.1` on both profiles). |
| `waiting for the title image` | Normal: waiting for the launcher to map the game. |
| `patched the title image at 0x... (on load): ...` | **All good, the mod is active!** |
| `image at 0x... (N MiB, on load): not the Xbox Series X\|S 1.0.2.1 code this mod patches; left unchanged` | Different game build detected, so the mod stepped aside and changed nothing. |
| `image at 0x... (on load): not patched (...); left as it was` | Couldn't apply the patch safely, so it left the game untouched (shown in console too). |
| `off: LARP_DISTRICT_LOGOS=0; nothing changed` | Disabled via environment variable. |

## Is it safe?

Yes. It's built to be as lightweight and non-invasive as possible:

- **Memory only:** Never modifies any game file or save file. The only file it ever writes is its own small `district-logos.log`.
- **Clean saves:** Repeat visits never flip discovery flags or touch progression. Saves made with the mod load identically without it.
- **Strict build check:** Before writing a single byte, it verifies FNV-1a 64 hashes across three code windows (106, 46, and 130 bytes). If even one byte doesn't match the Xbox Series X|S `1.0.2.1` executable, it backs off completely.
- **Tiny footprint:** Patches just 39 bytes across three sites plus one 8 KiB helper block. No background threads, no extra hooks, and zero network access. It runs once at load time and gets out of the way.

---

<details>
<summary><strong>Under the hood: how the patch works</strong> (diagrams &amp; offsets)</summary>

Once per frame, the game's location tracker checks if you moved into a new area and looks up its district. An undiscovered district runs through a speed check, gets marked discovered, and shows its logo. An already-discovered district skips straight to the plain area name.

This mod tweaks that branch so a discovered district also displays its logo, as long as it isn't the district you were just in and you pass the game's normal speed check:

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

The amber steps are what the mod adds; everything else is the game's original logic, untouched.

### Load sequence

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

All addresses are offsets into the game's code for the **Xbox Series X|S `1.0.2.1`** build. Each site is replaced with a jump into the mod's decision stub, padded to the original instruction length.

| Offset | Bytes | Original behavior | With the mod |
| :--- | :---: | :--- | :--- |
| `0x3cba0bf` | 15 | On a location change: undiscovered goes to the speed check; discovered goes to the area name. | No district → area name. Undiscovered → speed check (unchanged). Discovered & same as last → area name. Discovered & different → speed check. |
| `0x3cb9f67` | 15 | Re-checks a first visit that was previously held back for speed. | Same decision as above. A district that passes continues straight on since the speed check already succeeded. |
| `0x3cba17c` | 9 | Speed check result: too fast holds the logo back; otherwise marks discovered and shows the logo. | Too fast → hold back if undiscovered (unchanged), area name if discovered. Otherwise → mark & show logo if undiscovered (unchanged), show logo without marking if discovered. |

The last visited district is stored as a 32-bit name hash in the mod's data page, updated whenever you enter a different district or any undiscovered district, and cleared on each game launch. The 8 KiB helper block (one execute-read code page, one data page) is allocated within jump range of the game's code (trying just below first, then just above), and the code page is marked execute-read before any jump is written.

</details>

<details>
<summary><strong>Build from source, tests &amp; tools</strong></summary>

### Build

Requires Rust (stable) with the `x86_64-pc-windows-msvc` target:

```sh
cargo build --release
```

Copy `target\release\district_logos.dll` into your `mods` folder and rename it to `district-logos.dll`.

### Tests

```sh
cargo test
```

The test suite runs the mod's generated x86-64 decision code directly on your CPU against stand-ins for the game code, with no game files needed. It verifies a 17-step route covering every branch above, checks the disassembly, and confirms every patch site resumes cleanly where the game's code continues.

To also verify against the real game executable, set `DL_EXE` to its path before running `cargo test`. The test reads only the three verified code windows, confirms a single altered byte makes the mod refuse to patch, and runs the same 17-step suite against the patched code.

### Tools

Everything in `tools/` was used to build and verify the patch:

- `windows.py`: prints the FNV-1a 64 hashes of the three checked code windows and verifies no relocation or thread-local load falls inside them (`python -I tools/windows.py <exe>`).
- `loadcheck`: loads the mod, maps the launcher's prepared game image the same way the launcher does, and reports whether all three sites patched (`loadcheck <mod.dll> <prepared image.dll>`).
- `mods-of.ps1`: lists loaded modules of a running process matching a pattern, along with base address and size.

</details>

---

## License & Credits

Licensed under **[GPL-3.0](LICENSE)**.

GTA VI and its 44 district logos belong to **Rockstar Games** (as far as I could find, no individual artist has been publicly credited). This is an unofficial, fan-made mod not affiliated with or endorsed by Rockstar Games. This repository contains no extracted game assets, logo files, or game code, only the mod's own source code and a few in-game screenshots showing it in action.
