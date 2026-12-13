//! Short engine and game functions, ported by hand. Class names are guesses until the
//! classes are understood; offsets are the original's.

use crate::orig;

/// 0x00418c90 (thiscall): returns `this->field_1c + this->field_2c` (a right or bottom
/// edge: position plus size).
pub unsafe extern "thiscall" fn sum_1c_2c(this: *const u8) -> i32 {
    unsafe { (*(this.add(0x1c) as *const i32)).wrapping_add(*(this.add(0x2c) as *const i32)) }
}

/// 0x00418ca0 (thiscall): returns `this->field_20 + this->field_30`.
pub unsafe extern "thiscall" fn sum_20_30(this: *const u8) -> i32 {
    unsafe { (*(this.add(0x20) as *const i32)).wrapping_add(*(this.add(0x30) as *const i32)) }
}

/// 0x0041e140 (thiscall): base constructor body: `*this = vtable 0x442988; return this`.
pub unsafe extern "thiscall" fn ctor_41e140(this: *mut u8) -> *mut u8 {
    unsafe { *(this as *mut u32) = 0x0044_2988 };
    this
}

/// 0x00401110 (thiscall, this unused): constructs the global object at 0x44f620 with the
/// original constructor at 0x401010.
pub unsafe extern "thiscall" fn init_global_401110(_this: *mut u8) -> u32 {
    unsafe { orig::thiscall0(0x0040_1010, 0x0044_f620 as *mut u8) }
}

/// 0x00401130 (thiscall, this unused): runs 0x401080 on the global object at 0x44f620.
pub unsafe extern "thiscall" fn global_401130(_this: *mut u8) -> u32 {
    unsafe { orig::thiscall0(0x0040_1080, 0x0044_f620 as *mut u8) }
}

/// 0x00401100 (static initializer): calls 0x401110, then 0x401120.
pub unsafe extern "C" fn static_init_401100() -> u32 {
    unsafe {
        init_global_401110(core::ptr::null_mut());
        let f: unsafe extern "C" fn() -> u32 = core::mem::transmute(0x0040_1120usize);
        f()
    }
}

/// 0x0040e6a0 (thiscall): `this->field_3c->fn_435daa(0)` (MFC call on a child window).
pub unsafe extern "thiscall" fn child3c_435daa(this: *mut u8) -> u32 {
    unsafe { orig::thiscall1(0x0043_5daa, *(this.add(0x3c) as *const *mut u8), 0) }
}

/// 0x00413b60 (thiscall): `this->field_48->fn_435daa(0)`.
pub unsafe extern "thiscall" fn child48_435daa(this: *mut u8) -> u32 {
    unsafe { orig::thiscall1(0x0043_5daa, *(this.add(0x48) as *const *mut u8), 0) }
}

/// 0x004178a0 (thiscall): `(this->field_0c->width + 3) & ~3`: a bitmap row pitch rounded
/// up to 4 bytes.
pub unsafe extern "thiscall" fn pitch_4178a0(this: *const u8) -> u32 {
    unsafe { (*((*(this.add(0x0c) as *const usize) + 4) as *const u32)).wrapping_add(3) & !3 }
}

/// 0x004024b0 (thiscall): `EnableWindow(this->m_hWnd, FALSE)`.
pub unsafe extern "thiscall" fn disable_window(this: *const u8) -> u32 {
    unsafe {
        let f: unsafe extern "system" fn(u32, u32) -> u32 = core::mem::transmute(orig::import(0x0045_3a48));
        f(*(this.add(0x1c) as *const u32), 0)
    }
}

/// 0x004024c0 (thiscall): `EnableWindow(this->m_hWnd, TRUE)`.
pub unsafe extern "thiscall" fn enable_window(this: *const u8) -> u32 {
    unsafe {
        let f: unsafe extern "system" fn(u32, u32) -> u32 = core::mem::transmute(orig::import(0x0045_3a48));
        f(*(this.add(0x1c) as *const u32), 1)
    }
}

/// 0x00416e80 (thiscall, ret 4): forwards to 0x43198c with the same `this` and argument.
pub unsafe extern "thiscall" fn fwd_43198c(this: *mut u8, a: u32) -> u32 {
    unsafe { orig::thiscall1(0x0043_198c, this, a) }
}

/// 0x004204f0 (thiscall): `fn_420500(this->field_0c)` (cdecl).
pub unsafe extern "thiscall" fn fwd_420500(this: *const u8) -> u32 {
    unsafe { orig::cdecl1(0x0042_0500, *(this.add(0x0c) as *const u32)) }
}

/// 0x00420560 (cdecl): returns `*p != 12`.
pub unsafe extern "C" fn not_twelve(p: *const u32) -> u32 {
    unsafe { (*p != 12) as u32 }
}

/// 0x0041ea10 (thiscall): `this->field_10 = timeGetTime()`; returns it.
pub unsafe extern "thiscall" fn stamp_time(this: *mut u8) -> u32 {
    unsafe {
        let f: unsafe extern "system" fn() -> u32 = core::mem::transmute(orig::import(0x0045_3ab0));
        let t = f();
        *(this.add(0x10) as *mut u32) = t;
        t
    }
}

/// Calls virtual slot `slot` (byte offset) of `this->field_04`, or returns 0 when it is null.
unsafe fn child4_virtual(this: *const u8, slot: usize) -> u32 {
    unsafe {
        let p = *(this.add(4) as *const *mut u8);
        if p.is_null() {
            return 0;
        }
        let vt = *(p as *const usize);
        let f: unsafe extern "thiscall" fn(*mut u8) -> u32 = core::mem::transmute(*((vt + slot) as *const usize));
        f(p)
    }
}

