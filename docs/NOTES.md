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
- On Windows 11 the original exclusive 640x480x8 fullscreen is unusable: Windows attaches its
  `DWM8And16BitMitigation` shim to the EXE, the screen gets stuck and the menu ignores clicks.

## Windowed mode (crates/dh-ddraw)

- The game's DirectDrawCreate thunk (0x430bf0) is patched to jump to our Rust DirectDraw
  (`fake.rs`), so neither the system DirectDraw nor the compatibility shim is involved.
- Every surface is an 8-bit DIB section; Flip / drawing on the primary presents to the window
  with the current palette (SetDIBitsToDevice). Upscaling and HD art will hook in at `present`.
- The game uses screen coordinates as drawing coordinates (dialogs are drawn at their
  GetWindowRect position). USER32 imports that deal in screen coordinates are patched to a
  "virtual screen" whose origin is our client area (`input.rs`).
- DirectDraw usage seen so far: primary + 1 back buffer, offscreen sprite sheets (800x1000,
  1200x3383, 666x3476, ...), colour-fill Blt, BltFast with WAIT, Blt with KEYSRC.
- Safety: Ctrl+Shift+F12 kills the game; the mouse clip is released when the game loses focus.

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

## Map and hunt screens (windowed mode)

- The scouting map and the hunt view are popup windows (WS_POPUP, 640x480 at screen 0,0) owned by the main window. In a window that is the desktop's corner, so `CreateWindowExA` (IAT 0x453960) is hooked: such popups become children of the game window, whose client area is the virtual screen.
- `Flip` must leave the new frame in the front buffer: the map screen draws small updates (toolbar buttons) straight onto the primary afterwards.
- The WM_ACTIVATEAPP handler (0x406410 -> 0x41d570) calls `SetDisplayMode(0,0,0)` on a screen object that never set a mode. Real DirectDraw fails it and the game skips the restore; succeeding crashed on a null surface (fault 0x41d5a9).
- 0x41d510 (focus lost) spins forever (`jmp $`) if the busy flag at +0x384 is set. Worth remembering if the game ever hangs on alt-tab.
- Debug aids: a file `dh_snap.req` in the game folder makes the DLL write the current frame to `dh_snap.bmp`; `dh_frame.req` writes the enlarged frame to `dh_frame.bmp`, and also what went on the window, black sides included, to `dh_window.bmp`; `dh_trace.req` turns call tracing on from that moment.
- Native controls (the hunter name `Edit` box in the options dialog) paint themselves; `present` clips them out so the frame doesn't cover them.
- The hunt view clips the raised rifle with `IDirectDrawClipper::SetClipList` on the back buffer (it attaches and removes the clipper around each draw). `Blt` honours the clip rectangles; without them the rifle covered the toolbar.
- Window size (`view.rs`, `window.rs`): the game and its child windows stay at 640x480. The frame is composed at 2 to 4 times that (`settings::scale`, picked at start for the window size; `DH_FRAME_SCALE` forces it) and `view::show` resizes it to the largest centred 4:3 area of the window, the rest black. GetMessageA/PeekMessageA re-target mouse messages to the game window under the cursor in game coordinates, and GetClientRect/cursor APIs go through the same `View`. HD layer: see docs/MODDING.md.
- The main window is subclassed (`window::proc`): dragging an edge keeps 4:3 (WM_SIZING), Alt+Enter and F9 switch full screen (a borderless window over the whole screen). After a resize the game's panels are validated, not repainted: painting the options panel loads the saved name again.
- Aiming: the game moves the view by the cursor's distance from the middle and puts the cursor back. As in the original, a pixel of the mouse is a pixel of the game, at every window size (`input::Aim`), so the same hand movement turns the gun equally far. `scope_move` (dh-game) keeps what is less than a pixel after the division by the scope zoom.
- Scope and binoculars: `render_scope` says which piece of the panorama it copies (`SCOPE_PIECE_HOOK`), and `fake::scope_piece` gives the copy that piece's HD art. Where the panorama's ends meet there are two pieces, copied to the same corner in turn; finding them by their pixels mixed them up. A surface holding such a piece is marked `zoomed`: copied over the hunt view it replaces the HD art there, also behind its trees when the pack has no picture for the view (the hunt view's trees showed in the glass).
- Game speed: the hunt and the range run in steps of 27 ms (37 a second: 1000 / 36, set at 0x40718a), and sway, deer animations and decisions go one step at a time. The original dropped the time a slow frame lost, so everything went slower when drawing was slow. `timer_tick` now makes up for it (up to 250 ms), and `s_flip` leaves out pictures while the game is late. `DH_PRESENT_STATS=1` logs the steps: they must stay at 37 at every size, with any pack.
- `copy_rect_clipped_` (fake.rs) shares the rows of big copies out over the processor's cores; with the gun or binoculars up a step copies five large HD pictures.
- Windows colours (`colors.rs`): the original calls `SetSysColors` (0x41d950, undone by 0x41d970) for window, window text, highlight and highlight text, system-wide, and any end but a normal quit left them changed in every program. The import does nothing now. Only the name box used those colours; it gets them through `WM_CTLCOLOREDIT`, and its selection is recoloured in `read_controls`. If an earlier version left all four behind, the saved ones from `HKCU\Control Panel\Colors` are put back at the start (not with a contrast theme).
- With the original art, the name box is read with WM_PRINT and laid into the frame, so it resizes with the picture.
- Main menu and its panels (game screen 4) with a texture pack at 2x or more: `present_menu` keeps the finished picture. The game's draws on the front surface only record rectangles (`damage`); those are composed again and only pixels that changed go to the window. The game repaints a panel's board first and its buttons after, so nothing is shown until it asks for messages again (`menu_step`, from the PeekMessage hook); the watchdog is the fallback. With the original art the menus are presented as before.
- Third button pictures (`buttons.rs`): `BUTTON_HOOK` in `set_button_state` tells which atlas frame a button shows and the state asked for (2 normal, 4 mouse over, 8 pressed), before the game falls back to a frame it has. When the pack has a picture for that state, `dress` puts it over the frame in the atlas's HD layer before the next draw, and the usual one back later. The state is kept per frame, so it also holds when the panel is drawn again.
- Trophy room text (`trophy_text.rs`): the game's yellow is matched to the screen palette, which comes from the pack's wall, so it could turn into the wall's color. With a pack, `TROPHY_TEXT_HOOK` in `draw_trophy_entry` queues the text instead, and `ReleaseDC` draws it into the HD layer: light or dark by the brightness behind it, with a halo strong enough for WCAG contrast 7 (5 for the trophy just taken, in red). The original art keeps the game's text.
- Name box with a texture pack: the Edit control only edits; `name_box.rs` draws its text, selection, focus and caret as a modern field, part of the kept picture. Clicks are turned into character positions there, as the control's own font has other widths. A WM_PAINT to the options panel makes the game load the saved name again (as in the original), so PrintWindow captures reset what was typed: use `dh_frame.req` in tests. The control is created hidden (`input::create_window_ex`), or it paints a small box at its unscaled place first.
- Deer coats (`coats.rs`): `COAT_HOOK` in `engine/small.rs` tells when a deer is spawned, changes its sprite and is drawn. The coat is picked at spawn with a random generator of its own, so the game's `rand` sequence stays the same. While a deer is drawn its coat is `CURRENT`, and both the HD art and the 8-bit pixels come from that coat (8-bit colours are made from the HD art with the screen's palette). Pictures are kept up to 256 MB, oldest dropped first. A pack without `DEER/coats` is drawn as before.
- Coats on the trophy wall: `save_trophy_score` writes the coat's name to the app profile, section `Coats`, under the trophy's Time in hex, so it follows the trophy when the ranks shift; no entry means the usual deer. The room draws from the CTRLS atlas's HD layer, which holds one picture of each mount, so `dress` puts the right one there just before each mount is drawn.
- The pack's own deer (`looks.rs`): `LOOK_PLACE_HOOK` in `place_deer_sprite` gives every frame record of the deer's sprite one constant rectangle (the canvas) and sets the mirroring from the side shown, so the game's own placing, dirty rectangles and clipping go on working while its choice of animation no longer matters. The picture is chosen by a clock per deer from the mode (+0x74) and side (+0x7c). It is what is drawn (`coat_for`), what `0x418270` tests a shot against (`solid`), and `LOOK_KILL_HOOK` in `deer_shot_hit` tests the kill outline. Pictures are loaded by two threads, the pose at hand first; until one is there the last one stays. A sprite only counts as ours while its frame has our canvas, since its memory can be another object's later. The game's scratch surface for scaled sprites is 300x300 and the scale is at most 0.9, hence the 330 limit.
- A doe is saved with 0 points and `doe` or `doe:<coat>` in section `Coats`; `draw_trophy_entry` then shows it in place of the smallest buck.
- The guide's voice (`voice.rs`): `VOICE_HOOK` in `load_wave_resource` hands the game the pack's `voice/<ID>.wav`, rewritten as a plain RIFF file, in place of the WAVE resource. Files for does get sound ids from 0x200, which `load_game_sounds` adds to the sound bank only when the pack has them; `DOE_LINE_HOOK` picks one when a doe is clicked in the binoculars. The pick doesn't use the game's `rand`. `breath-in.wav` and `breath-out.wav` are ids 0x210 and 0x211, played by `breath.rs`, which is asked for the breath every tick while aiming. Folders in `voice/` with such files are guides to choose from in the F9 menu (`guide=` in `settings.ini`); the choice applies at the next start, because the game keeps pointers into the files.
- Tests: `DH_COAT=albino` gives every deer that coat, `DH_KIND=doe` that kind. `DH_FAKE_CURSOR=1` also keeps the game running when its window loses the focus and leaves the real cursor alone. The trophy table is in the registry (HKCU, shared by every copy of the game): save it before a test that bags a deer.
- `DH_PRESENT_STATS=1` logs, once a second, frames shown, pixels drawn, name box paints and the time they took.
- Widescreen hunts (`sides.rs`): the game's view stays 640 wide in the middle, so the toolbar, aiming, hits and the deer's rules are untouched. `small::draw_side` runs the game's own view drawing twice more, on two surfaces of ours, with the scroll origin moved over by the view's width, and `view::show` lays the three out as one picture. They are drawn again when `redraw_view_rect` ran since (`SIDES_STALE`), at the flip or, when something moved beside the view only, at the next step. Edge scrolling counts from the edge of the whole picture (`input::wide_x`). Only in app states 8 (hunt) and 10 (range), and never with the original art. `DH_SIDES_DEBUG=1` logs the state and the view.
- The scene around the hunter is a 2560x800 surface with hundreds of trees recorded on it. `fake::settle_scene` paints them into its HD layer once, when it is first copied to the screen (about 150 ms per spot in the Arkansas woods). Before, every picture drew all the trees in view again: 15 pictures a second there, and slow motion with the gun up.
