# What we know about DEERHUNT.EXE

Supported build: US retail CD, 1997-10-16. `DEERHUNT.EXE` SHA-1
`591718456a12d782c0fcb1c8f19164b769e3dab3`, PE timestamp 876935830.

## The program

- 32-bit Windows GUI app, built with **Visual C++ 5.0** (linker 5.02), image base 0x400000,
  entry 0x422d70 (CRT `WinMainCRTStartup`).
- **MFC 4.2, statically linked** (AfxWnd42s, RTTI type descriptors for CWnd, CWinApp, ...).
  The game classes derive from MFC and register `CRuntimeClass` names (all start with `S`).
- **Graphics: DirectDraw only.** The only DDRAW import is `DirectDrawCreate`; no Direct3D.
  Rendering is software: scaled sprites (`SScaledSprite`, `SSpriteMap`) drawn into DirectDraw
  surfaces with an 8-bit palette (`SPalette`). This is why a `ddraw.dll` proxy is the natural
  place to take over presentation for the graphics upgrade.
- Sound: DirectSound (`DirectSoundCreate`), WAVE resources, `PlaySoundA`.
- Runs on Windows 11 as-is (tested: window opens, DirectDrawCreate succeeds).

## Code layout (.text = 0x401000-0x440210, 258 KB)

| Range | Contents | Functions | Bytes |
|---|---|---|---|
| 0x401000-0x421520 | game + Sunstorm engine (16-byte aligned) | 716 | ~123 KB |
| 0x421520-0x440210 | MFC 4.2 + MSVC 5 CRT (packed, `lib`) | ~1940 | ~119 KB |

The boundary was found from alignment (library code is packed, game code aligned) and from
which data each function references (game strings 0x44b0a0-0x44b790, MFC/CRT data after).

## Classes (from CRuntimeClass names in .data, 0x44b0a0-0x44b790)

Game: SDeerGame, SDeerWnd, SDeer, SHunter, SHuntingMap, SHuntingWeapon, SRifle, SShotgun,
SScene, SMapItem, SMapViewWnd, SMapToolbarDlg, STargetRangeWnd, STargetControlBarDlg,
STrophyRoomWnd, SBulletinBoardDlg, SCompassCtrl, SWindCtrl, SZoom, SPlayer, SItem, SWeapon.

Engine: SGame, SMainWnd, SSystem, STimer, SGraphics, SGraphicsInfo, SSurface, SImage,
SImageData, SPalette, SViewport, SSprite, SScaledSprite, SSpriteList, SSpriteMap, SSound,
SDXSound, SDXSoundBuffer, SWave, SDialog, SButton, SPushButton, SRadioButton, SEdit, SFrame,
SComponent, SData, SObject, SUnit, SPoint, SVector.

Cheat-looking strings: `DHDOEINHEAT`, `DHSTEALTH`, `DHBAMBI` (and "Cheated!" in the trophy log).

## Data files

Art and sound are stored as Win32 **resources**, not loose files:

| File | Resources |
|---|---|
| DEERHUNT.EXE | 61 WAVE (2.9 MB), 13 bitmaps (1.8 MB), UI |
| DEER.DLL | `SPRITEMAP` #151 (3.7 MB): deer sprites |
| CTRLS.DLL | `SPRITEMAP` #129 (1.6 MB): controls / UI sprites |
| MAP1-3.DLL | `SPRITEMAP` #151 + large bitmaps: Indiana, Colorado, Arkansas (order unconfirmed) |
| MAP4.DLL | `SPRITEMAP` + bitmap (target range?) |
| MAP1-3.MAP | map layout data (40-53 KB each) |

The resource DLLs contain only MFC startup code; the game loads them with `LoadLibrary`
and reads the resources. Decoding `SPRITEMAP` (via `SSpriteMap`, the engine class that reads
it) is the first step for replacement / HD sprites.

## Ported so far

| Address | Name | Notes |
|---|---|---|
| 0x4199f0 | SRegion::GetRect | copies a RECT* member or zeroes the output; class name guessed |
| 0x4044e0 | SDeer::RandomTimerElapsed | 2-4 s random event timer used by the AI state machine at 0x4038d0 |