/// 0x0041c930 (thiscall): `this->field_04 ? this->field_04->vfunc_24() : 0`.
pub unsafe extern "thiscall" fn child4_v24(this: *const u8) -> u32 { unsafe { child4_virtual(this, 0x24) } }
/// 0x0041c940 (thiscall): `this->field_04 ? this->field_04->vfunc_28() : 0`.
pub unsafe extern "thiscall" fn child4_v28(this: *const u8) -> u32 { unsafe { child4_virtual(this, 0x28) } }
/// 0x0041c970 (thiscall): `this->field_04 ? this->field_04->vfunc_34() : 0`.
pub unsafe extern "thiscall" fn child4_v34(this: *const u8) -> u32 { unsafe { child4_virtual(this, 0x34) } }
/// 0x0041c980 (thiscall): `this->field_04 ? this->field_04->vfunc_38() : 0`.
pub unsafe extern "thiscall" fn child4_v38(this: *const u8) -> u32 { unsafe { child4_virtual(this, 0x38) } }
/// 0x0041c9d0 (thiscall): `this->field_04 ? this->field_04->vfunc_50() : 0`.
pub unsafe extern "thiscall" fn child4_v50(this: *const u8) -> u32 { unsafe { child4_virtual(this, 0x50) } }

/// 0x00401220 (stdcall, ret 4): `operator delete(p)` (0x4331e1).
pub unsafe extern "stdcall" fn delete_401220(p: u32) {
    unsafe { orig::cdecl1(0x0043_31e1, p) };
}

/// 0x00408fe0 (thiscall): `if (this->field_130) this->field_130->fn_41ec80()`.
pub unsafe extern "thiscall" fn child130_41ec80(this: *const u8) -> u32 {
    unsafe {
        let p = *(this.add(0x130) as *const *mut u8);
        if p.is_null() { 0 } else { orig::thiscall0(0x0041_ec80, p) }
    }
}

/// 0x0040b740 (thiscall, ret 4): `(this + 0x0c)->fn_4362d5(a)` (MFC member at +0x0c).
pub unsafe extern "thiscall" fn member0c_4362d5(this: *mut u8, a: u32) -> u32 {
    unsafe { orig::thiscall1(0x0043_62d5, this.add(0x0c), a) }
}

/// 0x004180d0 (thiscall, ret 8): `this->field_2c = a; this->field_30 = b` (a size).
pub unsafe extern "thiscall" fn set_2c_30(this: *mut u8, a: u32, b: u32) {
    unsafe {
        *(this.add(0x2c) as *mut u32) = a;
        *(this.add(0x30) as *mut u32) = b;
    }
}

/// 0x004178f0 (thiscall, ret 4): `out[0] = this->field_2c; out[1] = this->field_30`.
pub unsafe extern "thiscall" fn get_2c_30(this: *const u8, out: *mut u32) {
    unsafe {
        *out = *(this.add(0x2c) as *const u32);
        *out.add(1) = *(this.add(0x30) as *const u32);
    }
}

/// `this->field_98 ? this->field_98->field_<o> : 0`.
unsafe fn child98(this: *const u8, o: usize) -> u32 {
    unsafe {
        let p = *(this.add(0x98) as *const *const u8);
        if p.is_null() { 0 } else { *(p.add(o) as *const u32) }
    }
}
/// 0x0040b5e0 (thiscall): `this->field_98 ? this->field_98->field_19c : 0`.
pub unsafe extern "thiscall" fn child98_19c(this: *const u8) -> u32 { unsafe { child98(this, 0x19c) } }
/// 0x0040b600 (thiscall): `this->field_98 ? this->field_98->field_1a0 : 0`.
pub unsafe extern "thiscall" fn child98_1a0(this: *const u8) -> u32 { unsafe { child98(this, 0x1a0) } }
/// 0x0040b620 (thiscall): `this->field_98 ? this->field_98->field_1a4 : 0`.
pub unsafe extern "thiscall" fn child98_1a4(this: *const u8) -> u32 { unsafe { child98(this, 0x1a4) } }

/// 0x004173b0 (thiscall, ret 8): forwards to 0x417300 with the same `this` and arguments.
pub unsafe extern "thiscall" fn fwd_417300(this: *mut u8, a: u32, b: u32) -> u32 {
    unsafe { orig::thiscall2(0x0041_7300, this, a, b) }
}

/// 0x00418080 (thiscall, ret 8): forwards to 0x417fe0 with the same `this` and arguments.
pub unsafe extern "thiscall" fn fwd_417fe0(this: *mut u8, a: u32, b: u32) -> u32 {
    unsafe { orig::thiscall2(0x0041_7fe0, this, a, b) }
}

/// Constructor body: base constructor, then this class's vtable; returns `this`.
pub(crate) unsafe fn derived_ctor(this: *mut u8, base: u32, vtable: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(base, this);
        *(this as *mut u32) = vtable;
    }
    this
}
/// 0x0041bd50 (thiscall): constructor: base 0x4332fa, vtable 0x4426e8.
pub unsafe extern "thiscall" fn ctor_41bd50(this: *mut u8) -> *mut u8 { unsafe { derived_ctor(this, 0x0043_32fa, 0x0044_26e8) } }
/// 0x0041e910 (thiscall): constructor: base 0x41e140, vtable 0x442a20.
pub unsafe extern "thiscall" fn ctor_41e910(this: *mut u8) -> *mut u8 { unsafe { derived_ctor(this, 0x0041_e140, 0x0044_2a20) } }
/// 0x0041f090 (thiscall): constructor: base 0x41bd50, vtable 0x442b10.
pub unsafe extern "thiscall" fn ctor_41f090(this: *mut u8) -> *mut u8 { unsafe { derived_ctor(this, 0x0041_bd50, 0x0044_2b10) } }
/// 0x0041f2c0 (thiscall): constructor: base 0x420eb0, vtable 0x442c20.
pub unsafe extern "thiscall" fn ctor_41f2c0(this: *mut u8) -> *mut u8 { unsafe { derived_ctor(this, 0x0042_0eb0, 0x0044_2c20) } }
/// 0x0041f400 (thiscall): constructor: base 0x41e140, vtable 0x442cc8.
pub unsafe extern "thiscall" fn ctor_41f400(this: *mut u8) -> *mut u8 { unsafe { derived_ctor(this, 0x0041_e140, 0x0044_2cc8) } }
/// 0x00420b90 (thiscall): constructor: base 0x41e140, vtable 0x442f80.
pub unsafe extern "thiscall" fn ctor_420b90(this: *mut u8) -> *mut u8 { unsafe { derived_ctor(this, 0x0041_e140, 0x0044_2f80) } }

