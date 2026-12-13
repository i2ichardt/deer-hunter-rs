# Porting standards

A function counts as **ported** only when all of these hold. It becomes **verified** once it
has also been exercised in a real play session with no difference from the original.

1. **One original function, one Rust function.** Registered in `dh_game::ports()` with its
   original address, and marked `ported` in `config/functions.csv` with a name.
2. **Same ABI.** Match the calling convention the disassembly shows:
   `extern "thiscall"` (this in ECX, callee pops: `ret N`), `extern "stdcall"` (`ret N`, no ECX),
   or `extern "C"` (plain `ret`, caller pops). Same argument count and return type.
3. **Same memory layout.** Read and write game objects at the original offsets. Name fields
   in the class module (`off::` constants or `#[repr(C)]` structs) as they are understood.
4. **Same behavior, including edge cases.** Signed vs unsigned compares (`jb` vs `jl`),
   integer division rounding (`idiv` truncates), x87 precision (the game uses `double`),
   and the order of side effects.
5. **Don't reimplement the runtime.** Calls into MFC / CRT (`lib` functions, e.g. `rand` at
   0x422780) go through `dh_game::orig` so the game's heap and random sequence stay intact.
   Unported game functions are called the same way until they are ported.
6. **Document the original.** A doc comment with the address, the convention, and a short
   C-like summary of what the original does. Mark guesses (class names especially) as guesses
   in the `notes` column.
7. **No game data in the repo.** No bytes, assets, or large disassembly listings copied from
   the EXE into source files.
8. **Builds clean** for `i686-pc-windows-msvc` and the game starts with the hook installed
   (`tools\run.ps1`, check `dh_ddraw.log`).

## Workflow

1. Pick a `todo` function (small leaf functions first; they unblock their callers).
2. `dh-analyze disasm <addr>` and `dh-analyze xrefs <addr>` to understand it and its callers.
3. Write the port in the right module under `crates/dh-game/src/`, add it to `ports()`.
4. Set its row in `config/functions.csv` to `ported`, give it a name and notes.
5. `tools\run.ps1`, play the part of the game that uses it; compare with `-Skip <addr>`.
6. Once it behaves identically in play, set it to `verified`.

`dh-analyze scan` can be re-run at any time; it keeps names, statuses and notes.

## Out-parameters

When a port passes a pointer to a local buffer into original code (a virtual call, an
import), size the buffer like the original stack frame, not like what the port reads
back. Example: 0x41bcd0 reads only a point, but the callee fills a whole RECT; an
8-byte buffer there corrupted the stack and crashed the Options screen.

## Virtual calls: thiscall or stdcall

A call through a vtable is `thiscall` when the object stays in `ecx` and is not pushed (game
classes, such as listener `vfunc_14`), and `stdcall` when the object is pushed as the first
argument (COM: DirectDraw, DirectSound). Read the pushes before the call, not the slot: a
wrong guess leaves the stack off by four bytes and the game exits at startup.

## x87 register forms

Disassemblers disagree about the direction of register-form `fsub`, `fsubr`, `fdiv` and
`fdivr` (and the operand order of `fsubp`/`fdivp`). When a port depends on one, read the
opcode bytes: `D8 E0+i` is st0 = st0 - st(i), `D8 E8+i` is st0 = st(i) - st0, `DC E0+i`
is st(i) = st0 - st(i), `DC E8+i` is st(i) = st(i) - st0, and the `DE` forms are the
`DC` forms followed by a pop.

## Float to int and trig

The CRT's `_ftol` (0x422740) converts through a 64-bit `fistp` and keeps the low dword, so
values past the i32 range wrap and NaN or infinities give 0. Rust's `as i32` saturates instead.
They agree for values in range; where a value can leave the range, use `engine::small::ftol`.
For `fpatan` use `x87_atan2`, which runs the FPU instruction, rather than `f64::atan2`.
