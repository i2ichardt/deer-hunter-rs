# deer-hunter-rs

A function-by-function decompilation of **Deer Hunter** (Sunstorm Interactive, 1997, Windows)
into Rust, laid out like [f4decomp](https://f4decomp.com/). The goal is a full Rust
reimplementation of the game's code, so the graphics can be modernized (higher resolution,
filtering, replacement sprites) while it still plays exactly like the original.

**No game files are in this repository.** You need your own copy of the CD. Everything
extracted from it goes to `orig/`, which is git-ignored. Don't commit or share it.

## How it works

f4decomp rebuilds each function as C++ that compiles to the *same bytes* as the original.
Byte matching isn't possible from Rust, so this project matches *behavior* instead:

1. `dh-analyze` finds every function in `DEERHUNT.EXE` and tracks it in `config/functions.csv`.
2. A function is rewritten in Rust in `crates/dh-game`, with the same calling convention
   and the same object layout.
3. `crates/dh-ddraw` builds a `ddraw.dll` that sits next to the game. Windows loads it
   instead of the system one; on startup it patches each Rust function over the original
   (a `jmp` at its first byte) and forwards DirectDraw to the real `ddraw.dll`.
4. The game runs with a mix of original and Rust code. Each port can be switched off
   (`tools\run.ps1 -Skip <addr>`) to compare it against the original.
5. When every game function is ported, the Rust code no longer needs the EXE at all.

Because the game draws only through DirectDraw (no Direct3D), the same `ddraw.dll` is the
hook point for the graphics upgrade.

## Setup (Windows)

Needs Rust (rustup) with the 32-bit target and the MSVC build tools:

```powershell
rustup target add i686-pc-windows-msvc
powershell -File tools\setup.ps1 -Image "..\Deer-Hunter_Win_EN\deer-hunter\Deer Hunter.bin"
```

`setup.ps1` extracts the disc to `orig/`, checks the EXE (`IMAGE OK`), and prints progress.
Build output goes to `C:\dev\cargo-target\deer-hunter-rs` (outside OneDrive; see
`.cargo/config.toml`).

## Everyday commands

```powershell
tools\run.ps1                                  # play with the Rust ports active
tools\run.ps1 -Original                        # original game code only (still windowed)
# Ctrl+Shift+F12 always quits the game
cargo run -q --release -p dh-analyze -- disasm 0x4044e0   # read a function
cargo run -q --release -p dh-analyze -- xrefs 0x4044e0    # who calls it
cargo run -q --release -p dh-analyze -- progress          # how far along we are
```

## Layout

| Path | What |
|---|---|
| `config/functions.csv` | every function: address, size, status, name, notes |
| `crates/dh-game` | the decompilation: Rust ports (`engine/` = Sunstorm engine, `game/` = Deer Hunter) |
| `crates/dh-ddraw` | `ddraw.dll` proxy that installs the ports into the running game |
| `tools/dh-analyze` | function finder, disassembler, xrefs, progress (the `f4check` equivalent) |
| `tools/dh-extract` | reads the CD image (.bin, MODE2/2352) |
| `docs/NOTES.md` | what we know about the program so far |
| `docs/STANDARDS.md` | rules for a port to count as done |
| `orig/` | your extracted game files (git-ignored) |

## Status values

`todo` → `ported` (Rust version exists and is hooked in) → `verified` (played in game and
compared against the original). `lib` = statically linked MFC 4.2 / MSVC 5 C runtime and
`thunk` = import stubs: these are not ported and don't count toward progress, as in f4decomp.

## Progress

See `docs/PROGRESS.md` (regenerate with `dh-analyze progress --md`).

## Art

`cargo run -p dh-sprites --target x86_64-pc-windows-msvc -- export` writes every sprite of the game's art DLLs to `orig/sprites` as PNG. The format is in docs/SPRITEMAP.md.

Replacement art goes in `mods\<DLL>\<SPRITE>.png`; see docs/MODDING.md.