// --- batch 3 ---------------------------------------------------------------------------

use crate::orig::{rd, vfn, wr};
use core::mem::transmute;

/// 0x00420eb0 (thiscall): constructor: base 0x436619, vtable 0x443028.
pub unsafe extern "thiscall" fn ctor_420eb0(this: *mut u8) -> *mut u8 { unsafe { derived_ctor(this, 0x0043_6619, 0x0044_3028) } }

/// Pops the next element of an MFC-style linked list whose cursor is at `cur`:
/// `p = *cur; if (!p) return 0; *cur = p->next; return p->data`.
unsafe fn list_next(this: *mut u8, cur: usize) -> u32 {
    unsafe {
        let p: *const u32 = rd(this, cur);
        if p.is_null() {
            return 0;
        }
        wr(this, cur, *p);
        *p.add(2)
    }
}
/// 0x0040b950 (thiscall): next item of the list iterated with cursor field_48.
pub unsafe extern "thiscall" fn list48_next(this: *mut u8) -> u32 { unsafe { list_next(this, 0x48) } }
/// 0x0040b990 (thiscall): next item of the list iterated with cursor field_68.
pub unsafe extern "thiscall" fn list68_next(this: *mut u8) -> u32 { unsafe { list_next(this, 0x68) } }
/// 0x0040b9d0 (thiscall): next item of the list iterated with cursor field_28.
pub unsafe extern "thiscall" fn list28_next(this: *mut u8) -> u32 { unsafe { list_next(this, 0x28) } }
/// 0x0040b930 (thiscall): first item of the list at field_50 (cursor field_48).
pub unsafe extern "thiscall" fn list48_first(this: *mut u8) -> u32 {
    unsafe { wr(this, 0x48, rd::<u32>(this, 0x50)); list_next(this, 0x48) }
}
/// 0x0040b970 (thiscall): first item of the list at field_70 (cursor field_68).
pub unsafe extern "thiscall" fn list68_first(this: *mut u8) -> u32 {
    unsafe { wr(this, 0x68, rd::<u32>(this, 0x70)); list_next(this, 0x68) }
}
/// 0x0040b9b0 (thiscall): first item of the list at field_30 (cursor field_28).
pub unsafe extern "thiscall" fn list28_first(this: *mut u8) -> u32 {
    unsafe { wr(this, 0x28, rd::<u32>(this, 0x30)); list_next(this, 0x28) }
}

/// 0x00419ad0 (thiscall, ret 4): `if (a) { this->field_08 = a; this->fn_419ba0(); }`.
pub unsafe extern "thiscall" fn set8_refresh(this: *mut u8, a: u32) {
    if a != 0 {
        unsafe {
            wr(this, 8, a);
            orig::thiscall0(0x0041_9ba0, this);
        }
    }
}

/// 0x0040bc00 (thiscall): runs 0x42fb50 then 0x42f9c0 on the member at +0x14.
pub unsafe extern "thiscall" fn member14_reset(this: *mut u8) -> u32 {
    unsafe {
        orig::thiscall0(0x0042_fb50, this.add(0x14));
        orig::thiscall0(0x0042_f9c0, this.add(0x14))
    }
}

/// Calls virtual slot `slot` of `this->field_04` with one argument, if it is set.
unsafe fn child4_virtual1(this: *const u8, slot: usize, a: u32) {
    unsafe {
        let p: *mut u8 = rd(this, 4);
        if !p.is_null() {
            let f: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(p, slot));
            f(p, a);
        }
    }
}
/// 0x0041c9b0 (thiscall, ret 4): `if (this->field_04) this->field_04->vfunc_4c(a)`.
pub unsafe extern "thiscall" fn child4_v4c(this: *const u8, a: u32) { unsafe { child4_virtual1(this, 0x4c, a) } }
/// 0x0041c9e0 (thiscall, ret 4): `if (this->field_04) this->field_04->vfunc_54(a)`.
pub unsafe extern "thiscall" fn child4_v54(this: *const u8, a: u32) { unsafe { child4_virtual1(this, 0x54, a) } }

/// 0x00417c60 (thiscall, ret 8): `this->field_88 = a; this->field_8c = b`.
pub unsafe extern "thiscall" fn set_88_8c(this: *mut u8, a: u32, b: u32) {
    unsafe { wr(this, 0x88, a); wr(this, 0x8c, b); }
}

unsafe fn set_sys_colors(this: *mut u8, colors: usize) -> u32 {
    unsafe {
        let f: unsafe extern "system" fn(i32, *const i32, *const u32) -> u32 = transmute(orig::import(0x0045_39d8));
        f(4, this.add(0x370) as *const i32, this.add(colors) as *const u32)
    }
}
/// 0x0041d950 (thiscall): `SetSysColors(4, this->elements_370, this->colors_360)`
/// (restores the desktop colours saved at start-up).
pub unsafe extern "thiscall" fn sys_colors_360(this: *mut u8) -> u32 { unsafe { set_sys_colors(this, 0x360) } }
/// 0x0041d970 (thiscall): `SetSysColors(4, this->elements_370, this->colors_350)`.
pub unsafe extern "thiscall" fn sys_colors_350(this: *mut u8) -> u32 { unsafe { set_sys_colors(this, 0x350) } }

/// 0x0040b510 (thiscall): `if (!this->field_90) return 0; this->field_90->vfunc_28(); return 1`.
pub unsafe extern "thiscall" fn child90_v28(this: *const u8) -> u32 {
    unsafe {
        let p: *mut u8 = rd(this, 0x90);
        if p.is_null() {
            return 0;
        }
        let f: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(p, 0x28));
        f(p);
    }
    1
}

/// 0x0041a1f0 (thiscall): `if (this->field_70) this->field_70->vfunc_14(0, 2, this->field_0c, this->field_0c)`.
pub unsafe extern "thiscall" fn child70_v14(this: *const u8) -> u32 {
    unsafe {
        let p: *mut u8 = rd(this, 0x70);
        if p.is_null() {
            return 0;
        }
        let c: u32 = rd(this, 0x0c);
        let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32) -> u32 = transmute(vfn(p, 0x14));
        f(p, 0, 2, c, c)
    }
}

/// 0x0040a690 (thiscall): constructor: base 0x41f090, vtable 0x4415f0, `field_3c = 0`.
pub unsafe extern "thiscall" fn ctor_40a690(this: *mut u8) -> *mut u8 {
    unsafe { derived_ctor(this, 0x0041_f090, 0x0044_15f0); wr(this, 0x3c, 0u32); }
    this
}
/// 0x0041c750 (thiscall): constructor: base 0x41e140, vtable 0x4427f8, `field_04 = 0`.
pub unsafe extern "thiscall" fn ctor_41c750(this: *mut u8) -> *mut u8 {
    unsafe { derived_ctor(this, 0x0041_e140, 0x0044_27f8); wr(this, 4, 0u32); }
    this
}
/// 0x0041fef0 (thiscall): constructor: base 0x41e140, vtable 0x442ea0, `field_04 = field_08 = 0`.
pub unsafe extern "thiscall" fn ctor_41fef0(this: *mut u8) -> *mut u8 {
    unsafe { derived_ctor(this, 0x0041_e140, 0x0044_2ea0); wr(this, 4, 0u32); wr(this, 8, 0u32); }
    this
}
/// 0x00420f50 (thiscall): constructor: base 0x41e140, vtable 0x4430b8, `field_04 = field_08 = 0`.
pub unsafe extern "thiscall" fn ctor_420f50(this: *mut u8) -> *mut u8 {
    unsafe { derived_ctor(this, 0x0041_e140, 0x0044_30b8); wr(this, 4, 0u32); wr(this, 8, 0u32); }
    this
}

/// 0x0040b5c0 (thiscall): `this->field_90 && this->field_90->field_2c == 1`.
pub unsafe extern "thiscall" fn child90_is1(this: *const u8) -> u32 {
    unsafe {
        let p: *const u8 = rd(this, 0x90);
        (!p.is_null() && rd::<i32>(p, 0x2c) == 1) as u32
    }
}
/// 0x0040b5a0 (thiscall): `!this->field_90 || this->field_90->field_2c == 0`.
pub unsafe extern "thiscall" fn child90_is0(this: *const u8) -> u32 {
    unsafe {
        let p: *const u8 = rd(this, 0x90);
        (p.is_null() || rd::<i32>(p, 0x2c) == 0) as u32
    }
}

/// COM call `p->vtbl[slot](p, a)` where `p = this->field_08->field_08`, if this->field_74
/// and this->field_08 are set (DirectDraw palette or clipper attach).
unsafe fn com_attach(this: *const u8, a: u32) {
    unsafe {
        if rd::<u32>(this, 0x74) == 0 {
            return;
        }
        let o: *const u8 = rd(this, 8);
        if o.is_null() {
            return;
        }
        let p: *mut u8 = rd(o, 8);
        let f: unsafe extern "system" fn(*mut u8, u32) -> u32 = transmute(vfn(p, 0x70));
        f(p, a);
    }
}
/// 0x0041a380 (thiscall): `surface->vtbl[0x70](surface, this->field_74)` (COM, e.g. SetPalette).
pub unsafe extern "thiscall" fn attach_74(this: *const u8) { unsafe { com_attach(this, rd(this, 0x74)) } }
/// 0x0041a3a0 (thiscall): `surface->vtbl[0x70](surface, NULL)` (detaches it again).
pub unsafe extern "thiscall" fn detach_74(this: *const u8) { unsafe { com_attach(this, 0) } }

/// 0x0041c680 (thiscall): `this->field_08 ? this->field_08->vtbl[0x80](this->field_08, this->field_2c)
/// : E_FAIL` (COM call, e.g. IDirectDrawSurface::SetClipper/SetPalette).
pub unsafe extern "thiscall" fn com_80(this: *const u8) -> u32 {
    unsafe {
        let p: *mut u8 = rd(this, 8);
        if p.is_null() {
            return 0x8000_4005;
        }
        let f: unsafe extern "system" fn(*mut u8, u32) -> u32 = transmute(vfn(p, 0x80));
        f(p, rd(this, 0x2c))
    }
}

/// 0x00421500 (thiscall, ret 4): `this->field_04 = mmioOpenA(NULL, info, MMIO_READWRITE)`.
pub unsafe extern "thiscall" fn mmio_open(this: *mut u8, info: u32) {
    unsafe {
        let f: unsafe extern "system" fn(u32, u32, u32) -> u32 = transmute(orig::import(0x0045_3ab8));
        wr(this, 4, f(0, info, 2));
    }
}

/// 0x0040a800 (thiscall, ret 12): `this->vfunc_a8(a, b, c)`.
pub unsafe extern "thiscall" fn self_va8(this: *mut u8, a: u32, b: u32, c: u32) -> u32 {
    unsafe {
        let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32) -> u32 = transmute(vfn(this, 0xa8));
        f(this, a, b, c)
    }
}

/// 0x0041b200 (thiscall, ret 4): `this->list_54.AddTail(p); this->field_70 = this->list_54.tail`.
pub unsafe extern "thiscall" fn add_tail_54(this: *mut u8, p: u32) {
    unsafe {
        orig::thiscall1(0x0043_18a8, this.add(0x54), p);
        wr(this, 0x70, rd::<u32>(this, 0x58));
    }
}

// --- batch 5 ---------------------------------------------------------------------------

/// 0x00412c40 (thiscall): clears the state fields 3c..6c (`= 0`).
pub unsafe extern "thiscall" fn clear_412c40(this: *mut u8) -> u32 {
    unsafe { for o in [0x44, 0x40, 0x48, 0x58, 0x54, 0x64, 0x68, 0x6c, 0x3c] { wr(this, o, 0u32); } }
    0
}

/// 0x00414200 (thiscall): `field_5c = -1`, clears fields 3c..58.
pub unsafe extern "thiscall" fn clear_414200(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0x5c, -1i32);
        for o in [0x44, 0x40, 0x48, 0x54, 0x58, 0x50, 0x4c, 0x3c] { wr(this, o, 0u32); }
    }
    0
}

/// `ftol(field_size * this->scale_f8 - K) + field_pos` with K the double at 0x4422d0:
/// a scaled screen coordinate (x87 at the game's 53-bit precision, truncated like `__ftol`).
unsafe fn scaled(this: *const u8, size: usize, pos: usize) -> i32 {
    unsafe {
        let k = *(0x0044_22d0usize as *const f64);
        let v = rd::<i32>(this, size) as f64 * rd::<f64>(this, 0xf8) - k;
        (v as i32).wrapping_add(rd::<i32>(this, pos))
    }
}
/// 0x00417910 (thiscall): `ftol(width * scale - K) + x` (scaled right edge).
pub unsafe extern "thiscall" fn scaled_right(this: *const u8) -> i32 { unsafe { scaled(this, 0x2c, 0x1c) } }
/// 0x00417930 (thiscall): `ftol(height * scale - K) + y` (scaled bottom edge).
pub unsafe extern "thiscall" fn scaled_bottom(this: *const u8) -> i32 { unsafe { scaled(this, 0x30, 0x20) } }

/// 0x004194d0 (thiscall): `fn_419480(); if (field_04) { field_04->Release(); field_04 = 0; }` (COM).
pub unsafe extern "thiscall" fn release_4(this: *mut u8) -> u32 {
    unsafe {
        orig::thiscall0(0x0041_9480, this);
        let p: *mut u8 = rd(this, 4);
        if !p.is_null() {
            let f: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(p, 8));
            f(p);
            wr(this, 4, 0u32);
        }
    }
    0
}

/// `this->field_04->vfunc(args)` with 2 to 4 arguments, if set.
unsafe fn child4_args(this: *const u8, slot: usize, a: &[u32]) -> u32 {
    unsafe {
        let p: *mut u8 = rd(this, 4);
        if p.is_null() {
            return 0;
        }
        let f = vfn(p, slot);
        match a.len() {
            2 => transmute::<usize, unsafe extern "thiscall" fn(*mut u8, u32, u32) -> u32>(f)(p, a[0], a[1]),
            3 => transmute::<usize, unsafe extern "thiscall" fn(*mut u8, u32, u32, u32) -> u32>(f)(p, a[0], a[1], a[2]),
            _ => transmute::<usize, unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32) -> u32>(f)(p, a[0], a[1], a[2], a[3]),
        }
    }
}
/// 0x0041c910 (thiscall, ret 12): `if (field_04) field_04->vfunc_20(a, b, c)`.
pub unsafe extern "thiscall" fn child4_v20(this: *const u8, a: u32, b: u32, c: u32) -> u32 { unsafe { child4_args(this, 0x20, &[a, b, c]) } }
/// 0x0041c990 (thiscall, ret 12): `if (field_04) field_04->vfunc_40(a, b, c)`.
pub unsafe extern "thiscall" fn child4_v40(this: *const u8, a: u32, b: u32, c: u32) -> u32 { unsafe { child4_args(this, 0x40, &[a, b, c]) } }
/// 0x0041c950 (thiscall, ret 8): `field_04 ? field_04->vfunc_2c(a, b) : 0`.
pub unsafe extern "thiscall" fn child4_v2c(this: *const u8, a: u32, b: u32) -> u32 { unsafe { child4_args(this, 0x2c, &[a, b]) } }
/// 0x0041c8b0 (thiscall, ret 16): `if (field_04) field_04->vfunc_18(a, b, c, d)`.
pub unsafe extern "thiscall" fn child4_v18(this: *const u8, a: u32, b: u32, c: u32, d: u32) -> u32 { unsafe { child4_args(this, 0x18, &[a, b, c, d]) } }
/// 0x0041c8e0 (thiscall, ret 16): `if (field_04) field_04->vfunc_1c(a, b, c, d)`.
pub unsafe extern "thiscall" fn child4_v1c(this: *const u8, a: u32, b: u32, c: u32, d: u32) -> u32 { unsafe { child4_args(this, 0x1c, &[a, b, c, d]) } }

/// 0x00417020 (thiscall, ret 4): `if (this->fn_416fa0(a)) this->fn_416ec0(a)`.
pub unsafe extern "thiscall" fn check_then_416ec0(this: *mut u8, a: u32) -> u32 {
    unsafe {
        let r = orig::thiscall1(0x0041_6fa0, this, a);
        if r != 0 { orig::thiscall1(0x0041_6ec0, this, a) } else { 0 }
    }
}

/// 0x00420f10 (thiscall): constructor: vtable 0x4429f0, then 0x44 zeroed dwords after it
/// (the original also stores 0x110 at +4 first, which the clear overwrites).
pub unsafe extern "thiscall" fn ctor_420f10(this: *mut u8) -> *mut u8 {
    unsafe {
        wr(this, 0, 0x0044_29f0u32);
        wr(this, 4, 0x110u32);
        core::ptr::write_bytes(this.add(4), 0, 0x44 * 4);
    }
    this
}

/// 0x00409320 (thiscall, ret 4): base-class deleting destructor: `*this = vtable 0x443334;
/// if (flags & 1) delete this; return this`.
pub unsafe extern "thiscall" fn sdd_409320(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe {
        wr(this, 0, 0x0044_3334u32);
        if flags & 1 != 0 {
            orig::cdecl1(0x0043_31e1, this as u32);
        }
    }
    this
}

/// `delete p` through its virtual deleting destructor (vtable slot 4, flag 1).
unsafe fn vdelete(p: *mut u8) {
    unsafe {
        let f: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(p, 4));
        f(p, 1);
    }
}
/// 0x0040b4c0 (thiscall): `delete field_90; field_90 = 0`.
pub unsafe extern "thiscall" fn delete_90(this: *mut u8) -> u32 {
    unsafe {
        let p: *mut u8 = rd(this, 0x90);
        if !p.is_null() {
            vdelete(p);
            wr(this, 0x90, 0u32);
        }
    }
    0
}
/// 0x00405df0 (cdecl): deletes the two global objects at 0x44f6f4 and 0x44f6f0.
pub unsafe extern "C" fn delete_globals_405df0() -> u32 {
    unsafe {
        for g in [0x0044_f6f4usize, 0x0044_f6f0] {
            let p = *(g as *const *mut u8);
            if !p.is_null() {
                vdelete(p);
            }
        }
    }
    0
}
/// 0x0040a090 (thiscall): `field_7c->fn_435daa(0); delete field_7c; field_7c = 0`
/// (destroys a child window).
pub unsafe extern "thiscall" fn destroy_7c(this: *mut u8) -> u32 {
    unsafe {
        orig::thiscall1(0x0043_5daa, rd(this, 0x7c), 0);
        let p: *mut u8 = rd(this, 0x7c);
        if !p.is_null() {
            vdelete(p);
        }
        wr(this, 0x7c, 0u32);
    }
    0
}

/// 0x0040c6b0 (thiscall): calls 0x405790 on every item of the list at field_30.
pub unsafe extern "thiscall" fn each_405790(this: *mut u8) -> u32 {
    unsafe {
        let mut p = list28_first(this);
        while p != 0 {
            orig::thiscall0(0x0040_5790, p as *mut u8);
            p = list28_next(this);
        }
    }
    0
}

/// 0x00416da0 (static initializer): `global_44f704.fn_43603c(0x44b538)` (via 0x416db0).
pub unsafe extern "C" fn static_init_416da0() -> u32 {
    unsafe { orig::thiscall1(0x0043_603c, 0x0044_f704 as *mut u8, 0x0044_b538) }
}

/// 0x00420e30 (thiscall): `if (field_20->vtbl[0x50](field_20)) return 0; fn_420cd0(); return 1`
/// (COM call, e.g. IDirectDrawSurface::IsLost, then restore).
pub unsafe extern "thiscall" fn check_restore(this: *mut u8) -> u32 {
    unsafe {
        let p: *mut u8 = rd(this, 0x20);
        let f: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(p, 0x50));
        if f(p) != 0 {
            return 0;
        }
        orig::thiscall0(0x0042_0cd0, this);
    }
    1
}

/// 0x004180a0 (thiscall, ret 4): `if (field_24 != a) { field_24 = a; if (field_18)
/// field_18->vfunc_14(this, 1, 0, 0); }` (marks the owner for redraw).
pub unsafe extern "thiscall" fn set_24_notify(this: *mut u8, a: u32) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x24) == a {
            return this as u32;
        }
        wr(this, 0x24, a);
        let p: *mut u8 = rd(this, 0x18);
        if p.is_null() {
            return this as u32;
        }
        let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, u32, u32) -> u32 = transmute(vfn(p, 0x14));
        f(p, this, 1, 0, 0)
    }
}

/// 0x00401250 (cdecl): busy-waits until `ms` milliseconds have passed (GetTickCount).
pub unsafe extern "C" fn wait_ms(ms: u32) {
    unsafe {
        let tick: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3864));
        let t0 = tick();
        while tick().wrapping_sub(t0) < ms {}
    }
}

/// 0x00420570 (thiscall): colour `index` (field_08) of the palette after the header at
/// field_0c + 0x28, as 0x00RRGGBB from its first three bytes; 0 without a palette.
pub unsafe extern "thiscall" fn palette_rgb(this: *const u8) -> u32 {
    unsafe {
        let base = rd::<u32>(this, 0x0c).wrapping_add(0x28);
        if base == 0 {
            return 0;
        }
        let e = (base as usize + rd::<u32>(this, 8) as usize * 4) as *const u8;
        (*e as u32) << 16 | (*e.add(1) as u32) << 8 | *e.add(2) as u32
    }
}

// --- batch 6 ---------------------------------------------------------------------------

/// 0x00401940 (thiscall): `this->vfunc_30()`, then sets its defaults: field_2c = 6,
/// field_28 = field_18 = 1, field_38 = field_14 = 3.
pub unsafe extern "thiscall" fn defaults_401940(this: *mut u8) -> u32 {
    unsafe {
        let f: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x30));
        f(this);
        wr(this, 0x2c, 6u32);
        wr(this, 0x28, 1u32);
        wr(this, 0x18, 1u32);
        wr(this, 0x38, 3u32);
        wr(this, 0x14, 3u32);
    }
    3
}

/// 0x0040c220 (thiscall): the wind direction relative to the hunter's facing, 0..7
/// (8 = no wind): `d = field_b8; if (d == 8) return 8; d = d - field_9c->field_68 + 2`,
/// wrapped into 0..7.
pub unsafe extern "thiscall" fn relative_dir(this: *const u8) -> i32 {
    unsafe {
        let d: i32 = rd(this, 0xb8);
        if d == 8 {
            return 8;
        }
        let o: *const u8 = rd(this, 0x9c);
        let r = d.wrapping_sub(rd::<i32>(o, 0x68)).wrapping_add(2);
        if r < 0 { r + 8 } else if r > 7 { r - 8 } else { r }
    }
}

/// 0x00401010 (thiscall): constructor: base 0x43c12a(0), vtable 0x441050, field_c0 = field_c4 = 0.
pub unsafe extern "thiscall" fn ctor_401010(this: *mut u8) -> *mut u8 {
    unsafe {
        orig::thiscall1(0x0043_c12a, this, 0);
        wr(this, 0, 0x0044_1050u32);
        wr(this, 0xc0, 0u32);
        wr(this, 0xc4, 0u32);
    }
    this
}

/// 0x00415e40 (thiscall, ret 4): `if (field_44 && field_44->field_78 != a)
/// { field_44->fn_418130(a); this->fn_415cc0(0); }` (changes a frame, then redraws).
pub unsafe extern "thiscall" fn set_frame_redraw(this: *mut u8, a: u32) {
    unsafe {
        let p: *mut u8 = rd(this, 0x44);
        if !p.is_null() && rd::<u32>(p, 0x78) != a {
            orig::thiscall1(0x0041_8130, p, a);
            orig::thiscall1(0x0041_5cc0, this, 0);
        }
    }
}

/// 0x0040b4e0 (thiscall): `if (!field_90) return 0; field_b0 += 50; field_90->vfunc_2c(); return 1`.
pub unsafe extern "thiscall" fn child90_v2c(this: *mut u8) -> u32 {
    unsafe {
        let p: *mut u8 = rd(this, 0x90);
        if p.is_null() {
            return 0;
        }
        wr(this, 0xb0, rd::<i32>(this, 0xb0).wrapping_add(0x32));
        let f: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(p, 0x2c));
        f(p);
    }
    1
}

/// 0x004208f0 (thiscall, ret 12): copies `count` palette entries from `index` of the bitmap
/// at field_0c (after its 0x28-byte header) to `dst`, if dst is set, index >= 0, count >= 1.
pub unsafe extern "thiscall" fn copy_palette(this: *const u8, index: i32, count: i32, dst: *mut u32) {
    unsafe {
        let src = (rd::<u32>(this, 0x0c) as usize).wrapping_add(index as usize * 4 + 0x28) as *const u32;
        if !dst.is_null() && index >= 0 && count >= 1 {
            core::ptr::copy(src, dst, count as usize);
        }
    }
}

/// 0x004026c0 (thiscall, ret 12): window procedure: on WM_PAINT first redraws
/// (fn_415cc0(0)), then passes every message to 0x434576 (MFC default handling).
pub unsafe extern "thiscall" fn wnd_proc_4026c0(this: *mut u8, msg: u32, w: u32, l: u32) -> u32 {
    unsafe {
        if msg == 0x0f {
            orig::thiscall1(0x0041_5cc0, this, 0);
        }
        orig::thiscall3(0x0043_4576, this, msg, w, l)
    }
}

/// Deletes every object in the MFC CPtrList at `list` (head pointer at +4), then
/// `list->RemoveAll()` (0x431812).
unsafe fn delete_all(list: *mut u8) {
    unsafe {
        let mut node: *const u32 = rd(list, 4);
        while !node.is_null() {
            let next = *node as *const u32;
            let obj = *node.add(2) as *mut u8;
            if !obj.is_null() {
                vdelete(obj);
            }
            node = next;
        }
        orig::thiscall0(0x0043_1812, list);
    }
}
/// 0x00416e90 (thiscall): deletes every object in this list and empties it.
pub unsafe extern "thiscall" fn delete_all_self(this: *mut u8) -> u32 { unsafe { delete_all(this) }; 0 }
/// 0x0041e260 (thiscall): deletes every object in the list at +0x34 and empties it.
pub unsafe extern "thiscall" fn delete_all_34(this: *mut u8) -> u32 { unsafe { delete_all(this.add(0x34)) }; 0 }
/// 0x004062c0 (thiscall): deletes every object in the list at +0xfc and empties it.
pub unsafe extern "thiscall" fn delete_all_fc(this: *mut u8) -> u32 { unsafe { delete_all(this.add(0xfc)) }; 0 }

/// 0x0041b4e0 (thiscall, ret 8): stores `v` in slot log2(mask) of the table at +0x6c
/// (mask is a single bit); returns 0 when mask is 0.
pub unsafe extern "thiscall" fn set_by_bit(this: *mut u8, mask: i32, v: u32) -> u32 {
    let mut m = mask;
    let mut n: i32 = -1;
    while m != 0 {
        m >>= 1;
        n += 1;
    }
    if n < 0 {
        return 0;
    }
    unsafe { wr(this, 0x6c + n as usize * 4, v) };
    1
}

/// 0x004027a0 (thiscall, ret 4): `if (field_44 && field_44->field_74->field_14 != a &&
/// field_44->fn_418200(a)) this->fn_415cc0(0)`.
pub unsafe extern "thiscall" fn set_anim_redraw(this: *mut u8, a: u32) {
    unsafe {
        let p: *mut u8 = rd(this, 0x44);
        if p.is_null() {
            return;
        }
        let q: *const u8 = rd(p, 0x74);
        if rd::<u32>(q, 0x14) != a && orig::thiscall1(0x0041_8200, p, a) != 0 {
            orig::thiscall1(0x0041_5cc0, this, 0);
        }
    }
}

/// 0x0040c840 (thiscall): `field_2c = 2; if (field_30 != 2) { (field_40 + 0xd4)->fn_416ec0(field_04);
/// field_30 = 2; }`.
pub unsafe extern "thiscall" fn state2_40c840(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0x2c, 2u32);
        if rd::<u32>(this, 0x30) != 2 {
            let o: *mut u8 = rd(this, 0x40);
            orig::thiscall1(0x0041_6ec0, o.add(0xd4), rd(this, 4));
            wr(this, 0x30, 2u32);
        }
    }
    0
}

/// 0x0041a3e0 (thiscall): clears fields 3c..88.
pub unsafe extern "thiscall" fn clear_41a3e0(this: *mut u8) -> u32 {
    unsafe { for o in [0x48, 0x4c, 0x50, 0x44, 0x70, 0x78, 0x74, 0x7c, 0x80, 0x88, 0x40, 0x3c] { wr(this, o, 0u32); } }
    0
}

/// Frees every block in the CPtrList at `this->field_<o>`: `while (list->count)
/// operator delete(list->RemoveHead())`.
unsafe fn free_all(this: *mut u8, o: usize) {
    unsafe {
        loop {
            let list: *mut u8 = rd(this, o);
            if rd::<u32>(list, 0x0c) == 0 {
                break;
            }
            let p = orig::thiscall0(0x0043_1d8e, list);
            orig::cdecl1(0x0043_31e1, p);
        }
    }
}
/// 0x0041d150 (thiscall): frees every block in the list at field_33c.
pub unsafe extern "thiscall" fn free_all_33c(this: *mut u8) -> u32 { unsafe { free_all(this, 0x33c) }; 0 }
/// 0x0041d180 (thiscall): frees every block in the list at field_338.
pub unsafe extern "thiscall" fn free_all_338(this: *mut u8) -> u32 { unsafe { free_all(this, 0x338) }; 0 }

/// 0x0041f510 (thiscall, ret 4): `if (field_7c && !field_50 && !field_54 && a == 2)
/// field_7c = 0; return this->fn_41b610(a)`.
pub unsafe extern "thiscall" fn state_41f510(this: *mut u8, a: u32) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x7c) != 0 && rd::<u32>(this, 0x50) == 0 && rd::<u32>(this, 0x54) == 0 && a == 2 {
            wr(this, 0x7c, 0u32);
        }
        orig::thiscall1(0x0041_b610, this, a)
    }
}

/// 0x0040f9d0 (thiscall): `v = field_40->field_04->fn_40bfc0(); field_50->fn_418130(v == 25 ? 0
/// : v - 21); field_50->vfunc_84()` (picks the frame shown for the current state).
pub unsafe extern "thiscall" fn show_state_40f9d0(this: *mut u8) -> u32 {
    unsafe {
        let o: *const u8 = rd(this, 0x40);
        let v = orig::thiscall0(0x0040_bfc0, rd(o, 4)) as i32;
        let frame = if v == 0x19 { 0 } else { v.wrapping_sub(0x15) };
        let s: *mut u8 = rd(this, 0x50);
        orig::thiscall1(0x0041_8130, s, frame as u32);
        let s: *mut u8 = rd(this, 0x50);
        let f: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(s, 0x84));
        f(s)
    }
}

/// 0x00407590 (thiscall): `if (field_80) { field_80->field_2e4->fn_41c540(0, 0);
/// field_80->field_2e8->fn_41c540(0, 0); }`.
pub unsafe extern "thiscall" fn reset_two_407590(this: *mut u8) -> u32 {
    unsafe {
        let p: *const u8 = rd(this, 0x80);
        if p.is_null() {
            return 0;
        }
        orig::thiscall2(0x0041_c540, rd(p, 0x2e4), 0, 0);
        let p: *const u8 = rd(this, 0x80);
        orig::thiscall2(0x0041_c540, rd(p, 0x2e8), 0, 0)
    }
}

/// COM call `field_08->vtbl[slot](field_08, a)`, or E_FAIL without a field_08.
unsafe fn com8(this: *const u8, slot: usize, a: u32) -> u32 {
    unsafe {
        let p: *mut u8 = rd(this, 8);
        if p.is_null() {
            return 0x8000_4005;
        }
        let f: unsafe extern "system" fn(*mut u8, u32) -> u32 = transmute(vfn(p, slot));
        f(p, a)
    }
}
/// 0x0041c6a0 (thiscall, ret 4): `field_08 ? field_08->vtbl[0x44](field_08, a) : E_FAIL` (COM).
pub unsafe extern "thiscall" fn com_44(this: *const u8, a: u32) -> u32 { unsafe { com8(this, 0x44, a) } }
/// 0x0041c6c0 (thiscall, ret 4): `field_08 ? field_08->vtbl[0x68](field_08, a) : E_FAIL` (COM).
pub unsafe extern "thiscall" fn com_68(this: *const u8, a: u32) -> u32 { unsafe { com8(this, 0x68, a) } }

/// 0x0041db10 (thiscall, ret 28): forwards its seven arguments to 0x41b380 (same `this`).
pub unsafe extern "thiscall" fn fwd_41b380(this: *mut u8, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) -> u32 {
    unsafe {
        let t: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32, u32, u32) -> u32 = transmute(0x0041_b380usize);
        t(this, a, b, c, d, e, f, g)
    }
}
/// 0x0041bda0 (thiscall, ret 32): forwards its eight arguments to 0x433c0c (same `this`).
pub unsafe extern "thiscall" fn fwd_433c0c(this: *mut u8, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32, h: u32) -> u32 {
    unsafe {
        let t: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32, u32, u32, u32) -> u32 = transmute(0x0043_3c0cusize);
        t(this, a, b, c, d, e, f, g, h)
    }
}
/// 0x0041f0e0 (thiscall, ret 32): forwards its eight arguments to 0x41bda0 (same `this`).
pub unsafe extern "thiscall" fn fwd_41bda0(this: *mut u8, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32, h: u32) -> u32 {
    unsafe { fwd_433c0c(this, a, b, c, d, e, f, g, h) }
}
