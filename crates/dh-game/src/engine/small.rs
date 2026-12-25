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

// --- batch 7 ---------------------------------------------------------------------------

/// 0x00410600 (thiscall): `if (!fn_40f670()) return 0; field_3c = 1; ShowWindow-style
/// fn_435daa(1); fn_4104d0(); fn_435e13(); return 1` (opens this panel).
pub unsafe extern "thiscall" fn open_410600(this: *mut u8) -> u32 {
    unsafe {
        if orig::thiscall0(0x0040_f670, this) == 0 {
            return 0;
        }
        wr(this, 0x3c, 1u32);
        orig::thiscall1(0x0043_5daa, this, 1);
        orig::thiscall0(0x0041_04d0, this);
        orig::thiscall0(0x0043_5e13, this);
    }
    1
}

/// 0x00415ad0 (thiscall): hides this window and its children at field_4c and field_50
/// (fn_435daa(0)), clears field_3c, then frees its parts (0x4147d0); returns 1.
pub unsafe extern "thiscall" fn close_415ad0(this: *mut u8) -> u32 {
    unsafe {
        orig::thiscall1(0x0043_5daa, this, 0);
        wr(this, 0x3c, 0u32);
        orig::thiscall1(0x0043_5daa, rd(this, 0x4c), 0);
        orig::thiscall1(0x0043_5daa, rd(this, 0x50), 0);
        free_parts_4147d0(this);
    }
    1
}

/// 0x004147d0 (thiscall): empties the object list at field_44 + 0xac, then deletes the
/// objects at field_58 and field_54 and clears both.
pub unsafe extern "thiscall" fn free_parts_4147d0(this: *mut u8) -> u32 {
    unsafe {
        let o: *mut u8 = rd(this, 0x44);
        delete_all(o.add(0xac));
        for f in [0x58, 0x54] {
            let p: *mut u8 = rd(this, f);
            if !p.is_null() {
                vdelete(p);
            }
            wr(this, f, 0u32);
        }
    }
    0
}

/// 0x004180f0 (thiscall): deletes every object in the list at +0x58, empties it, field_74 = 0.
pub unsafe extern "thiscall" fn delete_all_58(this: *mut u8) -> u32 {
    unsafe {
        delete_all(this.add(0x58));
        wr(this, 0x74, 0u32);
    }
    0
}

/// 0x0040d690 (thiscall): `if (field_c4)` deletes every object in the list at +0xb8.
pub unsafe extern "thiscall" fn delete_all_b8(this: *mut u8) -> u32 {
    unsafe {
        if rd::<u32>(this, 0xc4) != 0 {
            delete_all(this.add(0xb8));
        }
    }
    0
}

/// 0x0041bde0 (thiscall): clears fields 04..38 and counts one more live object in the
/// global at 0x44f708.
pub unsafe extern "thiscall" fn reset_41bde0(this: *mut u8) -> u32 {
    unsafe {
        for o in [4, 8, 0x34, 0x38, 0x30, 0x0c, 0x10, 0x24, 0x28, 0x1c, 0x18, 0x14, 0x2c, 0x20] {
            wr(this, o, 0u32);
        }
        let g = 0x0044_f708usize as *mut i32;
        *g = (*g).wrapping_add(1);
    }
    0
}

/// 0x00405c80 (thiscall): true when state field_74 is 4, the animation at field_5c is on its
/// last frame (field_78 == field_64 - 1) and field_88 < field_e8 (unsigned).
pub unsafe extern "thiscall" fn anim_done_405c80(this: *const u8) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x74) != 4 {
            return 0;
        }
        let a: *const u8 = rd(this, 0x5c);
        if a.is_null() || rd::<i32>(a, 0x78) != rd::<i32>(a, 0x64).wrapping_sub(1) {
            return 0;
        }
        (rd::<u32>(this, 0x88) < rd::<u32>(this, 0xe8)) as u32
    }
}

/// 0x00419710 (thiscall, ret 24): `fn_419750(a); fn_419af0(b, c, d, e, f); return 1`.
pub unsafe extern "thiscall" fn setup_419710(this: *mut u8, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32) -> u32 {
    unsafe {
        orig::thiscall1(0x0041_9750, this, a);
        let g: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32) -> u32 = transmute(0x0041_9af0usize);
        g(this, b, c, d, e, f);
    }
    1
}

/// 0x004024e0 (thiscall): field_44 = 0, field_40 = 8, field_48 = a new zeroed 16-byte block
/// (operator new 0x4331a5); returns the block.
pub unsafe extern "thiscall" fn alloc_48(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0x44, 0u32);
        wr(this, 0x40, 8u32);
        let p = orig::cdecl1(0x0043_31a5, 0x10);
        if p != 0 {
            core::ptr::write_bytes(p as *mut u8, 0, 0x10);
        }
        wr(this, 0x48, p);
        p
    }
}

/// 0x00418aa0 (thiscall, ret 8): `if (!field_34 || !field_34->vfunc_5c(a, b)) return 0;
/// this->vfunc_68(); return 1`.
pub unsafe extern "thiscall" fn child34_v5c(this: *mut u8, a: u32, b: u32) -> u32 {
    unsafe {
        let p: *mut u8 = rd(this, 0x34);
        if p.is_null() {
            return 0;
        }
        let f: unsafe extern "thiscall" fn(*mut u8, u32, u32) -> u32 = transmute(vfn(p, 0x5c));
        if f(p, a, b) == 0 {
            return 0;
        }
        let g: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x68));
        g(this);
    }
    1
}

/// 0x00420df0 (thiscall, ret 4): asks the surface at field_20 for its flags (COM slot 0x24);
/// if bit 2 is set restores it (0x420e30); then returns `field_20->vtbl[0x30](field_20, 0, 0, a)`.
pub unsafe extern "thiscall" fn surface_420df0(this: *mut u8, a: u32) -> u32 {
    unsafe {
        let mut flags: u32 = 0;
        let p: *mut u8 = rd(this, 0x20);
        let f: unsafe extern "system" fn(*mut u8, *mut u32) -> u32 = transmute(vfn(p, 0x24));
        f(p, &mut flags);
        if flags & 2 != 0 {
            check_restore(this);
        }
        let p: *mut u8 = rd(this, 0x20);
        let g: unsafe extern "system" fn(*mut u8, u32, u32, u32) -> u32 = transmute(vfn(p, 0x30));
        g(p, 0, 0, a)
    }
}

/// 0x00404da0 (thiscall): flat distance from this object (doubles x at +0x10, y at +0x18)
/// to the hunter (`field_58->field_9c`, same layout).
pub unsafe extern "thiscall" fn dist_to_hunter(this: *const u8) -> f64 {
    unsafe {
        let w: *const u8 = rd(this, 0x58);
        let h: *const u8 = rd(w, 0x9c);
        let dx = rd::<f64>(this, 0x10) - rd::<f64>(h, 0x10);
        let dy = rd::<f64>(this, 0x18) - rd::<f64>(h, 0x18);
        (dx * dx + dy * dy).sqrt()
    }
}

/// 0x00407df0 (thiscall, ret 4): `if (p = field_128) { p->fn_419140(a); p->fn_419300(a, 0);
/// p->fn_419030(a, 0); }`.
pub unsafe extern "thiscall" fn child128_407df0(this: *mut u8, a: u32) {
    unsafe {
        if rd::<u32>(this, 0x128) == 0 {
            return;
        }
        orig::thiscall1(0x0041_9140, rd(this, 0x128), a);
        orig::thiscall2(0x0041_9300, rd(this, 0x128), a, 0);
        orig::thiscall2(0x0041_9030, rd(this, 0x128), a, 0);
    }
}

/// 0x00409660 (thiscall): `if (field_108)` for each window in the list at +0xfc:
/// `w->vfunc_c8(0); w->fn_435daa(0)` (hides them).
pub unsafe extern "thiscall" fn hide_all_409660(this: *mut u8) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x108) == 0 {
            return 0;
        }
        let mut node: *const u32 = rd(this, 0x100);
        while !node.is_null() {
            let w = *node.add(2) as *mut u8;
            node = *node as *const u32;
            let f: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(w, 0xc8));
            f(w, 0);
            orig::thiscall1(0x0043_5daa, w, 0);
        }
    }
    0
}

/// 0x00420050 (thiscall): destructor: vtable 0x442ed0; frees field_0c, and field_10 when it
/// is owned (field_14) (CRT free 0x4228e0); then the base destructor 0x420f90.
pub unsafe extern "thiscall" fn dtor_420050(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_2ed0u32);
        let p: u32 = rd(this, 0x0c);
        if p != 0 {
            orig::cdecl1(0x0042_28e0, p);
        }
        if rd::<u32>(this, 0x14) != 0 {
            let p: u32 = rd(this, 0x10);
            if p != 0 {
                orig::cdecl1(0x0042_28e0, p);
            }
        }
        orig::thiscall0(0x0042_0f90, this)
    }
}

/// 0x0040c1e0 (thiscall): moves every object whose type (field_28) is 18..20 from the list
/// at +0x4c to the list at +0x6c.
pub unsafe extern "thiscall" fn move_types_40c1e0(this: *mut u8) -> u32 {
    unsafe {
        let mut node: *const u32 = rd(this, 0x50);
        while !node.is_null() {
            let pos = node;
            let obj = *node.add(2) as *mut u8;
            node = *node as *const u32;
            let t: i32 = rd(obj, 0x28);
            if (0x12..=0x14).contains(&t) {
                orig::thiscall1(0x0043_18a8, this.add(0x6c), obj as u32);
                orig::thiscall1(0x0043_1910, this.add(0x4c), pos as u32);
            }
        }
    }
    0
}

/// 0x00420e60 (thiscall): releases the surface at field_20 (COM), takes this surface off the
/// global count (0x44f714) and its bytes off the global total (0x44f718, size from 0x421230).
pub unsafe extern "thiscall" fn release_surface(this: *mut u8) -> u32 {
    unsafe {
        let p: *mut u8 = rd(this, 0x20);
        if !p.is_null() {
            let f: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(p, 8));
            f(p);
        }
        let n = 0x0044_f714usize as *mut i32;
        *n = (*n).wrapping_sub(1);
        let size = orig::thiscall0(0x0042_1230, this);
        let t = 0x0044_f718usize as *mut u32;
        *t = (*t).wrapping_sub(size);
        wr(this, 0x20, 0u32);
        size
    }
}

/// 0x00418c50 (thiscall): deletes every object in the array at +0x38 (data field_3c, count
/// field_40), then empties it (CObArray::SetSize(0, -1), 0x431e1c).
pub unsafe extern "thiscall" fn delete_array_38(this: *mut u8) -> u32 {
    unsafe {
        if rd::<i32>(this, 0x40) == 0 {
            return 0;
        }
        let mut i = 0;
        while i < rd::<i32>(this, 0x40) {
            let data: *const *mut u8 = rd(this, 0x3c);
            let p = *data.add(i as usize);
            if !p.is_null() {
                vdelete(p);
            }
            i += 1;
        }
        orig::thiscall2(0x0043_1e1c, this.add(0x38), 0, u32::MAX)
    }
}

// --- batch 8 ---------------------------------------------------------------------------

/// 0x00403890 (thiscall): per-frame deer update: stamps the time (timeGetTime) in field_e8;
/// unless the state (field_74) or next state (field_78) is 4, runs 0x4038d0 and 0x403bb0;
/// then 0x403dd0 and 0x4041f0.
pub unsafe extern "thiscall" fn deer_tick(this: *mut u8) -> u32 {
    unsafe {
        let t: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3ab0));
        wr(this, 0xe8, t());
        if rd::<u32>(this, 0x74) != 4 && rd::<u32>(this, 0x78) != 4 {
            orig::thiscall0(0x0040_38d0, this);
            orig::thiscall0(0x0040_3bb0, this);
        }
        // Not in the original: the mod's deer debug menu may take over what it wants.
        let hook = DEER_HOOK.load(core::sync::atomic::Ordering::Relaxed);
        if hook != 0 {
            let f: unsafe fn(*mut u8) = transmute(hook);
            f(this);
        }
        orig::thiscall0(0x0040_3dd0, this);
        orig::thiscall0(0x0040_41f0, this)
    }
}

/// Shared tail of 0x417f50 / 0x417f90: the current frame (field_74) sets the size
/// (field_2c, field_30 from its +0x18, +0x1c).
unsafe fn take_frame_size(this: *mut u8) {
    unsafe {
        let f: *const u8 = rd(this, 0x74);
        wr(this, 0x2c, rd::<u32>(f, 0x18));
        wr(this, 0x30, rd::<u32>(f, 0x1c));
    }
}
/// 0x00417f50 (thiscall, ret 8): empties the frame list, loads frames `a` from `src`
/// (src->fn_41e6a0(a, &list)), makes the first one current; 0 when loading fails.
pub unsafe extern "thiscall" fn load_frames(this: *mut u8, a: u32, src: *mut u8) -> u32 {
    unsafe {
        delete_all_58(this);
        if orig::thiscall2(0x0041_e6a0, src, a, this.add(0x58) as u32) == 0 {
            return 0;
        }
        let head: *const u32 = rd(this, 0x5c);
        wr(this, 0x74, *head.add(2));
        take_frame_size(this);
    }
    1
}
/// 0x00417f90 (thiscall, ret 8): empties the frame list, loads one frame `a` from `src` into
/// field_74 (src->fn_41e7c0(a, field_74)) and adds it to the list (0x43187e); 0 on failure.
pub unsafe extern "thiscall" fn load_frame(this: *mut u8, a: u32, src: *mut u8) -> u32 {
    unsafe {
        delete_all_58(this);
        if orig::thiscall2(0x0041_e7c0, src, a, rd(this, 0x74)) == 0 {
            return 0;
        }
        orig::thiscall1(0x0043_187e, this.add(0x58), rd(this, 0x74));
        take_frame_size(this);
    }
    1
}

/// 0x0040a7b0 (thiscall, ret 12): with a handler (field_3c) calls
/// `field_3c->fn_406410(hwnd, a, b, c)` (hwnd = field_1c), else `this->vfunc_a8(a, b, c)`.
pub unsafe extern "thiscall" fn dispatch_40a7b0(this: *mut u8, a: u32, b: u32, c: u32) -> u32 {
    unsafe {
        let h: *mut u8 = rd(this, 0x3c);
        if !h.is_null() {
            let hwnd = if this.is_null() { 0 } else { rd::<u32>(this, 0x1c) };
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32) -> u32 = transmute(0x0040_6410usize);
            return f(h, hwnd, a, b, c);
        }
        let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32) -> u32 = transmute(vfn(this, 0xa8));
        f(this, a, b, c)
    }
}

/// 0x004208a0 (thiscall, ret 16): draws this DIB (header field_0c, bits field_10) unscaled at
/// (x, y) into the CDC `dc` with StretchDIBits and raster op `rop`.
pub unsafe extern "thiscall" fn draw_dib(this: *const u8, dc: *const u8, x: i32, y: i32, rop: u32) -> i32 {
    unsafe {
        let bmi: *const u8 = rd(this, 0x0c);
        let bits: u32 = rd(this, 0x10);
        let h: i32 = rd(bmi, 8);
        let w: i32 = rd(bmi, 4);
        let hdc = if dc.is_null() { 0 } else { rd::<u32>(dc, 4) };
        let hook = DIB_HOOK.load(core::sync::atomic::Ordering::Relaxed);
        if hook != 0 {
            let hook: unsafe fn(u32, i32, i32, i32, i32, *const u8, *const u8, u32) -> bool = transmute(hook);
            if hook(hdc, x, y, w, h, bits as *const u8, bmi, rop) {
                return h.abs();
            }
        }
        let f: unsafe extern "system" fn(u32, i32, i32, i32, i32, i32, i32, i32, i32, u32, *const u8, u32, u32) -> i32 =
            transmute(orig::import(0x0045_3644));
        f(hdc, x, y, w, h, 0, 0, w, h, bits, bmi, 0, rop)
    }
}

/// When set, draw_dib (0x4208a0, pictures drawn straight onto a window, such as the title
/// splash) asks it first: (dc, x, y, w, h, bits, header, rop), true when it drew the
/// picture itself (the mod's HD version).
pub static DIB_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

/// 0x00419190 (thiscall, ret 4): `if (field_38) { field_34 = a; if (!a)` calls COM slot 0x48
/// on the surface (+0x20) of every item in the array at field_18 (count field_28) `}`.
pub unsafe extern "thiscall" fn set_34_419190(this: *mut u8, a: u32) {
    unsafe {
        if rd::<u32>(this, 0x38) == 0 {
            return;
        }
        wr(this, 0x34, a);
        if a != 0 {
            return;
        }
        let mut i = 0;
        while i < rd::<i32>(this, 0x28) {
            let items: *const *const u8 = rd(this, 0x18);
            let it = *items.add(i as usize);
            if !it.is_null() {
                let s: *mut u8 = rd(it, 0x20);
                if !s.is_null() {
                    let f: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(s, 0x48));
                    f(s);
                }
            }
            i += 1;
        }
    }
}

/// 0x0041eda0 (thiscall): constructor: field_04 = 0, vtable 0x442ae0, then init 0x41ed90.
/// (The original's SEH frame only matters if the init throws.)
pub unsafe extern "thiscall" fn ctor_41eda0(this: *mut u8) -> *mut u8 {
    unsafe {
        wr(this, 4, 0u32);
        wr(this, 0, 0x0044_2ae0u32);
        orig::thiscall0(0x0041_ed90, this);
    }
    this
}

/// Destructor shape shared by 0x409370 / 0x4093e0 / 0x40a830: vtable 0x443eb4, base
/// cleanup 0x438195, then the root vtable 0x443334.
unsafe fn dtor_443eb4(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_3eb4u32);
        orig::thiscall0(0x0043_8195, this);
        wr(this, 0, 0x0044_3334u32);
    }
    this as u32
}
/// 0x00409370 (thiscall): destructor (vtable 0x443eb4, cleanup 0x438195, base 0x443334).
pub unsafe extern "thiscall" fn dtor_409370(this: *mut u8) -> u32 { unsafe { dtor_443eb4(this) } }
/// 0x004093e0 (thiscall): destructor (vtable 0x443eb4, cleanup 0x438195, base 0x443334).
pub unsafe extern "thiscall" fn dtor_4093e0(this: *mut u8) -> u32 { unsafe { dtor_443eb4(this) } }
/// 0x0040a830 (thiscall): destructor (vtable 0x443eb4, cleanup 0x438195, base 0x443334).
pub unsafe extern "thiscall" fn dtor_40a830(this: *mut u8) -> u32 { unsafe { dtor_443eb4(this) } }

/// 0x00411340 (thiscall, ret 4): field_54 = a; picks field_50 for it:
/// 1 and 4 -> 0x136, 2 -> 0x17c, 3 -> 0x14f.
pub unsafe extern "thiscall" fn set_54_411340(this: *mut u8, a: i32) -> i32 {
    unsafe {
        wr(this, 0x54, a);
        match a {
            1 | 4 => wr(this, 0x50, 0x136u32),
            2 => wr(this, 0x50, 0x17cu32),
            3 => wr(this, 0x50, 0x14fu32),
            _ => {}
        }
    }
    a.wrapping_sub(1)
}

/// 0x0041fb00 (thiscall, ret 4): `field_7c = on; this->vfunc_c8(on ? 8 : field_54 ? 4 : 2)`
/// (button look: pressed, checked or normal).
pub unsafe extern "thiscall" fn set_pressed(this: *mut u8, on: u32) -> u32 {
    unsafe {
        let look = if on != 0 {
            wr(this, 0x7c, 1u32);
            8
        } else {
            wr(this, 0x7c, 0u32);
            if rd::<u32>(this, 0x54) != 0 { 4 } else { 2 }
        };
        let f: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(this, 0xc8));
        f(this, look)
    }
}

/// 0x00419480 (thiscall): deletes every object in the array at +0x14 (data field_18, count
/// field_1c), then empties it (SetSize(0, -1), called twice like the original).
pub unsafe extern "thiscall" fn delete_array_14(this: *mut u8) -> u32 {
    unsafe {
        let mut i = 0;
        while i < rd::<i32>(this, 0x1c) {
            let data: *const *mut u8 = rd(this, 0x18);
            let p = *data.add(i as usize);
            if !p.is_null() {
                vdelete(p);
            }
            i += 1;
        }
        orig::thiscall2(0x0043_1e1c, this.add(0x14), 0, u32::MAX);
        orig::thiscall2(0x0043_1e1c, this.add(0x14), 0, u32::MAX)
    }
}

/// 0x004209b0 (thiscall, ret 8): address of pixel (x, y) in this bottom-up DIB
/// (`bits + (height - y - 1) * pitch + x`, pitch from vfunc_34), or 0 when outside.
pub unsafe extern "thiscall" fn pixel_addr(this: *mut u8, x: i32, y: i32) -> u32 {
    unsafe {
        let bmi: *const u8 = rd(this, 0x0c);
        if x >= rd::<i32>(bmi, 4) || y >= rd::<i32>(bmi, 8) {
            return 0;
        }
        let f: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(this, 0x34));
        let pitch = f(this);
        let bmi: *const u8 = rd(this, 0x0c);
        let row = rd::<i32>(bmi, 8).wrapping_sub(y).wrapping_sub(1);
        (row.wrapping_mul(pitch) as u32).wrapping_add(rd::<u32>(this, 0x10)).wrapping_add(x as u32)
    }
}

/// 0x004041a0 (thiscall): turns the facing (field_7c, 0..7) one step toward the wanted facing
/// (field_80) the short way round.
pub unsafe extern "thiscall" fn turn_step(this: *mut u8) -> i32 {
    unsafe {
        let d: i32 = rd(this, 0x7c);
        let t: i32 = rd(this, 0x80);
        if t == d {
            return t;
        }
        let diff = d - t;
        if diff < -3 || (diff > 0 && diff <= 4) {
            let n = d - 1;
            wr(this, 0x7c, if n < 0 { 7 } else { n });
            n
        } else {
            let n = (d + 1) % 8;
            wr(this, 0x7c, n);
            n
        }
    }
}

/// 0x0041d1b0 (thiscall, ret 4): takes its two child panes and two values from `p`
/// (`p[1]`, `p[2]` into field_2f8 / field_2fc, setting their owner +0x24 to this;
/// `p[3]`, `p[4]` into field_2f0 / field_2f4); 0 when p is null.
pub unsafe extern "thiscall" fn attach_panes(this: *mut u8, p: *const u32) -> u32 {
    unsafe {
        if p.is_null() {
            return 0;
        }
        for (i, f) in [(1, 0x2f8), (2, 0x2fc)] {
            let c = *p.add(i) as *mut u8;
            wr(this, f, c as u32);
            if !c.is_null() {
                wr(c, 0x24, this as u32);
            }
        }
        wr(this, 0x2f0, *p.add(3));
        wr(this, 0x2f4, *p.add(4));
    }
    1
}

// --- batch 9 ---------------------------------------------------------------------------

/// 0x0041fc70 (thiscall, ret 16): creates this child window (0x439f58 with style
/// WS_VISIBLE | 0x80, `rect`, `parent`, `id`) and keeps a copy of `rect` in a new
/// 16-byte block at field_3c; 0 when creation fails.
pub unsafe extern "thiscall" fn create_41fc70(this: *mut u8, _a: u32, parent: u32, rect: *const u8, id: u32) -> u32 {
    unsafe {
        if orig::thiscall4(0x0043_9f58, this, 0x1000_0080, rect as u32, parent, id) == 0 {
            return 0;
        }
        let p = orig::cdecl1(0x0043_31a5, 0x10);
        wr(this, 0x3c, p);
        let f: unsafe extern "system" fn(u32, *const u8) -> i32 = transmute(orig::import(0x0045_39ec));
        f(p, rect);
    }
    1
}

/// 0x0040b120 (thiscall, ret 16): starts a move: field_88 = 10.0 (double), field_a8 += 100,
/// fields 78..84 = a, b, c, d.
pub unsafe extern "thiscall" fn start_move_40b120(this: *mut u8, a: u32, b: u32, c: u32, d: u32) {
    unsafe {
        wr(this, 0x88, 10.0f64);
        wr(this, 0xa8, rd::<i32>(this, 0xa8).wrapping_add(100));
        wr(this, 0x78, a);
        wr(this, 0x7c, b);
        wr(this, 0x80, c);
        wr(this, 0x84, d);
    }
}

/// 0x00421480 (thiscall): frees the global memory block behind field_10 (GlobalHandle, then
/// GlobalUnlock + GlobalFree unless field_18 says it is borrowed) and clears field_10/14;
/// returns 1, or 0 when there was none.
pub unsafe extern "thiscall" fn free_global_421480(this: *mut u8) -> u32 {
    unsafe {
        let p: u32 = rd(this, 0x10);
        if p == 0 {
            return 0;
        }
        let handle: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3724));
        let h = handle(p);
        if h == 0 {
            return 0;
        }
        if rd::<u32>(this, 0x18) == 0 {
            let unlock: unsafe extern "system" fn(u32) -> i32 = transmute(orig::import(0x0045_3728));
            let free: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_372c));
            unlock(h);
            free(h);
        }
        wr(this, 0x10, 0u32);
        wr(this, 0x14, 0u32);
    }
    1
}

/// 0x00405790 (thiscall): removes this object's sprite (field_5c) from the scene list
/// (global 0x44f6ec + 0xac, fn_416fa0) and deletes it; resets field_5c, field_84 = -1,
/// field_7c, field_6c.
pub unsafe extern "thiscall" fn drop_sprite_405790(this: *mut u8) -> u32 {
    unsafe {
        let s: u32 = rd(this, 0x5c);
        if s == 0 {
            return 0;
        }
        let g = *(0x0044_f6ecusize as *const *mut u8);
        let r = orig::thiscall1(0x0041_6fa0, g.add(0xac), s) as *mut u8;
        if !r.is_null() {
            vdelete(r);
        }
        wr(this, 0x5c, 0u32);
        wr(this, 0x84, -1i32);
        wr(this, 0x7c, 0u32);
        wr(this, 0x6c, 0u32);
    }
    0
}

/// Constructor shape: base constructor, own vtable, then the class's init function.
unsafe fn ctor_init(this: *mut u8, base: u32, vt: u32, init: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(base, this);
        wr(this, 0, vt);
        orig::thiscall0(init, this);
    }
    this
}
/// 0x00412c60 (thiscall): constructor: base 0x41bd50, vtable 0x441fd8, init 0x412c40.
pub unsafe extern "thiscall" fn ctor_412c60(this: *mut u8) -> *mut u8 { unsafe { ctor_init(this, 0x0041_bd50, 0x0044_1fd8, 0x0041_2c40) } }
/// 0x00414230 (thiscall): constructor: base 0x41bd50, vtable 0x4420b8, init 0x414200.
pub unsafe extern "thiscall" fn ctor_414230(this: *mut u8) -> *mut u8 { unsafe { ctor_init(this, 0x0041_bd50, 0x0044_20b8, 0x0041_4200) } }
/// 0x0041b290 (thiscall): constructor: base 0x41bd50, vtable 0x442600, init 0x41b240.
pub unsafe extern "thiscall" fn ctor_41b290(this: *mut u8) -> *mut u8 { unsafe { ctor_init(this, 0x0041_bd50, 0x0044_2600, 0x0041_b240) } }
/// 0x0041be20 (thiscall): constructor: base 0x41e140, vtable 0x4427c8, init 0x41bde0.
pub unsafe extern "thiscall" fn ctor_41be20(this: *mut u8) -> *mut u8 { unsafe { ctor_init(this, 0x0041_e140, 0x0044_27c8, 0x0041_bde0) } }

/// Destructor shape: own vtable, member cleanup `m(this + off)`, then the base destructor.
unsafe fn dtor_member(this: *mut u8, vt: u32, off: usize, m: u32, base: u32) -> u32 {
    unsafe {
        wr(this, 0, vt);
        orig::thiscall0(m, this.add(off));
        orig::thiscall0(base, this)
    }
}
/// 0x00416e30 (thiscall): destructor: vtable 0x4422a0, member +0x1c (0x41ff30), base 0x431832.
pub unsafe extern "thiscall" fn dtor_416e30(this: *mut u8) -> u32 { unsafe { dtor_member(this, 0x0044_22a0, 0x1c, 0x0041_ff30, 0x0043_1832) } }
/// 0x0041f3a0 (thiscall): destructor: vtable 0x442c98, member +8 (0x41e110), base 0x420f30.
pub unsafe extern "thiscall" fn dtor_41f3a0(this: *mut u8) -> u32 { unsafe { dtor_member(this, 0x0044_2c98, 8, 0x0041_e110, 0x0042_0f30) } }
/// 0x0040d730 (thiscall): destructor: vtable 0x441a00, cleanup 0x40d780, base 0x41bd90.
pub unsafe extern "thiscall" fn dtor_40d730(this: *mut u8) -> u32 { unsafe { dtor_member(this, 0x0044_1a00, 0, 0x0040_d780, 0x0041_bd90) } }

/// 0x0041c5b0 (thiscall): when a stream (field_08) of type 0x218 is open, creates an item
/// via `field_04->vtbl[0x2c](field_04, 0, 1)` (COM) and registers it with field_24
/// (0x41d990); returns it, 0 on failure, or E_FAIL.
pub unsafe extern "thiscall" fn new_item_41c5b0(this: *mut u8) -> u32 {
    unsafe {
        if rd::<u32>(this, 8) == 0 || rd::<u32>(this, 0x28) != 0x218 {
            return 0x8000_4005;
        }
        let p: *mut u8 = rd(this, 4);
        let f: unsafe extern "system" fn(*mut u8, u32, u32) -> u32 = transmute(vfn(p, 0x2c));
        let r = f(p, 0, 1);
        if r != 0 {
            orig::thiscall1(0x0041_d990, rd(this, 0x24), r);
        }
        r
    }
}

/// 0x004207f0 (thiscall, ret 12): `this->vfunc_1c(a, &RECT{0, 0, vfunc_24(), vfunc_28()}, b, c)`
/// (draws the whole image).
pub unsafe extern "thiscall" fn draw_whole(this: *mut u8, a: u32, b: u32, c: u32) -> u32 {
    unsafe {
        let g28: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(this, 0x28));
        let bottom = g28(this);
        let g24: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(this, 0x24));
        let right = g24(this);
        let r: [i32; 4] = [0, 0, right, bottom];
        let f: unsafe extern "thiscall" fn(*mut u8, u32, *const i32, u32, u32) -> u32 = transmute(vfn(this, 0x1c));
        f(this, a, r.as_ptr(), b, c)
    }
}

/// 0x0041b240 (thiscall): init: clears fields 3c..78, field_4c = a new zeroed 16-byte block,
/// field_58 = 1; returns the block.
pub unsafe extern "thiscall" fn init_41b240(this: *mut u8) -> u32 {
    unsafe {
        for o in [0x3c, 0x40, 0x44] {
            wr(this, o, 0u32);
        }
        let p = orig::cdecl1(0x0043_31a5, 0x10);
        if p != 0 {
            core::ptr::write_bytes(p as *mut u8, 0, 0x10);
        }
        for o in [0x50, 0x54, 0x68, 0x78, 0x74, 0x70, 0x6c] {
            wr(this, o, 0u32);
        }
        wr(this, 0x4c, p);
        wr(this, 0x58, 1u32);
        p
    }
}

// --- batch 10 --------------------------------------------------------------------------

/// 0x0040f3d0 (thiscall): destructor: vtable 0x441c38, cleanup 0x40f420, base 0x41bd90.
pub unsafe extern "thiscall" fn dtor_40f3d0(this: *mut u8) -> u32 { unsafe { dtor_member(this, 0x0044_1c38, 0, 0x0040_f420, 0x0041_bd90) } }
/// 0x00412cd0 (thiscall): destructor: vtable 0x441fd8, cleanup 0x412d20, base 0x41bd90.
pub unsafe extern "thiscall" fn dtor_412cd0(this: *mut u8) -> u32 { unsafe { dtor_member(this, 0x0044_1fd8, 0, 0x0041_2d20, 0x0041_bd90) } }
/// 0x00417150 (thiscall): destructor: vtable 0x4422e8, frees its frames (0x4180f0), base 0x417bd0.
pub unsafe extern "thiscall" fn dtor_417150(this: *mut u8) -> u32 { unsafe { dtor_member(this, 0x0044_22e8, 0, 0x0041_80f0, 0x0041_7bd0) } }
/// 0x00420c10 (thiscall): destructor: vtable 0x442fb0, releases its surface (0x420e60), base 0x421050.
pub unsafe extern "thiscall" fn dtor_420c10(this: *mut u8) -> u32 { unsafe { dtor_member(this, 0x0044_2fb0, 0, 0x0042_0e60, 0x0042_1050) } }
/// 0x00421050 (thiscall): destructor: vtable 0x443138, frees its memory (0x421480), base 0x420ef0.
pub unsafe extern "thiscall" fn dtor_421050(this: *mut u8) -> u32 { unsafe { dtor_member(this, 0x0044_3138, 0, 0x0042_1480, 0x0042_0ef0) } }

/// 0x00416dc0 (thiscall): constructor: CPtrList base with block size 10 (0x4317d3), member
/// at +0x1c (0x41fef0), vtable 0x4422a0, field_20 = this.
pub unsafe extern "thiscall" fn ctor_416dc0(this: *mut u8) -> *mut u8 {
    unsafe {
        orig::thiscall1(0x0043_17d3, this, 10);
        orig::thiscall0(0x0041_fef0, this.add(0x1c));
        wr(this, 0, 0x0044_22a0u32);
        wr(this, 0x20, this as u32);
    }
    this
}

/// 0x0040c600 (thiscall, ret 12): true when any object in the list (0x40b9b0 / 0x40b9d0)
/// accepts `obj->fn_4057e0(a, b, c)`.
pub unsafe extern "thiscall" fn any_4057e0(this: *mut u8, a: u32, b: u32, c: u32) -> u32 {
    unsafe {
        let mut p = list28_first(this);
        while p != 0 {
            if orig::thiscall3(0x0040_57e0, p as *mut u8, a, b, c) != 0 {
                return 1;
            }
            p = list28_next(this);
        }
    }
    0
}

/// Index of sound `id` in this sound bank, or -1: the entry whose id (array field_08, count
/// field_28) is `id` becomes current (field_30, which keeps its old value when none
/// matches); the current index is returned when it is in range.
unsafe fn sound_index(this: *mut u8, id: u32) -> i32 {
    unsafe {
        let n: i32 = rd(this, 0x28);
        let ids: *const u32 = rd(this, 8);
        for i in 0..n.max(0) {
            if *ids.add(i as usize) == id {
                wr(this, 0x30, i);
                break;
            }
        }
        let i: i32 = rd(this, 0x30);
        if i < 0 || i >= n { -1 } else { i }
    }
}
/// The DirectSound buffer (+0x20 of the item) of sound `id` when the bank is loaded
/// (field_38), or null.
unsafe fn sound_buffer(this: *mut u8, id: u32) -> *mut u8 {
    unsafe {
        if rd::<u32>(this, 0x38) == 0 {
            return core::ptr::null_mut();
        }
        let i = sound_index(this, id);
        if i < 0 {
            return core::ptr::null_mut();
        }
        let items: *const *const u8 = rd(this, 0x18);
        rd(*items.add(i as usize), 0x20)
    }
}/// `IDirectSoundBuffer` method `slot` with one argument on sound `id`; 0 when there is none.
unsafe fn sound_call(this: *mut u8, id: u32, slot: usize, a: u32) -> u32 {
    unsafe {
        let b = sound_buffer(this, id);
        if b.is_null() {
            return 0;
        }
        let f: unsafe extern "system" fn(*mut u8, u32) -> u32 = transmute(vfn(b, slot));
        f(b, a)
    }
}
/// 0x00419140 (thiscall, ret 4): IDirectSoundBuffer::Stop on sound `id`.
pub unsafe extern "thiscall" fn sound_stop(this: *mut u8, id: u32) -> u32 {
    unsafe {
        let b = sound_buffer(this, id);
        if b.is_null() {
            return 0;
        }
        let f: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(b, 0x48));
        f(b)
    }
}
/// 0x004191e0 (thiscall, ret 8): IDirectSoundBuffer::SetFrequency(a) on sound `id`.
pub unsafe extern "thiscall" fn sound_set_frequency(this: *mut u8, id: u32, a: u32) -> u32 { unsafe { sound_call(this, id, 0x44, a) } }
/// 0x00419240 (thiscall, ret 8): IDirectSoundBuffer::SetPan(a) on sound `id`.
pub unsafe extern "thiscall" fn sound_set_pan(this: *mut u8, id: u32, a: u32) -> u32 { unsafe { sound_call(this, id, 0x40, a) } }
/// 0x004192a0 (thiscall, ret 8): IDirectSoundBuffer::SetVolume(a) on sound `id`.
pub unsafe extern "thiscall" fn sound_set_volume(this: *mut u8, id: u32, a: u32) -> u32 { unsafe { sound_call(this, id, 0x3c, a) } }
/// 0x00419300 (thiscall, ret 8): IDirectSoundBuffer::SetCurrentPosition(a) on sound `id`.
pub unsafe extern "thiscall" fn sound_set_position(this: *mut u8, id: u32, a: u32) -> u32 { unsafe { sound_call(this, id, 0x34, a) } }
/// 0x00419360 (thiscall, ret 8): IDirectSoundBuffer::GetFrequency(out) on sound `id`.
pub unsafe extern "thiscall" fn sound_get_frequency(this: *mut u8, id: u32, a: u32) -> u32 { unsafe { sound_call(this, id, 0x20, a) } }
/// 0x004193c0 (thiscall, ret 8): IDirectSoundBuffer::GetVolume(out) on sound `id`.
pub unsafe extern "thiscall" fn sound_get_volume(this: *mut u8, id: u32, a: u32) -> u32 { unsafe { sound_call(this, id, 0x18, a) } }
/// 0x00419420 (thiscall, ret 8): IDirectSoundBuffer::GetStatus(out) on sound `id`.
pub unsafe extern "thiscall" fn sound_get_status(this: *mut u8, id: u32, a: u32) -> u32 { unsafe { sound_call(this, id, 0x24, a) } }
/// Moves the sprite at field_04 by `dy` pixels vertically (vfunc_94 / vfunc_98 give its
/// position, 0x417fe0 sets it); returns the new y.
unsafe fn nudge_y(this: *mut u8, dy: i32) -> i32 {
    unsafe {
        let s: *mut u8 = rd(this, 4);
        let gx: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(s, 0x94));
        let x = gx(s);
        let s: *mut u8 = rd(this, 4);
        let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x98));
        let y = gy(s).wrapping_add(dy);
        orig::thiscall2(0x0041_7fe0, rd(this, 4), x, y as u32);
        y
    }
}
/// 0x00411b30 (thiscall): raises this panel one step (state 2, field_38 = 1, sprite up 4 px);
/// below y 434 it switches to state 1 with field_14 = 3.
pub unsafe extern "thiscall" fn slide_up_411b30(this: *mut u8) -> u32 {
    unsafe {
        state2_40c840(this);
        wr(this, 0x38, 1u32);
        let y = nudge_y(this, -4);
        if y < 0x1b2 {
            wr(this, 0x14, 3u32);
            wr(this, 0x2c, 1u32);
        }
    }
    0
}
/// 0x00411b90 (thiscall): in state 1 or 3, lowers this panel one step (state 3, sprite down
/// 4 px); past y 510 it goes to state 0.
pub unsafe extern "thiscall" fn slide_down_411b90(this: *mut u8) -> u32 {
    unsafe {
        let s: u32 = rd(this, 0x2c);
        if s != 1 && s != 3 {
            return 0;
        }
        wr(this, 0x2c, 3u32);
        let y = nudge_y(this, 4);
        if y > 0x1fe {
            wr(this, 0x2c, 0u32);
        }
    }
    0
}

/// 0x00419990 (thiscall, ret 4): sets `rc` to this sprite's rectangle: the size of field_0c's
/// rect placed at (field_14, field_18); empty without one.
pub unsafe extern "thiscall" fn get_rect_419990(this: *const u8, rc: *mut i32) -> i32 {
    unsafe {
        let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        let r: *const i32 = rd(this, 0x0c);
        if r.is_null() {
            return set(rc, 0, 0, 0, 0);
        }
        set(rc, 0, 0, *r.add(2) - *r, *r.add(3) - *r.add(1));
        let off: unsafe extern "system" fn(*mut i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a18));
        off(rc, rd(this, 0x14), rd(this, 0x18))
    }
}

/// 0x0040cd70 (thiscall, ret 12): message handler that also forwards WM_SYSKEYDOWN to the
/// parent window (field_20, or GetParent(hwnd)), then handles the message (0x41aad0).
pub unsafe extern "thiscall" fn fwd_syskey(this: *mut u8, msg: u32, w: u32, l: u32) -> u32 {
    unsafe {
        if msg == 0x104 {
            let mut h: u32 = rd(this, 0x20);
            if h == 0 {
                let gp: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3a4c));
                h = gp(rd(this, 0x1c));
            }
            let from: unsafe extern "system" fn(u32) -> *const u8 = transmute(0x0043_364busize);
            let wnd = from(h);
            let send: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(orig::import(0x0045_3a50));
            send(rd(wnd, 0x1c), 0x104, w, l);
        }
        orig::thiscall3(0x0041_aad0, this, msg, w, l)
    }
}

// --- batch 11 --------------------------------------------------------------------------

/// 0x004015d0 (thiscall): like 0x411b90 (lowers the panel 4 px in state 1 or 3), but leaving
/// the screen also clears field_10.
pub unsafe extern "thiscall" fn slide_down_4015d0(this: *mut u8) -> u32 {
    unsafe {
        let s: u32 = rd(this, 0x2c);
        if s != 1 && s != 3 {
            return 0;
        }
        wr(this, 0x2c, 3u32);
        if nudge_y(this, 4) > 0x1fe {
            wr(this, 0x10, 0u32);
            wr(this, 0x2c, 0u32);
        }
    }
    0
}

/// 0x00404b80 (cdecl, returns by hidden pointer): `*out = a + b` for 2D points (doubles at
/// +0x08 and +0x10; base ctor 0x41e140, vtable 0x441548).
pub unsafe extern "C" fn point_add(out: *mut u8, a: *const u8, b: *const u8) -> *mut u8 {
    unsafe {
        let y = rd::<f64>(a, 0x10) + rd::<f64>(b, 0x10);
        let x = rd::<f64>(b, 8) + rd::<f64>(a, 8);
        orig::thiscall0(0x0041_e140, out);
        wr(out, 0, 0x0044_1548u32);
        wr(out, 8, x);
        wr(out, 0x10, y);
    }
    out
}

/// 0x00404d40 (thiscall): true when this deer's target point (doubles +0xa0, +0xa8) is closer
/// to its position (+0x10, +0x18) than the world's limit (`field_58->+0xc0`).
pub unsafe extern "thiscall" fn near_target(this: *const u8) -> u32 {
    unsafe {
        let dx = rd::<f64>(this, 0xa0) - rd::<f64>(this, 0x10);
        let dy = rd::<f64>(this, 0xa8) - rd::<f64>(this, 0x18);
        let d = (dx * dx + dy * dy).sqrt().abs();
        let w: *const u8 = rd(this, 0x58);
        (d < rd::<f64>(w, 0xc0)) as u32
    }
}
// --- batch 12 --------------------------------------------------------------------------

/// 0x0041d200 (thiscall, ret 4): selects palette/scene `p` (field_340): `p->fn_41ef80(field_2e4)`,
/// passes its colour key (p+0x0c) to the sprite surface at field_2ec (+0x20) and sets it as
/// that surface's source colour key (IDirectDrawSurface::SetColorKey(DDCKEY_SRCBLT)).
pub unsafe extern "thiscall" fn set_scene_41d200(this: *mut u8, p: *mut u8) -> u32 {
    unsafe {
        if p.is_null() {
            return 0;
        }
        wr(this, 0x340, p as u32);
        orig::thiscall1(0x0041_ef80, p, rd(this, 0x2e4));
        let c: *const u8 = rd(this, 0x340);
        let s: *mut u8 = rd(this, 0x2ec);
        let key: u32 = rd(c, 0x0c);
        wr(s, 0x20, key);
        let dd: *mut u8 = rd(s, 8);
        if dd.is_null() {
            return key;
        }
        let ck: [u32; 2] = [key, key];
        let f: unsafe extern "system" fn(*mut u8, u32, *const u32) -> u32 = transmute(vfn(dd, 0x74));
        f(dd, 8, ck.as_ptr())
    }
}

/// 0x00404ab0 (thiscall): normalizes this 2D vector (doubles +0x08, +0x10); a zero-length
/// vector stays zero.
pub unsafe extern "thiscall" fn normalize(this: *mut u8) {
    unsafe {
        let x: f64 = rd(this, 8);
        let y: f64 = rd(this, 0x10);
        let len = (x * x + y * y).sqrt();
        if len == 0.0 || len.is_nan() {
            wr(this, 8, 0.0f64);
            wr(this, 0x10, 0.0f64);
            return;
        }
        wr(this, 8, x / len);
        wr(this, 0x10, y / len);
    }
}

/// 0x0041d510 (thiscall): shuts the scene down: field_380 = 0 (the original spins forever
/// here if field_384 is set), frees the block lists at 0x338 / 0x33c, calls COM slot 0x28 on
/// field_08, then 0x41d970, then COM slot 0x4c on field_08.
pub unsafe extern "thiscall" fn shutdown_41d510(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0x380, 0u32);
        if rd::<u32>(this, 0x384) != 0 {
            loop {
                core::hint::spin_loop();
            }
        }
        if rd::<u32>(this, 0x338) != 0 {
            free_all_338(this);
        }
        if rd::<u32>(this, 0x33c) != 0 {
            free_all_33c(this);
        }
        let p: *mut u8 = rd(this, 8);
        let f: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(p, 0x28));
        f(p);
        orig::thiscall0(0x0041_d970, this);
        let p: *mut u8 = rd(this, 8);
        let g: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(p, 0x4c));
        g(p)
    }
}

/// 0x00406920 (thiscall): pumps one window message if any is waiting; on WM_QUIT clears the
/// run flag (field_28) and keeps the exit code (field_30). Not in the original: only
/// mouse, paint and timer messages, or a change of screen, end the frame's turn. Keys and
/// what Windows posts along with them (0x60 while Shift is held) are handled on the way,
/// at most 16 a frame, so the mouse aims on in every frame.
pub unsafe extern "thiscall" fn pump_message(this: *mut u8) -> u32 {
    unsafe {
        let peek: unsafe extern "system" fn(*mut u32, u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a1c));
        let get: unsafe extern "system" fn(*mut u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a20));
        let tr: unsafe extern "system" fn(*const u32) -> i32 = transmute(orig::import(0x0045_3a24));
        let disp: unsafe extern "system" fn(*const u32) -> i32 = transmute(orig::import(0x0045_3a28));
        let mut r = 0;
        let screen: u32 = rd(this, 0x18);
        for _ in 0..16 {
            let mut msg = [0u32; 7];
            if peek(msg.as_mut_ptr(), 0, 0, 0, 0) == 0 {
                break;
            }
            if get(msg.as_mut_ptr(), 0, 0, 0) == 0 {
                wr(this, 0x28, 0u32);
                wr(this, 0x30, msg[2]);
            }
            tr(msg.as_ptr());
            r = disp(msg.as_ptr()) as u32;
            if matches!(msg[1], 0x0f | 0x12 | 0x113 | 0x200..=0x20e) || rd::<u32>(this, 0x18) != screen {
                break;
            }
        }
        r
    }
}

/// 0x0040c650 (thiscall): the object in the list whose score (0x405a50, a double) is highest
/// and above 0.866 (cos 30 degrees), or null.
pub unsafe extern "thiscall" fn best_facing(this: *mut u8) -> u32 {
    unsafe {
        let mut best = 0.866f64;
        let mut pick = 0u32;
        let score: unsafe extern "thiscall" fn(*mut u8) -> f64 = transmute(0x0040_5a50usize);
        let mut p = list28_first(this);
        while p != 0 {
            let v = score(p as *mut u8);
            if v > best {
                best = v;
                pick = p;
            }
            p = list28_next(this);
        }
        pick
    }
}

/// 0x00416d30 (cdecl): `new` object of class 0x416dc0 (0x28 bytes); null when out of memory.
pub unsafe extern "C" fn new_416dc0() -> *mut u8 {
    unsafe {
        let p = orig::cdecl1(0x0043_31a5, 0x28) as *mut u8;
        if p.is_null() {
            return p;
        }
        ctor_416dc0(p)
    }
}

/// 0x00419640 (thiscall, ret 4): sound bank constructor: base 0x41e140, vtable 0x4424d0,
/// init 0x419500, then 0x419750(a).
pub unsafe extern "thiscall" fn ctor_419640(this: *mut u8, a: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_e140, this);
        wr(this, 0, 0x0044_24d0u32);
        orig::thiscall0(0x0041_9500, this);
        orig::thiscall1(0x0041_9750, this, a);
    }
    this
}

/// 0x00419030 (thiscall, ret 8): when the bank is loaded and enabled (field_38, field_34),
/// plays sound `id` (0x420df0 on its item with `a`); 0 when there is none.
pub unsafe extern "thiscall" fn sound_play(this: *mut u8, id: u32, a: u32) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x38) == 0 || rd::<u32>(this, 0x34) == 0 {
            return 0;
        }
        let i = sound_index(this, id);
        if i < 0 {
            return 0;
        }
        let items: *const *mut u8 = rd(this, 0x18);
        surface_420df0(*items.add(i as usize), a)
    }
}
/// 0x0041a2c0 (thiscall, ret 4): sets this window's rectangle (+0x98) to `*rc`, keeping the
/// old one in *field_10; with a clipper (field_74) updates it (COM slot 0x1c with +0x78, 0);
/// returns field_10 (or 0 without a clipper).
pub unsafe extern "thiscall" fn set_rect_41a2c0(this: *mut u8, rc: *const u32) -> u32 {
    unsafe {
        let copy: unsafe extern "system" fn(u32, *const u8) -> i32 = transmute(orig::import(0x0045_39ec));
        copy(rd(this, 0x10), this.add(0x98));
        for i in 0..4 {
            wr(this, 0x98 + i * 4, *rc.add(i));
        }
        let c: *mut u8 = rd(this, 0x74);
        if c.is_null() {
            return 0;
        }
        let f: unsafe extern "system" fn(*mut u8, *mut u8, u32) -> u32 = transmute(vfn(c, 0x1c));
        f(c, this.add(0x78), 0);
        rd(this, 0x10)
    }
}

/// 0x0041c790 (thiscall): destructor: vtable 0x4427f8, deletes field_04, base 0x420f30.
pub unsafe extern "thiscall" fn dtor_41c790(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_27f8u32);
        let p: *mut u8 = rd(this, 4);
        if !p.is_null() {
            vdelete(p);
        }
        orig::thiscall0(0x0042_0f30, this)
    }
}

// --- batch 13 --------------------------------------------------------------------------

/// 0x00420af0 (thiscall): constructor: base 0x41e140, vtable 0x442f50, fields 14..1c = 0,
/// empty rectangle at +4 (SetRect).
pub unsafe extern "thiscall" fn ctor_420af0(this: *mut u8) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_e140, this);
        wr(this, 0x14, 0u32);
        wr(this, 0x18, 0u32);
        wr(this, 0, 0x0044_2f50u32);
        wr(this, 0x1c, 0u32);
        let set: unsafe extern "system" fn(*mut u8, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        set(this.add(4), 0, 0, 0, 0);
    }
    this
}

/// 0x0041c6e0 (thiscall): runs the stream (COM slot 0x6c on field_08); when that succeeds,
/// notifies field_0c (0x41c910 with this), or field_10 (0x41e3e0: S_OK if it accepts, else
/// E_FAIL), or else rewinds (0x41c540(0, -1)). E_FAIL without a stream.
pub unsafe extern "thiscall" fn run_41c6e0(this: *mut u8) -> u32 {
    unsafe {
        let p: *mut u8 = rd(this, 8);
        if p.is_null() {
            return 0x8000_4005;
        }
        let f: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(p, 0x6c));
        let r = f(p);
        if r != 0 {
            return r;
        }
        let c: *mut u8 = rd(this, 0x0c);
        if !c.is_null() {
            orig::thiscall3(0x0041_c910, c, this as u32, 0, 0);
            return 0;
        }
        let d: *mut u8 = rd(this, 0x10);
        if !d.is_null() {
            return if orig::thiscall1(0x0041_e3e0, d, this as u32) != 0 { 0 } else { 0x8000_4005 };
        }
        orig::thiscall2(0x0041_c540, this, 0, u32::MAX);
    }
    0
}

/// 0x00417b70 (thiscall, ret 24): places this sprite: needs an image `img` and a successful
/// `vfunc_74(e, f)`; then x = a - field_2c, y = b - field_30 (anchored), field_24 = c,
/// field_84 = img; returns 1 (0 on failure).
pub unsafe extern "thiscall" fn place_417b70(this: *mut u8, a: i32, b: i32, c: u32, img: u32, e: u32, f: u32) -> u32 {
    unsafe {
        if img == 0 {
            return 0;
        }
        let g: unsafe extern "thiscall" fn(*mut u8, u32, u32) -> u32 = transmute(vfn(this, 0x74));
        if g(this, e, f) == 0 {
            return 0;
        }
        wr(this, 0x1c, a.wrapping_sub(rd(this, 0x2c)));
        wr(this, 0x84, img);
        wr(this, 0x24, c);
        wr(this, 0x20, b.wrapping_sub(rd(this, 0x30)));
    }
    1
}

/// 0x0041bf70 (thiscall, ret 8): constructor: base 0x41e140, vtable 0x4427c8, reset
/// 0x41bde0, then 0x41c3d0(a, b).
pub unsafe extern "thiscall" fn ctor_41bf70(this: *mut u8, a: u32, b: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_e140, this);
        wr(this, 0, 0x0044_27c8u32);
        orig::thiscall0(0x0041_bde0, this);
        orig::thiscall2(0x0041_c3d0, this, a, b);
    }
    this
}

/// 0x0041ffd0 (thiscall): DIB constructor: base 0x420f50, vtable 0x442ed0, no bits yet
/// (field_0c, field_10), owned (field_14 = 1), field_04 = 1, then 0x420090(16, 16).
pub unsafe extern "thiscall" fn ctor_41ffd0(this: *mut u8) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0042_0f50, this);
        wr(this, 0x0c, 0u32);
        wr(this, 0x10, 0u32);
        wr(this, 0, 0x0044_2ed0u32);
        wr(this, 0x14, 1u32);
        wr(this, 4, 1u32);
        orig::thiscall2(0x0042_0090, this, 0x10, 0x10);
    }
    this
}

/// 0x0040a620 (thiscall): opens the help file: restores the saved state (field_1c =
/// field_18, 0x406b50(15)), resets the two panes, stops the scene (field_80), minimizes the
/// main window (field_6c, ShowWindow 6) and calls WinHelp("deerhunt.hlp", HELP_FINDER).
pub unsafe extern "thiscall" fn open_help(this: *mut u8) -> i32 {
    unsafe {
        wr(this, 0x1c, rd::<u32>(this, 0x18));
        orig::thiscall1(0x0040_6b50, this, 0xf);
        reset_two_407590(this);
        let s: *mut u8 = rd(this, 0x80);
        if !s.is_null() {
            orig::thiscall0(0x0041_d970, s);
        }
        orig::thiscall1(0x0043_5daa, rd(this, 0x6c), 6);
        let w: *const u8 = rd(this, 0x6c);
        let hwnd = if w.is_null() { 0 } else { rd::<u32>(w, 0x1c) };
        let help: unsafe extern "system" fn(u32, *const u8, u32, u32) -> i32 = transmute(orig::import(0x0045_3a2c));
        help(hwnd, 0x0044_b120usize as *const u8, 0xb, 0)
    }
}

/// 0x00420840 (thiscall, ret 16): draws this DIB at (x, y) onto DirectDraw surface `dds`
/// through its GDI DC (0x41c6a0 GetDC, StretchDIBits with `rop`, 0x41c6c0 ReleaseDC).
pub unsafe extern "thiscall" fn draw_dib_dds(this: *const u8, dds: *mut u8, x: i32, y: i32, rop: u32) -> u32 {
    unsafe {
        let mut hdc: u32 = dds as u32;
        let r = com_44(dds, &mut hdc as *mut u32 as u32);
        if r != 0 {
            return r;
        }
        let bmi: *const u8 = rd(this, 0x0c);
        let (w, h): (i32, i32) = (rd(bmi, 4), rd(bmi, 8));
        let f: unsafe extern "system" fn(u32, i32, i32, i32, i32, i32, i32, i32, i32, u32, *const u8, u32, u32) -> i32 =
            transmute(orig::import(0x0045_3644));
        f(hdc, x, y, w, h, 0, 0, w, h, rd(this, 0x10), bmi, 0, rop);
        com_68(dds, hdc)
    }
}

/// 0x00401570 (thiscall): raises this panel one step (state 2, first frame, sprite up 4 px);
/// below y 434 it is fully up: field_14 = 6, field_10 = GetTickCount(), state 1.
pub unsafe extern "thiscall" fn slide_up_401570(this: *mut u8) -> u32 {
    unsafe {
        state2_40c840(this);
        orig::thiscall1(0x0041_8130, rd(this, 4), 0);
        if nudge_y(this, -4) < 0x1b2 {
            wr(this, 0x14, 6u32);
            let tick: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3864));
            wr(this, 0x10, tick());
            wr(this, 0x2c, 1u32);
        }
    }
    0
}

/// Deletes the objects at the given fields and clears them.
unsafe fn delete_fields(this: *mut u8, fields: &[usize]) {
    unsafe {
        for &f in fields {
            let p: *mut u8 = rd(this, f);
            if !p.is_null() {
                vdelete(p);
            }
            wr(this, f, 0u32);
        }
    }
}
/// 0x0040d780 (thiscall): deletes the objects at fields 3c, 54, 50, 58, 5c.
pub unsafe extern "thiscall" fn delete_parts_40d780(this: *mut u8) -> u32 { unsafe { delete_fields(this, &[0x3c, 0x54, 0x50, 0x58, 0x5c]) }; 0 }
/// 0x00412d20 (thiscall): deletes the objects at fields 48, 54, 58, 64, 68.
pub unsafe extern "thiscall" fn delete_parts_412d20(this: *mut u8) -> u32 { unsafe { delete_fields(this, &[0x48, 0x54, 0x58, 0x64, 0x68]) }; 0 }

// --- batch 14 --------------------------------------------------------------------------

/// 0x0041a320 (thiscall): if the saved rectangle (*field_10) is not empty, restores it as this
/// window's rectangle (+0x98); with a clipper (field_74) updates it and empties *field_10.
pub unsafe extern "thiscall" fn restore_rect(this: *mut u8) -> u32 {
    unsafe {
        let empty: unsafe extern "system" fn(u32) -> i32 = transmute(orig::import(0x0045_39e8));
        if empty(rd(this, 0x10)) != 0 {
            return 1;
        }
        let r: *const u32 = rd(this, 0x10);
        for i in 0..4 {
            wr(this, 0x98 + i * 4, *r.add(i));
        }
        let c: *mut u8 = rd(this, 0x74);
        if c.is_null() {
            return 0;
        }
        let f: unsafe extern "system" fn(*mut u8, *mut u8, u32) -> u32 = transmute(vfn(c, 0x1c));
        f(c, this.add(0x78), 0);
        let set: unsafe extern "system" fn(u32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        set(rd(this, 0x10), 0, 0, 0, 0) as u32
    }
}

/// 0x0041ee10 (thiscall): destructor: vtable 0x442ae0, frees field_08 (CRT free), then the
/// 0x443eb4 base cleanup.
pub unsafe extern "thiscall" fn dtor_41ee10(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_2ae0u32);
        let p: u32 = rd(this, 8);
        if p != 0 {
            orig::cdecl1(0x0042_28e0, p);
        }
        dtor_443eb4(this)
    }
}

/// 0x0040a880 (thiscall, ret 16): constructor: base 0x41a410, vtable 0x4416b8, then
/// 0x40a970(a, b, c, d).
pub unsafe extern "thiscall" fn ctor_40a880(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_a410, this);
        wr(this, 0, 0x0044_16b8u32);
        orig::thiscall4(0x0040_a970, this, a, b, c, d);
    }
    this
}

/// 0x0041f320 (thiscall): constructor: base 0x41e140, a zero point member at +8 (base
/// 0x41e140, vtable 0x441560, doubles 0), vtable 0x442c98.
pub unsafe extern "thiscall" fn ctor_41f320(this: *mut u8) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_e140, this);
        let m = this.add(8);
        orig::thiscall0(0x0041_e140, m);
        for o in [8, 0x10, 0x0c, 0x14] {
            wr(m, o, 0u32);
        }
        wr(m, 0, 0x0044_1560u32);
        wr(this, 0, 0x0044_2c98u32);
    }
    this
}

/// 0x00420500 (cdecl): number of palette colours of a DIB header: from its bit count
/// (1 -> 2, 4 -> 16, 8 -> 256, else 0), or biClrUsed when the header is a BITMAPINFOHEADER
/// that sets it.
pub unsafe extern "C" fn dib_colors(bmi: *const u8) -> u32 {
    unsafe {
        let info = rd::<u32>(bmi, 0) != 0xc;
        let bits = if info { rd::<u16>(bmi, 0xe) } else { rd::<u16>(bmi, 0xa) };
        let mut n = match bits {
            1 => 2,
            4 => 0x10,
            8 => 0x100,
            _ => 0,
        };
        if info && rd::<u32>(bmi, 0x20) != 0 {
            n = rd(bmi, 0x20);
        }
        n
    }
}

/// Constructor shape: base 0x41e140, vtable, init, then a setup call with three arguments.
unsafe fn ctor_setup3(this: *mut u8, vt: u32, init: u32, setup: u32, a: u32, b: u32, c: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_e140, this);
        wr(this, 0, vt);
        orig::thiscall0(init, this);
        orig::thiscall3(setup, this, a, b, c);
    }
    this
}
/// 0x00415f10 (thiscall, ret 12): constructor: vtable 0x442288, init 0x415e80, setup 0x415f80(a, b, c).
pub unsafe extern "thiscall" fn ctor_415f10(this: *mut u8, a: u32, b: u32, c: u32) -> *mut u8 { unsafe { ctor_setup3(this, 0x0044_2288, 0x0041_5e80, 0x0041_5f80, a, b, c) } }
/// 0x0041be90 (thiscall, ret 12): constructor: vtable 0x4427c8, reset 0x41bde0, setup 0x41c0a0(a, b, c).
pub unsafe extern "thiscall" fn ctor_41be90(this: *mut u8, a: u32, b: u32, c: u32) -> *mut u8 { unsafe { ctor_setup3(this, 0x0044_27c8, 0x0041_bde0, 0x0041_c0a0, a, b, c) } }
/// 0x0041bf00 (thiscall, ret 12): constructor: vtable 0x4427c8, reset 0x41bde0, setup 0x41c260(a, b, c).
pub unsafe extern "thiscall" fn ctor_41bf00(this: *mut u8, a: u32, b: u32, c: u32) -> *mut u8 { unsafe { ctor_setup3(this, 0x0044_27c8, 0x0041_bde0, 0x0041_c260, a, b, c) } }

/// 0x0041fc00 (thiscall): button destructor: vtable 0x442de0, frees the rect copy at
/// field_3c (operator delete), then 0x433f5a and the CWnd base destructor 0x439f79.
pub unsafe extern "thiscall" fn dtor_41fc00(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_2de0u32);
        let p: u32 = rd(this, 0x3c);
        if p != 0 {
            orig::cdecl1(0x0043_31e1, p);
        }
        orig::thiscall0(0x0043_3f5a, this);
        orig::thiscall0(0x0043_9f79, this)
    }
}

/// 0x00401c80 (thiscall): removes the sprite at field_a0 from the scene: gets its rectangle
/// (vfunc_30), marks it dirty on the screen (field_40->field_118, 0x419920) and in the
/// redraw list (field_40 + 0xc8, vfunc_14(0, 4, &rect, 0)), then drops it from the sprite
/// list (field_40 + 0xd4, 0x416fa0).
pub unsafe extern "thiscall" fn remove_sprite_401c80(this: *mut u8) -> u32 {
    unsafe {
        let mut r = [0i32; 4];
        let s: *mut u8 = rd(this, 0xa0);
        let g: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(s, 0x30));
        g(s, r.as_mut_ptr());
        let w: *mut u8 = rd(this, 0x40);
        orig::thiscall2(0x0041_9920, rd(w, 0x118), r.as_mut_ptr() as u32, 0);
        let w: *mut u8 = rd(this, 0x40);
        let l = w.add(0xc8);
        let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut i32, u32) -> u32 = transmute(vfn(l, 0x14));
        f(l, 0, 4, r.as_mut_ptr(), 0);
        let w: *mut u8 = rd(this, 0x40);
        orig::thiscall1(0x0041_6fa0, w.add(0xd4), rd(this, 0xa0))
    }
}

// --- batch 15 --------------------------------------------------------------------------

/// 0x00410640 (thiscall): closes this panel: hides it, clears field_3c, deletes its parts at
/// fields 5c, 54, 60, 58, then 0x413b60; returns 1.
pub unsafe extern "thiscall" fn close_410640(this: *mut u8) -> u32 {
    unsafe {
        orig::thiscall1(0x0043_5daa, this, 0);
        wr(this, 0x3c, 0u32);
        delete_fields(this, &[0x5c, 0x54, 0x60, 0x58]);
        orig::thiscall0(0x0041_3b60, this);
    }
    1
}

/// 0x00410a70 (thiscall): lowers this panel 4 px in state 1 or 3; once off screen (y > 510)
/// goes to state 0 and deletes the object at field_0c.
pub unsafe extern "thiscall" fn slide_down_410a70(this: *mut u8) -> u32 {
    unsafe {
        let s: u32 = rd(this, 0x2c);
        if s != 1 && s != 3 {
            return 0;
        }
        wr(this, 0x2c, 3u32);
        if nudge_y(this, 4) > 0x1fe {
            wr(this, 0x2c, 0u32);
            delete_fields(this, &[0x0c]);
        }
    }
    0
}

/// 0x0041a410 (thiscall): window constructor: base 0x41bd50, a CPtrList member at +0x54
/// (block size 10, vtable 0x4425d0), vtable 0x442500, then clears its fields (0x41a3e0).
pub unsafe extern "thiscall" fn ctor_41a410(this: *mut u8) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_bd50, this);
        orig::thiscall1(0x0043_17d3, this.add(0x54), 10);
        wr(this, 0x54, 0x0044_25d0u32);
        wr(this, 0, 0x0044_2500u32);
        clear_41a3e0(this);
    }
    this
}

/// 0x0041e970 (thiscall): timer constructor: base 0x41e140, vtable 0x442a50, field_04 = 30,
/// field_0c = 33, field_10 = timeGetTime(), others 0.
pub unsafe extern "thiscall" fn ctor_41e970(this: *mut u8) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_e140, this);
        wr(this, 0, 0x0044_2a50u32);
        wr(this, 4, 0x1eu32);
        wr(this, 8, 0u32);
        wr(this, 0x1c, 0u32);
        wr(this, 0x0c, 0x21u32);
        let t: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3ab0));
        wr(this, 0x10, t());
        wr(this, 0x20, 0u32);
    }
    this
}

/// 0x00418200 (thiscall, ret 4): makes the frame with id `id` (+0x14) current: field_78 =
/// its index, field_74 = it, size from it; 1 when found (or already current), 0 otherwise or
/// when there are no frames (field_64).
pub unsafe extern "thiscall" fn select_frame(this: *mut u8, id: u32) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x64) == 0 {
            return 0;
        }
        let cur: *const u8 = rd(this, 0x74);
        if !cur.is_null() && rd::<u32>(cur, 0x14) == id {
            return 1;
        }
        let mut node: *const u32 = rd(this, 0x5c);
        let mut i = 0u32;
        while !node.is_null() {
            let f = *node.add(2) as *const u8;
            node = *node as *const u32;
            if rd::<u32>(f, 0x14) == id {
                wr(this, 0x78, i);
                wr(this, 0x74, f as u32);
                wr(this, 0x2c, rd::<u32>(f, 0x18));
                wr(this, 0x30, rd::<u32>(f, 0x1c));
                return 1;
            }
            i += 1;
        }
    }
    0
}

/// 0x0041e1f0 (thiscall): destructor: vtable 0x4429c0, frees field_50 (CRT), deletes the
/// objects in the list at +0x34 and destroys that list (0x431832), root vtable 0x443334.
pub unsafe extern "thiscall" fn dtor_41e1f0(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_29c0u32);
        let p: u32 = rd(this, 0x50);
        if p != 0 {
            orig::cdecl1(0x0042_28e0, p);
        }
        delete_all_34(this);
        orig::thiscall0(0x0043_1832, this.add(0x34));
        wr(this, 0, 0x0044_3334u32);
    }
    this as u32
}

/// Constructor shape: window base 0x41bd50, vtable, list init 0x4024e0, then setup(a, b, c, d).
unsafe fn ctor_wnd4(this: *mut u8, vt: u32, setup: u32, a: u32, b: u32, c: u32, d: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_bd50, this);
        wr(this, 0, vt);
        alloc_48(this);
        orig::thiscall4(setup, this, a, b, c, d);
    }
    this
}
/// 0x00402540 (thiscall, ret 16): constructor: vtable 0x441258, setup 0x4025b0(a, b, c, d).
pub unsafe extern "thiscall" fn ctor_402540(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> *mut u8 { unsafe { ctor_wnd4(this, 0x0044_1258, 0x0040_25b0, a, b, c, d) } }
/// 0x00415b40 (thiscall, ret 16): constructor: vtable 0x442198, setup 0x415bb0(a, b, c, d).
pub unsafe extern "thiscall" fn ctor_415b40(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> *mut u8 { unsafe { ctor_wnd4(this, 0x0044_2198, 0x0041_5bb0, a, b, c, d) } }

/// A new zeroed 16-byte block (operator new 0x4331a5), or 0.
unsafe fn new_block16() -> u32 {
    unsafe {
        let p = orig::cdecl1(0x0043_31a5, 0x10);
        if p != 0 {
            core::ptr::write_bytes(p as *mut u8, 0, 0x10);
        }
        p
    }
}
/// 0x00415e80 (thiscall): init: two new zeroed 16-byte blocks at field_0c / field_10, a
/// double 2.0 at +0x18 and 0.25 at +0x20, others 0; returns the second block.
pub unsafe extern "thiscall" fn init_415e80(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 4, 0u32);
        wr(this, 8, 0u32);
        let a = new_block16();
        wr(this, 0x0c, a);
        let b = new_block16();
        wr(this, 0x14, 0u32);
        wr(this, 0x18, 0u32);
        wr(this, 0x20, 0u32);
        wr(this, 0x10, b);
        wr(this, 0x1c, 0x4000_0000u32);
        wr(this, 0x24, 0x3fd0_0000u32);
        b
    }
}

// --- batch 16 --------------------------------------------------------------------------

/// 0x00419920 (thiscall, ret 8): marks rectangle `rc` dirty on this screen (0x4197d0) when it
/// has a surface (field_04, field_08). With `screen` set, `rc` is in screen coordinates and
/// is first moved by -origin (field_0c) and left there; otherwise it is used as is and moved
/// back by +origin afterwards.
pub unsafe extern "thiscall" fn mark_dirty(this: *mut u8, rc: *mut i32, screen: u32) -> u32 {
    unsafe {
        if rd::<u32>(this, 4) == 0 || rd::<u32>(this, 8) == 0 || rc.is_null() {
            return 0;
        }
        let off: unsafe extern "system" fn(*mut i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a18));
        let o: *const i32 = rd(this, 0x0c);
        if screen != 0 {
            off(rc, -*o, -*o.add(1));
            return orig::thiscall2(0x0041_97d0, this, rc as u32, 1);
        }
        orig::thiscall2(0x0041_97d0, this, rc as u32, 0);
        let o: *const i32 = rd(this, 0x0c);
        off(rc, *o, *o.add(1)) as u32
    }
}

/// 0x0041c4d0 (thiscall): reads this surface's description (IDirectDrawSurface::
/// GetSurfaceDesc): width, height and pitch into fields 14, 18, 1c, and adds its size to the
/// video memory total (global 0x44f70c). On failure reports the error (field_24, 0x41d990)
/// and returns it.
pub unsafe extern "thiscall" fn read_surface_desc(this: *mut u8) -> u32 {
    unsafe {
        let mut d = [0u32; 0x1b];
        d[0] = 0x6c;
        let s: *mut u8 = rd(this, 8);
        let f: unsafe extern "system" fn(*mut u8, *mut u32) -> u32 = transmute(vfn(s, 0x58));
        let r = f(s, d.as_mut_ptr());
        if r != 0 {
            let e: *mut u8 = rd(this, 0x24);
            if !e.is_null() {
                orig::thiscall1(0x0041_d990, e, r);
            }
            return r;
        }
        wr(this, 0x14, d[3]);
        wr(this, 0x18, d[2]);
        wr(this, 0x1c, d[4]);
        let g = 0x0044_f70cusize as *mut u32;
        *g = (*g).wrapping_add(d[2].wrapping_mul(d[4]));
    }
    0
}

/// 0x0041fb90 (thiscall, ret 16): button constructor: CButton base 0x4332fa, vtable 0x442de0,
/// init 0x41fb60, then creates it (0x41fc70 with a, b, c, d).
pub unsafe extern "thiscall" fn ctor_41fb90(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0043_32fa, this);
        wr(this, 0, 0x0044_2de0u32);
        orig::thiscall0(0x0041_fb60, this);
        create_41fc70(this, a, b, c as *const u8, d);
    }
    this
}

/// 0x0040ac70 (thiscall): destructor: vtable 0x4417c0, deletes field_90, destroys the member
/// at +0x70 (0x41e110), base 0x41f220.
pub unsafe extern "thiscall" fn dtor_40ac70(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_17c0u32);
        let p: *mut u8 = rd(this, 0x90);
        if !p.is_null() {
            vdelete(p);
        }
        orig::thiscall0(0x0041_e110, this.add(0x70));
        orig::thiscall0(0x0041_f220, this)
    }
}

/// 0x00420c60 (thiscall, ret 16): surface constructor: base 0x421010, vtable 0x442fb0,
/// field_1c = a, field_24 = b, field_28 = c, field_2c = d, field_20 = 0, then creates it
/// (0x420cd0).
pub unsafe extern "thiscall" fn ctor_420c60(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0042_1010, this);
        wr(this, 0x1c, a);
        wr(this, 0x20, 0u32);
        wr(this, 0x2c, d);
        wr(this, 0, 0x0044_2fb0u32);
        wr(this, 0x24, b);
        wr(this, 0x28, c);
        orig::thiscall0(0x0042_0cd0, this);
    }
    this
}

/// Not in the original: the mod's voice lines (dh-ddraw's voice.rs). `fn(id, size: *mut u32)
/// -> *const u8`: a WAV file to use for sound `id` instead of the resource, or null.
pub static VOICE_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
/// Sound ids the original doesn't have, for the guide's lines about does. They are in the
/// sound bank only when VOICE_HOOK has a file for them.
pub const DOE_LINE: u32 = 0x200;
pub const DOE_LINES: u32 = 9;
/// The guide's breath in and out for holding the breath, in the bank on the same terms.
pub const BREATH_IN: u32 = 0x210;
pub const BREATH_OUT: u32 = 0x211;
/// The game object, whose field_128 is the sound bank, from when its sounds are loaded.
static SOUNDS_OF: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
/// Plays one of the mod's sounds from its start and stops sound `other`, on any screen
/// (GAME is set only in the hunt, not at the target range).
pub fn play_extra(id: u32, other: u32) {
    let g = SOUNDS_OF.load(core::sync::atomic::Ordering::Relaxed) as *mut u8;
    if g.is_null() {
        return;
    }
    unsafe {
        let bank: *mut u8 = rd(g, 0x128);
        if !bank.is_null() {
            sound_stop(bank, other);
            child128_407df0(g, id);
        }
    }
}
/// Every sound id the original doesn't have.
pub fn extra_sounds() -> impl Iterator<Item = u32> {
    (DOE_LINE..DOE_LINE + DOE_LINES).chain([BREATH_IN, BREATH_OUT])
}
/// `fn(deer) -> u32`: the sound for a click on this deer in the binoculars, 0 for the
/// original's choice by points.
pub static DOE_LINE_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
unsafe fn voice_file(id: u32) -> Option<(*const u8, u32)> {
    let hook = VOICE_HOOK.load(core::sync::atomic::Ordering::Relaxed);
    if hook == 0 {
        return None;
    }
    let f: unsafe fn(u32, *mut u32) -> *const u8 = unsafe { transmute(hook) };
    let mut size = 0;
    let p = unsafe { f(id, &mut size) };
    (!p.is_null()).then_some((p, size))
}

/// 0x004210a0 (thiscall, ret 8): loads WAVE resource `id` from module `module`: frees the old
/// data, marks it borrowed (field_18 = 1), then field_10 = the locked resource and field_14 =
/// its size; true when found.
pub unsafe extern "thiscall" fn load_wave_resource(this: *mut u8, id: u32, module: u32) -> u32 {
    unsafe {
        free_global_421480(this);
        wr(this, 0x18, 1u32);
        if let Some((data, size)) = voice_file(id) {
            wr(this, 0x10, data as u32);
            wr(this, 0x14, size);
            return 1;
        }
        let find: unsafe extern "system" fn(u32, u32, *const u8) -> u32 = transmute(orig::import(0x0045_3878));
        let h = find(module, id & 0xffff, 0x0044_b78cusize as *const u8);
        if h == 0 {
            return 0;
        }
        let load: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3874));
        let r = load(module, h);
        if r != 0 {
            let lock: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3860));
            wr(this, 0x10, lock(r));
            let size: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3730));
            wr(this, 0x14, size(module, h));
        }
        (rd::<u32>(this, 0x10) != 0) as u32
    }
}

/// Point assignment returning a copy: `*this = *src` (doubles at +8, +0x10), then `*out` = a
/// new point (base 0x41e140, vtable `vt`) equal to it.
unsafe fn point_assign(this: *mut u8, out: *mut u8, src: *const u8, vt: u32) -> *mut u8 {
    unsafe {
        let x: u64 = rd(src, 8);
        let y: u64 = rd(src, 0x10);
        wr(this, 8, x);
        wr(this, 0x10, y);
        orig::thiscall0(0x0041_e140, out);
        wr(out, 8, x);
        wr(out, 0x10, y);
        wr(out, 0, vt);
    }
    out
}
/// 0x00403610 (thiscall, ret 8): `*out = (*this = *src)` for points of vtable 0x441560.
pub unsafe extern "thiscall" fn point_assign_441560(this: *mut u8, out: *mut u8, src: *const u8) -> *mut u8 { unsafe { point_assign(this, out, src, 0x0044_1560) } }
/// 0x00404b10 (thiscall, ret 8): `*out = (*this = *src)` for vectors of vtable 0x441548.
pub unsafe extern "thiscall" fn point_assign_441548(this: *mut u8, out: *mut u8, src: *const u8) -> *mut u8 { unsafe { point_assign(this, out, src, 0x0044_1548) } }

/// 0x0041bcd0 (thiscall, ret 8): moves the window at field_44 by (dx, dy) (its vfunc_30 gives
/// its rectangle, vfunc_70 sets the top-left corner) when moving is allowed (field_58); 0 without a window.
pub unsafe extern "thiscall" fn move_by(this: *mut u8, dx: i32, dy: i32) -> u32 {
    unsafe {
        let w: *mut u8 = rd(this, 0x44);
        if w.is_null() {
            return 0;
        }
        if rd::<u32>(this, 0x58) == 0 {
            return 1;
        }
        // vfunc_30 fills a whole RECT (16 bytes), not just a point.
        let mut pt: [i32; 4] = [dx, dy, 0, 0];
        let g: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(w, 0x30));
        g(w, pt.as_mut_ptr());
        let w: *mut u8 = rd(this, 0x44);
        let s: unsafe extern "thiscall" fn(*mut u8, i32, i32) -> u32 = transmute(vfn(w, 0x70));
        s(w, pt[0].wrapping_add(dx), pt[1].wrapping_add(dy))
    }
}

// --- batch 17 --------------------------------------------------------------------------

/// 0x004195d0 (thiscall): sound bank destructor: vtable 0x4424d0, frees the id and item
/// arrays (fields 0c, 10, operator delete), base 0x420f30.
pub unsafe extern "thiscall" fn dtor_4195d0(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_24d0u32);
        for f in [0x0c, 0x10] {
            let p: u32 = rd(this, f);
            if p != 0 {
                orig::cdecl1(0x0043_31e1, p);
            }
        }
        orig::thiscall0(0x0042_0f30, this)
    }
}

/// 0x004142a0 (thiscall): destructor: vtable 0x4420b8, frees its parts (0x4147d0), deletes
/// fields 50 and 4c, base 0x41bd90.
pub unsafe extern "thiscall" fn dtor_4142a0(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_20b8u32);
        free_parts_4147d0(this);
        for f in [0x50, 0x4c] {
            let p: *mut u8 = rd(this, f);
            if !p.is_null() {
                vdelete(p);
            }
        }
        orig::thiscall0(0x0041_bd90, this)
    }
}

/// 0x00417050 (thiscall): sprite init: clears position, size and state fields, 0x418bc0(1),
/// scale (double +0xf8) = 1.0.
pub unsafe extern "thiscall" fn init_sprite_417050(this: *mut u8) -> u32 {
    unsafe {
        for o in [0x1c, 0x20, 0x24] {
            wr(this, o, 0u32);
        }
        wr(this, 0x28, 0u8);
        for o in [0x18, 0x2c, 0x30] {
            wr(this, o, 0u32);
        }
        let r = orig::thiscall1(0x0041_8bc0, this, 1);
        for o in [0xf8, 0x4c, 0x88, 0x84, 0x8c, 0x90, 0xd4, 0xd8, 0xe0, 0xdc, 0x74] {
            wr(this, o, 0u32);
        }
        wr(this, 0xfc, 0x3ff0_0000u32);
        r
    }
}

/// 0x0040a900 (thiscall): destructor: vtable 0x4416b8, deletes fields 8c and 90, base 0x41a4a0.
pub unsafe extern "thiscall" fn dtor_40a900(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_16b8u32);
        for f in [0x8c, 0x90] {
            let p: *mut u8 = rd(this, f);
            if !p.is_null() {
                vdelete(p);
            }
        }
        orig::thiscall0(0x0041_a4a0, this)
    }
}

/// 0x00418d50 (thiscall): destructor: vtable 0x442488, releases its COM object (0x4194d0),
/// frees field_08, destroys the array at +0x14 (0x431a1b), base 0x420bd0.
pub unsafe extern "thiscall" fn dtor_418d50(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_2488u32);
        release_4(this);
        let p: u32 = rd(this, 8);
        if p != 0 {
            orig::cdecl1(0x0043_31e1, p);
        }
        orig::thiscall0(0x0043_1a1b, this.add(0x14));
        orig::thiscall0(0x0042_0bd0, this)
    }
}

/// 0x0041c540 (thiscall, ret 8): fills `rect` (or the whole surface when null) of the surface
/// at field_08 with `color` (-1: the default colour field_20) using
/// Blt(DDBLT_COLORFILL | DDBLT_WAIT); reports a failure to field_24 (0x41d990).
pub unsafe extern "thiscall" fn fill_rect(this: *mut u8, rect: u32, color: i32) -> u32 {
    unsafe {
        let mut fx = [0u32; 0x19];
        fx[0] = 0x64;
        fx[0x14] = if color == -1 { rd(this, 0x20) } else { color as u32 };
        let s: *mut u8 = rd(this, 8);
        let blt: unsafe extern "system" fn(*mut u8, u32, u32, u32, u32, *mut u32) -> u32 = transmute(vfn(s, 0x14));
        let r = blt(s, rect, 0, 0, 0x0100_0400, fx.as_mut_ptr());
        if r != 0 {
            orig::thiscall1(0x0041_d990, rd(this, 0x24), r);
        }
        r
    }
}

/// 0x0041d0e0 (thiscall): drains the queue (CPtrList at field_33c) while running (field_380):
/// each block goes to 0x41d260 and is freed; then swaps the queues at 0x338 / 0x33c.
/// field_384 is set while it works.
pub unsafe extern "thiscall" fn drain_queue(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0x384, 1u32);
        while rd::<u32>(this, 0x380) != 0 {
            let l: *mut u8 = rd(this, 0x33c);
            if rd::<u32>(l, 0x0c) == 0 {
                break;
            }
            let p = orig::thiscall0(0x0043_1d8e, l);
            orig::thiscall1(0x0041_d260, this, p);
            orig::cdecl1(0x0043_31e1, p);
        }
        let a: u32 = rd(this, 0x338);
        let b: u32 = rd(this, 0x33c);
        wr(this, 0x384, 0u32);
        wr(this, 0x338, b);
        wr(this, 0x33c, a);
        a
    }
}

/// 0x00404a40 (thiscall, ret 8): sets this vector's length to `len` (normalize, then scale;
/// a zero vector stays zero).
pub unsafe extern "thiscall" fn set_length(this: *mut u8, len: f64) {
    unsafe {
        normalize(this);
        let x: f64 = rd(this, 8);
        let y: f64 = rd(this, 0x10);
        wr(this, 8, len * x);
        wr(this, 0x10, len * y);
    }
}

/// 0x00418cc0 (thiscall): sound bank base constructor: base 0x420b90, a CDWordArray member at
/// +0x14 (0x4319e8, vtable 0x4424a0), vtable 0x442488, fields 34 and 38 = 1, others 0.
pub unsafe extern "thiscall" fn ctor_418cc0(this: *mut u8) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0042_0b90, this);
        orig::thiscall0(0x0043_19e8, this.add(0x14));
        wr(this, 0x14, 0x0044_24a0u32);
        wr(this, 0x34, 1u32);
        wr(this, 0x38, 1u32);
        wr(this, 0, 0x0044_2488u32);
        for o in [4, 0x2c, 0x0c, 8, 0x28] {
            wr(this, o, 0u32);
        }
    }
    this
}

// --- batch 18 --------------------------------------------------------------------------

/// CRT `rand()` of the game (0x422780), so random sequences stay the game's own.
unsafe fn crt_rand() -> i32 {
    unsafe {
        let f: unsafe extern "C" fn() -> i32 = transmute(0x0042_2780usize);
        f()
    }
}

/// 0x00404520 (thiscall): puts this deer at a random spot: y (double +0x18) from the first
/// `rand() % 8000 + 1000`, x (+0x10) from the second; copies it to the target point
/// (+0xa0, +0xa8) and sets the state field_78 = 2.
pub unsafe extern "thiscall" fn random_spot(this: *mut u8) -> u32 {
    unsafe {
        let y = (crt_rand() % 8000 + 1000) as f64;
        let x = (crt_rand() % 8000 + 1000) as f64;
        wr(this, 0x18, y);
        wr(this, 0x10, x);
        wr(this, 0xa0, x);
        wr(this, 0xa8, y);
        wr(this, 0x78, 2u32);
    }
    2
}

/// 0x00417ee0 (thiscall, ret 4): this sprite's screen rectangle: top-left (field_1c, field_20)
/// and the size of the current frame's rectangle (field_74 + 4); untouched without a frame.
pub unsafe extern "thiscall" fn sprite_rect(this: *const u8, rc: *mut i32) {
    unsafe {
        let f: *const u8 = rd(this, 0x74);
        if f.is_null() || rc.is_null() {
            return;
        }
        let x: i32 = rd(this, 0x1c);
        let y: i32 = rd(this, 0x20);
        let r = f.add(4) as *const i32;
        *rc = x;
        *rc.add(1) = y;
        *rc.add(2) = (*r.add(2) - *r).wrapping_add(x);
        *rc.add(3) = (*r.add(3) - *r.add(1)).wrapping_add(y);
    }
}

/// 0x0040b530 (thiscall): fires the weapon object at field_90 (vfunc_24) and adds its noise
/// to field_b0 by weapon type (field_98->+0x1a8): 7 -> 200, 21 -> 1000, 22 -> 750. 0 when
/// there is no weapon.
pub unsafe extern "thiscall" fn fire_noise(this: *mut u8) -> u32 {
    unsafe {
        let w: *mut u8 = rd(this, 0x90);
        if w.is_null() {
            return 0;
        }
        let f: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(w, 0x24));
        f(w);
        let h: *const u8 = rd(this, 0x98);
        let add = match rd::<i32>(h, 0x1a8) {
            7 => 200,
            21 => 1000,
            22 => 750,
            _ => 0,
        };
        wr(this, 0xb0, rd::<i32>(this, 0xb0).wrapping_add(add));
    }
    1
}

/// 0x00416120 (thiscall): destructor: vtable 0x442288, frees the blocks at fields 0c and 10,
/// deletes field_14, base 0x420f30.
pub unsafe extern "thiscall" fn dtor_416120(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_2288u32);
        orig::cdecl1(0x0043_31e1, rd(this, 0x0c));
        orig::cdecl1(0x0043_31e1, rd(this, 0x10));
        let p: *mut u8 = rd(this, 0x14);
        if !p.is_null() {
            vdelete(p);
        }
        orig::thiscall0(0x0042_0f30, this)
    }
}

/// 0x004170e0 (thiscall, ret 24): sprite constructor: base 0x4179f0, vtable 0x4422e8, init
/// 0x417050, then places it (0x417b70 with the six arguments).
pub unsafe extern "thiscall" fn ctor_4170e0(this: *mut u8, a: i32, b: i32, c: u32, d: u32, e: u32, f: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_79f0, this);
        wr(this, 0, 0x0044_22e8u32);
        init_sprite_417050(this);
        place_417b70(this, a, b, c, d, e, f);
    }
    this
}

/// 0x004196a0 (thiscall, ret 24): sound bank constructor: base 0x41e140, vtable 0x4424d0,
/// init 0x419500, then 0x419710 with the six arguments.
pub unsafe extern "thiscall" fn ctor_4196a0(this: *mut u8, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_e140, this);
        wr(this, 0, 0x0044_24d0u32);
        orig::thiscall0(0x0041_9500, this);
        setup_419710(this, a, b, c, d, e, f);
    }
    this
}

/// 0x0041e160 (thiscall): constructor: a CPtrList member at +0x34 (block size 10, vtable
/// 0x4429d8), vtable 0x4429c0, fields 04..30 and 50 = 0, field_18 = 1.
pub unsafe extern "thiscall" fn ctor_41e160(this: *mut u8) -> *mut u8 {
    unsafe {
        wr(this, 0, 0x0044_3334u32);
        orig::thiscall1(0x0043_17d3, this.add(0x34), 10);
        wr(this, 0x34, 0x0044_29d8u32);
        wr(this, 0, 0x0044_29c0u32);
        core::ptr::write_bytes(this.add(4), 0, 0x30);
        wr(this, 0x50, 0u32);
        wr(this, 0x18, 1u32);
    }
    this
}

/// 0x0041e630 (thiscall, ret 12): copies `count` colours from the BGRx table at field_50
/// (starting `start` bytes in) to `dst` as PALETTEENTRY (red, green, blue, flags 0).
pub unsafe extern "thiscall" fn palette_entries(this: *const u8, start: i32, count: i32, dst: *mut u8) {
    unsafe {
        let base: *const u8 = rd(this, 0x50);
        if dst.is_null() || start < 0 || count < 1 || base.is_null() {
            return;
        }
        let src = base.add(start as usize);
        for i in 0..count as usize {
            let s = src.add(i * 4);
            let d = dst.add(i * 4);
            *d = *s.add(2);
            *d.add(1) = *s.add(1);
            *d.add(2) = *s;
            *d.add(3) = 0;
        }
    }
}

// --- batch 19 --------------------------------------------------------------------------

/// The longest wait (ms) the game makes up for; after a longer one it goes on from now.
const MAX_LAG: u32 = 250;

/// When the game's next step is due (timeGetTime).
static NEXT_STEP: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

/// For the debug statistics: the most a step was late (ms), and how often lost time was given up.
pub static MOST_LATE: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
pub static GIVEN_UP: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

/// A step of the hunt or the range was made and is not on the screen yet.
static STEPPED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// The steps of the hunt and the range so far, for the mod's statistics.
pub static STEPS: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

/// For the mod's flip: true when this picture belongs to a step of the hunt or the range
/// and the next step is already due, so showing it would only make the game later.
pub fn step_is_late() -> bool {
    if !STEPPED.swap(false, core::sync::atomic::Ordering::Relaxed) {
        return false;
    }
    let t: unsafe extern "system" fn() -> u32 = unsafe { transmute(orig::import(0x0045_3ab0)) };
    unsafe { t() }.wrapping_sub(NEXT_STEP.load(core::sync::atomic::Ordering::Relaxed)) as i32 >= 0
}

/// 0x0041ea20 (thiscall): frame timer tick: stamps now (timeGetTime) in field_18; before the
/// next due time (field_10) it only clears the "due" flag (field_20). Otherwise: field_14 =
/// lateness, next due = now + period (field_0c) minus the lateness (or now when later than a
/// whole period), field_08 = frames per second from the time since the last tick (field_1c),
/// and the flag is set.
///
/// Mod: a frame that took longer than a period is made up for by the next ones, up to
/// `MAX_LAG`. Sway, deer and everything else move a step a frame, so in the original they
/// go slower wherever drawing takes longer.
pub unsafe extern "thiscall" fn timer_tick(this: *mut u8) -> u32 {
    unsafe {
        let t: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3ab0));
        let now = t();
        wr(this, 0x18, now);
        let due: u32 = rd(this, 0x10);
        if now < due {
            wr(this, 0x20, 0u32);
            return 0;
        }
        let since = now.wrapping_sub(rd(this, 0x1c));
        let late = now.wrapping_sub(due);
        wr(this, 0x14, late);
        let period: u32 = rd(this, 0x0c);
        MOST_LATE.fetch_max(late, core::sync::atomic::Ordering::Relaxed);
        if late > MAX_LAG {
            GIVEN_UP.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        }
        let next = if late > MAX_LAG { now } else { due.wrapping_add(period) };
        wr(this, 0x10, next);
        NEXT_STEP.store(next, core::sync::atomic::Ordering::Relaxed);
        wr(this, 0x1c, now);
        wr(this, 0x20, 1u32);
        let fps = if since == 0 { 0 } else { 1000 / since as i32 };
        wr(this, 8, fps);
        fps as u32
    }
}

/// 0x004140b0 (thiscall): opens this panel: resets the hunter's state (field_40->field_08:
/// 0x40b3a0, then its current item from 0x40b640 gets fields 88 = -1 and 08, 8c, 90, 94 = 0),
/// field_6c = 0; if 0x412ee0 succeeds shows it (field_3c = 1, show, 0x413ac0, 0x435e13).
pub unsafe extern "thiscall" fn open_4140b0(this: *mut u8) -> u32 {
    unsafe {
        let w: *const u8 = rd(this, 0x40);
        orig::thiscall0(0x0040_b3a0, rd(w, 8));
        let w: *const u8 = rd(this, 0x40);
        let p = orig::thiscall0(0x0040_b640, rd(w, 8)) as *mut u8;
        wr(p, 0x8c, 0u32);
        wr(p, 0x94, 0u32);
        wr(p, 0x90, 0u32);
        wr(p, 0x88, -1i32);
        wr(p, 8, 0u32);
        wr(this, 0x6c, 0u32);
        if orig::thiscall0(0x0041_2ee0, this) == 0 {
            return 0;
        }
        wr(this, 0x3c, 1u32);
        orig::thiscall1(0x0043_5daa, this, 1);
        orig::thiscall0(0x0041_3ac0, this);
        orig::thiscall0(0x0043_5e13, this);
    }
    1
}

/// 0x0041c600 (thiscall, ret 4): locks the whole surface (field_08, size fields 14 x 18) with
/// DDLOCK_WAIT into `desc`, keeping the pixel pointer in field_2c. E_FAIL without a surface,
/// E_INVALIDARG without `desc`.
pub unsafe extern "thiscall" fn lock_surface(this: *mut u8, desc: *mut u32) -> u32 {
    unsafe {
        let s: *mut u8 = rd(this, 8);
        if s.is_null() {
            return 0x8000_4005;
        }
        if desc.is_null() {
            return 0x8007_0057;
        }
        let mut r = [0i32; 4];
        let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        set(r.as_mut_ptr(), 0, 0, rd(this, 0x14), rd(this, 0x18));
        *desc = 0x6c;
        let s: *mut u8 = rd(this, 8);
        let lock: unsafe extern "system" fn(*mut u8, *mut i32, *mut u32, u32, u32) -> u32 = transmute(vfn(s, 0x64));
        let res = lock(s, r.as_mut_ptr(), desc, 1, 0);
        if res == 0 {
            wr(this, 0x2c, *desc.add(9));
        }
        res
    }
}

/// 0x004112c0 (thiscall): destructor: vtable 0x441db8, deletes fields 1c and 18, destroys the
/// member at +0x30 (0x41e110), base 0x41f300.
pub unsafe extern "thiscall" fn dtor_4112c0(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_1db8u32);
        for f in [0x1c, 0x18] {
            let p: *mut u8 = rd(this, f);
            if !p.is_null() {
                vdelete(p);
            }
        }
        orig::thiscall0(0x0041_e110, this.add(0x30));
        orig::thiscall0(0x0041_f300, this)
    }
}

/// 0x00416fa0 (thiscall, ret 4): removes `sprite` from this sprite list; if it was shown
/// (field_74 frame, field_18 owner) marks its rectangle dirty on its screen (field_8c,
/// 0x419920) and tells the owner (vfunc_14(sprite, 4, &rect, 0)). Returns the sprite, or 0
/// when it was not in the list.
pub unsafe extern "thiscall" fn remove_sprite(this: *mut u8, sprite: *mut u8) -> u32 {
    unsafe {
        let pos = orig::thiscall2(0x0043_1969, this, sprite as u32, 0);
        if pos == 0 {
            return 0;
        }
        orig::thiscall1(0x0043_1910, this, pos);
        if rd::<u32>(sprite, 0x74) != 0 && rd::<u32>(sprite, 0x18) != 0 {
            let mut r = [0i32; 4];
            let g: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(sprite, 0x30));
            g(sprite, r.as_mut_ptr());
            let scr: *mut u8 = rd(sprite, 0x8c);
            if !scr.is_null() {
                mark_dirty(scr, r.as_mut_ptr(), 0);
            }
            let o: *mut u8 = rd(sprite, 0x18);
            let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, *mut i32, u32) -> u32 = transmute(vfn(o, 0x14));
            f(o, sprite, 4, r.as_mut_ptr(), 0);
        }
        sprite as u32
    }
}

/// Destructor shape: vtable, takes the sprite at field `f` off the scene (field_40 + 0xd4)
/// and deletes it, then the base 0x40c7b0.
unsafe fn dtor_scene_sprite(this: *mut u8, vt: u32, f: usize) -> u32 {
    unsafe {
        wr(this, 0, vt);
        let w: *mut u8 = rd(this, 0x40);
        if !w.is_null() {
            remove_sprite(w.add(0xd4), rd(this, f));
            let p: *mut u8 = rd(this, f);
            if !p.is_null() {
                vdelete(p);
            }
        }
        orig::thiscall0(0x0040_c7b0, this)
    }
}
/// 0x00401380 (thiscall): destructor: vtable 0x441120, removes and deletes sprite field_a0.
pub unsafe extern "thiscall" fn dtor_401380(this: *mut u8) -> u32 { unsafe { dtor_scene_sprite(this, 0x0044_1120, 0xa0) } }
/// 0x004107a0 (thiscall): destructor: vtable 0x441d20, removes and deletes sprite field_a0.
pub unsafe extern "thiscall" fn dtor_4107a0(this: *mut u8) -> u32 { unsafe { dtor_scene_sprite(this, 0x0044_1d20, 0xa0) } }
/// 0x00411940 (thiscall): destructor: vtable 0x441e38, removes and deletes sprite field_a4.
pub unsafe extern "thiscall" fn dtor_411940(this: *mut u8) -> u32 { unsafe { dtor_scene_sprite(this, 0x0044_1e38, 0xa4) } }

// --- batch 20 --------------------------------------------------------------------------

/// 0x0041c450 (thiscall, ret 4): attaches to the back buffer of primary surface object `src`
/// (type 0x218 with a surface): copies its error sink (+0x24), type 4, gets the attached
/// DDSCAPS_BACKBUFFER surface into field_08 (GetAttachedSurface), reads its description and
/// clears it (0x41c540(0, -1)); 1 on success.
pub unsafe extern "thiscall" fn attach_back_buffer(this: *mut u8, src: *const u8) -> u32 {
    unsafe {
        if src.is_null() || rd::<u32>(src, 0x28) != 0x218 || rd::<u32>(src, 8) == 0 {
            return 0;
        }
        wr(this, 0x24, rd::<u32>(src, 0x24));
        let mut caps: u32 = 4;
        wr(this, 0x28, 4u32);
        let s: *mut u8 = rd(src, 8);
        let f: unsafe extern "system" fn(*mut u8, *mut u32, *mut u8) -> u32 = transmute(vfn(s, 0x30));
        if f(s, &mut caps, this.add(8)) != 0 {
            return 0;
        }
        read_surface_desc(this);
        fill_rect(this, 0, -1);
    }
    1
}

/// 0x0040f420 (thiscall): deletes the objects at fields 4c, 50, 48, 54, 58, 5c, 60, 64
/// (without clearing them; used by the destructor).
pub unsafe extern "thiscall" fn delete_parts_40f420(this: *mut u8) -> u32 {
    unsafe {
        for f in [0x4c, 0x50, 0x48, 0x54, 0x58, 0x5c, 0x60, 0x64] {
            let p: *mut u8 = rd(this, f);
            if !p.is_null() {
                vdelete(p);
            }
        }
    }
    0
}

/// Constructor shape: base, vtable, init, then 0x41b380 with seven arguments.
unsafe fn ctor_41b380(this: *mut u8, base: u32, vt: u32, init: u32, a: [u32; 7]) -> *mut u8 {
    unsafe {
        orig::thiscall0(base, this);
        wr(this, 0, vt);
        orig::thiscall0(init, this);
        fwd_41b380(this, a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
    }
    this
}
/// 0x0041b300 (thiscall, ret 28): constructor: base 0x41bd50, vtable 0x442600, init 0x41b240, setup 0x41b380.
pub unsafe extern "thiscall" fn ctor_41b300(this: *mut u8, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) -> *mut u8 {
    unsafe { ctor_41b380(this, 0x0041_bd50, 0x0044_2600, 0x0041_b240, [a, b, c, d, e, f, g]) }
}
/// 0x0041da90 (thiscall, ret 28): constructor: base 0x41b290, vtable 0x442858, init 0x41da60, setup 0x41b380.
pub unsafe extern "thiscall" fn ctor_41da90(this: *mut u8, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) -> *mut u8 {
    unsafe { ctor_41b380(this, 0x0041_b290, 0x0044_2858, 0x0041_da60, [a, b, c, d, e, f, g]) }
}
/// 0x0041f480 (thiscall, ret 28): constructor: base 0x41b290, vtable 0x442cf8, init 0x41da60, setup 0x41b380.
pub unsafe extern "thiscall" fn ctor_41f480(this: *mut u8, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) -> *mut u8 {
    unsafe { ctor_41b380(this, 0x0041_b290, 0x0044_2cf8, 0x0041_da60, [a, b, c, d, e, f, g]) }
}

/// 0x0040b8b0 (thiscall): deletes every object in the three lists at +0x2c, +0x4c, +0x6c.
pub unsafe extern "thiscall" fn delete_lists_40b8b0(this: *mut u8) -> u32 {
    unsafe {
        delete_all(this.add(0x2c));
        delete_all(this.add(0x4c));
        delete_all(this.add(0x6c));
    }
    0
}

/// 0x00401080 (thiscall): application destructor: vtable 0x441050, closes field_c0
/// (0x4336c8) and deletes it and field_c4, then the CWinApp base destructor 0x43c274.
pub unsafe extern "thiscall" fn dtor_app(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_1050u32);
        orig::thiscall0(0x0043_36c8, rd(this, 0xc0));
        for f in [0xc0, 0xc4] {
            let p: *mut u8 = rd(this, f);
            if !p.is_null() {
                vdelete(p);
            }
        }
        orig::thiscall0(0x0043_c274, this)
    }
}

/// 0x004179f0 (thiscall): sprite base constructor: DIB base 0x41ffd0, a CDWordArray at +0x38
/// (vtable 0x442458), a CPtrList of frames at +0x58 (block size 10, vtable 0x442440),
/// vtable 0x4423a0, then 0x417960.
pub unsafe extern "thiscall" fn ctor_4179f0(this: *mut u8) -> *mut u8 {
    unsafe {
        ctor_41ffd0(this);
        orig::thiscall0(0x0043_19e8, this.add(0x38));
        wr(this, 0x38, 0x0044_2458u32);
        orig::thiscall1(0x0043_17d3, this.add(0x58), 10);
        wr(this, 0x58, 0x0044_2440u32);
        wr(this, 0, 0x0044_23a0u32);
        orig::thiscall0(0x0041_7960, this);
    }
    this
}

// --- batch 21 --------------------------------------------------------------------------

/// 0x004036f0 (thiscall): destructor: vtable 0x441530; the vector members at +0x38 and +0x20
/// (vtable 0x441548, base 0x420f30), the member at +8 (0x41e110), then base 0x420f30.
pub unsafe extern "thiscall" fn dtor_4036f0(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_1530u32);
        for o in [0x38, 0x20] {
            wr(this, o, 0x0044_1548u32);
            orig::thiscall0(0x0042_0f30, this.add(o));
        }
        orig::thiscall0(0x0041_e110, this.add(8));
        orig::thiscall0(0x0042_0f30, this)
    }
}

/// 0x00416190 (thiscall): when shown (field_04) with a source rectangle (field_0c), copies it
/// into *field_10 and shrinks that on every side by `ftol(size * scale)` (double +0x20).
pub unsafe extern "thiscall" fn shrink_rect(this: *mut u8) -> u32 {
    unsafe {
        if rd::<u32>(this, 4) == 0 || rd::<u32>(this, 0x0c) == 0 {
            return 0;
        }
        let copy: unsafe extern "system" fn(u32, u32) -> i32 = transmute(orig::import(0x0045_39ec));
        copy(rd(this, 0x10), rd(this, 0x0c));
        let r: *mut i32 = rd(this, 0x10);
        let s: f64 = rd(this, 0x20);
        let dx = ((*r.add(2) - *r) as f64 * s) as i32;
        let dy = ((*r.add(3) - *r.add(1)) as f64 * s) as i32;
        *r = (*r).wrapping_add(dx);
        *r.add(2) = (*r.add(2)).wrapping_sub(dx);
        *r.add(1) = (*r.add(1)).wrapping_add(dy);
        *r.add(3) = (*r.add(3)).wrapping_sub(dy);
        dy as u32
    }
}

/// 0x0041ec00 (thiscall): destructor: vtable 0x442ab0, the four CString members at +0x10,
/// +0x0c, +8, +4 (0x4361d2), then base 0x420f30.
pub unsafe extern "thiscall" fn dtor_41ec00(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_2ab0u32);
        for o in [0x10, 0x0c, 8, 4] {
            orig::thiscall0(0x0043_61d2, this.add(o));
        }
        orig::thiscall0(0x0042_0f30, this)
    }
}

/// Destructor shape: vtable, frees the block at field_48, deletes the window at field_44 if
/// it is of runtime class 0x442388 (CObject::IsKindOf 0x435fe4), then base 0x41bd90.
unsafe fn dtor_owned_wnd(this: *mut u8, vt: u32) -> u32 {
    unsafe {
        wr(this, 0, vt);
        let p: u32 = rd(this, 0x48);
        if p != 0 {
            orig::cdecl1(0x0043_31e1, p);
        }
        let w: *mut u8 = rd(this, 0x44);
        if !w.is_null() && orig::thiscall1(0x0043_5fe4, w, 0x0044_2388) != 0 {
            let w: *mut u8 = rd(this, 0x44);
            if !w.is_null() {
                vdelete(w);
            }
        }
        orig::thiscall0(0x0041_bd90, this)
    }
}
/// 0x00402640 (thiscall): destructor: vtable 0x441258 (frees +0x48, owned window +0x44).
pub unsafe extern "thiscall" fn dtor_402640(this: *mut u8) -> u32 { unsafe { dtor_owned_wnd(this, 0x0044_1258) } }
/// 0x00415c40 (thiscall): destructor: vtable 0x442198 (frees +0x48, owned window +0x44).
pub unsafe extern "thiscall" fn dtor_415c40(this: *mut u8) -> u32 { unsafe { dtor_owned_wnd(this, 0x0044_2198) } }

/// 0x0040e9a0 (thiscall): opens this panel like 0x4140b0 (hunter at field_48), also clearing
/// the hunter's field_a0 and field_60; shows it when 0x40d980 succeeds (field_40 = 1,
/// show, 0x40e5d0, 0x435e13).
pub unsafe extern "thiscall" fn open_40e9a0(this: *mut u8) -> u32 {
    unsafe {
        let w: *const u8 = rd(this, 0x48);
        orig::thiscall0(0x0040_b3a0, rd(w, 8));
        let w: *const u8 = rd(this, 0x48);
        let p = orig::thiscall0(0x0040_b640, rd(w, 8)) as *mut u8;
        wr(p, 0x8c, 0u32);
        wr(p, 0x94, 0u32);
        wr(p, 0x90, 0u32);
        wr(p, 0x88, -1i32);
        wr(p, 8, 0u32);
        let w: *const u8 = rd(this, 0x48);
        let h: *mut u8 = rd(w, 8);
        wr(h, 0xa0, 0u32);
        wr(this, 0x60, 0u32);
        if orig::thiscall0(0x0040_d980, this) == 0 {
            return 0;
        }
        wr(this, 0x40, 1u32);
        orig::thiscall1(0x0043_5daa, this, 1);
        orig::thiscall0(0x0040_e5d0, this);
        orig::thiscall0(0x0043_5e13, this);
    }
    1
}

/// 0x0041ef00 (thiscall, ret 4): builds a GDI palette from bitmap `src` (colour count
/// src+0x1c / 4, transparent index src+0x30 into field_0c): a LOGPALETTE (version 0x300) in
/// field_08 filled by 0x41e630, then CreatePalette and CGdiObject::Attach (0x43813e).
pub unsafe extern "thiscall" fn make_palette(this: *mut u8, src: *mut u8) -> u32 {
    unsafe {
        if src.is_null() {
            return 0;
        }
        let n = rd::<u32>(src, 0x1c) >> 2;
        if n == 0 {
            return 0;
        }
        wr(this, 0x0c, rd::<u32>(src, 0x30));
        let p = orig::cdecl1(0x0042_2950, n * 4 + 8) as *mut u8;
        wr(this, 8, p as u32);
        if p.is_null() {
            return 0;
        }
        wr(p, 0, 0x300u16);
        wr(p, 2, n as u16);
        palette_entries(src, 0, n as i32, p.add(4));
        let create: unsafe extern "system" fn(*const u8) -> u32 = transmute(orig::import(0x0045_36a0));
        let h = create(rd(this, 8));
        orig::thiscall1(0x0043_813e, this, h)
    }
}

// --- batch 22 --------------------------------------------------------------------------

/// 0x0041ff40 (thiscall, ret 16): redraw request: bit 1 refreshes sprite `sprite` in the list
/// at field_04 (0x417020) and rectangle `a`; bit 2 rectangles `a` and `b`; bit 4 rectangle `a`
/// (each through field_08: 0x41cfa0 to add, 0x41d040 to flush).
pub unsafe extern "thiscall" fn redraw_41ff40(this: *mut u8, sprite: u32, flags: u32, a: u32, b: u32) {
    unsafe {
        let add = |r: u32| orig::thiscall1(0x0041_cfa0, rd(this, 8), r);
        let flush = |r: u32| orig::thiscall1(0x0041_d040, rd(this, 8), r);
        if flags & 1 != 0 {
            check_then_416ec0(rd(this, 4), sprite);
            add(a);
            flush(a);
        }
        if flags & 2 != 0 {
            add(a);
            add(b);
            flush(a);
            flush(b);
        }
        if flags & 4 != 0 {
            add(a);
            flush(a);
        }
    }
}

/// 0x00410580 (thiscall): per-frame update of this panel while open (field_3c): updates the
/// hunter view (field_48->field_a0, 0x415db0 with the hunter's field_b8); without a pending
/// action (field_68) refreshes the screen, scene and status frame and polls the sound stream;
/// otherwise runs the action 0x40fb40(field_70, field_74).
pub unsafe extern "thiscall" fn update_410580(this: *mut u8) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x3c) == 0 {
            return 0;
        }
        let w: *const u8 = rd(this, 0x40);
        let h: *const u8 = rd(w, 4);
        let v: *const u8 = rd(this, 0x48);
        orig::thiscall1(0x0041_5db0, rd(v, 0xa0), rd(h, 0xb8));
        if rd::<u32>(this, 0x68) != 0 {
            return orig::thiscall2(0x0040_fb40, this, rd(this, 0x70), rd(this, 0x74));
        }
        let w: *const u8 = rd(this, 0x40);
        orig::thiscall0(0x0041_a0c0, rd(w, 0x118));
        let w: *const u8 = rd(this, 0x40);
        orig::thiscall0(0x0040_be60, rd(w, 4));
        let s: *mut u8 = rd(this, 0x4c);
        let f: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(s, 0x84));
        f(s);
        show_state_40f9d0(this);
        let w: *const u8 = rd(this, 0x40);
        let sc: *const u8 = rd(w, 0x80);
        new_item_41c5b0(rd(sc, 0x2e4))
    }
}

/// 0x00419750 (thiscall, ret 4): gives this window a DirectDraw clipper from `dd`
/// (IDirectDraw::CreateClipper into field_74, then SetClipList with the clip list at +0x78);
/// on failure reports to `dd` (0x41d990), releases it and returns 0.
pub unsafe extern "thiscall" fn make_clipper(this: *mut u8, dd: *mut u8) -> u32 {
    unsafe {
        if dd.is_null() || rd::<u32>(dd, 8) == 0 {
            return 0;
        }
        let d: *mut u8 = rd(dd, 8);
        let slot = this.add(0x74);
        let create: unsafe extern "system" fn(*mut u8, u32, *mut u8, u32) -> u32 = transmute(vfn(d, 0x10));
        let r = create(d, 0, slot, 0);
        if r != 0 {
            orig::thiscall1(0x0041_d990, dd, r);
            wr(slot, 0, 0u32);
            return 0;
        }
        let c: *mut u8 = rd(slot, 0);
        let set: unsafe extern "system" fn(*mut u8, *mut u8, u32) -> u32 = transmute(vfn(c, 0x1c));
        let r = set(c, this.add(0x78), 0);
        if r != 0 {
            orig::thiscall1(0x0041_d990, dd, r);
            let c: *mut u8 = rd(slot, 0);
            let rel: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(c, 8));
            rel(c);
            wr(slot, 0, 0u32);
            return 0;
        }
    }
    1
}

/// 0x0041c3d0 (thiscall, ret 8): creates this surface like bitmap `src` (0x41c0a0(a, width
/// src+0x24, height src+0x28)), loads it (src->0x41e3e0(this)), keeps `src` in field_10 and
/// its transparent colour (src+0x30) in field_20, set as the source colour key; 1 on success.
pub unsafe extern "thiscall" fn create_from_bitmap(this: *mut u8, a: u32, src: *mut u8) -> u32 {
    unsafe {
        if src.is_null() {
            return 0;
        }
        if orig::thiscall3(0x0041_c0a0, this, a, rd(src, 0x24), rd(src, 0x28)) == 0 {
            return 0;
        }
        if orig::thiscall1(0x0041_e3e0, src, this as u32) == 0 {
            return 0;
        }
        wr(this, 0x10, src as u32);
        let key: u32 = rd(src, 0x30);
        wr(this, 0x20, key);
        let s: *mut u8 = rd(this, 8);
        if !s.is_null() {
            let ck: [u32; 2] = [key, key];
            let f: unsafe extern "system" fn(*mut u8, u32, *const u32) -> u32 = transmute(vfn(s, 0x74));
            f(s, 8, ck.as_ptr());
        }
    }
    1
}

/// 0x00406ad0 (thiscall): runs the handler of the current screen (field_18, 0..11).
pub unsafe extern "thiscall" fn run_screen(this: *mut u8) -> u32 {
    unsafe {
        let s: u32 = rd(this, 0x18);
        let h: u32 = match s {
            0 => 0x0040_8ff0,
            1 => 0x0040_90c0,
            2 => 0x0040_c920,
            3 => 0x0040_7120,
            4 => 0x0040_9430,
            5 => 0x0040_9760,
            6 => 0x0040_9870,
            7 => 0x0040_9b90,
            8 => 0x0040_9d70,
            10 => 0x0040_96a0,
            11 => 0x0040_9c80,
            _ => return s,
        };
        orig::thiscall0(h, this)
    }
}

/// Constructor shape: window base 0x41a410, vtable, fields 8c..a0 = 0, then setup(a, b, c, d).
unsafe fn ctor_panel(this: *mut u8, vt: u32, setup: u32, a: u32, b: u32, c: u32, d: u32) -> *mut u8 {
    unsafe {
        ctor_41a410(this);
        wr(this, 0, vt);
        for o in [0x90, 0x8c, 0x94, 0xa0, 0x98, 0x9c] {
            wr(this, o, 0u32);
        }
        orig::thiscall4(setup, this, a, b, c, d);
    }
    this
}
/// 0x0040ec30 (thiscall, ret 16): panel constructor: vtable 0x441b40, setup 0x40eb00(a, b, c, d).
pub unsafe extern "thiscall" fn ctor_40ec30(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> *mut u8 { unsafe { ctor_panel(this, 0x0044_1b40, 0x0040_eb00, a, b, c, d) } }
/// 0x004124e0 (thiscall, ret 16): panel constructor: vtable 0x441e88, setup 0x4123b0(a, b, c, d).
pub unsafe extern "thiscall" fn ctor_4124e0(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> *mut u8 { unsafe { ctor_panel(this, 0x0044_1e88, 0x0041_23b0, a, b, c, d) } }

// --- batch 23 --------------------------------------------------------------------------

/// 0x0041b450 (thiscall): destructor: vtable 0x442600, 0x433f5a, frees field_4c, deletes the
/// owned window at field_44 (runtime class 0x442388), base 0x41bd90.
pub unsafe extern "thiscall" fn dtor_41b450(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_2600u32);
        orig::thiscall0(0x0043_3f5a, this);
        let p: u32 = rd(this, 0x4c);
        if p != 0 {
            orig::cdecl1(0x0043_31e1, p);
        }
        let w: *mut u8 = rd(this, 0x44);
        if !w.is_null() && orig::thiscall1(0x0043_5fe4, w, 0x0044_2388) != 0 {
            let w: *mut u8 = rd(this, 0x44);
            if !w.is_null() {
                vdelete(w);
            }
        }
        orig::thiscall0(0x0041_bd90, this)
    }
}

/// 0x00417bd0 (thiscall): sprite destructor: vtable 0x4423a0, deletes its images and frames
/// (0x418c50, 0x4180f0), frees field_90, destroys the frame list (+0x58) and the array
/// (+0x38), then the DIB destructor 0x420050.
pub unsafe extern "thiscall" fn dtor_417bd0(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_23a0u32);
        delete_array_38(this);
        delete_all_58(this);
        let p: u32 = rd(this, 0x90);
        if p != 0 {
            orig::cdecl1(0x0043_31e1, p);
        }
        orig::thiscall0(0x0043_1832, this.add(0x58));
        orig::thiscall0(0x0043_1a1b, this.add(0x38));
        dtor_420050(this)
    }
}

/// 0x0041ee70 (thiscall, ret 4): builds a GDI palette from palette source `src` (count from
/// 0x41c980, transparent index from 0x41c9d0 into field_0c, entries via 0x41c990):
/// LOGPALETTE in field_08, CreatePalette, CGdiObject::Attach.
pub unsafe extern "thiscall" fn make_palette_41ee70(this: *mut u8, src: *mut u8) -> u32 {
    unsafe {
        if src.is_null() {
            return 0;
        }
        let n = orig::thiscall0(0x0041_c980, src);
        if n == 0 {
            return 0;
        }
        wr(this, 0x0c, orig::thiscall0(0x0041_c9d0, src));
        let p = orig::cdecl1(0x0042_2950, n.wrapping_mul(4).wrapping_add(8)) as *mut u8;
        wr(this, 8, p as u32);
        if p.is_null() {
            return 0;
        }
        wr(p, 0, 0x300u16);
        wr(p, 2, n as u16);
        child4_v40(src, 0, n, p.add(4) as u32);
        let create: unsafe extern "system" fn(*const u8) -> u32 = transmute(orig::import(0x0045_36a0));
        let h = create(rd(this, 8));
        orig::thiscall1(0x0043_813e, this, h)
    }
}

/// 0x0041f220 (thiscall): destructor: vtable 0x442bf0, CString at +0x58, the vectors at
/// +0x38 and +0x20, the member at +8, then base 0x420f30.
pub unsafe extern "thiscall" fn dtor_41f220(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_2bf0u32);
        orig::thiscall0(0x0043_61d2, this.add(0x58));
        for o in [0x38, 0x20] {
            wr(this, o, 0x0044_1548u32);
            orig::thiscall0(0x0042_0f30, this.add(o));
        }
        orig::thiscall0(0x0041_e110, this.add(8));
        orig::thiscall0(0x0042_0f30, this)
    }
}

/// 0x00415bb0 (thiscall, ret 16): sets up this control window around sprite `sprite`
/// (frame field_40, flagged +0xd8, placed at rect field_48), keeps `a` in field_3c, and
/// creates the window ("SWindCtrl", WS_CHILD) in `parent` with id `id`; true on success.
pub unsafe extern "thiscall" fn setup_ctrl_415bb0(this: *mut u8, a: u32, sprite: *mut u8, parent: u32, id: u32) -> u32 {
    unsafe {
        wr(this, 0x44, sprite as u32);
        orig::thiscall1(0x0041_8130, sprite, rd(this, 0x40));
        create_ctrl(this, a, parent, id, 0x0044_b510)
    }
}

/// Rest of a control window's setup: flags the sprite (field_44 + 0xd8), places it at rect
/// field_48 (vfunc_30), keeps `a` in field_3c, registers a window class with the arrow cursor
/// (AfxRegisterWndClass 0x43435e) and creates the WS_CHILD window `name` (CWnd::Create).
unsafe fn create_ctrl(this: *mut u8, a: u32, parent: u32, id: u32, name: u32) -> u32 {
    unsafe {
        let sp: *mut u8 = rd(this, 0x44);
        wr(sp, 0xd8, 1u32);
        let sp: *mut u8 = rd(this, 0x44);
        let place: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(sp, 0x30));
        place(sp, rd(this, 0x48));
        wr(this, 0x3c, a);
        let mut cursor = *(0x0044_f710usize as *const u32);
        if cursor == 0 {
            let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
            let load: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3a44));
            cursor = load(rd(state(), 8), 0x7f00);
        }
        let reg: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(0x0043_435eusize);
        let class = reg(3, cursor, 0, 0);
        let create: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32, u32, u32) -> u32 = transmute(0x0043_3d4busize);
        (create(this, class, name, 0x4000_0000, rd(this, 0x48), parent, id, 0) != 0) as u32
    }
}

/// 0x00417960 (thiscall): sprite init: clears position, size, frame and state fields and
/// calls 0x418bc0(1).
pub unsafe extern "thiscall" fn init_sprite_417960(this: *mut u8) -> u32 {
    unsafe {
        for o in [0x18, 0x1c, 0x20, 0x24] {
            wr(this, o, 0u32);
        }
        wr(this, 0x28, 0u8);
        for o in [0x2c, 0x30, 0x34] {
            wr(this, o, 0u32);
        }
        let r = orig::thiscall1(0x0041_8bc0, this, 1);
        for o in [0x4c, 0x78, 0x50, 0x54, 0x80, 0x7c, 0x88, 0x84, 0x8c, 0x90, 0xd4, 0xd8, 0xe0, 0xdc, 0xf0, 0xec, 0xe8, 0xe4, 0x74] {
            wr(this, o, 0u32);
        }
        r
    }
}

/// 0x0040c7b0 (thiscall): destructor: vtable 0x4418f8, deletes field_0c, takes the sprite
/// field_04 off the scene (field_40 + 0xd4) when there is one and deletes it, base 0x41f440.
pub unsafe extern "thiscall" fn dtor_40c7b0(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_18f8u32);
        let p: *mut u8 = rd(this, 0x0c);
        if !p.is_null() {
            vdelete(p);
        }
        let w: *mut u8 = rd(this, 0x40);
        if !w.is_null() {
            remove_sprite(w.add(0xd4), rd(this, 4));
        }
        let s: *mut u8 = rd(this, 4);
        if !s.is_null() {
            vdelete(s);
        }
        orig::thiscall0(0x0041_f440, this)
    }
}

// --- batch 24 --------------------------------------------------------------------------

/// 0x004025b0 (thiscall, ret 16): sets up the compass control ("SCompassCtrl") around
/// `sprite` (frame chosen by 0x4026f0(field_40)); see `create_ctrl`.
pub unsafe extern "thiscall" fn setup_compass(this: *mut u8, a: u32, sprite: *mut u8, parent: u32, id: u32) -> u32 {
    unsafe {
        wr(this, 0x44, sprite as u32);
        orig::thiscall1(0x0040_26f0, this, rd(this, 0x40));
        create_ctrl(this, a, parent, id, 0x0044_b0e4)
    }
}

/// 0x00418ea0 (thiscall, ret 24): starts streaming sound `data` (length `len`, arg 5 into
/// field_0c) on Windows 9x only (GetVersionEx platform 1): field_38 = 1, resets the position,
/// frees the previous buffer and hands over to 0x418dc0; elsewhere field_38 = 0 and 0.
pub unsafe extern "thiscall" fn start_stream(this: *mut u8, data: u32, len: u32, _c: u32, _d: u32, e: u32, _f: u32) -> u32 {
    unsafe {
        let mut vi = [0u32; 0x94 / 4];
        vi[0] = 0x94;
        let ver: unsafe extern "system" fn(*mut u32) -> i32 = transmute(orig::import(0x0045_387c));
        if ver(vi.as_mut_ptr()) == 0 || vi[4] != 1 {
            wr(this, 0x38, 0u32);
            return 0;
        }
        wr(this, 0x38, 1u32);
        wr(this, 4, 0u32);
        wr(this, 0x2c, 0u32);
        wr(this, 0x0c, e);
        let old: u32 = rd(this, 8);
        if old != 0 {
            orig::cdecl1(0x0043_31e1, old);
        }
        wr(this, 0x28, len);
        wr(this, 8, data);
        orig::thiscall0(0x0041_8dc0, this)
    }
}

/// 0x00420920 (thiscall, ret 12): copies `count` colours from the BGRx table of the bitmap
/// info at field_0c (+0x28), starting at entry `start`, to `dst` as PALETTEENTRY.
pub unsafe extern "thiscall" fn dib_palette_entries(this: *const u8, start: i32, count: i32, dst: *mut u8) {
    unsafe {
        if dst.is_null() || start < 0 || count < 1 {
            return;
        }
        let bi: *const u8 = rd(this, 0x0c);
        let src = bi.add(0x28 + start as usize * 4);
        for i in 0..count as usize {
            let s = src.add(i * 4);
            let d = dst.add(i * 4);
            *d = *s.add(2);
            *d.add(1) = *s.add(1);
            *d.add(2) = *s;
            *d.add(3) = 0;
        }
    }
}

/// 0x0041cc40 (thiscall): shuts the display down: 0x41d970, deletes the three surfaces at
/// +0x2e4/+0x2e8/+0x2ec, releases the COM objects at +8 and +4 and clears the fields.
pub unsafe extern "thiscall" fn shutdown_display(this: *mut u8) {
    unsafe {
        orig::thiscall0(0x0041_d970, this);
        for o in [0x2e4, 0x2e8, 0x2ec] {
            let p: *mut u8 = rd(this, o);
            if !p.is_null() {
                vdelete(p);
            }
        }
        for o in [8, 4] {
            let p: *mut u8 = rd(this, o);
            if !p.is_null() {
                let rel: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(p, 8));
                rel(p);
            }
        }
        for o in [0x2e4, 0x2e8, 0x2ec, 4, 8, 0x2f0, 0x2f4, 0x2f8, 0x380] {
            wr(this, o, 0u32);
        }
    }
}

/// 0x0040b090 (thiscall, ret 4): sets the range band field_68 from distance `d`: 7 (up to
/// 480) down to 1 (over 2080), 0 when d <= 160 or d > 2400.
pub unsafe extern "thiscall" fn set_range_band(this: *mut u8, d: i32) {
    let band = match d {
        _ if d > 0x960 || d <= 0xa0 => 0,
        _ if d <= 0x1e0 => 7,
        _ if d <= 0x320 => 6,
        _ if d <= 0x460 => 5,
        _ if d <= 0x5a0 => 4,
        _ if d <= 0x6e0 => 3,
        _ if d <= 0x820 => 2,
        _ => 1,
    };
    unsafe { wr(this, 0x68, band as u32) }
}

/// 0x0041e5a0 (thiscall, ret 12): pixel (palette index) at (x, y) of the image with id `id`
/// (+0xe8) in the list at field_38 (bottom-up 8-bit rows, stride rounded to 4); -1 when the
/// image is missing or the point is outside it.
pub unsafe extern "thiscall" fn image_pixel(this: *const u8, id: i32, x: i32, y: i32) -> i32 {
    unsafe {
        let mut node: *const u8 = rd(this, 0x38);
        while !node.is_null() {
            let img: *const u8 = rd(node, 8);
            node = rd(node, 0);
            if rd::<i32>(img, 0xe8) != id {
                continue;
            }
            let w: i32 = rd(img, 0x104);
            let h: i32 = rd(img, 0x108);
            if x < 0 || x > w || y < 0 || y > h {
                return -1;
            }
            let stride = (w + 3) & !3;
            let b: u32 = rd(this, 0x50);
            let base = if b != 0 { b.wrapping_add(rd(this, 0x1c)) } else { 0 };
            let a = ((h - y - 1).wrapping_mul(stride) as u32)
                .wrapping_add(rd(img, 0xf8))
                .wrapping_add(base)
                .wrapping_add(x as u32);
            return *(a as *const u8) as i32;
        }
        -1
    }
}

// --- batch 25 --------------------------------------------------------------------------

/// 0x00415db0 (thiscall, ret 4): maps view state `s` (0..8) to a frame of this indicator
/// and shows it (0x415e40); other values do nothing.
pub unsafe extern "thiscall" fn show_view_state(this: *mut u8, s: u32) -> u32 {
    const FRAME: [u32; 9] = [0, 2, 1, 3, 7, 6, 4, 5, 8];
    match FRAME.get(s as usize) {
        Some(&f) => unsafe { orig::thiscall1(0x0041_5e40, this, f) },
        None => s,
    }
}

/// 0x00418bc0 (thiscall, ret 4): gives this sprite `n` empty frames: deletes the old ones,
/// sizes the array at +0x38 to `n` and fills it with new 0x18-byte frames (0x41ffd0); frame
/// index field_4c = 0 and current frame field_34 = frame 0.
pub unsafe extern "thiscall" fn make_frames(this: *mut u8, n: i32) -> u32 {
    unsafe {
        delete_array_38(this);
        orig::thiscall2(0x0043_1e1c, this.add(0x38), n as u32, u32::MAX);
        for i in 0..n.max(0) as usize {
            let p = orig::cdecl1(0x0043_31a5, 0x18) as *mut u8;
            let f = if p.is_null() { 0 } else { ctor_41ffd0(p) as u32 };
            let data: *mut u32 = rd(this, 0x3c);
            *data.add(i) = f;
        }
        wr(this, 0x4c, 0u32);
        let data: *const u32 = rd(this, 0x3c);
        let f = *data;
        wr(this, 0x34, f);
        f
    }
}

/// Owner window of `this`: field_20 if set, else GetParent(m_hWnd), as a CWnd (FromHandle).
unsafe fn owner_wnd(this: *const u8) -> *const u8 {
    unsafe {
        let mut h: u32 = rd(this, 0x20);
        if h == 0 {
            let parent: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3a4c));
            h = parent(rd(this, 0x1c));
        }
        let from: unsafe extern "system" fn(u32) -> *const u8 = transmute(0x0043_364busize);
        from(h)
    }
}

/// 0x0040aab0 (thiscall, ret 12): window procedure override: WM_ACTIVATEAPP is passed to the
/// owner window and answered 0; F10 as WM_SYSKEYDOWN is also sent to the owner; everything
/// else (and the F10 press itself) goes to the base procedure 0x41aad0.
pub unsafe extern "thiscall" fn wndproc_40aab0(this: *mut u8, msg: u32, w: u32, l: u32) -> u32 {
    unsafe {
        let send: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(orig::import(0x0045_3a50));
        if msg == 0x1c {
            send(rd(owner_wnd(this), 0x1c), 0x1c, w, l);
            return 0;
        }
        if msg == 0x104 && w == 0x79 {
            send(rd(owner_wnd(this), 0x1c), 0x104, 0x79, l);
        }
        orig::thiscall3(0x0041_aad0, this, msg, w, l)
    }
}

/// Creates the panel at `slot` on first use (0x`size`-byte object, constructor `ctor` with
/// four arguments), then shows and repaints it (ShowWindow-like 0x435daa, UpdateWindow).
unsafe fn open_panel(this: *mut u8, slot: usize, size: u32, ctor: u32, a: u32, b: u32, c: u32, d: u32) -> u32 {
    unsafe {
        if rd::<u32>(this, slot) == 0 {
            let p = orig::cdecl1(0x0043_31a5, size) as *mut u8;
            let o = if p.is_null() { 0 } else { orig::thiscall4(ctor, p, a, b, c, d) };
            wr(this, slot, o);
        }
        let p: *mut u8 = rd(this, slot);
        orig::thiscall1(0x0043_5daa, p, 1);
        let p: *const u8 = rd(this, slot);
        let update: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3a04));
        update(rd(p, 0x1c))
    }
}

/// 0x00413ac0 (thiscall): opens the panel at field_48 (created with 0x4124e0 from the app
/// at field_40: its +0x80, this, +0xa8, +0x128).
pub unsafe extern "thiscall" fn open_413ac0(this: *mut u8) -> u32 {
    unsafe {
        let app: *const u8 = rd(this, 0x40);
        open_panel(this, 0x48, 0xa4, 0x0041_24e0, rd(app, 0x80), this as u32, rd(app, 0xa8), rd(app, 0x128))
    }
}

/// 0x00409ff0 (thiscall): leaves the current screen (0x40c920) and opens the panel at
/// field_7c (created with 0x40a880 from this app's +0x80, +0x6c, +0xa8, +0x128).
pub unsafe extern "thiscall" fn open_409ff0(this: *mut u8) -> u32 {
    unsafe {
        orig::thiscall0(0x0040_c920, this);
        open_panel(this, 0x7c, 0x94, 0x0040_a880, rd(this, 0x80), rd(this, 0x6c), rd(this, 0xa8), rd(this, 0x128))
    }
}

/// 0x0041a4a0 (thiscall): destructor: vtable 0x442500, empties the list at +0x54, deletes
/// field_48 and field_50, clears its fields, destroys the list, then base 0x41bd90.
pub unsafe extern "thiscall" fn dtor_41a4a0(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_2500u32);
        orig::thiscall0(0x0043_1812, this.add(0x54));
        for o in [0x48, 0x50] {
            let p: *mut u8 = rd(this, o);
            if !p.is_null() {
                vdelete(p);
            }
        }
        for o in [0x48, 0x4c, 0x50, 0x44, 0x70, 0x84] {
            wr(this, o, 0u32);
        }
        orig::thiscall0(0x0043_1832, this.add(0x54));
        orig::thiscall0(0x0041_bd90, this)
    }
}

// --- batch 26 --------------------------------------------------------------------------

/// Adds `rc` to the dirty-rectangle list at `this + off`: merged (UnionRect) into the first
/// rectangle it overlaps (IntersectRect), otherwise copied to a new 16-byte node at the head.
unsafe fn add_dirty_rect(this: *mut u8, off: usize, rc: *const i32) {
    unsafe {
        let list: *mut u8 = rd(this, off);
        if list.is_null() || rc.is_null() {
            return;
        }
        if rd::<u32>(list, 0x0c) != 0 {
            let inter: unsafe extern "system" fn(*mut i32, *const i32, *const i32) -> i32 = transmute(orig::import(0x0045_3a70));
            let mut node: *const u8 = rd(list, 4);
            while !node.is_null() {
                let r: *mut i32 = rd(node, 8);
                node = rd(node, 0);
                let mut tmp = [0i32; 4];
                if inter(tmp.as_mut_ptr(), r, rc) != 0 {
                    let union: unsafe extern "system" fn(*mut i32, *const i32, *const i32) -> i32 = transmute(orig::import(0x0045_39dc));
                    union(r, r, rc);
                    return;
                }
            }
        }
        let p = orig::cdecl1(0x0043_31a5, 0x10) as *mut i32;
        core::ptr::copy_nonoverlapping(rc, p, 4);
        orig::thiscall1(0x0043_187e, rd(this, off), p as u32);
    }
}
/// 0x0041cfa0 (thiscall, ret 4): adds `rc` to the dirty list at field_338 (see `add_dirty_rect`).
pub unsafe extern "thiscall" fn add_dirty_338(this: *mut u8, rc: *const i32) { unsafe { add_dirty_rect(this, 0x338, rc) } }
/// 0x0041d040 (thiscall, ret 4): adds `rc` to the dirty list at field_33c (see `add_dirty_rect`).
pub unsafe extern "thiscall" fn add_dirty_33c(this: *mut u8, rc: *const i32) { unsafe { add_dirty_rect(this, 0x33c, rc) } }

/// 0x00417fe0 (thiscall, ret 8): moves this sprite so its hot spot (field_2c, field_30) is at
/// (x, y): marks the old and new rectangles dirty on the screen field_8c and tells the
/// listener field_18 (vfunc_14(this, 2, old, new)); nothing when it is already there.
pub unsafe extern "thiscall" fn move_sprite_to(this: *mut u8, x: i32, y: i32) {
    unsafe {
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(this, 0x30));
        let mut old = [0i32; 4];
        get(this, old.as_mut_ptr());
        let scr: *mut u8 = rd(this, 0x8c);
        if !scr.is_null() {
            mark_dirty(scr, old.as_mut_ptr(), 0);
        }
        let hx: i32 = rd(this, 0x2c);
        let hy: i32 = rd(this, 0x30);
        if rd::<i32>(this, 0x1c).wrapping_add(hx) == x && rd::<i32>(this, 0x20).wrapping_add(hy) == y {
            return;
        }
        wr(this, 0x1c, x.wrapping_sub(hx));
        wr(this, 0x20, y.wrapping_sub(rd(this, 0x30)));
        let mut new = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(this, 0x30));
        get(this, new.as_mut_ptr());
        let scr: *mut u8 = rd(this, 0x8c);
        if !scr.is_null() {
            mark_dirty(scr, new.as_mut_ptr(), 0);
        }
        let l: *mut u8 = rd(this, 0x18);
        if !l.is_null() {
            let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, *mut i32, *mut i32) -> u32 = transmute(vfn(l, 0x14));
            f(l, this, 2, old.as_mut_ptr(), new.as_mut_ptr());
        }
    }
}

/// 0x0041cba0 (thiscall): display destructor: vtable 0x442828, field_380 = 0, shuts down
/// (0x41cc40), frees the dirty lists (0x41d180, 0x41d150), destroys the lists at +0x31c and
/// +0x300, then base 0x420f30.
pub unsafe extern "thiscall" fn dtor_display(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_2828u32);
        wr(this, 0x380, 0u32);
        shutdown_display(this);
        if rd::<u32>(this, 0x338) != 0 {
            orig::thiscall0(0x0041_d180, this);
        }
        if rd::<u32>(this, 0x33c) != 0 {
            orig::thiscall0(0x0041_d150, this);
        }
        orig::thiscall0(0x0043_1832, this.add(0x31c));
        orig::thiscall0(0x0043_1832, this.add(0x300));
        orig::thiscall0(0x0042_0f30, this)
    }
}

/// 0x0040b770 (thiscall): destructor: vtable 0x441838, deletes field_1c, clears (0x40b8b0),
/// the vector at +0xa0, the lists at +0x6c, +0x4c, +0x2c, then base 0x41f300.
pub unsafe extern "thiscall" fn dtor_40b770(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_1838u32);
        let p: *mut u8 = rd(this, 0x1c);
        if !p.is_null() {
            vdelete(p);
        }
        orig::thiscall0(0x0040_b8b0, this);
        wr(this, 0xa0, 0x0044_1548u32);
        orig::thiscall0(0x0042_0f30, this.add(0xa0));
        for o in [0x6c, 0x4c, 0x2c] {
            orig::thiscall0(0x0043_1832, this.add(o));
        }
        orig::thiscall0(0x0041_f300, this)
    }
}

/// 0x0040b810 (thiscall, ret 4): starts a hunt on `area`: clears the state, loads it
/// (0x40ba20, 0 on failure), stamps the start time (timeGetTime into field_c8, minus one in
/// field_cc), links into the view field_9c (+0x94, 0x40ace0), 0x40c0a0, zeroes field_a8 and
/// field_ac, sets the double at +0xb0 to 1.0 and field_b8 to rand() % 9.
pub unsafe extern "thiscall" fn start_hunt(this: *mut u8, area: u32) -> u32 {
    unsafe {
        wr(this, 0xdc, 0u32);
        wr(this, 0xe0, 0u32);
        wr(this, 0xd8, 0u32);
        orig::thiscall0(0x0040_b8b0, this);
        if orig::thiscall1(0x0040_ba20, this, area) == 0 {
            return 0;
        }
        let now: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3ab0));
        let t = now();
        wr(this, 0xc8, t);
        wr(this, 0xcc, t.wrapping_sub(1));
        let v: *mut u8 = rd(this, 0x9c);
        wr(v, 0x94, this as u32);
        orig::thiscall0(0x0040_ace0, rd(this, 0x9c));
        orig::thiscall0(0x0040_c0a0, this);
        wr(this, 0xa8, 0u32);
        wr(this, 0xb0, 0u32);
        wr(this, 0xac, 0u32);
        wr(this, 0xb4, 0x3ff0_0000u32);
        wr(this, 0xb8, crt_rand() % 9);
    }
    1
}

// --- batch 27 --------------------------------------------------------------------------

/// 0x0040c880 (thiscall): puts this marker at sprite field_04's position plus the offset
/// (field_48, field_4c): stores the point in field_54/field_58, makes field_60 a 1x1 rect
/// there, marks it dirty on the app's screen (field_40->field_118), keeps the top in field_5c
/// and shifts left edge and field_68 by the screen's scroll (screen field_04 + 0x14).
pub unsafe extern "thiscall" fn place_marker(this: *mut u8) {
    unsafe {
        wr(this, 0x7c, 0u32);
        wr(this, 0x80, 1u32);
        wr(this, 0x84, 0u32);
        let s: *mut u8 = rd(this, 4);
        let rc = this.add(0x60) as *mut i32;
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(s, 0x30));
        get(s, rc);
        let x = rd::<i32>(this, 0x48).wrapping_add(*rc);
        wr(this, 0x54, x);
        let y = rd::<i32>(this, 0x4c).wrapping_add(rd::<i32>(this, 0x64));
        wr(this, 0x58, y);
        let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        set(rc, x, y, x.wrapping_add(1), y.wrapping_add(1));
        let app: *const u8 = rd(this, 0x40);
        mark_dirty(rd(app, 0x118), rc, 1);
        wr(this, 0x5c, rd::<u32>(this, 0x64));
        let app: *const u8 = rd(this, 0x40);
        let scr: *const u8 = rd(app, 0x118);
        let s4: *const u8 = rd(scr, 4);
        if !s4.is_null() {
            let off: i32 = rd(s4, 0x14);
            if *rc > off {
                *rc -= off;
                let scr: *const u8 = rd(app, 0x118);
                let s4: *const u8 = rd(scr, 4);
                wr(this, 0x68, rd::<i32>(this, 0x68).wrapping_sub(rd::<i32>(s4, 0x14)));
            }
        }
    }
}

/// 0x00415a30 (thiscall): opens this dialog (field_3c = 1, shown); when 0x4145f0 accepts,
/// lays it out (0x415630), refreshes the screen, shows the two buttons field_4c/field_50
/// (state 2 through vfunc_c8 unless already set) and repaints everything; 1, else 0.
pub unsafe extern "thiscall" fn open_415a30(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0x3c, 1u32);
        orig::thiscall1(0x0043_5daa, this, 1);
        let r = orig::thiscall0(0x0041_45f0, this);
        if r == 0 {
            return 0;
        }
        orig::thiscall0(0x0041_5630, this);
        let app: *const u8 = rd(this, 0x44);
        let sc: *const u8 = rd(app, 0x80);
        new_item_41c5b0(rd(sc, 0x2e4));
        for o in [0x4c, 0x50] {
            orig::thiscall1(0x0043_5daa, rd(this, o), 1);
        }
        for o in [0x4c, 0x50] {
            let b: *mut u8 = rd(this, o);
            if rd::<u32>(b, 0x3c) == 0 {
                let f: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(b, 0xc8));
                f(b, 2);
            }
        }
        let update: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3a04));
        for o in [0x4c, 0x50] {
            let b: *const u8 = rd(this, o);
            update(rd(b, 0x1c));
        }
        orig::thiscall0(0x0043_5e13, this);
    }
    1
}

/// 0x00417ad0 (thiscall, ret 24): sprite constructor: DIB base 0x41ffd0, frame array at
/// +0x38 (vtable 0x442458), frame list at +0x58 (block 10, vtable 0x442440), vtable
/// 0x4423a0, init (0x417960), then load with all six arguments (0x417b70).
pub unsafe extern "thiscall" fn ctor_sprite(this: *mut u8, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32) -> *mut u8 {
    unsafe {
        ctor_41ffd0(this);
        orig::thiscall0(0x0043_19e8, this.add(0x38));
        wr(this, 0x38, 0x0044_2458u32);
        orig::thiscall1(0x0043_17d3, this.add(0x58), 10);
        wr(this, 0x58, 0x0044_2440u32);
        wr(this, 0, 0x0044_23a0u32);
        init_sprite_417960(this);
        let load: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32, u32) -> u32 = transmute(0x0041_7b70usize);
        load(this, a, b, c, d, e, f);
    }
    this
}

/// 0x004027d0 (thiscall, ret 16): panel constructor: window base 0x41a410, vtable 0x441320,
/// fields 8c..a8 and b0..b8 = 0, then setup 0x4029a0(a, b, c, d).
pub unsafe extern "thiscall" fn ctor_4027d0(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> *mut u8 {
    unsafe {
        ctor_41a410(this);
        wr(this, 0, 0x0044_1320u32);
        for o in [0x8c, 0x90, 0x94, 0x98, 0x9c, 0xa0, 0xa4, 0xa8, 0xb0, 0xb4, 0xb8] {
            wr(this, o, 0u32);
        }
        orig::thiscall4(0x0040_29a0, this, a, b, c, d);
    }
    this
}

/// 0x004177d0 (thiscall, ret 8): when screen point (x, y) is inside this sprite (vfunc_30,
/// PtInRect), moves it by the offset divided by its scale (double +0xf8) via 0x418270;
/// 0 when outside.
pub unsafe extern "thiscall" fn drag_to(this: *mut u8, x: i32, y: i32) -> u32 {
    unsafe {
        let mut rc = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(this, 0x30));
        get(this, rc.as_mut_ptr());
        let inside: unsafe extern "system" fn(*const i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a40));
        let r = inside(rc.as_ptr(), x, y);
        if r == 0 {
            return 0;
        }
        let s: f64 = rd(this, 0xf8);
        let dx = (x.wrapping_sub(rc[0]) as f64 / s) as i32;
        let dy = (y.wrapping_sub(rc[1]) as f64 / s) as i32;
        orig::thiscall2(0x0041_8270, this, dx.wrapping_add(rc[0]) as u32, dy.wrapping_add(rc[1]) as u32)
    }
}

/// 0x00419500 (thiscall): sound object init: clears its fields, allocates a zeroed 16-byte
/// block at field_10 and sets the default format (field_78 = 32, field_68/field_84 = 16,
/// field_6c = 0x1000000, field_7c/field_80 = 1); returns 1.
pub unsafe extern "thiscall" fn init_419500(this: *mut u8) -> u32 {
    unsafe {
        for o in [8, 4, 0x0c, 0x18, 0x14, 0x60, 0x5c, 0x64, 0x70] {
            wr(this, o, 0u32);
        }
        let p = orig::cdecl1(0x0043_31a5, 0x10) as *mut u32;
        if !p.is_null() {
            core::ptr::write_bytes(p, 0, 4);
        }
        wr(this, 0x10, p as u32);
        for o in [0x8c, 0x88, 0x94, 0x90, 0x9c, 0x98, 0xa4, 0xa0] {
            wr(this, o, 0u32);
        }
        wr(this, 0x78, 0x20u32);
        wr(this, 0x7c, 1u32);
        wr(this, 0x80, 1u32);
        wr(this, 0x84, 0x10u32);
        wr(this, 0x68, 0x10u32);
        wr(this, 0x6c, 0x0100_0000u32);
    }
    1
}

// --- batch 28 --------------------------------------------------------------------------

/// 0x0040c300 (thiscall): the object (iterated with 0x40b9b0 / 0x40b9d0) nearest to the
/// hunter view field_9c, comparing (x +0x10, y +0x18) positions, within 100000; null if none.
pub unsafe extern "thiscall" fn nearest_object(this: *mut u8) -> *mut u8 {
    unsafe {
        let mut best = 100000.0f64;
        let mut found: *mut u8 = core::ptr::null_mut();
        let mut o = orig::thiscall0(0x0040_b9b0, this) as *mut u8;
        while !o.is_null() {
            let v: *const u8 = rd(this, 0x9c);
            let dx = rd::<f64>(o, 0x10) - rd::<f64>(v, 0x10);
            let dy = rd::<f64>(o, 0x18) - rd::<f64>(v, 0x18);
            let d = (dx * dx + dy * dy).sqrt();
            if d < best || d.is_nan() || best.is_nan() {
                best = d;
                found = o;
            }
            o = orig::thiscall0(0x0040_b9d0, this) as *mut u8;
        }
        found
    }
}

/// 0x00419090 (thiscall, ret 16): plays sound `id` from bank `kind` (0: 0x4191e0, 1:
/// 0x4192a0, 2: 0x419240, each asked with `b`) through `sound_play(id, c)` when the bank
/// accepts it; needs sound on (field_38) and a device (field_34); always 0.
pub unsafe extern "thiscall" fn play_from_bank(this: *mut u8, id: u32, kind: u32, b: u32, c: u32) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x38) == 0 || rd::<u32>(this, 0x34) == 0 {
            return 0;
        }
        let check = match kind {
            0 => 0x0041_91e0,
            1 => 0x0041_92a0,
            2 => 0x0041_9240,
            _ => return 0,
        };
        if orig::thiscall2(check, this, id, b) == 0 {
            orig::thiscall2(0x0041_9030, this, id, c);
        }
    }
    0
}

/// 0x00419af0 (thiscall, ret 20): attaches this view to window `a` and surface set `b`;
/// with a source `c` (0x419a20) also sets the origin (d, e); recomputes the layout
/// (0x419ba0), copies b's size (+0x14/+0x18) and the rect field_0c into 90..a4, resets the
/// clip list (clipper field_74 SetClipList(+0x78)) and tells the listener field_70
/// (vfunc_14(0, 4, rect, 0)).
pub unsafe extern "thiscall" fn attach_view(this: *mut u8, a: u32, b: *const u8, c: u32, d: u32, e: u32) -> u32 {
    unsafe {
        wr(this, 4, a);
        wr(this, 8, b as u32);
        if c != 0 {
            orig::thiscall1(0x0041_9a20, this, c);
            wr(this, 0x14, d);
            wr(this, 0x18, e);
        }
        orig::thiscall0(0x0041_9ba0, this);
        wr(this, 0x90, rd::<u32>(b, 0x14));
        wr(this, 0x94, rd::<u32>(b, 0x18));
        let rc: *const u32 = rd(this, 0x0c);
        wr(this, 0x98, *rc);
        wr(this, 0xa0, *rc.add(2));
        wr(this, 0x9c, *rc.add(1));
        wr(this, 0xa4, *rc.add(3));
        let cl: *mut u8 = rd(this, 0x74);
        let mut r = cl as u32;
        if !cl.is_null() {
            let set: unsafe extern "system" fn(*mut u8, *mut u8, u32) -> u32 = transmute(vfn(cl, 0x1c));
            r = set(cl, this.add(0x78), 0);
            wr(this, 0x64, 0u32);
            let n: *mut u8 = rd(this, 0x70);
            if !n.is_null() {
                let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32) -> u32 = transmute(vfn(n, 0x14));
                r = f(n, 0, 4, rd(this, 0x0c), 0);
            }
        }
        r
    }
}

/// 0x0040b170 (thiscall): steps this animal toward its target (+0x78/+0x80) when it is
/// closer than the app's limit (field_94 + 0xc0): a non-zero speed (+0x88) costs 100 points
/// of field_a8 and is zeroed, then the move is applied (0x403610 on the vector at +8 with the
/// heading at +0x70); 1 when it moved, else 0.
pub unsafe extern "thiscall" fn step_toward(this: *mut u8) -> u32 {
    unsafe {
        let dx = rd::<f64>(this, 0x78) - rd::<f64>(this, 0x10);
        let dy = rd::<f64>(this, 0x80) - rd::<f64>(this, 0x18);
        let d = (dx * dx + dy * dy).sqrt().abs();
        let app: *const u8 = rd(this, 0x94);
        if !(rd::<f64>(app, 0xc0) > d) {
            return 0;
        }
        let sp: f64 = rd(this, 0x88);
        if !(sp == 0.0 || sp.is_nan()) {
            wr(this, 0xa8, rd::<i32>(this, 0xa8).wrapping_sub(100));
            wr(this, 0x88, 0u32);
            wr(this, 0x8c, 0u32);
        }
        let mut tmp = [0f64; 3];
        let t = tmp.as_mut_ptr() as *mut u8;
        orig::thiscall2(0x0040_3610, this.add(8), t as u32, this.add(0x70) as u32);
        orig::thiscall0(0x0041_e110, t);
    }
    1
}

/// 0x00417300 (thiscall, ret 8): places this sprite so its scaled hot spot (field_2c,
/// field_30 times the scale at +0xf8, rounded) is at (x, y), marking the old and new
/// rectangles dirty and telling the listener field_18 (vfunc_14(this, 2, old, new)).
pub unsafe extern "thiscall" fn place_scaled(this: *mut u8, x: i32, y: i32) {
    unsafe {
        let mut old = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(this, 0x30));
        get(this, old.as_mut_ptr());
        let scr: *mut u8 = rd(this, 0x8c);
        if !scr.is_null() {
            mark_dirty(scr, old.as_mut_ptr(), 0);
        }
        let s: f64 = rd(this, 0xf8);
        let hx = (rd::<i32>(this, 0x2c) as f64 * s + 0.5) as i32;
        wr(this, 0x1c, x.wrapping_sub(hx));
        let hy = (rd::<i32>(this, 0x30) as f64 * s + 0.5) as i32;
        wr(this, 0x20, y.wrapping_sub(hy));
        let mut new = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(this, 0x30));
        get(this, new.as_mut_ptr());
        let scr: *mut u8 = rd(this, 0x8c);
        if !scr.is_null() {
            mark_dirty(scr, new.as_mut_ptr(), 0);
        }
        let l: *mut u8 = rd(this, 0x18);
        if !l.is_null() {
            let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, *mut i32, *mut i32) -> u32 = transmute(vfn(l, 0x14));
            f(l, this, 2, old.as_mut_ptr(), new.as_mut_ptr());
        }
    }
}

/// 0x0041a210 (thiscall, ret 8): scrolls this view by (dx, dy) unless the bitmap (field_04)
/// exactly fits the view rect field_0c and neither scroll flag (field_5c, field_60) is set:
/// moves the origin (field_14/18), clears field_64, re-lays out (0x419ba0) and redraws
/// (0x41a1f0).
pub unsafe extern "thiscall" fn scroll_by(this: *mut u8, dx: i32, dy: i32) -> u32 {
    unsafe {
        let bmp: *const u8 = rd(this, 4);
        if bmp.is_null() || (dx == 0 && dy == 0) {
            return 0;
        }
        let mut t = [0i32; 4];
        let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        set(t.as_mut_ptr(), 0, 0, rd(bmp, 0x14), rd(bmp, 0x18));
        let r: *const i32 = rd(this, 0x0c);
        if t[2] - t[0] == *r.add(2) - *r
            && t[3] - t[1] == *r.add(3) - *r.add(1)
            && rd::<u32>(this, 0x5c) == 0
            && rd::<u32>(this, 0x60) == 0
        {
            return 0;
        }
        wr(this, 0x14, rd::<i32>(this, 0x14).wrapping_add(dx));
        wr(this, 0x18, rd::<i32>(this, 0x18).wrapping_add(dy));
        wr(this, 0x64, 0u32);
        orig::thiscall0(0x0041_9ba0, this);
        orig::thiscall0(0x0041_a1f0, this)
    }
}

// --- batch 29 --------------------------------------------------------------------------

/// 0x004171a0 (thiscall, ret 4): this scaled sprite's screen rectangle into `out`: position
/// (field_1c, field_20) plus the current frame's size (field_74 + 4) times the scale
/// (+0xf8), rounded.
pub unsafe extern "thiscall" fn scaled_sprite_rect(this: *mut u8, out: *mut i32) {
    unsafe {
        if out.is_null() {
            return;
        }
        *out = rd(this, 0x1c);
        *out.add(1) = rd(this, 0x20);
        let s: f64 = rd(this, 0xf8);
        let f: *const u8 = rd(this, 0x74);
        let r = f.add(4) as *const i32;
        *out.add(2) = (((*r.add(2)).wrapping_sub(*r) as f64 * s + 0.5) as i32).wrapping_add(*out);
        let f: *const u8 = rd(this, 0x74);
        let r = f.add(4) as *const i32;
        *out.add(3) = (((*r.add(3)).wrapping_sub(*r.add(1)) as f64 * s + 0.5) as i32).wrapping_add(*out.add(1));
    }
}

/// 0x004026f0 (thiscall, ret 4): shows the compass frame for heading `h` (0..8) through
/// 0x4027a0 (resource ids 0x9b..0xa2, 0 for 8); other values do nothing.
pub unsafe extern "thiscall" fn compass_heading(this: *mut u8, h: u32) -> u32 {
    const ID: [u32; 9] = [0x9b, 0xa1, 0xa0, 0x9f, 0x9e, 0x9c, 0xa2, 0x9d, 0];
    match ID.get(h as usize) {
        Some(&id) => unsafe { orig::thiscall1(0x0040_27a0, this, id) },
        None => h,
    }
}

/// 0x0040c250 (thiscall): like `nearest_object`, over the objects iterated with 0x40b930 /
/// 0x40b950 whose kind (+0x28) is 0..4.
pub unsafe extern "thiscall" fn nearest_animal(this: *mut u8) -> *mut u8 {
    unsafe {
        let mut best = 100000.0f64;
        let mut found: *mut u8 = core::ptr::null_mut();
        let mut o = orig::thiscall0(0x0040_b930, this) as *mut u8;
        while !o.is_null() {
            let k: i32 = rd(o, 0x28);
            if (0..=4).contains(&k) {
                let v: *const u8 = rd(this, 0x9c);
                let dx = rd::<f64>(o, 0x10) - rd::<f64>(v, 0x10);
                let dy = rd::<f64>(o, 0x18) - rd::<f64>(v, 0x18);
                let d = (dx * dx + dy * dy).sqrt();
                if d < best || d.is_nan() || best.is_nan() {
                    best = d;
                    found = o;
                }
            }
            o = orig::thiscall0(0x0040_b950, this) as *mut u8;
        }
        found
    }
}

/// 0x0040c6e0 (thiscall, ret 12): constructor: base 0x41f400, vtable 0x4418f8, app `a` in
/// field_40, `b` in field_44, `c` in field_3c, field_48 = 0x44, field_38 = 1, field_4c = 3,
/// the rest cleared, then 0x40ca00.
pub unsafe extern "thiscall" fn ctor_40c6e0(this: *mut u8, a: u32, b: u32, c: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_f400, this);
        wr(this, 0x40, a);
        wr(this, 0x3c, c);
        wr(this, 0x44, b);
        wr(this, 0x48, 0x44u32);
        wr(this, 0, 0x0044_18f8u32);
        for o in [0x2c, 0x30, 0x34, 4, 0x10, 0x14, 0x24, 0x28, 0x54, 0x58, 0x70, 0x7c, 0x78, 0x5c, 0x80, 0x0c, 0x50, 8] {
            wr(this, o, 0u32);
        }
        wr(this, 0x38, 1u32);
        wr(this, 0x4c, 3u32);
        orig::thiscall0(0x0040_ca00, this);
    }
    this
}

/// 0x004104d0 (thiscall): opens the panel at field_48 (created with 0x40ec30 like
/// `open_413ac0`), shows it, sets its view indicator (+0xa0) from the hunter's state
/// (app field_40 -> field_04 -> +0xb8) and repaints it.
pub unsafe extern "thiscall" fn open_4104d0(this: *mut u8) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x48) == 0 {
            let p = orig::cdecl1(0x0043_31a5, 0xa4) as *mut u8;
            let o = if p.is_null() {
                0
            } else {
                let app: *const u8 = rd(this, 0x40);
                ctor_40ec30(p, rd(app, 0x80), this as u32, rd(app, 0xa8), rd(app, 0x128)) as u32
            };
            wr(this, 0x48, o);
        }
        orig::thiscall1(0x0043_5daa, rd(this, 0x48), 1);
        let p: *const u8 = rd(this, 0x48);
        let app: *const u8 = rd(this, 0x40);
        let h: *const u8 = rd(app, 4);
        show_view_state(rd(p, 0xa0), rd(h, 0xb8));
        let p: *const u8 = rd(this, 0x48);
        let update: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3a04));
        update(rd(p, 0x1c))
    }
}

/// 0x0040ece0 (thiscall): panel destructor: vtable 0x441b40, deletes the children at
/// +0x90, +0x8c, +0x94, +0xa0, +0x98, +0x9c, then base 0x41a4a0.
pub unsafe extern "thiscall" fn dtor_40ece0(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_1b40u32);
        for o in [0x90, 0x8c, 0x94, 0xa0, 0x98, 0x9c] {
            let p: *mut u8 = rd(this, o);
            if !p.is_null() {
                vdelete(p);
            }
        }
        dtor_41a4a0(this)
    }
}

// --- batch 30 --------------------------------------------------------------------------

/// 0x00412590 (thiscall): panel destructor: vtable 0x441e88, deletes the children at
/// +0x90, +0x8c, +0x98, +0x94, +0x9c, +0xa0, then base 0x41a4a0.
pub unsafe extern "thiscall" fn dtor_412590(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_1e88u32);
        for o in [0x90, 0x8c, 0x98, 0x94, 0x9c, 0xa0] {
            let p: *mut u8 = rd(this, o);
            if !p.is_null() {
                vdelete(p);
            }
        }
        dtor_41a4a0(this)
    }
}

/// 0x00417250 (thiscall, ret 8): sets this sprite's scale (double, ignored when below 0):
/// stores it at +0xf8, re-applies the frame size (0x4173b0 with vfunc_94 and vfunc_98),
/// marks the old and new rectangles dirty and tells the listener field_18.
pub unsafe extern "thiscall" fn set_scale(this: *mut u8, scale: f64) {
    unsafe {
        let mut old = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(this, 0x30));
        get(this, old.as_mut_ptr());
        let scr: *mut u8 = rd(this, 0x8c);
        if !scr.is_null() {
            mark_dirty(scr, old.as_mut_ptr(), 0);
        }
        if !(scale >= 0.0) {
            return;
        }
        let f98: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x98));
        let b = f98(this);
        let f94: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x94));
        let a = f94(this);
        wr(this, 0xf8, scale);
        orig::thiscall2(0x0041_73b0, this, a, b);
        let mut new = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(this, 0x30));
        get(this, new.as_mut_ptr());
        let scr: *mut u8 = rd(this, 0x8c);
        if !scr.is_null() {
            mark_dirty(scr, new.as_mut_ptr(), 0);
        }
        let l: *mut u8 = rd(this, 0x18);
        if !l.is_null() {
            let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, *mut i32, *mut i32) -> u32 = transmute(vfn(l, 0x14));
            f(l, this, 2, old.as_mut_ptr(), new.as_mut_ptr());
        }
    }
}

/// 0x00419a20 (thiscall, ret 4): sets this view's rectangle field_0c to `rc` (allocating it
/// on first use), re-lays out (0x419ba0), clears field_64, copies the rect into 98..a4 and
/// sets it as the clipper's clip list (field_74 SetClipList(+0x78)).
pub unsafe extern "thiscall" fn set_view_rect(this: *mut u8, rc: u32) -> u32 {
    unsafe {
        let copy: unsafe extern "system" fn(u32, u32) -> i32 = transmute(orig::import(0x0045_39ec));
        let cur: u32 = rd(this, 0x0c);
        if cur != 0 {
            copy(cur, rc);
        } else {
            let p = orig::cdecl1(0x0043_31a5, 0x10);
            if p != 0 {
                copy(p, rc);
            }
            wr(this, 0x0c, p);
        }
        orig::thiscall0(0x0041_9ba0, this);
        wr(this, 0x64, 0u32);
        let r: *const u32 = rd(this, 0x0c);
        wr(this, 0x98, *r);
        wr(this, 0xa0, *r.add(2));
        wr(this, 0x9c, *r.add(1));
        wr(this, 0xa4, *r.add(3));
        let cl: *mut u8 = rd(this, 0x74);
        let set: unsafe extern "system" fn(*mut u8, *mut u8, u32) -> u32 = transmute(vfn(cl, 0x1c));
        set(cl, this.add(0x78), 0)
    }
}

/// 0x00414130 (thiscall): closes this dialog: hides it (field_3c = 0), resumes the hunt
/// (app field_40 -> field_08, 0x40b4c0), deletes field_68, shows the mouse cursor again and
/// frees it (ClipCursor(NULL)), resets the two buttons of field_48 (0x41fb00(0) when set),
/// 0x416e90 on the app's +0xac, deletes field_54 and field_58 and runs 0x413b60; returns 1.
pub unsafe extern "thiscall" fn close_414130(this: *mut u8) -> u32 {
    unsafe {
        orig::thiscall1(0x0043_5daa, this, 0);
        wr(this, 0x3c, 0u32);
        let app: *const u8 = rd(this, 0x40);
        orig::thiscall0(0x0040_b4c0, rd(app, 8));
        let p: *mut u8 = rd(this, 0x68);
        if !p.is_null() {
            vdelete(p);
        }
        wr(this, 0x68, 0u32);
        let show: unsafe extern "system" fn(i32) -> i32 = transmute(orig::import(0x0045_39f4));
        while show(1) < 0 {}
        let clip: unsafe extern "system" fn(u32) -> i32 = transmute(orig::import(0x0045_39f8));
        clip(0);
        for o in [0x98, 0x94] {
            let w: *const u8 = rd(this, 0x48);
            let b: *mut u8 = rd(w, o);
            if rd::<u32>(b, 0x7c) != 0 {
                orig::thiscall1(0x0041_fb00, b, 0);
            }
        }
        let app: *mut u8 = rd(this, 0x40);
        orig::thiscall0(0x0041_6e90, app.add(0xac));
        for o in [0x54, 0x58] {
            let p: *mut u8 = rd(this, o);
            if !p.is_null() {
                vdelete(p);
            }
            wr(this, o, 0u32);
        }
        orig::thiscall0(0x0041_3b60, this);
    }
    1
}

/// 0x0041d990 (thiscall, ret 4): DirectDraw error hook left from a stripped switch: hands
/// `hr` back, remapped by 0x7789fe84 between DDERR codes 0x88760168 and 0x88760190.
pub unsafe extern "thiscall" fn dd_error(_this: *mut u8, hr: i32) -> i32 {
    if (0x8876_0168u32 as i32) < hr && hr < (0x8876_0190u32 as i32) {
        hr.wrapping_add(0x7789_fe84)
    } else {
        hr
    }
}

// --- batch 31 --------------------------------------------------------------------------

/// 0x00407d30 (thiscall, ret 16): with `chance` percent odds, plays ambient sound `id` from
/// the sound bank field_128 with a random pan (+-10000, 0x419240), a random cut of up to
/// 1000 (0x4192a0) and the default settings (0x419140, 0x419300(0)); 1 when played.
pub unsafe extern "thiscall" fn ambient_sound(this: *mut u8, id: u32, chance: i32, _c: u32, _d: u32) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x128) == 0 || crt_rand() % 100 >= chance {
            return 0;
        }
        orig::thiscall1(0x0041_9140, rd(this, 0x128), id);
        orig::thiscall2(0x0041_9300, rd(this, 0x128), id, 0);
        let mut pan = crt_rand() % 10000;
        if crt_rand() % 2 != 0 {
            pan = -pan;
        }
        orig::thiscall2(0x0041_9240, rd(this, 0x128), id, pan as u32);
        let cut = -(crt_rand() % 1000);
        orig::thiscall2(0x0041_92a0, rd(this, 0x128), id, cut as u32);
        orig::thiscall2(0x0041_9030, rd(this, 0x128), id, 0);
    }
    1
}

/// 0x00418270 (thiscall, ret 8): pixel-exact hit test: (x, y) is inside the sprite's
/// rectangle (0x417ee0) and, with a mask bitmap (field_84 -> field_10), the frame's pixel there
/// (mirrored when flipped, field_7c / field_80) is not the transparent colour.
pub unsafe extern "thiscall" fn hit_test(this: *mut u8, x: i32, y: i32) -> u32 {
    unsafe {
        let mut rc = [0i32; 4];
        sprite_rect(this, rc.as_mut_ptr());
        let inside: unsafe extern "system" fn(*const i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a40));
        if inside(rc.as_ptr(), x, y) == 0 || rd::<u32>(this, 0x74) == 0 {
            return 0;
        }
        let mut dx = x.wrapping_sub(rc[0]);
        let mut dy = y.wrapping_sub(rc[1]);
        if rd::<u32>(this, 0x7c) != 0 {
            dx = rc[2].wrapping_sub(dx).wrapping_sub(rc[0]);
        }
        if rd::<u32>(this, 0x80) != 0 {
            dy = rc[3].wrapping_sub(dy).wrapping_sub(rc[1]);
        }
        let m: *const u8 = rd(this, 0x84);
        let bmp: *mut u8 = rd(m, 0x10);
        if bmp.is_null() {
            return 0;
        }
        let f: *const u8 = rd(this, 0x74);
        let px = image_pixel(bmp, rd(f, 0x14), dx, dy);
        let m: *const u8 = rd(this, 0x84);
        let bmp: *const u8 = rd(m, 0x10);
        (px != rd::<i32>(bmp, 0x30)) as u32
    }
}

/// 0x00406060 (thiscall): application destructor: vtable 0x441590, deletes the sound bank
/// (+0x128) and +0x130, then destroys the CString at +0x198, +0x150 (0x41ea00), the list at
/// +0xfc, the sprite lists at +0xd4 and +0xac (0x416e30), then base 0x41e950.
pub unsafe extern "thiscall" fn dtor_app_406060(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_1590u32);
        for o in [0x128, 0x130] {
            let p: *mut u8 = rd(this, o);
            if !p.is_null() {
                vdelete(p);
            }
        }
        orig::thiscall0(0x0043_61d2, this.add(0x198));
        orig::thiscall0(0x0041_ea00, this.add(0x150));
        orig::thiscall0(0x0043_1832, this.add(0xfc));
        orig::thiscall0(0x0041_6e30, this.add(0xd4));
        orig::thiscall0(0x0041_6e30, this.add(0xac));
        orig::thiscall0(0x0041_e950, this)
    }
}

/// 0x0040ea20 (thiscall): closes this dialog like `close_414130`, for the hunt screen at
/// field_48: buttons at field_3c +0xa4/+0xa8, 0x40c6b0 on the hunt's field_04, then
/// 0x40e6a0; returns 1.
pub unsafe extern "thiscall" fn close_40ea20(this: *mut u8) -> u32 {
    unsafe {
        orig::thiscall1(0x0043_5daa, this, 0);
        wr(this, 0x40, 0u32);
        let h: *const u8 = rd(this, 0x48);
        orig::thiscall0(0x0040_b4c0, rd(h, 8));
        let p: *mut u8 = rd(this, 0x5c);
        if !p.is_null() {
            vdelete(p);
        }
        wr(this, 0x5c, 0u32);
        let show: unsafe extern "system" fn(i32) -> i32 = transmute(orig::import(0x0045_39f4));
        while show(1) < 0 {}
        let clip: unsafe extern "system" fn(u32) -> i32 = transmute(orig::import(0x0045_39f8));
        clip(0);
        for o in [0xa4, 0xa8] {
            let w: *const u8 = rd(this, 0x3c);
            let b: *mut u8 = rd(w, o);
            if rd::<u32>(b, 0x7c) != 0 {
                orig::thiscall1(0x0041_fb00, b, 0);
            }
        }
        let h: *const u8 = rd(this, 0x48);
        orig::thiscall0(0x0040_c6b0, rd(h, 4));
        let h: *mut u8 = rd(this, 0x48);
        orig::thiscall0(0x0041_6e90, h.add(0xac));
        for o in [0x54, 0x50] {
            let p: *mut u8 = rd(this, o);
            if !p.is_null() {
                vdelete(p);
            }
            wr(this, o, 0u32);
        }
        orig::thiscall0(0x0040_e6a0, this);
    }
    1
}

/// 0x004106c0 (thiscall, ret 12): constructor: base `ctor_40c6e0(a, b, c)`, vtable 0x441d20,
/// fields cleared, field_48/4c = 0x33/0x34, field_34 = 1, field_70/74 = 1000/0x3e800000,
/// field_88 = -1, then 0x410820.
pub unsafe extern "thiscall" fn ctor_4106c0(this: *mut u8, a: u32, b: u32, c: u32) -> *mut u8 {
    unsafe {
        ctor_40c6e0(this, a, b, c);
        for o in [0xa0, 0x7c, 0x80, 0x84, 0x8c, 0x94, 0x98, 0x9c, 0x90] {
            wr(this, o, 0u32);
        }
        wr(this, 0x48, 0x33u32);
        wr(this, 0x4c, 0x34u32);
        wr(this, 0, 0x0044_1d20u32);
        wr(this, 0x34, 1u32);
        wr(this, 0x70, 0x3e8u32);
        wr(this, 0x74, 0x3e80_0000u32);
        wr(this, 0x88, u32::MAX);
        orig::thiscall0(0x0041_0820, this);
    }
    this
}

// --- batch 32 --------------------------------------------------------------------------

/// 0x0041c7f0 (thiscall, ret 8): loads bitmap resource `id` from `module` into a new DIB at
/// field_04 (deleting the old one; vfunc_5c(id, module)) when it is an RT_BITMAP; when it is
/// only a "PCX" resource field_04 is cleared instead; 1 when loaded.
pub unsafe extern "thiscall" fn load_bitmap_res(this: *mut u8, id: u32, module: u32) -> u32 {
    unsafe {
        let old: *mut u8 = rd(this, 4);
        if !old.is_null() {
            vdelete(old);
        }
        let find: unsafe extern "system" fn(u32, u32, u32) -> u32 = transmute(orig::import(0x0045_3878));
        let name = id & 0xffff;
        if find(module, name, 2) != 0 {
            let p = orig::cdecl1(0x0043_31a5, 0x18) as *mut u8;
            let d = if p.is_null() { p } else { ctor_41ffd0(p) };
            wr(this, 4, d as u32);
            if !d.is_null() {
                let f: unsafe extern "thiscall" fn(*mut u8, u32, u32) -> u32 = transmute(vfn(d, 0x5c));
                f(d, id, module);
            }
            return 1;
        }
        if find(module, name, 0x0044_b5d8) != 0 {
            wr(this, 4, 0u32);
        }
        0
    }
}

/// 0x00411860 (thiscall, ret 12): constructor: `ctor_40c6e0(a, b, c)`, vtable 0x441e38,
/// field_48/4c = 0x44/3, field_70/74 = 1000/0x3f800000, field_88 = -1, the rest cleared,
/// then 0x4119c0.
pub unsafe extern "thiscall" fn ctor_411860(this: *mut u8, a: u32, b: u32, c: u32) -> *mut u8 {
    unsafe {
        ctor_40c6e0(this, a, b, c);
        for o in [0x8c, 0x90, 0x34, 0xa4, 0x7c, 0x80, 0x84, 0x94, 0x98, 0x9c, 0xa0] {
            wr(this, o, 0u32);
        }
        wr(this, 0x48, 0x44u32);
        wr(this, 0, 0x0044_1e38u32);
        wr(this, 0x70, 0x3e8u32);
        wr(this, 0x74, 0x3f80_0000u32);
        wr(this, 0x88, u32::MAX);
        wr(this, 0x4c, 3u32);
        orig::thiscall0(0x0041_19c0, this);
    }
    this
}

/// 0x00401290 (thiscall, ret 12): constructor: `ctor_40c6e0(a, b, c)`, vtable 0x441120,
/// field_48/4c = 0x36/0x127, field_34 = 2, field_70/74 = 1000/0x40a00000, field_88 = -1,
/// the rest cleared, then 0x401400.
pub unsafe extern "thiscall" fn ctor_401290(this: *mut u8, a: u32, b: u32, c: u32) -> *mut u8 {
    unsafe {
        ctor_40c6e0(this, a, b, c);
        for o in [0x8c, 0x90, 0xa0, 0x7c, 0x80, 0x84, 0x94, 0x98, 0x9c, 0x10] {
            wr(this, o, 0u32);
        }
        wr(this, 0x48, 0x36u32);
        wr(this, 0, 0x0044_1120u32);
        wr(this, 0x34, 2u32);
        wr(this, 0x70, 0x3e8u32);
        wr(this, 0x74, 0x40a0_0000u32);
        wr(this, 0x88, u32::MAX);
        wr(this, 0x4c, 0x127u32);
        orig::thiscall0(0x0040_1400, this);
    }
    this
}

/// 0x004021e0 (thiscall): panel destructor: vtable 0x441170, deletes the children at
/// +0x8c..+0xa4, then base 0x41a4a0.
pub unsafe extern "thiscall" fn dtor_4021e0(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_1170u32);
        for o in [0x8c, 0x90, 0x94, 0x98, 0x9c, 0xa0, 0xa4] {
            let p: *mut u8 = rd(this, o);
            if !p.is_null() {
                vdelete(p);
            }
        }
        dtor_41a4a0(this)
    }
}

/// 0x0041b380 (thiscall, ret 28): sets up a button window: owner `owner`, sprite `sprite`
/// (flagged +0xd8, placed at rect field_4c), field_48 = `a`, then creates "SButton Window"
/// (WS_CHILD, plus WS_GROUP when `group`) in `parent` with id `id`; `extra` goes to field_68
/// when non-zero, field_3c = 0; 1 on success.
pub unsafe extern "thiscall" fn setup_button(this: *mut u8, a: u32, owner: u32, sprite: *mut u8, parent: u32, id: u32, extra: u32, group: u32) -> u32 {
    unsafe {
        if owner == 0 || sprite.is_null() {
            return 0;
        }
        wr(this, 0x40, owner);
        wr(this, 0x44, sprite as u32);
        wr(sprite, 0xd8, 1u32);
        let sp: *mut u8 = rd(this, 0x44);
        let place: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(sp, 0x30));
        place(sp, rd(this, 0x4c));
        let style = if group != 0 { 0x4002_0000 } else { 0x4000_0000 };
        wr(this, 0x48, a);
        let mut cursor = *(0x0044_f710usize as *const u32);
        if cursor == 0 {
            let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
            let load: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3a44));
            cursor = load(rd(state(), 8), 0x7f00);
        }
        let reg: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(0x0043_435eusize);
        let class = reg(3, cursor, 0, 0);
        let create: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32, u32, u32) -> u32 = transmute(0x0043_3d4busize);
        if create(this, class, 0x0044_b5ac, style, rd(this, 0x4c), parent, id, 0) == 0 {
            return 0;
        }
        if extra != 0 {
            wr(this, 0x68, extra);
        }
        wr(this, 0x3c, 0u32);
    }
    1
}

// --- batch 33 --------------------------------------------------------------------------

/// 0x0040ace0 (thiscall): resets the hunter for a new hunt: position (+0x10/+0x18) and
/// target (+0x78/+0x80) at (0, 5000), heading (+0x40) (0, 1), range band for 1600, stamina
/// field_a4 = 100 (+30 with 0x40b620) and field_a8 = 200 (-40 with 0x40b5e0, -30 with
/// 0x40b600), the rest cleared, start time (timeGetTime) in field_bc.
pub unsafe extern "thiscall" fn reset_hunter(this: *mut u8) {
    unsafe {
        for o in [0xc0, 0xc4, 0xa0, 0x10, 0x18, 0x78, 0x80, 0x40, 0x48, 0x44] {
            wr(this, o, 0u32);
        }
        for o in [0x14, 0x1c, 0x7c, 0x84] {
            wr(this, o, 0x40b3_8800u32);
        }
        wr(this, 0x4c, 0x3ff0_0000u32);
        set_range_band(this, 0x640);
        wr(this, 0xac, 0u32);
        wr(this, 0xb0, 0u32);
        wr(this, 0xa4, 100u32);
        wr(this, 0xa8, 200u32);
        wr(this, 0xb4, 0u32);
        wr(this, 0xb8, 0u32);
        if orig::thiscall0(0x0040_b5e0, this) != 0 {
            wr(this, 0xa8, rd::<i32>(this, 0xa8) - 40);
        }
        if orig::thiscall0(0x0040_b600, this) != 0 {
            wr(this, 0xa8, rd::<i32>(this, 0xa8) - 30);
        }
        if orig::thiscall0(0x0040_b620, this) != 0 {
            wr(this, 0xa4, rd::<i32>(this, 0xa4) + 30);
        }
        let now: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3ab0));
        wr(this, 0xbc, now());
    }
}

/// 0x0041aa00 (thiscall): runs this window modally: shows it, then pumps messages
/// (PeekMessage, GetMessage, Translate, Dispatch) while field_80 is set (WM_QUIT ends it with
/// result 3), hides it and repaints the owner; returns the result field_88.
pub unsafe extern "thiscall" fn run_modal(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0x88, 0u32);
        wr(this, 0x80, 1u32);
        orig::thiscall1(0x0043_5daa, this, 5);
        let update: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3a04));
        update(rd(this, 0x1c));
        orig::thiscall0(0x0043_5e13, this);
        let peek: unsafe extern "system" fn(*mut u32, u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a1c));
        let get: unsafe extern "system" fn(*mut u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a20));
        let translate: unsafe extern "system" fn(*const u32) -> i32 = transmute(orig::import(0x0045_3a24));
        let dispatch: unsafe extern "system" fn(*const u32) -> i32 = transmute(orig::import(0x0045_3a28));
        let mut msg = [0u32; 7];
        while rd::<u32>(this, 0x80) != 0 {
            if peek(msg.as_mut_ptr(), 0, 0, 0, 0) != 0 {
                if get(msg.as_mut_ptr(), 0, 0, 0) == 0 {
                    wr(this, 0x80, 0u32);
                    wr(this, 0x88, 3u32);
                }
                translate(msg.as_ptr());
                dispatch(msg.as_ptr());
            }
        }
        orig::thiscall1(0x0043_5daa, this, 0);
        orig::thiscall0(0x0043_5e13, owner_wnd(this) as *mut u8);
        rd(this, 0x88)
    }
}

/// 0x0041bfd0 (thiscall): surface destructor: vtable 0x4427c8; detaches and releases the
/// attached pair (field_30: DeleteAttachedSurface on field_08, release +0x34/+0x38), releases
/// field_08 and field_04 unless they are borrowed (flags field_28 & 0x204), clears the fields,
/// updates the global surface count/bytes (0x44f708/0x44f70c), then base 0x420f30.
pub unsafe extern "thiscall" fn dtor_surface(this: *mut u8) -> u32 {
    unsafe {
        let release = |p: *mut u8| {
            let f: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(p, 8));
            f(p);
        };
        wr(this, 0, 0x0044_27c8u32);
        if rd::<u32>(this, 0x30) != 0 {
            let s: *mut u8 = rd(this, 8);
            let del: unsafe extern "system" fn(*mut u8, u32, u32) -> u32 = transmute(vfn(s, 0x20));
            del(s, 0, 0);
            release(rd(this, 0x34));
            release(rd(this, 0x38));
        }
        if rd::<u32>(this, 0x28) & 0x204 == 0 {
            for o in [8, 4] {
                let p: *mut u8 = rd(this, o);
                if !p.is_null() {
                    release(p);
                }
            }
        }
        for o in [0x0c, 0x24, 4, 8, 0x34, 0x38, 0x30] {
            wr(this, o, 0u32);
        }
        let count = 0x0044_f708usize as *mut i32;
        *count -= 1;
        let bytes = 0x0044_f70cusize as *mut i32;
        *bytes -= rd::<i32>(this, 0x18).wrapping_mul(rd(this, 0x1c));
        orig::thiscall0(0x0042_0f30, this)
    }
}

/// 0x0040a6e0 (thiscall): creates the full-screen "Deer Hunter" window: a black brush
/// (CBrush 0x4381ab), cursor resource 0x68, the screen size (GetSystemMetrics), a class from
/// AfxRegisterWndClass and CreateEx(WS_EX_TOPMOST, WS_POPUP | WS_VISIBLE) via 0x41f0e0.
pub unsafe extern "thiscall" fn create_main_window(this: *mut u8) -> u32 {
    unsafe {
        let mut brush = [0u32; 2];
        orig::thiscall1(0x0043_81ab, brush.as_mut_ptr() as *mut u8, 0);
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let load: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3a44));
        let cursor = load(rd(state(), 8), 0x68);
        let metric: unsafe extern "system" fn(i32) -> i32 = transmute(orig::import(0x0045_3a00));
        let cy = metric(1);
        let cx = metric(0);
        let rc: [i32; 4] = [0, 0, cx, cy];
        let hbr = if cx != 0 { brush[1] } else { 0 };
        let reg: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(0x0043_435eusize);
        let class = reg(3, cursor, hbr, 0);
        let create: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, *const i32, u32, u32, u32) -> u32 = transmute(0x0041_f0e0usize);
        let r = create(this, 8, class, 0x0044_b240, 0x9000_0000, rc.as_ptr(), 0, 0, 0);
        brush[0] = 0x0044_3eb4;
        orig::thiscall0(0x0043_8195, brush.as_mut_ptr() as *mut u8);
        r
    }
}

/// 0x0040c930 (thiscall): advances this animal's state machine (field_2c): states 1..6 run
/// vfunc_18/2c/28/24/20/1c and then the timer at field_0c (0x416210); state 0 removes it from
/// the scene once (field_30): dirty rect to the app's listener (+0xf0 vfunc_14) and the
/// sprite taken off the app's list (+0xd4).
pub unsafe extern "thiscall" fn animal_tick(this: *mut u8) -> u32 {
    unsafe {
        let st: u32 = rd(this, 0x2c);
        let slot = match st {
            0 => {
                if rd::<u32>(this, 0x30) == 0 {
                    return 0;
                }
                wr(this, 0x2c, 0u32);
                let mut rc = [0i32; 4];
                let s: *mut u8 = rd(this, 4);
                let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(s, 0x30));
                get(s, rc.as_mut_ptr());
                let app: *mut u8 = rd(this, 0x40);
                let l = app.add(0xf0);
                let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut i32, u32) -> u32 = transmute(vfn(l, 0x14));
                f(l, 0, 4, rc.as_mut_ptr(), 0);
                let app: *mut u8 = rd(this, 0x40);
                remove_sprite(app.add(0xd4), rd(this, 4));
                wr(this, 0x30, 0u32);
                return 0;
            }
            1 => 0x18,
            2 => 0x2c,
            3 => 0x28,
            4 => 0x24,
            5 => 0x20,
            6 => 0x1c,
            _ => return st,
        };
        let f: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, slot));
        let r = f(this);
        let t: *mut u8 = rd(this, 0x0c);
        if t.is_null() {
            return r;
        }
        orig::thiscall0(0x0041_6210, t)
    }
}

// --- batch 34 --------------------------------------------------------------------------

/// 0x0040e5d0 (thiscall): opens the compass panel at field_3c (created with 0x4027d0 from
/// the hunt screen field_48: its +0x80, this, +0xa8, +0x128), points its view indicator
/// (+0xb4) at the hunter's relative direction (0x40c220) and its compass (+0xb0) at the
/// wind heading (hunter -> field_9c -> +0x68), then shows and repaints it.
pub unsafe extern "thiscall" fn open_compass(this: *mut u8) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x3c) == 0 {
            let p = orig::cdecl1(0x0043_31a5, 0xbc) as *mut u8;
            let o = if p.is_null() {
                0
            } else {
                let h: *const u8 = rd(this, 0x48);
                ctor_4027d0(p, rd(h, 0x80), this as u32, rd(h, 0xa8), rd(h, 0x128)) as u32
            };
            wr(this, 0x3c, o);
        }
        let h: *const u8 = rd(this, 0x48);
        let p: *const u8 = rd(this, 0x3c);
        let ind: *mut u8 = rd(p, 0xb4);
        let dir = orig::thiscall0(0x0040_c220, rd(h, 4));
        show_view_state(ind, dir);
        let p: *const u8 = rd(this, 0x3c);
        let h: *const u8 = rd(this, 0x48);
        let hunter: *const u8 = rd(h, 4);
        let w: *const u8 = rd(hunter, 0x9c);
        compass_heading(rd(p, 0xb0), rd(w, 0x68));
        orig::thiscall1(0x0043_5daa, rd(this, 0x3c), 1);
        let p: *const u8 = rd(this, 0x3c);
        let update: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3a04));
        update(rd(p, 0x1c))
    }
}

/// 0x00418130 (thiscall, ret 4): shows frame `n` of this sprite (from the frame list at
/// +0x58, when it has frames, field_64): the frame goes to field_74; when it changes
/// (field_78) the hot spot (frame +0x18/+0x1c) is taken over, the old and new rectangles are
/// marked dirty and the listener field_18 is told; 1 on success.
pub unsafe extern "thiscall" fn show_frame(this: *mut u8, n: i32) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x64) == 0 || n < 0 {
            return 0;
        }
        let node = orig::thiscall1(0x0043_1947, this.add(0x58), n as u32) as *const u8;
        if node.is_null() {
            return 0;
        }
        let mut old = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(this, 0x30));
        get(this, old.as_mut_ptr());
        let scr: *mut u8 = rd(this, 0x8c);
        if !scr.is_null() {
            mark_dirty(scr, old.as_mut_ptr(), 0);
        }
        wr(this, 0x74, rd::<u32>(node, 8));
        if rd::<i32>(this, 0x78) != n {
            let f: *const u8 = rd(this, 0x74);
            wr(this, 0x78, n);
            wr(this, 0x2c, rd::<u32>(f, 0x18));
            wr(this, 0x30, rd::<u32>(f, 0x1c));
            let mut new = [0i32; 4];
            let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(this, 0x30));
            get(this, new.as_mut_ptr());
            let scr: *mut u8 = rd(this, 0x8c);
            if !scr.is_null() {
                mark_dirty(scr, new.as_mut_ptr(), 0);
            }
            let l: *mut u8 = rd(this, 0x18);
            if !l.is_null() {
                let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, *mut i32, *mut i32) -> u32 = transmute(vfn(l, 0x14));
                f(l, this, 2, old.as_mut_ptr(), new.as_mut_ptr());
            }
        }
    }
    1
}

/// 0x0040a540 (thiscall): saves the hunt options to the registry section "Settings":
/// Weapon (field_1a8: 7 is 2, 0x16 is 1, else 0), Options (bits: 1 tree stand field_19c,
/// 2 cover scent field_1a0, 4 attractant field_1a4), Map (field_20: 0x8b is 3, 0x8d is 1,
/// 0xaa is 2, else 0) and Name (CString field_198), through CWinApp::WriteProfileInt/String.
pub unsafe extern "thiscall" fn save_settings(this: *mut u8) -> u32 {
    unsafe {
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let app: *mut u8 = rd(state(), 4);
        let opts = (if rd::<u32>(this, 0x1a0) != 0 { 2 } else { 0 })
            | (if rd::<u32>(this, 0x1a4) != 0 { 4 } else { 0 })
            | (rd::<u32>(this, 0x19c) != 0) as u32;
        let weapon = match rd::<u32>(this, 0x1a8) {
            7 => 2,
            0x16 => 1,
            _ => 0,
        };
        let map = match rd::<u32>(this, 0x20) {
            0x8b => 3,
            0x8d => 1,
            0xaa => 2,
            _ => 0,
        };
        let section = 0x0044_b220;
        orig::thiscall3(0x0043_9cb2, app, section, 0x0044_b22c, weapon);
        orig::thiscall3(0x0043_9cb2, app, section, 0x0044_b218, opts);
        orig::thiscall3(0x0043_9cb2, app, section, 0x0044_b214, map);
        orig::thiscall3(0x0043_9d27, app, section, 0x0044_b1fc, rd(this, 0x198))
    }
}

/// 0x00410d70 (thiscall): one step of a falling animation: refreshes (vfunc_30), keeps the
/// shadow sprite field_a0 two pixels above its spot, then (after a delay in field_14) drops
/// sprite field_04 by field_28; past y = 500 it lands (shadow frame 1, state 6, delays 3)
/// and the landing area is redrawn (0x4197d0 on its screen).
pub unsafe extern "thiscall" fn fall_step(this: *mut u8) -> u32 {
    unsafe {
        let f30: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x30));
        f30(this);
        let s: *mut u8 = rd(this, 0xa0);
        let f98: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x98));
        let y = f98(s) - 2;
        let f94: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x94));
        let x = f94(s);
        move_sprite_to(rd(this, 0xa0), x, y);
        let d: u32 = rd(this, 0x14);
        if d != 0 {
            wr(this, 0x14, d - 1);
            return d - 1;
        }
        let p: *mut u8 = rd(this, 4);
        let f94: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(p, 0x94));
        let x = f94(p);
        let p: *mut u8 = rd(this, 4);
        let f98: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(p, 0x98));
        let mut y = f98(p).wrapping_add(rd(this, 0x28));
        if y > 500 {
            orig::thiscall1(0x0041_8130, rd(this, 0xa0), 1);
            wr(this, 0x28, 1u32);
            wr(this, 0x18, 1u32);
            wr(this, 0x2c, 6u32);
            wr(this, 0x38, 3u32);
            wr(this, 0x14, 3u32);
            y = 500;
        }
        move_sprite_to(rd(this, 4), x, y);
        let p: *mut u8 = rd(this, 4);
        let mut rc = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(p, 0x30));
        get(p, rc.as_mut_ptr());
        let p: *const u8 = rd(this, 4);
        orig::thiscall2(0x0041_97d0, rd(p, 0x8c), rc.as_mut_ptr() as u32, 0)
    }
}

// --- batch 35 --------------------------------------------------------------------------

/// 0x00416ec0 (thiscall, ret 4): adds `sprite` to this depth-sorted sprite list: tells it
/// the list's screen (vfunc_80(+0x1c)) and inserts it before the first sprite with a depth
/// (vfunc_90) at least its own; appended at the end it is also drawn (dirty rect and the
/// listener's vfunc_14(sprite, 4, rect, 0)) when it has a frame and a listener; 1, or 0
/// for a null sprite.
pub unsafe extern "thiscall" fn add_sprite_sorted(this: *mut u8, sprite: *mut u8) -> u32 {
    unsafe {
        if sprite.is_null() {
            return 0;
        }
        let f80: unsafe extern "thiscall" fn(*mut u8, *mut u8) -> u32 = transmute(vfn(sprite, 0x80));
        f80(sprite, this.add(0x1c));
        let depth = |s: *mut u8| {
            let f: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x90));
            f(s)
        };
        let mut node: *mut u8 = rd(this, 4);
        while !node.is_null() {
            let next: *mut u8 = rd(node, 0);
            if depth(rd(node, 8)) >= depth(sprite) {
                orig::thiscall2(0x0043_18d1, this, node as u32, sprite as u32);
                return 1;
            }
            node = next;
        }
        orig::thiscall1(0x0043_18a8, this, sprite as u32);
        if rd::<u32>(sprite, 0x74) != 0 && rd::<u32>(sprite, 0x18) != 0 {
            let mut rc = [0i32; 4];
            let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(sprite, 0x30));
            get(sprite, rc.as_mut_ptr());
            let scr: *mut u8 = rd(sprite, 0x8c);
            if !scr.is_null() {
                mark_dirty(scr, rc.as_mut_ptr(), 0);
            }
            let l: *mut u8 = rd(sprite, 0x18);
            let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, *mut i32, u32) -> u32 = transmute(vfn(l, 0x14));
            f(l, sprite, 4, rc.as_mut_ptr(), 0);
        }
    }
    1
}

/// 0x00401140 (thiscall): CWinApp::InitInstance: registry key "Sunstorm Interactive",
/// creates the main window (0x40a690 + 0x40a6e0) as m_pMainWnd (field_1c / field_c0) and
/// the game (0x405e30, field_c4), links them and shows the window; returns 1.
pub unsafe extern "thiscall" fn init_instance(this: *mut u8) -> u32 {
    unsafe {
        orig::thiscall1(0x0043_c6ed, this, 0x0044_b0a0);
        let p = orig::cdecl1(0x0043_31a5, 0x40) as *mut u8;
        let w = if p.is_null() { 0 } else { orig::thiscall0(0x0040_a690, p) };
        wr(this, 0xc0, w);
        create_main_window(w as *mut u8);
        wr(this, 0x1c, rd::<u32>(this, 0xc0));
        let p = orig::cdecl1(0x0043_31a5, 0x1b0) as *mut u8;
        let g = if p.is_null() { 0 } else { orig::thiscall0(0x0040_5e30, p) };
        wr(this, 0xc4, g);
        wr(g as *mut u8, 0x6c, rd::<u32>(this, 0xc0));
        let w: *mut u8 = rd(this, 0xc0);
        wr(w, 0x3c, rd::<u32>(this, 0xc4));
        orig::thiscall1(0x0043_5daa, rd(this, 0x1c), 1);
    }
    1
}

/// For the mod's presenter: the game's screen (field_18; 4 is the main menu with the
/// panels it opens) and whether such a panel is open (field_50). (0, false) before the
/// game object exists.
pub fn screen_state() -> (u32, bool) {
    unsafe {
        let g: *const u8 = rd(0x0044_f620 as *const u8, 0xc4);
        if g.is_null() { (0, false) } else { (rd(g, 0x18), rd::<u32>(g, 0x50) != 0) }
    }
}

/// 0x0040bfc0 (thiscall): kind (+0x28, 21..24) of the nearest such object (iterated with
/// 0x40b970 / 0x40b990) within 250 of the hunter view field_9c; 25 when there is none.
pub unsafe extern "thiscall" fn nearest_sign(this: *mut u8) -> i32 {
    unsafe {
        let mut kind = 0x19;
        let mut best: *const u8 = core::ptr::null();
        let mut o = orig::thiscall0(0x0040_b970, this) as *const u8;
        while !o.is_null() {
            let k: i32 = rd(o, 0x28);
            if (0x15..=0x18).contains(&k) {
                let v: *const u8 = rd(this, 0x9c);
                let dist = |p: *const u8| {
                    let dx = rd::<f64>(v, 0x10) - rd::<f64>(p, 0x10);
                    let dy = rd::<f64>(v, 0x18) - rd::<f64>(p, 0x18);
                    (dx * dx + dy * dy).sqrt()
                };
                let d = dist(o);
                if !(d >= 250.0) {
                    let take = if best.is_null() {
                        true
                    } else {
                        let db = dist(best);
                        !(d >= db)
                    };
                    if take {
                        best = o;
                        kind = k;
                    }
                }
            }
            o = orig::thiscall0(0x0040_b990, this) as *const u8;
        }
        kind
    }
}

/// 0x00411770 (thiscall, ret 24): projects a bearing onto the panorama: wraps `angle` into
/// [0, 2pi], sets x = width - width * angle / 2pi (field_48, wrapped when negative), the
/// scale 80 / `dist` (1.0 when above 1.0) into *scale and y = top (field_50) + (field_98 -
/// top) * scale into out[1].
pub unsafe extern "thiscall" fn project_bearing(this: *mut u8, angle: f64, dist: f64, scale: *mut f64, out: *mut i32) {
    unsafe {
        const TAU: f64 = 6.283185307;
        let mut a = angle;
        while a > TAU {
            a -= TAU;
        }
        while a < 0.0 || a.is_nan() {
            a -= -TAU;
            if a.is_nan() {
                break;
            }
        }
        let w: u32 = rd(this, 0x48);
        let t = ((w as f64) * 0.15915494309644432 * a) as i32;
        let x = (w as i32).wrapping_sub(t);
        *out = if x < 0 { rd::<i32>(this, 0x48).wrapping_add(x) } else { x };
        let s = 80.0 / dist;
        *scale = if s > 1.0 { 1.0 } else { s };
        let top: i32 = rd(this, 0x50);
        let span = rd::<i32>(this, 0x98).wrapping_sub(top) as u32;
        *out.add(1) = ((span as f64 * *scale) as i32).wrapping_add(top);
    }
}

// --- batch 36 --------------------------------------------------------------------------

/// Not in the original: most buttons have two pictures for their three states (2 normal,
/// 4 under the mouse, 8 pressed or chosen), and an art pack can have the third.
/// `fn(frame: *const [i32; 4], state) -> bool`, called when a button gets a state: the place
/// of the frame it shows in its sprite atlas, and the state asked for. True when the picture
/// for that frame is another one than before. See dh-ddraw's buttons.rs.
pub static BUTTON_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
unsafe fn button_hook(sprite: *const u8, state: u32) -> bool {
    let hook = BUTTON_HOOK.load(core::sync::atomic::Ordering::Relaxed);
    if hook == 0 {
        return false;
    }
    unsafe {
        let frame: *const u8 = rd(sprite, 0x74);
        if frame.is_null() {
            return false;
        }
        let f: unsafe fn(*const i32, u32) -> bool = transmute(hook);
        let r: [i32; 4] = rd(frame, 4);
        f(r.as_ptr(), state)
    }
}

/// 0x0041b610 (thiscall, ret 4): sets this button's state (bit flags; 0 just clears
/// field_3c): plays the state's click sound (field_6c[log2(state)] from the bank field_68)
/// when it changes, maps it (0x41b510) and, when the mapped state differs, shows the frame
/// for it (frame index counts the enabled variants in field_40 before it), stores it in
/// field_3c and redraws (0x41b6f0(0)).
pub unsafe extern "thiscall" fn set_button_state(this: *mut u8, state: i32) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x44) == 0 {
            return 0;
        }
        if state == 0 {
            wr(this, 0x3c, 0u32);
            return 0;
        }
        let cur: i32 = rd(this, 0x3c);
        if state != cur && cur != 0 {
            let mut idx: i32 = -1;
            let mut v = state;
            loop {
                v >>= 1;
                idx += 1;
                if v == 0 || v == -1 {
                    break;
                }
            }
            let bank: *mut u8 = rd(this, 0x68);
            if idx >= 0 && !bank.is_null() {
                let id: u32 = rd(this, 0x6c + idx as usize * 4);
                if id != 0 {
                    orig::thiscall1(0x0041_9140, bank, id);
                    orig::thiscall2(0x0041_9300, rd(this, 0x68), rd(this, 0x6c + idx as usize * 4), 0);
                    orig::thiscall2(0x0041_9030, rd(this, 0x68), rd(this, 0x6c + idx as usize * 4), 0);
                }
            }
        }
        let s = orig::thiscall1(0x0041_b510, this, state as u32) as i32;
        if s == rd::<i32>(this, 0x3c) {
            // Not in the original: the same frame can have another picture in an art pack.
            if button_hook(rd(this, 0x44), state as u32) {
                orig::thiscall1(0x0041_b6f0, this, 0);
            }
            return s as u32;
        }
        let mut frame = 0u32;
        let found = if s == 1 {
            true
        } else {
            let fl: u32 = rd(this, 0x40);
            if fl & 1 != 0 {
                frame = 1;
            }
            if s == 4 {
                true
            } else {
                if fl & 4 != 0 {
                    frame += 1;
                }
                if s == 2 {
                    true
                } else {
                    if fl & 2 != 0 {
                        frame += 1;
                    }
                    s == 8
                }
            }
        };
        if !found {
            return 0;
        }
        orig::thiscall1(0x0041_8130, rd(this, 0x44), frame);
        wr(this, 0x3c, s);
        button_hook(rd(this, 0x44), state as u32);
        orig::thiscall1(0x0041_b6f0, this, 0)
    }
}

/// Vector member init: base 0x41e140, then vtable `vt` and its four fields cleared.
unsafe fn ctor_vector(p: *mut u8, vt: u32) {
    unsafe {
        orig::thiscall0(0x0041_e140, p);
        for o in [8, 0x10, 0x0c, 0x14] {
            wr(p, o, 0u32);
        }
        wr(p, 0, vt);
    }
}

/// 0x0041f120 (thiscall): player constructor: base 0x41e140, vectors at +8 (vtable
/// 0x441560), +0x20 and +0x38 (0x441548), CString +0x58 = "Player", vtable 0x442bf0,
/// field_60 = 1, the rest cleared.
pub unsafe extern "thiscall" fn ctor_player(this: *mut u8) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_e140, this);
        ctor_vector(this.add(8), 0x0044_1560);
        ctor_vector(this.add(0x20), 0x0044_1548);
        ctor_vector(this.add(0x38), 0x0044_1548);
        orig::thiscall0(0x0043_6087, this.add(0x58));
        wr(this, 0, 0x0044_2bf0u32);
        wr(this, 0x50, 0u32);
        wr(this, 0x54, 0u32);
        orig::thiscall1(0x0043_62d5, this.add(0x58), 0x0044_b704);
        wr(this, 0x5c, 0u32);
        wr(this, 0x60, 1u32);
    }
    this
}

/// 0x00420a00 (thiscall, ret 32): copies a `w` x `h` block of this 8-bit image (from
/// (sx, sy), pointer by vfunc_2c, stride vfunc_34) to image `dst` at (dx, dy) (0x41c950,
/// stride 0x41c970), bottom-up rows; pixels equal to `key` are skipped unless key is -1.
pub unsafe extern "thiscall" fn blit8(this: *mut u8, dst: *mut u8, dx: i32, dy: i32, w: u32, h: u32, sx: i32, sy: i32, key: i32) {
    unsafe {
        if w == 0 || h == 0 {
            return;
        }
        let at: unsafe extern "thiscall" fn(*mut u8, i32, i32) -> *const u8 = transmute(vfn(this, 0x2c));
        let mut s = at(this, sx, sy.wrapping_add(h as i32).wrapping_sub(1));
        let mut d = orig::thiscall2(0x0041_c950, dst, dx as u32, dy.wrapping_add(h as i32).wrapping_sub(1) as u32) as *mut u8;
        let stride: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(this, 0x34));
        let ss = stride(this) as isize;
        let ds = orig::thiscall0(0x0041_c970, dst) as i32 as isize;
        if key == -1 {
            for _ in 0..h {
                core::ptr::copy(s, d, w as usize);
                d = d.offset(ds);
                s = s.offset(ss);
            }
            return;
        }
        let k = key as u8;
        for _ in 0..h {
            for i in 0..w as usize {
                let px = *s.add(i);
                if px != k {
                    *d.add(i) = px;
                }
            }
            s = s.offset(ss);
            d = d.offset(ds);
        }
    }
}

/// 0x00410990 (thiscall): climbing step: state 2; on first entry creates the effect at
/// field_0c (0x415f10 with app field_40, sprite field_04 and frames {9, 9, 0x5c, 0x5d});
/// moves the sprite up 4 pixels and, above y = 429, switches to state 1 with a delay of 6.
pub unsafe extern "thiscall" fn climb_step(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0x2c, 2u32);
        if rd::<u32>(this, 0x30) != 2 {
            let p = orig::cdecl1(0x0043_31a5, 0x28) as *mut u8;
            let o = if p.is_null() {
                0
            } else {
                let params: [u32; 4] = [9, 9, 0x5c, 0x5d];
                orig::thiscall3(0x0041_5f10, p, rd(this, 0x40), rd(this, 4), params.as_ptr() as u32)
            };
            wr(this, 0x0c, o);
            wr(this, 0x30, 2u32);
        }
        let s: *mut u8 = rd(this, 4);
        let f94: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x94));
        let x = f94(s);
        let s: *mut u8 = rd(this, 4);
        let f98: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x98));
        let y = f98(s) - 4;
        move_sprite_to(rd(this, 4), x, y);
        if y < 0x1ad {
            wr(this, 0x14, 6u32);
            wr(this, 0x2c, 1u32);
        }
        y as u32
    }
}

// --- batch 37 --------------------------------------------------------------------------

/// 0x0040b660 (thiscall, ret 8): hunt constructor: base 0x41f2c0, object lists at +0x2c
/// (vtable 0x4418b0), +0x4c and +0x6c (0x441898), vector +0xa0, map size (+0x10/+0x14 =
/// 10000.0f), `a` in field_24, the view `b` in field_9c, the double at +0xc0 = 100.0,
/// vtable 0x441838.
pub unsafe extern "thiscall" fn ctor_hunt(this: *mut u8, a: u32, b: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_f2c0, this);
        for (o, vt) in [(0x2c, 0x0044_18b0u32), (0x4c, 0x0044_1898), (0x6c, 0x0044_1898)] {
            orig::thiscall1(0x0043_17d3, this.add(o), 10);
            wr(this, o, vt);
        }
        ctor_vector(this.add(0xa0), 0x0044_1548);
        wr(this, 0x10, 0x461c_4000u32);
        wr(this, 0x14, 0x461c_4000u32);
        wr(this, 0x24, a);
        wr(this, 0x9c, b);
        wr(this, 0xc0, 0u32);
        wr(this, 0, 0x0044_1838u32);
        wr(this, 0x1c, 0u32);
        wr(this, 0xc4, 0x4059_0000u32);
    }
    this
}

/// 0x0041eb00 (thiscall): constructor: base 0x41e140, four CStrings at +4..+0x10 (the
/// first three empty, the last "Unknown"), vtable 0x442ab0, and the tables at +0x14 (37
/// dwords), +0xa8 (9) and +0xcc (8) cleared.
pub unsafe extern "thiscall" fn ctor_41eb00(this: *mut u8) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_e140, this);
        for o in [4, 8, 0x0c, 0x10] {
            orig::thiscall0(0x0043_6087, this.add(o));
        }
        wr(this, 0, 0x0044_2ab0u32);
        for o in [4, 8, 0x0c] {
            orig::thiscall1(0x0043_62d5, this.add(o), 0x0044_f700);
        }
        orig::thiscall1(0x0043_62d5, this.add(0x10), 0x0044_b678);
        core::ptr::write_bytes(this.add(0x14) as *mut u32, 0, 0x25);
        core::ptr::write_bytes(this.add(0xa8) as *mut u32, 0, 9);
        core::ptr::write_bytes(this.add(0xcc) as *mut u32, 0, 8);
    }
    this
}

/// 0x00418dc0 (thiscall): opens DirectSound for the music stream (Windows 9x only, else
/// field_38 = 0): DirectSoundCreate(field_0c) into field_04, cooperative level 1 with the
/// main window, then 0x418f30; on failure closes it (0x4194d0) and returns 0.
pub unsafe extern "thiscall" fn open_dsound(this: *mut u8) -> u32 {
    unsafe {
        let mut vi = [0u32; 0x94 / 4];
        vi[0] = 0x94;
        let ver: unsafe extern "system" fn(*mut u32) -> i32 = transmute(orig::import(0x0045_387c));
        if ver(vi.as_mut_ptr()) == 0 || vi[4] != 1 {
            wr(this, 0x38, 0u32);
            return 0;
        }
        wr(this, 0x38, 1u32);
        if rd::<u32>(this, 4) != 0 {
            orig::thiscall0(0x0041_94d0, this);
        }
        let create: unsafe extern "system" fn(u32, *mut u8, u32) -> i32 = transmute(0x0043_0bf6usize);
        if create(rd(this, 0x0c), this.add(4), rd(this, 0x2c)) != 0 {
            orig::thiscall0(0x0041_94d0, this);
            wr(this, 0x38, 0u32);
            return 0;
        }
        let thread: unsafe extern "C" fn() -> *mut u8 = transmute(0x0043_25d0usize);
        let wnd: *const u8 = if thread().is_null() {
            core::ptr::null()
        } else {
            let t = thread();
            let main: unsafe extern "thiscall" fn(*mut u8) -> *const u8 = transmute(vfn(t, 0x7c));
            main(t)
        };
        let hwnd: u32 = if wnd.is_null() { 0 } else { rd(wnd, 0x1c) };
        let ds: *mut u8 = rd(this, 4);
        let coop: unsafe extern "system" fn(*mut u8, u32, u32) -> i32 = transmute(vfn(ds, 0x18));
        if coop(ds, hwnd, 1) != 0 {
            orig::thiscall0(0x0041_94d0, this);
            return 0;
        }
        orig::thiscall0(0x0041_8f30, this);
    }
    1
}

/// 0x00418ae0 (thiscall, ret 12): replaces image `index` of this sprite (below field_40)
/// with a new DIB loaded from resource (`id`, `module`) through vfunc_5c, makes it current
/// for vfunc_68, stores it and re-selects the current image (field_4c); 1 on success.
pub unsafe extern "thiscall" fn replace_image(this: *mut u8, id: u32, index: i32, module: u32) -> u32 {
    unsafe {
        if index > rd::<i32>(this, 0x40) - 1 {
            return 0;
        }
        let data: *mut u32 = rd(this, 0x3c);
        let old = *data.add(index as usize) as *mut u8;
        if !old.is_null() {
            vdelete(old);
        }
        let p = orig::cdecl1(0x0043_31a5, 0x18) as *mut u8;
        let d = if p.is_null() { p } else { ctor_41ffd0(p) };
        let load: unsafe extern "thiscall" fn(*mut u8, u32, u32) -> u32 = transmute(vfn(d, 0x5c));
        if load(d, id, module) == 0 {
            return 0;
        }
        wr(this, 0x34, d as u32);
        let f68: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x68));
        f68(this);
        let data: *mut u32 = rd(this, 0x3c);
        *data.add(index as usize) = rd(this, 0x34);
        let cur: usize = rd::<u32>(this, 0x4c) as usize;
        let data: *const u32 = rd(this, 0x3c);
        wr(this, 0x34, *data.add(cur));
    }
    1
}

// --- batch 38 --------------------------------------------------------------------------

/// 0x004037b0 (thiscall): deer destructor: vtable 0x441518; takes its sprite (field_5c)
/// off the app's sprite list (global 0x44f6ec + 0xac) and deletes it, destroys the members
/// at +0xc8, +0xb0, +0x98 (0x41e110), then the base part (`dtor_4036f0`).
pub unsafe extern "thiscall" fn dtor_deer(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_1518u32);
        let s: *mut u8 = rd(this, 0x5c);
        let app = *(0x0044_f6ecusize as *const *mut u8);
        if !s.is_null() && !app.is_null() {
            let r = remove_sprite(app.add(0xac), s) as *mut u8;
            if !r.is_null() {
                vdelete(r);
            }
        }
        for o in [0xc8, 0xb0, 0x98] {
            orig::thiscall0(0x0041_e110, this.add(o));
        }
        dtor_4036f0(this)
    }
}

/// 0x00415cc0 (thiscall, ret 4): fits this control window over its sprite (field_44,
/// CWnd::MoveWindow to the sprite's rect) and, when visible, redraws it: the view
/// (sprite field_8c) gets the display's back surface (field_3c +0x2e8, 0x419ad0), the
/// rect is refreshed (0x419da0, sprite vfunc_84, dirty) and copied to the front surface
/// with BltFast (DDBLTFAST_WAIT); 1, or 0 without a sprite or view.
pub unsafe extern "thiscall" fn fit_ctrl(this: *mut u8, _a: u32) -> u32 {
    unsafe {
        let sp: *mut u8 = rd(this, 0x44);
        if sp.is_null() || rd::<u32>(sp, 0x8c) == 0 {
            return 0;
        }
        let mut rc = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(sp, 0x30));
        get(sp, rc.as_mut_ptr());
        let mv: unsafe extern "thiscall" fn(*mut u8, i32, i32, i32, i32, u32) -> u32 = transmute(0x0043_5d1ausize);
        mv(this, rc[0], rc[1], rc[2] - rc[0], rc[3] - rc[1], 0);
        if orig::thiscall0(0x0043_5dd1, this) == 0 {
            return 1;
        }
        let sp: *const u8 = rd(this, 0x44);
        let d: *const u8 = rd(this, 0x3c);
        orig::thiscall1(0x0041_9ad0, rd(sp, 0x8c), rd(d, 0x2e8));
        let sp: *const u8 = rd(this, 0x44);
        orig::thiscall1(0x0041_9da0, rd(sp, 0x8c), rc.as_mut_ptr() as u32);
        let sp: *mut u8 = rd(this, 0x44);
        let f84: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(sp, 0x84));
        f84(sp);
        let sp: *const u8 = rd(this, 0x44);
        mark_dirty(rd(sp, 0x8c), rc.as_mut_ptr(), 0);
        let d: *const u8 = rd(this, 0x3c);
        let back: *const u8 = rd(d, 0x2e8);
        let front: *const u8 = rd(d, 0x2e4);
        let dst: *mut u8 = rd(front, 8);
        let blt: unsafe extern "system" fn(*mut u8, i32, i32, u32, *mut i32, u32) -> i32 = transmute(vfn(dst, 0x1c));
        blt(dst, rc[0], rc[1], rd(back, 8), rc.as_mut_ptr(), 0x10);
    }
    1
}

/// 0x00419e90 (thiscall, ret 12): copies `src` of the source surface (field_04 -> +8) to
/// the target surface (field_08 -> +8) at (x, y): BltFast with flags field_68, falling back
/// to Blt with flags field_6c; on DDERR_SURFACELOST restores the source (0x41c6e0) and
/// retries while that reports 0; other errors go to the error hook.
pub unsafe extern "thiscall" fn copy_rect(this: *mut u8, src: *const i32, x: i32, y: i32) {
    unsafe {
        let w = *src.add(2) - *src;
        let h = *src.add(3) - *src.add(1);
        if w == 0 || h == 0 {
            return;
        }
        const LOST: i32 = 0x8876_01c2u32 as i32;
        loop {
            let t: *const u8 = rd(this, 8);
            let dst: *mut u8 = rd(t, 8);
            let s: *const u8 = rd(this, 4);
            let fast: unsafe extern "system" fn(*mut u8, i32, i32, u32, *const i32, u32) -> i32 = transmute(vfn(dst, 0x1c));
            let mut hr = fast(dst, x, y, rd(s, 8), src, rd(this, 0x68));
            if hr == 0 {
                return;
            }
            if hr != LOST {
                let rc: [i32; 4] = [x, y, x - *src + *src.add(2), y + *src.add(3) - *src.add(1)];
                let mut fx = [0u32; 25];
                fx[0] = 0x64;
                let t: *const u8 = rd(this, 8);
                let dst: *mut u8 = rd(t, 8);
                let s: *const u8 = rd(this, 4);
                let blt: unsafe extern "system" fn(*mut u8, *const i32, u32, *const i32, u32, *mut u32) -> i32 = transmute(vfn(dst, 0x14));
                hr = blt(dst, rc.as_ptr(), rd(s, 8), src, rd(this, 0x6c), fx.as_mut_ptr());
                if hr == 0 {
                    return;
                }
                if hr != LOST {
                    let s: *const u8 = rd(this, 4);
                    dd_error(rd(s, 0x24), hr);
                    return;
                }
            }
            if orig::thiscall0(0x0041_c6e0, rd(this, 4)) != 0 {
                return;
            }
        }
    }
}

/// 0x00420090 (thiscall, ret 8): makes this an empty `w` x `h` 8-bit DIB: frees the old
/// header (field_0c) and owned bits (field_10 when field_14), allocates a BITMAPINFO with a
/// grey ramp palette and 4-byte aligned rows; 1, or 0 when out of memory.
pub unsafe extern "thiscall" fn create_dib8(this: *mut u8, w: i32, h: i32) -> u32 {
    unsafe {
        let p: u32 = rd(this, 0x0c);
        if p != 0 {
            orig::cdecl1(0x0042_28e0, p);
        }
        if rd::<u32>(this, 0x14) != 0 {
            let b: u32 = rd(this, 0x10);
            if b != 0 {
                orig::cdecl1(0x0042_28e0, b);
            }
        }
        let bi = orig::cdecl1(0x0042_2950, 0x428) as *mut u8;
        wr(this, 0x0c, bi as u32);
        if bi.is_null() {
            return 0;
        }
        let size = ((w + 3) & !3).wrapping_mul(h) as u32;
        let bits = orig::cdecl1(0x0042_2950, size);
        wr(this, 0x10, bits);
        if bits == 0 {
            orig::cdecl1(0x0042_28e0, rd(this, 0x0c));
            wr(this, 0x0c, 0u32);
            return 0;
        }
        wr(this, 0x14, 1u32);
        wr(bi, 0, 0x28u32);
        wr(bi, 4, w);
        wr(bi, 8, h);
        wr(bi, 0x0c, 1u16);
        wr(bi, 0x0e, 8u16);
        for o in [0x10, 0x14, 0x18, 0x1c, 0x20, 0x24] {
            wr(bi, o, 0u32);
        }
        for i in 0..256usize {
            let e = bi.add(0x28 + i * 4);
            *e.add(2) = i as u8;
            *e.add(1) = i as u8;
            *e = i as u8;
            *e.add(3) = 0;
        }
    }
    1
}

// --- batch 39 --------------------------------------------------------------------------

/// 0x0040ca10 (thiscall, ret 16): screen constructor: window base 0x41a410, list at +0xb8
/// (vtable 0x4415a8), CString +0xd4, vtable 0x441930, fields 8c..e0 cleared, field_e4 =
/// 0x16, then setup 0x40cc30(a, b, c, d).
pub unsafe extern "thiscall" fn ctor_screen_40ca10(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> *mut u8 {
    unsafe {
        ctor_41a410(this);
        orig::thiscall1(0x0043_17d3, this.add(0xb8), 10);
        wr(this, 0xb8, 0x0044_15a8u32);
        orig::thiscall0(0x0043_6087, this.add(0xd4));
        wr(this, 0, 0x0044_1930u32);
        for o in (0x8c..=0xb4).step_by(4).chain([0xd8, 0xdc, 0xe0]) {
            wr(this, o, 0u32);
        }
        wr(this, 0xe4, 0x16u32);
        orig::thiscall4(0x0040_cc30, this, a, b, c, d);
    }
    this
}

/// 0x00419da0 (thiscall, ret 4): redraws the part of `rc` inside this view: marks it dirty,
/// then temporarily narrows the view rect (field_0c) and origin (field_14/18) to the
/// overlap, draws (0x41a0c0) and restores them.
pub unsafe extern "thiscall" fn redraw_part(this: *mut u8, rc: *const i32) {
    unsafe {
        if rc.is_null() {
            return;
        }
        let copy: unsafe extern "system" fn(*mut i32, *const i32) -> i32 = transmute(orig::import(0x0045_39ec));
        let ox: i32 = rd(this, 0x14);
        let oy: i32 = rd(this, 0x18);
        let mut view = [0i32; 4];
        copy(view.as_mut_ptr(), rd(this, 0x0c));
        let mut r = [0i32; 4];
        copy(r.as_mut_ptr(), rc);
        mark_dirty(this, r.as_mut_ptr(), 0);
        let inter: unsafe extern "system" fn(*mut i32, *const i32, *const i32) -> i32 = transmute(orig::import(0x0045_3a70));
        let mut i = [0i32; 4];
        inter(i.as_mut_ptr(), view.as_ptr(), r.as_ptr());
        let t = i;
        let empty: unsafe extern "system" fn(*const i32) -> i32 = transmute(orig::import(0x0045_39e8));
        if empty(t.as_ptr()) != 0 {
            return;
        }
        wr(this, 0x14, rd::<i32>(this, 0x14).wrapping_add(t[0] - view[0]));
        wr(this, 0x18, rd::<i32>(this, 0x18).wrapping_add(t[1] - view[1]));
        copy(rd(this, 0x0c), t.as_ptr());
        wr(this, 0x64, 0u32);
        orig::thiscall0(0x0041_a0c0, this);
        wr(this, 0x14, ox);
        wr(this, 0x18, oy);
        copy(rd(this, 0x0c), view.as_ptr());
        wr(this, 0x64, 0u32);
    }
}

/// 0x0040ab60 (thiscall, ret 8): hunter constructor: player base (0x41f120), vector +0x70,
/// vtable 0x4417c0, game `a` in field_98 (its field_04 in field_94), view `b` in field_9c,
/// position and target at (0, 5000), field_68 = 8, the rest cleared.
pub unsafe extern "thiscall" fn ctor_hunter(this: *mut u8, a: *const u8, b: u32) -> *mut u8 {
    unsafe {
        ctor_player(this);
        ctor_vector(this.add(0x70), 0x0044_1560);
        wr(this, 0x98, a as u32);
        wr(this, 0x88, 0u32);
        wr(this, 0, 0x0044_17c0u32);
        wr(this, 0x9c, b);
        for o in [0x90, 0x8c, 0xa0, 0x10, 0x18, 0x78, 0x80] {
            wr(this, o, 0u32);
        }
        wr(this, 0x68, 8u32);
        for o in [0x14, 0x1c, 0x7c, 0x84] {
            wr(this, o, 0x40b3_8800u32);
        }
        wr(this, 0x94, rd::<u32>(a, 4));
        for o in [0xa4, 0xa8, 0xac, 0xb0, 0xb4, 0xb8, 0xbc] {
            wr(this, o, 0u32);
        }
    }
    this
}

/// 0x004189b0 (thiscall): draws this sprite when it has a mask (field_84), a target
/// (field_88 or the off-screen flag field_d8) and a frame: directly with 0x418430(0, 0, 0),
/// or off-screen (field_d8) by locking its screen (field_8c, 0x41a380/0x41a3a0), drawing
/// into the screen's surface at its rect (0x418330) and marking the rect dirty.
pub unsafe extern "thiscall" fn draw_sprite(this: *mut u8) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x84) == 0 {
            return 0;
        }
        let target: u32 = rd(this, 0x88);
        let off = rd::<u32>(this, 0xd8) != 0;
        if target == 0 && !off {
            return 0;
        }
        if rd::<u32>(this, 0x8c) == 0 && off {
            return 0;
        }
        if rd::<u32>(this, 0x74) == 0 {
            return 0;
        }
        if !off {
            return orig::thiscall3(0x0041_8430, this, 0, 0, 0);
        }
        orig::thiscall0(0x0041_a380, rd(this, 0x8c));
        let scr: *const u8 = rd(this, 0x8c);
        wr(this, 0x88, rd::<u32>(scr, 8));
        let mut rc = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(this, 0x30));
        get(this, rc.as_mut_ptr());
        mark_dirty(rd(this, 0x8c), rc.as_mut_ptr(), 0);
        let f: *const u8 = rd(this, 0x74);
        core::ptr::copy_nonoverlapping(f.add(4), this.add(0x94), 16);
        orig::thiscall3(0x0041_8330, this, 0, rc[0] as u32, rc[1] as u32);
        wr(this, 0x88, target);
        orig::thiscall0(0x0041_a3a0, rd(this, 0x8c))
    }
}

// --- batch 40 --------------------------------------------------------------------------

/// 0x004043f0 (thiscall): picks a spot for this deer to run to, 1000..1999 units away
/// on each axis and away from the hunter's view position (field_58 -> field_9c), into the
/// target at +0xa0/+0xa8. Kept as shipped: when the deer is left of and below the hunter
/// the x target is `rx - x` instead of `x - rx`.
pub unsafe extern "thiscall" fn pick_flee_spot(this: *mut u8) {
    unsafe {
        let rx = (crt_rand() % 1000 + 1000) as f64;
        let ry = (crt_rand() % 1000 + 1000) as f64;
        let g: *const u8 = rd(this, 0x58);
        let v: *const u8 = rd(g, 0x9c);
        let x: f64 = rd(this, 0x10);
        let y: f64 = rd(this, 0x18);
        let left = !(x > rd::<f64>(v, 0x10));
        let below = !(y > rd::<f64>(v, 0x18));
        let (tx, ty) = match (left, below) {
            (true, true) => (rx - x, y - ry),
            (true, false) => (x - rx, y + ry),
            (false, true) => (x + rx, y - ry),
            (false, false) => (x + rx, y + ry),
        };
        wr(this, 0xa8, ty);
        wr(this, 0xa0, tx);
    }
}

/// 0x0041b510 (thiscall, ret 4): the state a button actually takes for requested state
/// `s` (1 normal, 2 hover, 4 pressed, 8 disabled), falling back through the variants it has
/// (bits of field_40); 0 when none fits.
pub unsafe extern "thiscall" fn button_state_for(this: *const u8, s: u32) -> u32 {
    let order: &[u32] = match s {
        1 => &[1, 2, 4, 8],
        2 => &[2, 4, 8, 1],
        4 => &[4, 2, 8, 1],
        8 => &[8, 4, 2, 1],
        _ => return 0,
    };
    let fl: u32 = unsafe { rd(this, 0x40) };
    order.iter().copied().find(|&b| fl & b != 0).unwrap_or(0)
}

/// 0x0041ef80 (thiscall, ret 4): gives surface `s` this palette: IDirectDraw::CreatePalette
/// (8-bit, entries at field_08 + 4), SetPalette (restoring a lost surface once) and the
/// transparent index field_0c as source colour key; the HRESULT, E_FAIL when anything is
/// missing.
pub unsafe extern "thiscall" fn apply_palette(this: *mut u8, s: *mut u8) -> i32 {
    unsafe {
        const FAIL: i32 = 0x8000_4005u32 as i32;
        if s.is_null() {
            return FAIL;
        }
        let ddo: *mut u8 = rd(s, 0x24);
        if ddo.is_null() {
            return FAIL;
        }
        let dd: *mut u8 = rd(ddo, 8);
        let lp: *mut u8 = rd(this, 8);
        if dd.is_null() || rd::<u32>(s, 8) == 0 || lp.is_null() {
            return FAIL;
        }
        let mut pal: u32 = 0;
        let create: unsafe extern "system" fn(*mut u8, u32, *mut u8, *mut u32, u32) -> i32 = transmute(vfn(dd, 0x14));
        let hr = create(dd, 4, lp.add(4), &mut pal, 0);
        if hr != 0 {
            dd_error(rd(s, 0x24), hr);
            return hr;
        }
        let set = |s: *mut u8| {
            let surf: *mut u8 = rd(s, 8);
            let f: unsafe extern "system" fn(*mut u8, u32) -> i32 = transmute(vfn(surf, 0x7c));
            f(surf, pal)
        };
        let mut hr = set(s);
        if hr == 0x8876_01c2u32 as i32 {
            orig::thiscall0(0x0041_c6e0, s);
            hr = set(s);
        }
        if hr != 0 {
            dd_error(rd(s, 0x24), hr);
            return hr;
        }
        let key: u32 = rd(this, 0x0c);
        wr(s, 0x20, key);
        let surf: *mut u8 = rd(s, 8);
        if surf.is_null() {
            return FAIL;
        }
        let ck: [u32; 2] = [key, key];
        let f: unsafe extern "system" fn(*mut u8, u32, *const u32) -> i32 = transmute(vfn(surf, 0x74));
        f(surf, 8, ck.as_ptr())
    }
}

// --- batch 41 --------------------------------------------------------------------------

/// 0x00418f30 (thiscall): builds the music stream's buffers: sizes the array at +0x14 to
/// field_28, takes a private copy of the field_28 data pointers at field_08 and makes a
/// 0x30-byte buffer for each (0x420c60(device field_04, data, format field_10, 0xe2)) into
/// the array (+0x18); 0 when out of memory or a buffer fails.
pub unsafe extern "thiscall" fn make_stream_buffers(this: *mut u8) -> u32 {
    unsafe {
        let n: i32 = rd(this, 0x28);
        orig::thiscall2(0x0043_1e1c, this.add(0x14), n as u32, u32::MAX);
        let bytes = (n as u32).wrapping_shl(2);
        let p = orig::cdecl1(0x0043_31a5, bytes) as *mut u8;
        if p.is_null() {
            return 0;
        }
        core::ptr::copy(rd::<*const u8>(this, 8), p, bytes as usize);
        wr(this, 8, p as u32);
        let mut i = 0;
        while i < rd::<i32>(this, 0x28) {
            let m = orig::cdecl1(0x0043_31a5, 0x30) as *mut u8;
            let b = if m.is_null() {
                0
            } else {
                let data: *const u32 = rd(this, 8);
                let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32) -> u32 = transmute(0x0042_0c60usize);
                f(m, rd(this, 4), *data.add(i as usize), rd(this, 0x10), 0xe2)
            };
            if b == 0 {
                return 0;
            }
            let arr: *mut u32 = rd(this, 0x18);
            *arr.add(i as usize) = b;
            i += 1;
        }
    }
    1
}

/// 0x0041e7c0 (thiscall, ret 8): looks up image `id` in the list at field_38 and, when
/// found, fills a new 0x20-byte frame record (0x420af0: id, hot spot +0x10c/+0x110, rect
/// from +0xfc/+0x100 sized +0x104/+0x108). The record is not kept (as shipped); 1 when
/// found, else 0.
pub unsafe extern "thiscall" fn probe_image(this: *mut u8, id: i32, _b: u32) -> u32 {
    unsafe {
        let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        let mut r = [0i32; 4];
        set(r.as_mut_ptr(), 0, 0, 0, 0);
        let mut node: *const u8 = rd(this, 0x38);
        while !node.is_null() {
            let img: *const u8 = rd(node, 8);
            node = rd(node, 0);
            if rd::<i32>(img, 0xe8) != id {
                continue;
            }
            let p = orig::cdecl1(0x0043_31a5, 0x20) as *mut u8;
            let f = if p.is_null() { p } else { orig::thiscall0(0x0042_0af0, p) as *mut u8 };
            if f.is_null() {
                return 1;
            }
            wr(f, 0x14, rd::<u32>(img, 0xe8));
            wr(f, 0x18, rd::<u32>(img, 0x10c));
            wr(f, 0x1c, rd::<u32>(img, 0x110));
            let x: i32 = rd(img, 0xfc);
            let y: i32 = rd(img, 0x100);
            r = [x, y, rd::<i32>(img, 0x104).wrapping_add(x), rd::<i32>(img, 0x108).wrapping_add(y)];
            core::ptr::copy_nonoverlapping(r.as_ptr(), f.add(4) as *mut i32, 4);
            return 1;
        }
        0
    }
}

// --- batch 42 --------------------------------------------------------------------------

/// 0x00418330 (thiscall, ret 12): blits frame `frame` of this sprite (source rects at
/// +0x94, 16 bytes each, from the image surface field_84) to the target surface field_88 at
/// (x, y) with the source colour key, mirrored left-right (field_7c) and/or up-down
/// (field_80) through DDBLTFX; restores a lost source and retries, other errors go to the
/// error hook.
pub unsafe extern "thiscall" fn blit_frame(this: *mut u8, frame: u32, x: i32, y: i32) -> i32 {
    unsafe {
        let src = this.add(0x94 + (frame as usize) * 16) as *const i32;
        let rc: [i32; 4] = [x, y, *src.add(2) - *src + x, *src.add(3) - *src.add(1) + y];
        let mut fx = [0u32; 25];
        fx[0] = 0x64;
        fx[1] = (if rd::<u32>(this, 0x7c) != 0 { 2 } else { 0 }) | (if rd::<u32>(this, 0x80) != 0 { 4 } else { 0 });
        loop {
            let mirror = rd::<u32>(this, 0x7c) != 0 || rd::<u32>(this, 0x80) != 0;
            let t: *const u8 = rd(this, 0x88);
            let dst: *mut u8 = rd(t, 8);
            let s: *const u8 = rd(this, 0x84);
            let blt: unsafe extern "system" fn(*mut u8, *const i32, u32, *const i32, u32, *mut u32) -> i32 = transmute(vfn(dst, 0x14));
            let hr = if mirror {
                blt(dst, rc.as_ptr(), rd(s, 8), src, 0x0100_8800, fx.as_mut_ptr())
            } else {
                blt(dst, rc.as_ptr(), rd(s, 8), src, 0x0100_8000, core::ptr::null_mut())
            };
            if hr == 0 {
                return 0;
            }
            if hr != 0x8876_01c2u32 as i32 {
                let s: *const u8 = rd(this, 0x84);
                return dd_error(rd(s, 0x24), hr) as i32;
            }
            let r = orig::thiscall0(0x0041_c6e0, rd(this, 0x84));
            if r != 0 {
                return r as i32;
            }
        }
    }
}

/// 0x0041ec80 (thiscall): fills the system info record: command line (+4), current
/// directory (+8), OS name (+0x0c, from GetVersionExA into +0x14), processor name (+0x10,
/// from GetSystemInfo into +0xa8) and GlobalMemoryStatus into +0xcc; returns 0.
pub unsafe extern "thiscall" fn read_system_info(this: *mut u8) -> u32 {
    unsafe {
        let cmd: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_373c));
        orig::thiscall1(0x0043_62d5, this.add(4), cmd());
        let mut buf = [0u8; 0x100];
        let cwd: unsafe extern "system" fn(u32, *mut u8) -> u32 = transmute(orig::import(0x0045_37d0));
        cwd(0x100, buf.as_mut_ptr());
        orig::thiscall1(0x0043_62d5, this.add(8), buf.as_ptr() as u32);
        let vi = this.add(0x14);
        wr(vi, 0, 0x94u32);
        let ver: unsafe extern "system" fn(*mut u8) -> i32 = transmute(orig::import(0x0045_387c));
        if ver(vi) == 0 {
            core::ptr::write_bytes(vi, 0, 0x94);
        } else {
            let name: u32 = match rd::<u32>(this, 0x24) {
                0 => 0x0044_b6a0,
                1 => 0x0044_b6b8,
                2 => 0x0044_b6cc,
                _ => 0,
            };
            if name != 0 {
                orig::thiscall1(0x0043_62d5, this.add(0x0c), name);
            }
        }
        let si = this.add(0xa8);
        let sys: unsafe extern "system" fn(*mut u8) = transmute(orig::import(0x0045_37d4));
        sys(si);
        let cpu: u32 = match rd::<u16>(si, 0) {
            0 => 0x0044_b698,
            1 => 0x0044_b690,
            2 => 0x0044_b688,
            3 => 0x0044_b680,
            0xffff => 0x0044_b678,
            _ => 0,
        };
        if cpu != 0 {
            orig::thiscall1(0x0043_62d5, this.add(0x10), cpu);
        }
        let ms = this.add(0xcc);
        wr(ms, 0, 0x20u32);
        let mem: unsafe extern "system" fn(*mut u8) = transmute(orig::import(0x0045_37f0));
        mem(ms);
    }
    0
}

/// 0x00409ef0 (thiscall): runs the shot-placement panel: leaves the current screen
/// (0x40c920), makes a 0xa8-byte panel (0x4020c0(field_80, field_a8, field_6c, 10,
/// field_128)) in field_78, selects field_20 in it and runs it (vfunc_c8). When that
/// returns 1 the panel's chosen item id becomes field_20 and the screen continues
/// (0x408d50); the panel is deleted either way; returns whether it was accepted.
pub unsafe extern "thiscall" fn run_panel_409ef0(this: *mut u8) -> u32 {
    unsafe {
        orig::thiscall0(0x0040_c920, this);
        let m = orig::cdecl1(0x0043_31a5, 0xa8) as *mut u8;
        let p = if m.is_null() {
            m
        } else {
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32) -> u32 = transmute(0x0040_20c0usize);
            f(m, rd(this, 0x80), rd(this, 0xa8), rd(this, 0x6c), 10, rd(this, 0x128)) as *mut u8
        };
        wr(this, 0x78, p as u32);
        let v: u32 = core::ptr::read_volatile(p.add(0x8c) as *const u32);
        if v != 0 {
            orig::thiscall1(0x0041_8200, v as *mut u8, rd(this, 0x20));
        }
        let p: *mut u8 = rd(this, 0x78);
        let run: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(p, 0xc8));
        let ok = run(p) == 1;
        let p: *mut u8 = rd(this, 0x78);
        if ok {
            let v: *const u8 = rd(p, 0x8c);
            let id = if v.is_null() { 0 } else { rd::<u32>(rd::<*const u8>(v, 0x74), 0x14) };
            wr(this, 0x20, id);
        }
        if !p.is_null() {
            vdelete(p);
        }
        wr(this, 0x78, 0u32);
        if ok {
            orig::thiscall0(0x0040_8d50, this);
            return 1;
        }
        0
    }
}

// --- batch 43 --------------------------------------------------------------------------

/// 0x004111a0 (thiscall, ret 8): view camera constructor: base 0x41f2c0, vtable 0x441db8,
/// owner `a` and view `b` in field_24/28, screen size vector +0x30 = (1280, 400) and its
/// projection constants (100, 1, 1000, 0.2, 1/9, 800/9; 0xa00, 0x320, 0x136, 0x30c).
pub unsafe extern "thiscall" fn ctor_camera(this: *mut u8, a: u32, b: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_f2c0, this);
        ctor_vector(this.add(0x30), 0x0044_1560);
        wr(this, 0, 0x0044_1db8u32);
        wr(this, 0x24, a);
        wr(this, 0x28, b);
        wr(this, 0x38, 0x4094_0000_0000_0000u64);
        wr(this, 0x40, 0x4079_0000_0000_0000u64);
        wr(this, 0x58, 0x4059_0000_0000_0000u64);
        wr(this, 0x60, 0x3ff0_0000_0000_0000u64);
        wr(this, 0x68, 0x408f_4000_0000_0000u64);
        wr(this, 0x70, 0x3fc9_9999_9999_999au64);
        wr(this, 0x80, 0x3fbc_71c7_1c71_c71cu64);
        wr(this, 0x88, 0x4056_38e3_8e38_e38eu64);
        wr(this, 0x48, 0xa00u32);
        wr(this, 0x4c, 0x320u32);
        wr(this, 0x50, 0x136u32);
        wr(this, 0x98, 0x30cu32);
        wr(this, 0x1c, 0u32);
        wr(this, 0x18, 0u32);
    }
    this
}

/// 0x00421230 (thiscall): size of the "data" chunk of the in-memory WAVE file (bytes at
/// field_10, length field_14), opened through an mmio reader (0x421500 with a 'MEM '
/// MMIOINFO) and descended into RIFF WAVE, then its data chunk; 0 without data.
pub unsafe extern "thiscall" fn wave_data_size(this: *mut u8) -> u32 {
    unsafe {
        let data: u32 = rd(this, 0x10);
        if data == 0 {
            return 0;
        }
        // frame from esp+8: reader object at 0, RIFF chunk at 8, data chunk at 0x1c,
        // MMIOINFO at 0x30
        let mut f = [0u32; 30];
        let b = f.as_mut_ptr() as *mut u8;
        let mi = b.add(0x30);
        wr(mi, 4, 0x204d_454du32);
        wr(mi, 0x18, data);
        wr(mi, 0x14, rd::<u32>(this, 0x14));
        wr(mi, 0x30, 0u32);
        orig::thiscall0(0x0041_e140, b);
        wr(b, 0, 0x0044_3198u32);
        orig::thiscall1(0x0042_1500, b, mi as u32);
        let descend: unsafe extern "system" fn(u32, *mut u8, *mut u8, u32) -> u32 = transmute(orig::import(0x0045_3aa8));
        wr(b, 0x10, 0x4556_4157u32);
        descend(rd(b, 4), b.add(8), core::ptr::null_mut(), 0x20);
        wr(b, 0x1c, 0x6174_6164u32);
        descend(rd(b, 4), b.add(0x1c), b.add(8), 0x10);
        let n: u32 = rd(b, 0x20);
        orig::thiscall0(0x0042_0f30, b);
        n
    }
}

/// 0x00402890 (thiscall): screen destructor: vtable 0x441320, deletes the owned
/// controls at +0x8c..+0xa8 and +0xb0..+0xb8, then the screen base (`dtor_41a4a0`).
pub unsafe extern "thiscall" fn dtor_402890(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_1320u32);
        for o in [0x8c, 0x90, 0x94, 0x98, 0x9c, 0xa0, 0xa4, 0xa8, 0xb0, 0xb4, 0xb8] {
            let p: *mut u8 = rd(this, o);
            if !p.is_null() {
                vdelete(p);
            }
        }
        dtor_41a4a0(this)
    }
}

// --- batch 44 --------------------------------------------------------------------------

/// 0x0040cb20 (thiscall): destructor for the screen built by `ctor_screen_40ca10`:
/// vtable 0x441930, deletes the controls at +0x8c, +0x90 and +0x9c..+0xb4, clears its
/// lists (0x40d690), then the CString +0xd4, the list +0xb8 and the base (`dtor_41a4a0`).
pub unsafe extern "thiscall" fn dtor_screen_40cb20(this: *mut u8) -> u32 {
    unsafe {
        wr(this, 0, 0x0044_1930u32);
        for o in [0x8c, 0x90, 0x9c, 0xa0, 0xa4, 0xa8, 0xac, 0xb0, 0xb4] {
            let p: *mut u8 = rd(this, o);
            if !p.is_null() {
                vdelete(p);
            }
        }
        orig::thiscall0(0x0040_d690, this);
        orig::thiscall0(0x0043_61d2, this.add(0xd4));
        orig::thiscall0(0x0043_1832, this.add(0xb8));
        dtor_41a4a0(this)
    }
}

/// 0x0040ff10 (thiscall): ends a drag on the map (unless field_6c): redraws the map view
/// (owner field_40 -> +0x118) and its markers (0x40be60), shifts the drag point
/// (field_78/7c) by the view origin, puts the hunter marker (field_4c) at the hunter's
/// position scaled by 0.03 (y flipped from 300), refreshes (0x40f9d0, flip 0x41c5b0),
/// shows the cursor again, frees the clip rect and clears the drag flag field_68.
pub unsafe extern "thiscall" fn end_map_drag(this: *mut u8) {
    unsafe {
        if rd::<u32>(this, 0x6c) != 0 {
            return;
        }
        let mut rc = [0i32; 4];
        let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        set(rc.as_mut_ptr(), rd(this, 0x78), rd(this, 0x7c), rd(this, 0x70), rd(this, 0x74));
        orig::thiscall0(0x0043_9f39, rc.as_mut_ptr() as *mut u8);
        rc[3] += 1;
        rc[2] += 1;
        let o: *const u8 = rd(this, 0x40);
        orig::thiscall0(0x0041_a0c0, rd(o, 0x118));
        let o: *const u8 = rd(this, 0x40);
        orig::thiscall0(0x0040_be60, rd(o, 4));
        let o: *const u8 = rd(this, 0x40);
        orig::thiscall1(0x0041_99f0, rd(o, 0x118), rc.as_mut_ptr() as u32);
        wr(this, 0x78, rd::<i32>(this, 0x78).wrapping_sub(rc[0]));
        wr(this, 0x7c, rd::<i32>(this, 0x7c).wrapping_sub(rc[1]));
        let o: *const u8 = rd(this, 0x40);
        let h: *const u8 = rd(o, 8);
        let k = *(0x0044_1c28usize as *const f64);
        let y = 300 - (rd::<f64>(h, 0x18) * k) as i32;
        let x = (rd::<f64>(h, 0x10) * k) as i32;
        move_sprite_to(rd(this, 0x4c), x, y);
        let m: *mut u8 = rd(this, 0x4c);
        let f84: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(m, 0x84));
        f84(m);
        orig::thiscall0(0x0040_f9d0, this);
        let o: *const u8 = rd(this, 0x40);
        let d: *const u8 = rd(o, 0x80);
        orig::thiscall0(0x0041_c5b0, rd(d, 0x2e4));
        let show: unsafe extern "system" fn(i32) -> i32 = transmute(orig::import(0x0045_39f4));
        while show(1) < 0 {}
        let clip: unsafe extern "system" fn(*const i32) -> i32 = transmute(orig::import(0x0045_39f8));
        clip(core::ptr::null());
        wr(this, 0x68, 0u32);
    }
}

/// 0x00401970 (thiscall): steps the falling-sign animation: in state 3 (unless paused,
/// field_80) moves the sprite (field_04) down 4 pixels; past y 510 it goes to state 6,
/// tells the owner's listener (field_40 + 0xf0, vfunc_14) about the sprite rect and drops
/// the sprite from the owner's list (+0xd4). In other states it starts sound 0xba once
/// and, when it has stopped, resets the animation (state 6, frame flags).
pub unsafe extern "thiscall" fn fall_sign_step(this: *mut u8) -> u32 {
    unsafe {
        let f30: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x30));
        f30(this);
        if rd::<u32>(this, 0x38) == 3 {
            if rd::<u32>(this, 0x80) != 0 {
                return 0;
            }
            let s: *mut u8 = rd(this, 4);
            let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x94));
            let x = gx(s);
            let s: *mut u8 = rd(this, 4);
            let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x98));
            let y = gy(s) + 4;
            move_sprite_to(rd(this, 4), x, y);
            if y <= 0x1fe {
                return 0;
            }
            wr(this, 0x38, 6u32);
            let mut rc = [0i32; 4];
            let s: *mut u8 = rd(this, 4);
            let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(s, 0x30));
            get(s, rc.as_mut_ptr());
            let o: *mut u8 = rd(this, 0x40);
            let l = o.add(0xf0);
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut i32, u32) -> u32 = transmute(vfn(l, 0x14));
            f(l, 0, 4, rc.as_mut_ptr(), 0);
            let o: *mut u8 = rd(this, 0x40);
            return remove_sprite(o.add(0xd4), rd(this, 4));
        }
        if rd::<u32>(this, 0x98) == 0 {
            wr(this, 0x98, 1u32);
            orig::thiscall2(0x0041_9030, rd(this, 0x3c), 0xba, 0);
        }
        let mut st: u32 = 0;
        orig::thiscall2(0x0041_9420, rd(this, 0x3c), 0xba, &mut st as *mut u32 as u32);
        if st != 1 {
            wr(this, 0x2c, 2u32);
            wr(this, 0x30, 0u32);
            wr(this, 0x14, 6u32);
            wr(this, 0x24, 1u32);
            wr(this, 0x28, 1u32);
            wr(this, 0x98, 0u32);
            wr(this, 0x9c, 0u32);
        }
        0
    }
}

// --- batch 45 --------------------------------------------------------------------------

/// 0x00421110 (thiscall, ret 4): reads the 18-byte WAVEFORMATEX of the in-memory WAVE file
/// (field_10, length field_14) into `fmt` through the mmio reader; 1, or 0 without data.
/// Same frame layout as `wave_data_size`.
pub unsafe extern "thiscall" fn wave_format(this: *mut u8, fmt: u32) -> u32 {
    unsafe {
        let data: u32 = rd(this, 0x10);
        if data == 0 {
            return 0;
        }
        let mut f = [0u32; 30];
        let b = f.as_mut_ptr() as *mut u8;
        let mi = b.add(0x30);
        wr(mi, 4, 0x204d_454du32);
        wr(mi, 0x18, data);
        wr(mi, 0x14, rd::<u32>(this, 0x14));
        wr(mi, 0x30, 0u32);
        orig::thiscall0(0x0041_e140, b);
        wr(b, 0, 0x0044_3198u32);
        orig::thiscall1(0x0042_1500, b, mi as u32);
        let descend: unsafe extern "system" fn(u32, *mut u8, *mut u8, u32) -> u32 = transmute(orig::import(0x0045_3aa8));
        wr(b, 0x10, 0x4556_4157u32);
        descend(rd(b, 4), b.add(8), core::ptr::null_mut(), 0x20);
        wr(b, 0x1c, 0x2074_6d66u32);
        descend(rd(b, 4), b.add(0x1c), b.add(8), 0x10);
        let read: unsafe extern "system" fn(u32, u32, i32) -> i32 = transmute(orig::import(0x0045_3ab4));
        read(rd(b, 4), fmt, 0x12);
        let ascend: unsafe extern "system" fn(u32, *mut u8, u32) -> u32 = transmute(orig::import(0x0045_3aa4));
        ascend(rd(b, 4), b.add(0x1c), 0);
        orig::thiscall0(0x0042_0f30, b);
    }
    1
}

/// 0x004020c0 (thiscall, ret 20): 445 x 458 panel constructor: screen base (0x41a410),
/// vtable 0x441170, created by 0x41a540(a, c, rect, d, 0), shown with 0x4358f5(0); loads
/// bitmap resource 0x8e into a new image (0x41c750) at field_a0 and, when that works, a
/// background sprite over it (0x41bf00(a, image, 1)) at field_a4 / field_4c; then the
/// panel setup 0x401d00(a, b, e).
pub unsafe extern "thiscall" fn ctor_panel_4020c0(this: *mut u8, a: u32, b: u32, c: u32, d: u32, e: u32) -> *mut u8 {
    unsafe {
        ctor_41a410(this);
        let rc: [i32; 4] = [0, 0, 0x1bd, 0x1ca];
        wr(this, 0, 0x0044_1170u32);
        let create: unsafe extern "thiscall" fn(*mut u8, u32, u32, *const i32, u32, u32) -> u32 = transmute(0x0041_a540usize);
        create(this, a, c, rc.as_ptr(), d, 0);
        orig::thiscall1(0x0043_58f5, this, 0);
        let m = orig::cdecl1(0x0043_31a5, 8) as *mut u8;
        let img = if m.is_null() { 0 } else { orig::thiscall0(0x0041_c750, m) };
        wr(this, 0xa0, img);
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let ms = state();
        if load_bitmap_res(img as *mut u8, 0x8e, rd(ms, 8)) != 0 {
            let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
            let s = if m.is_null() { 0 } else { orig::thiscall3(0x0041_bf00, m, a, rd(this, 0xa0), 1) };
            wr(this, 0xa4, s);
            if s != 0 {
                wr(this, 0x4c, s);
            }
        }
        orig::thiscall3(0x0040_1d00, this, a, b, e);
    }
    this
}

/// 0x0040b3a0 (thiscall): replaces the hunt's terrain scene (field_90) with the one for
/// the game's current area (game field_98 -> +0x1a8: 7 ??? 0x401290, 0x15 ??? 0x4106c0,
/// 0x16 ??? 0x411860), each built from (game, view field_9c, game +0x128); other areas
/// leave field_90 as it was (as shipped). Returns 1.
pub unsafe extern "thiscall" fn make_scene(this: *mut u8) -> u32 {
    unsafe {
        let old: *mut u8 = rd(this, 0x90);
        if !old.is_null() {
            vdelete(old);
        }
        let g: *const u8 = rd(this, 0x98);
        let (size, ctor) = match rd::<u32>(g, 0x1a8) {
            7 => (0xa4, 0x0040_1290),
            0x15 => (0xa4, 0x0041_06c0),
            0x16 => (0xa8, 0x0041_1860),
            _ => return 1,
        };
        let m = orig::cdecl1(0x0043_31a5, size) as *mut u8;
        let s = if m.is_null() {
            0
        } else {
            let g: *const u8 = rd(this, 0x98);
            orig::thiscall3(ctor, m, g as u32, rd(this, 0x9c), rd(g, 0x128))
        };
        wr(this, 0x90, s);
    }
    1
}

// --- batch 46 --------------------------------------------------------------------------

/// 0x00420cd0 (thiscall): (re)creates this sound's DirectSound buffer: releases the old
/// one (0x420e60), loads the WAVE resource field_24 (0x4210a0), creates a buffer of the
/// data size with flags field_2c on the device field_1c, fills it (Lock, copy 0x421340,
/// Unlock) and counts it in the globals 0x44f714 (buffers) / 0x44f718 (bytes); 1, or 0
/// when a DirectSound call fails.
pub unsafe extern "thiscall" fn make_sound_buffer(this: *mut u8) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x20) != 0 {
            orig::thiscall0(0x0042_0e60, this);
        }
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let ms = state();
        orig::thiscall2(0x0042_10a0, this, rd(this, 0x24), rd(ms, 8));
        let mut size = wave_data_size(this);
        let mut fmt = [0u8; 20];
        wave_format(this, fmt.as_mut_ptr() as u32);
        let desc: [u32; 5] = [0x14, rd(this, 0x2c), size, 0, fmt.as_ptr() as u32];
        let ds: *mut u8 = rd(this, 0x1c);
        let create: unsafe extern "system" fn(*mut u8, *const u32, *mut u8, u32) -> i32 = transmute(vfn(ds, 0x0c));
        if create(ds, desc.as_ptr(), this.add(0x20), 0) != 0 {
            return 0;
        }
        let buf: *mut u8 = rd(this, 0x20);
        let mut p1: u32 = 0;
        let lock: unsafe extern "system" fn(*mut u8, u32, u32, *mut u32, *mut u32, u32, u32, u32) -> i32 = transmute(vfn(buf, 0x2c));
        if lock(buf, 0, size, &mut p1, &mut size, 0, 0, 0) != 0 {
            return 0;
        }
        size = orig::thiscall2(0x0042_1340, this, &mut p1 as *mut u32 as u32, size);
        let buf: *mut u8 = rd(this, 0x20);
        let unlock: unsafe extern "system" fn(*mut u8, u32, u32, u32, u32) -> i32 = transmute(vfn(buf, 0x4c));
        if unlock(buf, p1, size, 0, 0) != 0 {
            return 0;
        }
        *(0x0044_f714usize as *mut u32) += 1;
        let n = wave_data_size(this);
        *(0x0044_f718usize as *mut u32) = (*(0x0044_f718usize as *const u32)).wrapping_add(n);
    }
    1
}

/// 0x0041e6a0 (thiscall, ret 8): appends a frame record (0x420af0: id, hot spot, rect)
/// to `list` for every image in field_38 whose group (+0xec) is `group`; 1 when any
/// matched.
pub unsafe extern "thiscall" fn collect_frames(this: *mut u8, group: i32, list: *mut u8) -> u32 {
    unsafe {
        let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        let mut r = [0i32; 4];
        set(r.as_mut_ptr(), 0, 0, 0, 0);
        let mut found = 0;
        let mut node: *const u8 = rd(this, 0x38);
        while !node.is_null() {
            let img: *const u8 = rd(node, 8);
            node = rd(node, 0);
            if rd::<i32>(img, 0xec) != group {
                continue;
            }
            found = 1;
            let p = orig::cdecl1(0x0043_31a5, 0x20) as *mut u8;
            let f = if p.is_null() { p } else { orig::thiscall0(0x0042_0af0, p) as *mut u8 };
            wr(f, 0x14, rd::<u32>(img, 0xe8));
            wr(f, 0x18, rd::<u32>(img, 0x10c));
            wr(f, 0x1c, rd::<u32>(img, 0x110));
            let x: i32 = rd(img, 0xfc);
            let y: i32 = rd(img, 0x100);
            r = [x, y, rd::<i32>(img, 0x104).wrapping_add(x), rd::<i32>(img, 0x108).wrapping_add(y)];
            core::ptr::copy_nonoverlapping(r.as_ptr(), f.add(4) as *mut i32, 4);
            orig::thiscall1(0x0043_18a8, list, f as u32);
        }
        found
    }
}

/// 0x004029a0 (thiscall, ret 16): opens the full-screen (640 x 480 below y 425) panel:
/// image from bitmap resource 0x9d (0x41c750, 0x41c9b0(1)) at field_90, a sprite over it
/// (0x41bf00(a, image, 0)) at field_8c, the window (0x41a540(a, b, rect, 1, 0)) and the
/// panel setup 0x402ad0(a, c, d); the sprite becomes the background (field_4c). Returns 1.
pub unsafe extern "thiscall" fn open_panel_4029a0(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> u32 {
    unsafe {
        let rc: [i32; 4] = [0, 0x1a9, 0x280, 0x1e0];
        let m = orig::cdecl1(0x0043_31a5, 8) as *mut u8;
        let img = if m.is_null() { 0 } else { orig::thiscall0(0x0041_c750, m) };
        wr(this, 0x90, img);
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let ms = state();
        load_bitmap_res(rd(this, 0x90), 0x9d, rd(ms, 8));
        orig::thiscall1(0x0041_c9b0, rd(this, 0x90), 1);
        let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
        let s = if m.is_null() { 0 } else { orig::thiscall3(0x0041_bf00, m, a, rd(this, 0x90), 0) };
        wr(this, 0x8c, s);
        let create: unsafe extern "thiscall" fn(*mut u8, u32, u32, *const i32, u32, u32) -> u32 = transmute(0x0041_a540usize);
        create(this, a, b, rc.as_ptr(), 1, 0);
        orig::thiscall3(0x0040_2ad0, this, a, c, d);
        let s: u32 = rd(this, 0x8c);
        if s != 0 {
            wr(this, 0x4c, s);
        }
    }
    1
}

// --- batch 47 --------------------------------------------------------------------------

/// Shared body of the full-screen panel openers (0x40eb00, 0x4123b0): background image
/// from bitmap resource 0x9d at field_90, its sprite at field_8c, the window
/// (0x41a540(a, b, (0, 425, 640, 480), 1, 0)), the background sprite as field_4c, then the
/// panel's own setup `setup(a, c, d)`.
unsafe fn open_fullscreen(this: *mut u8, a: u32, b: u32, c: u32, d: u32, setup: u32) -> u32 {
    unsafe {
        let rc: [i32; 4] = [0, 0x1a9, 0x280, 0x1e0];
        let m = orig::cdecl1(0x0043_31a5, 8) as *mut u8;
        let img = if m.is_null() { 0 } else { orig::thiscall0(0x0041_c750, m) };
        wr(this, 0x90, img);
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let ms = state();
        load_bitmap_res(rd(this, 0x90), 0x9d, rd(ms, 8));
        orig::thiscall1(0x0041_c9b0, rd(this, 0x90), 1);
        let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
        let s = if m.is_null() { 0 } else { orig::thiscall3(0x0041_bf00, m, a, rd(this, 0x90), 0) };
        wr(this, 0x8c, s);
        let create: unsafe extern "thiscall" fn(*mut u8, u32, u32, *const i32, u32, u32) -> u32 = transmute(0x0041_a540usize);
        create(this, a, b, rc.as_ptr(), 1, 0);
        let s: u32 = rd(this, 0x8c);
        if s != 0 {
            wr(this, 0x4c, s);
        }
        orig::thiscall3(setup, this, a, c, d);
    }
    1
}

/// 0x0040eb00 (thiscall, ret 16): opens the full-screen panel set up by 0x40f010.
pub unsafe extern "thiscall" fn open_panel_40eb00(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> u32 {
    unsafe { open_fullscreen(this, a, b, c, d, 0x0040_f010) }
}

/// 0x004123b0 (thiscall, ret 16): opens the full-screen panel set up by 0x4128d0.
pub unsafe extern "thiscall" fn open_panel_4123b0(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> u32 {
    unsafe { open_fullscreen(this, a, b, c, d, 0x0041_28d0) }
}

/// 0x00405cc0 (cdecl): loads the deer art: remembers the app (global 0x44f6ec), makes the
/// image bank (0x41e160) at global 0x44f6f4, fills it from resource 0x97 of "deer.dll"
/// (0x41e290) and builds the deer sprite (0x41bf70(app display, bank)) at global 0x44f6f0.
/// Without the DLL or the resource both globals are cleared.
pub unsafe extern "C" fn load_deer_art(app: *mut u8) {
    unsafe {
        *(0x0044_f6ecusize as *mut *mut u8) = app;
        let bank_g = 0x0044_f6f4usize as *mut u32;
        let sprite_g = 0x0044_f6f0usize as *mut u32;
        let m = orig::cdecl1(0x0043_31a5, 0x54) as *mut u8;
        *bank_g = if m.is_null() { 0 } else { orig::thiscall0(0x0041_e160, m) };
        let load: unsafe extern "system" fn(*const u8) -> u32 = transmute(orig::import(0x0045_386c));
        let h = load(0x0044_b108 as *const u8);
        let ok = h != 0 && orig::thiscall2(0x0041_e290, *bank_g as *mut u8, 0x97, h) != 0;
        if !ok {
            let b = *bank_g as *mut u8;
            if !b.is_null() {
                vdelete(b);
            }
            *bank_g = 0;
            *sprite_g = 0;
            return;
        }
        let free: unsafe extern "system" fn(u32) -> i32 = transmute(orig::import(0x0045_3868));
        free(h);
        let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
        *sprite_g = if m.is_null() {
            0
        } else {
            let app = *(0x0044_f6ecusize as *const *const u8);
            orig::thiscall2(0x0041_bf70, m, rd(app, 0x80), *bank_g)
        };
    }
}

// --- batch 48 --------------------------------------------------------------------------

/// When set, the mod's breath state, asked every tick while aiming: 0 breathing normally, 1
/// holding the breath (steadier), 2 out of breath (shakier).
pub static BREATH_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

fn breath() -> u32 {
    let hook = BREATH_HOOK.load(core::sync::atomic::Ordering::Relaxed);
    if hook == 0 {
        return 0;
    }
    let f: fn() -> u32 = unsafe { transmute(hook) };
    f()
}

/// The sway range `lo..hi` while the breath is held: a quarter as wide (at least 1 px),
/// around the same middle. From farther out it closes in on `at` by up to 2 px a step, so
/// the aim settles instead of jumping.
fn held_range(lo: i32, hi: i32, at: i32) -> (i32, i32) {
    let w = ((hi - lo) / 4).max(1);
    let a = lo + (hi - lo - w) / 2;
    let b = a + w;
    if at < a {
        (a.min(at + 2), b)
    } else if at > b {
        (a, b.max(at - 2))
    } else {
        (a, b)
    }
}

/// Shared body of the scope-jiggle steps (0x410c40, 0x411d60): every `period` ticks the
/// sprite (field_04) moves by its drift (field_24/28), bouncing inside a box: `calm` when
/// the owner (field_40) has neither +0x190 nor +0x194 set, else the wider `shaky` box, in
/// which the new position is also kept in field_1c/20. Boxes are (x0, x1, y0, y1).
unsafe fn jiggle_step(this: *mut u8, period: u32, calm: [i32; 4], shaky: [i32; 4]) {
    unsafe { jiggle_with(this, || (period, calm, shaky)) }
}

/// `jiggle_step` with the period and boxes chosen at step time by `pick`.
unsafe fn jiggle_with(this: *mut u8, pick: impl Fn() -> (u32, [i32; 4], [i32; 4])) {
    unsafe {
        let f30: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x30));
        f30(this);
        // Mod: asked every tick, not only when the aim moves, so the breath is heard at once.
        let breath = breath();
        let t = rd::<i32>(this, 0x14) - 1;
        wr(this, 0x14, t);
        if t > 0 {
            return;
        }
        let s: *mut u8 = rd(this, 4);
        let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x94));
        let mut x = gx(s).wrapping_add(rd(this, 0x24));
        let s: *mut u8 = rd(this, 4);
        let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x98));
        let mut y = gy(s).wrapping_add(rd(this, 0x28));
        let o: *const u8 = rd(this, 0x40);
        let shake = rd::<u32>(o, 0x190) != 0 || rd::<u32>(o, 0x194) != 0;
        let (period, calm, shaky) = pick();
        // Mod: holding the breath (Shift) keeps the sway's pace but makes it much smaller;
        // running out of breath makes it twice as fast for a while.
        let period = if breath == 2 { (period / 2).max(1) } else { period };
        wr(this, 0x14, period);
        let mut b = if shake { shaky } else { calm };
        if breath == 1 {
            let (x0, x1) = held_range(b[0], b[1], x);
            let (y0, y1) = held_range(b[2], b[3], y);
            b = [x0, x1, y0, y1];
        }
        if x < b[0] {
            x = b[0];
            wr(this, 0x24, 1i32);
        } else if x > b[1] {
            x = b[1];
            wr(this, 0x24, -1i32);
        }
        if y < b[2] {
            y = b[2];
            wr(this, 0x28, 1i32);
        } else if y > b[3] {
            y = b[3];
            wr(this, 0x28, -1i32);
        }
        if shake {
            wr(this, 0x1c, x);
            wr(this, 0x20, y);
        }
        move_sprite_to(rd(this, 4), x, y);
    }
}

/// 0x00410c40 (thiscall): scope jiggle step, every 6 ticks.
pub unsafe extern "thiscall" fn jiggle_410c40(this: *mut u8) {
    unsafe { jiggle_step(this, 6, [0x13f, 0x142, 0x1ab, 0x1b0], [0x13e, 0x142, 0x1a8, 0x1b3]) }
}

/// 0x00411d60 (thiscall): scope jiggle step, every 3 ticks.
pub unsafe extern "thiscall" fn jiggle_411d60(this: *mut u8) {
    unsafe { jiggle_step(this, 3, [0x13e, 0x142, 0x1b1, 0x1b8], [0x13d, 0x143, 0x1af, 0x1ba]) }
}

/// 0x0040a970 (thiscall, ret 16): opens the 199 x 249 dialog: image from bitmap resource
/// 0xe4 at field_90 with its sprite at field_8c, the window (0x41a540(a, b, rect, 1, 0)),
/// shown with 0x4358f5(0), the dialog setup 0x40aaa0(a, c, d) and the sprite as its
/// background (field_4c). Returns 1.
pub unsafe extern "thiscall" fn open_dialog_40a970(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> u32 {
    unsafe {
        let rc: [i32; 4] = [0, 0, 0xc7, 0xf9];
        let m = orig::cdecl1(0x0043_31a5, 8) as *mut u8;
        let img = if m.is_null() { 0 } else { orig::thiscall0(0x0041_c750, m) };
        wr(this, 0x90, img);
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let ms = state();
        load_bitmap_res(rd(this, 0x90), 0xe4, rd(ms, 8));
        orig::thiscall1(0x0041_c9b0, rd(this, 0x90), 1);
        let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
        let s = if m.is_null() { 0 } else { orig::thiscall3(0x0041_bf00, m, a, rd(this, 0x90), 0) };
        wr(this, 0x8c, s);
        let create: unsafe extern "thiscall" fn(*mut u8, u32, u32, *const i32, u32, u32) -> u32 = transmute(0x0041_a540usize);
        create(this, a, b, rc.as_ptr(), 1, 0);
        orig::thiscall1(0x0043_58f5, this, 0);
        orig::thiscall3(0x0040_aaa0, this, a, c, d);
        let s: u32 = rd(this, 0x8c);
        if s != 0 {
            wr(this, 0x4c, s);
        }
    }
    1
}

// --- batch 49 --------------------------------------------------------------------------

/// 0x0041a0c0 (thiscall): draws this scrolling view into its target at the destination
/// corner (field_0c): the source is split into up to four rects (+0x1c, +0x2c, +0x3c,
/// +0x4c) where it wraps; field_64 says how many are valid (0 means recompute them with
/// 0x419f80 and look again, 1 one rect, 2 wrapped sideways, 3 wrapped down, 4 both).
pub unsafe extern "thiscall" fn draw_view(this: *mut u8) {
    unsafe {
        if rd::<u32>(this, 4) == 0 {
            return;
        }
        loop {
            if rd::<u32>(this, 8) == 0 {
                return;
            }
            let d: *const i32 = rd(this, 0x0c);
            if d.is_null() {
                return;
            }
            let x = *d;
            let y = *d.add(1);
            let a = this.add(0x1c) as *const i32;
            let w = || *a.add(2) - *a;
            let h = || *a.add(3) - *a.add(1);
            match rd::<u32>(this, 0x64) {
                0 => {
                    orig::thiscall0(0x0041_9f80, this);
                    if rd::<u32>(this, 4) == 0 {
                        return;
                    }
                }
                1 => return copy_rect(this, a, x, y),
                2 => {
                    copy_rect(this, a, x, y);
                    return copy_rect(this, this.add(0x2c) as *const i32, w() + x, y);
                }
                3 => {
                    copy_rect(this, a, x, y);
                    return copy_rect(this, this.add(0x3c) as *const i32, x, h() + y);
                }
                4 => {
                    copy_rect(this, a, x, y);
                    copy_rect(this, this.add(0x2c) as *const i32, w() + x, y);
                    copy_rect(this, this.add(0x3c) as *const i32, x, h() + y);
                    return copy_rect(this, this.add(0x4c) as *const i32, w() + x, h() + y);
                }
                _ => return,
            }
        }
    }
}

/// 0x0040cc30 (thiscall, ret 16): opens the 320 x 329 panel: image from bitmap resource
/// 0x9f at field_90 with its sprite at field_8c, the window (0x41a540(a, b, rect, 1, 0)),
/// the panel setup 0x40cf90(a, c, d), leaves the previous screen (0x40c920), shows it
/// (0x4358f5(0)) and makes the sprite its background (field_4c). Returns 1.
pub unsafe extern "thiscall" fn open_panel_40cc30(this: *mut u8, a: u32, b: u32, c: u32, d: u32) -> u32 {
    unsafe {
        let rc: [i32; 4] = [0, 0, 0x140, 0x149];
        let m = orig::cdecl1(0x0043_31a5, 8) as *mut u8;
        let img = if m.is_null() { 0 } else { orig::thiscall0(0x0041_c750, m) };
        wr(this, 0x90, img);
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let ms = state();
        load_bitmap_res(rd(this, 0x90), 0x9f, rd(ms, 8));
        orig::thiscall1(0x0041_c9b0, rd(this, 0x90), 1);
        let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
        let s = if m.is_null() { 0 } else { orig::thiscall3(0x0041_bf00, m, a, rd(this, 0x90), 0) };
        wr(this, 0x8c, s);
        let create: unsafe extern "thiscall" fn(*mut u8, u32, u32, *const i32, u32, u32) -> u32 = transmute(0x0041_a540usize);
        create(this, a, b, rc.as_ptr(), 1, 0);
        orig::thiscall3(0x0040_cf90, this, a, c, d);
        orig::thiscall0(0x0040_c920, this);
        orig::thiscall1(0x0043_58f5, this, 0);
        let s: u32 = rd(this, 0x8c);
        if s != 0 {
            wr(this, 0x4c, s);
        }
    }
    1
}

/// 0x0040fa00 (thiscall, ret 8): starts dragging the hunter marker on the map when (x, y)
/// is inside the map view (owner field_40 -> +0x118), unless field_6c: hides the cursor,
/// clips it to the view inset by 30, clamps the point into that box (field_70/74), keeps
/// the marker's map position (field_78/7c, marker field_4c plus the view origin), sets the
/// drag flag field_68 and moves to the point (0x40fb40).
pub unsafe extern "thiscall" fn begin_map_drag(this: *mut u8, x: i32, y: i32) {
    unsafe {
        if rd::<u32>(this, 0x6c) != 0 {
            return;
        }
        let mut rc = [0i32; 4];
        let o: *const u8 = rd(this, 0x40);
        orig::thiscall1(0x0041_99f0, rd(o, 0x118), rc.as_mut_ptr() as u32);
        let (ox, oy) = (rc[0], rc[1]);
        let pt_in: unsafe extern "system" fn(*const i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a40));
        if pt_in(rc.as_ptr(), x, y) == 0 {
            return;
        }
        rc[0] += 30;
        rc[1] += 30;
        rc[3] -= 30;
        rc[2] -= 30;
        let show: unsafe extern "system" fn(i32) -> i32 = transmute(orig::import(0x0045_39f4));
        if show(0) >= 0 {
            while show(0) >= 0 {}
        }
        let clip: unsafe extern "system" fn(*const i32) -> i32 = transmute(orig::import(0x0045_39f8));
        clip(rc.as_ptr());
        let (mut x, mut y) = (x, y);
        if pt_in(rc.as_ptr(), x, y) == 0 {
            if y < rc[1] {
                y = rc[1];
            } else if y > rc[3] {
                y = rc[3];
            }
            if x < rc[0] {
                x = rc[0];
            } else if x > rc[2] {
                x = rc[2];
            }
        }
        wr(this, 0x70, x);
        wr(this, 0x74, y);
        let m: *mut u8 = rd(this, 0x4c);
        let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(m, 0x98));
        let my = gy(m);
        let m: *mut u8 = rd(this, 0x4c);
        let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(m, 0x94));
        let mx = gx(m);
        wr(this, 0x78, mx.wrapping_add(ox));
        wr(this, 0x7c, my.wrapping_add(oy));
        wr(this, 0x68, 1u32);
        orig::thiscall2(0x0040_fb40, this, x as u32, y as u32);
    }
}

// --- batch 50 --------------------------------------------------------------------------

/// 0x0040c0a0 (thiscall): spawns the deer for a hunt into the list at +0x2c: by
/// difficulty field_d4 (1, 2, 3) at least 2, 3 or 4 deer (one more half the time, re-rolled
/// each pass), each with speed 1000 / (base + rand % 160), base 50, 58 or 70, placed
/// (0x404520) again until it is at least 2000 from the hunter (0x404da0). The shipped code
/// leaves count and base unset for other difficulties; this port uses 0 and `this`.
pub unsafe extern "thiscall" fn spawn_deer(this: *mut u8) {
    unsafe {
        let (count, base) = match rd::<u32>(this, 0xd4) {
            1 => (2, 0x32),
            2 => (3, 0x3a),
            3 => (4, 0x46),
            _ => (0, this as i32),
        };
        let dist: unsafe extern "thiscall" fn(*mut u8) -> f64 = transmute(0x0040_4da0usize);
        let mut i = 0;
        while i < crt_rand() % 2 + count {
            let speed = 1000 / (crt_rand() % 160 + base);
            let m = orig::cdecl1(0x0043_31a5, 0xf0) as *mut u8;
            let deer = if m.is_null() { m } else { orig::thiscall1(0x0040_3450, m, this as u32) as *mut u8 };
            coat_hook(COAT_SPAWN, deer, core::ptr::null_mut());
            wr(deer, 0x60, speed);
            loop {
                orig::thiscall0(0x0040_4520, deer);
                if dist(deer) >= *(0x0044_1820usize as *const f64) {
                    break;
                }
            }
            orig::thiscall1(0x0043_18a8, this.add(0x2c), deer as u32);
            i += 1;
        }
    }
}

/// 0x00419f80 (thiscall): splits this view's source into the rects `draw_view` copies:
/// the scroll origin (field_14/18) wrapped into the image (field_04: width +0x14, height
/// +0x18), the first piece at +0x1c, and when the view wraps sideways (field_5c) or down
/// (field_60) the remainder pieces at +0x2c, +0x3c and +0x4c; field_64 = piece layout.
pub unsafe extern "thiscall" fn split_view(this: *mut u8) {
    unsafe {
        let img: *const u8 = rd(this, 4);
        if img.is_null() {
            return;
        }
        let d: *const i32 = rd(this, 0x0c);
        if d.is_null() {
            return;
        }
        let h = *d.add(3) - *d.add(1);
        let w = *d.add(2) - *d;
        let iw: i32 = rd(img, 0x14);
        let ih: i32 = rd(img, 0x18);
        let mut x: i32 = rd(this, 0x14);
        let mut y: i32 = rd(this, 0x18);
        while x < 0 {
            x = x.wrapping_add(iw);
        }
        while x > iw {
            x -= iw;
        }
        while y < 0 {
            y = y.wrapping_add(ih);
        }
        while y > ih {
            y -= ih;
        }
        let cw = if w > iw - x { iw - x } else { w };
        let ch = if h > ih - y { ih - y } else { h };
        let bottom = ch + y;
        let right = cw + x;
        let set: unsafe extern "system" fn(*mut u8, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        set(this.add(0x1c), x, y, right, bottom);
        wr(this, 0x64, 1u32);
        let mut rw = w;
        if rd::<u32>(this, 0x5c) != 0 {
            let d: *const i32 = rd(this, 0x0c);
            rw = *d.add(2) - *d - cw;
            if rw > 0 {
                set(this.add(0x2c), 0, y, rw, bottom);
                wr(this, 0x64, 2u32);
            }
        }
        if rd::<u32>(this, 0x60) == 0 {
            return;
        }
        let d: *const i32 = rd(this, 0x0c);
        let rh = *d.add(3) - *d.add(1) - ch;
        if rh <= 0 {
            return;
        }
        set(this.add(0x3c), x, 0, right, rh);
        wr(this, 0x64, 3u32);
        if rd::<u32>(this, 0x5c) != 0 && rw > 0 {
            set(this.add(0x4c), 0, 0, rw, rh);
            wr(this, 0x64, 4u32);
        }
    }
}

/// 0x00421340 (thiscall, ret 8): reads the "data" chunk of the in-memory WAVE file into
/// `*dst`, allocating it (GlobalAlloc moveable + GlobalLock) when `*dst` is null, else
/// reading at most `max` bytes; returns the byte count (0 without data). Same shipped
/// frame layout as `wave_data_size`.
pub unsafe extern "thiscall" fn read_wave_data(this: *mut u8, dst: *mut u32, max: u32) -> u32 {
    unsafe {
        let data: u32 = rd(this, 0x10);
        if data == 0 {
            return 0;
        }
        let mut f = [0u32; 30];
        let b = f.as_mut_ptr() as *mut u8;
        let mi = b.add(0x30);
        wr(mi, 4, 0x204d_454du32);
        wr(mi, 0x18, data);
        wr(mi, 0x14, rd::<u32>(this, 0x14));
        wr(mi, 0x30, 0u32);
        orig::thiscall0(0x0041_e140, b);
        wr(b, 0, 0x0044_3198u32);
        orig::thiscall1(0x0042_1500, b, mi as u32);
        let descend: unsafe extern "system" fn(u32, *mut u8, *mut u8, u32) -> u32 = transmute(orig::import(0x0045_3aa8));
        wr(b, 0x10, 0x4556_4157u32);
        descend(rd(b, 4), b.add(8), core::ptr::null_mut(), 0x20);
        wr(b, 0x1c, 0x6174_6164u32);
        descend(rd(b, 4), b.add(0x1c), b.add(8), 0x10);
        let size: u32 = rd(b, 0x20);
        let mut n = size;
        if *dst == 0 {
            let alloc: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3734));
            let lock: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3738));
            *dst = lock(alloc(2, size));
        } else if max < size {
            n = max;
        }
        if *dst != 0 {
            let read: unsafe extern "system" fn(u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3ab4));
            read(rd(b, 4), *dst, n);
        }
        orig::thiscall0(0x0042_0f30, b);
        n
    }
}

// --- batch 51 --------------------------------------------------------------------------

/// 0x0041e290 (thiscall, ret 8): loads an image bank from resource `id` (type at
/// 0x44b644) of `module`: the 0x30-byte header to +4, then field_10 image records of
/// 0x110 bytes, each into a new 0x114-byte image (0x420f10) appended to the list at +0x34
/// (after clearing the bank, 0x41e260), and the pixel data (field_1c + field_20 bytes) into
/// a fresh malloc block at field_50; 1, or 0 when the resource or memory is missing.
pub unsafe extern "thiscall" fn load_image_bank(this: *mut u8, id: u32, module: u32) -> u32 {
    unsafe {
        let find: unsafe extern "system" fn(u32, u32, u32) -> u32 = transmute(orig::import(0x0045_3878));
        let res = find(module, id & 0xffff, 0x0044_b644);
        if res == 0 {
            return 0;
        }
        let load: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3874));
        let h = load(module, res);
        if h == 0 {
            return 0;
        }
        let lock: unsafe extern "system" fn(u32) -> *const u8 = transmute(orig::import(0x0045_3860));
        let mut p = lock(h);
        core::ptr::copy_nonoverlapping(p, this.add(4), 0x30);
        let total = rd::<u32>(this, 0x20).wrapping_add(rd(this, 0x1c));
        let n: u32 = rd(this, 0x10);
        orig::thiscall0(0x0041_e260, this);
        p = p.add(0x30);
        for _ in 0..n {
            let m = orig::cdecl1(0x0043_31a5, 0x114) as *mut u8;
            let img = if m.is_null() { m } else { orig::thiscall0(0x0042_0f10, m) as *mut u8 };
            core::ptr::copy_nonoverlapping(p, img.add(4), 0x110);
            orig::thiscall1(0x0043_18a8, this.add(0x34), img as u32);
            p = p.add(0x110);
        }
        let old: u32 = rd(this, 0x50);
        if old != 0 {
            orig::cdecl1(0x0042_28e0, old);
        }
        let px = orig::cdecl1(0x0042_2950, total) as *mut u8;
        wr(this, 0x50, px as u32);
        if px.is_null() {
            return 0;
        }
        core::ptr::write_bytes(px, 0, total as usize);
        core::ptr::copy_nonoverlapping(p, px, total as usize);
    }
    1
}

/// 0x0041d570 (thiscall): brings the display back after losing it (e.g. task switch):
/// sets the display mode again (field_344/348/34c), restores the front surface and its
/// back buffer link (0x41c450), the work surface (field_2ec) if lost, redraws the sprites
/// of layer 0 and 1 into it (vfunc_6c with field_d8 cleared meanwhile), clears both buffers
/// (0x41c540), repaints (0x41d950) and marks the play area dirty; sets field_380.
pub unsafe extern "thiscall" fn restore_display(this: *mut u8) {
    unsafe {
        let dd: *mut u8 = rd(this, 8);
        let mode: unsafe extern "system" fn(*mut u8, u32, u32, u32, u32, u32) -> i32 = transmute(vfn(dd, 0x54));
        if mode(dd, rd(this, 0x344), rd(this, 0x348), rd(this, 0x34c), 0, 0) != 0 {
            return;
        }
        let com = |s: *const u8, slot: usize| -> i32 {
            let o: *mut u8 = rd(s, 8);
            let f: unsafe extern "system" fn(*mut u8) -> i32 = transmute(vfn(o, slot));
            f(o)
        };
        if com(rd(this, 0x2e4), 0x6c) != 0 {
            return;
        }
        orig::thiscall1(0x0041_c450, rd(this, 0x2e8), rd(this, 0x2e4));
        if com(rd(this, 0x2ec), 0x60) != 0 && com(rd(this, 0x2ec), 0x6c) != 0 {
            return;
        }
        let list: *const u8 = rd(this, 0x2f8);
        if !list.is_null() {
            let mut node: *const u8 = rd(list, 4);
            while !node.is_null() {
                let s: *mut u8 = rd(node, 8);
                node = rd(node, 0);
                if rd::<i32>(s, 0xd4) > 1 {
                    continue;
                }
                wr(s, 0xd8, 0u32);
                let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32) -> u32 = transmute(vfn(s, 0x6c));
                f(s, 0, rd(this, 0x2ec), 0);
                wr(s, 0xd8, 1u32);
            }
        }
        orig::thiscall2(0x0041_c540, rd(this, 0x2e4), 0, 0);
        orig::thiscall2(0x0041_c540, rd(this, 0x2e8), 0, 0);
        orig::thiscall0(0x0041_d950, this);
        let v: *mut u8 = rd(this, 0x2f0);
        if v.is_null() {
            return;
        }
        let mut rc = [0i32; 4];
        orig::thiscall1(0x0041_99f0, v, rc.as_mut_ptr() as u32);
        if rd::<u32>(this, 0x338) != 0 {
            orig::thiscall1(0x0041_cfa0, this, rc.as_mut_ptr() as u32);
        }
        if rd::<u32>(this, 0x33c) != 0 {
            orig::thiscall1(0x0041_d040, this, rc.as_mut_ptr() as u32);
        }
        wr(this, 0x380, 1u32);
    }
}

/// 0x0041b6f0 (thiscall, ret 4): like `fit_ctrl` for a control whose display is field_48:
/// fits the window over its sprite (field_44, needs a view and field_3c), and when visible
/// redraws the sprite and copies its rect to the front surface with BltFast, falling back
/// to a waiting Blt; 0 when that also fails, else 1.
pub unsafe extern "thiscall" fn fit_ctrl_41b6f0(this: *mut u8, _a: u32) -> u32 {
    unsafe {
        let sp: *mut u8 = rd(this, 0x44);
        if sp.is_null() || rd::<u32>(sp, 0x8c) == 0 || rd::<u32>(this, 0x3c) == 0 {
            return 0;
        }
        let mut rc = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(sp, 0x30));
        get(sp, rc.as_mut_ptr());
        let mv: unsafe extern "thiscall" fn(*mut u8, i32, i32, i32, i32, u32) -> u32 = transmute(0x0043_5d1ausize);
        mv(this, rc[0], rc[1], rc[2] - rc[0], rc[3] - rc[1], 0);
        if orig::thiscall0(0x0043_5dd1, this) == 0 {
            return 1;
        }
        let sp: *const u8 = rd(this, 0x44);
        let d: *const u8 = rd(this, 0x48);
        orig::thiscall1(0x0041_9ad0, rd(sp, 0x8c), rd(d, 0x2e8));
        let sp: *const u8 = rd(this, 0x44);
        orig::thiscall1(0x0041_9da0, rd(sp, 0x8c), rc.as_mut_ptr() as u32);
        let sp: *mut u8 = rd(this, 0x44);
        let f84: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(sp, 0x84));
        f84(sp);
        let sp: *const u8 = rd(this, 0x44);
        mark_dirty(rd(sp, 0x8c), rc.as_mut_ptr(), 0);
        let d: *const u8 = rd(this, 0x48);
        let back: *const u8 = rd(d, 0x2e8);
        let front: *const u8 = rd(d, 0x2e4);
        let dst: *mut u8 = rd(front, 8);
        let fast: unsafe extern "system" fn(*mut u8, i32, i32, u32, *mut i32, u32) -> i32 = transmute(vfn(dst, 0x1c));
        if fast(dst, rc[0], rc[1], rd(back, 8), rc.as_mut_ptr(), 0x10) == 0 {
            return 1;
        }
        let mut fx = [0u32; 25];
        fx[0] = 0x64;
        let d: *const u8 = rd(this, 0x48);
        let back: *const u8 = rd(d, 0x2e8);
        let front: *const u8 = rd(d, 0x2e4);
        let dst: *mut u8 = rd(front, 8);
        let blt: unsafe extern "system" fn(*mut u8, *const i32, u32, *const i32, u32, *mut u32) -> i32 = transmute(vfn(dst, 0x14));
        if blt(dst, rc.as_ptr(), rd(back, 8), rc.as_ptr(), 0x0100_0000, fx.as_mut_ptr()) != 0 {
            return 0;
        }
    }
    1
}

// --- batch 52 --------------------------------------------------------------------------

/// 0x00414810 (thiscall): clears the trophy-room records (when field_44 is set): for each
/// of "First" .. "Fifth" writes an empty Name and zero Time and Info through the app
/// (field_48) profile.
pub unsafe extern "thiscall" fn clear_records(this: *mut u8) {
    unsafe {
        if rd::<u32>(this, 0x44) == 0 {
            return;
        }
        for sec in [0x0044_b390u32, 0x0044_b378, 0x0044_b370, 0x0044_b368, 0x0044_b360] {
            orig::thiscall3(0x0043_9d27, rd(this, 0x48), sec, 0x0044_b1fc, 0x0044_f700);
            orig::thiscall3(0x0043_9cb2, rd(this, 0x48), sec, 0x0044_b388, 0);
            orig::thiscall3(0x0043_9cb2, rd(this, 0x48), sec, 0x0044_b380, 0);
        }
        // Their coats too: a null entry deletes the whole section.
        orig::thiscall3(0x0043_9d27, rd(this, 0x48), COATS.as_ptr() as u32, 0, 0);
    }
}

/// 0x00404590 (thiscall): picks where this deer wanders next (target +0xa0/+0xa8): one
/// time in five anywhere 1000..8999 on each axis, else up to 250 either way of the old
/// target; retried until no sign (type 0x13 in the game's object list, field_58) is
/// within 1000 of it.
pub unsafe extern "thiscall" fn pick_wander_spot(this: *mut u8) {
    unsafe {
        let c250 = *(0x0044_1430usize as *const f64);
        let c1000 = *(0x0044_1410usize as *const f64);
        loop {
            if crt_rand() % 5 == 0 {
                let y = (crt_rand() % 8000 + 1000) as f64;
                let x = (crt_rand() % 8000 + 1000) as f64;
                wr(this, 0xa8, y);
                wr(this, 0xa0, x);
            } else {
                let ox: f64 = rd(this, 0xa0);
                let oy: f64 = rd(this, 0xa8);
                let y = (crt_rand() % 500) as f64 + oy - c250;
                wr(this, 0xa8, y);
                let x = (crt_rand() % 500) as f64 + ox - c250;
                wr(this, 0xa0, x);
            }
            let mut ok = true;
            let mut o = orig::thiscall0(0x0040_b970, rd(this, 0x58)) as *const u8;
            while !o.is_null() {
                if rd::<u32>(o, 0x28) == 0x13 {
                    let dx = rd::<f64>(o, 0x10) - rd::<f64>(this, 0xa0);
                    let dy = rd::<f64>(o, 0x18) - rd::<f64>(this, 0xa8);
                    let d = (dx * dx + dy * dy).sqrt();
                    if !(d >= c1000) {
                        ok = false;
                    }
                }
                o = orig::thiscall0(0x0040_b990, rd(this, 0x58)) as *const u8;
            }
            if ok {
                return;
            }
        }
    }
}

/// 0x0041a540 (thiscall, ret 20): creates this dialog window ("SDialog Window", arrow
/// cursor) at `rect` under `parent` with id `id`, then its 0x3c-byte surface sized to the
/// rect (0x41be90) in field_48 and its 0xa8-byte view on the display's back buffer
/// (0x4196a0) in field_50, clipped to the rect; keeps the display (field_44) and `flag`
/// (field_84). 0 when an argument is missing or the window fails.
pub unsafe extern "thiscall" fn create_dialog(this: *mut u8, disp: *mut u8, parent: u32, rect: *const i32, id: u32, flag: u32) -> u32 {
    unsafe {
        if disp.is_null() || parent == 0 || rect.is_null() {
            return 0;
        }
        let mut cur = *(0x0044_f710usize as *const u32);
        if cur == 0 {
            let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
            let load: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3a44));
            cur = load(rd(state(), 8), 0x7f00);
        }
        let reg: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(0x0043_435eusize);
        let cls = reg(0, cur, 0, 0);
        let create: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, *const i32, u32, u32, u32) -> i32 = transmute(0x0043_3d4busize);
        if create(this, cls, 0x0044_b594, 0, rect, parent, id, 0) == 0 {
            return 0;
        }
        let old: *mut u8 = rd(this, 0x48);
        if !old.is_null() {
            vdelete(old);
        }
        let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
        let surf = if m.is_null() {
            0
        } else {
            orig::thiscall3(0x0041_be90, m, disp as u32, (*rect.add(2) - *rect) as u32, (*rect.add(3) - *rect.add(1)) as u32)
        };
        wr(this, 0x48, surf);
        let m = orig::cdecl1(0x0043_31a5, 0xa8) as *mut u8;
        let view = if m.is_null() {
            0
        } else {
            let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, u32, u32, u32, u32) -> u32 = transmute(0x0041_96a0usize);
            f(m, disp, rd(this, 0x48), rd(disp, 0x2e8), 0, 0, 0)
        };
        wr(this, 0x50, view);
        set_view_rect(view as *mut u8, rect as u32);
        wr(this, 0x44, disp as u32);
        wr(this, 0x84, flag);
    }
    1
}

// --- batch 53 --------------------------------------------------------------------------

/// 0x00406980 (thiscall): edge scrolling of the hunt view (when field_18c is set): the
/// cursor within 25 px of the left/right or 13 px of the top/bottom scrolls by a power of
/// two that grows toward the edge, plus any queued scroll (field_190/194); the range band
/// (field_08) follows the view centre (wrapped at 2560); the queue is cleared.
pub unsafe extern "thiscall" fn edge_scroll(this: *mut u8) {
    unsafe {
        if rd::<u32>(this, 0x18c) == 0 {
            return;
        }
        let mut pt = [0i32; 2];
        let get: unsafe extern "system" fn(*mut i32) -> i32 = transmute(orig::import(0x0045_3a14));
        if get(pt.as_mut_ptr()) == 0 {
            return;
        }
        let x = pt[0];
        let dx = if x < 0x19 {
            (-1i32).wrapping_shl((4 - x / 6) as u32)
        } else if x > 0x266 {
            1i32.wrapping_shl((4 - (0x27f - x) / 6) as u32)
        } else {
            0
        };
        let y = pt[1];
        let dy = if y < 0x0d {
            (-1i32).wrapping_shl((3 - y / 4) as u32)
        } else if y > 0x1d2 {
            1i32.wrapping_shl((3 - (0x1df - y) / 4) as u32)
        } else {
            0
        };
        let d: *const u8 = rd(this, 0x80);
        scroll_by(rd(d, 0x2f0), dx.wrapping_add(rd(this, 0x190)), dy.wrapping_add(rd(this, 0x194)));
        let mut rc = [0i32; 4];
        let d: *const u8 = rd(this, 0x80);
        orig::thiscall1(0x0041_9990, rd(d, 0x2f0), rc.as_mut_ptr() as u32);
        if rc[0] + 0x140 > 0xa00 {
            let off: unsafe extern "system" fn(*mut i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a18));
            off(rc.as_mut_ptr(), -0xa00, 0);
        }
        set_range_band(rd(this, 8), rc[0] + 0x140);
        wr(this, 0x194, 0u32);
        wr(this, 0x190, 0u32);
    }
}

/// 0x004197d0 (thiscall, ret 8): turns `rc` from image coordinates into view coordinates:
/// with `flag` just offsets it by the scroll origin (field_14/18); otherwise subtracts the
/// origin, taking the wrap of the image (field_04 size +0x14/+0x18) into account where the
/// view (field_0c) straddles the seam or wraps (field_5c sideways, field_60 down).
pub unsafe extern "thiscall" fn image_to_view(this: *mut u8, rc: *mut i32, flag: u32) {
    unsafe {
        let img: *const u8 = rd(this, 4);
        if img.is_null() || rd::<u32>(this, 8) == 0 || rc.is_null() {
            return;
        }
        if flag != 0 {
            let off: unsafe extern "system" fn(*mut i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a18));
            off(rc, rd(this, 0x14), rd(this, 0x18));
            return;
        }
        let v: *const i32 = rd(this, 0x0c);
        // per axis: (origin field, image size field, view index, wrap flag, rect index)
        for (of, sf, vl, wf, rl) in [(0x14usize, 0x14usize, 0usize, 0x5cusize, 0usize), (0x18, 0x18, 1, 0x60, 1)] {
            let size: i32 = rd(img, sf);
            let o: i32 = rd(this, of);
            let left = size - o;
            let vw = *v.add(vl + 2) - *v.add(vl);
            let lo = rc.add(rl);
            let hi = rc.add(rl + 2);
            if vw > left {
                if *hi <= o {
                    *lo += left;
                    *hi += left;
                } else {
                    *lo -= o;
                    *hi -= rd::<i32>(this, of);
                }
            } else if rd::<u32>(this, wf) != 0 && *hi > size && *hi - size > o {
                *lo -= o + size;
                *hi = *hi - size - rd::<i32>(this, of);
            } else {
                *lo -= o;
                *hi -= rd::<i32>(this, of);
            }
        }
    }
}

/// 0x0040be60 (thiscall): draws the map markers with the shared marker sprite (field_1c):
/// when signs are shown (field_e0) every stand (type 0x12, frame 0x2d) and sign (0x13,
/// frame 0x2b) at 299 / 10000 scale; when animals are shown (field_dc) every animal
/// (0x40b9b0 / 0x40b9d0) with frame 0x2c at 3 / 100 scale. y is flipped (299 or 300 -).
pub unsafe extern "thiscall" fn draw_map_markers(this: *mut u8) {
    unsafe {
        let attach = |frame: u32| {
            let m: *mut u8 = rd(this, 0x1c);
            orig::thiscall1(0x0041_8200, m, frame);
            let g: *const u8 = rd(this, 0x24);
            let d: *const u8 = rd(g, 0x80);
            orig::thiscall2(0x0041_7c60, rd(this, 0x1c), 0, rd(d, 0x2f0));
            let m: *mut u8 = rd(this, 0x1c);
            wr(m, 0xd8, 1u32);
        };
        let redraw = || {
            let m: *mut u8 = rd(this, 0x1c);
            let f: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(m, 0x84));
            f(m);
        };
        if rd::<u32>(this, 0xe0) != 0 {
            let c299 = *(0x0044_17f0usize as *const f64);
            let k = *(0x0044_17f8usize as *const f64);
            let mut o = orig::thiscall0(0x0040_b970, this) as *const u8;
            while !o.is_null() {
                let y = (c299 - rd::<f64>(o, 0x18) * c299 * k) as i32;
                let x = (rd::<f64>(o, 0x10) * c299 * k) as i32;
                move_sprite_to(rd(this, 0x1c), x, y);
                let frame = match rd::<u32>(o, 0x28) {
                    0x12 => Some(0x2d),
                    0x13 => Some(0x2b),
                    _ => None,
                };
                if let Some(f) = frame {
                    attach(f);
                    redraw();
                }
                o = orig::thiscall0(0x0040_b990, this) as *const u8;
            }
        }
        if rd::<u32>(this, 0xdc) != 0 {
            let mut o = orig::thiscall0(0x0040_b9b0, this) as *const u8;
            attach(0x2c);
            let c3 = *(0x0044_1800usize as *const f64);
            let k = *(0x0044_1808usize as *const f64);
            let c300 = *(0x0044_1810usize as *const f64);
            while !o.is_null() {
                let y = (c300 - rd::<f64>(o, 0x18) * c3 * k) as i32;
                let x = (rd::<f64>(o, 0x10) * c3 * k) as i32;
                move_sprite_to(rd(this, 0x1c), x, y);
                redraw();
                o = orig::thiscall0(0x0040_b9d0, this) as *const u8;
            }
        }
    }
}

// --- batch 54 --------------------------------------------------------------------------

/// 0x00404be0 (thiscall): this deer remembers the nearest stand (type 0x12) at +0xb8/+0xc0
/// and the nearest sign (type 0x13) at +0xd0/+0xd8 among the game's objects (field_58):
/// a candidate replaces the stored one when strictly closer to the deer.
pub unsafe extern "thiscall" fn note_nearest_marks(this: *mut u8) {
    unsafe {
        let mut o = orig::thiscall0(0x0040_b970, rd(this, 0x58)) as *const u8;
        while !o.is_null() {
            for (ty, slot) in [(0x12u32, 0xb8usize), (0x13, 0xd0)] {
                if rd::<u32>(o, 0x28) != ty {
                    continue;
                }
                let x: f64 = rd(this, 0x10);
                let y: f64 = rd(this, 0x18);
                let (nx, ny) = (x - rd::<f64>(o, 0x10), y - rd::<f64>(o, 0x18));
                let (sx, sy) = (x - rd::<f64>(this, slot), y - rd::<f64>(this, slot + 8));
                let dn = (nx * nx + ny * ny).sqrt();
                let ds = (sx * sx + sy * sy).sqrt();
                if ds > dn {
                    wr(this, slot, rd::<f64>(o, 0x10));
                    wr(this, slot + 8, rd::<f64>(o, 0x18));
                }
            }
            o = orig::thiscall0(0x0040_b990, rd(this, 0x58)) as *const u8;
        }
    }
}

/// 0x00410ae0 (thiscall): the deer-down step: the first time (field_30 != 4) drops a
/// marker (`place_marker`), counts the kill (global 0x44f6f8), puts the blood/fall sprite
/// (field_a0, frame 0) 80 px above the deer in map coordinates, adds it to the scene and
/// plays sound 0xb8; afterwards counts field_14 down and then switches to state 5 with
/// field_28 = 15.
pub unsafe extern "thiscall" fn deer_down_step(this: *mut u8) {
    unsafe {
        wr(this, 0x2c, 4u32);
        if rd::<u32>(this, 0x30) == 4 {
            let t = rd::<i32>(this, 0x14) - 1;
            wr(this, 0x14, t);
            if t < 0 {
                wr(this, 0x28, 0xfu32);
                wr(this, 0x14, 3u32);
                wr(this, 0x2c, 5u32);
            }
            return;
        }
        place_marker(this);
        *(0x0044_f6f8usize as *mut u32) += 1;
        let f30: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x30));
        f30(this);
        let s: *mut u8 = rd(this, 4);
        let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x98));
        let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x94));
        let y1 = gy(s) - 0x50;
        let x1 = gx(s);
        let y2 = gy(s) - 0x50;
        let x2 = gx(s);
        let mut rc: [i32; 4] = [x2, y2, x1, y1];
        let o: *const u8 = rd(this, 0x40);
        mark_dirty(rd(o, 0x118), rc.as_mut_ptr(), 1);
        move_sprite_to(rd(this, 0xa0), rc[0], rc[1]);
        show_frame(rd(this, 0xa0), 0);
        let b: *mut u8 = rd(this, 0xa0);
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(b, 0x30));
        get(b, rc.as_mut_ptr());
        let o: *mut u8 = rd(this, 0x40);
        let l = o.add(0xf0);
        let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut i32, u32) -> u32 = transmute(vfn(l, 0x14));
        f(l, 0, 4, rc.as_mut_ptr(), 0);
        let o: *mut u8 = rd(this, 0x40);
        add_sprite_sorted(o.add(0xd4), rd(this, 0xa0));
        orig::thiscall1(0x0041_9140, rd(this, 0x3c), 0xb8);
        orig::thiscall2(0x0041_9300, rd(this, 0x3c), 0xb8, 0);
        orig::thiscall2(0x0041_9030, rd(this, 0x3c), 0xb8, 0);
        wr(this, 0x14, 3u32);
        wr(this, 0x30, 4u32);
    }
}

/// 0x00409d90 (thiscall): runs the 0xe8-byte panel of `ctor_screen_40ca10` (made from
/// field_80, field_6c, field_a8, field_128) seeded with the CString +0x198 and the values
/// +0x19c..+0x1a8; when it returns 1 they are copied back. The panel is deleted either
/// way; returns whether it was accepted.
pub unsafe extern "thiscall" fn run_panel_409d90(this: *mut u8) -> u32 {
    unsafe {
        orig::thiscall0(0x0040_c920, this);
        let m = orig::cdecl1(0x0043_31a5, 0xe8) as *mut u8;
        let p = if m.is_null() {
            m
        } else {
            ctor_screen_40ca10(m, rd(this, 0x80), rd(this, 0x6c), rd(this, 0xa8), rd(this, 0x128))
        };
        wr(this, 0x74, p as u32);
        orig::thiscall1(0x0043_6286, p.add(0xd4), this.add(0x198) as u32);
        for k in 0..4 {
            let p: *mut u8 = rd(this, 0x74);
            wr(p, 0xd8 + k * 4, rd::<u32>(this, 0x19c + k * 4));
        }
        let p: *mut u8 = rd(this, 0x74);
        let run: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(p, 0xc8));
        let ok = run(p) == 1;
        let p: *mut u8 = rd(this, 0x74);
        if ok {
            orig::thiscall1(0x0043_6286, this.add(0x198), p.add(0xd4) as u32);
            for k in 0..4 {
                wr(this, 0x19c + k * 4, rd::<u32>(p, 0xd8 + k * 4));
            }
        }
        if !p.is_null() {
            vdelete(p);
        }
        wr(this, 0x74, 0u32);
        ok as u32
    }
}

// --- batch 55 --------------------------------------------------------------------------

/// 0x00410e50 (thiscall): steps a falling-target animation: in state 3 shows frame 2 of
/// the companion sprite (field_a0) and lifts it 2 px while the main sprite (field_04)
/// drops 2 px; past y 580 it goes to state 6, deletes field_0c, marks the companion's
/// rect dirty, tells the owner's listener (field_40 + 0xc8) and drops the companion from
/// the scene. In other states it starts sound 0xb9 once and resets when it has stopped.
pub unsafe extern "thiscall" fn fall_target_step(this: *mut u8) -> u32 {
    unsafe {
        let f30: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x30));
        f30(this);
        if rd::<u32>(this, 0x38) == 3 {
            show_frame(rd(this, 0xa0), 2);
            let c: *mut u8 = rd(this, 0xa0);
            let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(c, 0x98));
            let cy = gy(c) - 2;
            let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(c, 0x94));
            let cx = gx(c);
            move_sprite_to(rd(this, 0xa0), cx, cy);
            let s: *mut u8 = rd(this, 4);
            let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x94));
            let x = gx(s);
            let s: *mut u8 = rd(this, 4);
            let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x98));
            let y = gy(s) + 2;
            move_sprite_to(rd(this, 4), x, y);
            if y <= 0x244 {
                return 0;
            }
            wr(this, 0x38, 6u32);
            let p: *mut u8 = rd(this, 0x0c);
            if !p.is_null() {
                vdelete(p);
            }
            wr(this, 0x0c, 0u32);
            let mut rc = [0i32; 4];
            let c: *mut u8 = rd(this, 0xa0);
            let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(c, 0x30));
            get(c, rc.as_mut_ptr());
            let o: *const u8 = rd(this, 0x40);
            mark_dirty(rd(o, 0x118), rc.as_mut_ptr(), 0);
            let o: *mut u8 = rd(this, 0x40);
            let l = o.add(0xc8);
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut i32, u32) -> u32 = transmute(vfn(l, 0x14));
            f(l, 0, 4, rc.as_mut_ptr(), 0);
            let o: *mut u8 = rd(this, 0x40);
            return remove_sprite(o.add(0xd4), rd(this, 0xa0));
        }
        if rd::<u32>(this, 0x98) == 0 {
            wr(this, 0x98, 1u32);
            orig::thiscall2(0x0041_9030, rd(this, 0x3c), 0xb9, 0);
        }
        let mut st: u32 = 0;
        orig::thiscall2(0x0041_9420, rd(this, 0x3c), 0xb9, &mut st as *mut u32 as u32);
        if st != 1 {
            wr(this, 0x2c, 2u32);
            wr(this, 0x30, 0u32);
            wr(this, 0x14, 6u32);
            wr(this, 0x24, 1u32);
            wr(this, 0x28, 1u32);
            wr(this, 0x98, 0u32);
            wr(this, 0x9c, 0u32);
        }
        0
    }
}

/// 0x00412d80 (thiscall, ret 8): opens the full-screen popup over `parent`: keeps parent
/// (field_44) and game `g` (field_40), makes its picture sprite (image 0x27 of the game's
/// bank) centred above y 425 in field_64, and creates a WS_POPUP window covering the screen
/// with cursor resource 0x68 (0x41bda0).
pub unsafe extern "thiscall" fn open_popup_412d80(this: *mut u8, parent: u32, g: *const u8) -> u32 {
    unsafe {
        wr(this, 0x44, parent);
        wr(this, 0x40, g as u32);
        let m = orig::cdecl1(0x0043_31a5, 0xf4) as *mut u8;
        let s = if m.is_null() {
            m
        } else {
            let g: *const u8 = rd(this, 0x40);
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32, u32) -> *mut u8 = transmute(0x0041_7ad0usize);
            f(m, 0, 0, 1, rd(g, 0xa8), 0x27, rd(g, 0x124))
        };
        wr(this, 0x64, s as u32);
        orig::thiscall2(0x0041_80d0, s, 0, 0);
        let s: *const u8 = rd(this, 0x64);
        let fr: *const i32 = rd(s, 0x74);
        let h = if fr.is_null() { 0 } else { *fr.add(4) - *fr.add(2) };
        let w = if fr.is_null() { 0 } else { *fr.add(3) - *fr.add(1) };
        move_sprite_to(rd(this, 0x64), 0x140 - w / 2, 0x1a9 - h);
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let load: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3a44));
        let cur = load(rd(state(), 8), 0x68);
        let metric: unsafe extern "system" fn(i32) -> i32 = transmute(orig::import(0x0045_3a00));
        let cy = metric(1);
        let cx = metric(0);
        let rc: [i32; 4] = [0, 0, cx, cy];
        let reg: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(0x0043_435eusize);
        let cls = reg(3, cur, 0, 0);
        let create: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, *const i32, u32, u32, u32) -> u32 = transmute(0x0041_bda0usize);
        create(this, 0, cls, 0x0044_b334, 0x8000_0000, rc.as_ptr(), parent, 0, 0)
    }
}

/// 0x0040a3d0 (thiscall): loads the saved settings from the "Settings" profile section:
/// Name into +0x198, the Options bits into +0x19c/+0x1a0/+0x1a4, the hunting area from
/// "Weapon" (1 ??? 0x16, 2 ??? 7, else 0x15) into +0x1a8 and the map picture id from "Map"
/// (1 ??? 0x8d, 2 ??? 0xaa, 3 ??? 0x8b, else 0xab) into field_20.
pub unsafe extern "thiscall" fn load_settings(this: *mut u8) {
    unsafe {
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let app: *mut u8 = rd(state(), 4);
        let get_int = |entry: u32| orig::thiscall3(0x0043_c7ff, app, 0x0044_b220, entry, 0);
        let area = get_int(0x0044_b22c);
        let opts = get_int(0x0044_b218);
        let map = get_int(0x0044_b214);
        let mut tmp: u32 = 0;
        let get_str: unsafe extern "thiscall" fn(*mut u8, *mut u32, u32, u32, u32) -> *mut u32 = transmute(0x0043_c86busize);
        let s = get_str(app, &mut tmp, 0x0044_b220, 0x0044_b1fc, 0x0044_b204);
        orig::thiscall1(0x0043_6286, this.add(0x198), s as u32);
        orig::thiscall0(0x0043_61d2, &mut tmp as *mut u32 as *mut u8);
        wr(this, 0x19c, opts & 1);
        wr(this, 0x1a0, opts & 2);
        wr(this, 0x1a4, opts & 4);
        wr(this, 0x1a8, match area { 1 => 0x16u32, 2 => 7, _ => 0x15 });
        wr(this, 0x20, match map { 1 => 0x8du32, 2 => 0xaa, 3 => 0x8b, _ => 0xab });
    }
}

// --- batch 56 --------------------------------------------------------------------------

/// 0x0040fb40 (thiscall, ret 8): drag step on the map (unless field_6c): redraws the map
/// view and markers, draws the drag line from the start point (field_78/7c) to (x, y)
/// through a GDI DC on the back buffer (retrying while the surface is still drawing),
/// keeps (x, y) in field_70/74, moves the hunter marker (field_4c, 0x418080) there in view
/// coordinates and flips.
pub unsafe extern "thiscall" fn map_drag_step(this: *mut u8, x: i32, y: i32) {
    unsafe {
        if rd::<u32>(this, 0x6c) != 0 {
            return;
        }
        let mut rc = [0i32; 4];
        let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        set(rc.as_mut_ptr(), rd(this, 0x78), rd(this, 0x7c), rd(this, 0x70), rd(this, 0x74));
        orig::thiscall0(0x0043_9f39, rc.as_mut_ptr() as *mut u8);
        rc[3] += 1;
        rc[2] += 1;
        let m: *mut u8 = rd(this, 0x4c);
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(m, 0x30));
        get(m, rc.as_mut_ptr());
        let o: *const u8 = rd(this, 0x40);
        draw_view(rd(o, 0x118));
        let o: *const u8 = rd(this, 0x40);
        draw_map_markers(rd(o, 4));
        let back = || {
            let o: *const u8 = rd(this, 0x40);
            let d: *const u8 = rd(o, 0x80);
            rd::<*mut u8>(d, 0x2e8)
        };
        let mut hdc: u32 = 0;
        let mut hr;
        loop {
            hr = orig::thiscall1(0x0041_c6a0, back(), &mut hdc as *mut u32 as u32);
            if hr != 0x8876_021c {
                break;
            }
        }
        if hr == 0 {
            let from: unsafe extern "system" fn(u32) -> *mut u8 = transmute(0x0043_7a13usize);
            let dc = from(hdc);
            let rop: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(dc, 0x2c));
            rop(dc, 4);
            let mut pt = [0i32; 2];
            orig::thiscall3(0x0043_7eb6, dc, pt.as_mut_ptr() as u32, rd(this, 0x78), rd(this, 0x7c));
            orig::thiscall2(0x0043_7f02, dc, x as u32, y as u32);
            orig::thiscall1(0x0041_c6c0, back(), hdc);
        }
        wr(this, 0x70, x);
        wr(this, 0x74, y);
        let o: *const u8 = rd(this, 0x40);
        orig::thiscall1(0x0041_99f0, rd(o, 0x118), rc.as_mut_ptr() as u32);
        orig::thiscall2(0x0041_8080, rd(this, 0x4c), (x - rc[0]) as u32, (y - rc[1]) as u32);
        let m: *mut u8 = rd(this, 0x4c);
        let f84: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(m, 0x84));
        f84(m);
        let o: *const u8 = rd(this, 0x40);
        let d: *const u8 = rd(o, 0x80);
        orig::thiscall0(0x0041_c5b0, rd(d, 0x2e4));
    }
}

/// 0x0041c260 (thiscall, ret 12): builds this surface from bitmap `bmp` on display `disp`:
/// an off-screen surface of the bitmap's size (made once in video memory and again, which
/// is the one kept, in system memory, as shipped), its IDirectDrawSurface2 (field_08), the
/// bitmap's transparent index as colour key when `keyed`, then copies the pixels in
/// (0x41c910, 0x41c4d0); 1, or 0 on failure with the fields cleared.
pub unsafe extern "thiscall" fn surface_from_bitmap(this: *mut u8, disp: *mut u8, bmp: *mut u8, keyed: u32) -> u32 {
    unsafe {
        if disp.is_null() || rd::<u32>(disp, 8) == 0 {
            return 0;
        }
        wr(this, 0x24, disp as u32);
        if bmp.is_null() {
            return 0;
        }
        let mut sd = [0u32; 27];
        sd[0] = 0x6c;
        sd[1] = 7;
        wr(this, 0x28, 0x40u32);
        sd[0x68 / 4] = 0x4040;
        let w = orig::thiscall0(0x0041_c930, bmp);
        sd[3] = w;
        wr(this, 0x14, w);
        let h = orig::thiscall0(0x0041_c940, bmp);
        sd[2] = h;
        wr(this, 0x18, h);
        let create = |sd: *mut u32| -> i32 {
            let d: *const u8 = rd(this, 0x24);
            let dd: *mut u8 = rd(d, 8);
            let f: unsafe extern "system" fn(*mut u8, *mut u32, *mut u8, u32) -> i32 = transmute(vfn(dd, 0x18));
            f(dd, sd, this.add(4), 0)
        };
        create(sd.as_mut_ptr());
        sd[0x68 / 4] = rd::<u32>(this, 0x28) | 0x800;
        let hr = create(sd.as_mut_ptr());
        if hr != 0 {
            dd_error(rd(this, 0x24), hr);
            for o in [0x28, 0x18, 0x14, 4] {
                wr(this, o, 0u32);
            }
            return 0;
        }
        let s: *mut u8 = rd(this, 4);
        let qi: unsafe extern "system" fn(*mut u8, u32, *mut u8) -> i32 = transmute(vfn(s, 0));
        if qi(s, 0x0044_5f18, this.add(8)) != 0 {
            wr(this, 8, 0u32);
            let s: *mut u8 = rd(this, 4);
            let rel: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(s, 8));
            rel(s);
            for o in [4, 0x28, 0x18, 0x14] {
                wr(this, o, 0u32);
            }
            return 0;
        }
        wr(this, 0x0c, bmp as u32);
        if keyed != 0 {
            let key = orig::thiscall0(0x0041_c9d0, bmp);
            wr(this, 0x20, key);
            let s2: *mut u8 = rd(this, 8);
            if !s2.is_null() {
                let ck: [u32; 2] = [key, key];
                let f: unsafe extern "system" fn(*mut u8, u32, *const u32) -> i32 = transmute(vfn(s2, 0x74));
                f(s2, 8, ck.as_ptr());
            }
        }
        orig::thiscall3(0x0041_c910, rd(this, 0x0c), this as u32, 0, 0);
        orig::thiscall0(0x0041_c4d0, this);
    }
    1
}

/// 0x00420380 (thiscall, ret 8): loads an 8-bit uncompressed DIB from RT_BITMAP resource
/// `id` of `module`: the 0x428-byte header and palette into a new block (field_0c) and the
/// pixels (biSizeImage, or computed from 4-byte aligned rows) into another (field_10),
/// freeing the old ones (the bits only when owned, field_14); 1, or 0 on failure.
pub unsafe extern "thiscall" fn load_dib_res(this: *mut u8, id: u32, module: u32) -> u32 {
    unsafe {
        let find: unsafe extern "system" fn(u32, u32, u32) -> u32 = transmute(orig::import(0x0045_3878));
        let res = find(module, id & 0xffff, 2);
        if res == 0 {
            return 0;
        }
        let load: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3874));
        let h = load(module, res);
        if h == 0 {
            return 0;
        }
        let lock: unsafe extern "system" fn(u32) -> *const u8 = transmute(orig::import(0x0045_3860));
        let p = lock(h);
        if p.is_null() {
            return 0;
        }
        let mut hdr = [0u32; 10];
        core::ptr::copy_nonoverlapping(p, hdr.as_mut_ptr() as *mut u8, 0x28);
        let hb = hdr.as_mut_ptr() as *mut u8;
        if hdr[0] != 0x28 || rd::<u16>(hb, 0x0e) != 8 || hdr[4] != 0 {
            return 0;
        }
        orig::cdecl1(0x0042_0500, hb as u32);
        let mut size = hdr[5];
        if size == 0 {
            let ht = (hdr[2] as i32).wrapping_abs();
            size = ((hdr[1] as i32 + 3) & !3).wrapping_mul(ht) as u32;
        }
        let bi = orig::cdecl1(0x0042_2950, 0x428) as *mut u8;
        if bi.is_null() {
            return 0;
        }
        core::ptr::copy_nonoverlapping(p, bi, 0x428);
        let bits = orig::cdecl1(0x0042_2950, size) as *mut u8;
        if bits.is_null() {
            orig::cdecl1(0x0042_28e0, bi as u32);
            return 0;
        }
        core::ptr::copy_nonoverlapping(p.add(0x428), bits, size as usize);
        let old: u32 = rd(this, 0x0c);
        if old != 0 {
            orig::cdecl1(0x0042_28e0, old);
        }
        wr(this, 0x0c, bi as u32);
        if rd::<u32>(this, 0x14) != 0 {
            let ob: u32 = rd(this, 0x10);
            if ob != 0 {
                orig::cdecl1(0x0042_28e0, ob);
            }
        }
        wr(this, 0x10, bits as u32);
    }
    1
}

// --- batch 57 --------------------------------------------------------------------------

/// 0x00411bf0 (thiscall): the down step for the second animal kind (see `deer_down_step`):
/// counts the kill in global 0x44f6fc and field_50, puts its sprite (field_a4) at 20 px
/// right of and 80 px above the animal and plays sound 0x99.
pub unsafe extern "thiscall" fn animal_down_step(this: *mut u8) {
    unsafe {
        wr(this, 0x2c, 4u32);
        if rd::<u32>(this, 0x30) == 4 {
            let t = rd::<i32>(this, 0x14) - 1;
            wr(this, 0x14, t);
            if t < 0 {
                wr(this, 0x28, 0xfu32);
                wr(this, 0x14, 3u32);
                wr(this, 0x2c, 5u32);
            }
            return;
        }
        place_marker(this);
        *(0x0044_f6fcusize as *mut u32) += 1;
        wr(this, 0x50, rd::<u32>(this, 0x50).wrapping_add(1));
        let f30: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x30));
        f30(this);
        let s: *mut u8 = rd(this, 4);
        let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x98));
        let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x94));
        let y1 = gy(s) - 0x50;
        let x1 = gx(s) + 0x14;
        let y2 = gy(s) - 0x50;
        let x2 = gx(s) + 0x14;
        let mut rc: [i32; 4] = [x2, y2, x1, y1];
        let o: *const u8 = rd(this, 0x40);
        mark_dirty(rd(o, 0x118), rc.as_mut_ptr(), 1);
        move_sprite_to(rd(this, 0xa4), rc[0], rc[1]);
        show_frame(rd(this, 0xa4), 0);
        let b: *mut u8 = rd(this, 0xa4);
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(b, 0x30));
        get(b, rc.as_mut_ptr());
        let o: *mut u8 = rd(this, 0x40);
        let l = o.add(0xf0);
        let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut i32, u32) -> u32 = transmute(vfn(l, 0x14));
        f(l, 0, 4, rc.as_mut_ptr(), 0);
        let o: *mut u8 = rd(this, 0x40);
        add_sprite_sorted(o.add(0xd4), rd(this, 0xa4));
        orig::thiscall1(0x0041_9140, rd(this, 0x3c), 0x99);
        orig::thiscall2(0x0041_9300, rd(this, 0x3c), 0x99, 0);
        orig::thiscall2(0x0041_9030, rd(this, 0x3c), 0x99, 0);
        wr(this, 0x14, 3u32);
        wr(this, 0x30, 4u32);
    }
}

/// Shared body of the post-and-card setups (0x401400, 0x410820, 0x4119c0): sets
/// field_24/28, replaces the post sprite (field_04: image `post` at (320, 510), layer
/// 0x2f4) and its card (`card_off`: a `size`-byte sprite from `ctor` with image `card`,
/// `dx` px right of and 80 px above the post, layer 0x2f0, field_d4 = 1), both from the
/// game's (field_40) image bank. Returns 1.
unsafe fn setup_post(this: *mut u8, post: u32, size: u32, ctor: usize, card: u32, dx: i32, card_off: usize) -> u32 {
    unsafe {
        wr(this, 0x24, 1u32);
        wr(this, 0x28, 1u32);
        let old: *mut u8 = rd(this, 4);
        if !old.is_null() {
            vdelete(old);
        }
        let m = orig::cdecl1(0x0043_31a5, 0xf4) as *mut u8;
        let s = if m.is_null() {
            m
        } else {
            let g: *const u8 = rd(this, 0x40);
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32, u32) -> *mut u8 = transmute(0x0041_7ad0usize);
            f(m, 0x140, 0x1fe, 0, rd(g, 0xa8), post, rd(g, 0x124))
        };
        wr(this, 4, s as u32);
        let g: *const u8 = rd(this, 0x40);
        let d: *const u8 = rd(g, 0x80);
        orig::thiscall2(0x0041_7c60, s, 0, rd(d, 0x2f4));
        let s: *mut u8 = rd(this, 4);
        wr(s, 0xd8, 1u32);
        let old: *mut u8 = rd(this, card_off);
        if !old.is_null() {
            vdelete(old);
        }
        let m = orig::cdecl1(0x0043_31a5, size) as *mut u8;
        let c = if m.is_null() {
            m
        } else {
            let g: *const u8 = rd(this, 0x40);
            let p: *mut u8 = rd(this, 4);
            let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(p, 0x98));
            let y = gy(p) - 0x50;
            let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(p, 0x94));
            let x = gx(p) + dx;
            let f: unsafe extern "thiscall" fn(*mut u8, i32, i32, u32, u32, u32, u32) -> *mut u8 = transmute(ctor);
            f(m, x, y, 1, rd(g, 0xa8), card, rd(g, 0x124))
        };
        wr(this, card_off, c as u32);
        wr(c, 0xd4, 1u32);
        let g: *const u8 = rd(this, 0x40);
        let d: *const u8 = rd(g, 0x80);
        orig::thiscall2(0x0041_7c60, rd(this, card_off), 0, rd(d, 0x2f0));
        let mut rc = [0i32; 4];
        let c: *mut u8 = rd(this, card_off);
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(c, 0x30));
        get(c, rc.as_mut_ptr());
    }
    1
}

/// 0x00401400 (thiscall): sign post (image 0x1c) with its card (0x100-byte 0x4170e0
/// sprite, image 0x1b) at field_a0.
pub unsafe extern "thiscall" fn setup_sign_post(this: *mut u8) -> u32 {
    unsafe { setup_post(this, 0x1c, 0x100, 0x0041_70e0, 0x1b, 0x14, 0xa0) }
}

/// 0x00410820 (thiscall): post (image 0x24) with its card (image 0x25, 10 px right) at
/// field_a0.
pub unsafe extern "thiscall" fn setup_post_410820(this: *mut u8) -> u32 {
    unsafe { setup_post(this, 0x24, 0xf4, 0x0041_7ad0, 0x25, 0x0a, 0xa0) }
}

/// 0x004119c0 (thiscall): post (image 0x1f) with its card (image 0x25) at field_a4.
pub unsafe extern "thiscall" fn setup_post_4119c0(this: *mut u8) -> u32 {
    unsafe { setup_post(this, 0x1f, 0xf4, 0x0041_7ad0, 0x25, 0x14, 0xa4) }
}

/// 0x00411e90 (thiscall): steps the pop-up target: the card (field_a4) rises 2 px; while
/// field_14 counts down it shows the post's last frame at 3; then the post (field_04)
/// moves by field_28, bouncing at y 500 (frames reset, speed -5) and, at y 443, settling
/// (card frame 2, state 6, card dropped from the scene and its rect dirty); the post's
/// rect is turned into view coordinates afterwards.
pub unsafe extern "thiscall" fn popup_target_step(this: *mut u8) {
    unsafe {
        let f30: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x30));
        f30(this);
        let c: *mut u8 = rd(this, 0xa4);
        let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(c, 0x98));
        let cy = gy(c) - 2;
        let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(c, 0x94));
        let cx = gx(c);
        move_sprite_to(rd(this, 0xa4), cx, cy);
        let t: i32 = rd(this, 0x14);
        if t != 0 {
            if t == 3 {
                let p: *mut u8 = rd(this, 4);
                show_frame(p, rd::<i32>(p, 0x64) - 1);
            }
            wr(this, 0x14, rd::<i32>(this, 0x14) - 1);
            return;
        }
        let p: *mut u8 = rd(this, 4);
        let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(p, 0x94));
        let x = gx(p);
        let p: *mut u8 = rd(this, 4);
        let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(p, 0x98));
        let mut y = gy(p) + rd::<i32>(this, 0x28);
        if y > 0x1f4 {
            show_frame(rd(this, 0xa4), 1);
            show_frame(rd(this, 4), 0);
            wr(this, 0x28, -5i32);
            y = 0x1f4;
        } else if y <= 0x1bb {
            show_frame(rd(this, 0xa4), 2);
            y = 0x1bb;
            wr(this, 0x28, 1u32);
            wr(this, 0x18, 1u32);
            wr(this, 0x2c, 6u32);
            wr(this, 0x14, 3u32);
            let mut rc = [0i32; 4];
            let c: *mut u8 = rd(this, 0xa4);
            let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(c, 0x30));
            get(c, rc.as_mut_ptr());
            let o: *const u8 = rd(this, 0x40);
            mark_dirty(rd(o, 0x118), rc.as_mut_ptr(), 0);
            let o: *mut u8 = rd(this, 0x40);
            let l = o.add(0xc8);
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut i32, u32) -> u32 = transmute(vfn(l, 0x14));
            f(l, 0, 4, rc.as_mut_ptr(), 0);
            let o: *mut u8 = rd(this, 0x40);
            remove_sprite(o.add(0xd4), rd(this, 0xa4));
        }
        move_sprite_to(rd(this, 4), x, y);
        let mut rc = [0i32; 4];
        let p: *mut u8 = rd(this, 4);
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(p, 0x30));
        get(p, rc.as_mut_ptr());
        let p: *const u8 = rd(this, 4);
        image_to_view(rd(p, 0x8c), rc.as_mut_ptr(), 0);
    }
}

/// 0x0041ca10 (thiscall): display constructor: base 0x41e140, dirty-rect lists at +0x300
/// and +0x31c (pointed to by +0x338 / +0x33c), vtable 0x442828, the two 0x16c-byte blocks
/// at +0x0c and +0x178 and the surface and mode fields cleared, the system colours 5, 8,
/// 13, 14 cached at +0x350.., white at +0x364/+0x368.
pub unsafe extern "thiscall" fn ctor_display(this: *mut u8) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_e140, this);
        orig::thiscall1(0x0043_17d3, this.add(0x300), 10);
        orig::thiscall1(0x0043_17d3, this.add(0x31c), 10);
        wr(this, 0, 0x0044_2828u32);
        wr(this, 4, 0u32);
        wr(this, 8, 0u32);
        core::ptr::write_bytes(this.add(0x0c), 0, 0x5b * 4);
        core::ptr::write_bytes(this.add(0x178), 0, 0x5b * 4);
        for o in [0x2e4, 0x2e8, 0x2ec, 0x2f8, 0x2fc, 0x2f0, 0x2f4] {
            wr(this, o, 0u32);
        }
        wr(this, 0x33c, this.add(0x31c) as u32);
        wr(this, 0x338, this.add(0x300) as u32);
        for o in [0x340, 0x348, 0x344, 0x34c] {
            wr(this, o, 0u32);
        }
        wr(this, 0x370, 5u32);
        wr(this, 0x374, 8u32);
        wr(this, 0x378, 0xdu32);
        wr(this, 0x37c, 0xeu32);
        let sys: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_39e0));
        for k in 0..4 {
            let c = sys(rd(this, 0x370 + k * 4));
            wr(this, 0x350 + k * 4, c);
        }
        wr(this, 0x360, 0u32);
        wr(this, 0x364, 0x00ff_ffffu32);
        wr(this, 0x368, 0x00ff_ffffu32);
        for o in [0x36c, 0x380, 0x384] {
            wr(this, o, 0u32);
        }
    }
    this
}
// --- batch 58 --------------------------------------------------------------------------

/// 0x00401630 (thiscall): the down step for the third animal kind (see `deer_down_step`):
/// counts the kill in global 0x44f6e8, shows the animal's fallen frame, puts its sprite
/// (field_a0, half scale) 2 px left of and 80 px above it, adds it to the scene, steps
/// again (vfunc_30) and plays sound 0xb7.
pub unsafe extern "thiscall" fn animal3_down_step(this: *mut u8) {
    unsafe {
        wr(this, 0x2c, 4u32);
        if rd::<u32>(this, 0x30) == 4 {
            let t = rd::<i32>(this, 0x14) - 1;
            wr(this, 0x14, t);
            if t < 0 {
                wr(this, 0x28, 0xfu32);
                wr(this, 0x14, 3u32);
                wr(this, 0x2c, 5u32);
            }
            return;
        }
        place_marker(this);
        *(0x0044_f6e8usize as *mut u32) += 1;
        show_frame(rd(this, 4), 1);
        set_scale(rd(this, 0xa0), 0.5);
        let s: *mut u8 = rd(this, 4);
        let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x98));
        let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x94));
        let y1 = gy(s) - 0x50;
        let x1 = gx(s) - 2;
        let y2 = gy(s) - 0x50;
        let x2 = gx(s) - 2;
        let mut rc: [i32; 4] = [x2, y2, x1, y1];
        let o: *const u8 = rd(this, 0x40);
        mark_dirty(rd(o, 0x118), rc.as_mut_ptr(), 1);
        place_scaled(rd(this, 0xa0), rc[0], rc[1]);
        let b: *mut u8 = rd(this, 0xa0);
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(b, 0x30));
        get(b, rc.as_mut_ptr());
        let o: *mut u8 = rd(this, 0x40);
        let l = o.add(0xf0);
        let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut i32, u32) -> u32 = transmute(vfn(l, 0x14));
        f(l, 0, 4, rc.as_mut_ptr(), 0);
        let o: *mut u8 = rd(this, 0x40);
        add_sprite_sorted(o.add(0xd4), rd(this, 0xa0));
        let f30: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x30));
        f30(this);
        orig::thiscall1(0x0041_9140, rd(this, 0x3c), 0xb7);
        orig::thiscall2(0x0041_9300, rd(this, 0x3c), 0xb7, 0);
        orig::thiscall2(0x0041_9030, rd(this, 0x3c), 0xb7, 0);
        wr(this, 0x14, 3u32);
        wr(this, 0x30, 4u32);
    }
}

/// 0x0040b220 (thiscall): moves the hunter one tick: unless field_c0, sets field_b0 = 750
/// once the nearest animal is more than 300 away; unless field_c4, steps toward the target
/// (+0x78/+0x80) at speed (animal count * rate (+0xc0) of the animal manager field_94) *
/// field_88 / 1000 along the unit direction (kept at +0x28/+0x30, zero at the target);
/// with field_c4 set the position vector is advanced by +0x70 instead (0x403610).
pub unsafe extern "thiscall" fn hunter_move_step(this: *mut u8) {
    unsafe {
        if rd::<u32>(this, 0xc0) == 0 {
            let a = nearest_animal(rd(this, 0x94));
            let dx = rd::<f64>(a, 0x10) - rd::<f64>(this, 0x10);
            let dy = rd::<f64>(a, 0x18) - rd::<f64>(this, 0x18);
            if (dx * dx + dy * dy).sqrt() > *(0x0044_17b0usize as *const f64) {
                wr(this, 0xb0, 0x2eeu32);
            }
        }
        if rd::<u32>(this, 0xc4) != 0 {
            let mut tmp = [0u32; 6];
            orig::thiscall2(0x0040_3610, this.add(8), tmp.as_mut_ptr() as u32, this.add(0x70) as u32);
            orig::thiscall0(0x0041_e110, tmp.as_mut_ptr() as *mut u8);
            return;
        }
        let y: f64 = rd(this, 0x18);
        wr(this, 0x28, rd::<f64>(this, 0x78) - rd::<f64>(this, 0x10));
        wr(this, 0x30, rd::<f64>(this, 0x80) - y);
        let dx: f64 = rd(this, 0x28);
        let dy: f64 = rd(this, 0x30);
        let mgr: *const u8 = rd(this, 0x94);
        let n = rd::<u32>(mgr, 0xd0) as f64;
        let len = (dx * dx + dy * dy).sqrt();
        let speed = n * rd::<f64>(mgr, 0xc0) * rd::<f64>(this, 0x88) * *(0x0044_17b8usize as *const f64);
        if len == *(0x0044_17a8usize as *const f64) || len.is_nan() {
            wr(this, 0x28, 0u64);
            wr(this, 0x30, 0u64);
        } else {
            wr(this, 0x28, rd::<f64>(this, 0x28) / len);
            wr(this, 0x30, rd::<f64>(this, 0x30) / len);
        }
        wr(this, 0x28, speed * rd::<f64>(this, 0x28));
        wr(this, 0x30, speed * rd::<f64>(this, 0x30));
        let y: f64 = rd(this, 0x18);
        let x: f64 = rd(this, 0x10);
        wr(this, 0x18, rd::<f64>(this, 0x30) + y);
        wr(this, 0x10, rd::<f64>(this, 0x28) + x);
    }
}

/// 0x0040ed90 (thiscall, ret 12): window procedure of the full-screen panels: WM_ERASEBKGND
/// is swallowed (1); WM_SHOWWINDOW hiding the panel tells its three child panels
/// (+0x94/+0x98/+0x9c, vfunc_c8(2)); WM_ACTIVATEAPP goes to the owner window only (0);
/// WM_NOTIFY, key and char messages and F10 (WM_SYSKEYDOWN) are passed to the owner too.
/// The owner is the HWND field_20, else the parent window. Everything else, and the
/// forwarded messages afterwards, go to the base procedure 0x41aad0.
pub unsafe extern "thiscall" fn panel_wndproc(this: *mut u8, msg: u32, wp: u32, lp: u32) -> u32 {
    unsafe {
        let send_owner = |wp: u32| {
            let mut h: u32 = rd(this, 0x20);
            if h == 0 {
                let parent: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3a4c));
                h = parent(rd(this, 0x1c));
            }
            let from: unsafe extern "system" fn(u32) -> *const u8 = transmute(0x0043_364busize);
            let w = from(h);
            let send: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(orig::import(0x0045_3a50));
            send(rd(w, 0x1c), msg, wp, lp)
        };
        match msg {
            0x14 => return 1,
            0x18 => {
                if wp == 0 {
                    for o in [0x94, 0x98, 0x9c] {
                        let c: *mut u8 = rd(this, o);
                        if !c.is_null() {
                            let f: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(c, 0xc8));
                            f(c, 2);
                        }
                    }
                }
            }
            0x1c => {
                send_owner(wp);
                return 0;
            }
            0x4e | 0x100 | 0x101 | 0x102 => {
                send_owner(wp);
            }
            0x104 => {
                if wp != 9 && wp == 0x79 {
                    send_owner(0x79);
                }
            }
            _ => {}
        }
        orig::thiscall3(0x0041_aad0, this, msg, wp, lp)
    }
}

// --- batch 59 --------------------------------------------------------------------------

/// 0x004017b0 (thiscall): scope jiggle step that grows with time aimed (GetTickCount since
/// field_10): every 6 ticks for the first 30 s, then every 3 ticks with the box 2 px
/// wider each way, and after 60 s every 2 ticks with it 4 px wider.
pub unsafe extern "thiscall" fn jiggle_timed(this: *mut u8) {
    unsafe {
        jiggle_with(this, || {
            let tick: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3864));
            let since = |s: *mut u8| tick().wrapping_sub(rd::<u32>(s, 0x10));
            let (period, e) = if since(this) > 30000 && since(this) < 60000 {
                (3, 2)
            } else if since(this) > 60000 {
                (2, 4)
            } else {
                (6, 0)
            };
            (period, [0x13f - e, 0x141 + e, 0x1b3 - e, 0x1b6 + e], [0x13d - e, 0x143 + e, 0x1af - e, 0x1ba + e])
        })
    }
}

/// 0x00408750 (thiscall): loads the control art: leaves the current screen (0x40c920),
/// reads image bank resource 0x81 of "ctrls.dll" into a new bank (field_124), then builds
/// its surface (field_a8, made once with 0x41be20) on the display (field_80) and finishes
/// with 0x4088e0; 0 (with the new objects deleted) when any step fails. The DLL stays
/// loaded when the bank fails, as shipped.
pub unsafe extern "thiscall" fn load_ctrl_art(this: *mut u8) -> u32 {
    unsafe {
        orig::thiscall0(0x0040_c920, this);
        let load: unsafe extern "system" fn(*const u8) -> u32 = transmute(orig::import(0x0045_386c));
        let h = load(0x0044_b1a4 as *const u8);
        if h == 0 {
            return 0;
        }
        let drop_field = |off: usize| {
            let p: *mut u8 = rd(this, off);
            if !p.is_null() {
                vdelete(p);
            }
            wr(this, off, 0u32);
        };
        let old: *mut u8 = rd(this, 0x124);
        if !old.is_null() {
            vdelete(old);
        }
        let m = orig::cdecl1(0x0043_31a5, 0x54) as *mut u8;
        let bank = if m.is_null() { 0 } else { orig::thiscall0(0x0041_e160, m) };
        wr(this, 0x124, bank);
        if load_image_bank(bank as *mut u8, 0x81, h) == 0 {
            drop_field(0x124);
            return 0;
        }
        let free: unsafe extern "system" fn(u32) -> i32 = transmute(orig::import(0x0045_3868));
        free(h);
        if rd::<u32>(this, 0xa8) == 0 {
            let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
            let s = if m.is_null() { 0 } else { orig::thiscall0(0x0041_be20, m) };
            wr(this, 0xa8, s);
        }
        if create_from_bitmap(rd(this, 0xa8), rd(this, 0x80), rd(this, 0x124)) == 0 {
            drop_field(0x124);
            drop_field(0xa8);
            return 0;
        }
        orig::thiscall0(0x0040_88e0, this);
    }
    1
}

/// 0x00404de0 (thiscall, ret 8): switches this deer to animation `anim` (looping when
/// `looped`): ignored without art (field_90), when already playing it, or between 1 and 4
/// directly; otherwise the old sprite (field_5c) is dropped from the scene, keeping its
/// position and depth (or, without one, the deer is placed, 0x404f70, at 10000), and a new
/// 0x100-byte deer sprite (0x4170e0 from the deer art globals) takes its place.
pub unsafe extern "thiscall" fn set_deer_anim(this: *mut u8, anim: u32, looped: u32) {
    unsafe {
        if rd::<u32>(this, 0x90) == 0 {
            return;
        }
        let old: u32 = rd(this, 0x84);
        if anim == old && rd::<u32>(this, 0x5c) != 0 {
            return;
        }
        if (old == 4 && anim == 1) || (old == 1 && anim == 4) {
            return;
        }
        wr(this, 0x84, anim);
        let (mut x, mut y, mut z) = (0i32, 0i32, 0x2710i32);
        let app = || *(0x0044_f6ecusize as *const *mut u8);
        let s: *mut u8 = rd(this, 0x5c);
        if !s.is_null() {
            let f: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x94));
            x = f(s);
            let s: *mut u8 = rd(this, 0x5c);
            let f: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x98));
            y = f(s);
            let s: *mut u8 = rd(this, 0x5c);
            let f: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x90));
            z = f(s);
            let r = remove_sprite(app().add(0xac), rd(this, 0x5c)) as *mut u8;
            if !r.is_null() {
                vdelete(r);
            }
        } else {
            orig::thiscall0(0x0040_4f70, this);
            wr(this, 0x7c, rd::<u32>(this, 0x80));
        }
        let m = orig::cdecl1(0x0043_31a5, 0x100) as *mut u8;
        let s = if m.is_null() {
            m
        } else {
            let f: unsafe extern "thiscall" fn(*mut u8, i32, i32, i32, u32, u32, u32) -> *mut u8 = transmute(0x0041_70e0usize);
            f(m, x, y, z, *(0x0044_f6f0usize as *const u32), anim, *(0x0044_f6f4usize as *const u32))
        };
        wr(this, 0x5c, s as u32);
        coat_hook(COAT_SPRITE, this, s);
        wr(this, 0x6c, 0u32);
        wr(s, 0xd4, 2u32);
        orig::thiscall2(0x0041_7c60, rd(this, 0x5c), 0, rd(app(), 0x118));
        let s: *mut u8 = rd(this, 0x5c);
        wr(s, 0xd8, 1u32);
        wr(s, 0xdc, 1u32);
        wr(s, 0x7c, looped);
        add_sprite_sorted(app().add(0xac), rd(this, 0x5c));
    }
}

// --- batch 60 --------------------------------------------------------------------------

/// Sends `msg` to the panel's owner window: the HWND field_20, else the parent of the
/// panel's own window (field_1c), through CWnd::FromHandle. Shared by the panel window
/// procedures (0x40ed90, 0x4031c0).
unsafe fn send_to_owner(this: *mut u8, msg: u32, wp: u32, lp: u32) -> u32 {
    unsafe {
        let mut h: u32 = rd(this, 0x20);
        if h == 0 {
            let parent: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3a4c));
            h = parent(rd(this, 0x1c));
        }
        let from: unsafe extern "system" fn(u32) -> *const u8 = transmute(0x0043_364busize);
        let w = from(h);
        let send: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(orig::import(0x0045_3a50));
        send(rd(w, 0x1c), msg, wp, lp)
    }
}

/// 0x004031c0 (thiscall, ret 12): window procedure of the hunt screen's panel: WM_SHOWWINDOW
/// hiding it hides its five child panels (+0x94, +0xa0, +0x9c, +0xb8, +0x98, vfunc_c8(2));
/// WM_ACTIVATEAPP goes to the owner only (0); WM_NOTIFY, WM_KEYDOWN, WM_CHAR and F10
/// (WM_SYSKEYDOWN) are also passed to the owner. Then the base procedure 0x41aad0.
pub unsafe extern "thiscall" fn hunt_panel_wndproc(this: *mut u8, msg: u32, wp: u32, lp: u32) -> u32 {
    unsafe {
        match msg {
            0x18 => {
                if wp == 0 {
                    for o in [0x94, 0xa0, 0x9c, 0xb8, 0x98] {
                        let c: *mut u8 = rd(this, o);
                        let f: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(c, 0xc8));
                        f(c, 2);
                    }
                }
            }
            0x1c => {
                send_to_owner(this, msg, wp, lp);
                return 0;
            }
            0x4e | 0x100 | 0x102 => {
                send_to_owner(this, msg, wp, lp);
            }
            0x104 => {
                if wp != 9 && wp == 0x79 {
                    send_to_owner(this, msg, 0x79, lp);
                }
            }
            _ => {}
        }
        orig::thiscall3(0x0041_aad0, this, msg, wp, lp)
    }
}

/// 0x004053a0 (thiscall): 1 when the deer is in front of the hunter (field_58): the angle
/// between the hunter's facing (+0xa8/+0xb0) and the line from the hunter's camera
/// (field_9c) to the deer has a cosine above 0.35; 0 when the hunter faces nowhere.
pub unsafe extern "thiscall" fn deer_in_view(this: *mut u8) -> u32 {
    unsafe {
        // The two scratch vectors of the original (base 0x41e140, vtable 0x441548, freed
        // with 0x420f30).
        let mut v1 = [0u32; 6];
        let mut v2 = [0u32; 6];
        orig::thiscall0(0x0041_e140, v1.as_mut_ptr() as *mut u8);
        v1[0] = 0x0044_1548;
        orig::thiscall0(0x0041_e140, v2.as_mut_ptr() as *mut u8);
        v2[0] = 0x0044_1548;
        let h: *const u8 = rd(this, 0x58);
        let c: *const u8 = rd(h, 0x9c);
        let dx = rd::<f64>(this, 0x10) - rd::<f64>(c, 0x10);
        let dy = rd::<f64>(this, 0x18) - rd::<f64>(c, 0x18);
        let bx: f64 = rd(h, 0xa8);
        let by: f64 = rd(h, 0xb0);
        let zero = *(0x0044_1408usize as *const f64);
        let none = (bx == zero || bx.is_nan()) && (by == zero || by.is_nan());
        let r = if none {
            0
        } else {
            let cos = (by * dy + bx * dx) / ((by * by + bx * bx).sqrt() * (dy * dy + dx * dx).sqrt());
            if cos > *(0x0044_1500usize as *const f64) { 1 } else { 0 }
        };
        v2[0] = 0x0044_1548;
        orig::thiscall0(0x0042_0f30, v2.as_mut_ptr() as *mut u8);
        v1[0] = 0x0044_1548;
        orig::thiscall0(0x0042_0f30, v1.as_mut_ptr() as *mut u8);
        r
    }
}

/// 0x00412200 (thiscall): advances the shot's trace through the scene: while active
/// (field_80) and the scene list (game +0xac) is not empty, the trace depth field_7c grows
/// by 100 (the hit point y drops by depth * field_74 / 100 first); past field_70, or at
/// the end of the list, it stops with no hit. From sprite field_84 on, sprites no deeper
/// than depth * 100 whose rect meets the hit rect (+0x60) and that are solid at its
/// corner record the hit: point +0x8c/+0x90, depth / 100 at +0x94, kind (sprite +0xd4) at
/// +0x88, sprite at field_08, and end the trace.
pub unsafe extern "thiscall" fn trace_shot_step(this: *mut u8) {
    unsafe { trace_step(this, 100, 100, 0x0044_1e30, None, None) }
}

/// Shared body of the trace steps (0x412200, 0x410fb0, 0x401a90): the depth grows by
/// `step` per tick, sprites up to depth * `mul` count, and the hit point drops by depth *
/// field_74 * the double at `scale`. `pre` runs after the drop, `done` after a stop or a hit.
unsafe fn trace_step(this: *mut u8, step: i32, mul: i32, scale: usize, pre: Option<unsafe fn(*mut u8)>, done: Option<unsafe fn(*mut u8)>) {
    unsafe {
        if rd::<u32>(this, 0x80) == 0 {
            return;
        }
        let o: *mut u8 = rd(this, 0x40);
        let list = o.add(0xac);
        if rd::<u32>(list, 0xc) == 0 {
            return;
        }
        let depth: i32 = rd(this, 0x7c);
        if depth == 0 {
            shot_event(this, 0);
            wr(this, 0x84, 0u32);
        } else {
            let d = (depth as f64 * rd::<f32>(this, 0x74) as f64 * *(scale as *const f64)) as i32;
            wr(this, 0x78, d);
            let y = d.wrapping_add(rd(this, 0x5c));
            wr(this, 0x64, y);
            wr(this, 0x6c, y.wrapping_add(1));
        }
        if let Some(f) = pre {
            f(this);
        }
        let depth = depth.wrapping_add(step);
        wr(this, 0x7c, depth);
        let limit = depth.wrapping_mul(mul);
        let mut pos: *const u8 = core::ptr::null();
        if depth <= rd::<i32>(this, 0x70) {
            pos = orig::thiscall1(0x0043_1947, list, rd(this, 0x84)) as *const u8;
        }
        if pos.is_null() {
            shot_event(this, 1);
            wr(this, 0x8c, 0u32);
            wr(this, 0x80, 0u32);
            wr(this, 0x7c, 0u32);
            wr(this, 0x84, 0u32);
            wr(this, 0x90, 0u32);
            wr(this, 0x94, 0u32);
            wr(this, 0x88, -1i32);
            wr(this, 0x78, 0u32);
            wr(this, 8, 0u32);
            if let Some(f) = done {
                f(this);
            }
            return;
        }
        while !pos.is_null() {
            let s: *mut u8 = rd(pos, 8);
            pos = rd(pos, 0);
            let z: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x90));
            if z(s) > limit {
                return;
            }
            let mut rc = [0i32; 4];
            let mut out = [0i32; 4];
            let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(s, 0x30));
            get(s, rc.as_mut_ptr());
            let meet: unsafe extern "system" fn(*mut i32, *const u8, *const i32) -> i32 = transmute(orig::import(0x0045_3a70));
            if meet(out.as_mut_ptr(), this.add(0x60), rc.as_ptr()) != 0 {
                let hit: unsafe extern "thiscall" fn(*mut u8, i32, i32) -> i32 = transmute(vfn(s, 0x70));
                if hit(s, rd(this, 0x60), rd(this, 0x64)) != 0 {
                    wr(this, 0x8c, rd::<u32>(this, 0x60));
                    wr(this, 0x80, 0u32);
                    wr(this, 0x7c, 0u32);
                    wr(this, 0x84, 0u32);
                    wr(this, 0x78, 0u32);
                    wr(this, 0x90, rd::<u32>(this, 0x64));
                    wr(this, 0x94, z(s) / 100);
                    wr(this, 0x88, rd::<u32>(s, 0xd4));
                    wr(this, 8, s as u32);
                    shot_event(this, 2);
                    if let Some(f) = done {
                        f(this);
                    }
                }
            }
            wr(this, 0x84, rd::<u32>(this, 0x84).wrapping_add(1));
        }
    }
}

// --- batch 61 --------------------------------------------------------------------------

/// 0x00406120 (thiscall): frees the hunt (when field_84 is set): stops it (0x405df0),
/// deletes its image bank, layers, scene list contents (0x416e90 on +0xac), deer
/// (0x4062c0) and every owned object; field_7c and field_80 are cleared after.
pub unsafe extern "thiscall" fn free_hunt(this: *mut u8) {
    unsafe {
        if rd::<u32>(this, 0x84) == 0 {
            return;
        }
        orig::thiscall0(0x0040_5df0, this);
        let del = |off: usize| {
            let p: *mut u8 = rd(this, off);
            if !p.is_null() {
                vdelete(p);
            }
        };
        for o in [0x124, 4, 8, 0xc] {
            del(o);
        }
        orig::thiscall0(0x0041_6e90, this.add(0xac));
        orig::thiscall0(0x0040_62c0, this);
        for o in [0x9c, 0xa4, 0xa8, 0x60, 0x64, 0x68, 0x70, 0x7c] {
            del(o);
        }
        wr(this, 0x7c, 0u32);
        for o in [0x88, 0x118, 0x11c, 0x120, 0xa0, 0x90, 0x8c, 0x94, 0x98] {
            del(o);
        }
        let p: *mut u8 = rd(this, 0x80);
        if !p.is_null() {
            vdelete(p);
            wr(this, 0x80, 0u32);
        }
    }
}

/// 0x00412640 (thiscall, ret 12): window procedure of the trophy panel: WM_ERASEBKGND is
/// swallowed (1); WM_SHOWWINDOW hiding it hides its children (+0x98, the list +0x94 via
/// 0x41fb00(0), +0xa0, +0x9c); WM_ACTIVATEAPP goes to the owner only (0); WM_NOTIFY and
/// F10 are sent to the owner, WM_KEYDOWN posted to it. Then the base procedure 0x41aad0.
pub unsafe extern "thiscall" fn trophy_panel_wndproc(this: *mut u8, msg: u32, wp: u32, lp: u32) -> u32 {
    unsafe {
        match msg {
            0x14 => return 1,
            0x18 => {
                if wp == 0 {
                    let hide = |o: usize| {
                        let c: *mut u8 = rd(this, o);
                        let f: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(c, 0xc8));
                        f(c, 2);
                    };
                    hide(0x98);
                    orig::thiscall1(0x0041_fb00, rd(this, 0x94), 0);
                    hide(0xa0);
                    hide(0x9c);
                }
            }
            0x1c => {
                send_to_owner(this, msg, wp, lp);
                return 0;
            }
            0x4e => {
                send_to_owner(this, msg, wp, lp);
            }
            0x100 => {
                let mut h: u32 = rd(this, 0x20);
                if h == 0 {
                    let parent: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3a4c));
                    h = parent(rd(this, 0x1c));
                }
                let from: unsafe extern "system" fn(u32) -> *const u8 = transmute(0x0043_364busize);
                let w = from(h);
                let post: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a10));
                post(rd(w, 0x1c), msg, wp, lp);
            }
            0x104 => {
                if wp != 9 && wp == 0x79 {
                    send_to_owner(this, msg, 0x79, lp);
                }
            }
            _ => {}
        }
        orig::thiscall3(0x0041_aad0, this, msg, wp, lp)
    }
}

/// 0x0040d7e0 (thiscall, ret 8): opens the "Hunting" pop-up for owner `parent` (field_4c)
/// and game `g` (field_48): its picture sprite (image 0x27) centred above y 425 in
/// field_58, then a WS_POPUP window covering the screen with cursor 0x68 and a null brush
/// object as background (0x41bda0).
pub unsafe extern "thiscall" fn open_hunting_popup(this: *mut u8, parent: u32, g: *const u8) -> u32 {
    unsafe {
        wr(this, 0x4c, parent);
        wr(this, 0x48, g as u32);
        let m = orig::cdecl1(0x0043_31a5, 0xf4) as *mut u8;
        let s = if m.is_null() {
            m
        } else {
            let g: *const u8 = rd(this, 0x48);
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32, u32) -> *mut u8 = transmute(0x0041_7ad0usize);
            f(m, 0, 0, 1, rd(g, 0xa8), 0x27, rd(g, 0x124))
        };
        wr(this, 0x58, s as u32);
        orig::thiscall2(0x0041_80d0, s, 0, 0);
        let s: *const u8 = rd(this, 0x58);
        let fr: *const i32 = rd(s, 0x74);
        let h = if fr.is_null() { 0 } else { *fr.add(4) - *fr.add(2) };
        let w = if fr.is_null() { 0 } else { *fr.add(3) - *fr.add(1) };
        move_sprite_to(rd(this, 0x58), 0x140 - w / 2, 0x1a9 - h);
        let mut brush = [0u32; 2];
        orig::thiscall1(0x0043_81ab, brush.as_mut_ptr() as *mut u8, 0);
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let load: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3a44));
        let cur = load(rd(state(), 8), 0x68);
        let metric: unsafe extern "system" fn(i32) -> i32 = transmute(orig::import(0x0045_3a00));
        let cy = metric(1);
        let cx = metric(0);
        let rc: [i32; 4] = [0, 0, cx, cy];
        let reg: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(0x0043_435eusize);
        let cls = reg(3, cur, brush[1], 0);
        let create: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, *const i32, u32, u32, u32) -> u32 = transmute(0x0041_bda0usize);
        let r = create(this, 0, cls, 0x0044_b294, 0x8000_0000, rc.as_ptr(), parent, 0, 0);
        brush[0] = 0x0044_3eb4;
        orig::thiscall0(0x0043_8195, brush.as_mut_ptr() as *mut u8);
        r
    }
}

// --- batch 62 --------------------------------------------------------------------------

/// 0x00415f80 (thiscall, ret 12): attaches sprite `s` of game `g` to this cutout: its
/// rect (field_0c) is `rc`, or the sprite's size at the origin; a new off-screen surface
/// (field_14, 0x41be90) the size of the sprite's frame takes the sprite's colour key and
/// becomes its target (0x417c60, layer 0x2f4); sprite field_d8 = 0. 0 without g or s.
pub unsafe extern "thiscall" fn attach_cutout(this: *mut u8, g: *const u8, s: *mut u8, rc: *const i32) -> u32 {
    unsafe {
        if g.is_null() || s.is_null() {
            return 0;
        }
        wr(this, 8, g as u32);
        wr(this, 4, s as u32);
        if rc.is_null() {
            let mut r = [0i32; 4];
            let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(s, 0x30));
            get(s, r.as_mut_ptr());
            let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
            set(rd(this, 0xc), 0, 0, r[2] - r[0], r[3] - r[1]);
        } else {
            let copy: unsafe extern "system" fn(*mut i32, *const i32) -> i32 = transmute(orig::import(0x0045_39ec));
            copy(rd(this, 0xc), rc);
        }
        orig::thiscall0(0x0041_6190, this);
        let old: *mut u8 = rd(this, 0x14);
        if !old.is_null() {
            vdelete(old);
        }
        let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
        let surf = if m.is_null() {
            m
        } else {
            let s: *const u8 = rd(this, 4);
            let fr: *const i32 = rd(s, 0x74);
            let h = if fr.is_null() { 0 } else { *fr.add(4) - *fr.add(2) };
            let w = if fr.is_null() { 0 } else { *fr.add(3) - *fr.add(1) };
            let g: *const u8 = rd(this, 8);
            orig::thiscall3(0x0041_be90, m, rd(g, 0x80), w as u32, h as u32) as *mut u8
        };
        wr(this, 0x14, surf as u32);
        let s: *const u8 = rd(this, 4);
        let pal: *const u8 = rd(s, 0x84);
        let c: u32 = rd(pal, 0x20);
        wr(surf, 0x20, c);
        let dds: *mut u8 = rd(surf, 8);
        if !dds.is_null() {
            let key = [c, c];
            let set: unsafe extern "system" fn(*mut u8, u32, *const u32) -> i32 = transmute(vfn(dds, 0x74));
            set(dds, 8, key.as_ptr());
        }
        let g: *const u8 = rd(this, 8);
        let d: *const u8 = rd(g, 0x80);
        orig::thiscall2(0x0041_7c60, rd(this, 4), rd(this, 0x14), rd(d, 0x2f4));
        let s: *mut u8 = rd(this, 4);
        wr(s, 0xd8, 0u32);
    }
    1
}

/// 0x0041c0a0 (thiscall, ret 12): creates this surface on display `dd`: with no size the
/// flipping primary with one back buffer, else a `w` x `h` off-screen surface in video
/// memory that falls back to system memory when video memory or the parameters fail. The
/// surface (field_04) is queried for the newer interface (field_08); then 0x41c4d0 and
/// 0x41c540(0, -1). 0 on failure (DirectDraw errors reported only for off-screen ones).
pub unsafe extern "thiscall" fn create_surface(this: *mut u8, dd: *const u8, w: i32, h: i32) -> u32 {
    unsafe {
        if dd.is_null() || rd::<u32>(dd, 8) == 0 {
            return 0;
        }
        wr(this, 0x24, dd as u32);
        let mut desc = [0u32; 0x1b];
        desc[0] = 0x6c;
        let create = |desc: &mut [u32; 0x1b]| {
            let dd: *const u8 = rd(this, 0x24);
            let o: *mut u8 = rd(dd, 8);
            let f: unsafe extern "system" fn(*mut u8, *mut u32, *mut u8, u32) -> i32 = transmute(vfn(o, 0x18));
            f(o, desc.as_mut_ptr(), this.add(4), 0)
        };
        let fail = || {
            wr(this, 0x28, 0u32);
            wr(this, 4, 0u32);
            0
        };
        if w == 0 && h == 0 {
            desc[1] = 0x21;
            desc[5] = 1;
            desc[0x1a] = 0x218;
            wr(this, 0x28, 0x218u32);
            let o: *mut u8 = rd(dd, 8);
            let f: unsafe extern "system" fn(*mut u8, *mut u32, *mut u8, u32) -> i32 = transmute(vfn(o, 0x18));
            if f(o, desc.as_mut_ptr(), this.add(4), 0) != 0 {
                return fail();
            }
        } else {
            if w <= 0 || h <= 0 {
                return 0;
            }
            desc[1] = 7;
            wr(this, 0x28, 0x40u32);
            desc[0x1a] = 0x4040;
            desc[3] = w as u32;
            desc[2] = h as u32;
            let mut hr = create(&mut desc);
            if hr == 0x8007_0057u32 as i32 || hr == 0x8876_017cu32 as i32 || hr == 0x8876_0233u32 as i32 {
                desc[0x1a] = rd::<u32>(this, 0x28) | 0x800;
                hr = create(&mut desc);
            }
            if hr != 0 {
                dd_error(rd(this, 0x24), hr);
                return fail();
            }
        }
        let s: *mut u8 = rd(this, 4);
        let qi: unsafe extern "system" fn(*mut u8, u32, *mut u8) -> i32 = transmute(vfn(s, 0));
        if qi(s, 0x0044_5f18, this.add(8)) != 0 {
            let s: *mut u8 = rd(this, 4);
            wr(this, 8, 0u32);
            let rel: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(s, 8));
            rel(s);
            wr(this, 4, 0u32);
            wr(this, 0x28, 0u32);
            return 0;
        }
        orig::thiscall0(0x0041_c4d0, this);
        orig::thiscall2(0x0041_c540, this, 0, u32::MAX);
    }
    1
}

/// 0x0040cdd0 (thiscall, ret 4): moves the player-name dialog's data: saving (1) reads the
/// name edit (field_b4) into +0xd4, the three option boxes into +0xd8/+0xdc/+0xe0 and the
/// weapon radio buttons into +0xe4 (0x15, 0x16 or 7); loading (0) does the reverse.
/// Returns 1.
pub unsafe extern "thiscall" fn exchange_name_dialog(this: *mut u8, save: u32) -> u32 {
    unsafe {
        let check = |o: usize| rd::<u32>(rd::<*const u8>(this, o), 0x7c);
        let set = |o: usize, on: bool| {
            orig::thiscall1(0x0041_fb00, rd(this, o), on as u32);
        };
        match save {
            1 => {
                orig::thiscall1(0x0043_40df, rd(this, 0xb4), this.add(0xd4) as u32);
                wr(this, 0xd8, check(0x9c));
                wr(this, 0xdc, check(0xa0));
                wr(this, 0xe0, check(0xa4));
                if check(0xa8) != 0 {
                    wr(this, 0xe4, 0x15u32);
                }
                if check(0xac) != 0 {
                    wr(this, 0xe4, 0x16u32);
                }
                if check(0xb0) != 0 {
                    wr(this, 0xe4, 7u32);
                }
            }
            0 => {
                orig::thiscall1(0x0043_5cd8, rd(this, 0xb4), rd(this, 0xd4));
                set(0x9c, rd::<u32>(this, 0xd8) != 0);
                set(0xa0, rd::<u32>(this, 0xdc) != 0);
                set(0xa4, rd::<u32>(this, 0xe0) != 0);
                let pick = match rd::<u32>(this, 0xe4) {
                    7 => Some([false, false, true]),
                    0x15 => Some([true, false, false]),
                    0x16 => Some([false, true, false]),
                    _ => None,
                };
                if let Some(p) = pick {
                    set(0xa8, p[0]);
                    set(0xac, p[1]);
                    set(0xb0, p[2]);
                }
            }
            _ => {}
        }
    }
    1
}

// --- batch 63 --------------------------------------------------------------------------

/// 0x0041e3e0 (thiscall, ret 4): copies every image of this bank (list field_38) from the
/// bank's bottom-up 8-bit pixels (field_1c + field_50) to its place on `surf`, which must
/// be the bank's size (field_24 x field_28). A probe lock checks the surface first; then
/// each image locks, copies its rows and unlocks. 0 on failure (DirectDraw errors are
/// reported); the per-image lock results are ignored, as shipped.
pub unsafe extern "thiscall" fn bank_to_surface(this: *mut u8, surf: *mut u8) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x40) == 0 {
            return 0;
        }
        let off: u32 = rd(this, 0x50);
        let bits = if off != 0 { rd::<u32>(this, 0x1c).wrapping_add(off) } else { 0 };
        if bits == 0 || surf.is_null() {
            return 0;
        }
        let mut desc = [0u32; 0x1b];
        desc[0] = 0x6c;
        let lock = |d: &mut [u32; 0x1b]| orig::thiscall1(0x0041_c600, surf, d.as_mut_ptr() as u32) as i32;
        let unlock = || orig::thiscall0(0x0041_c680, surf) as i32;
        let hr = lock(&mut desc);
        unlock();
        if hr != 0 {
            dd_error(rd(surf, 0x24), hr);
            return 0;
        }
        let pitch = desc[4] as i32;
        if desc[3] != rd::<u32>(this, 0x24) || desc[2] != rd::<u32>(this, 0x28) {
            return 0;
        }
        let mut res = 0i32;
        let mut node: *const u8 = rd(this, 0x38);
        while !node.is_null() {
            let img: *const u8 = rd(node, 8);
            node = rd(node, 0);
            let w: i32 = rd(img, 0x104);
            let h: i32 = rd(img, 0x108);
            let x: i32 = rd(img, 0xfc);
            let y: i32 = rd(img, 0x100);
            let ofs: i32 = rd(img, 0xf8);
            let stride = (w + 3) & !3;
            lock(&mut desc);
            let mut dst = (desc[9] as i32).wrapping_add(y.wrapping_mul(pitch)).wrapping_add(x) as usize as *mut u8;
            let mut src = (h - 1).wrapping_mul(stride).wrapping_add(ofs).wrapping_add(bits as i32) as usize as *const u8;
            for _ in 0..h.max(0) {
                core::ptr::copy_nonoverlapping(src, dst, w as u32 as usize);
                src = src.wrapping_sub(stride as usize);
                dst = dst.wrapping_add(pitch as usize);
            }
            res = unlock();
        }
        if res != 0 {
            dd_error(rd(surf, 0x24), res);
            return 0;
        }
    }
    1
}

/// Builds one 0x18-byte vector member at `p` (base 0x41e140, vtable `vt`, both doubles 0).
unsafe fn ctor_vec_member(p: *mut u8, vt: u32) {
    unsafe {
        orig::thiscall0(0x0041_e140, p);
        wr(p, 8, 0u32);
        wr(p, 0x10, 0u32);
        wr(p, 0, vt);
        wr(p, 0xc, 0u32);
        wr(p, 0x14, 0u32);
    }
}

/// 0x00403450 (thiscall, ret 4): animal constructor for hunt `hunt` (field_58): position
/// (+0x08), heading (+0x20), path (+0x38) and three more vectors (+0x98, +0xb0, +0xc8),
/// vtable 0x441518, state 4 (field_60), field_84 = -1, the rest cleared; +0x98 starts as
/// a copy of the position (0x403610).
pub unsafe extern "thiscall" fn ctor_animal(this: *mut u8, hunt: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_e140, this);
        ctor_vec_member(this.add(8), 0x0044_1560);
        ctor_vec_member(this.add(0x20), 0x0044_1548);
        orig::thiscall0(0x0040_36a0, this.add(0x38));
        wr(this, 0, 0x0044_1530u32);
        for o in [0x50, 0x10, 0x18, 0x14, 0x1c, 0x28, 0x30, 0x2c, 0x34, 0x40, 0x48, 0x44, 0x4c] {
            wr(this, o, 0u32);
        }
        ctor_vec_member(this.add(0x98), 0x0044_1560);
        ctor_vec_member(this.add(0xb0), 0x0044_1560);
        ctor_vec_member(this.add(0xc8), 0x0044_1560);
        wr(this, 0xe0, 0u32);
        wr(this, 0, 0x0044_1518u32);
        wr(this, 0xe4, 0u32);
        wr(this, 0x74, 0u32);
        wr(this, 0x60, 4u32);
        wr(this, 0x58, hunt);
        for o in [0x88, 0x90, 0xec, 0xe8] {
            wr(this, o, 0u32);
        }
        let mut tmp = [0u32; 6];
        orig::thiscall2(0x0040_3610, this.add(0x98), tmp.as_mut_ptr() as u32, this.add(8) as u32);
        orig::thiscall0(0x0041_e110, tmp.as_mut_ptr() as *mut u8);
        for o in [0x64, 0x68, 0x7c, 0x80, 0x5c, 0x6c] {
            wr(this, o, 0u32);
        }
        wr(this, 0x84, -1i32);
    }
    this
}

/// 0x00415860 (thiscall, ret 12): window procedure of the trophy room (until field_3c is
/// set everything goes to the base, vfunc_a8): WM_PAINT only validates; WM_ERASEBKGND is
/// swallowed; a click (NM_CLICK) on control 0 or Esc leaves (0x406b50(4)); a click on
/// control 10 clears the records and rebuilds the room; F10 goes to the game (0x406410);
/// mouse movement takes the focus off the two buttons (+0x4c, +0x50) and calls Default.
pub unsafe extern "thiscall" fn trophy_room_wndproc(this: *mut u8, msg: u32, wp: u32, lp: u32) -> u32 {
    unsafe {
        let base = |m: u32, w: u32, l: u32| {
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32) -> u32 = transmute(vfn(this, 0xa8));
            f(this, m, w, l)
        };
        if rd::<u32>(this, 0x3c) == 0 {
            return base(msg, wp, lp);
        }
        let hwnd = || if this.is_null() { 0 } else { rd::<u32>(this, 0x1c) };
        match msg {
            0xf => {
                let mut rc = [0i32; 4];
                let get: unsafe extern "system" fn(u32, *mut i32, i32) -> i32 = transmute(orig::import(0x0045_3a34));
                if get(rd(this, 0x1c), rc.as_mut_ptr(), 0) != 0 {
                    let val: unsafe extern "system" fn(u32, *const i32) -> i32 = transmute(orig::import(0x0045_3a38));
                    val(rd(this, 0x1c), rc.as_ptr());
                }
                return 0;
            }
            0x14 => return 1,
            0x4e => {
                if lp != 0 && rd::<i32>(lp as *const u8, 8) == -2 {
                    if wp == 0 {
                        orig::thiscall1(0x0040_6b50, rd(this, 0x44), 4);
                    } else if wp == 0xa {
                        orig::thiscall0(0x0041_4810, this);
                        let g: *mut u8 = rd(this, 0x44);
                        orig::thiscall0(0x0041_6e90, g.add(0xac));
                        orig::thiscall0(0x0041_5630, this);
                        let g: *const u8 = rd(this, 0x44);
                        let d: *const u8 = rd(g, 0x80);
                        orig::thiscall0(0x0041_c5b0, rd(d, 0x2e4));
                        orig::thiscall1(0x0041_b6f0, rd(this, 0x4c), 0);
                        orig::thiscall1(0x0041_b6f0, rd(this, 0x50), 0);
                    }
                }
            }
            0x100 => {
                if wp == 0x1b {
                    orig::thiscall1(0x0040_6b50, rd(this, 0x44), 4);
                }
            }
            0x104 => {
                if wp == 0x79 {
                    orig::thiscall4(0x0040_6410, rd(this, 0x44), hwnd(), 0x104, 0x79, lp);
                }
            }
            0x200 => {
                let send: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(orig::import(0x0045_3a50));
                let b: *const u8 = rd(this, 0x4c);
                send(rd(b, 0x1c), 8, hwnd(), 0);
                let b: *const u8 = rd(this, 0x50);
                send(rd(b, 0x1c), 8, hwnd(), 0);
                orig::thiscall0(0x0043_5e13, this);
            }
            _ => {}
        }
        base(msg, wp, lp)
    }
}

// --- batch 64 --------------------------------------------------------------------------

/// 0x00410fb0 (thiscall): the second weapon's trace step (see `trace_shot_step`), 200 per
/// tick with the drop scale at 0x441d18.
pub unsafe extern "thiscall" fn trace_step_410fb0(this: *mut u8) {
    unsafe { trace_step(this, 200, 200, 0x0044_1d18, None, None) }
}

/// 0x0040f4a0 (thiscall, ret 8): opens the map pop-up for owner `parent` (field_44) and
/// game `g` (field_40): a picture sprite (image 0x21, anchored at its centre, layer 0x2e8
/// of the scene view) in field_4c and a second one (image 0x22 at (400, 40)) in field_50,
/// then a WS_POPUP window covering the screen with cursor 0x68.
pub unsafe extern "thiscall" fn open_map_popup(this: *mut u8, parent: u32, g: *const u8) -> u32 {
    unsafe {
        wr(this, 0x44, parent);
        wr(this, 0x40, g as u32);
        let make = |x: u32, y: u32, img: u32| {
            let m = orig::cdecl1(0x0043_31a5, 0xf4) as *mut u8;
            if m.is_null() {
                m
            } else {
                let g: *const u8 = rd(this, 0x40);
                let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32, u32) -> *mut u8 = transmute(0x0041_7ad0usize);
                f(m, x, y, 0, rd(g, 0xa8), img, rd(g, 0x124))
            }
        };
        let s = make(0, 0, 0x21);
        wr(this, 0x4c, s as u32);
        let fr: *const i32 = rd(s, 0x74);
        let h = if fr.is_null() { 0 } else { *fr.add(4) - *fr.add(2) };
        let w = if fr.is_null() { 0 } else { *fr.add(3) - *fr.add(1) };
        orig::thiscall2(0x0041_80d0, s, (w / 2) as u32, (h / 2) as u32);
        let g: *const u8 = rd(this, 0x40);
        let d: *const u8 = rd(g, 0x80);
        orig::thiscall2(0x0041_7c60, rd(this, 0x4c), rd(d, 0x2e8), rd(g, 0x118));
        let s: *mut u8 = rd(this, 0x4c);
        wr(s, 0xd8, 1u32);
        let s = make(0x190, 0x28, 0x22);
        wr(this, 0x50, s as u32);
        let g: *const u8 = rd(this, 0x40);
        let d: *const u8 = rd(g, 0x80);
        orig::thiscall2(0x0041_7c60, s, rd(d, 0x2e8), 0);
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let load: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3a44));
        let cur = load(rd(state(), 8), 0x68);
        let metric: unsafe extern "system" fn(i32) -> i32 = transmute(orig::import(0x0045_3a00));
        let cy = metric(1);
        let cx = metric(0);
        let rc: [i32; 4] = [0, 0, cx, cy];
        let reg: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(0x0043_435eusize);
        let cls = reg(0, cur, 0, 0);
        let create: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, *const i32, u32, u32, u32) -> u32 = transmute(0x0041_bda0usize);
        create(this, 0, cls, 0x0044_b2d0, 0x8000_0000, rc.as_ptr(), parent, 0, 0)
    }
}

/// 0x004145f0 (thiscall): shows the trophy room backdrop: loads bitmap resource 0x92
/// (field_54, once) and its surface (field_58, once; 0 with both freed when either
/// fails), sets the display palette from the bitmap (after 0x407590), frees the bitmap
/// and copies the surface to the whole 640x480 view (0x419af0). Returns 1.
pub unsafe extern "thiscall" fn show_trophy_backdrop(this: *mut u8) -> u32 {
    unsafe {
        let drop_field = |off: usize| {
            let p: *mut u8 = rd(this, off);
            if !p.is_null() {
                vdelete(p);
            }
            wr(this, off, 0u32);
        };
        if rd::<u32>(this, 0x54) == 0 {
            let m = orig::cdecl1(0x0043_31a5, 8) as *mut u8;
            let b = if m.is_null() { 0 } else { orig::thiscall0(0x0041_c750, m) };
            wr(this, 0x54, b);
            let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
            if orig::thiscall2(0x0041_c7f0, rd(this, 0x54), 0x92, rd(state(), 8)) == 0 {
                drop_field(0x54);
                return 0;
            }
        }
        if rd::<u32>(this, 0x58) == 0 {
            let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
            let s = if m.is_null() { 0 } else { orig::thiscall0(0x0041_be20, m) };
            wr(this, 0x58, s);
            let g: *const u8 = rd(this, 0x44);
            if orig::thiscall3(0x0041_c260, s as *mut u8, rd(g, 0x80), rd(this, 0x54), 1) == 0 {
                let p: *mut u8 = rd(this, 0x54);
                if !p.is_null() {
                    vdelete(p);
                }
                wr(this, 0x54, 0u32);
                drop_field(0x58);
                return 0;
            }
        }
        let mut pal = [0u32; 8];
        orig::thiscall0(0x0041_eda0, pal.as_mut_ptr() as *mut u8);
        orig::thiscall1(0x0041_ee70, pal.as_mut_ptr() as *mut u8, rd(this, 0x54));
        orig::thiscall0(0x0040_7590, rd(this, 0x44));
        let g: *const u8 = rd(this, 0x44);
        orig::thiscall1(0x0041_d200, rd(g, 0x80), pal.as_mut_ptr() as u32);
        let p: *mut u8 = rd(this, 0x54);
        if !p.is_null() {
            vdelete(p);
        }
        wr(this, 0x54, 0u32);
        let g: *const u8 = rd(this, 0x44);
        let v: *mut u8 = rd(g, 0x118);
        wr(v, 0x5c, 0u32);
        let rc: [i32; 4] = [0, 0, 0x280, 0x1e0];
        let g: *const u8 = rd(this, 0x44);
        let d: *const u8 = rd(g, 0x80);
        let copy: unsafe extern "thiscall" fn(*mut u8, u32, u32, *const i32, u32, u32) -> u32 = transmute(0x0041_9af0usize);
        copy(rd(g, 0x118), rd(this, 0x58), rd(d, 0x2e8), rc.as_ptr(), 0, 0);
        orig::thiscall0(0x0041_ee10, pal.as_mut_ptr() as *mut u8);
    }
    1
}

// --- batch 65 --------------------------------------------------------------------------

/// The third trace's per-tick extra: scales its bullet sprite (field_a0) by its own
/// +0xf8 times the double at 0x441118 and moves it down to the hit point's y.
unsafe fn trace_401a90_pre(this: *mut u8) {
    unsafe {
        let b: *mut u8 = rd(this, 0xa0);
        set_scale(b, rd::<f64>(b, 0xf8) * *(0x0044_1118usize as *const f64));
        let b: *mut u8 = rd(this, 0xa0);
        let y: i32 = rd(this, 0x64);
        let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(b, 0x94));
        let x = gx(b);
        place_scaled(rd(this, 0xa0), x, y);
    }
}

unsafe fn trace_401a90_done(this: *mut u8) {
    unsafe {
        orig::thiscall0(0x0040_1c80, this);
    }
}

/// 0x00401a90 (thiscall): the third weapon's trace step (see `trace_shot_step`): 50 per
/// tick, sprites up to depth * 100, drop scale at 0x441110; its bullet sprite follows
/// the trace, and 0x401c80 runs when it stops or hits.
pub unsafe extern "thiscall" fn trace_step_401a90(this: *mut u8) {
    unsafe { trace_step(this, 50, 100, 0x0044_1110, Some(trace_401a90_pre), Some(trace_401a90_done)) }
}

/// 0x0040ba20 (thiscall, ret 4): loads the points of hunting area `area` (field_d4; 1..3 =
/// "map1.map".."map3.map") after clearing the old ones (0x40b8b0): a 20-byte header,
/// then 12-byte records (kind, x, y as floats) each becoming a 0x30-byte point object
/// (vtable 0x4418c8) added to the list at +0x4c, until end of file; then 0x40c1e0.
/// 0 when the file cannot be opened.
pub unsafe extern "thiscall" fn load_area_points(this: *mut u8, area: u32) -> u32 {
    unsafe {
        // The ifstream of the original, with its ios part 0x14 bytes in.
        let mut ifs = [0u32; 0x19];
        let f = ifs.as_mut_ptr() as *mut u8;
        orig::thiscall1(0x0042_fa60, f, 1);
        wr(this, 0xd4, area);
        orig::thiscall0(0x0040_b8b0, this);
        let name = match area {
            1 => Some(0x0044_b260u32),
            2 => Some(0x0044_b26c),
            3 => Some(0x0044_b278),
            _ => None,
        };
        if let Some(n) = name {
            orig::thiscall3(0x0042_fb70, f, n, 0x81, *(0x0044_5e68usize as *const u32));
        }
        let state = |f: *mut u8| {
            let vb: *const i32 = rd(f, 0);
            *f.add((*vb.add(1)) as usize + 8)
        };
        let close = |f: *mut u8| {
            orig::thiscall0(0x0042_fb50, f.add(0x14));
            orig::thiscall0(0x0042_f9c0, f.add(0x14));
        };
        if state(f) & 6 != 0 {
            close(f);
            return 0;
        }
        orig::thiscall1(0x0042_f890, f, 0);
        let mut head = [0u8; 0x14];
        orig::thiscall2(0x0042_f810, f, head.as_mut_ptr() as u32, 0x14);
        let mut rec = [0u32; 3];
        orig::thiscall2(0x0042_f810, f, rec.as_mut_ptr() as u32, 0xc);
        while state(f) & 1 == 0 {
            let m = orig::cdecl1(0x0043_31a5, 0x30) as *mut u8;
            let p = if m.is_null() {
                m
            } else {
                orig::thiscall0(0x0041_f320, m);
                wr(m, 0, 0x0044_18c8u32);
                m
            };
            wr(p, 0x28, rec[0]);
            wr(p, 0x10, f32::from_bits(rec[1]) as f64);
            wr(p, 0x18, f32::from_bits(rec[2]) as f64);
            orig::thiscall1(0x0043_18a8, this.add(0x4c), p as u32);
            orig::thiscall2(0x0042_f810, f, rec.as_mut_ptr() as u32, 0xc);
        }
        orig::thiscall0(0x0040_c1e0, this);
        close(f);
    }
    1
}

/// 0x00419ba0 (thiscall): keeps this view's scroll position (+0x14/+0x18) and source rect
/// (field_0c, made once as the size of the target field_08) inside the source picture
/// (field_04): wrapping axes (+0x5c / +0x60) take the position modulo the picture size,
/// the others clamp it; the rect is cut to both the picture and the target.
pub unsafe extern "thiscall" fn clamp_view(this: *mut u8) {
    unsafe {
        if rd::<u32>(this, 8) == 0 || rd::<u32>(this, 4) == 0 {
            return;
        }
        let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        if rd::<u32>(this, 0xc) == 0 {
            let m = orig::cdecl1(0x0043_31a5, 0x10) as *mut i32;
            wr(this, 0xc, m as u32);
            let t: *const u8 = rd(this, 8);
            set(m, 0, 0, rd(t, 0x14), rd(t, 0x18));
        }
        let src: *const u8 = rd(this, 4);
        let mut r = [0i32; 4];
        // One axis: `wrap` flag offset, position offset, picture size, rect low/high index.
        let axis = |wrap: usize, pos: usize, size: i32, lo: usize, hi: usize| {
            if rd::<u32>(this, wrap) != 0 {
                if rd::<i32>(this, pos) < 0 {
                    loop {
                        let v = rd::<i32>(this, pos).wrapping_add(size);
                        wr(this, pos, v);
                        if v >= 0 {
                            break;
                        }
                    }
                }
                let mut v: i32 = rd(this, pos);
                if v >= size {
                    loop {
                        v = v.wrapping_sub(size);
                        if v < size {
                            break;
                        }
                    }
                    wr(this, pos, v);
                }
            } else {
                let p: i32 = rd(this, pos);
                if p < 0 {
                    wr(this, pos, 0i32);
                } else {
                    let rc: *const i32 = rd(this, 0xc);
                    if (*rc.add(hi) - *rc.add(lo)).wrapping_add(p) > size {
                        wr(this, pos, (*rc.add(lo) - *rc.add(hi)).wrapping_add(size));
                    }
                }
            }
        };
        axis(0x5c, 0x14, rd(src, 0x14), 0, 2);
        axis(0x60, 0x18, rd(src, 0x18), 1, 3);
        let src: *const u8 = rd(this, 4);
        set(r.as_mut_ptr(), 0, 0, rd(src, 0x14), rd(src, 0x18));
        let rc: *mut i32 = rd(this, 0xc);
        let d = *rc.add(2) - *rc - r[2];
        if d > 0 {
            *rc.add(2) -= d;
        }
        let rc: *mut i32 = rd(this, 0xc);
        let d = *rc.add(3) - *rc.add(1) - r[3];
        if d > 0 {
            *rc.add(3) -= d;
        }
        let t: *const u8 = rd(this, 8);
        set(r.as_mut_ptr(), 0, 0, rd(t, 0x14), rd(t, 0x18));
        let rc: *mut i32 = rd(this, 0xc);
        let d = *rc.add(2) - r[2];
        if d > 0 {
            *rc.add(2) -= d;
        }
        let rc: *mut i32 = rd(this, 0xc);
        let d = *rc.add(3) - r[3];
        if d > 0 {
            *rc.add(3) -= d;
        }
        if rd::<u32>(this, 0x5c) == 0 {
            let rc: *const i32 = rd(this, 0xc);
            let src: *const u8 = rd(this, 4);
            let p: i32 = rd(this, 0x14);
            let d = (*rc.add(2) - rd::<i32>(src, 0x14) - *rc).wrapping_add(p);
            if d > 0 {
                wr(this, 0x14, p - d);
            } else if p < 0 {
                wr(this, 0x14, 0i32);
            }
        }
        if rd::<u32>(this, 0x60) == 0 {
            let rc: *const i32 = rd(this, 0xc);
            let src: *const u8 = rd(this, 4);
            let p: i32 = rd(this, 0x18);
            let d = (*rc.add(3) - *rc.add(1) - rd::<i32>(src, 0x18)).wrapping_add(p);
            if d > 0 {
                wr(this, 0x18, p - d);
            } else if p < 0 {
                wr(this, 0x18, 0i32);
            }
        }
    }
}

// --- batch 66 --------------------------------------------------------------------------

/// 0x00420180 (thiscall, ret 4): reads a .bmp from CFile `f` into this DIB: the header
/// (an OS/2 core header is widened to a BITMAPINFOHEADER), a 0x428-byte info block with
/// a 256-entry palette (read whole, or from the core header's RGB triples) into field_0c
/// and the pixel bits (bfSize - bfOffBits bytes) into field_10, freeing the old ones
/// (the old bits only when field_14 says they are owned). 0 when it is not a bitmap or
/// memory runs out.
pub unsafe extern "thiscall" fn read_dib(this: *mut u8, f: *mut u8) -> u32 {
    unsafe {
        let pos: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(f, 0x14));
        let read = |buf: *mut u8, n: u32| {
            let r: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32) -> u32 = transmute(vfn(f, 0x3c));
            r(f, buf, n)
        };
        let seek = |off: u32| {
            let s: unsafe extern "thiscall" fn(*mut u8, u32, u32) -> u32 = transmute(vfn(f, 0x30));
            s(f, off, 0);
        };
        let start = pos(f);
        let mut bfh = [0u8; 0xe];
        read(bfh.as_mut_ptr(), 0xe);
        if u16::from_le_bytes([bfh[0], bfh[1]]) != 0x4d42 {
            return 0;
        }
        let mut bih = [0u8; 0x28];
        read(bih.as_mut_ptr(), 0x28);
        let mut core = false;
        if u32::from_le_bytes([bih[0], bih[1], bih[2], bih[3]]) != 0x28 {
            seek(start.wrapping_add(0xe));
            core = true;
            let mut c = [0u8; 0xc];
            read(c.as_mut_ptr(), 0xc);
            bih = [0u8; 0x28];
            bih[0] = 0x28;
            bih[4..6].copy_from_slice(&c[4..6]);
            bih[8..10].copy_from_slice(&c[6..8]);
            bih[0xc..0x10].copy_from_slice(&c[8..0xc]);
        }
        let ncolors = orig::cdecl1(0x0042_0500, bih.as_mut_ptr() as u32) as i32;
        let rd32 = |b: &[u8], o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        let size = rd32(&bfh, 2).wrapping_sub(rd32(&bfh, 0xa));
        let info = orig::cdecl1(0x0042_2950, 0x428) as *mut u8;
        if info.is_null() {
            return 0;
        }
        core::ptr::copy_nonoverlapping(bih.as_ptr(), info, 0x28);
        if !core {
            read(info.add(0x28), 0x400);
        } else {
            let mut q = info.add(0x28);
            for _ in 0..ncolors.max(0) {
                let mut t = [0u8; 3];
                read(t.as_mut_ptr(), 3);
                *q = t[0];
                *q.add(1) = t[1];
                *q.add(2) = t[2];
                *q.add(3) = 0;
                q = q.add(4);
            }
        }
        let bits = orig::cdecl1(0x0042_2950, size) as *mut u8;
        if bits.is_null() {
            orig::cdecl1(0x0042_28e0, info as u32);
            return 0;
        }
        seek(rd32(&bfh, 0xa).wrapping_add(start));
        read(bits, size);
        let old: u32 = rd(this, 0xc);
        if old != 0 {
            orig::cdecl1(0x0042_28e0, old);
        }
        wr(this, 0xc, info as u32);
        if rd::<u32>(this, 0x14) != 0 {
            let old: u32 = rd(this, 0x10);
            if old != 0 {
                orig::cdecl1(0x0042_28e0, old);
            }
        }
        wr(this, 0x10, bits as u32);
    }
    1
}

/// Draws the picker sprite (field_8c) at its window position and puts it back.
unsafe fn draw_picker(this: *mut u8) {
    unsafe {
        let s: *mut u8 = rd(this, 0x8c);
        let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x88));
        let x = gx(s);
        let s: *mut u8 = rd(this, 0x8c);
        let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x8c));
        let y = gy(s);
        let mut rc = [0i32; 4];
        let get: unsafe extern "system" fn(u32, *mut i32) -> i32 = transmute(orig::import(0x0045_3a6c));
        get(rd(this, 0x1c), rc.as_mut_ptr());
        move_sprite_to(rd(this, 0x8c), rc[0].wrapping_add(x), rc[1].wrapping_add(y));
        let s: *mut u8 = rd(this, 0x8c);
        let draw: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(s, 0x84));
        draw(s);
        move_sprite_to(rd(this, 0x8c), x, y);
    }
}

/// 0x004022b0 (thiscall, ret 12): window procedure of the picture picker panel: after
/// WM_PAINT the picker sprite (field_8c) is drawn on top; clicks on buttons 0x66 / 0x67
/// step its frame back / forward (wrapping) and redraw it; WM_SYSKEYDOWN is also sent to
/// the owner. Everything goes through the base procedure 0x41aad0.
pub unsafe extern "thiscall" fn picker_wndproc(this: *mut u8, msg: u32, wp: u32, lp: u32) -> u32 {
    unsafe {
        match msg {
            0xf => {
                let r = orig::thiscall3(0x0041_aad0, this, 0xf, wp, lp);
                draw_picker(this);
                return r;
            }
            0x4e => {
                if lp != 0 && rd::<i32>(lp as *const u8, 8) == -2 {
                    let s: *mut u8 = rd(this, 0x8c);
                    let f: i32 = rd(s, 0x78);
                    if wp == 0x66 {
                        let mut f = f - 1;
                        if f < 0 {
                            f = rd::<i32>(s, 0x64) - 1;
                        }
                        show_frame(s, f);
                        draw_picker(this);
                    } else if wp == 0x67 {
                        let mut f = f + 1;
                        if f >= rd::<i32>(s, 0x64) {
                            f = 0;
                        }
                        show_frame(s, f);
                        draw_picker(this);
                    }
                }
            }
            0x104 => {
                send_to_owner(this, 0x104, wp, lp);
            }
            _ => {}
        }
        orig::thiscall3(0x0041_aad0, this, msg, wp, lp)
    }
}

/// 0x00412000 (thiscall): step of the falling-sign animal: plays sound 0xa4 once; at
/// field_50 == 4 it starts falling (state 3), sliding down 4 px a tick until past y 510,
/// when it leaves the scene (state 6). In state 6, once a second, it waits for sound 0x8d
/// to finish and replays it while field_50 counts up from -4, then plays 0xa5 and starts
/// over. Otherwise it animates its frames every 4 ticks, bouncing at the ends (0xa5 once
/// at the last frame).
pub unsafe extern "thiscall" fn sign_animal_step(this: *mut u8) {
    unsafe {
        let f30: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(this, 0x30));
        f30(this);
        wr(this, 0x14, rd::<i32>(this, 0x14) - 1);
        let snd = |id: u32| {
            orig::thiscall2(0x0041_9030, rd(this, 0x3c), id, 0);
        };
        if rd::<u32>(this, 0x98) == 0 {
            wr(this, 0x98, 1u32);
            snd(0xa4);
        }
        if rd::<i32>(this, 0x50) == 4 {
            wr(this, 0x50, -4i32);
            wr(this, 0x38, 3u32);
        }
        let state: u32 = rd(this, 0x38);
        if state == 3 {
            let s: *mut u8 = rd(this, 4);
            let gx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x94));
            let x = gx(s);
            let s: *mut u8 = rd(this, 4);
            let gy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(s, 0x98));
            let y = gy(s) + 4;
            move_sprite_to(rd(this, 4), x, y);
            if y > 0x1fe {
                wr(this, 0x38, 6u32);
                let mut rc = [0i32; 4];
                let s: *mut u8 = rd(this, 4);
                let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(s, 0x30));
                get(s, rc.as_mut_ptr());
                let o: *mut u8 = rd(this, 0x40);
                let l = o.add(0xf0);
                let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut i32, u32) -> u32 = transmute(vfn(l, 0x14));
                f(l, 0, 4, rc.as_mut_ptr(), 0);
                let o: *mut u8 = rd(this, 0x40);
                remove_sprite(o.add(0xd4), rd(this, 4));
            }
            return;
        }
        if state == 6 {
            let tick: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3864));
            if rd::<u32>(this, 0xa0) == 0 {
                wr(this, 0xa0, tick());
            }
            if tick().wrapping_sub(rd(this, 0xa0)) < 1000 {
                return;
            }
            wr(this, 0xa0, 0u32);
            if rd::<i32>(this, 0x50) < 0 {
                let mut playing = 0u32;
                orig::thiscall2(0x0041_9420, rd(this, 0x3c), 0x8d, &mut playing as *mut u32 as u32);
                if playing == 1 {
                    return;
                }
                snd(0x8d);
                wr(this, 0x50, rd::<i32>(this, 0x50) + 1);
            } else {
                snd(0xa5);
                wr(this, 0x50, 0u32);
                wr(this, 0x2c, 2u32);
                wr(this, 0x30, 0u32);
                wr(this, 0x14, 3u32);
                wr(this, 0x24, 1u32);
                wr(this, 0x28, 1u32);
                wr(this, 0x98, 0u32);
                wr(this, 0x9c, 0u32);
            }
            return;
        }
        if rd::<i32>(this, 0x14) >= 0 {
            return;
        }
        let s: *const u8 = rd(this, 4);
        let mut f = rd::<i32>(s, 0x78).wrapping_add(rd(this, 0x18));
        if f < 0 {
            wr(this, 0x2c, 1u32);
            wr(this, 0x30, 1u32);
            wr(this, 0x24, 1u32);
            wr(this, 0x28, 1u32);
            f = 0;
            wr(this, 0x98, 0u32);
            wr(this, 0x9c, 0u32);
        } else if f >= rd::<i32>(s, 0x64) - 1 {
            if rd::<u32>(this, 0x9c) == 0 {
                wr(this, 0x9c, 1u32);
                snd(0xa5);
            }
            wr(this, 0x18, -1i32);
            f -= 2;
        }
        wr(this, 0x14, 3u32);
        show_frame(rd(this, 4), f);
    }
}

// --- batch 67 --------------------------------------------------------------------------

/// x87 `fpatan`: atan2(y, x) computed by the FPU as the original does, so results match
/// to the last bit (the CRT's atan2 need not).
pub fn x87_atan2(y: f64, x: f64) -> f64 {
    let mut r = 0f64;
    unsafe {
        core::arch::asm!(
            "fld qword ptr [{y}]",
            "fld qword ptr [{x}]",
            "fpatan",
            "fstp qword ptr [{r}]",
            y = in(reg) &y,
            x = in(reg) &x,
            r = in(reg) &mut r,
            out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
            out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _,
        );
    }
    r
}

/// 0x004041f0 (thiscall): places this deer on screen: within 1000 of the hunter it is
/// visible (field_90); in the hunt view (game state 8) its sprite (field_5c, after
/// 0x405540) is projected through the camera (0x411770 on game +0x0c, from the bearing
/// and distance to the hunter's camera) at 0.9 times the returned scale, animated one
/// frame per 100 ms (looping, or holding the last frame in mode 4), anchored at its
/// bottom centre and given a depth of distance * 100. Out of range, or outside the hunt
/// view, the sprite is hidden (0x405790).
pub unsafe extern "thiscall" fn place_deer_sprite(this: *mut u8) {
    unsafe {
        let dist: unsafe extern "thiscall" fn(*mut u8) -> f64 = transmute(0x0040_4da0usize);
        let app = || *(0x0044_f6ecusize as *const *const u8);
        let d = dist(this);
        if !(d < *(0x0044_1410usize as *const f64)) {
            wr(this, 0x90, 0u32);
            if rd::<u32>(app(), 0x18) == 8 && rd::<u32>(this, 0x5c) != 0 {
                orig::thiscall0(0x0040_5790, this);
            }
            return;
        }
        wr(this, 0x90, 1u32);
        if rd::<u32>(app(), 0x18) != 8 {
            if rd::<u32>(this, 0x5c) != 0 {
                orig::thiscall0(0x0040_5790, this);
            }
            return;
        }
        orig::thiscall0(0x0040_5540, this);
        if rd::<u32>(this, 0x5c) == 0 {
            return;
        }
        let below_feet = look_canvas(this);
        let h: *const u8 = rd(this, 0x58);
        let c: *const u8 = rd(h, 0x9c);
        let dy = rd::<f64>(this, 0x18) - rd::<f64>(c, 0x18);
        let dx = rd::<f64>(this, 0x10) - rd::<f64>(c, 0x10);
        let bearing = x87_atan2(dy, dx);
        let mut scale = 0f64;
        let mut pt = [0i32; 2];
        let d2 = dist(this);
        let project: unsafe extern "thiscall" fn(*const u8, f64, f64, *mut f64, *mut i32) -> u32 = transmute(0x0041_1770usize);
        project(rd(app(), 0xc), bearing, d2, &mut scale, pt.as_mut_ptr());
        scale *= *(0x0044_1448usize as *const f64);
        let s: *mut u8 = rd(this, 0x5c);
        let n: i32 = rd(s, 0x64);
        if rd::<i32>(this, 0x6c) >= n {
            wr(this, 0x6c, if rd::<u32>(this, 0x74) == 4 { n - 1 } else { 0 });
        }
        show_frame(s, rd(this, 0x6c));
        let now: u32 = rd(this, 0xe8);
        if now.wrapping_sub(rd(this, 0x70)) > 100 {
            wr(this, 0x70, now);
            wr(this, 0x6c, rd::<i32>(this, 0x6c) + 1);
        }
        let s: *mut u8 = rd(this, 0x5c);
        let fr: *const i32 = rd(s, 0x74);
        let w = if fr.is_null() { 0 } else { *fr.add(3) - *fr.add(1) };
        pt[0] = pt[0].wrapping_add(((w as f64 * scale - *(0x0044_1450usize as *const f64)) * *(0x0044_1458usize as *const f64)) as i32);
        let fr: *const i32 = rd(s, 0x74);
        let hgt = if fr.is_null() { 0 } else { *fr.add(4) - *fr.add(2) };
        pt[1] = pt[1].wrapping_sub(((hgt - below_feet) as f64 * scale) as i32);
        orig::thiscall2(0x0041_73b0, s, pt[0] as u32, pt[1] as u32);
        set_scale(rd(this, 0x5c), scale);
        let d3 = dist(this);
        orig::thiscall1(0x0041_80a0, rd(this, 0x5c), (d3 * *(0x0044_1460usize as *const f64)) as i32 as u32);
    }
}

/// 0x00405e30 (thiscall): game constructor: base 0x41e910, the two scene lists (+0xac,
/// +0xd4), the pointer list at +0xfc (vtable 0x4415a8), +0x150 (0x41e970), the name
/// string (+0x198), vtable 0x441590; seeds rand with the time, keeps the start tick
/// (+0x188), makes the image bank (+0x120, 0x41e160), sets the defaults and loads the
/// saved settings (0x40a3d0).
pub unsafe extern "thiscall" fn ctor_game(this: *mut u8) -> *mut u8 {
    unsafe {
        orig::thiscall0(0x0041_e910, this);
        orig::thiscall0(0x0041_6dc0, this.add(0xac));
        orig::thiscall0(0x0041_6dc0, this.add(0xd4));
        orig::thiscall1(0x0043_17d3, this.add(0xfc), 10);
        wr(this, 0xfc, 0x0044_15a8u32);
        orig::thiscall0(0x0041_e970, this.add(0x150));
        orig::thiscall0(0x0043_6087, this.add(0x198));
        wr(this, 0, 0x0044_1590u32);
        let t = orig::cdecl1(0x0042_27b0, 0);
        orig::cdecl1(0x0042_2770, t);
        let tick: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3864));
        wr(this, 0x188, tick());
        wr(this, 0x18, 0u32);
        wr(this, 0x20, -2i32);
        wr(this, 0x24, -1i32);
        wr(this, 0x6c, 0u32);
        wr(this, 0x28, 1u32);
        for o in [0x2c, 0x30, 0x80, 0x84, 0x128, 0x12c, 0x130] {
            wr(this, o, 0u32);
        }
        wr(this, 0x180, 0x24u32);
        for o in [
            0x8c, 0x90, 0x94, 0x98, 0x9c, 0xa4, 0xa8, 0xa0, 0x88, 0x118, 0x11c, 0x60, 0x64, 0x68, 0x70, 0x74, 0x78, 0x7c,
            0x18c, 0x194, 0x190, 4, 8, 0x14, 0xc,
        ] {
            wr(this, o, 0u32);
        }
        let m = orig::cdecl1(0x0043_31a5, 0x54) as *mut u8;
        let bank = if m.is_null() { 0 } else { orig::thiscall0(0x0041_e160, m) };
        wr(this, 0x120, bank);
        for o in [0x124, 0x38, 0x3c, 0x40, 0x4c, 0x44, 0x48, 0x50] {
            wr(this, o, 0u32);
        }
        wr(this, 0x1c, 0xfu32);
        wr(this, 0x5c, 0u32);
        wr(this, 0x34, 0u32);
        wr(this, 0x58, 1u32);
        for o in [0x134, 0x138, 0x13c, 0x140, 0x144, 0x148] {
            wr(this, o, 0u32);
        }
        orig::thiscall0(0x0040_a3d0, this);
        wr(this, 0x1ac, 0u32);
    }
    this
}

/// Tells the edit's owner about a focus change: WM_NOTIFY with the header at +0x40
/// (this window, its control id, `code`).
unsafe fn notify_focus(this: *mut u8, code: i32) {
    unsafe {
        let id: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(0x0043_5cffusize);
        wr(this, 0x40, if this.is_null() { 0 } else { rd::<u32>(this, 0x1c) });
        wr(this, 0x44, id(this));
        wr(this, 0x48, code);
        let mut h: u32 = rd(this, 0x20);
        if h == 0 {
            let parent: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3a4c));
            h = parent(rd(this, 0x1c));
        }
        let from: unsafe extern "system" fn(u32) -> *const u8 = transmute(0x0043_364busize);
        let w = from(h);
        let send: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(orig::import(0x0045_3a50));
        send(rd(w, 0x1c), 0x4e, id(this), this.add(0x40) as u32);
    }
}

/// 0x0041fcc0 (thiscall, ret 12): window procedure of the name edit box: gaining focus
/// selects all and tells the owner (code -7), losing it clears the selection (-8);
/// it wants all keys; Tab, Enter, Shift and Esc are posted to the owner and key 2 is
/// eaten; mouse moves without focus go to Default; right clicks are ignored. Everything
/// else goes to CWnd 0x434576.
pub unsafe extern "thiscall" fn name_edit_wndproc(this: *mut u8, msg: u32, wp: u32, lp: u32) -> u32 {
    unsafe {
        let send: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(orig::import(0x0045_3a50));
        let post: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a10));
        match msg {
            8 => {
                wr(this, 0x4c, 0u32);
                send(rd(this, 0x1c), 0xb1, u32::MAX, u32::MAX);
                send(rd(this, 0x1c), 0xb7, 0, 0);
                notify_focus(this, -8);
            }
            7 => {
                wr(this, 0x4c, 1u32);
                send(rd(this, 0x1c), 0xb1, 0, u32::MAX);
                send(rd(this, 0x1c), 0xb7, 0, 0);
                post(rd(this, 0x1c), 0xb7, 0, 0);
                notify_focus(this, -7);
            }
            0x87 => return 6,
            0x100..=0x102 => match wp {
                2 => return 0,
                9 | 0xd | 0x10 | 0x1b => {
                    let mut h: u32 = rd(this, 0x20);
                    if h == 0 {
                        let parent: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3a4c));
                        h = parent(rd(this, 0x1c));
                    }
                    let from: unsafe extern "system" fn(u32) -> *const u8 = transmute(0x0043_364busize);
                    let w = from(h);
                    post(rd(w, 0x1c), msg, wp, lp);
                    return 0;
                }
                _ => {}
            },
            0x200 => {
                let focused = rd::<u32>(this, 0x4c) != 0 && {
                    let focus: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_39c8));
                    let from: unsafe extern "system" fn(u32) -> *mut u8 = transmute(0x0043_364busize);
                    from(focus()) == this
                };
                if !focused {
                    orig::thiscall0(0x0043_5e13, this);
                }
            }
            0x204 => return 0,
            _ => {}
        }
        orig::thiscall3(0x0043_4576, this, msg, wp, lp)
    }
}

// --- batch 68 --------------------------------------------------------------------------

/// The CRT's `_ftol` (0x422740): truncates through a 64-bit `fistp` and keeps the low
/// dword, so values past i32 wrap and NaN, infinities and values past i64 give 0.
pub fn ftol(x: f64) -> i32 {
    if x.is_nan() || !(-9.223_372_036_854_775_808e18..9.223_372_036_854_775_808e18).contains(&x) {
        0
    } else {
        (x as i64) as i32
    }
}

/// 0x004205d0 (thiscall, ret 16): copies rect `rc` of this bottom-up 8-bit DIB to (x, y)
/// on `surf`, clipped to the surface; nothing when the rect starts outside the DIB or
/// misses the surface entirely. The surface is locked around the copy.
pub unsafe extern "thiscall" fn dib_to_surface(this: *mut u8, surf: *mut u8, rc: *const i32, x: i32, y: i32) {
    unsafe {
        if surf.is_null() || rc.is_null() || rd::<u32>(surf, 8) == 0 {
            return;
        }
        let mut desc = [0u32; 0x1b];
        desc[0] = 0x6c;
        if orig::thiscall1(0x0041_c600, surf, desc.as_mut_ptr() as u32) != 0 {
            return;
        }
        let vf = |off: usize| {
            let f: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(this, off));
            f(this)
        };
        let unlock = || {
            orig::thiscall0(0x0041_c680, surf);
        };
        let (left, top, right, bottom) = (*rc, *rc.add(1), *rc.add(2), *rc.add(3));
        let dw = desc[3] as i32;
        let dh = desc[2] as i32;
        if left < 0 || top < 0 || left > vf(0x24) || top > vf(0x28) || x > dw || y > dh {
            unlock();
            return;
        }
        if x.wrapping_sub(left).wrapping_add(right) < 0 || y.wrapping_sub(top).wrapping_add(bottom) < 0 {
            unlock();
            return;
        }
        let mut dst = desc[9] as usize as *mut u8;
        let row = (vf(0x28) - top - 1).wrapping_mul(vf(0x34));
        let mut src = (row.wrapping_add(rd(this, 0x10)).wrapping_add(left)) as usize as *const u8;
        let w = right - left;
        let cw = if x + w > dw {
            dw - x
        } else if x < 0 {
            src = src.wrapping_offset(-(x as isize));
            x + w
        } else {
            w
        };
        let h = bottom - top;
        let rows = if y + h > dh {
            dh - y
        } else if y < 0 {
            src = src.wrapping_offset(vf(0x34).wrapping_mul(y) as isize);
            y + h
        } else {
            h
        };
        let pitch = desc[4] as i32;
        if x > 0 {
            if y > 0 {
                dst = dst.wrapping_offset(pitch.wrapping_mul(y).wrapping_add(x) as isize);
            } else {
                dst = dst.wrapping_offset(x as isize);
            }
        } else if y > 0 {
            dst = dst.wrapping_offset(pitch.wrapping_mul(y) as isize);
        }
        for _ in 0..rows.max(0) {
            core::ptr::copy_nonoverlapping(src, dst, cw as u32 as usize);
            dst = dst.wrapping_offset(pitch as isize);
            src = src.wrapping_offset(-(vf(0x34) as isize));
        }
        unlock();
    }
}

/// 0x00403bb0 (thiscall): the deer's senses, once a second while within range (the double
/// at 0x441438) of the hunter: the chance of noticing him (field_60 / 2 * noise^2 /
/// distance out of 80000; doubled when he is in view and not hidden, cut by a quarter
/// when 0x40b5e0, and certain when his noise (+0xb0) passes 750) makes it flee
/// (0x4043f0, state 3 for 3 to 5 s); otherwise a curiosity roll out of 10000 (his scent
/// +0xac, a quarter more when in view and 0x40b620) makes it walk toward him (state 2).
/// While curious it gives up past the double at 0x441440, or 1 in 200 ticks wanders off.
pub unsafe extern "thiscall" fn deer_senses_step(this: *mut u8) {
    unsafe {
        let dist: unsafe extern "thiscall" fn(*mut u8) -> f64 = transmute(0x0040_4da0usize);
        if !(dist(this) < *(0x0044_1438usize as *const f64)) {
            return;
        }
        if rd::<u32>(this, 0xe8).wrapping_sub(rd(this, 0xec)) <= 1000 {
            return;
        }
        let hunter = || -> *mut u8 { rd(rd::<*const u8>(this, 0x58), 0x9c) };
        let noise: u32 = rd(hunter(), 0xb0);
        let n = (rd::<u32>(this, 0x60) >> 1).wrapping_mul(noise).wrapping_mul(noise);
        let mut chance = ftol(n as f64 / dist(this)) as u32;
        let mut curious: u32 = rd(hunter(), 0xac);
        if deer_in_view(this) != 0 {
            if orig::thiscall0(0x0040_b620, hunter()) != 0 {
                curious = curious.wrapping_add(curious >> 2);
            }
            if orig::thiscall0(0x0040_b600, hunter()) == 0 {
                chance = chance.wrapping_add(chance);
            }
        }
        if orig::thiscall0(0x0040_b5e0, hunter()) != 0 {
            chance = chance.wrapping_sub(chance >> 2);
        }
        let flee = ((crt_rand() % 80000) as u32) < chance || rd::<u32>(hunter(), 0xb0) > 0x2ee;
        if flee {
            if rd::<u32>(this, 0x74) != 3 {
                orig::thiscall0(0x0040_43f0, this);
                let now: u32 = rd(this, 0xe8);
                let r = crt_rand() % 2000;
                wr(this, 0x78, 3u32);
                wr(this, 0x88, now);
                wr(this, 0x8c, (r as u32).wrapping_add(now).wrapping_add(0xbb8));
            }
        } else if ((crt_rand() % 10000) as u32) < curious && rd::<u32>(this, 0x74) != 3 && rd::<u32>(this, 0x64) == 0 {
            let mut tmp = [0u32; 6];
            orig::thiscall2(0x0040_3610, this.add(0x98), tmp.as_mut_ptr() as u32, hunter().add(8) as u32);
            orig::thiscall0(0x0041_e110, tmp.as_mut_ptr() as *mut u8);
            wr(this, 0x78, 2u32);
            wr(this, 0x88, rd::<u32>(this, 0xe8));
            wr(this, 0x64, 1u32);
        }
        if rd::<u32>(this, 0x64) != 0 {
            let d = dist(this);
            if d > *(0x0044_1440usize as *const f64) {
                wr(this, 0x64, 0u32);
                wr(this, 0xec, rd::<u32>(this, 0xe8));
                return;
            }
            if crt_rand() % 200 == 0 {
                wr(this, 0x64, 0u32);
                wr(this, 0x78, 2u32);
                wr(this, 0x88, rd::<u32>(this, 0xe8));
                orig::thiscall0(0x0040_4590, this);
            }
        }
        wr(this, 0xec, rd::<u32>(this, 0xe8));
    }
}

/// 0x00407360 (thiscall): opens the hunt view: leaves the current screen, switches the
/// display (field_80, 0x41ccd0) to 640x480x8 on the main window, loads cursor 0x68 into
/// 0x44f710, builds the two scene views (+0x118 full screen, +0x11c the 640x425 area
/// above the panel) attached to the scene lists, the frame state (+0x88, made once) and
/// loads the deer art (0x405cc0). Returns 1 (field_84 = 1), or 0.
pub unsafe extern "thiscall" fn open_hunt_view(this: *mut u8) -> u32 {
    unsafe {
        orig::thiscall0(0x0040_c920, this);
        let disp: *mut u8 = rd(this, 0x80);
        if disp.is_null() {
            return 0;
        }
        let w: *const u8 = rd(this, 0x6c);
        let hwnd = if w.is_null() { 0 } else { rd::<u32>(w, 0x1c) };
        let mode: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32, u32) -> u32 = transmute(0x0041_ccd0usize);
        if mode(disp, hwnd, 1, 0x280, 0x1e0, 8, 1) == 0 {
            return 0;
        }
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let load: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3a44));
        *(0x0044_f710usize as *mut u32) = load(rd(state(), 8), 0x68);
        let m = orig::cdecl1(0x0043_31a5, 0xa8) as *mut u8;
        let v = if m.is_null() { 0 } else { orig::thiscall1(0x0041_9640, m, rd(this, 0x80)) };
        wr(this, 0x118, v);
        let m = orig::cdecl1(0x0043_31a5, 0xa8) as *mut u8;
        let v = if m.is_null() {
            0
        } else {
            let d: *const u8 = rd(this, 0x80);
            let rc: [i32; 4] = [0, 0, 0x280, 0x1a9];
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, *const i32, u32, u32) -> u32 = transmute(0x0041_96a0usize);
            f(m, d as u32, rd(d, 0x2e4), rd(d, 0x2e8), rc.as_ptr(), 0, 0)
        };
        wr(this, 0x11c, v);
        wr(this, 0xd0, rd::<u32>(this, 0x80));
        wr(this, 0xf8, rd::<u32>(this, 0x80));
        let attach = |view: usize, list: usize| {
            let v: *mut u8 = rd(this, view);
            let f: unsafe extern "thiscall" fn(*mut u8, *mut u8) -> u32 = transmute(vfn(v, 0x14));
            f(v, this.add(list));
        };
        attach(0x118, 0xc8);
        attach(0x11c, 0xf0);
        if rd::<u32>(this, 0x88) == 0 {
            let m = orig::cdecl1(0x0043_31a5, 0x14) as *mut u8;
            let f = if m.is_null() { 0 } else { orig::thiscall0(0x0041_eaa0, m) };
            wr(this, 0x88, f);
        }
        let f: *mut u8 = rd(this, 0x88);
        wr(f, 0xc, rd::<u32>(this, 0x118));
        wr(f, 4, this.add(0xac) as u32);
        wr(f, 0x10, rd::<u32>(this, 0x11c));
        wr(f, 8, this.add(0xd4) as u32);
        orig::thiscall1(0x0041_d1b0, rd(this, 0x80), rd(this, 0x88));
        orig::cdecl1(0x0040_5cc0, this as u32);
        wr(this, 0x84, 1u32);
    }
    1
}

// --- batch 69 --------------------------------------------------------------------------

/// 0x00415630 (thiscall): draws the trophy room: the room view, then the five place
/// labels ("First" .. "Fifth", 0x415150) in 14-px Times on the back buffer's DC, then
/// every trophy sprite in the room list (game +0xac) draws itself; field_5c = -1.
/// 0 without a game or when the DC is not available.
pub unsafe extern "thiscall" fn draw_trophy_room(this: *mut u8) -> u32 {
    unsafe {
        let g: *const u8 = rd(this, 0x44);
        if g.is_null() {
            return 0;
        }
        draw_view(rd(g, 0x118));
        let g: *const u8 = rd(this, 0x44);
        let disp: *const u8 = rd(g, 0x80);
        let mut hdc: u32 = 0;
        if orig::thiscall1(0x0041_c6a0, rd(disp, 0x2e8), &mut hdc as *mut u32 as u32) != 0 {
            return 0;
        }
        let bk: unsafe extern "system" fn(u32, i32) -> i32 = transmute(orig::import(0x0045_3634));
        bk(hdc, 1);
        let mut face: u32 = 0;
        orig::thiscall1(0x0043_61fb, &mut face as *mut u32 as *mut u8, 0x0044_b4fc);
        let create: unsafe extern "system" fn(i32, i32, i32, i32, i32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32 =
            transmute(orig::import(0x0045_3630));
        let font = create(0xe, 0, 0, 0, 0x190, 0, 0, 0, 1, 0, 0, 2, 0, face);
        orig::thiscall0(0x0043_61d2, &mut face as *mut u32 as *mut u8);
        let select: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_362c));
        let old = select(hdc, font);
        // 0x415150 takes the label as a CString by value and frees it itself.
        let label: unsafe extern "thiscall" fn(*mut u8, u32, u32, i32, i32, i32, i32) -> u32 = transmute(0x0041_5150usize);
        for (text, l, t, r, b) in [
            (0x0044_b390u32, 0xfa, 0x64, 0x104, 0x12c),
            (0x0044_b378, 5, 5, 0x8c, 0x28),
            (0x0044_b370, 0x1f4, 5, 0x186, 0x28),
            (0x0044_b368, 5, 0xdc, 0x8c, 0xff),
            (0x0044_b360, 0x1f4, 0xdc, 0x186, 0xff),
        ] {
            let mut cs: u32 = 0;
            orig::thiscall1(0x0043_61fb, &mut cs as *mut u32 as *mut u8, text);
            label(this, hdc, cs, l, t, r, b);
        }
        select(hdc, old);
        let del: unsafe extern "system" fn(u32) -> i32 = transmute(orig::import(0x0045_3628));
        del(font);
        orig::thiscall1(0x0041_c6c0, rd(disp, 0x2e8), hdc);
        let g: *const u8 = rd(this, 0x44);
        let mut node: *const u8 = rd(g, 0xb0);
        while !node.is_null() {
            let s: *mut u8 = rd(node, 8);
            node = rd(node, 0);
            if !s.is_null() {
                let draw: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(s, 0x84));
                coat_hook(COAT_DRAW, core::ptr::null_mut(), s);
                draw(s);
                coat_hook(COAT_DRAW, core::ptr::null_mut(), core::ptr::null_mut());
            }
        }
        wr(this, 0x5c, -1i32);
    }
    1
}

/// 0x00405a50 (thiscall): how squarely the hunter faces this deer: the cosine between the
/// hunter's facing (one of 8 compass directions, hunter +0x68) and the line from him to
/// the deer; -5 when the deer is more than 1000 away or the direction is unknown.
pub unsafe extern "thiscall" fn facing_cosine(this: *mut u8) -> f64 {
    unsafe {
        let dist: unsafe extern "thiscall" fn(*mut u8) -> f64 = transmute(0x0040_4da0usize);
        let d = dist(this);
        let far = *(0x0044_1508usize as *const f64);
        if !(d < *(0x0044_1410usize as *const f64) || d == *(0x0044_1410usize as *const f64) || d.is_nan()) {
            return far;
        }
        let mut v1 = [0u32; 6];
        let mut v2 = [0u32; 6];
        orig::thiscall0(0x0041_e140, v1.as_mut_ptr() as *mut u8);
        v1[0] = 0x0044_1548;
        orig::thiscall0(0x0041_e140, v2.as_mut_ptr() as *mut u8);
        v2[0] = 0x0044_1548;
        let free = |v1: &mut [u32; 6], v2: &mut [u32; 6]| {
            v2[0] = 0x0044_1548;
            orig::thiscall0(0x0042_0f30, v2.as_mut_ptr() as *mut u8);
            v1[0] = 0x0044_1548;
            orig::thiscall0(0x0042_0f30, v1.as_mut_ptr() as *mut u8);
        };
        let h: *const u8 = rd(rd::<*const u8>(this, 0x58), 0x9c);
        let vy = rd::<f64>(this, 0x18) - rd::<f64>(h, 0x18);
        let vx = rd::<f64>(this, 0x10) - rd::<f64>(h, 0x10);
        let z = *(0x0044_1408usize as *const f64);
        let one = *(0x0044_1510usize as *const f64);
        let m1 = *(0x0044_1450usize as *const f64);
        let (x, y) = match rd::<u32>(h, 0x68) {
            0 => (one, z),
            1 => (one, one),
            2 => (z, one),
            3 => (m1, one),
            4 => (m1, z),
            5 => (m1, m1),
            6 => (z, m1),
            7 => (one, m1),
            _ => {
                free(&mut v1, &mut v2);
                return far;
            }
        };
        let r = (x * vx + y * vy) / ((vx * vx + vy * vy).sqrt() * (x * x + y * y).sqrt());
        free(&mut v1, &mut v2);
        r
    }
}

/// 0x0040bc20 (thiscall, ret 8): draws the map's points with a marker sprite (field_1c,
/// remade from bank `bank` image 7 on layer 0x2f0 of `surf`): every point of the first
/// list (0x40b930 / 0x40b950) at its map position, with the picture for its kind (0..7 =
/// 0x24, 0x25, 0x26, 0x27, none, 0x1d, 0x1e, 0x1f); points of the second list (0x40b970 /
/// 0x40b990) are only placed, kind 0x14 becoming a random 0x15..0x19.
pub unsafe extern "thiscall" fn draw_map_points(this: *mut u8, bank: *const u8, surf: u32) {
    unsafe {
        let old: *mut u8 = rd(this, 0x1c);
        if !old.is_null() {
            vdelete(old);
        }
        let m = orig::cdecl1(0x0043_31a5, 0xf4) as *mut u8;
        let s = if m.is_null() {
            m
        } else {
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, *const u8, u32, u32) -> *mut u8 = transmute(0x0041_7ad0usize);
            f(m, 100, 100, 0, bank, 7, rd(bank, 0x10))
        };
        wr(this, 0x1c, s as u32);
        wr(s, 0xd4, 10u32);
        let s: *mut u8 = rd(this, 0x1c);
        wr(s, 0xd8, 0u32);
        let g: *const u8 = rd(this, 0x24);
        let d: *const u8 = rd(g, 0x80);
        orig::thiscall2(0x0041_7c60, rd(this, 0x1c), surf, rd(d, 0x2f0));
        let k1 = *(0x0044_17f0usize as *const f64);
        let k2 = *(0x0044_17f8usize as *const f64);
        let place = |p: *const u8| {
            let y = ftol(k1 - rd::<f64>(p, 0x18) * k1 * k2);
            let x = ftol(rd::<f64>(p, 0x10) * k1 * k2);
            move_sprite_to(rd(this, 0x1c), x, y);
        };
        let mut p = orig::thiscall0(0x0040_b930, this) as *const u8;
        while !p.is_null() {
            place(p);
            let img = match rd::<u32>(p, 0x28) {
                0 => Some(0x24),
                1 => Some(0x25),
                2 => Some(0x26),
                3 => Some(0x27),
                5 => Some(0x1d),
                6 => Some(0x1e),
                7 => Some(0x1f),
                _ => None,
            };
            if let Some(i) = img {
                orig::thiscall1(0x0041_8200, rd(this, 0x1c), i);
                let s: *mut u8 = rd(this, 0x1c);
                let draw: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(s, 0x84));
                draw(s);
            }
            p = orig::thiscall0(0x0040_b950, this) as *const u8;
        }
        let mut p = orig::thiscall0(0x0040_b970, this) as *mut u8;
        while !p.is_null() {
            place(p);
            if rd::<u32>(p, 0x28) == 0x14 {
                let k = match crt_rand() % 10 {
                    0 => 0x15u32,
                    1 => 0x16,
                    2 => 0x17,
                    3 => 0x18,
                    _ => 0x19,
                };
                wr(p, 0x28, k);
            }
            p = orig::thiscall0(0x0040_b990, this) as *mut u8;
        }
    }
}

// --- batch 70 --------------------------------------------------------------------------

/// Makes one of the trophy room's corner buttons: a picture sprite (image `img`) at
/// (x, 475 - height) or, with `right`, right-aligned to 635, on layer 0x2e4 of the room
/// view, and a 0x7c-byte button (0x41b300, id `id`) over it with sounds 0x8d / 0x8c.
unsafe fn trophy_button(this: *mut u8, img: u32, id: u32, right: bool) -> *mut u8 {
    unsafe {
        let g: *const u8 = rd(this, 0x44);
        let m = orig::cdecl1(0x0043_31a5, 0xf4) as *mut u8;
        let s = if m.is_null() {
            m
        } else {
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32, u32) -> *mut u8 = transmute(0x0041_7ad0usize);
            f(m, 0, 0, 0, rd(g, 0xa8), img, rd(g, 0x124))
        };
        let fr: *const i32 = rd(s, 0x74);
        let h = if fr.is_null() { 0 } else { *fr.add(4) - *fr.add(2) };
        if right {
            let w = if fr.is_null() { 0 } else { *fr.add(3) - *fr.add(1) };
            move_sprite_to(s, 0x27b - w, 0x1db - h);
        } else {
            move_sprite_to(s, 5, 0x1db - h);
        }
        let g: *const u8 = rd(this, 0x44);
        let d: *const u8 = rd(g, 0x80);
        orig::thiscall2(0x0041_7c60, s, rd(d, 0x2e4), rd(g, 0x118));
        let m = orig::cdecl1(0x0043_31a5, 0x7c) as *mut u8;
        let b = if m.is_null() {
            m
        } else {
            let g: *const u8 = rd(this, 0x44);
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut u8, *mut u8, u32, u32, u32) -> *mut u8 = transmute(0x0041_b300usize);
            f(m, rd(g, 0x80), 0xe, s, this, id, rd(g, 0x128), 0)
        };
        b
    }
}

/// 0x00414310 (thiscall, ret 8): opens the trophy room window for owner `parent`
/// (field_40) and game `g` (field_44): a full-screen WS_POPUP "Trophy Room" window with
/// cursor 0x68, then the two buttons: "clear" (image 0xa, id 10) at the bottom left in
/// field_50 and "exit" (image 0, id 0) at the bottom right in field_4c. 0 when the window
/// cannot be made. (The function list ends it early at 0x414544; it runs to 0x4145f0.)
pub unsafe extern "thiscall" fn open_trophy_room(this: *mut u8, parent: u32, g: u32) -> u32 {
    unsafe {
        wr(this, 0x44, g);
        wr(this, 0x40, parent);
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        wr(this, 0x48, rd::<u32>(state(), 4));
        let load: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3a44));
        let cur = load(rd(state(), 8), 0x68);
        let metric: unsafe extern "system" fn(i32) -> i32 = transmute(orig::import(0x0045_3a00));
        let cy = metric(1);
        let cx = metric(0);
        let rc: [i32; 4] = [0, 0, cx, cy];
        let reg: unsafe extern "system" fn(u32, u32, u32, u32) -> u32 = transmute(0x0043_435eusize);
        let cls = reg(3, cur, 0, 0);
        let create: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, *const i32, u32, u32, u32) -> u32 = transmute(0x0041_bda0usize);
        if create(this, 0, cls, 0x0044_b354, 0x8000_0000, rc.as_ptr(), parent, 0, 0) == 0 {
            return 0;
        }
        let b = trophy_button(this, 0xa, 0xa, false);
        wr(this, 0x50, b as u32);
        orig::thiscall2(0x0041_b4e0, b, 8, 0x8d);
        orig::thiscall2(0x0041_b4e0, rd(this, 0x50), 4, 0x8c);
        let b: *mut u8 = rd(this, 0x50);
        wr(b, 0x58, 0u32);
        let b = trophy_button(this, 0, 0, true);
        wr(this, 0x4c, b as u32);
        orig::thiscall2(0x0041_b4e0, b, 8, 0x8d);
        orig::thiscall2(0x0041_b4e0, rd(this, 0x4c), 4, 0x8c);
        let b: *mut u8 = rd(this, 0x4c);
        wr(b, 0x58, 0u32);
    }
    1
}

/// 0x00405540 (thiscall): picks the deer's animation (0x404de0) from its mode (field_74:
/// 0 standing, 1 walking, 2 alert, 3 running, 4 down) and the side it shows (field_7c,
/// 0..7), looping or not; walking flips a coin between animations 1 and 4. Running
/// with an unknown side uses animation 2.
pub unsafe extern "thiscall" fn pick_deer_anim(this: *mut u8) {
    unsafe {
        let side: u32 = rd(this, 0x7c);
        let pick: Option<(u32, u32)> = match rd::<u32>(this, 0x74) {
            0 => {
                wr(this, 0x6c, 0u32);
                match side {
                    0 => Some((5, 0)),
                    1 => Some((0xa, 0)),
                    2 => Some((9, 0)),
                    3 => Some((0xa, 1)),
                    4 => Some((5, 1)),
                    5 => Some((8, 1)),
                    6 => Some((7, 0)),
                    7 => Some((8, 0)),
                    _ => None,
                }
            }
            1 => {
                let r = crt_rand() & 1;
                let a = if r != 0 { 1 } else { 4 };
                match side {
                    0 | 1 | 6 | 7 => Some((a, 0)),
                    2..=5 => Some((a, 1)),
                    _ => None,
                }
            }
            2 => match side {
                0 => Some((6, 0)),
                1 => Some((0xa, 0)),
                2 => Some((9, 0)),
                3 => Some((0xa, 1)),
                4 => Some((6, 1)),
                5 => Some((8, 1)),
                6 => Some((7, 0)),
                7 => Some((8, 0)),
                _ => None,
            },
            3 => match side {
                0 | 1 | 7 => Some((3, 0)),
                3..=5 => Some((3, 1)),
                6 => Some((2, if rd::<u32>(this, 0x80) == 5 { 1 } else { 0 })),
                _ => Some((2, 0)),
            },
            4 => match side {
                0 | 1 | 6 | 7 => Some((0, 0)),
                2..=5 => Some((0, 1)),
                _ => None,
            },
            _ => None,
        };
        if let Some((anim, looped)) = pick {
            set_deer_anim(this, anim, looped);
        }
    }
}

/// 0x0040c3b0 (thiscall, ret 4): the hunt's per-frame update of the hunter: frame time
/// (timeGetTime; +0xc8 now, +0xcc before, +0xd0 the step); once a second a 1-in-1000
/// chance turns the wind (+0xb8, 8 directions) one step either way; the wind vector
/// (+0xa8/+0xb0) follows it; the hunter's base speed (+0xc0) is 10, 1 when any animal is
/// near (0x40b9b0 / 0x40b9d0, +0xd8 set), or 125 when `run` and not 0x40b170; then the
/// hunter moves (0x40adb0) and every animal in the list at +0x2c steps (0x403890).
pub unsafe extern "thiscall" fn hunt_frame(this: *mut u8, run: u32) {
    unsafe {
        if run == 0 {
            STEPPED.store(true, core::sync::atomic::Ordering::Relaxed);
            STEPS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
            let hook = SIDES_HOOK.load(core::sync::atomic::Ordering::Relaxed);
            if hook != 0 && SIDES_STALE.load(core::sync::atomic::Ordering::Relaxed) {
                let f: fn() = transmute(hook);
                f();
            }
        }
        wr(this, 0xcc, rd::<u32>(this, 0xc8));
        let mut wind: i32 = rd(this, 0xb8);
        let time: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3ab0));
        let now = time();
        wr(this, 0xc8, now);
        wr(this, 0xd0, now.wrapping_sub(rd(this, 0xcc)));
        if now.wrapping_sub(rd(this, 0xbc)) >= 1000 {
            if crt_rand() % 1000 == 1 {
                if crt_rand() % 2 == 1 {
                    wind += 1;
                    if wind > 7 {
                        wind = 0;
                    }
                } else {
                    wind -= 1;
                    if wind < 0 {
                        wind = 7;
                    }
                }
                wr(this, 0xb8, wind);
            }
            wr(this, 0xbc, rd::<u32>(this, 0xc8));
        }
        let v = match rd::<u32>(this, 0xb8) {
            0 => Some((1.0f64, 0.0f64)),
            1 => Some((1.0, 1.0)),
            2 => Some((0.0, 1.0)),
            3 => Some((-1.0, 1.0)),
            4 => Some((-1.0, 0.0)),
            5 => Some((-1.0, -1.0)),
            6 => Some((0.0, -1.0)),
            7 => Some((1.0, -1.0)),
            8 => Some((0.0, 0.0)),
            _ => None,
        };
        if let Some((x, y)) = v {
            wr(this, 0xa8, x);
            wr(this, 0xb0, y);
        }
        wr(this, 0xc0, 10.0f64);
        wr(this, 0xd8, 0u32);
        let mut p = orig::thiscall0(0x0040_b9b0, this) as *const u8;
        while !p.is_null() {
            if rd::<u32>(p, 0x90) != 0 {
                wr(this, 0xc0, 1.0f64);
                wr(this, 0xd8, 1u32);
            }
            p = orig::thiscall0(0x0040_b9d0, this) as *const u8;
        }
        if run != 0 && orig::thiscall0(0x0040_b170, rd(this, 0x9c)) == 0 {
            wr(this, 0xc0, 125.0f64);
        }
        orig::thiscall1(0x0040_adb0, rd(this, 0x9c), run);
        let mut node: *const u8 = rd(this, 0x30);
        while !node.is_null() {
            let a: *mut u8 = rd(node, 8);
            node = rd(node, 0);
            orig::thiscall0(0x0040_3890, a);
        }
        // Not in the original: a test hook of the mod (the deer animation check).
        let hook = FRAME_HOOK.load(core::sync::atomic::Ordering::Relaxed);
        if hook != 0 {
            let f: unsafe fn(*mut u8) = transmute(hook);
            f(this);
        }
    }
}

/// The game object (the map's field_40, the hunt view's field_48: hunter at +8, the
/// cheat flags), once the map or a hunt has run; for the mod's settings menu.
pub static GAME: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

/// When set, called with the hunt object at the end of every hunt frame (0x40c3b0); the
/// mod uses it for tests such as the deer animation check (DH_CHECK_DEER=1).
pub static FRAME_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

/// Not in the original: set for tests, so the game does not pause and minimize when
/// another window takes the focus.
pub static NO_PAUSE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Not in the original: the mod gives deer different coats. `fn(what, deer, sprite)`:
/// COAT_SPAWN a deer was made for a hunt, COAT_SPRITE it got a new sprite, COAT_DRAW this
/// sprite is about to be drawn (null: it is done). For the trophy room: COAT_BAGGED asks
/// for the name of a taken deer's coat (`sprite` is a zeroed `[u8; 32]` to put it in, left
/// empty for the usual one), COAT_MOUNT says that `sprite` is the mount of a deer whose
/// coat has the name at `deer` (a C string, empty for the usual one). See dh-ddraw's
/// coats.rs.
pub static COAT_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
pub const COAT_SPAWN: u32 = 0;
pub const COAT_SPRITE: u32 = 1;
pub const COAT_DRAW: u32 = 2;
pub const COAT_BAGGED: u32 = 3;
pub const COAT_MOUNT: u32 = 4;
/// `sprite` is a `*mut u32` with the points the deer is about to be saved with.
pub const COAT_POINTS: u32 = 5;
/// Where the coats of the deer in the trophy table are kept in the app profile: section
/// Coats, one entry a trophy, named after its Time (so it stays with the trophy when the
/// ranks shift, and trophies from before the coats have none).
const COATS: &core::ffi::CStr = c"Coats";
fn coat_entry(time: u32) -> [u8; 9] {
    let mut e = [0u8; 9];
    for (k, d) in e[..8].iter_mut().enumerate() {
        *d = b"0123456789abcdef"[(time >> (28 - 4 * k) & 15) as usize];
    }
    e
}
unsafe fn coat_hook(what: u32, deer: *mut u8, sprite: *mut u8) {
    let hook = COAT_HOOK.load(core::sync::atomic::Ordering::Relaxed);
    if hook != 0 {
        let f: unsafe fn(u32, *mut u8, *mut u8) = unsafe { transmute(hook) };
        unsafe { f(what, deer, sprite) };
    }
}

/// Not in the original: the mod draws the deer with pictures of its own (dh-ddraw's
/// looks.rs). `fn(deer, out: *mut [i32; 4]) -> bool`, called each time a deer is placed on
/// screen: the size of the picture, how far it goes below the feet, and mirrored or not.
pub static LOOK_PLACE_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
/// `fn(deer, x, y) -> i32`: whether a hit there kills (1) or wounds (0); -1: the original's
/// fixed boxes decide.
pub static LOOK_KILL_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

/// Gives every frame of the deer's sprite the size of the mod's own picture (the frame
/// records belong to this sprite alone), and its mirroring. Returns how far the picture goes
/// below the deer's feet; 0, and nothing is changed, without such pictures.
unsafe fn look_canvas(deer: *mut u8) -> i32 {
    let hook = LOOK_PLACE_HOOK.load(core::sync::atomic::Ordering::Relaxed);
    if hook == 0 {
        return 0;
    }
    unsafe {
        let f: unsafe fn(*mut u8, *mut i32) -> bool = transmute(hook);
        let mut c = [0i32; 4];
        if !f(deer, c.as_mut_ptr()) {
            return 0;
        }
        let s: *mut u8 = rd(deer, 0x5c);
        let want = [0, 0, c[0], c[1]];
        let mut node: *const u8 = rd(s, 0x5c);
        let first: *const u8 = if node.is_null() { node } else { rd(node, 8) };
        if !first.is_null() && rd::<[i32; 4]>(first, 4) != want {
            // Where it was drawn with the size it had.
            let mut old = [0i32; 4];
            let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(s, 0x30));
            get(s, old.as_mut_ptr());
            let scr: *mut u8 = rd(s, 0x8c);
            if !scr.is_null() {
                mark_dirty(scr, old.as_mut_ptr(), 0);
            }
            while !node.is_null() {
                let r: *mut u8 = rd(node, 8);
                if !r.is_null() {
                    wr(r, 4, want);
                }
                node = rd(node, 0);
            }
        }
        wr(s, 0x7c, c[3] as u32);
        c[2]
    }
}

/// When set, called in every deer's step (0x403890) after its mood and senses and before
/// it decides (0x403dd0), so a test can steer the deer (the deer debug menu).
pub static DEER_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

/// When set, render_scope (0x416210) asks it for the art pack's lens circles of the scope
/// frame: (frame atlas surface, frame rectangle in the atlas, out rect); true and the
/// circles' bounding box in sprite pixels when the pack sets any.
pub static SCOPE_LENS_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
/// When set, render_scope tells it which piece of the panorama it is about to copy into
/// the scratch surface's corner (true), and that the copy is done (false):
/// `unsafe fn(surface, piece: *const i32 (l, t, r, b in the panorama), bool)`. With a null
/// piece: the pieces are used, and sprites are composed in the scratch surface next.
pub static SCOPE_PIECE_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

/// When set, called by the shot traces with the trace object and an event: 0 the trace
/// starts, 1 it ends with no hit, 2 it hits; the mod logs it to show where shots land.
pub static SHOT_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

unsafe fn shot_event(this: *mut u8, ev: u32) {
    let hook = SHOT_HOOK.load(core::sync::atomic::Ordering::Relaxed);
    if hook != 0 {
        unsafe { transmute::<usize, unsafe fn(*mut u8, u32)>(hook)(this, ev) }
    }
}

// --- batch 71 --------------------------------------------------------------------------

/// Puts the map's hunter marker (field_4c) at the hunter's (game +0x08) map position and
/// redraws the map and its markers.
unsafe fn map_show_hunter(this: *mut u8) {
    unsafe {
        let o: *const u8 = rd(this, 0x40);
        let h: *const u8 = rd(o, 8);
        let k = *(0x0044_1c28usize as *const f64);
        let y = ftol(rd::<f64>(h, 0x18) * k);
        let x = ftol(rd::<f64>(h, 0x10) * k);
        move_sprite_to(rd(this, 0x4c), x, 300 - y);
        let o: *const u8 = rd(this, 0x40);
        draw_view(rd(o, 0x118));
        let o: *const u8 = rd(this, 0x40);
        draw_map_markers(rd(o, 4));
    }
}

/// 0x0040fcb0 (thiscall, ret 8): walks the hunter to the map point (x, y) released after a
/// drag (unless one is under way, field_6c): sets the hunter's target (0x40b120, map
/// pixels * the double at 0x441c30, y up from 300), then until he arrives (0x40b170)
/// each frame redraws the map, the drag line (field_78/7c to field_70/74) and his
/// marker, flips and steps the hunt (0x40c3b0(1)); finally shows the map once more
/// without the line (0x40f9d0), restores the cursor and frees it.
pub unsafe extern "thiscall" fn walk_to_map_point(this: *mut u8, x: i32, y: i32) {
    unsafe {
        if rd::<u32>(this, 0x6c) != 0 {
            return;
        }
        let mut org = [0i32; 4];
        let o: *const u8 = rd(this, 0x40);
        orig::thiscall1(0x0041_99f0, rd(o, 0x118), org.as_mut_ptr() as u32);
        let x = x - org[0];
        let y = y - org[1];
        let k = *(0x0044_1c30usize as *const f64);
        let yd = (300 - y) as f64 * k;
        let xd = x as f64 * k;
        let o: *const u8 = rd(this, 0x40);
        let target: unsafe extern "thiscall" fn(*mut u8, f64, f64) -> u32 = transmute(0x0040_b120usize);
        target(rd(o, 8), xd, yd);
        wr(this, 0x6c, 1u32);
        // Fix (not in the original): the hunt's frame clock (+0xc8, read by 0x40c3b0)
        // last ticked when the previous walk ended, so the first step of this walk was
        // as long as the time spent on the map since then and the marker leapt part of
        // the way at once. Restart the clock so the walk starts where the hunter is.
        {
            let o: *const u8 = rd(this, 0x40);
            let time: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3ab0));
            wr(rd::<*mut u8>(o, 4), 0xc8, time());
        }
        let back = || {
            let o: *const u8 = rd(this, 0x40);
            let d: *const u8 = rd(o, 0x80);
            rd::<*mut u8>(d, 0x2e8)
        };
        let flip = || {
            let o: *const u8 = rd(this, 0x40);
            let d: *const u8 = rd(o, 0x80);
            orig::thiscall0(0x0041_c5b0, rd(d, 0x2e4));
        };
        let draw_marker = || {
            let m: *mut u8 = rd(this, 0x4c);
            let f84: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(m, 0x84));
            f84(m);
        };
        let arrived = || {
            let o: *const u8 = rd(this, 0x40);
            orig::thiscall0(0x0040_b170, rd(o, 8)) != 0
        };
        while !arrived() {
            map_show_hunter(this);
            let mut hdc: u32 = 0;
            let mut hr;
            loop {
                hr = orig::thiscall1(0x0041_c6a0, back(), &mut hdc as *mut u32 as u32);
                if hr != 0x8876_021c {
                    break;
                }
            }
            if hr == 0 {
                let from: unsafe extern "system" fn(u32) -> *mut u8 = transmute(0x0043_7a13usize);
                let dc = from(hdc);
                let rop: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(dc, 0x2c));
                rop(dc, 4);
                let mut pt = [0i32; 2];
                orig::thiscall3(0x0043_7eb6, dc, pt.as_mut_ptr() as u32, rd(this, 0x78), rd(this, 0x7c));
                orig::thiscall2(0x0043_7f02, dc, rd(this, 0x70), rd(this, 0x74));
                orig::thiscall1(0x0041_c6c0, back(), hdc);
            }
            draw_marker();
            flip();
            let o: *const u8 = rd(this, 0x40);
            orig::thiscall1(0x0040_c3b0, rd(o, 4), 1);
        }
        map_show_hunter(this);
        draw_marker();
        orig::thiscall0(0x0040_f9d0, this);
        flip();
        let show: unsafe extern "system" fn(i32) -> i32 = transmute(orig::import(0x0045_39f4));
        if show(1) < 0 {
            while show(1) < 0 {}
        }
        let clip: unsafe extern "system" fn(*const i32) -> i32 = transmute(orig::import(0x0045_39f8));
        clip(core::ptr::null());
        wr(this, 0x6c, 0u32);
        wr(this, 0x68, 0u32);
    }
}

/// 0x00417c80 (thiscall, ret 12): draws this sprite (when it has an image, field_84) to
/// its view's back buffer (`to_view`: field_8c, marking the rect dirty) or its own target
/// (field_88), clipped to `clip` when given (nothing when the clipped rect is empty), with
/// the frame's source rect trimmed to match and mirrored for flipped sprites (field_7c /
/// field_80); the source rect is kept at +0x94 and the frame drawn by 0x418330.
pub unsafe extern "thiscall" fn draw_sprite_clipped(this: *mut u8, clip: *const i32, _a2: u32, to_view: u32) -> u32 {
    unsafe {
        coat_hook(COAT_DRAW, core::ptr::null_mut(), this);
        let r = draw_sprite_clipped_(this, clip, _a2, to_view);
        coat_hook(COAT_DRAW, core::ptr::null_mut(), core::ptr::null_mut());
        r
    }
}
unsafe fn draw_sprite_clipped_(this: *mut u8, clip: *const i32, _a2: u32, to_view: u32) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x84) == 0 {
            return 0;
        }
        if to_view == 0 {
            if rd::<u32>(this, 0x88) == 0 {
                return 0;
            }
        } else if rd::<u32>(this, 0x8c) == 0 {
            return 0;
        }
        let copy: unsafe extern "system" fn(*mut i32, *const i32) -> i32 = transmute(orig::import(0x0045_39ec));
        let mut scr = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(this, 0x30));
        get(this, scr.as_mut_ptr());
        let fr: *const i32 = (rd::<*const u8>(this, 0x74)).add(4) as *const i32;
        let mut tmp = [*fr, *fr.add(1), *fr.add(2), *fr.add(3)];
        let mut src = [0i32; 4];
        copy(src.as_mut_ptr(), tmp.as_ptr());
        if to_view != 0 {
            mark_dirty(rd(this, 0x8c), scr.as_mut_ptr(), 0);
        }
        if !clip.is_null() {
            let meet: unsafe extern "system" fn(*mut i32, *const i32, *const i32) -> i32 = transmute(orig::import(0x0045_3a70));
            meet(tmp.as_mut_ptr(), scr.as_ptr(), clip);
            let cut = tmp;
            let empty: unsafe extern "system" fn(*const i32) -> i32 = transmute(orig::import(0x0045_39e8));
            if empty(cut.as_ptr()) != 0 {
                return 0;
            }
            let equal: unsafe extern "system" fn(*const i32, *const i32) -> i32 = transmute(orig::import(0x0045_39e4));
            if equal(cut.as_ptr(), scr.as_ptr()) == 0 {
                src[0] += cut[0] - scr[0];
                src[2] += cut[2] - scr[2];
                src[1] += cut[1] - scr[1];
                src[3] += cut[3] - scr[3];
                copy(scr.as_mut_ptr(), cut.as_ptr());
            }
        }
        let saved: u32 = rd(this, 0x88);
        if to_view != 0 {
            let v: *const u8 = rd(this, 0x8c);
            wr(this, 0x88, rd::<u32>(v, 8));
            orig::thiscall0(0x0041_a380, rd(this, 0x8c));
        }
        let fr: *const i32 = (rd::<*const u8>(this, 0x74)).add(4) as *const i32;
        let (fl, ft, fr_, fb) = (*fr, *fr.add(1), *fr.add(2), *fr.add(3));
        let keep = this.add(0x94) as *mut i32;
        for i in 0..4 {
            *keep.add(i) = src[i];
        }
        let offset: unsafe extern "system" fn(*mut i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a18));
        if rd::<u32>(this, 0x7c) != 0 {
            offset(keep, fr_ + fl - src[2] - src[0], 0);
        }
        if rd::<u32>(this, 0x80) != 0 {
            offset(keep, 0, fb + ft - src[3] - src[1]);
        }
        orig::thiscall3(0x0041_8330, this, 0, scr[0] as u32, scr[1] as u32);
        if to_view != 0 {
            wr(this, 0x88, saved);
            orig::thiscall0(0x0041_a3a0, rd(this, 0x8c));
        }
    }
    1
}

/// 0x00408d50 (thiscall): loads the current hunting area's art (field_20: 0x8b map4,
/// 0x8d map2, 0xaa map1, 0xab map3; the map and camera get the area number through
/// 0x40b810 / 0x411340) when it changed (field_24) or is missing: image bank 0x97 of the
/// area's DLL into a new bank (field_120, its +0x30 set) and the surface built from it
/// (field_a4, 0x41bf70). 0 when the DLL or the bank fails to load.
pub unsafe extern "thiscall" fn load_area_art(this: *mut u8) -> u32 {
    unsafe {
        let changed = || rd::<u32>(this, 0x20) != rd::<u32>(this, 0x24);
        if changed() || rd::<u32>(this, 0x120) == 0 {
            let old: *mut u8 = rd(this, 0x120);
            if !old.is_null() {
                vdelete(old);
            }
            let m = orig::cdecl1(0x0043_31a5, 0x54) as *mut u8;
            let b = if m.is_null() { 0 } else { orig::thiscall0(0x0041_e160, m) };
            wr(this, 0x120, b);
        }
        let mut name = [0u8; 0x14];
        let (dll, n, map): (&[u8], u32, bool) = match rd::<u32>(this, 0x20) {
            0x8b => (b"map4.dll\0", 4, false),
            0x8d => (b"map2.dll\0", 2, true),
            0xaa => (b"map1.dll\0", 1, true),
            0xab => (b"map3.dll\0", 3, true),
            _ => (b"", 0, false),
        };
        if !dll.is_empty() {
            name[..dll.len()].copy_from_slice(dll);
            if map {
                orig::thiscall1(0x0040_b810, rd(this, 4), n);
            }
            orig::thiscall1(0x0041_1340, rd(this, 0xc), n);
        }
        if changed() || rd::<u32>(this, 0xa4) == 0 {
            let load: unsafe extern "system" fn(*const u8) -> u32 = transmute(orig::import(0x0045_386c));
            let h = load(name.as_ptr());
            if h == 0 {
                return 0;
            }
            if load_image_bank(rd(this, 0x120), 0x97, h) == 0 {
                let p: *mut u8 = rd(this, 0x120);
                if !p.is_null() {
                    vdelete(p);
                }
                wr(this, 0x120, 0u32);
                return 0;
            }
            let free: unsafe extern "system" fn(u32) -> i32 = transmute(orig::import(0x0045_3868));
            free(h);
            let b: *mut u8 = rd(this, 0x120);
            wr(b, 0x30, 1u32);
            let old: *mut u8 = rd(this, 0xa4);
            if !old.is_null() {
                vdelete(old);
            }
            let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
            let s = if m.is_null() { 0 } else { orig::thiscall2(0x0041_bf70, m, rd(this, 0x80), rd(this, 0x120)) };
            wr(this, 0xa4, s);
        }
    }
    1
}

// --- batch 72 --------------------------------------------------------------------------

/// 0x004057e0 (thiscall, ret 12): whether a shot at screen (x, y) on sprite `spr` hits
/// this deer (its sprite, field_5c, and not already down): the point, in image pixels
/// (scale +0xf8, mirrored for flipped sprites), is tested against the vital box for its
/// pose (mode field_74, side field_7c, walk anim field_84). A hit wants it down
/// (field_78 = 4) and tells the hunt (0x407e30(3, 100), with this deer at +0x14); a miss
/// tells the hunt (0x407e30(2, 100)) and sends the deer fleeing (field_78 = 3).
pub unsafe extern "thiscall" fn deer_shot_hit(this: *mut u8, spr: *mut u8, x: i32, y: i32) -> u32 {
    unsafe {
        let s: *mut u8 = rd(this, 0x5c);
        if spr != s || s.is_null() || rd::<u32>(this, 0x74) == 4 {
            return 0;
        }
        let mut rc = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(s, 0x30));
        get(s, rc.as_mut_ptr());
        let s: *const u8 = rd(this, 0x5c);
        let k: f64 = rd(s, 0xf8);
        let half = *(0x0044_1458usize as *const f64);
        let lx = ftol((x - rc[0]) as f64 / k - half);
        let ly = ftol((y - rc[1]) as f64 / k - half);
        let px = if rd::<u32>(s, 0x7c) != 0 { ftol((rc[2] - rc[0]) as f64 / k - half) - lx } else { lx };
        let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        set(rc.as_mut_ptr(), 0, 0, 0, 0);
        let side: u32 = rd(this, 0x7c);
        let b: Option<(i32, i32, i32, i32)> = match rd::<u32>(this, 0x74) {
            0 => Some((0x5f, 0x3d, 0xb5, 0x76)),
            1 => match rd::<u32>(this, 0x84) {
                1 => Some((0x63, 0x3b, 0xba, 0x82)),
                4 => Some((0x5c, 0x38, 0xb6, 0x80)),
                _ => None,
            },
            2 => match side {
                0 | 4 => Some((0x70, 0x33, 0xc9, 0x6e)),
                1 | 3 => Some((0x61, 0x50, 0xb9, 0x7e)),
                2 => Some((0x0e, 0x26, 0x3d, 0x62)),
                5 | 7 => Some((0x78, 0x39, 0xbb, 0x70)),
                6 => Some((0x25, 0x22, 0x5a, 0x5a)),
                _ => None,
            },
            3 => {
                if side == 6 {
                    Some((0x10, 0x2e, 0x55, 0x63))
                } else {
                    Some((0x53, 0x15, 0x8b, 0x52))
                }
            }
            _ => None,
        };
        if let Some((l, t, r, bt)) = b {
            set(rc.as_mut_ptr(), l, t, r, bt);
        }
        let inside: unsafe extern "system" fn(*const i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a40));
        let hunt = || *(0x0044_f6ecusize as *const *mut u8);
        let hook = LOOK_KILL_HOOK.load(core::sync::atomic::Ordering::Relaxed);
        let own = if hook == 0 { -1 } else { transmute::<usize, unsafe fn(*mut u8, i32, i32) -> i32>(hook)(this, px, ly) };
        if own > 0 || (own < 0 && inside(rc.as_ptr(), px, ly) != 0) {
            wr(this, 0x78, 4u32);
            wr(this, 0x88, rd::<u32>(this, 0xe8));
            wr(hunt(), 0x14, this as u32);
            orig::thiscall2(0x0040_7e30, hunt(), 3, 0x64);
            return 1;
        }
        orig::thiscall2(0x0040_7e30, hunt(), 2, 0x64);
        pick_flee_spot(this);
        wr(this, 0x78, 3u32);
        wr(this, 0x88, rd::<u32>(this, 0xe8));
    }
    0
}

/// 0x00403dd0 (thiscall): the deer's decision step (after 0x404f70, and only once its
/// next-decision time field_88 has come, field_e8 being now): moves its mode (field_74:
/// 0 standing, 1 walking, 2 alert, 3 running, 4 down) toward the one it wants
/// (field_78), turning first (0x4041a0) until it faces the wanted side (field_80 =
/// field_7c), setting its speed (field_e0: 0, 10 or 50) and the next decision time.
pub unsafe extern "thiscall" fn deer_decide(this: *mut u8) {
    unsafe {
        orig::thiscall0(0x0040_4f70, this);
        let now: u32 = rd(this, 0xe8);
        if rd::<u32>(this, 0x88) > now {
            return;
        }
        let facing = || rd::<u32>(this, 0x80) == rd::<u32>(this, 0x7c);
        let speed = |v: f64| wr(this, 0xe0, v);
        let turn = || {
            orig::thiscall0(0x0040_41a0, this);
        };
        let wait = |ms: u32| wr(this, 0x88, rd::<u32>(this, 0xe8).wrapping_add(ms));
        let mode = |m: u32| wr(this, 0x74, m);
        let turn_wait = |ms: u32| {
            turn();
            wait(ms);
        };
        let go_down = || {
            wr(this, 0x88, now.wrapping_add(5000));
            speed(0.0);
            mode(4);
        };
        let wanted: u32 = rd(this, 0x78);
        match rd::<u32>(this, 0x74) {
            0 => match wanted {
                0 => {
                    speed(0.0);
                    if !facing() {
                        turn_wait(300);
                    }
                }
                1 => {
                    let side: u32 = rd(this, 0x7c);
                    match side {
                        0 | 1 | 6 | 7 => wr(this, 0x80, 0u32),
                        2..=5 => wr(this, 0x80, 4u32),
                        _ => {}
                    }
                    if !facing() {
                        turn_wait(300);
                    } else {
                        speed(0.0);
                        mode(1);
                        wr(this, 0x88, now.wrapping_add(5000));
                    }
                }
                2 => {
                    if !facing() {
                        turn_wait(500);
                    } else {
                        speed(10.0);
                        mode(2);
                    }
                }
                3 => {
                    if !facing() {
                        turn();
                    } else {
                        speed(50.0);
                        mode(3);
                    }
                }
                4 => go_down(),
                _ => {}
            },
            1 => match wanted {
                0 => {
                    speed(0.0);
                    mode(0);
                    wr(this, 0x88, now.wrapping_add(5000));
                }
                1 => {
                    speed(0.0);
                    if !facing() {
                        turn_wait(300);
                    }
                }
                2 => {
                    if !facing() {
                        turn_wait(500);
                    } else {
                        speed(10.0);
                        wr(this, 0x88, now.wrapping_add(100));
                        mode(0);
                    }
                }
                3 => {
                    if facing() {
                        speed(50.0);
                        mode(3);
                    } else {
                        turn();
                    }
                }
                4 => go_down(),
                _ => {}
            },
            2 => match wanted {
                0 => {
                    speed(0.0);
                    if !facing() {
                        turn_wait(300);
                    } else {
                        mode(0);
                        wr(this, 0x88, now.wrapping_add(5000));
                    }
                }
                1 => {
                    speed(0.0);
                    if facing() {
                        mode(0);
                        wr(this, 0x88, now.wrapping_add(100));
                    } else {
                        turn_wait(300);
                    }
                }
                2 => {
                    speed(10.0);
                    if !facing() {
                        turn_wait(500);
                    }
                }
                3 => {
                    if !facing() {
                        turn_wait(100);
                    } else {
                        speed(50.0);
                        mode(3);
                    }
                }
                4 => go_down(),
                _ => {}
            },
            3 => match wanted {
                3 => {
                    speed(50.0);
                    if !facing() {
                        turn();
                    }
                }
                4 => go_down(),
                _ => {
                    speed(10.0);
                    mode(2);
                }
            },
            4 => {
                if wanted == 4 {
                    speed(0.0);
                }
            }
            _ => {}
        }
    }
}

/// Copies `src`'s surface (clipped to the target's size) to the screen surface `dst`
/// with BltFast, restoring a lost source once, falling back to Blt; false after
/// reporting an error.
unsafe fn copy_to_screen(this: *mut u8, dst: *const u8, src: *mut u8) -> bool {
    unsafe {
        let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        let mut srect = [0i32; 4];
        set(srect.as_mut_ptr(), 0, 0, rd(src, 0x14), rd(src, 0x18));
        let mut trc = [0i32; 4];
        set(trc.as_mut_ptr(), 0, 0, rd(dst, 0x14), rd(dst, 0x18));
        let meet: unsafe extern "system" fn(*mut i32, *const i32, *const i32) -> i32 = transmute(orig::import(0x0045_3a70));
        let t = trc;
        meet(trc.as_mut_ptr(), t.as_ptr(), srect.as_ptr());
        let fast = || {
            let dds: *mut u8 = rd(dst, 8);
            let f: unsafe extern "system" fn(*mut u8, u32, u32, u32, *const i32, u32) -> i32 = transmute(vfn(dds, 0x1c));
            f(dds, 0, 0, rd(src, 8), trc.as_ptr(), 0x10)
        };
        let mut hr = fast();
        if hr as u32 == 0x8876_01c2 {
            let r = orig::thiscall0(0x0041_c6e0, src) as i32;
            if r != 0 {
                dd_error(this, r);
                return false;
            }
            hr = fast();
        }
        if hr != 0 {
            let drc = [0i32, 0, trc[2] - trc[0], trc[3] - trc[1]];
            let mut fx = [0u32; 25];
            fx[0] = 0x64;
            let dds: *mut u8 = rd(dst, 8);
            let blt: unsafe extern "system" fn(*mut u8, *const i32, u32, *const i32, u32, *mut u32) -> i32 = transmute(vfn(dds, 0x14));
            let hr = blt(dds, drc.as_ptr(), rd(src, 8), trc.as_ptr(), 0x0100_0000, fx.as_mut_ptr());
            if hr != 0 {
                dd_error(this, hr);
                return false;
            }
        }
        true
    }
}

/// 0x0041d6c0 (thiscall, ret 8): copies surface `src` to the front (`which` bit 0,
/// +0x2e4) and/or back (bit 1, +0x2e8) screen surface. 0 when `src` or `which` is 0 or
/// a copy fails.
pub unsafe extern "thiscall" fn copy_to_screens(this: *mut u8, src: *mut u8, which: u32) -> u32 {
    unsafe {
        if which == 0 || src.is_null() {
            return 0;
        }
        if which & 1 != 0 && !copy_to_screen(this, rd(this, 0x2e4), src) {
            return 0;
        }
        if which & 2 != 0 && !copy_to_screen(this, rd(this, 0x2e8), src) {
            return 0;
        }
    }
    1
}

// --- batch 73 --------------------------------------------------------------------------

/// 0x0041d260 (thiscall, ret 4): redraws the view (field_2f0) inside `clip` (or all of
/// it when null): draws the background, then the sprites of the list at +0x2f8 from the
/// top down (vfn 0x6c(rect, field_2ec, 1)), marking each one's rect dirty and gathering
/// the union of what they cover, flushes (0x41a320), then draws the overlay list at
/// +0x2fc over everything.
pub unsafe extern "thiscall" fn redraw_view_rect(this: *mut u8, clip: *const i32) {
    unsafe {
        VIEW_OWNER.store(this as usize, core::sync::atomic::Ordering::Relaxed);
        SIDES_STALE.store(true, core::sync::atomic::Ordering::Relaxed);
        let view: *mut u8 = rd(this, 0x2f0);
        if view.is_null() || rd::<u32>(this, 0x2f8) == 0 {
            return;
        }
        let copy: unsafe extern "system" fn(*mut i32, *const i32) -> i32 = transmute(orig::import(0x0045_39ec));
        let meet: unsafe extern "system" fn(*mut i32, *const i32, *const i32) -> i32 = transmute(orig::import(0x0045_3a70));
        let mut whole = [0i32; 4];
        orig::thiscall1(0x0041_99f0, view, whole.as_mut_ptr() as u32);
        let mut area = [0i32; 4];
        if clip.is_null() {
            draw_view(rd(this, 0x2f0));
            copy(area.as_mut_ptr(), whole.as_ptr());
        } else {
            let mut want = [0i32; 4];
            copy(want.as_mut_ptr(), clip);
            let mut cut = [0i32; 4];
            meet(cut.as_mut_ptr(), want.as_ptr(), whole.as_ptr());
            let empty: unsafe extern "system" fn(*const i32) -> i32 = transmute(orig::import(0x0045_39e8));
            if empty(cut.as_ptr()) != 0 {
                return;
            }
            mark_dirty(rd(this, 0x2f0), want.as_mut_ptr(), 1);
            orig::thiscall1(0x0041_9da0, rd(this, 0x2f0), want.as_mut_ptr() as u32);
            orig::thiscall1(0x0041_a2c0, rd(this, 0x2f0), cut.as_mut_ptr() as u32);
            copy(area.as_mut_ptr(), cut.as_ptr());
        }
        draw_scene_sprites(this, area);
        orig::thiscall0(0x0041_a320, rd(this, 0x2f0));
        let over: *const u8 = rd(this, 0x2fc);
        if !over.is_null() {
            let mut node: *const u8 = rd(over, 8);
            while !node.is_null() {
                let s: *mut u8 = rd(node, 8);
                node = rd(node, 4);
                let f: unsafe extern "thiscall" fn(*mut u8, *mut i32, u32, u32) -> u32 = transmute(vfn(s, 0x6c));
                f(s, area.as_mut_ptr(), rd(this, 0x2ec), 1);
            }
        }
    }
}

/// The sprites part of 0x0041d260: draws the list at +0x2f8 inside `area`, from the top
/// down: the ones that move (+0xd4 above 1), and what stands before them where they are.
unsafe fn draw_scene_sprites(this: *mut u8, mut area: [i32; 4]) {
    unsafe {
        let meet: unsafe extern "system" fn(*mut i32, *const i32, *const i32) -> i32 = transmute(orig::import(0x0045_3a70));
        let draw = |s: *mut u8, rc: *mut i32| -> u32 {
            let f: unsafe extern "thiscall" fn(*mut u8, *mut i32, u32, u32) -> u32 = transmute(vfn(s, 0x6c));
            f(s, rc, rd(this, 0x2ec), 1)
        };
        let mut covered = [0i32; 4];
        let mut box_ = [0i32; 4];
        let list: *const u8 = rd(this, 0x2f8);
        let mut node: *const u8 = rd(list, 8);
        let mut s: *mut u8 = core::ptr::null_mut();
        let mut hit = 0;
        while !node.is_null() && hit == 0 {
            s = rd(node, 8);
            node = rd(node, 4);
            if rd::<i32>(s, 0xd4) > 1 {
                hit = draw(s, area.as_mut_ptr());
            }
        }
        if !node.is_null() {
            if !s.is_null() {
                let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(s, 0x30));
                get(s, box_.as_mut_ptr());
                mark_dirty(rd(this, 0x2f0), box_.as_mut_ptr(), 0);
                meet(covered.as_mut_ptr(), box_.as_ptr(), area.as_ptr());
            }
            let union: unsafe extern "system" fn(*mut i32, *const i32, *const i32) -> i32 = transmute(orig::import(0x0045_39dc));
            while !node.is_null() {
                let s: *mut u8 = rd(node, 8);
                node = rd(node, 4);
                if rd::<i32>(s, 0xd4) > 1 {
                    draw(s, area.as_mut_ptr());
                    let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(s, 0x30));
                    get(s, box_.as_mut_ptr());
                    mark_dirty(rd(this, 0x2f0), box_.as_mut_ptr(), 0);
                    let mut part = [0i32; 4];
                    meet(part.as_mut_ptr(), box_.as_ptr(), area.as_ptr());
                    let c = covered;
                    union(covered.as_mut_ptr(), c.as_ptr(), part.as_ptr());
                } else {
                    draw(s, covered.as_mut_ptr());
                }
            }
        }
    }
}

/// The drawing object that last redrew its view (the `this` of 0x41d260), and whether it
/// did since the mod last drew what is beside the view.
static VIEW_OWNER: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
pub static SIDES_STALE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// For the mod's widescreen hunts, called at the start of a step whose picture beside the
/// view is out of date (something moved only there, so the game showed no new picture).
pub static SIDES_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

/// The game's state: the app's field_18 (8 is a hunt, 10 the target range).
pub fn app_state() -> u32 {
    unsafe {
        let app = *(0x0044_f6ecusize as *const *const u8);
        if app.is_null() { 0 } else { rd(app, 0x18) }
    }
}

/// The game's state, the size of the picture behind the view,
/// whether it goes round sideways, and the view's rectangle. None before the first view.
pub unsafe fn scene_view() -> Option<(u32, [i32; 2], bool, [i32; 4])> {
    unsafe {
        let this = VIEW_OWNER.load(core::sync::atomic::Ordering::Relaxed) as *const u8;
        if this.is_null() {
            return None;
        }
        let v: *const u8 = rd(this, 0x2f0);
        if v.is_null() {
            return None;
        }
        let (img, rc): (*const u8, *const i32) = (rd(v, 4), rd(v, 0x0c));
        if img.is_null() || rc.is_null() || rd::<u32>(v, 8) == 0 {
            return None;
        }
        Some((app_state(), [rd(img, 0x14), rd(img, 0x18)], rd::<u32>(v, 0x5c) != 0, [*rc, *rc.add(1), *rc.add(2), *rc.add(3)]))
    }
}

/// Draws what is just beside the view (scenery, trees and deer, not the gun) on the
/// surface `dds`, which has the size of the screen: `w` pixels at its right edge for the
/// left side, at its left edge for the right side. The game's own drawing does it, with
/// the view moved over by its width.
pub unsafe fn draw_side(dds: *mut u8, right: bool, w: i32) {
    unsafe {
        let this = VIEW_OWNER.load(core::sync::atomic::Ordering::Relaxed) as *mut u8;
        let v: *mut u8 = rd(this, 0x2f0);
        let target: *mut u8 = rd(v, 8);
        let rc: *mut i32 = rd(v, 0x0c);
        let view = [*rc, *rc.add(1), *rc.add(2), *rc.add(3)];
        let (vw, size) = (view[2] - view[0], rd::<i32>(rd::<*const u8>(v, 4), 0x14));
        let (screen, x): (u32, i32) = (rd(target, 8), rd(v, 0x14));
        wr(target, 8, dds as u32);
        // The background: only the part that shows.
        let (from, l) = if right { (x + vw, view[0]) } else { (x - w, view[2] - w) };
        *rc = l;
        *rc.add(2) = l + w;
        wr(v, 0x14, from.rem_euclid(size));
        wr(v, 0x64, 0u32);
        draw_view(v);
        // The sprites, with the view as wide as ever.
        *rc = view[0];
        *rc.add(2) = view[2];
        wr(v, 0x14, (if right { x + vw } else { x - vw }).rem_euclid(size));
        draw_scene_sprites(this, [l, view[1], l + w, view[3]]);
        wr(target, 8, screen);
        wr(v, 0x14, x);
        wr(v, 0x64, 0u32);
    }
}

/// 0x0040d980 (thiscall): shows the hunting area's backdrop: loads image bank 0x96 of the
/// area's DLL (game field_20: 0x8d map2, 0xaa map1, 0xab map3) into field_50 and a
/// surface from it into field_54 when missing, sets it up as the view's 1600x188
/// scrolling backdrop in a 640x425 window (0x419af0), resets the hunter's scroll
/// (0x40b090(1600)), hands it to the scope (0x411390), makes the 0x28-byte area panel
/// (0x415f10, rect 131,80-530,240) in field_5c once, applies the game palette
/// (0x41ef00 / 0x41d200) and repaints the window. 0 when loading fails. (Any other area
/// left the module handle unset in the original; here it fails.)
pub unsafe extern "thiscall" fn show_area_backdrop(this: *mut u8) -> u32 {
    unsafe {
        let g = || rd::<*mut u8>(this, 0x48);
        if rd::<u32>(this, 0x50) == 0 {
            let dll: &[u8] = match rd::<u32>(g(), 0x20) {
                0x8d => b"map2.dll\0",
                0xaa => b"map1.dll\0",
                0xab => b"map3.dll\0",
                _ => b"",
            };
            if dll.is_empty() {
                return 0;
            }
            let load: unsafe extern "system" fn(*const u8) -> u32 = transmute(orig::import(0x0045_386c));
            let h = load(dll.as_ptr());
            if h == 0 {
                return 0;
            }
            let m = orig::cdecl1(0x0043_31a5, 8) as *mut u8;
            let b = if m.is_null() { 0 } else { orig::thiscall0(0x0041_c750, m) };
            wr(this, 0x50, b);
            if orig::thiscall2(0x0041_c7f0, b as *mut u8, 0x96, h) == 0 {
                return 0;
            }
            let free: unsafe extern "system" fn(u32) -> i32 = transmute(orig::import(0x0045_3868));
            free(h);
        }
        if rd::<u32>(this, 0x54) == 0 {
            let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
            let s = if m.is_null() { 0 } else { orig::thiscall0(0x0041_be20, m) };
            wr(this, 0x54, s);
            if orig::thiscall3(0x0041_c260, s as *mut u8, rd(g(), 0x80), rd(this, 0x50), 1) == 0 {
                return 0;
            }
        }
        let mut rc: [i32; 4] = [0, 0, 0x280, 0x1a9];
        let d: *const u8 = rd(g(), 0x80);
        let set_back: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut i32, u32, u32) -> u32 = transmute(0x0041_9af0usize);
        set_back(rd(g(), 0x118), rd(this, 0x54), rd(d, 0x2e8), rc.as_mut_ptr(), 0x640, 0xbc);
        let h: *const u8 = rd(g(), 4);
        orig::thiscall1(0x0040_b090, rd(h, 0x9c), 0x640);
        let v: *mut u8 = rd(g(), 0x118);
        wr(v, 0x5c, 1u32);
        orig::thiscall3(0x0041_1390, rd(g(), 0xc), rd(g(), 0x80), rd(g(), 0xa4), rd(this, 0x54));
        if rd::<u32>(this, 0x5c) == 0 {
            let m = orig::cdecl1(0x0043_31a5, 0x28) as *mut u8;
            let p = if m.is_null() {
                0
            } else {
                let r2: [i32; 4] = [0x83, 0x50, 0x212, 0xf0];
                orig::thiscall3(0x0041_5f10, m, g() as u32, rd(this, 0x58), r2.as_ptr() as u32)
            };
            wr(this, 0x5c, p);
        }
        let mut pal = [0u32; 8];
        let pp = pal.as_mut_ptr() as *mut u8;
        orig::thiscall0(0x0041_eda0, pp);
        orig::thiscall1(0x0041_ef00, pp, rd(g(), 0x120));
        orig::thiscall1(0x0041_d200, rd(g(), 0x80), pp as u32);
        let w = g().add(0xc8);
        let rc2: [i32; 4] = [0, 0, 0x280, 0x1a9];
        let inval: unsafe extern "thiscall" fn(*mut u8, u32, u32, *const i32, u32) -> u32 = transmute(vfn(w, 0x14));
        inval(w, 0, 4, rc2.as_ptr(), 0);
        orig::thiscall0(0x0041_ee10, pp);
        let _ = &mut rc;
    }
    1
}

/// 0x0040adb0 (thiscall, ret 4): the hunter's per-frame bookkeeping: starts the idle
/// clock (field_a0); while standing still with the scope's display on, updates it
/// (0x40c930 on field_90); while `moving`, steps toward the target (0x40b170, then
/// 0x40b220 on arrival); outside area 0x8b, after 45 s standing still with nothing near,
/// tells the hunt (0x407e30(1, 50)); then, once per (constant / speed) ms, updates the
/// hunter's noise (field_ac, floor field_a4) and scent (field_b0, floor field_a8) from
/// the calls (field_b4) and scents (field_b8) in use, all capped at 1000.
pub unsafe extern "thiscall" fn hunter_tick(this: *mut u8, moving: u32) {
    unsafe {
        let time: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3ab0));
        let ticks: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3864));
        let now = time();
        if rd::<u32>(this, 0xa0) == 0 {
            wr(this, 0xa0, ticks());
        }
        let scope: *mut u8 = rd(this, 0x90);
        if !scope.is_null() && moving == 0 {
            let g: *const u8 = rd(this, 0x98);
            if rd::<u32>(g, 0x170) != 0 {
                orig::thiscall0(0x0040_c930, scope);
            }
        }
        if moving != 0 && orig::thiscall0(0x0040_b170, this) == 0 {
            orig::thiscall0(0x0040_b220, this);
        }
        let g: *const u8 = rd(this, 0x98);
        if rd::<u32>(g, 0x20) != 0x8b {
            let p = orig::thiscall0(0x0040_c300, rd(g, 4)) as *const u8;
            let src = p.add(8);
            let mut tmp = [0u32; 8];
            let tp = tmp.as_mut_ptr() as *mut u8;
            orig::thiscall0(0x0041_e140, tp);
            wr(tp, 0, 0x0044_1560u32);
            wr(tp, 8, rd::<u32>(src, 8));
            wr(tp, 0xc, rd::<u32>(src, 0xc));
            wr(tp, 0x10, rd::<u32>(src, 0x10));
            wr(tp, 0x14, rd::<u32>(src, 0x14));
            let w: *const u8 = rd(this, 0x94);
            if rd::<u32>(w, 0xd8) == 0 && moving == 0 && ticks().wrapping_sub(rd(this, 0xa0)) > 45000 {
                wr(this, 0xa0, 0u32);
                orig::thiscall2(0x0040_7e30, rd(this, 0x98), 1, 0x32);
            }
            orig::thiscall0(0x0041_e110, tp);
        }
        let dt = now.wrapping_sub(rd(this, 0xbc)) as f64;
        let w: *const u8 = rd(this, 0x94);
        let q = *(0x0044_17a0usize as *const f64) / rd::<f64>(w, 0xc0);
        if q >= dt {
            return;
        }
        let calls: u32 = rd(this, 0xb4);
        let scents: u32 = rd(this, 0xb8);
        let add = |o: usize, v: u32| wr(this, o, rd::<u32>(this, o).wrapping_add(v));
        if (20..=40).contains(&calls) {
            add(0xac, 5);
        } else if calls >= 60 {
            add(0xb0, 10);
        }
        if (10..=40).contains(&scents) {
            add(0xac, 5);
        } else if scents >= 60 {
            add(0xb0, 10);
        }
        if (10..=40).contains(&calls) && (10..=40).contains(&scents) {
            add(0xac, 25);
        }
        let scent_floor: u32 = rd(this, 0xa8);
        let b0: u32 = rd(this, 0xb0);
        if b0 >= scent_floor && b0 > 0 {
            wr(this, 0xb0, b0 - 1);
        }
        let noise_floor: u32 = rd(this, 0xa4);
        let ac: u32 = rd(this, 0xac);
        if ac >= noise_floor && ac > 0 {
            wr(this, 0xac, ac - 1);
        }
        if calls != 0 {
            wr(this, 0xb4, calls - 1);
        }
        if rd::<u32>(this, 0xb4) > 80 {
            wr(this, 0xb4, 80u32);
        }
        if scents != 0 {
            wr(this, 0xb8, scents - 1);
        }
        if rd::<u32>(this, 0xb8) > 80 {
            wr(this, 0xb8, 80u32);
        }
        let ac: u32 = rd(this, 0xac);
        if ac < noise_floor {
            wr(this, 0xac, noise_floor);
        } else if ac > 1000 {
            wr(this, 0xac, 1000u32);
        }
        let b0: u32 = rd(this, 0xb0);
        if b0 < scent_floor {
            wr(this, 0xb0, scent_floor);
        } else if b0 > 1000 {
            wr(this, 0xb0, 1000u32);
        }
        if rd::<u32>(this, 0xb4) > 1000 {
            wr(this, 0xb4, 1000u32);
        }
        if rd::<u32>(this, 0xb8) > 1000 {
            wr(this, 0xb8, 1000u32);
        }
        if rd::<u32>(this, 0xc0) != 0 {
            wr(this, 0xac, 1000u32);
            wr(this, 0xb0, 0u32);
        }
        wr(this, 0xbc, now);
    }
}

// --- batch 74 --------------------------------------------------------------------------

/// 0x0041ccd0 (thiscall, ret 24): (re)starts DirectDraw for window `hwnd` at
/// `w` x `h` x `bpp` (also kept in +0x344/+0x348/+0x34c): drops the old surfaces and
/// interfaces, creates the DirectDraw object (+0x04) and its IDirectDraw2 (+0x08), sets
/// exclusive fullscreen (0x13), reads the caps (+0x0c / +0x178), sets the mode, then
/// makes the front (+0x2e4), back (+0x2e8, attached) and 800x1000 work (+0x2ec)
/// surfaces and the palette (0x41d950); +0x380 = 1. 0 on any failure, with everything
/// released.
pub unsafe extern "thiscall" fn start_directdraw(this: *mut u8, hwnd: u32, _a2: u32, w: u32, h: u32, bpp: u32, _a6: u32) -> u32 {
    unsafe {
        for o in [0x2e4usize, 0x2e8, 0x2ec] {
            let p: *mut u8 = rd(this, o);
            if !p.is_null() {
                vdelete(p);
            }
        }
        let release = |o: usize| {
            let p: *mut u8 = rd(this, o);
            let f: unsafe extern "system" fn(*mut u8) -> u32 = transmute(vfn(p, 8));
            f(p);
        };
        if rd::<u32>(this, 4) != 0 {
            release(4);
        }
        if rd::<u32>(this, 8) != 0 {
            release(8);
        }
        if rd::<u32>(this, 0x338) != 0 {
            orig::thiscall0(0x0041_d180, this);
        }
        if rd::<u32>(this, 0x33c) != 0 {
            orig::thiscall0(0x0041_d150, this);
        }
        let create: unsafe extern "system" fn(*const u8, *mut u8, *mut u8) -> i32 = transmute(0x0043_0bf0usize);
        if create(core::ptr::null(), this.add(4), core::ptr::null_mut()) != 0 {
            wr(this, 4, 0u32);
            return 0;
        }
        let dd: *mut u8 = rd(this, 4);
        let qi: unsafe extern "system" fn(*mut u8, *const u8, *mut u8) -> i32 = transmute(*(rd::<*const usize>(dd, 0)));
        if qi(dd, 0x0044_5f28usize as *const u8, this.add(8)) != 0 {
            release(4);
            wr(this, 4, 0u32);
            wr(this, 8, 0u32);
            return 0;
        }
        let fail = || {
            release(4);
            wr(this, 4, 0u32);
            release(8);
            wr(this, 8, 0u32);
            0
        };
        let dd2: *mut u8 = rd(this, 8);
        let coop: unsafe extern "system" fn(*mut u8, u32, u32) -> i32 = transmute(vfn(dd2, 0x50));
        let hr = coop(dd2, hwnd, 0x13);
        if hr != 0 {
            dd_error(this, hr);
            return fail();
        }
        wr(this, 0xc, 0x16cu32);
        wr(this, 0x178, 0x16cu32);
        let dd2: *mut u8 = rd(this, 8);
        let caps: unsafe extern "system" fn(*mut u8, *mut u8, *mut u8) -> i32 = transmute(vfn(dd2, 0x2c));
        if caps(dd2, this.add(0xc), this.add(0x178)) != 0 {
            return fail();
        }
        let dd2: *mut u8 = rd(this, 8);
        let mode: unsafe extern "system" fn(*mut u8, u32, u32, u32, u32, u32) -> i32 = transmute(vfn(dd2, 0x54));
        if mode(dd2, w, h, bpp, 0, 0) != 0 {
            return fail();
        }
        wr(this, 0x344, w);
        wr(this, 0x348, h);
        wr(this, 0x34c, bpp);
        for o in [0x2e4usize, 0x2e8, 0x2ec] {
            let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
            let s = if m.is_null() { 0 } else { orig::thiscall0(0x0041_be20, m) };
            wr(this, o, s);
        }
        if create_surface(rd(this, 0x2e4), this, 0, 0) != 0
            && orig::thiscall1(0x0041_c450, rd(this, 0x2e8), rd(this, 0x2e4)) != 0
            && create_surface(rd(this, 0x2ec), this, 0x320, 0x3e8) != 0
        {
            orig::thiscall0(0x0041_d950, this);
            wr(this, 0x380, 1u32);
            return 1;
        }
        for o in [0x2e4usize, 0x2e8, 0x2ec] {
            let p: *mut u8 = rd(this, o);
            if !p.is_null() {
                vdelete(p);
            }
            wr(this, o, 0u32);
        }
        fail()
    }
}

/// 0x004038d0 (thiscall): the deer's mood step, when it is in the mode it wanted
/// (field_74 = field_78): from the hunter's distance (0x404da0) and what it senses
/// (0x4044e0 alarmed, 0x404d40 calm) it picks what it wants next (field_78), the next
/// decision time (field_88) and where to go. A running deer still alarmed within 1000
/// picks a new flee spot up to 10 times until it turns at least 0.4 rad away from the
/// old one; standing deer sometimes start walking (15%) or wander; walking deer mostly
/// stop.
pub unsafe extern "thiscall" fn deer_mood(this: *mut u8) {
    unsafe {
        let mut pt = [0u32; 8];
        let pp = pt.as_mut_ptr() as *mut u8;
        orig::thiscall0(0x0041_e140, pp);
        wr(pp, 0, 0x0044_1560u32);
        wr(pp, 8, 0.0f64);
        wr(pp, 0x10, 0.0f64);
        let dist = || {
            let f: unsafe extern "thiscall" fn(*mut u8) -> f64 = transmute(0x0040_4da0usize);
            f(this)
        };
        let react = || {
            orig::thiscall0(0x0040_46e0, this);
        };
        let now = || rd::<u32>(this, 0xe8);
        let mode: u32 = rd(this, 0x74);
        if mode == rd::<u32>(this, 0x78) {
            match mode {
                3 => {
                    if !(dist() >= 1000.0) {
                        react();
                        if orig::thiscall0(0x0040_44e0, this) != 0 {
                            let tgt = this.add(0x98);
                            let mut n = 0;
                            loop {
                                n += 1;
                                let mut ret = [0u32; 8];
                                let op: unsafe extern "thiscall" fn(*mut u8, *mut u32, *mut u8) -> *mut u32 = transmute(0x0040_3610usize);
                                op(pp, ret.as_mut_ptr(), tgt);
                                orig::thiscall0(0x0041_e110, ret.as_mut_ptr() as *mut u8);
                                pick_flee_spot(this);
                                let px: f64 = rd(this, 0x10);
                                let py: f64 = rd(this, 0x18);
                                let a1 = x87_atan2(rd::<f64>(pp, 0x10) - py, rd::<f64>(pp, 8) - px);
                                let a2 = x87_atan2(rd::<f64>(tgt, 0x10) - py, rd::<f64>(tgt, 8) - px);
                                if (a2 - a1).abs() >= 0.4 || n >= 10 {
                                    break;
                                }
                            }
                        }
                    } else if !(dist() >= 3000.0) {
                        react();
                        if orig::thiscall0(0x0040_4d40, this) != 0 {
                            wr(this, 0x78, 0u32);
                            wr(this, 0x88, now().wrapping_add(5000));
                        }
                    } else {
                        wr(this, 0x78, 2u32);
                        wr(this, 0x88, now());
                    }
                }
                2 => {
                    if orig::thiscall0(0x0040_4d40, this) != 0 {
                        wr(this, 0x78, 0u32);
                        wr(this, 0x88, now());
                    } else {
                        let near = !(dist() >= 200.0);
                        let wary: u32 = rd(this, 0x68);
                        if near && wary == 0 {
                            wr(this, 0x78, 0u32);
                            wr(this, 0x88, now());
                            wr(this, 0x68, 1u32);
                            react();
                        } else {
                            if wary != 0 && dist() > 250.0 {
                                wr(this, 0x68, 0u32);
                            }
                            react();
                        }
                    }
                }
                0 => {
                    if rd::<u32>(this, 0x68) != 0 {
                        wr(this, 0x88, now().wrapping_add(100));
                        wr(this, 0x78, 2u32);
                        pick_flee_spot(this);
                    } else if (crt_rand() as i32) % 100 < 15 {
                        wr(this, 0x28, 0.0f64);
                        wr(this, 0x30, 0.0f64);
                        wr(this, 0x78, 1u32);
                        wr(this, 0x88, now().wrapping_add(((crt_rand() as i32) % 5000 + 3000) as u32));
                    } else {
                        wr(this, 0x78, 2u32);
                        pick_wander_spot(this);
                    }
                }
                1 => {
                    if (crt_rand() as i32) % 100 > 15 {
                        wr(this, 0x78, 0u32);
                        wr(this, 0x88, now().wrapping_add(((crt_rand() as i32) % 5000 + 3000) as u32));
                    } else {
                        wr(this, 0x78, 2u32);
                        pick_wander_spot(this);
                        wr(this, 0xe0, 5.0f64);
                    }
                }
                _ => {}
            }
        }
        orig::thiscall0(0x0041_e110, pp);
    }
}

/// The hunter's distance from the point object returned by 0x40c300 (its +0x10 / +0x18),
/// built and dropped as the original's temporary.
unsafe fn hunter_to_point(this: *mut u8) -> f64 {
    unsafe {
        let g: *const u8 = rd(this, 0x48);
        let p = orig::thiscall0(0x0040_c300, rd(g, 4)) as *const u8;
        let mut t = [0u32; 8];
        let tp = t.as_mut_ptr() as *mut u8;
        orig::thiscall0(0x0041_e140, tp);
        wr(tp, 0, 0x0044_1560u32);
        for o in [8usize, 0xc, 0x10, 0x14] {
            wr(tp, o, rd::<u32>(p, o + 8));
        }
        let g: *const u8 = rd(this, 0x48);
        let h: *const u8 = rd(g, 8);
        let dx = rd::<f64>(tp, 8) - rd::<f64>(h, 0x10);
        let dy = rd::<f64>(tp, 0x10) - rd::<f64>(h, 0x18);
        let d = (dx * dx + dy * dy).sqrt();
        orig::thiscall0(0x0041_e110, tp);
        d
    }
}

/// 0x0040e6b0 (thiscall): the hunt panel's per-frame update (when shown, field_40):
/// clears the hunter's idle clock when something is near, refreshes the compass
/// (0x415db0) and the scroll bar (0x4026f0), runs the scope (0x416210) while it is up,
/// and while the fire button is held (field_60) settles the shot of the current weapon
/// (0x40b640): a pending shot (+0x88 = 0) plays its sound (0xeb, panned by +0x94),
/// a hit (+0x88 > 0) is traced (0x40c600); a shot or an empty click more than 1000
/// from the point of interest with no rifle rest (+0x34 != 2) tells the hunt
/// (0x407e30(5, 25)).
pub unsafe extern "thiscall" fn hunt_panel_tick(this: *mut u8) {
    unsafe {
        if rd::<u32>(this, 0x40) == 0 {
            return;
        }
        let g = || rd::<*mut u8>(this, 0x48);
        let w: *const u8 = rd(g(), 4);
        if rd::<u32>(w, 0xd8) != 0 {
            let h: *mut u8 = rd(g(), 8);
            wr(h, 0xa0, 0u32);
        }
        let p: *const u8 = rd(this, 0x3c);
        let comp: *mut u8 = rd(p, 0xb4);
        let v = orig::thiscall0(0x0040_c220, rd(g(), 4));
        orig::thiscall1(0x0041_5db0, comp, v);
        let w: *const u8 = rd(g(), 4);
        let hn: *const u8 = rd(w, 0x9c);
        let p: *const u8 = rd(this, 0x3c);
        orig::thiscall1(0x0040_26f0, rd(p, 0xb0), rd(hn, 0x68));
        let p: *const u8 = rd(this, 0x3c);
        let a4: *const u8 = rd(p, 0xa4);
        if rd::<u32>(a4, 0x7c) != 0 && rd::<u32>(this, 0x5c) != 0 {
            orig::thiscall0(0x0041_6210, rd(this, 0x5c));
            return;
        }
        let a8: *const u8 = rd(p, 0xa8);
        if rd::<u32>(a8, 0x7c) == 0 || rd::<u32>(this, 0x60) == 0 {
            return;
        }
        let gun = orig::thiscall0(0x0040_b640, rd(g(), 8)) as *mut u8;
        let state: i32 = rd(gun, 0x88);
        if state < 0 {
            if rd::<u32>(gun, 0x80) != 0 {
                return;
            }
            if hunter_to_point(this) > 1000.0 && rd::<u32>(gun, 0x34) != 2 {
                orig::thiscall2(0x0040_7e30, g(), 5, 0x19);
            }
            wr(this, 0x60, 0u32);
            return;
        }
        if state == 0 {
            let snd = || rd::<*mut u8>(g(), 0x128);
            orig::thiscall1(0x0041_9140, snd(), 0xeb);
            orig::thiscall2(0x0041_9300, snd(), 0xeb, 0);
            let pan = (rd::<i32>(gun, 0x94).wrapping_neg()).wrapping_shl(1);
            orig::thiscall4(0x0041_9090, snd(), 0xeb, 1, pan as u32, 0);
            if hunter_to_point(this) > 1000.0 && rd::<u32>(gun, 0x34) != 2 {
                orig::thiscall2(0x0040_7e30, g(), 5, 0x19);
            }
        } else {
            orig::thiscall3(0x0040_c600, rd(g(), 4), rd(gun, 8), rd(gun, 0x8c), rd(gun, 0x90));
        }
        wr(this, 0x60, 0u32);
        wr(gun, 0x8c, 0u32);
        wr(gun, 0x94, 0u32);
        wr(gun, 0x90, 0u32);
        wr(gun, 0x88, -1i32);
        wr(gun, 8, 0u32);
    }
}

// --- batch 75 --------------------------------------------------------------------------

/// 0x0040a0c0 (thiscall): F10 screenshot: reads the front surface's palette, builds a
/// 640x480 8-bit BMP (file header, info header, 256 RGBQUADs, rows bottom-up from the
/// locked front surface) and writes it with MFC's CFile to the first free name of
/// scnshot.bmp, scnshot1.bmp, scnshot2.bmp, ...
pub unsafe extern "thiscall" fn save_screenshot(this: *mut u8) {
    unsafe {
        const SIZE: usize = 0x4b436;
        let front = || {
            let d: *const u8 = rd(this, 0x80);
            let f: *const u8 = rd(d, 0x2e4);
            rd::<*mut u8>(f, 8)
        };
        let dds = front();
        let mut pal: *mut u8 = core::ptr::null_mut();
        let getpal: unsafe extern "system" fn(*mut u8, *mut *mut u8) -> i32 = transmute(vfn(dds, 0x50));
        getpal(dds, &mut pal);
        let mut ent = [0u8; 0x400];
        let entries: unsafe extern "system" fn(*mut u8, u32, u32, u32, *mut u8) -> i32 = transmute(vfn(pal, 0x10));
        entries(pal, 0, 0, 0x100, ent.as_mut_ptr());
        let mut quad = [0u8; 0x400];
        for i in 0..0x100 {
            quad[i * 4] = ent[i * 4 + 2];
            quad[i * 4 + 1] = ent[i * 4 + 1];
            quad[i * 4 + 2] = ent[i * 4];
            quad[i * 4 + 3] = 0;
        }
        let mut head = [0u8; 14];
        head[0] = b'B';
        head[1] = b'M';
        head[2..6].copy_from_slice(&(SIZE as u32).to_le_bytes());
        head[10..14].copy_from_slice(&0x436u32.to_le_bytes());
        let mut info = [0u32; 10];
        info[0] = 0x28;
        info[1] = 0x280;
        info[2] = 0x1e0;
        info[3] = 1 | (8 << 16);
        let buf = orig::cdecl1(0x0042_2950, SIZE as u32) as *mut u8;
        core::ptr::copy_nonoverlapping(head.as_ptr(), buf, 14);
        core::ptr::copy_nonoverlapping(info.as_ptr() as *const u8, buf.add(14), 0x28);
        core::ptr::copy_nonoverlapping(quad.as_ptr(), buf.add(0x36), 0x400);
        let mut desc = [0u32; 0x1b];
        desc[0] = 0x6c;
        let dds = front();
        let lock: unsafe extern "system" fn(*mut u8, *const i32, *mut u32, u32, u32) -> i32 = transmute(vfn(dds, 0x64));
        lock(dds, core::ptr::null(), desc.as_mut_ptr(), 0x11, 0);
        let pitch = desc[4] as i32;
        let bits = desc[9] as *const u8;
        let mut row = bits.offset((pitch * 479) as isize);
        let mut out = buf.add(0x436);
        for _ in 0..0x1e0 {
            core::ptr::copy_nonoverlapping(row, out, 0x280);
            out = out.add(0x280);
            row = row.offset(-(pitch as isize));
        }
        let dds = front();
        let unlock: unsafe extern "system" fn(*mut u8, u32) -> i32 = transmute(vfn(dds, 0x80));
        unlock(dds, desc[9]);
        let mut name = [0u32; 1];
        let np = name.as_mut_ptr() as *mut u8;
        orig::thiscall1(0x0043_61fb, np, 0x0044_b1f0);
        let mut find = [0u32; 16];
        let fp = find.as_mut_ptr() as *mut u8;
        orig::thiscall0(0x0042_1769, fp);
        let mut n = 1i32;
        let format: unsafe extern "C" fn(*mut u8, *const u8, i32) -> u32 = transmute(0x0043_15d6usize);
        while orig::thiscall2(0x0042_1859, fp, name[0], 0) != 0 {
            format(np, 0x0044_b1e0usize as *const u8, n);
            n += 1;
        }
        let mut file = [0u32; 8];
        let filep = file.as_mut_ptr() as *mut u8;
        orig::thiscall2(0x0043_66b9, filep, name[0], 0x1001);
        orig::thiscall2(0x0043_69a4, filep, buf as u32, SIZE as u32);
        orig::cdecl1(0x0042_28e0, buf as u32);
        orig::thiscall0(0x0043_6763, filep);
        orig::thiscall0(0x0042_17cd, fp);
        orig::thiscall0(0x0043_61d2, np);
    }
}

/// One map-bar picture sprite: image `img` of bank `bank` at (x, 2) on the display's
/// front layer, owned by this panel's list (+0x50).
unsafe fn bar_sprite(this: *mut u8, d: *mut u8, bank: *mut u8, x: u32, img: u32) -> *mut u8 {
    unsafe {
        let m = orig::cdecl1(0x0043_31a5, 0xf4) as *mut u8;
        let s = if m.is_null() {
            m
        } else {
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, *mut u8, u32, u32) -> *mut u8 = transmute(0x0041_7ad0usize);
            f(m, x, 2, 0, bank, img, rd(bank, 0x10))
        };
        orig::thiscall2(0x0041_7c60, s, rd(d, 0x2e4), rd(this, 0x50));
        s
    }
}

/// A map-bar button with id `id` over picture `s`, click sounds 0x8d / 0x8c, kept at
/// `field` and added to this panel (0x41b200).
unsafe fn bar_button(this: *mut u8, d: *mut u8, s: *mut u8, id: u32, snd: u32, field: usize) {
    unsafe {
        let m = orig::cdecl1(0x0043_31a5, 0x7c) as *mut u8;
        let b = if m.is_null() {
            m
        } else {
            let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, *mut u8, *mut u8, u32, u32, u32) -> *mut u8 = transmute(0x0041_b300usize);
            f(m, d, 6, s, this, id, snd, 0)
        };
        wr(this, field, b as u32);
        orig::thiscall2(0x0041_b4e0, b, 8, 0x8d);
        orig::thiscall2(0x0041_b4e0, rd(this, field), 4, 0x8c);
        let b: *mut u8 = rd(this, field);
        wr(b, 0x58, 0u32);
        orig::thiscall1(0x0041_b200, this, rd(this, field));
    }
}

/// 0x0040f010 (thiscall, ret 12): builds the map screen's bottom bar on display `d`
/// from bank `bank`: the hunt button (image 0xe at x 3, field_94), the wind indicator
/// (image 0x26 at x 75, a 0x4c-byte 0x415b40 control in field_a0), help (0x18 at 496,
/// field_98) and quit (0x12 at 555, field_9c). Returns 1.
pub unsafe extern "thiscall" fn build_map_bar(this: *mut u8, d: *mut u8, bank: *mut u8, snd: u32) -> u32 {
    unsafe {
        let s = bar_sprite(this, d, bank, 3, 0xe);
        bar_button(this, d, s, 0xe, snd, 0x94);
        let s = bar_sprite(this, d, bank, 0x4b, 0x26);
        let m = orig::cdecl1(0x0043_31a5, 0x4c) as *mut u8;
        let w = if m.is_null() {
            0
        } else {
            let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, *mut u8, *mut u8, u32) -> u32 = transmute(0x0041_5b40usize);
            f(m, d, s, this, 0x26)
        };
        wr(this, 0xa0, w);
        orig::thiscall1(0x0041_b200, this, w);
        let s = bar_sprite(this, d, bank, 0x1f0, 0x18);
        bar_button(this, d, s, 0x18, snd, 0x98);
        let s = bar_sprite(this, d, bank, 0x22b, 0x12);
        bar_button(this, d, s, 0x12, snd, 0x9c);
    }
    1
}

// --- batch 76 --------------------------------------------------------------------------

/// The 62 sound ids the game loads at startup (0x4075d0), in its order.
const GAME_SOUNDS: [u32; 62] = [
    0x88, 0x8c, 0x8d, 0x99, 0xa4, 0xa5, 0xa7, 0xb7, 0xba, 0xeb, 0xb8, 0xb9, 0xa8, 0xa9, 0xf2, 0x9a, 0xab, 0xad, 0xaf,
    0xae, 0xac, 0xb0, 0xb1, 0xb2, 0xb3, 0xb4, 0xb5, 0xbe, 0xbf, 0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8,
    0xc9, 0xca, 0xcb, 0xcc, 0xcd, 0xce, 0xcf, 0xd0, 0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb,
    0xdc, 0xdd, 0xde, 0xdf, 0xf1,
];

/// 0x004075d0 (thiscall): (re)loads the game's sounds: stops PlaySound, runs 0x40c920,
/// replaces the sound bank (field_128, 0x418cc0) with the 62 sounds above (0x418ea0,
/// resource type 0xe2 of the module) and enables it (0x419190(1)). 0 when loading fails.
pub unsafe extern "thiscall" fn load_game_sounds(this: *mut u8) -> u32 {
    unsafe {
        let play: unsafe extern "system" fn(u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3aac));
        play(0, 0, 0x40);
        orig::thiscall0(0x0040_c920, this);
        let old: *mut u8 = rd(this, 0x128);
        if !old.is_null() {
            vdelete(old);
        }
        let mut ids = GAME_SOUNDS.to_vec();
        ids.extend(extra_sounds().filter(|id| voice_file(*id).is_some()));
        let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
        let b = if m.is_null() { 0 } else { orig::thiscall0(0x0041_8cc0, m) };
        wr(this, 0x128, b);
        let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
        let module: u32 = rd(state(), 8);
        let load: unsafe extern "thiscall" fn(*mut u8, *const u32, u32, u32, u32, u32, u32) -> u32 = transmute(0x0041_8ea0usize);
        if load(rd(this, 0x128), ids.as_ptr(), ids.len() as u32, module, 0xe2, 0, 0) == 0 {
            return 0;
        }
        orig::thiscall1(0x0041_9190, rd(this, 0x128), 1);
        SOUNDS_OF.store(this as usize, core::sync::atomic::Ordering::Relaxed);
    }
    1
}

/// Loads image bank `id` of `module` into a new bank at `field` (0x41c750 / 0x41c7f0)
/// and readies it (0x41c9e0(1)); false when loading fails.
unsafe fn load_bank_field(this: *mut u8, field: usize, id: u32, module: u32) -> bool {
    unsafe {
        let m = orig::cdecl1(0x0043_31a5, 8) as *mut u8;
        let b = if m.is_null() { 0 } else { orig::thiscall0(0x0041_c750, m) };
        wr(this, field, b);
        if orig::thiscall2(0x0041_c7f0, b as *mut u8, id, module) == 0 {
            return false;
        }
        orig::thiscall1(0x0041_c9e0, rd(this, field), 1);
        true
    }
}

/// Makes a surface from the bank at `bank` into `field` (0x41be20 / 0x41c260); false
/// when it fails.
unsafe fn bank_surface_field(this: *mut u8, field: usize, bank: usize) -> bool {
    unsafe {
        let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
        let s = if m.is_null() { 0 } else { orig::thiscall0(0x0041_be20, m) };
        wr(this, field, s);
        let g: *const u8 = rd(this, 0x40);
        orig::thiscall3(0x0041_c260, s as *mut u8, rd(g, 0x80), rd(this, bank), 1) != 0
    }
}

/// 0x0040f670 (thiscall): shows the map screen: loads the frame art (bank 0x90 of the
/// game, field_5c, surface field_54) and the area map (bank 0x98 of the area's DLL,
/// field_60, surface field_58) when missing, sets the map as the view's 300x300 image
/// at (50, 50) (0x419af0), draws its points (0x40bc20) and places the hunter marker,
/// applies the map palette (0x41ee70 / 0x407590 / 0x41d200), copies the frame to both
/// screens, draws the view, markers, marker and markings panel (0x40f9d0) and flips.
/// 0 when loading fails. (Areas other than 1-3 left the module handle unset in the
/// original; here they fail.)
pub unsafe extern "thiscall" fn show_map_screen(this: *mut u8) -> u32 {
    unsafe {
        let g = || rd::<*mut u8>(this, 0x40);
        if rd::<u32>(this, 0x5c) == 0 {
            let state: unsafe extern "C" fn() -> *const u8 = transmute(0x0043_cd5fusize);
            if !load_bank_field(this, 0x5c, 0x90, rd(state(), 8)) {
                return 0;
            }
        }
        if rd::<u32>(this, 0x54) == 0 && !bank_surface_field(this, 0x54, 0x5c) {
            return 0;
        }
        if rd::<u32>(this, 0x60) == 0 {
            let dll: &[u8] = match rd::<u32>(g(), 0x20) {
                0x8d => b"map2.dll\0",
                0xaa => b"map1.dll\0",
                0xab => b"map3.dll\0",
                _ => b"",
            };
            if dll.is_empty() {
                return 0;
            }
            let load: unsafe extern "system" fn(*const u8) -> u32 = transmute(orig::import(0x0045_386c));
            let h = load(dll.as_ptr());
            if h == 0 {
                return 0;
            }
            if !load_bank_field(this, 0x60, 0x98, h) {
                return 0;
            }
        }
        if rd::<u32>(this, 0x58) == 0 && !bank_surface_field(this, 0x58, 0x60) {
            return 0;
        }
        let v: *mut u8 = rd(g(), 0x118);
        wr(v, 0x5c, 0u32);
        let mut rc: [i32; 4] = [0x32, 0x32, 0x15e, 0x15e];
        let d: *const u8 = rd(g(), 0x80);
        let set_back: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut i32, u32, u32) -> u32 = transmute(0x0041_9af0usize);
        set_back(rd(g(), 0x118), rd(this, 0x58), rd(d, 0x2e8), rc.as_mut_ptr(), 0, 0);
        draw_map_points(rd(g(), 4), rd(g(), 0xa4), rd(this, 0x58));
        let h: *const u8 = rd(g(), 8);
        let k = *(0x0044_1c28usize as *const f64);
        let y = ftol(rd::<f64>(h, 0x18) * k);
        let x = ftol(rd::<f64>(h, 0x10) * k);
        move_sprite_to(rd(this, 0x4c), x, 300 - y);
        let mut pal = [0u32; 8];
        let pp = pal.as_mut_ptr() as *mut u8;
        orig::thiscall0(0x0041_eda0, pp);
        orig::thiscall1(0x0041_ee70, pp, rd(this, 0x60));
        orig::thiscall0(0x0040_7590, g());
        orig::thiscall1(0x0041_d200, rd(g(), 0x80), pp as u32);
        copy_to_screens(rd(g(), 0x80), rd(this, 0x54), 3);
        draw_view(rd(g(), 0x118));
        draw_map_markers(rd(g(), 4));
        let m: *mut u8 = rd(this, 0x4c);
        let f84: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(m, 0x84));
        f84(m);
        orig::thiscall0(0x0040_f9d0, this);
        let d: *const u8 = rd(g(), 0x80);
        orig::thiscall0(0x0041_c5b0, rd(d, 0x2e4));
        orig::thiscall0(0x0041_ee10, pp);
    }
    1
}

// --- batch 77 --------------------------------------------------------------------------

/// A bottom-bar button of kind `kind` made by the `size`-byte constructor `ctor` over
/// picture `s`, with id `id`, kept at `field` and added to this panel (0x41b200);
/// `second` also sets the release sound (4, 0x8c).
#[allow(clippy::too_many_arguments)]
unsafe fn bar_button_ex(this: *mut u8, d: *mut u8, s: *mut u8, ctor: usize, size: u32, kind: u32, id: u32, snd: u32, field: usize, second: bool) {
    unsafe {
        let m = orig::cdecl1(0x0043_31a5, size) as *mut u8;
        let b = if m.is_null() {
            m
        } else {
            let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, *mut u8, *mut u8, u32, u32, u32) -> *mut u8 = transmute(ctor);
            f(m, d, kind, s, this, id, snd, 0)
        };
        wr(this, field, b as u32);
        orig::thiscall2(0x0041_b4e0, b, 8, 0x8d);
        if second {
            orig::thiscall2(0x0041_b4e0, rd(this, field), 4, 0x8c);
        }
        let b: *mut u8 = rd(this, field);
        wr(b, 0x58, 0u32);
        orig::thiscall1(0x0041_b200, this, rd(this, field));
    }
}

/// 0x004128d0 (thiscall, ret 12): builds the trophy panel's bottom bar on display `d`
/// from bank `bank`: two toggle buttons (0x41da90: image 0xf at x 3 in field_98, image 4
/// at x 238 in field_94) and two push buttons (0x41b300: image 0x14 at x 119 in
/// field_a0, image 0x12 at x 555 in field_9c). Returns 1.
pub unsafe extern "thiscall" fn build_trophy_bar(this: *mut u8, d: *mut u8, bank: *mut u8, snd: u32) -> u32 {
    unsafe {
        let s = bar_sprite(this, d, bank, 3, 0xf);
        bar_button_ex(this, d, s, 0x0041_da90, 0x80, 0xa, 0xf, snd, 0x98, false);
        let s = bar_sprite(this, d, bank, 0x77, 0x14);
        bar_button_ex(this, d, s, 0x0041_b300, 0x7c, 6, 0x14, snd, 0xa0, true);
        let s = bar_sprite(this, d, bank, 0xee, 4);
        bar_button_ex(this, d, s, 0x0041_da90, 0x80, 0xa, 4, snd, 0x94, true);
        let s = bar_sprite(this, d, bank, 0x22b, 0x12);
        bar_button_ex(this, d, s, 0x0041_b300, 0x7c, 6, 0x12, snd, 0x9c, true);
    }
    1
}

/// A temporary 2-D vector object (vtable 0x441548, x at +8, y at +0x10) built with
/// 0x41e140, as the original keeps them on the stack.
unsafe fn vec_new(buf: &mut [u32; 8], x: f64, y: f64) -> *mut u8 {
    unsafe {
        let p = buf.as_mut_ptr() as *mut u8;
        orig::thiscall0(0x0041_e140, p);
        wr(p, 0, 0x0044_1548u32);
        wr(p, 8, x);
        wr(p, 0x10, y);
        p
    }
}

/// Drops a vector returned by one of the vector helpers (vtable 0x441548, 0x420f30).
unsafe fn vec_drop(p: *mut u8) {
    unsafe {
        wr(p, 0, 0x0044_1548u32);
        orig::thiscall0(0x0042_0f30, p);
    }
}

/// 0x004046e0 (thiscall): steers and moves the deer: (after 0x404be0) running or
/// fleeing (field_90) deer head straight for their target (+0xa0/+0xa8); others blend
/// the target with a wander point (+0xb8/+0xc0, scaled to the target distance times
/// the double at 0x441468) and an avoid point (+0xd0/+0xd8, scaled by the distance
/// times 0x441470) into the velocity (+0x20, 0x404b10); the velocity is then limited to
/// frame time * speed factors (0x404a40) and added to the position (+0x10/+0x18).
pub unsafe extern "thiscall" fn deer_steer(this: *mut u8) {
    unsafe {
        orig::thiscall0(0x0040_4be0, this);
        let px: f64 = rd(this, 0x10);
        let py: f64 = rd(this, 0x18);
        let mut ab = [0u32; 8];
        let a = vec_new(&mut ab, rd::<f64>(this, 0xa0) - px, rd::<f64>(this, 0xa8) - py);
        let vel = this.add(0x20);
        let toward: unsafe extern "thiscall" fn(*mut u8, *mut u8, *mut u8) -> *mut u8 = transmute(0x0040_4b10usize);
        if rd::<u32>(this, 0x74) == 3 || rd::<u32>(this, 0x90) != 0 {
            let mut r = [0u32; 8];
            let rp = r.as_mut_ptr() as *mut u8;
            toward(vel, rp, a);
            vec_drop(rp);
        } else {
            let mut bb = [0u32; 8];
            let b = vec_new(&mut bb, rd::<f64>(this, 0xb8) - px, rd::<f64>(this, 0xc0) - py);
            let mut cb = [0u32; 8];
            let c = vec_new(&mut cb, rd::<f64>(this, 0xd0) - rd::<f64>(this, 0x10), rd::<f64>(this, 0xd8) - rd::<f64>(this, 0x18));
            let ax: f64 = rd(a, 8);
            let ay: f64 = rd(a, 0x10);
            let s = (ax * ax + ay * ay).sqrt() * *(0x0044_1468usize as *const f64);
            orig::thiscall0(0x0040_4ab0, b);
            let s2 = (ax * ax + ay * ay).sqrt() * *(0x0044_1470usize as *const f64);
            wr(b, 8, s * rd::<f64>(b, 8));
            wr(b, 0x10, s * rd::<f64>(b, 0x10));
            orig::thiscall0(0x0040_4ab0, c);
            wr(c, 8, s2 * rd::<f64>(c, 8));
            wr(c, 0x10, s2 * rd::<f64>(c, 0x10));
            let add: unsafe extern "C" fn(*mut u8, *mut u8, *mut u8) -> *mut u8 = transmute(0x0040_4b80usize);
            let mut t1 = [0u32; 8];
            let t1p = t1.as_mut_ptr() as *mut u8;
            let r1 = add(t1p, b, c);
            let mut t2 = [0u32; 8];
            let t2p = t2.as_mut_ptr() as *mut u8;
            let r2 = add(t2p, r1, a);
            let mut r = [0u32; 8];
            let rp = r.as_mut_ptr() as *mut u8;
            toward(vel, rp, r2);
            vec_drop(rp);
            vec_drop(t2p);
            vec_drop(t1p);
            vec_drop(c);
            orig::thiscall0(0x0040_36c0, b);
        }
        let w: *const u8 = rd(this, 0x58);
        let step = rd::<u32>(w, 0xd0) as f64 * rd::<f64>(w, 0xc0) * rd::<f64>(this, 0xe0) * *(0x0044_1478usize as *const f64);
        let limit: unsafe extern "thiscall" fn(*mut u8, f64) -> u32 = transmute(0x0040_4a40usize);
        limit(vel, step);
        let x = rd::<f64>(this, 0x10) + rd::<f64>(this, 0x28);
        let y = rd::<f64>(this, 0x18) + rd::<f64>(this, 0x30);
        wr(this, 0x18, y);
        wr(this, 0x10, x);
        orig::thiscall0(0x0040_36c0, a);
    }
}


// --- batch 78 --------------------------------------------------------------------------

/// 0x0041a690 (thiscall): builds a panel's backdrop surface (field_48). Windowed panels
/// (field_40) copy the screen under the window (field_1c) into it and lay the art
/// (field_4c) over it with colour key field_3c. Others fill it with 0x18, draw a bevel
/// (0x1a / 0x08 / 0x19) when field_84 is set, and tile the art inside the 3-pixel
/// border (the art's last row is skipped when tiling down). 0 on a DirectDraw failure.
pub unsafe extern "thiscall" fn build_panel_backdrop(this: *mut u8) -> u32 {
    unsafe {
        let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        if rd::<u32>(this, 0x40) != 0 {
            let mut win = [0i32; 4];
            let get: unsafe extern "system" fn(u32, *mut i32) -> i32 = transmute(orig::import(0x0045_3a6c));
            get(rd(this, 0x1c), win.as_mut_ptr());
            let s48: *const u8 = rd(this, 0x48);
            let mut r1 = [0i32; 4];
            set(r1.as_mut_ptr(), 0, 0, rd(s48, 0x14), rd(s48, 0x18));
            let s4c: *const u8 = rd(this, 0x4c);
            let mut r2 = [0i32; 4];
            set(r2.as_mut_ptr(), 0, 0, rd(s4c, 0x14), rd(s4c, 0x18));
            let mut fx = [0u32; 25];
            fx[0] = 0x64;
            let d: *const u8 = rd(this, 0x44);
            let front: *const u8 = rd(d, 0x2e4);
            let dst: *mut u8 = rd(rd::<*const u8>(this, 0x48), 8);
            let blt: unsafe extern "system" fn(*mut u8, *const i32, u32, *const i32, u32, *mut u32) -> i32 = transmute(vfn(dst, 0x14));
            if blt(dst, r1.as_ptr(), rd(front, 8), win.as_ptr(), 0x0100_0000, fx.as_mut_ptr()) != 0 {
                return 0;
            }
            let ck: u32 = rd(this, 0x3c);
            let key = [ck, ck];
            let s4c: *mut u8 = rd(this, 0x4c);
            wr(s4c, 0x20, ck);
            let dds: *mut u8 = rd(s4c, 8);
            if !dds.is_null() {
                let setkey: unsafe extern "system" fn(*mut u8, u32, *const u32) -> i32 = transmute(vfn(dds, 0x74));
                setkey(dds, 8, key.as_ptr());
            }
            let dst: *mut u8 = rd(rd::<*const u8>(this, 0x48), 8);
            let blt: unsafe extern "system" fn(*mut u8, *const i32, u32, *const i32, u32, *mut u32) -> i32 = transmute(vfn(dst, 0x14));
            let s4c: *const u8 = rd(this, 0x4c);
            return (blt(dst, r1.as_ptr(), rd(s4c, 8), r2.as_ptr(), 0x0100_8000, fx.as_mut_ptr()) == 0) as u32;
        }
        let border: usize = if rd::<u32>(this, 0x84) != 0 { 3 } else { 0 };
        orig::thiscall2(0x0041_c540, rd(this, 0x48), 0, 0x18);
        let mut desc = [0u32; 0x1b];
        if orig::thiscall1(0x0041_c600, rd(this, 0x48), desc.as_mut_ptr() as u32) != 0 {
            return 0;
        }
        let h = desc[2] as usize;
        let w = desc[3] as usize;
        let pitch = desc[4] as usize;
        let surf = desc[9] as *mut u8;
        if rd::<u32>(this, 0x84) != 0 {
            *surf.add(w - 1) = 0x1a;
            let mut p = surf.add(pitch + 1);
            core::ptr::write_bytes(p, 0x08, w - 2);
            *p.add(w - 3) = 0x19;
            *p.add(w - 2) = 0x1a;
            p = p.add(pitch);
            let mut i = 0usize;
            while h.wrapping_sub(4) > 0 && i < h.wrapping_sub(4) {
                *p = 8;
                *p.add(w - 3) = 0x19;
                *p.add(w - 2) = 0x1a;
                p = p.add(pitch);
                i += 1;
            }
            core::ptr::write_bytes(p, 0x19, w - 1);
            core::ptr::write_bytes(p.add(pitch - 1), 0x1a, w);
        }
        let art: *mut u8 = rd(this, 0x4c);
        if !art.is_null() {
            let mut d2 = [0u32; 0x1b];
            if orig::thiscall1(0x0041_c600, art, d2.as_mut_ptr() as u32) == 0 {
                let rowlen = w - 2 * border;
                let rows = h - 2 * border;
                let h2 = d2[2] as usize;
                let w2 = d2[3] as usize;
                let pitch2 = d2[4] as usize;
                let surf2 = d2[9] as *const u8;
                let mut src = surf2;
                let buf = orig::cdecl1(0x0043_31a5, rowlen as u32) as *mut u8;
                let mut row = surf.add((pitch + 1) * border);
                let mut j = 0usize;
                for _ in 0..rows {
                    let mut done = 0usize;
                    let mut out = row;
                    let mut n = w2.min(rowlen);
                    while n > 0 {
                        core::ptr::copy_nonoverlapping(src, buf, n);
                        done += n;
                        core::ptr::copy_nonoverlapping(buf, out, n);
                        out = out.add(n);
                        n = w2.min(rowlen - done);
                    }
                    src = src.add(pitch2);
                    row = row.add(pitch);
                    j += 1;
                    if j >= h2.wrapping_sub(1) {
                        j = 0;
                        src = surf2;
                    }
                }
                orig::cdecl1(0x0043_31e1, buf as u32);
                orig::thiscall0(0x0041_c680, rd(this, 0x4c));
            }
        }
        orig::thiscall0(0x0041_c680, rd(this, 0x48));
    }
    1
}

/// A picture sprite: image `img` of bank `bank` at (x, y) on the display's front layer,
/// owned by this panel's list (+0x50).
unsafe fn panel_picture(this: *mut u8, d: *mut u8, bank: *mut u8, x: u32, y: u32, img: u32) -> *mut u8 {
    unsafe {
        let m = orig::cdecl1(0x0043_31a5, 0xf4) as *mut u8;
        let s = if m.is_null() {
            m
        } else {
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, *mut u8, u32, u32) -> *mut u8 = transmute(0x0041_7ad0usize);
            f(m, x, y, 0, bank, img, rd(bank, 0x10))
        };
        orig::thiscall2(0x0041_7c60, s, rd(d, 0x2e4), rd(this, 0x50));
        s
    }
}

/// 0x00401d00 (thiscall, ret 12): builds the calls/scents picker popup on display `d`
/// from bank `bank`: the backdrop picture (image 0x20 at 32,72, field_8c) and four push
/// buttons (kind 0xe, release sound 0x8c then press 0x8d): ids 0x66 (image 2 at
/// 160,330, field_98), 0x67 (image 3 at 235,330, field_9c), 1 (image 1 at 44,393,
/// field_94) and 2 (image 0 at 193,393, field_90). Returns 0.
pub unsafe extern "thiscall" fn build_picker_popup(this: *mut u8, d: *mut u8, bank: *mut u8, snd: u32) -> u32 {
    unsafe {
        let s = panel_picture(this, d, bank, 0x20, 0x48, 0x20);
        wr(this, 0x8c, s as u32);
        for (x, y, img, id, field) in [
            (0xa0u32, 0x14au32, 2u32, 0x66u32, 0x98usize),
            (0xeb, 0x14a, 3, 0x67, 0x9c),
            (0x2c, 0x189, 1, 1, 0x94),
            (0xc1, 0x189, 0, 2, 0x90),
        ] {
            let s = panel_picture(this, d, bank, x, y, img);
            let m = orig::cdecl1(0x0043_31a5, 0x7c) as *mut u8;
            let b = if m.is_null() {
                m
            } else {
                let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, *mut u8, *mut u8, u32, u32, u32) -> *mut u8 = transmute(0x0041_b300usize);
                f(m, d, 0xe, s, this, id, snd, 0)
            };
            wr(this, field, b as u32);
            orig::thiscall2(0x0041_b4e0, b, 4, 0x8c);
            orig::thiscall2(0x0041_b4e0, rd(this, field), 8, 0x8d);
            orig::thiscall1(0x0041_b200, this, rd(this, field));
        }
    }
    0
}

// --- batch 79 --------------------------------------------------------------------------

/// 0x004173d0 (thiscall, ret 12): draws this sprite scaled: (a scale of exactly 1 first
/// draws it plainly with 0x417c80 and then carries on) stretches the frame into the
/// scratch surface `tmp` at its on-screen size, then copies the visible part (clipped
/// to `clip`) to the view's back buffer (`to_view`, mirrored with DDBLTFX for flipped
/// sprites, colour-keyed) or, otherwise, draws it through 0x418430 with `tmp` as the
/// image. 0 when there is nothing to draw or `tmp` is too small.
pub unsafe extern "thiscall" fn draw_sprite_scaled(this: *mut u8, clip: *const i32, tmp: *mut u8, to_view: u32) -> u32 {
    unsafe {
        coat_hook(COAT_DRAW, core::ptr::null_mut(), this);
        let r = draw_sprite_scaled_(this, clip, tmp, to_view);
        coat_hook(COAT_DRAW, core::ptr::null_mut(), core::ptr::null_mut());
        r
    }
}
unsafe fn draw_sprite_scaled_(this: *mut u8, clip: *const i32, tmp: *mut u8, to_view: u32) -> u32 {
    unsafe {
        if rd::<f64>(this, 0xf8) == *(0x0044_22e0usize as *const f64) {
            draw_sprite_clipped_(this, clip, tmp as u32, to_view);
        }
        if rd::<u32>(this, 0x84) == 0 {
            return 0;
        }
        if to_view == 0 {
            if rd::<u32>(this, 0x88) == 0 {
                return 0;
            }
        } else if rd::<u32>(this, 0x8c) == 0 {
            return 0;
        }
        let copy: unsafe extern "system" fn(*mut i32, *const i32) -> i32 = transmute(orig::import(0x0045_39ec));
        let mut scr = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(this, 0x30));
        get(this, scr.as_mut_ptr());
        let fr: *const i32 = (rd::<*const u8>(this, 0x74)).add(4) as *const i32;
        let mut tmp_rc = [*fr, *fr.add(1), *fr.add(2), *fr.add(3)];
        let mut src = [0i32; 4];
        copy(src.as_mut_ptr(), tmp_rc.as_ptr());
        if to_view != 0 {
            mark_dirty(rd(this, 0x8c), scr.as_mut_ptr(), 0);
        }
        let mut cut = [0i32; 4];
        if !clip.is_null() {
            let meet: unsafe extern "system" fn(*mut i32, *const i32, *const i32) -> i32 = transmute(orig::import(0x0045_3a70));
            meet(tmp_rc.as_mut_ptr(), scr.as_ptr(), clip);
            cut = tmp_rc;
            let empty: unsafe extern "system" fn(*const i32) -> i32 = transmute(orig::import(0x0045_39e8));
            if empty(cut.as_ptr()) != 0 {
                return 0;
            }
        } else {
            copy(cut.as_mut_ptr(), scr.as_ptr());
        }
        let w = scr[2] - scr[0];
        let h = scr[3] - scr[1];
        let mut dst: [i32; 4] = [0, 0, w, h];
        if tmp.is_null() || w > rd::<i32>(tmp, 0x14) || h > rd::<i32>(tmp, 0x18) {
            return 0;
        }
        let img: *mut u8 = rd(this, 0x84);
        let dds: *mut u8 = rd(img, 8);
        let lost: unsafe extern "system" fn(*mut u8) -> i32 = transmute(vfn(dds, 0x60));
        if lost(dds) != 0 && orig::thiscall0(0x0041_c6e0, rd(this, 0x84)) != 0 {
            return 0;
        }
        let tdds: *mut u8 = rd(tmp, 8);
        let blt: unsafe extern "system" fn(*mut u8, *const i32, u32, *const i32, u32, *mut u32) -> i32 = transmute(vfn(tdds, 0x14));
        let img: *const u8 = rd(this, 0x84);
        blt(tdds, dst.as_ptr(), rd(img, 8), src.as_ptr(), 0x0100_0000, core::ptr::null_mut());
        dst[0] += cut[0] - scr[0];
        dst[1] += cut[1] - scr[1];
        dst[2] += cut[2] - scr[2];
        dst[3] += cut[3] - scr[3];
        if to_view != 0 {
            let mut fx = [0u32; 25];
            fx[0] = 0x64;
            let flags = (if rd::<u32>(this, 0x7c) != 0 { 2 } else { 0 }) | (if rd::<u32>(this, 0x80) != 0 { 4 } else { 0 });
            fx[1] = flags;
            let view: *const u8 = rd(this, 0x8c);
            let back: *const u8 = rd(view, 8);
            let vdds: *mut u8 = rd(back, 8);
            if flags != 0 {
                let offset: unsafe extern "system" fn(*mut i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a18));
                if rd::<u32>(this, 0x7c) != 0 {
                    offset(dst.as_mut_ptr(), scr[2] - dst[2] - dst[0] - scr[0], 0);
                }
                if rd::<u32>(this, 0x80) != 0 {
                    offset(dst.as_mut_ptr(), 0, scr[3] - dst[3] - dst[1] - scr[1]);
                }
                let vblt: unsafe extern "system" fn(*mut u8, *const i32, u32, *const i32, u32, *mut u32) -> i32 = transmute(vfn(vdds, 0x14));
                vblt(vdds, cut.as_ptr(), rd(tmp, 8), dst.as_ptr(), 0x0100_8800, fx.as_mut_ptr());
                return 1;
            }
            let fast: unsafe extern "system" fn(*mut u8, i32, i32, u32, *const i32, u32) -> i32 = transmute(vfn(vdds, 0x1c));
            if fast(vdds, cut[0], cut[1], rd(tmp, 8), dst.as_ptr(), 0x11) != 0 {
                let mut fx2 = [0u32; 25];
                fx2[0] = 0x64;
                let view: *const u8 = rd(this, 0x8c);
                let back: *const u8 = rd(view, 8);
                let vdds: *mut u8 = rd(back, 8);
                let vblt: unsafe extern "system" fn(*mut u8, *const i32, u32, *const i32, u32, *mut u32) -> i32 = transmute(vfn(vdds, 0x14));
                if vblt(vdds, cut.as_ptr(), rd(tmp, 8), dst.as_ptr(), 0x0100_8000, fx2.as_mut_ptr()) != 0 {
                    return 0;
                }
            }
            return 1;
        }
        let saved: u32 = rd(this, 0x84);
        wr(this, 0x84, tmp as u32);
        orig::thiscall3(0x0041_8430, this, dst.as_mut_ptr() as u32, cut[0] as u32, cut[1] as u32);
        wr(this, 0x84, saved);
    }
    1
}

/// 0x00411390 (thiscall, ret 12): fills the scope view's sprite list (field_24) with
/// what the hunter (field_28 -> +0x9c) can see: every animal or object within range
/// (field_68) gets a 0x100-byte scaled sprite (0x4170e0, image by kind, depth = distance
/// * 100) placed by 0x411770 from its bearing and distance (at least field_58, kept in
/// field_78), centred on its scaled frame and wrapped around 2560; all are drawn once
/// (vfn 0x6c) and marked; while aiming (0x40b5e0) the crosshair sprite (image 3) is
/// added on top in field_20.
pub unsafe extern "thiscall" fn fill_scope_view(this: *mut u8, d: *mut u8, bank: *mut u8, layer: u32) {
    unsafe {
        orig::thiscall0(0x0041_6e90, rd(this, 0x24));
        let w: *const u8 = rd(this, 0x28);
        let h: *const u8 = rd(w, 0x9c);
        wr(this, 0x38, rd::<f64>(h, 0x10));
        wr(this, 0x40, rd::<f64>(h, 0x18));
        let new_sprite = |z: i32, img: u32| -> *mut u8 {
            let m = orig::cdecl1(0x0043_31a5, 0x100) as *mut u8;
            if m.is_null() {
                return m;
            }
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, i32, *mut u8, u32, u32) -> *mut u8 = transmute(0x0041_70e0usize);
            f(m, 0, 0, z, bank, img, rd(bank, 0x10))
        };
        let mut img: u32 = 0;
        let mut o = orig::thiscall0(0x0040_b930, rd(this, 0x28)) as *const u8;
        while !o.is_null() {
            let dx = rd::<f64>(this, 0x38) - rd::<f64>(o, 0x10);
            let dy = rd::<f64>(this, 0x40) - rd::<f64>(o, 0x18);
            let dist = (dx * dx + dy * dy).sqrt();
            if !(dist >= rd::<f64>(this, 0x68)) {
                let min: f64 = rd(this, 0x58);
                if !(dist >= min) {
                    wr(this, 0x78, min);
                } else {
                    wr(this, 0x78, dist);
                }
                let ang = x87_atan2(rd::<f64>(o, 0x18) - rd::<f64>(this, 0x40), rd::<f64>(o, 0x10) - rd::<f64>(this, 0x38));
                img = match rd::<u32>(o, 0x28) {
                    0 => 9,
                    1 => 0xa,
                    2 => 0xb,
                    3 => 0xc,
                    4 => 0xd,
                    5 => 0,
                    6 => 1,
                    7 => 2,
                    8 => 4,
                    9 | 10 => 5,
                    14 | 15 => 8,
                    _ => img,
                };
                let mut scale = 0f64;
                let mut pt = [0i32; 2];
                let place: unsafe extern "thiscall" fn(*mut u8, f64, f64, *mut f64, *mut i32) = transmute(0x0041_1770usize);
                place(this, ang, rd(this, 0x78), &mut scale, pt.as_mut_ptr());
                let s = new_sprite(ftol(dist * *(0x0044_1d70usize as *const f64)), img);
                let fw = {
                    let fr: *const i32 = rd(s, 0x74);
                    if fr.is_null() { 0 } else { *fr.add(3) - *fr.add(1) }
                };
                let x = pt[0] + ftol((fw as f64 * scale - *(0x0044_1d78usize as *const f64)) * *(0x0044_1d80usize as *const f64));
                pt[0] = if x < 0 { x + 0xa00 } else { x };
                let fh = {
                    let fr: *const i32 = rd(s, 0x74);
                    if fr.is_null() { 0 } else { *fr.add(4) - *fr.add(2) }
                };
                pt[1] -= ftol(fh as f64 * scale - *(0x0044_1d80usize as *const f64));
                place_scaled(s, pt[0], pt[1]);
                orig::thiscall2(0x0041_7c60, s, layer, rd(d, 0x2f0));
                wr(s, 0xdc, 1u32);
                set_scale(s, scale);
                wr(s, 0xd4, 0u32);
                add_sprite_sorted(rd(this, 0x24), s);
            }
            o = orig::thiscall0(0x0040_b950, rd(this, 0x28)) as *const u8;
        }
        let list: *const u8 = rd(this, 0x24);
        let mut node: *const u8 = rd(list, 8);
        while !node.is_null() {
            let s: *mut u8 = rd(node, 8);
            node = rd(node, 4);
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32) -> u32 = transmute(vfn(s, 0x6c));
            f(s, 0, rd(d, 0x2ec), 0);
            wr(s, 0xd8, 1u32);
        }
        let w: *const u8 = rd(this, 0x28);
        if orig::thiscall0(0x0040_b5e0, rd(w, 0x9c)) != 0 {
            let s = new_sprite(-1, 3);
            wr(this, 0x20, s as u32);
            orig::thiscall2(0x0041_7c60, s, layer, rd(d, 0x2f0));
            let s: *mut u8 = rd(this, 0x20);
            wr(s, 0xdc, 1u32);
            wr(s, 0xd4, 0u32);
            add_sprite_sorted(rd(this, 0x24), rd(this, 0x20));
            let s: *mut u8 = rd(this, 0x20);
            let f84: unsafe extern "thiscall" fn(*mut u8) -> u32 = transmute(vfn(s, 0x84));
            f84(s);
            let s: *mut u8 = rd(this, 0x20);
            wr(s, 0xd8, 1u32);
        }
    }
}

// --- batch 80 --------------------------------------------------------------------------

/// 0x00407910 (thiscall): plays the area's ambient sounds at most every 5 seconds:
/// a set of background calls (0x407d30) picked by the area (field_20 = 0x8b, 0x8d,
/// 0xaa or 0xab), then starts the looping wind track (0xb4, or 0xb5 for 0xaa) at
/// volume -1250 the first time (field_12c) or reads its volume back afterwards.
/// Returns what the original leaves in eax.
pub unsafe extern "thiscall" fn play_area_ambience(this: *mut u8) -> u32 {
    unsafe {
        let tick: unsafe extern "system" fn() -> u32 = transmute(orig::import(0x0045_3864));
        let diff = tick().wrapping_sub(rd(this, 0x188));
        if diff <= 5000 {
            return diff;
        }
        wr(this, 0x188, tick());
        let area: u32 = rd(this, 0x20);
        let (calls, track): (&[(u32, u32)], u32) = match area {
            0x8b => (&[(0xab, 0xf), (0xad, 0xf), (0xae, 0xf), (0xaf, 0xf), (0x9a, 0xa), (0xb2, 0xf), (0xaf, 0xf), (0xac, 0xf), (0xb3, 0xf), (0xf2, 3)], 0xb4),
            0x8d => (&[(0xab, 0x19), (0xac, 0x19), (0xb0, 0x19), (0xb1, 0x19), (0xf2, 3)], 0xb4),
            0xaa => (&[(0xad, 0x19), (0xae, 0x19), (0xaf, 0x19), (0xf2, 3)], 0xb5),
            0xab => (&[(0x9a, 0xa), (0xb2, 0x19), (0xaf, 0x19), (0xac, 0x19), (0xb3, 0x19), (0xf2, 3)], 0xb4),
            _ => return area.wrapping_sub(0x8b),
        };
        for &(snd, vol) in calls {
            orig::thiscall4(0x0040_7d30, this, snd, vol, 0, 0);
        }
        if rd::<u32>(this, 0x12c) == 0 {
            wr(this, 0x12c, 1u32);
            orig::thiscall2(0x0041_92a0, rd(this, 0x128), track, 0xffff_fb1e);
            return orig::thiscall2(0x0041_9030, rd(this, 0x128), track, 1);
        }
        let mut vol: u32 = 0;
        orig::thiscall2(0x0041_93c0, rd(this, 0x128), track, &mut vol as *mut u32 as u32);
        if crt_rand() % 2 != 0 { vol.wrapping_sub(0x32) } else { vol.wrapping_add(0x32) }
    }
}

/// 0x00404f70 (thiscall): picks the deer's facing (field_80, 0..7) from the angle
/// between its velocity (+0x20) and the line from the hunter to it: straight away is
/// 6, the sides by the sign of the cross product (5/7, 4/0, 3/1) and 2 when it faces
/// the hunter. The thresholds are wider within 500 units, and a deer already facing
/// a neighbouring way (field_80 / field_7c) keeps it until a tighter threshold.
pub unsafe extern "thiscall" fn deer_pick_facing(this: *mut u8) {
    unsafe {
        let mut db = [0u32; 8];
        let d = vec_new(&mut db, 0.0, 0.0);
        let mut vb = [0u32; 8];
        let v = vec_new(&mut vb, 0.0, 0.0);
        let w: *const u8 = rd(this, 0x58);
        let h: *const u8 = rd(w, 0x9c);
        wr(d, 8, rd::<f64>(this, 0x10) - rd::<f64>(h, 0x10));
        wr(d, 0x10, rd::<f64>(this, 0x18) - rd::<f64>(h, 0x18));
        let assign: unsafe extern "thiscall" fn(*mut u8, *mut u8, *mut u8) -> *mut u8 = transmute(0x0040_4b10usize);
        let mut tb = [0u32; 8];
        let t = tb.as_mut_ptr() as *mut u8;
        assign(v, t, this.add(0x20));
        vec_drop(t);
        let vx: f64 = rd(v, 8);
        let vy: f64 = rd(v, 0x10);
        let zero = |x: f64| x == 0.0 || x.is_nan();
        if !(zero(vx) && zero(vy)) {
            let dx: f64 = rd(d, 8);
            let dy: f64 = rd(d, 0x10);
            let dist = (dx * dx + dy * dy).sqrt();
            let cos = (vx * dx + vy * dy) / ((vx * vx + vy * vy).sqrt() * dist);
            let cross = vy * dx - vx * dy > 0.0;
            let f80: u32 = rd(this, 0x80);
            let f7c: u32 = rd(this, 0x7c);
            let was = |a: u32, b: u32| f80 == a || f80 == b || f7c == a || f7c == b;
            // (front, side, back-side, rear) thresholds and the hold thresholds.
            let (t1, t2, t3, t4, h2, h3, h4, h5): (usize, usize, usize, usize, usize, usize, usize, usize) = if !(dist >= *(0x0044_1480usize as *const f64)) {
                (0x0044_1488, 0x0044_1490, 0x0044_14a0, 0x0044_14b0, 0x0044_1498, 0x0044_14a8, 0x0044_14b8, 0x0044_14c0)
            } else {
                (0x0044_1448, 0x0044_14c8, 0x0044_14d8, 0x0044_14e8, 0x0044_14d0, 0x0044_14e0, 0x0044_14f0, 0x0044_14f8)
            };
            let c = |a: usize| *(a as *const f64);
            let new = if cos >= c(t1) {
                Some(6)
            } else if cos >= c(t2) {
                if was(6, 6) && cos > c(h2) { None } else { Some(if cross { 5 } else { 7 }) }
            } else if cos >= c(t3) {
                if was(7, 5) && cos > c(h3) { None } else { Some(if cross { 4 } else { 0 }) }
            } else if cos >= c(t4) {
                if was(0, 4) && cos > c(h4) { None } else { Some(if cross { 3 } else { 1 }) }
            } else if was(1, 3) && cos > c(h5) {
                None
            } else {
                Some(2)
            };
            if let Some(f) = new {
                wr(this, 0x80, f as u32);
            }
        }
        vec_drop(v);
        vec_drop(d);
    }
}

// --- batch 81 --------------------------------------------------------------------------

/// 0x004088e0 (thiscall): builds the hunt screen's side buttons: five pictures from bank
/// field_a8 at x 98 (images 0x17, 0xb, 0x1a, 0xd, 0xc at y 190, 238, 287, 336, 386) on
/// the front layer, each wrapped in a kind-6 button with the same id (press sound 0x8d,
/// release 0x8c) kept in field_138, 134, 140, 144, 148 and added to the list at +0xfc.
pub unsafe extern "thiscall" fn build_hunt_side_buttons(this: *mut u8) -> u32 {
    unsafe {
        for (y, img, field) in [(0xbeu32, 0x17u32, 0x138usize), (0xee, 0xb, 0x134), (0x11f, 0x1a, 0x140), (0x150, 0xd, 0x144), (0x182, 0xc, 0x148)] {
            let m = orig::cdecl1(0x0043_31a5, 0xf4) as *mut u8;
            let s = if m.is_null() {
                m
            } else {
                let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32, u32) -> *mut u8 = transmute(0x0041_7ad0usize);
                f(m, 0x62, y, 0, rd(this, 0xa8), img, rd(this, 0x124))
            };
            let d: *const u8 = rd(this, 0x80);
            orig::thiscall2(0x0041_7c60, s, rd(d, 0x2e4), rd(this, 0x118));
            let m = orig::cdecl1(0x0043_31a5, 0x7c) as *mut u8;
            let b = if m.is_null() {
                m
            } else {
                let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut u8, u32, u32, u32, u32) -> *mut u8 = transmute(0x0041_b300usize);
                f(m, rd(this, 0x80), 6, s, rd(this, 0x6c), img, rd(this, 0x128), 0)
            };
            wr(this, field, b as u32);
            orig::thiscall2(0x0041_b4e0, b, 8, 0x8d);
            orig::thiscall2(0x0041_b4e0, rd(this, field), 4, 0x8c);
            orig::thiscall1(0x0043_18a8, this.add(0xfc), rd(this, field));
        }
    }
    1
}

/// Sets a button's state picture (vfn 0xc8).
unsafe fn button_state(this: *mut u8, s: u32) {
    unsafe {
        let f: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(this, 0xc8));
        f(this, s);
    }
}

/// The button's parent window (field_20, else GetParent) as a CWnd.
unsafe fn button_parent(this: *mut u8) -> *const u8 {
    unsafe {
        let mut h: u32 = rd(this, 0x20);
        if h == 0 {
            let gp: unsafe extern "system" fn(u32) -> u32 = transmute(orig::import(0x0045_3a4c));
            h = gp(rd(this, 0x1c));
        }
        let from: unsafe extern "system" fn(u32) -> *const u8 = transmute(0x0043_364busize);
        from(h)
    }
}

/// Fills the button's NMHDR (+0x5c: hwnd, id, `code`).
unsafe fn button_nmhdr(this: *mut u8, code: i32) {
    unsafe {
        wr(this, 0x5c, rd::<u32>(this, 0x1c));
        wr(this, 0x60, orig::thiscall0(0x0043_5cff, this));
        wr(this, 0x64, code);
    }
}

/// Sends the button's NMHDR to its parent as WM_NOTIFY.
unsafe fn button_send_notify(this: *mut u8) {
    unsafe {
        let p = button_parent(this);
        let id = orig::thiscall0(0x0043_5cff, this);
        let send: unsafe extern "system" fn(u32, u32, u32, *mut u8) -> i32 = transmute(orig::import(0x0045_3a50));
        send(rd(p, 0x1c), 0x4e, id, this.add(0x5c));
    }
}

/// Posts a key message on to the button's parent.
unsafe fn button_pass_key(this: *mut u8, msg: u32, w: u32, l: u32) {
    unsafe {
        let p = button_parent(this);
        let post: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a10));
        post(rd(p, 0x1c), msg, w, l);
    }
}

/// 0x0041b840 (thiscall, ret 12): the picture button's window procedure. Paint and
/// erase are handled by 0x41b6f0; hover (mouse move with 0x41bcd0 hit test, focus) lights
/// the button and notifies the parent with -7, leaving notifies -8; left click presses
/// (field_50) and release sends -2 (NM_CLICK); Return/Space do the same from the keyboard
/// (kind 8 toggles, kind 4 presses), Tab/Shift/Esc go to the parent; the rest goes to
/// the default handler.
pub unsafe extern "thiscall" fn button_wndproc(this: *mut u8, msg: u32, w: u32, l: u32) -> u32 {
    unsafe {
        let action_key = |w: u32| w == 0xd || w == 0x20;
        let pass_key = |w: u32| w == 9 || w == 0x10 || w == 0x1b;
        let hover = |this: *mut u8, pressed: bool| {
            if pressed {
                if rd::<u32>(this, 0x50) != 0 {
                    button_state(this, 8);
                }
            } else {
                button_state(this, 4);
            }
            button_nmhdr(this, -7);
            button_send_notify(this);
            wr(this, 0x54, 1u32);
        };
        let leave = |this: *mut u8| {
            wr(this, 0x54, 0u32);
            button_nmhdr(this, -8);
            button_send_notify(this);
            button_state(this, 2);
        };
        match msg {
            0xf => {
                orig::thiscall1(0x0041_b6f0, this, 0);
                let mut rc = [0i32; 4];
                let get: unsafe extern "system" fn(u32, *mut i32, i32) -> i32 = transmute(orig::import(0x0045_3a34));
                if get(rd(this, 0x1c), rc.as_mut_ptr(), 0) != 0 {
                    let val: unsafe extern "system" fn(u32, *const i32) -> i32 = transmute(orig::import(0x0045_3a38));
                    val(rd(this, 0x1c), rc.as_ptr());
                }
                return 0;
            }
            7 => hover(this, false),
            8 => leave(this),
            0x14 => return 1,
            0x87 => return 0x2002,
            0x100 | 0x101 if w == 2 => return 0,
            0x100 if action_key(w) => {
                if rd::<u32>(this, 0x3c) == 4 {
                    button_state(this, 8);
                } else {
                    button_pass_key(this, 0x100, w, l);
                }
                return 0;
            }
            0x100 if pass_key(w) => {
                button_pass_key(this, 0x100, w, l);
                return 0;
            }
            0x101 if action_key(w) => {
                if rd::<u32>(this, 0x3c) == 8 {
                    if rd::<u32>(this, 0x50) != 0 {
                        return 0;
                    }
                    button_state(this, if rd::<u32>(this, 0x54) != 0 { 4 } else { 2 });
                    button_nmhdr(this, -2);
                    button_send_notify(this);
                } else {
                    button_pass_key(this, 0x101, w, l);
                }
                return 0;
            }
            0x101 if pass_key(w) => {
                button_pass_key(this, 0x101, w, l);
                return 0;
            }
            0x200 => {
                if orig::thiscall2(0x0041_bcd0, this, l & 0xffff, l >> 16) != 0 {
                    if rd::<u32>(this, 0x54) == 0 {
                        hover(this, (w & 1) != 0);
                    }
                } else if rd::<u32>(this, 0x54) != 0 {
                    leave(this);
                }
            }
            0x201 => {
                if rd::<u32>(this, 0x54) != 0 {
                    button_state(this, 8);
                    wr(this, 0x50, 1u32);
                }
            }
            0x202 => {
                if rd::<u32>(this, 0x50) != 0 && rd::<u32>(this, 0x54) != 0 {
                    wr(this, 0x50, 0u32);
                    wr(this, 0x5c, rd::<u32>(this, 0x1c));
                    wr(this, 0x60, orig::thiscall0(0x0043_5cff, this));
                    wr(this, 0x64, -2i32);
                    button_state(this, 4);
                    button_send_notify(this);
                }
            }
            0x204 => return 0,
            _ => {}
        }
        orig::thiscall3(0x0043_4576, this, msg, w, l)
    }
}

// --- batch 82 --------------------------------------------------------------------------

/// 0x00412ee0 (thiscall): opens the binoculars/scope look screen: loads the frame art
/// from map4.dll resource 0x81 once (field_58), makes its surface (field_54) and the
/// view area (field_68), shows the backdrop, then places six alternating sprites (images
/// 3 and 2) along an arc at distances 700..200, adds them to the scene list and redraws
/// the 640x425 view. 0 when the art cannot be loaded.
pub unsafe extern "thiscall" fn open_look_screen(this: *mut u8) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x58) == 0 {
            let load: unsafe extern "system" fn(*const u8) -> u32 = transmute(orig::import(0x0045_386c));
            let h = load(0x0044_b1d4usize as *const u8);
            if h == 0 {
                return 0;
            }
            let m = orig::cdecl1(0x0043_31a5, 8) as *mut u8;
            let o = if m.is_null() { m } else { orig::thiscall0(0x0041_c750, m) as *mut u8 };
            wr(this, 0x58, o as u32);
            if orig::thiscall2(0x0041_c7f0, o, 0x81, h) == 0 {
                return 0;
            }
            let free: unsafe extern "system" fn(u32) -> i32 = transmute(orig::import(0x0045_3868));
            free(h);
        }
        let g: *mut u8 = rd(this, 0x40);
        orig::thiscall1(0x0041_1340, rd(g, 0xc), 4);
        if rd::<u32>(this, 0x54) == 0 {
            let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
            let o = if m.is_null() { m } else { orig::thiscall0(0x0041_be20, m) as *mut u8 };
            wr(this, 0x54, o as u32);
            let g: *const u8 = rd(this, 0x40);
            if orig::thiscall3(0x0041_c260, o, rd(g, 0x80), rd(this, 0x58), 1) == 0 {
                return 0;
            }
        }
        let g: *mut u8 = rd(this, 0x40);
        let mut rc: [i32; 4] = [0, 0, 0x280, 0x1a9];
        let d: *const u8 = rd(g, 0x80);
        let f: unsafe extern "thiscall" fn(u32, u32, u32, *mut i32, u32, u32) -> u32 = transmute(0x0041_9af0usize);
        f(rd(g, 0x118), rd(this, 0x54), rd(d, 0x2e8), rc.as_mut_ptr(), 0, 0);
        let g: *mut u8 = rd(this, 0x40);
        wr(rd::<*mut u8>(g, 0x118), 0x5c, 1u32);
        if rd::<u32>(this, 0x68) == 0 {
            let m = orig::cdecl1(0x0043_31a5, 0x28) as *mut u8;
            let o = if m.is_null() {
                m
            } else {
                rc = [0x83, 0x50, 0x212, 0xf0];
                orig::thiscall3(0x0041_5f10, m, rd(this, 0x40), rd(this, 0x64), rc.as_mut_ptr() as u32) as *mut u8
            };
            wr(this, 0x68, o as u32);
        }
        let mut obj = [0u32; 8];
        let op = obj.as_mut_ptr() as *mut u8;
        orig::thiscall0(0x0041_eda0, op);
        let g: *mut u8 = rd(this, 0x40);
        orig::thiscall1(0x0041_ef00, op, rd(g, 0x120));
        orig::thiscall0(0x0040_7590, rd(this, 0x40));
        let g: *mut u8 = rd(this, 0x40);
        orig::thiscall1(0x0041_d200, rd(g, 0x80), op as u32);
        let mut ang: f64 = 1.0;
        let mut dist: f64 = 700.0;
        let mut scale: f64 = 1.0;
        let mut pt = [0i32; 2];
        let k = |a: usize| *(a as *const f64);
        for i in 0..6u32 {
            let g: *mut u8 = rd(this, 0x40);
            let place: unsafe extern "thiscall" fn(*mut u8, f64, f64, *mut f64, *mut i32) = transmute(0x0041_1770usize);
            place(rd(g, 0xc), ang, dist, &mut scale, pt.as_mut_ptr());
            let img = (!i & 1) | 2;
            let m = orig::cdecl1(0x0043_31a5, 0x100) as *mut u8;
            let s = if m.is_null() {
                m
            } else {
                let g: *const u8 = rd(this, 0x40);
                let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, i32, u32, u32, u32) -> *mut u8 = transmute(0x0041_70e0usize);
                f(m, 0, 0, ftol(dist * k(0x0044_1f80)), rd(g, 0xa4), img, rd(g, 0x120))
            };
            let fr: *const i32 = rd(s, 0x74);
            let fw = if fr.is_null() { 0 } else { *fr.add(3) - *fr.add(1) };
            let x = pt[0] - fw / 2;
            pt[0] = if x < 0 { x + 0xa00 } else { x };
            let fr: *const i32 = rd(s, 0x74);
            let fh = if fr.is_null() { 0 } else { *fr.add(4) - *fr.add(2) };
            pt[1] -= ftol(fh as f64 * scale);
            place_scaled(s, pt[0], pt[1]);
            let g: *const u8 = rd(this, 0x40);
            let d: *const u8 = rd(g, 0x80);
            orig::thiscall2(0x0041_7c60, s, rd(this, 0x54), rd(d, 0x2f0));
            wr(s, 0xdc, 1u32);
            set_scale(s, scale);
            wr(s, 0xd4, 0u32);
            let g: *mut u8 = rd(this, 0x40);
            add_sprite_sorted(g.add(0xac), s);
            let g: *const u8 = rd(this, 0x40);
            let d: *const u8 = rd(g, 0x80);
            let draw: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32) -> u32 = transmute(vfn(s, 0x6c));
            draw(s, 0, rd(d, 0x2ec), 0);
            wr(s, 0xd8, 1u32);
            ang -= k(0x0044_1f90) - i as f64 * k(0x0044_1f88);
            dist -= k(0x0044_1f80);
        }
        let g: *mut u8 = rd(this, 0x40);
        wr(g, 0xd0, rd::<u32>(g, 0x80));
        let layer: *mut u8 = rd(g, 0x118);
        let f14: unsafe extern "thiscall" fn(*mut u8, *mut u8) -> u32 = transmute(vfn(layer, 0x14));
        f14(layer, g.add(0xc8));
        let g: *mut u8 = rd(this, 0x40);
        let v = g.add(0xc8);
        rc = [0, 0, 0x280, 0x1a9];
        let f14: unsafe extern "thiscall" fn(*mut u8, u32, u32, *mut i32, u32) -> u32 = transmute(vfn(v, 0x14));
        f14(v, 0, 4, rc.as_mut_ptr(), 0);
        orig::thiscall0(0x0041_ee10, op);
    }
    1
}

/// The cheat word a map key is matched against (DHBAMBI, DHSTEALTH, DHDOEINHEAT).
unsafe fn cheat_word(n: u32) -> &'static [u8] {
    unsafe {
        match n {
            0 => core::slice::from_raw_parts(0x0044_b2e8usize as *const u8, 8),
            1 => core::slice::from_raw_parts(0x0044_b2dcusize as *const u8, 10),
            _ => core::slice::from_raw_parts(0x0044_b29cusize as *const u8, 12),
        }
    }
}

/// 0x00410020 (thiscall, ret 12): the map screen's window procedure. Before the screen
/// is up (field_3c) everything goes to the default handler. Enter walks to the cursor
/// (or starts the hunt), Esc backs out of the walk (or leaves the map), F10 saves a
/// screenshot, the bottom bar's buttons notify via WM_NOTIFY (ids 0xe hunt, 0x12 leave,
/// 0x18 the trophy room), the mouse drives the hunter marker, and typed letters are
/// matched against the three cheat words (DHBAMBI toggles the trophy deer flag,
/// DHSTEALTH and DHDOEINHEAT the hunter's options), each toggle marking the game dirty.
pub unsafe extern "thiscall" fn map_wndproc(this: *mut u8, msg: u32, w: u32, l: u32) -> u32 {
    unsafe {
        let def = |this: *mut u8, msg: u32, w: u32, l: u32| -> u32 {
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32) -> u32 = transmute(vfn(this, 0xa8));
            f(this, msg, w, l)
        };
        GAME.store(rd::<u32>(this, 0x40) as usize, core::sync::atomic::Ordering::Relaxed);
        if rd::<u32>(this, 0x3c) == 0 {
            return def(this, msg, w, l);
        }
        let up = |c: u32| orig::cdecl1(0x0042_2a20, (c as u8 as i8) as i32 as u32);
        let walking = rd::<u32>(this, 0x68) != 0;
        match msg {
            0xf => {
                let mut rc = [0i32; 4];
                let get: unsafe extern "system" fn(u32, *mut i32, i32) -> i32 = transmute(orig::import(0x0045_3a34));
                if get(rd(this, 0x1c), rc.as_mut_ptr(), 0) != 0 {
                    let val: unsafe extern "system" fn(u32, *const i32) -> i32 = transmute(orig::import(0x0045_3a38));
                    val(rd(this, 0x1c), rc.as_ptr());
                }
                return 0;
            }
            0x14 => return 1,
            0x1c => {
                let send: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a50));
                let p: *const u8 = rd(this, 0x44);
                send(rd(p, 0x1c), 0x1c, w, l);
                return 0;
            }
            0x4e => {
                if l != 0 && rd::<i32>(l as *const u8, 8) == -2 {
                    match w {
                        0xe => {
                            orig::thiscall1(0x0040_6b50, rd(this, 0x40), 0xb);
                        }
                        0x12 => {
                            orig::thiscall1(0x0040_6b50, rd(this, 0x40), 4);
                        }
                        0x18 => {
                            orig::thiscall0(0x0040_a620, rd(this, 0x40));
                        }
                        _ => {}
                    }
                }
            }
            0x100 => {
                if w == 0xd {
                    if walking {
                        let mut pt = [0i32; 2];
                        let cur: unsafe extern "system" fn(*mut i32) -> i32 = transmute(orig::import(0x0045_3a14));
                        cur(pt.as_mut_ptr());
                        walk_to_map_point(this, pt[0], pt[1]);
                    } else {
                        orig::thiscall1(0x0040_6b50, rd(this, 0x40), 0xb);
                    }
                } else if w == 0x1b {
                    if walking {
                        orig::thiscall0(0x0040_ff10, this);
                    } else {
                        orig::thiscall1(0x0040_6b50, rd(this, 0x40), 4);
                    }
                }
            }
            0x102 => {
                let c = up(w);
                if rd::<u32>(this, 0x80) == 2 {
                    if c == cheat_word(0)[2] as i8 as i32 as u32 {
                        wr(this, 0x84, 0u32);
                    } else if up(w) == cheat_word(1)[2] as i8 as i32 as u32 {
                        wr(this, 0x84, 1u32);
                    } else if up(w) == cheat_word(2)[2] as i8 as i32 as u32 {
                        wr(this, 0x84, 2u32);
                    } else {
                        wr(this, 0x84, 0u32);
                        wr(this, 0x80, 0u32);
                        return def(this, msg, w, l);
                    }
                }
                let which: u32 = rd(this, 0x84);
                if which <= 2 {
                    let idx: u32 = rd(this, 0x80);
                    let word = cheat_word(which);
                    let len = [7u32, 9, 0xb][which as usize];
                    if up(w) != *word.as_ptr().add(idx as usize) as i8 as i32 as u32 {
                        wr(this, 0x80, 0u32);
                    } else {
                        wr(this, 0x80, idx + 1);
                        if idx + 1 >= len {
                            wr(this, 0x80, 0u32);
                            let g: *const u8 = rd(this, 0x40);
                            let (obj, off): (*mut u8, usize) = match which {
                                0 => (rd(g, 4), 0xdc),
                                1 => (rd(g, 8), 0xc4),
                                _ => (rd(g, 8), 0xc0),
                            };
                            wr(obj, off, (rd::<u32>(obj, off) == 0) as u32);
                            wr(rd::<*mut u8>(this, 0x40), 0x1ac, 1u32);
                        }
                    }
                }
            }
            0x104 => {
                if w == 0x79 {
                    orig::thiscall4(0x0040_6410, rd(this, 0x40), rd(this, 0x1c), 0x104, 0x79, l);
                }
            }
            0x200 => {
                if walking {
                    orig::thiscall2(0x0040_fb40, this, l & 0xffff, l >> 16);
                }
            }
            0x201 => {
                if rd::<u32>(this, 0x40) != 0 {
                    if walking {
                        walk_to_map_point(this, (l & 0xffff) as i32, (l >> 16) as i32);
                    } else {
                        orig::thiscall2(0x0040_fa00, this, l & 0xffff, l >> 16);
                    }
                }
            }
            0x204 => {
                if walking {
                    orig::thiscall0(0x0040_ff10, this);
                }
            }
            _ => {}
        }
        def(this, msg, w, l)
    }
}

// --- batch 83 --------------------------------------------------------------------------

/// The main window's HWND (game field_6c), or 0.
unsafe fn main_hwnd(this: *const u8) -> u32 {
    unsafe {
        let w: *const u8 = rd(this, 0x6c);
        if w.is_null() { 0 } else { rd(w, 0x1c) }
    }
}

/// 0x00406410 (thiscall, ret 16): the game's main window procedure (hwnd, msg, w, l).
/// Quits help and sound on destroy; keeps focus on the hunt (state 4); pauses (state
/// 0xf) and resumes on app (de)activation; routes button notifications (-2 clicks on
/// the hunt bar: 0xb options, 0xc quit, 0xd trophy room, 0x17 start the hunt, 0x1a
/// help; -7 hover moves focus); Esc/Space/any key step the screens; F10 saves a
/// screenshot; the rest goes to the main window's default handler (0x40a800).
pub unsafe extern "thiscall" fn main_wndproc(this: *mut u8, _hwnd: u32, msg: u32, w: u32, l: u32) -> u32 {
    unsafe {
        let go = |this: *mut u8, s: u32| {
            orig::thiscall1(0x0040_6b50, this, s);
        };
        let send: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a50));
        let state: u32 = rd(this, 0x18);
        match msg {
            2 => {
                let help: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a2c));
                help(main_hwnd(this), 0x0044_b120, 2, 0);
                orig::thiscall1(0x0041_9190, rd(this, 0x128), 0);
                orig::thiscall0(0x0040_6120, this);
                let quit: unsafe extern "system" fn(i32) = transmute(orig::import(0x0045_3a30));
                quit(0);
            }
            7 if state == 4 => {
                send(w, 8, main_hwnd(this), 0);
                return 0;
            }
            8 if state == 4 => return 0,
            0xf => {
                let mut rc = [0i32; 4];
                let get: unsafe extern "system" fn(u32, *mut i32, i32) -> i32 = transmute(orig::import(0x0045_3a34));
                if get(main_hwnd(this), rc.as_mut_ptr(), 0) != 0 {
                    let val: unsafe extern "system" fn(u32, *const i32) -> i32 = transmute(orig::import(0x0045_3a38));
                    val(main_hwnd(this), rc.as_ptr());
                }
                return 0;
            }
            0x14 => return 1,
            0x1c if !this.is_null() => {
                // Never paused, so nothing to resume either (it would blank the screen).
                if w != 0 && state >= 4 && state != 0xf && NO_PAUSE.load(core::sync::atomic::Ordering::Relaxed) {
                    return 0;
                }
                if w != 0 {
                    orig::thiscall1(0x0043_5daa, rd(this, 0x6c), 1);
                    let d: *mut u8 = rd(this, 0x80);
                    if !d.is_null() {
                        orig::thiscall0(0x0041_d570, d);
                    }
                    go(this, rd(this, 0x1c));
                    return 0;
                }
                if state == 0xf || NO_PAUSE.load(core::sync::atomic::Ordering::Relaxed) {
                    return 0;
                }
                wr(this, 0x1c, state);
                for f in [0x74usize, 0x78] {
                    let p: *const u8 = rd(this, f);
                    if !p.is_null() {
                        send(rd(p, 0x1c), 0x1c, 0, 0);
                    }
                }
                go(this, 0xf);
                let d: *mut u8 = rd(this, 0x80);
                if !d.is_null() {
                    orig::thiscall0(0x0041_d510, d);
                }
                orig::thiscall1(0x0043_5daa, rd(this, 0x6c), 6);
                return 0;
            }
            0x4e => {
                let nm = l as *const u8;
                if nm.is_null() {
                    return 0;
                }
                match rd::<i32>(nm, 8) {
                    -7 => {
                        if state == 4 {
                            let f: *const u8 = rd(this, 0x5c);
                            if !f.is_null() {
                                send(rd(f, 0x1c), 8, main_hwnd(this), 0);
                            }
                            let from: unsafe extern "system" fn(u32) -> u32 = transmute(0x0043_364busize);
                            wr(this, 0x5c, from(rd(nm, 0)));
                        }
                    }
                    -2 if state == 4 => match w {
                        0xb => go(this, 6),
                        0xc => go(this, 0xd),
                        0xd => {
                            orig::thiscall0(0x0040_a620, this);
                        }
                        0x17 => {
                            orig::thiscall0(0x0043_5e13, rd(this, 0x6c));
                            orig::thiscall0(0x0040_9660, this);
                            wr(this, 0x50, 1u32);
                            if orig::thiscall0(0x0040_9d90, this) == 1 {
                                let r = orig::thiscall0(0x0040_9ef0, this);
                                wr(this, 0x50, 0u32);
                                if r == 1 {
                                    orig::thiscall0(0x0040_a540, this);
                                    if rd::<u32>(this, 0x20) != 0x8b {
                                        wr(this, 0x1ac, 0u32);
                                        go(this, 7);
                                    } else {
                                        go(this, 0xa);
                                    }
                                    wr(this, 0x50, 0u32);
                                    return 0;
                                }
                            } else {
                                wr(this, 0x50, 0u32);
                            }
                            wr(this, 0x40, 0u32);
                            wr(this, 0x50, 0u32);
                        }
                        0x1a => go(this, 5),
                        _ => {}
                    },
                    -2 if state == 6 && w == 0 => go(this, 4),
                    _ => {}
                }
                return 0;
            }
            0x100 => {
                if w == 0x1b {
                    if state == 4 {
                        go(this, 0xd);
                    } else if state > 4 && state as i32 <= 7 {
                        go(this, 4);
                    }
                } else if w == 0x20 && state == 0xf {
                    go(this, 8);
                }
                match rd::<u32>(this, 0x18) {
                    0 => go(this, 1),
                    1 => go(this, 3),
                    _ => {}
                }
            }
            0x104 => {
                if w == 0x79 {
                    orig::thiscall0(0x0040_a0c0, this);
                }
            }
            0x200 => {
                if state == 4 {
                    let f: *const u8 = rd(this, 0x5c);
                    if !f.is_null() && rd::<u32>(this, 0x50) == 0 {
                        send(rd(f, 0x1c), 8, main_hwnd(this), 0);
                        wr(this, 0x5c, 0u32);
                    }
                } else if state == 6 {
                    let b: *const u8 = rd(this, 0x9c);
                    send(rd(b, 0x1c), 8, main_hwnd(this), 0);
                }
            }
            0x204 | 0x205 => return 0,
            _ => {}
        }
        if rd::<u32>(this, 0x6c) == 0 {
            return 1;
        }
        orig::thiscall3(0x0040_a800, rd(this, 0x6c), msg, w, l)
    }
}

// --- batch 84 --------------------------------------------------------------------------

/// 0x00413b70 (thiscall): resolves a shot in the practice scene. With the scope up
/// (field_48 -> +0x98 active) it hands over to 0x416210. Otherwise, once the shot is
/// fired (field_6c), a miss (shot index < 0, nothing hit) plays one of three ricochet
/// events (0xd7, 0xd8, 0xdb); a hit places an impact sprite at the shot point (scaled
/// by its distance, image 0 animated for kind 2, else image 1 centred), redraws it,
/// plays sound 0xa9, then checks the target boxes: the first three give event 0xd6,
/// the next three 0xd9 (each after a 250 ms pause), anything else a one-in-four 0xdc.
/// The shot record is then cleared.
pub unsafe extern "thiscall" fn resolve_practice_shot(this: *mut u8) {
    unsafe {
        if rd::<u32>(this, 0x3c) == 0 {
            return;
        }
        let a: *const u8 = rd(this, 0x48);
        if rd::<u32>(rd::<*const u8>(a, 0x98), 0x7c) != 0 && rd::<u32>(this, 0x68) != 0 {
            orig::thiscall0(0x0041_6210, rd(this, 0x68));
            return;
        }
        if rd::<u32>(rd::<*const u8>(a, 0x94), 0x7c) == 0 || rd::<u32>(this, 0x6c) == 0 {
            return;
        }
        let g: *const u8 = rd(this, 0x40);
        let shot = orig::thiscall0(0x0040_b640, rd(g, 8)) as *mut u8;
        if rd::<i32>(shot, 0x88) < 0 {
            if rd::<u32>(shot, 0x80) == 0 {
                crt_rand();
                let ev = match crt_rand() % 3 {
                    0 => 0xd7,
                    1 => 0xd8,
                    _ => 0xdb,
                };
                orig::thiscall1(0x0040_7df0, rd(this, 0x40), ev);
                wr(this, 0x6c, 0u32);
            }
            return;
        }
        let dist = rd::<i32>(shot, 0x94) as f64;
        let px: i32 = rd(shot, 0x8c);
        let py: i32 = rd(shot, 0x90);
        let mut scale: f64 = 1.0;
        let mut out = [0i32; 2];
        let g: *const u8 = rd(this, 0x40);
        let place: unsafe extern "thiscall" fn(*mut u8, f64, f64, *mut f64, *mut i32) = transmute(0x0041_1770usize);
        place(rd(g, 0xc), 0.0, dist, &mut scale, out.as_mut_ptr());
        let g: *const u8 = rd(this, 0x40);
        let kind: u32 = rd(orig::thiscall0(0x0040_b640, rd(g, 8)) as *const u8, 0x34);
        let new_sprite = |img: u32| -> *mut u8 {
            let m = orig::cdecl1(0x0043_31a5, 0x100) as *mut u8;
            if m.is_null() {
                return m;
            }
            let g: *const u8 = rd(this, 0x40);
            let z = -1 - ftol(dist * *(0x0044_1fd0usize as *const f64));
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, i32, u32, u32, u32) -> *mut u8 = transmute(0x0041_70e0usize);
            f(m, 0, 0, z, rd(g, 0xa4), img, rd(g, 0x120))
        };
        let s;
        if kind == 2 {
            s = new_sprite(0);
            orig::thiscall1(0x0041_8130, s, 1);
            orig::thiscall2(0x0041_80d0, s, 6, 0x13);
        } else {
            s = new_sprite(1);
            let fr: *const i32 = rd(s, 0x74);
            let (w, h) = if fr.is_null() { (0, 0) } else { (*fr.add(3) - *fr.add(1), *fr.add(4) - *fr.add(2)) };
            orig::thiscall2(0x0041_80d0, s, (w >> 1) as u32, (h >> 1) as u32);
        }
        let g: *const u8 = rd(this, 0x40);
        let d: *const u8 = rd(g, 0x80);
        orig::thiscall2(0x0041_7c60, s, 0, rd(d, 0x2f0));
        wr(s, 0xdc, 1u32);
        wr(s, 0xd8, 1u32);
        set_scale(s, scale);
        orig::thiscall2(0x0041_73b0, s, px as u32, py as u32);
        wr(s, 0xd4, 2u32);
        let mut rc = [0i32; 4];
        let get: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(s, 0x30));
        get(s, rc.as_mut_ptr());
        let g: *mut u8 = rd(this, 0x40);
        add_sprite_sorted(g.add(0xac), s);
        orig::thiscall2(0x0041_9920, rd(g, 0x118), rc.as_mut_ptr() as u32, 0);
        orig::thiscall1(0x0041_d040, rd(g, 0x80), rc.as_mut_ptr() as u32);
        orig::thiscall1(0x0041_cfa0, rd(g, 0x80), rc.as_mut_ptr() as u32);
        let snd: *mut u8 = rd(g, 0x128);
        orig::thiscall1(0x0041_9140, snd, 0xa9);
        let g: *const u8 = rd(this, 0x40);
        orig::thiscall2(0x0041_9300, rd(g, 0x128), 0xa9, 0);
        let g: *const u8 = rd(this, 0x40);
        orig::thiscall2(0x0041_9030, rd(g, 0x128), 0xa9, 0);
        let first: [[i32; 4]; 3] = [[0x1f3, 0x1aa, 0x1fd, 0x1b5], [0x9ba, 0x170, 0x9c1, 0x177], [0x840, 0x15d, 0x844, 0x160]];
        let second: [[i32; 4]; 3] = [[0xb5, 0x184, 0xc0, 0x18d], [0x8e2, 0x165, 0x8ea, 0x16c], [0x7bf, 0x157, 0x7c4, 0x15b]];
        let inside: unsafe extern "system" fn(*const i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a40));
        let ev = if first.iter().any(|r| inside(r.as_ptr(), px, py) != 0) {
            orig::cdecl1(0x0040_1250, 0xfa);
            Some(0xd6)
        } else if second.iter().any(|r| inside(r.as_ptr(), px, py) != 0) {
            orig::cdecl1(0x0040_1250, 0xfa);
            Some(0xd9)
        } else if crt_rand() % 4 == 0 {
            Some(0xdc)
        } else {
            None
        };
        if let Some(ev) = ev {
            orig::thiscall1(0x0040_7df0, rd(this, 0x40), ev);
        }
        wr(this, 0x6c, 0u32);
        wr(shot, 0x8c, 0u32);
        wr(shot, 0x94, 0u32);
        wr(shot, 0x90, 0u32);
        wr(shot, 0x88, -1i32);
        wr(shot, 8, 0u32);
    }
}

/// 0x0041db50 (thiscall, ret 12): the toggle button's window procedure: like the
/// picture button (0x41b840) but each click or Return/Space flips field_7c and the
/// pictures show the on state (8) / off state (2, 4 lit); the press notifies -2.
pub unsafe extern "thiscall" fn toggle_button_wndproc(this: *mut u8, msg: u32, w: u32, l: u32) -> u32 {
    unsafe {
        let on = |this: *mut u8| rd::<u32>(this, 0x7c) != 0;
        let flip = |this: *mut u8| wr(this, 0x7c, (rd::<u32>(this, 0x7c) == 0) as u32);
        let action_key = |w: u32| w == 0xd || w == 0x20;
        let pass_key = |w: u32| w == 9 || w == 0x10 || w == 0x1b;
        let rest = |this: *mut u8| button_state(this, if on(this) { 8 } else { 2 });
        let enter = |this: *mut u8| {
            button_nmhdr(this, -7);
            button_send_notify(this);
            wr(this, 0x54, 1u32);
        };
        match msg {
            8 => {
                wr(this, 0x54, 0u32);
                button_nmhdr(this, -8);
                button_send_notify(this);
                rest(this);
            }
            0xf => {
                orig::thiscall1(0x0041_b6f0, this, 0);
                let mut rc = [0i32; 4];
                let get: unsafe extern "system" fn(u32, *mut i32, i32) -> i32 = transmute(orig::import(0x0045_3a34));
                if get(rd(this, 0x1c), rc.as_mut_ptr(), 0) != 0 {
                    let val: unsafe extern "system" fn(u32, *const i32) -> i32 = transmute(orig::import(0x0045_3a38));
                    val(rd(this, 0x1c), rc.as_ptr());
                }
                return 0;
            }
            7 => {
                button_state(this, if on(this) { 8 } else { 4 });
                enter(this);
            }
            0x14 => return 1,
            0x87 => return 0x2002,
            0x100 | 0x101 if w == 2 => return 0,
            0x100 if action_key(w) && rd::<u32>(this, 0x50) == 0 => {
                button_state(this, if on(this) { 4 } else { 8 });
                wr(this, 0x50, 1u32);
                return 0;
            }
            0x100 if action_key(w) || pass_key(w) => {
                button_pass_key(this, 0x100, w, l);
                return 0;
            }
            0x101 if action_key(w) => {
                if rd::<u32>(this, 0x50) == 0 {
                    return 0;
                }
                button_state(this, if on(this) { 4 } else { 8 });
                flip(this);
                button_nmhdr(this, -2);
                button_send_notify(this);
                return 0;
            }
            0x101 if pass_key(w) => {
                button_pass_key(this, 0x101, w, l);
                return 0;
            }
            0x200 => {
                let pressed = (w & 1) != 0;
                if orig::thiscall2(0x0041_bcd0, this, l & 0xffff, l >> 16) != 0 {
                    if rd::<u32>(this, 0x54) == 0 {
                        if !pressed {
                            button_state(this, if on(this) { 8 } else { 4 });
                        } else if rd::<u32>(this, 0x50) != 0 {
                            button_state(this, if on(this) { 4 } else { 8 });
                        }
                        enter(this);
                    }
                } else if rd::<u32>(this, 0x54) != 0 {
                    wr(this, 0x54, 0u32);
                    button_nmhdr(this, -8);
                    button_send_notify(this);
                    if !pressed || rd::<u32>(this, 0x50) != 0 {
                        rest(this);
                    }
                }
            }
            0x201 => {
                if rd::<u32>(this, 0x54) != 0 {
                    button_state(this, if on(this) { 4 } else { 8 });
                    wr(this, 0x50, 1u32);
                }
            }
            0x202 => {
                if rd::<u32>(this, 0x50) != 0 && rd::<u32>(this, 0x54) != 0 {
                    wr(this, 0x50, 0u32);
                    wr(this, 0x5c, rd::<u32>(this, 0x1c));
                    wr(this, 0x60, orig::thiscall0(0x0043_5cff, this));
                    wr(this, 0x64, -2i32);
                    button_state(this, if on(this) { 4 } else { 8 });
                    flip(this);
                    button_send_notify(this);
                }
            }
            0x204 => return 0,
            _ => {}
        }
        orig::thiscall3(0x0043_4576, this, msg, w, l)
    }
}

// --- batch 85 --------------------------------------------------------------------------

/// 0x00418430 (thiscall, ret 12): splits this sprite's draw into up to four pieces where
/// it crosses the edges of its target surface (field_88) and wraps (field_dc across x,
/// field_e0 across y): `src` (or the frame rect) at (x, y) (or the sprite position) is
/// wrapped into range, each visible quadrant's source rect goes to +0x94/a4/b4/c4 with
/// its flag in field_e4/e8/ec/f0 (mirrored sprites, field_7c/80, take the other side of
/// the image), and 0x418330 draws quadrant n at its corner. A sprite that falls off a
/// non-wrapping edge clears all four flags.
pub unsafe extern "thiscall" fn split_wrapped_sprite(this: *mut u8, src: *const i32, ax: i32, ay: i32) {
    unsafe {
        if src.is_null() && rd::<u32>(this, 0x74) == 0 {
            return;
        }
        let surf: *const u8 = rd(this, 0x88);
        if surf.is_null() {
            return;
        }
        let fr: *const i32 = if src.is_null() { (rd::<*const u8>(this, 0x74)).add(4) as *const i32 } else { src };
        let mut sx = *fr;
        let mut sy = *fr.add(1);
        let mut w_full = *fr.add(2) - *fr;
        let mut h_full = *fr.add(3) - *fr.add(1);
        let mut w = w_full;
        let mut h = h_full;
        let (mut x, mut y) = if src.is_null() { (rd::<i32>(this, 0x1c), rd::<i32>(this, 0x20)) } else { (ax, ay) };
        let sw: i32 = rd(surf, 0x14);
        let shh: i32 = rd(surf, 0x18);
        let nx = x < 0;
        let ny = y < 0;
        let ox = x + w_full > sw;
        let oy = y + h_full > shh;
        let dc = rd::<u32>(this, 0xdc) != 0;
        let e0 = rd::<u32>(this, 0xe0) != 0;
        let clear = |this: *mut u8| {
            wr(this, 0xf0, 0u32);
            wr(this, 0xec, 0u32);
            wr(this, 0xe8, 0u32);
            wr(this, 0xe4, 0u32);
        };
        if nx {
            if ox {
                sx -= x;
                x = 0;
                w_full = sw;
                w = sw;
            } else {
                x += sw;
                if x < 0 {
                    if !dc {
                        clear(this);
                        return;
                    }
                    loop {
                        x += sw;
                        if x >= 0 {
                            break;
                        }
                    }
                }
            }
        } else if x > sw {
            x -= sw;
            if x > sw {
                if !dc {
                    clear(this);
                    return;
                }
                while x < 0 {
                    x -= sw;
                }
            }
        }
        if ny {
            if oy {
                sy -= y;
                y = 0;
                h_full = shh;
                h = shh;
            } else {
                y += shh;
                if y < 0 {
                    if !e0 {
                        clear(this);
                        return;
                    }
                    loop {
                        y += shh;
                        if y >= 0 {
                            break;
                        }
                    }
                }
            }
        } else if y > shh {
            y -= shh;
            if y > shh {
                if !e0 {
                    clear(this);
                    return;
                }
                loop {
                    y -= shh;
                    if y <= shh {
                        break;
                    }
                }
            }
        }
        let q0 = (!nx && !ny) || (!ny && dc) || (!nx && e0) || (dc && e0);
        wr(this, 0xe4, q0 as u32);
        let q1 = (nx && !ny) || (ox && !ny && dc) || (nx && e0) || (ox && ny && dc && e0);
        wr(this, 0xe8, q1 as u32);
        let q2 = if (!nx && ny) || (ny && dc) {
            true
        } else if !nx {
            oy && e0
        } else {
            oy && dc && e0
        };
        wr(this, 0xec, q2 as u32);
        let q3 = (nx && ny) || (ox && ny && dc) || (nx && oy && e0) || (ox && oy && dc && e0);
        wr(this, 0xf0, q3 as u32);
        if w > sw - x {
            w = sw - x;
        }
        if h > shh - y {
            h = shh - y;
        }
        let set: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
        let off: unsafe extern "system" fn(*mut i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a18));
        let fx = rd::<u32>(this, 0x7c) != 0;
        let fy = rd::<u32>(this, 0x80) != 0;
        if q0 {
            let rc = this.add(0x94) as *mut i32;
            set(rc, sx, sy, sx + w, sy + h);
            if fx {
                off(rc, w_full - w, 0);
            }
            if fy {
                off(rc, 0, h_full - h);
            }
            orig::thiscall3(0x0041_8330, this, 0, x as u32, y as u32);
        }
        if rd::<u32>(this, 0xe8) != 0 {
            let rc = this.add(0xa4) as *mut i32;
            set(rc, sx + w, sy, sx + w_full, sy + h);
            if rd::<u32>(this, 0x7c) != 0 {
                off(rc, -w, 0);
            }
            if rd::<u32>(this, 0x80) != 0 {
                off(rc, 0, h_full - h);
            }
            orig::thiscall3(0x0041_8330, this, 1, 0, y as u32);
        }
        if rd::<u32>(this, 0xec) != 0 {
            let rc = this.add(0xb4) as *mut i32;
            set(rc, sx, sy + h, sx + w, sy + h_full);
            if rd::<u32>(this, 0x7c) != 0 {
                off(rc, w_full - w, 0);
            }
            if rd::<u32>(this, 0x80) != 0 {
                off(rc, 0, -h);
            }
            orig::thiscall3(0x0041_8330, this, 2, x as u32, 0);
        }
        if rd::<u32>(this, 0xf0) != 0 {
            let rc = this.add(0xc4) as *mut i32;
            set(rc, sx + w, sy + h, sx + w_full, sy + h_full);
            if rd::<u32>(this, 0x7c) != 0 {
                off(rc, -w, 0);
            }
            if rd::<u32>(this, 0x80) != 0 {
                off(rc, 0, -h);
            }
            orig::thiscall3(0x0041_8330, this, 3, 0, 0);
        }
    }
}

// --- batch 86 --------------------------------------------------------------------------

/// 0x0041f540 (thiscall, ret 12): the radio button's window procedure: like the toggle
/// button (0x41db50) but a click only ever turns it on (field_7c = 1, picture 8); the
/// press still notifies -2 so the parent can turn the others off.
pub unsafe extern "thiscall" fn radio_button_wndproc(this: *mut u8, msg: u32, w: u32, l: u32) -> u32 {
    unsafe {
        let on = |this: *mut u8| rd::<u32>(this, 0x7c) != 0;
        let action_key = |w: u32| w == 0xd || w == 0x20;
        let pass_key = |w: u32| w == 9 || w == 0x10 || w == 0x1b;
        let rest = |this: *mut u8| button_state(this, if on(this) { 8 } else { 2 });
        let enter = |this: *mut u8| {
            button_nmhdr(this, -7);
            button_send_notify(this);
            wr(this, 0x54, 1u32);
        };
        match msg {
            8 => {
                wr(this, 0x54, 0u32);
                button_nmhdr(this, -8);
                button_send_notify(this);
                rest(this);
            }
            0xf => {
                orig::thiscall1(0x0041_b6f0, this, 0);
                let mut rc = [0i32; 4];
                let get: unsafe extern "system" fn(u32, *mut i32, i32) -> i32 = transmute(orig::import(0x0045_3a34));
                if get(rd(this, 0x1c), rc.as_mut_ptr(), 0) != 0 {
                    let val: unsafe extern "system" fn(u32, *const i32) -> i32 = transmute(orig::import(0x0045_3a38));
                    val(rd(this, 0x1c), rc.as_ptr());
                }
                return 0;
            }
            7 => {
                button_state(this, if on(this) { 8 } else { 4 });
                enter(this);
            }
            0x14 => return 1,
            0x87 => return 0x2002,
            0x100 | 0x101 if w == 2 => return 0,
            0x100 if action_key(w) && rd::<u32>(this, 0x50) == 0 => {
                if !on(this) {
                    button_state(this, 8);
                }
                wr(this, 0x50, 1u32);
                return 0;
            }
            0x100 if action_key(w) || pass_key(w) => {
                button_pass_key(this, 0x100, w, l);
                return 0;
            }
            0x101 if action_key(w) => {
                if rd::<u32>(this, 0x50) == 0 {
                    return 0;
                }
                if !on(this) {
                    button_state(this, 8);
                    wr(this, 0x7c, 1u32);
                }
                button_nmhdr(this, -2);
                button_send_notify(this);
                return 0;
            }
            0x101 if pass_key(w) => {
                button_pass_key(this, 0x101, w, l);
                return 0;
            }
            0x200 => {
                let pressed = (w & 1) != 0;
                if orig::thiscall2(0x0041_bcd0, this, l & 0xffff, l >> 16) != 0 {
                    if rd::<u32>(this, 0x54) == 0 {
                        if !pressed {
                            button_state(this, if on(this) { 8 } else { 4 });
                        } else if rd::<u32>(this, 0x50) != 0 && !on(this) {
                            button_state(this, 8);
                        }
                        enter(this);
                    }
                } else if rd::<u32>(this, 0x54) != 0 {
                    wr(this, 0x54, 0u32);
                    button_nmhdr(this, -8);
                    button_send_notify(this);
                    if !pressed || rd::<u32>(this, 0x50) != 0 {
                        rest(this);
                    }
                }
            }
            0x201 => {
                if rd::<u32>(this, 0x54) != 0 {
                    if !on(this) {
                        button_state(this, 8);
                    }
                    wr(this, 0x50, 1u32);
                }
            }
            0x202 => {
                if rd::<u32>(this, 0x50) != 0 && rd::<u32>(this, 0x54) != 0 {
                    wr(this, 0x50, 0u32);
                    wr(this, 0x5c, rd::<u32>(this, 0x1c));
                    wr(this, 0x60, orig::thiscall0(0x0043_5cff, this));
                    wr(this, 0x64, -2i32);
                    if !on(this) {
                        button_state(this, 8);
                        wr(this, 0x7c, 1u32);
                    }
                    button_send_notify(this);
                }
            }
            0x204 => return 0,
            _ => {}
        }
        orig::thiscall3(0x0043_4576, this, msg, w, l)
    }
}

// --- batch 87 --------------------------------------------------------------------------

/// Deletes a game sub-screen object through its virtual deleting destructor.
unsafe fn delete_screen(obj: *mut u8) {
    unsafe {
        if !obj.is_null() {
            let f: unsafe extern "thiscall" fn(*mut u8, u32) -> *mut u8 = transmute(vfn(obj, 4));
            f(obj, 1);
        }
    }
}

/// 0x00406b50 (thiscall, ret 4): the game's screen state machine (field_18). Moves from
/// the current screen to `next` when that move is allowed, closing what the old screen
/// owned: 0 boot -> 1 title -> 3 menu; the menu (4) to options 5, trophy room 6, map 7,
/// hunt 0xa, quit 0xd, pause 0xf; map 7 to hunt-load 0xb, hunt 8 and back; pause (0xf)
/// resumes to the screen saved in field_1c. Quitting (0xd) hides the window and posts
/// WM_DESTROY. Always returns 1.
pub unsafe extern "thiscall" fn set_screen(this: *mut u8, next: u32) -> u32 {
    unsafe {
        let go = |this: *mut u8, s: u32| wr(this, 0x18, s);
        let quit = |this: *mut u8| {
            let d: *mut u8 = rd(this, 0x80);
            if !d.is_null() {
                orig::thiscall0(0x0041_d970, d);
            }
            orig::thiscall1(0x0043_5daa, rd(this, 0x6c), 0);
            let post: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a10));
            let w: *const u8 = rd(this, 0x6c);
            post(rd(w, 0x1c), 2, 0, 0);
            wr(this, 0x18, 0xdu32);
        };
        let to_menu = |this: *mut u8, reset_scene: bool| {
            if reset_scene {
                orig::thiscall0(0x0040_7590, this);
            }
            orig::thiscall0(0x0043_5e13, rd(this, 0x6c));
            wr(this, 0x40, 0u32);
            wr(this, 0x18, 4u32);
        };
        let pause_from = |this: *mut u8, from: u32| {
            wr(this, 0x1c, from);
            wr(this, 0x18, 0xfu32);
        };
        let stop_sounds = |this: *mut u8| {
            orig::thiscall1(0x0041_9190, rd(this, 0x128), 0);
            orig::thiscall1(0x0041_9190, rd(this, 0x128), 1);
        };
        match rd::<u32>(this, 0x18) {
            0 => {
                if next == 1 {
                    go(this, 1);
                    wr(this, 0x184, 0u32);
                    wr(this, 0x38, 0u32);
                }
            }
            1 => {
                if next == 3 {
                    wr(this, 0x184, 0u32);
                    wr(this, 0x3c, 0u32);
                    delete_screen(rd(this, 0xa0));
                    wr(this, 0xa0, 0u32);
                    go(this, 3);
                }
            }
            3 => {
                if next == 0xd {
                    quit(this);
                }
            }
            4 => {
                delete_screen(rd(this, 0x90));
                wr(this, 0x90, 0u32);
                delete_screen(rd(this, 0x8c));
                wr(this, 0x8c, 0u32);
                orig::thiscall0(0x0040_9660, this);
                orig::thiscall0(0x0043_5e13, rd(this, 0x6c));
                wr(this, 0x40, 0u32);
                match next {
                    5 => {
                        wr(this, 0x44, 0u32);
                        go(this, 5);
                    }
                    6 => {
                        wr(this, 0x48, 0u32);
                        go(this, 6);
                    }
                    7 => {
                        wr(this, 0x4c, 0u32);
                        go(this, 7);
                    }
                    0xa => {
                        wr(this, 0x18c, 1u32);
                        wr(this, 0x2c, 1u32);
                        wr(this, 0x54, 0u32);
                        go(this, 0xa);
                    }
                    0xd => {
                        orig::thiscall0(0x0040_7590, this);
                        quit(this);
                    }
                    0xf => pause_from(this, 4),
                    _ => {}
                }
            }
            5 => {
                orig::thiscall0(0x0041_5ad0, rd(this, 0x70));
                wr(this, 0x44, 0u32);
                if next == 4 {
                    to_menu(this, false);
                } else if next == 0xf {
                    pause_from(this, 5);
                }
            }
            6 => {
                wr(this, 0x48, 0u32);
                if next == 4 {
                    let send: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a50));
                    let b: *const u8 = rd(this, 0x9c);
                    send(rd(b, 0x1c), 8, main_hwnd(this), 0);
                    orig::thiscall0(0x0043_5e13, rd(this, 0x6c));
                    delete_screen(rd(this, 0x94));
                    wr(this, 0x94, 0u32);
                    delete_screen(rd(this, 0x98));
                    wr(this, 0x98, 0u32);
                    wr(this, 0x40, 0u32);
                    go(this, 4);
                } else if next == 0xf {
                    pause_from(this, 6);
                }
            }
            7 => {
                orig::thiscall0(0x0041_0640, rd(this, 0x68));
                wr(this, 0x4c, 0u32);
                if next == 4 {
                    to_menu(this, true);
                } else if next == 0xb {
                    go(this, 0xb);
                } else if next == 0xf {
                    wr(this, 0x2c, 0u32);
                    pause_from(this, 7);
                }
            }
            8 => {
                orig::thiscall0(0x0040_ea20, rd(this, 0x60));
                stop_sounds(this);
                wr(this, 0x12c, 0u32);
                wr(this, 0x18c, 0u32);
                wr(this, 0x2c, 0u32);
                match next {
                    4 => {
                        orig::thiscall0(0x0040_7590, this);
                        orig::thiscall0(0x0043_5e13, rd(this, 0x6c));
                        wr(this, 0x40, 0u32);
                        wr(this, 0x34, 0u32);
                        go(this, 4);
                    }
                    5 => {
                        wr(this, 0x34, 0u32);
                        wr(this, 0x44, 0u32);
                        go(this, 5);
                    }
                    7 => {
                        wr(this, 0x4c, 0u32);
                        wr(this, 0x34, 0u32);
                        go(this, 7);
                    }
                    0xf => {
                        wr(this, 0x34, 0u32);
                        pause_from(this, 0xb);
                    }
                    _ => {}
                }
            }
            0xa => {
                orig::thiscall0(0x0041_4130, rd(this, 0x64));
                stop_sounds(this);
                wr(this, 0x12c, 0u32);
                wr(this, 0x2c, 0u32);
                wr(this, 0x18c, 0u32);
                wr(this, 0x54, 0u32);
                if next == 4 {
                    to_menu(this, true);
                } else if next == 0xf {
                    pause_from(this, 0xa);
                }
            }
            0xb => {
                wr(this, 0x34, 0u32);
                if next == 4 {
                    to_menu(this, true);
                } else if next == 8 {
                    wr(this, 0x2c, 1u32);
                    wr(this, 0x18c, 1u32);
                    go(this, 8);
                } else if next == 0xd {
                    orig::thiscall0(0x0040_7590, this);
                    quit(this);
                }
            }
            0xf => match next {
                4 => {
                    wr(this, 0x40, 0u32);
                    go(this, 4);
                }
                5 => {
                    wr(this, 0x44, 0u32);
                    go(this, 5);
                }
                6 => {
                    wr(this, 0x48, 0u32);
                    go(this, 6);
                }
                7 => {
                    wr(this, 0x4c, 0u32);
                    go(this, 7);
                }
                8 | 0xb => {
                    wr(this, 0x2c, 1u32);
                    wr(this, 0x18c, 1u32);
                    wr(this, 0x34, 0u32);
                    go(this, 0xb);
                }
                0xa => {
                    wr(this, 0x2c, 1u32);
                    wr(this, 0x18c, 1u32);
                    wr(this, 0x54, 0u32);
                    go(this, 0xa);
                }
                _ => {}
            },
            _ => {}
        }
    }
    1
}

// --- batch 88 --------------------------------------------------------------------------

/// 0x00402ad0 (thiscall, ret 12): builds the hunt screen's bottom bar on display `d` from
/// bank `bank` (all at y 2, front layer, owned by the list at +0x50): push buttons Map
/// (x 5, 0x10, field_94), Call (59, 8, field_9c), Rattle (125, 0x13, field_a0); toggle
/// buttons Look (188, 0xf, field_a4) and Raise/Aim (248, 4, field_a8); the compass
/// (367, 0x1d, 0x402540, field_b0) and wind (444, 0x26, 0x415b40, field_b4) gauges; push
/// buttons Help (506, 0x18, field_b8) and Quit (565, 0x12, field_98). Push buttons sound
/// 0x8d on press and 0x8c on release, toggles 0x8d. Returns 1.
pub unsafe extern "thiscall" fn build_hunt_bar(this: *mut u8, d: *mut u8, bank: *mut u8, snd: u32) -> u32 {
    unsafe {
        let picture = |x: u32, img: u32| -> *mut u8 {
            let m = orig::cdecl1(0x0043_31a5, 0xf4) as *mut u8;
            let s = if m.is_null() {
                m
            } else {
                let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, *mut u8, u32, u32) -> *mut u8 = transmute(0x0041_7ad0usize);
                f(m, x, 2, 0, bank, img, rd(bank, 0x10))
            };
            orig::thiscall2(0x0041_7c60, s, rd(d, 0x2e4), rd(this, 0x50));
            s
        };
        let button = |x: u32, id: u32, field: usize, toggle: bool| {
            let s = picture(x, id);
            let (size, ctor, kind) = if toggle { (0x80u32, 0x0041_da90usize, 0xau32) } else { (0x7c, 0x0041_b300, 6) };
            let m = orig::cdecl1(0x0043_31a5, size) as *mut u8;
            let b = if m.is_null() {
                m
            } else {
                let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, *mut u8, *mut u8, u32, u32, u32) -> *mut u8 = transmute(ctor);
                f(m, d, kind, s, this, id, snd, 0)
            };
            wr(this, field, b as u32);
            orig::thiscall2(0x0041_b4e0, b, 8, 0x8d);
            if !toggle {
                orig::thiscall2(0x0041_b4e0, rd(this, field), 4, 0x8c);
            }
            wr(rd::<*mut u8>(this, field), 0x58, 0u32);
            orig::thiscall1(0x0041_b200, this, rd(this, field));
        };
        let gauge = |x: u32, id: u32, ctor: usize, field: usize| {
            let s = picture(x, id);
            let m = orig::cdecl1(0x0043_31a5, 0x4c) as *mut u8;
            let g = if m.is_null() {
                m
            } else {
                let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, *mut u8, *mut u8, u32) -> *mut u8 = transmute(ctor);
                f(m, d, s, this, id)
            };
            wr(this, field, g as u32);
            orig::thiscall1(0x0041_b200, this, g as u32);
        };
        button(5, 0x10, 0x94, false);
        button(0x3b, 8, 0x9c, false);
        button(0x7d, 0x13, 0xa0, false);
        button(0xbc, 0xf, 0xa4, true);
        button(0xf8, 4, 0xa8, true);
        gauge(0x16f, 0x1d, 0x0040_2540, 0xb0);
        gauge(0x1bc, 0x26, 0x0041_5b40, 0xb4);
        button(0x1fa, 0x18, 0xb8, false);
        button(0x235, 0x12, 0x98, false);
    }
    1
}

// --- batch 89 --------------------------------------------------------------------------

/// 0x0040cf90 (thiscall, ret 12): builds the hunting-options popup on display `d` from
/// bank `bank`: OK (65,280, image 0x11, id 1, field_94) and Cancel (180,280, 9, id 2,
/// field_98) push buttons, also kept in the list at +0xb8; toggles Tree stand (150,82,
/// 0x19), Cover scent (150,144, 5) and Attractant scent (150,209, 6 -> id 0x6a) in
/// field_9c/a0/a4; weapon radio buttons Rifle (35,100, 0x15), Shotgun (35,163, 0x16)
/// and Bow (35,216, 7 -> id 0x6b) in field_a8/ac/b0; and the name edit box (30,65 to
/// 280,81, 500 chars) in field_b4. Returns 1.
pub unsafe extern "thiscall" fn build_options_popup(this: *mut u8, d: *mut u8, bank: *mut u8, snd: u32) -> u32 {
    unsafe {
        let picture = |x: u32, y: u32, img: u32, layer: u32| -> *mut u8 {
            let m = orig::cdecl1(0x0043_31a5, 0xf4) as *mut u8;
            let s = if m.is_null() {
                m
            } else {
                let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, *mut u8, u32, u32) -> *mut u8 = transmute(0x0041_7ad0usize);
                f(m, x, y, 0, bank, img, rd(bank, 0x10))
            };
            orig::thiscall2(0x0041_7c60, s, layer, rd(this, 0x50));
            s
        };
        // (x, y, image, id, field, size, ctor, kind, release sound, keep in +0xb8)
        let items: [(u32, u32, u32, u32, usize, u32, usize, u32, bool, bool); 8] = [
            (0x41, 0x118, 0x11, 1, 0x94, 0x7c, 0x0041_b300, 0xe, true, true),
            (0xb4, 0x118, 9, 2, 0x98, 0x7c, 0x0041_b300, 0xe, true, true),
            (0x96, 0x52, 0x19, 0x19, 0x9c, 0x80, 0x0041_da90, 0xa, false, false),
            (0x96, 0x90, 5, 5, 0xa0, 0x80, 0x0041_da90, 0xa, true, false),
            (0x96, 0xd1, 6, 0x6a, 0xa4, 0x80, 0x0041_da90, 0xa, false, false),
            (0x23, 0x64, 0x15, 0x15, 0xa8, 0x80, 0x0041_f480, 0xa, false, false),
            (0x23, 0xa3, 0x16, 0x16, 0xac, 0x80, 0x0041_f480, 0xa, false, false),
            (0x23, 0xd8, 7, 0x6b, 0xb0, 0x80, 0x0041_f480, 0xa, false, false),
        ];
        for (k, &(x, y, img, id, field, size, ctor, kind, release, keep)) in items.iter().enumerate() {
            let layer = if k == 5 { rd(rd::<*const u8>(this, 0x44), 0x2e4) } else { rd(d, 0x2e4) };
            let s = picture(x, y, img, layer);
            let m = orig::cdecl1(0x0043_31a5, size) as *mut u8;
            let b = if m.is_null() {
                m
            } else {
                let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, *mut u8, *mut u8, u32, u32, u32) -> *mut u8 = transmute(ctor);
                f(m, d, kind, s, this, id, snd, 0)
            };
            wr(this, field, b as u32);
            orig::thiscall2(0x0041_b4e0, b, 8, 0x8d);
            if release {
                orig::thiscall2(0x0041_b4e0, rd(this, field), 4, 0x8c);
            }
            wr(rd::<*mut u8>(this, field), 0x58, 0u32);
            if keep {
                orig::thiscall1(0x0043_18a8, this.add(0xb8), rd(this, field));
            }
            orig::thiscall1(0x0041_b200, this, rd(this, field));
        }
        let mut rc: [i32; 4] = [0x1e, 0x41, 0x118, 0x51];
        let m = orig::cdecl1(0x0043_31a5, 0x50) as *mut u8;
        let e = if m.is_null() {
            m
        } else {
            let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, *mut u8, *mut i32, u32) -> *mut u8 = transmute(0x0041_fb90usize);
            f(m, d, this, rc.as_mut_ptr(), 0x1f4)
        };
        wr(this, 0xb4, e as u32);
        orig::thiscall1(0x0041_b200, this, e as u32);
    }
    1
}

// --- batch 90 --------------------------------------------------------------------------

/// Hides the cursor (ShowCursor(FALSE) until its count is negative), clips it to the
/// view (0x4199f0) and parks it at the view centre (320, 210).
unsafe fn grab_cursor(game: *const u8) {
    unsafe {
        let show: unsafe extern "system" fn(i32) -> i32 = transmute(orig::import(0x0045_39f4));
        while show(0) >= 0 {}
        let mut rc = [0i32; 4];
        orig::thiscall1(0x0041_99f0, rd(game, 0x118), rc.as_mut_ptr() as u32);
        let clip: unsafe extern "system" fn(*const i32) -> i32 = transmute(orig::import(0x0045_39f8));
        clip(rc.as_ptr());
        let pos: unsafe extern "system" fn(i32, i32) -> i32 = transmute(orig::import(0x0045_39fc));
        pos(0x140, 0xd2);
    }
}

/// Shows the cursor again (ShowCursor(TRUE) until its count is non-negative) and
/// unclips it.
unsafe fn release_cursor() {
    unsafe {
        let show: unsafe extern "system" fn(i32) -> i32 = transmute(orig::import(0x0045_39f4));
        while show(1) < 0 {}
        let clip: unsafe extern "system" fn(*const i32) -> i32 = transmute(orig::import(0x0045_39f8));
        clip(core::ptr::null());
    }
}

/// How far a mouse move turns the view through the scope. The original rounded each move
/// by itself, and moves to the left and up wrongly (-1 to 0, +1 to 1): nearly all of a slow
/// move was lost at many frames a second. Here what is less than a pixel waits for the next.
fn scope_move(dx: i32, dy: i32, zoom: f64) -> (i32, i32) {
    static REST: std::sync::Mutex<[f64; 2]> = std::sync::Mutex::new([0.0; 2]);
    let mut rest = REST.lock().unwrap();
    let [rx, ry] = &mut *rest;
    (scope_turn(dx, zoom, rx), scope_turn(dy, zoom, ry))
}

/// One axis of `scope_move`; `rest` is what waits, never more than half a pixel. An exact
/// half has to wait too. Putting the cursor back in the middle makes Windows send another
/// move, of 0: with the half rounded up, that left minus a half, the next move turned one
/// back, and the view jumped to and fro for as long as the mouse lay still.
fn scope_turn(d: i32, zoom: f64, rest: &mut f64) -> i32 {
    let want = d as f64 / zoom + *rest;
    let turn = (want.abs() - 0.5).ceil().max(0.0).copysign(want);
    *rest = want - turn;
    turn as i32
}

#[cfg(test)]
mod scope_turn_tests {
    use super::scope_turn;

    #[test]
    fn a_still_mouse_does_not_turn_the_view() {
        for zoom in [1.5, 2.0, 2.5, 3.0, 4.0] {
            for d in -9..=9 {
                let mut rest = 0.0;
                scope_turn(d, zoom, &mut rest);
                for _ in 0..50 {
                    assert_eq!(scope_turn(0, zoom, &mut rest), 0, "moved {d} at zoom {zoom}");
                }
            }
        }
    }

    #[test]
    fn slow_moves_add_up_the_same_both_ways() {
        for zoom in [2.0, 3.0, 4.0] {
            for step in [1, -1] {
                let mut rest = 0.0;
                let sum: i32 = (0..120).map(|_| scope_turn(step, zoom, &mut rest)).sum();
                assert_eq!(sum, step * 120 / zoom as i32);
            }
        }
    }
}

/// Sets the trophy-room scope's zoom (field_18) and its edge factor (field_20), then
/// refreshes it (0x416190).
unsafe fn set_scope_zoom(z: *mut u8, zoom: f64, edge: f64) {
    unsafe {
        wr(z, 0x18, zoom);
        wr(z, 0x20, edge);
        orig::thiscall0(0x0041_6190, z);
    }
}

/// 0x00413360 (thiscall, ret 12): the trophy room's window procedure. Its bar buttons
/// (WM_NOTIFY -2) open the target range (id 4, grabbing the cursor), the scope (0xf),
/// go back to the menu (0x12) or clear the bullet holes (0x14). With a gun up the mouse
/// aims (moves the view by the cursor offset, divided by the scope zoom), a left click
/// fires, right click or Esc lowers the gun and frees the cursor; PgUp/PgDn and keypad
/// +/- change the scope zoom (1..4); Esc otherwise leaves; F10 saves a screenshot.
pub unsafe extern "thiscall" fn trophy_wndproc(this: *mut u8, msg: u32, w: u32, l: u32) -> u32 {
    unsafe {
        let def = |this: *mut u8, msg: u32, w: u32, l: u32| -> u32 {
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32) -> u32 = transmute(vfn(this, 0xa8));
            f(this, msg, w, l)
        };
        if rd::<u32>(this, 0x3c) == 0 {
            return def(this, msg, w, l);
        }
        let game = || rd::<*mut u8>(this, 0x40);
        let range = || rd::<*mut u8>(rd::<*const u8>(this, 0x48), 0x94);
        let scope = || rd::<*mut u8>(rd::<*const u8>(this, 0x48), 0x98);
        let up = |b: *mut u8| rd::<u32>(b, 0x7c) != 0;
        let gun = || rd::<*mut u8>(game(), 8);
        match msg {
            0xf => {
                let mut rc = [0i32; 4];
                let get: unsafe extern "system" fn(u32, *mut i32, i32) -> i32 = transmute(orig::import(0x0045_3a34));
                if get(rd(this, 0x1c), rc.as_mut_ptr(), 0) != 0 {
                    let val: unsafe extern "system" fn(u32, *const i32) -> i32 = transmute(orig::import(0x0045_3a38));
                    val(rd(this, 0x1c), rc.as_ptr());
                }
                return 0;
            }
            0x14 => return 1,
            0x1c => {
                let send: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a50));
                let p: *const u8 = rd(this, 0x44);
                send(rd(p, 0x1c), 0x1c, w, l);
                return 0;
            }
            0x4e => {
                if l != 0 && rd::<i32>(l as *const u8, 8) == -2 {
                    match w {
                        4 => {
                            if up(range()) {
                                grab_cursor(game());
                                if orig::thiscall0(0x0040_b5a0, gun()) != 0 {
                                    orig::thiscall0(0x0040_b4e0, gun());
                                }
                                return 0;
                            }
                        }
                        0xf => {
                            if up(scope()) {
                                grab_cursor(game());
                            }
                        }
                        0x12 => {
                            orig::thiscall1(0x0040_6b50, game(), 4);
                        }
                        0x14 => {
                            let g = game();
                            let mut node: *const u8 = rd(g, 0xb0);
                            while !node.is_null() {
                                let obj: *mut u8 = rd(node, 8);
                                node = rd(node, 0);
                                if rd::<i32>(obj, 0xd4) > 0 {
                                    orig::thiscall1(0x0041_6fa0, game().add(0xac), obj as u32);
                                    delete_screen(obj);
                                }
                            }
                            let mut rc = [0i32; 4];
                            let g = game();
                            orig::thiscall1(0x0041_99f0, rd(g, 0x118), rc.as_mut_ptr() as u32);
                            orig::thiscall1(0x0041_d040, rd(game(), 0x80), rc.as_mut_ptr() as u32);
                            orig::thiscall1(0x0041_cfa0, rd(game(), 0x80), rc.as_mut_ptr() as u32);
                        }
                        _ => {}
                    }
                }
            }
            0x100 => match w {
                0x1b => {
                    if up(range()) {
                        if orig::thiscall0(0x0040_b5a0, gun()) == 0 && orig::thiscall0(0x0040_b5c0, gun()) != 0 {
                            release_cursor();
                            orig::thiscall1(0x0041_fb00, range(), 0);
                            orig::thiscall0(0x0040_b510, gun());
                        }
                    } else if up(scope()) {
                        release_cursor();
                        orig::thiscall1(0x0041_fb00, scope(), 0);
                    } else {
                        orig::thiscall1(0x0040_6b50, game(), 4);
                    }
                }
                0x21 => {
                    let z: *mut u8 = rd(this, 0x68);
                    if !(rd::<f64>(z, 0x18) >= 3.0) {
                        set_scope_zoom(z, 3.0, f64::from_bits(0x3fd5_5555_5555_5556));
                    } else if !(rd::<f64>(z, 0x18) >= 4.0) {
                        set_scope_zoom(z, 4.0, f64::from_bits(0x3fd8_0000_0000_0000));
                    }
                }
                0x22 => {
                    let z: *mut u8 = rd(this, 0x68);
                    if rd::<f64>(z, 0x18) > 3.0 {
                        set_scope_zoom(z, 3.0, f64::from_bits(0x3fd5_5555_5555_5556));
                    } else if rd::<f64>(z, 0x18) > 2.0 {
                        set_scope_zoom(z, 2.0, 0.25);
                    }
                }
                0x6b | 0x6d => {
                    let z: *mut u8 = rd(this, 0x68);
                    let cur: f64 = rd(z, 0x18);
                    let k = |a: usize| *(a as *const f64);
                    let v = if w == 0x6b {
                        if !(cur >= k(0x0044_1f98)) { Some(cur - k(0x0044_1fa0)) } else { None }
                    } else if cur > k(0x0044_1fb0) {
                        Some(cur - k(0x0044_1fb8))
                    } else {
                        None
                    };
                    if let Some(v) = v {
                        if v >= k(0x0044_1f70) {
                            let half = k(0x0044_1fa8);
                            set_scope_zoom(z, v, half - half / v);
                        }
                    }
                }
                _ => {}
            },
            0x104 => {
                if w == 0x79 {
                    orig::thiscall4(0x0040_6410, game(), rd(this, 0x1c), 0x104, 0x79, l);
                }
            }
            0x200 => {
                let dx = (l & 0xffff) as i32 - 0x140;
                let dy = (l >> 16) as i32 - 0xd2;
                let pos: unsafe extern "system" fn(i32, i32) -> i32 = transmute(orig::import(0x0045_39fc));
                if up(range()) {
                    let g = game();
                    wr(g, 0x190, rd::<i32>(g, 0x190) + dx);
                    let g = game();
                    wr(g, 0x194, rd::<i32>(g, 0x194) + dy);
                    pos(0x140, 0xd2);
                } else if up(scope()) {
                    let (mx, my) = scope_move(dx, dy, rd::<f64>(rd(this, 0x68), 0x18));
                    let g = game();
                    wr(g, 0x190, rd::<i32>(g, 0x190) + mx);
                    wr(g, 0x194, rd::<i32>(g, 0x194) + my);
                    pos(0x140, 0xd2);
                }
            }
            0x201 => {
                if up(range()) && orig::thiscall0(0x0040_b5c0, gun()) != 0 {
                    wr(this, 0x6c, 1u32);
                    orig::thiscall0(0x0040_b530, gun());
                }
            }
            0x205 => {
                if up(range()) {
                    if orig::thiscall0(0x0040_b5a0, gun()) == 0 && orig::thiscall0(0x0040_b5c0, gun()) != 0 {
                        release_cursor();
                        orig::thiscall0(0x0040_b510, gun());
                        orig::thiscall1(0x0041_fb00, range(), 0);
                    }
                } else if up(scope()) {
                    release_cursor();
                    orig::thiscall1(0x0041_fb00, scope(), 0);
                }
            }
            _ => {}
        }
        def(this, msg, w, l)
    }
}

// --- batch 91 --------------------------------------------------------------------------

/// Tells the panel child in list node `node` (if it is a 0x4425e8-class control) that it
/// lost the focus: SendMessage(child, WM_KILLFOCUS, panel, 0).
unsafe fn panel_blur(this: *mut u8, node: *const u8) {
    unsafe {
        if node.is_null() {
            return;
        }
        let item: *mut u8 = rd(node, 8);
        if !item.is_null() && orig::thiscall1(0x0043_5fe4, item, 0x0044_25e8) != 0 {
            let send: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a50));
            send(rd(item, 0x1c), 8, rd(this, 0x1c), 0);
        }
    }
}

/// 0x0041aad0 (thiscall, ret 12): the modal popup panel's window procedure. It keeps the
/// focused child (list node field_70) and the panel's modal loop state (field_80 running,
/// field_88 result: 1 OK, 2 cancel). Paint rebuilds the backing picture when the window
/// size changed, restores lost surfaces, redraws the backdrop and both layers, and shows
/// every child; Tab/Shift+Tab move the focus, Enter (on release) is OK and Esc cancel;
/// buttons 1 and 2 end the loop, and a radio button press unchecks the others.
pub unsafe extern "thiscall" fn popup_wndproc(this: *mut u8, msg: u32, w: u32, l: u32) -> u32 {
    unsafe {
        let def = |this: *mut u8, msg: u32, w: u32, l: u32| orig::thiscall3(0x0043_4576, this, msg, w, l);
        let is_radio = |o: *mut u8| orig::thiscall1(0x0043_5fe4, o, 0x0044_2ce0) != 0;
        let style = |o: *mut u8| orig::thiscall0(0x0043_5c70, o);
        let ctrl_id = |o: *mut u8| orig::thiscall0(0x0043_5cff, o);
        let finish = |this: *mut u8, r: u32| {
            wr(this, 0x88, r);
            wr(this, 0x80, 0u32);
        };
        match msg {
            7 | 0x201 | 0x202 => return 0,
            8 => {
                panel_blur(this, rd(this, 0x70));
                wr(this, 0x70, 0u32);
                return 0;
            }
            0xf => {
                let mut wrc = [0i32; 4];
                let get_rect: unsafe extern "system" fn(u32, *mut i32) -> i32 = transmute(orig::import(0x0045_3a6c));
                get_rect(rd(this, 0x1c), wrc.as_mut_ptr());
                let pic: *mut u8 = rd(this, 0x48);
                if !pic.is_null() {
                    let mut src = [0i32; 4];
                    let set_rect: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(orig::import(0x0045_3a3c));
                    set_rect(src.as_mut_ptr(), 0, 0, rd(pic, 0x14), rd(pic, 0x18));
                    if src[2] - src[0] != wrc[2] - wrc[0] || src[3] - src[1] != wrc[3] - wrc[1] {
                        let old: *mut u8 = rd(this, 0x48);
                        if !old.is_null() {
                            delete_screen(old);
                        }
                        if rd::<u32>(this, 0x44) == 0 {
                            return 0;
                        }
                        let m = orig::cdecl1(0x0043_31a5, 0x3c) as *mut u8;
                        let p = if m.is_null() {
                            m
                        } else {
                            orig::thiscall3(0x0041_be90, m, rd(this, 0x44), (wrc[2] - wrc[0]) as u32, (wrc[3] - wrc[1]) as u32) as *mut u8
                        };
                        wr(this, 0x48, p as u32);
                        let copy: unsafe extern "thiscall" fn(*mut u8, u32, u32, *const i32, u32, u32) -> u32 = transmute(0x0041_9af0usize);
                        copy(rd(this, 0x50), p as u32, rd(rd::<*const u8>(this, 0x44), 0x2e4), wrc.as_ptr(), 0, 0);
                    }
                    let mut cur = [0i32; 4];
                    orig::thiscall1(0x0041_99f0, rd(this, 0x50), cur.as_mut_ptr() as u32);
                    let eq: unsafe extern "system" fn(*const i32, *const i32) -> i32 = transmute(orig::import(0x0045_39e4));
                    if eq(cur.as_ptr(), wrc.as_ptr()) == 0 {
                        orig::thiscall1(0x0041_9a20, rd(this, 0x50), wrc.as_ptr() as u32);
                    }
                }
                for f in [0x48usize, 0x4c] {
                    let p: *mut u8 = rd(this, f);
                    if f == 0x4c && p.is_null() {
                        continue;
                    }
                    let surf: *mut u8 = rd(p, 8);
                    let lost: unsafe extern "system" fn(*mut u8) -> i32 = transmute(vfn(surf, 0x60));
                    if lost(surf) != 0 {
                        orig::thiscall0(0x0041_c6e0, rd(this, f));
                    }
                }
                orig::thiscall0(0x0041_a690, this);
                for f in [0x2e4usize, 0x2e8] {
                    orig::thiscall1(0x0041_9ad0, rd(this, 0x50), rd(rd::<*const u8>(this, 0x44), f));
                    orig::thiscall0(0x0041_a0c0, rd(this, 0x50));
                }
                let redraw: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(this, 0xc4));
                redraw(this, 0);
                let update: unsafe extern "system" fn(u32) -> i32 = transmute(orig::import(0x0045_3a04));
                let mut node: *const u8 = rd(this, 0x58);
                while !node.is_null() {
                    let item: *mut u8 = rd(node, 8);
                    node = rd(node, 0);
                    orig::thiscall1(0x0043_5daa, item, 5);
                    if orig::thiscall1(0x0043_5fe4, item, 0x0044_25e8) != 0 && rd::<u32>(item, 0x3c) == 0 {
                        button_state(item, 2);
                    }
                    update(rd(item, 0x1c));
                }
                let mut rc = [0i32; 4];
                let get: unsafe extern "system" fn(u32, *mut i32, i32) -> i32 = transmute(orig::import(0x0045_3a34));
                if get(rd(this, 0x1c), rc.as_mut_ptr(), 0) != 0 {
                    let val: unsafe extern "system" fn(u32, *const i32) -> i32 = transmute(orig::import(0x0045_3a38));
                    val(rd(this, 0x1c), rc.as_ptr());
                }
                return 0;
            }
            0x14 => return 1,
            0x18 => {
                if w == 0 {
                    let d: *mut u8 = rd(this, 0x44);
                    if !d.is_null() && rd::<u32>(this, 0x50) != 0 {
                        let mut rc = [0i32; 4];
                        orig::thiscall1(0x0041_99f0, rd(this, 0x50), rc.as_mut_ptr() as u32);
                        orig::thiscall2(0x0041_9920, rd(rd::<*const u8>(this, 0x44), 0x2f0), rc.as_mut_ptr() as u32, 1);
                        orig::thiscall1(0x0041_d040, rd(this, 0x44), rc.as_mut_ptr() as u32);
                        orig::thiscall1(0x0041_cfa0, rd(this, 0x44), rc.as_mut_ptr() as u32);
                    }
                    let redraw: unsafe extern "thiscall" fn(*mut u8, u32) -> u32 = transmute(vfn(this, 0xc4));
                    redraw(this, 1);
                }
            }
            0x1c => {
                if w == 0 && rd::<u32>(this, 0x80) != 0 {
                    wr(this, 0x80, 0u32);
                    wr(this, 0x88, 2u32);
                    return 0;
                }
            }
            0x4e => {
                if l == 0 {
                    return 0;
                }
                let code: i32 = rd(l as *const u8, 8);
                if code == -7 {
                    let child = orig::thiscall1(0x0043_5c46, this, rd(l as *const u8, 4));
                    let pos = orig::thiscall2(0x0043_1969, this.add(0x54), child, 0) as *const u8;
                    if pos.is_null() {
                        return 0;
                    }
                    let cur: *const u8 = rd(this, 0x70);
                    if !cur.is_null() && cur != pos {
                        panel_blur(this, cur);
                    }
                    wr(this, 0x70, pos as u32);
                    return 0;
                }
                if code != -2 {
                    return 0;
                }
                if w == 1 || w == 2 {
                    wr(this, 0x88, w);
                    wr(this, 0x80, 0u32);
                    return 0;
                }
                let child = orig::thiscall1(0x0043_5c46, this, rd(l as *const u8, 4));
                let pos = orig::thiscall2(0x0043_1969, this.add(0x54), child, 0) as *const u8;
                let pressed: *mut u8 = rd(pos, 8);
                if !is_radio(pressed) || rd::<u32>(pressed, 0x7c) == 0 {
                    return 0;
                }
                // Find the group the pressed radio button belongs to.
                let mut in_group = 0u32;
                let mut hit = 0u32;
                let mut group: *const u8 = core::ptr::null();
                let mut node: *const u8 = rd(this, 0x58);
                let mut stop = 0u32;
                while !node.is_null() && stop == 0 {
                    let cur = node;
                    node = rd(cur, 0);
                    let item: *mut u8 = rd(cur, 8);
                    if ctrl_id(item) == w && (in_group != 0 || style(item) & 0x2_0000 != 0) {
                        hit = 1;
                    }
                    if is_radio(item) && style(item) & 0x2_0000 != 0 {
                        in_group = 1;
                        group = cur;
                    }
                    stop = hit;
                }
                if in_group != 0 && hit != 0 {
                    let mut node = group;
                    let mut go = hit;
                    while !node.is_null() && go != 0 {
                        let item: *mut u8 = rd(node, 8);
                        node = rd(node, 0);
                        if is_radio(item) {
                            if style(item) & 0x2_0000 != 0 {
                                go = 0;
                            } else if ctrl_id(item) != w {
                                orig::thiscall1(0x0041_fb00, item, 0);
                            }
                        }
                    }
                    return 0;
                }
                let mut node: *const u8 = rd(this, 0x58);
                while !node.is_null() {
                    let item: *mut u8 = rd(node, 8);
                    node = rd(node, 0);
                    if is_radio(item) && style(item) & 0x2_0000 == 0 && ctrl_id(item) != w {
                        orig::thiscall1(0x0041_fb00, item, 0);
                    }
                }
                return 0;
            }
            0x100 => match w {
                9 => {
                    let cur: *const u8 = rd(this, 0x70);
                    if cur.is_null() {
                        return 0;
                    }
                    let back = rd::<u32>(this, 0x7c) != 0;
                    let next: *const u8 = if back { rd(cur, 4) } else { rd(cur, 0) };
                    let target: *const u8 = if !next.is_null() {
                        next
                    } else if back {
                        rd(this, 0x5c)
                    } else {
                        rd(this, 0x58)
                    };
                    wr(this, 0x70, target as u32);
                    let item: *mut u8 = rd(target, 8);
                    if !item.is_null() {
                        orig::thiscall0(0x0043_5e13, item);
                    }
                    return 0;
                }
                0xd => return 0,
                0x10 => wr(this, 0x7c, 1u32),
                0x1b => {
                    finish(this, 2);
                    return 0;
                }
                _ => {}
            },
            0x101 => match w {
                0xd => {
                    finish(this, 1);
                    return 0;
                }
                0x10 => wr(this, 0x7c, 0u32),
                0x1b => {
                    finish(this, 2);
                    return 0;
                }
                _ => {}
            },
            0x200 => {
                let cur: *const u8 = rd(this, 0x70);
                if !cur.is_null() {
                    let item: *mut u8 = rd(cur, 8);
                    if !item.is_null() && orig::thiscall1(0x0043_5fe4, item, 0x0044_25e8) != 0 {
                        panel_blur(this, cur);
                        orig::thiscall0(0x0043_5e13, this);
                        wr(this, 0x70, 0u32);
                    }
                }
            }
            _ => {}
        }
        def(this, msg, w, l)
    }
}

// --- batch 92 --------------------------------------------------------------------------

/// The scope zoom keys shared by the hunt and trophy-room windows: PgUp steps the zoom
/// (field_18 of `z`) up to 3 then 4, PgDn down to 3 then 2, keypad + and - move it by
/// 0.2 within 2..4 (never below 1).
unsafe fn scope_zoom_key(z: *mut u8, key: u32) {
    unsafe {
        let cur: f64 = rd(z, 0x18);
        match key {
            0x21 => {
                if !(cur >= 3.0) {
                    set_scope_zoom(z, 3.0, f64::from_bits(0x3fd5_5555_5555_5556));
                } else if !(cur >= 4.0) {
                    set_scope_zoom(z, 4.0, 0.375);
                }
            }
            0x22 => {
                if cur > 3.0 {
                    set_scope_zoom(z, 3.0, f64::from_bits(0x3fd5_5555_5555_5556));
                } else if cur > 2.0 {
                    set_scope_zoom(z, 2.0, 0.25);
                }
            }
            0x6b | 0x6d => {
                let v = if key == 0x6b {
                    if !(cur >= 4.0) { Some(cur - -0.2) } else { None }
                } else if cur > 2.0 {
                    Some(cur - 0.2)
                } else {
                    None
                };
                if let Some(v) = v {
                    if v >= 1.0 {
                        set_scope_zoom(z, v, 0.5 - 0.5 / v);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Plays hunter call or rattle sound `id` (0xa7, 0xa8) at a random pitch: stops it,
/// rewinds it, then sets its frequency to the base one plus or minus rand() % `spread`
/// and plays it once.
unsafe fn play_varied_call(game: *const u8, id: u32, spread: i32) {
    unsafe {
        let snd = || rd::<*mut u8>(game, 0x128);
        orig::thiscall1(0x0041_9140, snd(), id);
        orig::thiscall2(0x0041_9300, snd(), id, 0);
        orig::thiscall2(0x0041_91e0, snd(), id, 0);
        let mut base = 0i32;
        orig::thiscall2(0x0041_9360, snd(), id, &mut base as *mut i32 as u32);
        let r = crt_rand() % spread;
        let f = if crt_rand() % 2 != 0 { base + r } else { base - r };
        orig::thiscall2(0x0041_91e0, snd(), id, f as u32);
        orig::thiscall2(0x0041_9030, snd(), id, 0);
    }
}

/// 0x0040dc40 (thiscall, ret 12): the hunt view's window procedure. Bar buttons (when
/// no event is up): Aim (4) grabs the cursor, Call (8) and Rattle (0x13) play a call
/// at a random pitch, Scope (0xf) grabs the cursor, Map (0x10) and Quit (0x12) switch
/// screens, Help (0x18) opens help. With the gun up the mouse aims and a click fires;
/// through the scope a click asks the guide about the deer in view (events 0xce-0xd2
/// by its points). Esc or right click puts the gun or scope down, otherwise Esc goes to
/// the map; typing DHDOEINHEAT toggles the doe-in-heat cheat; F10 saves a screenshot.
pub unsafe extern "thiscall" fn hunt_wndproc(this: *mut u8, msg: u32, w: u32, l: u32) -> u32 {
    unsafe {
        let def = |this: *mut u8, msg: u32, w: u32, l: u32| -> u32 {
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32) -> u32 = transmute(vfn(this, 0xa8));
            f(this, msg, w, l)
        };
        if rd::<u32>(this, 0x40) == 0 {
            return def(this, msg, w, l);
        }
        let game = || rd::<*mut u8>(this, 0x48);
        GAME.store(game() as usize, core::sync::atomic::Ordering::Relaxed);
        let aim = || rd::<*mut u8>(rd::<*const u8>(this, 0x3c), 0xa8);
        let scope = || rd::<*mut u8>(rd::<*const u8>(this, 0x3c), 0xa4);
        let up = |b: *mut u8| rd::<u32>(b, 0x7c) != 0;
        let gun = || rd::<*mut u8>(game(), 8);
        let pos = |x: i32, y: i32| {
            let f: unsafe extern "system" fn(i32, i32) -> i32 = transmute(orig::import(0x0045_39fc));
            f(x, y);
        };
        match msg {
            0xf => {
                let mut rc = [0i32; 4];
                let get: unsafe extern "system" fn(u32, *mut i32, i32) -> i32 = transmute(orig::import(0x0045_3a34));
                if get(rd(this, 0x1c), rc.as_mut_ptr(), 0) != 0 {
                    let val: unsafe extern "system" fn(u32, *const i32) -> i32 = transmute(orig::import(0x0045_3a38));
                    val(rd(this, 0x1c), rc.as_ptr());
                }
                return 0;
            }
            0x14 => return 1,
            0x1c => {
                let send: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = transmute(orig::import(0x0045_3a50));
                let p: *const u8 = rd(this, 0x4c);
                send(rd(p, 0x1c), 0x1c, w, l);
                return 0;
            }
            0x4e => {
                if l != 0 && rd::<u32>(game(), 0x14) == 0 && rd::<i32>(l as *const u8, 8) == -2 {
                    match w {
                        4 => {
                            if up(aim()) {
                                grab_cursor(game());
                                if orig::thiscall0(0x0040_b5a0, gun()) != 0 {
                                    orig::thiscall0(0x0040_b4e0, gun());
                                }
                                return 0;
                            }
                        }
                        8 => {
                            play_varied_call(game(), 0xa7, 2000);
                            orig::thiscall0(0x0040_b070, gun());
                        }
                        0x13 => {
                            play_varied_call(game(), 0xa8, 1500);
                            orig::thiscall0(0x0040_b080, gun());
                        }
                        0xf => {
                            if up(scope()) {
                                grab_cursor(game());
                            }
                        }
                        0x10 => {
                            orig::thiscall1(0x0040_6b50, game(), 7);
                        }
                        0x12 => {
                            orig::thiscall1(0x0040_6b50, game(), 4);
                        }
                        0x18 => {
                            orig::thiscall0(0x0040_a620, game());
                        }
                        _ => {}
                    }
                }
            }
            0x100 => match w {
                0x1b => {
                    if up(aim()) {
                        if orig::thiscall0(0x0040_b5a0, gun()) == 0 && orig::thiscall0(0x0040_b5c0, gun()) != 0 {
                            release_cursor();
                            orig::thiscall1(0x0041_fb00, aim(), 0);
                            orig::thiscall0(0x0040_b510, gun());
                        }
                    } else if up(scope()) {
                        release_cursor();
                        orig::thiscall1(0x0041_fb00, scope(), 0);
                    } else {
                        orig::thiscall1(0x0040_6b50, game(), 7);
                    }
                }
                0x21 | 0x22 | 0x6b | 0x6d => scope_zoom_key(rd(this, 0x5c), w),
                _ => {}
            },
            0x102 => {
                if rd::<u32>(this, 0x68) == 0 {
                    let i: u32 = rd(this, 0x64);
                    let c = orig::cdecl1(0x0042_2a20, w as u8 as i8 as i32 as u32) as i32;
                    let want = *((0x0044_b29cusize + i as usize) as *const i8) as i32;
                    if c != want {
                        wr(this, 0x64, 0u32);
                    } else {
                        wr(this, 0x64, i + 1);
                        if i + 1 >= 0xb {
                            wr(this, 0x64, 0u32);
                            let g = gun();
                            wr(g, 0xc0, (rd::<u32>(g, 0xc0) == 0) as u32);
                            wr(game(), 0x1ac, 1u32);
                        }
                    }
                }
            }
            0x104 => {
                if w == 0x79 {
                    orig::thiscall4(0x0040_6410, game(), rd(this, 0x1c), 0x104, 0x79, l);
                }
            }
            0x200 => {
                let dx = (l & 0xffff) as i32 - 0x140;
                let dy = (l >> 16) as i32 - 0xd2;
                if up(aim()) {
                    let g = game();
                    wr(g, 0x190, rd::<i32>(g, 0x190) + dx);
                    let g = game();
                    wr(g, 0x194, rd::<i32>(g, 0x194) + dy);
                    pos(0x140, 0xd2);
                } else if up(scope()) {
                    let (mx, my) = scope_move(dx, dy, rd::<f64>(rd(this, 0x5c), 0x18));
                    let g = game();
                    wr(g, 0x190, rd::<i32>(g, 0x190) + mx);
                    wr(g, 0x194, rd::<i32>(g, 0x194) + my);
                    pos(0x140, 0xd2);
                }
            }
            0x201 => {
                if up(aim()) && orig::thiscall0(0x0040_b5c0, gun()) != 0 && rd::<u32>(game(), 0x14) == 0 {
                    orig::thiscall0(0x0040_b530, gun());
                    wr(this, 0x60, 1u32);
                } else if up(scope()) {
                    let deer = orig::thiscall0(0x0040_c650, rd(game(), 4)) as *const u8;
                    if !deer.is_null() {
                        let pts: i32 = rd(deer, 0x60);
                        let hook = DOE_LINE_HOOK.load(core::sync::atomic::Ordering::Relaxed);
                        let doe = if hook == 0 { 0 } else { transmute::<usize, unsafe fn(*const u8) -> u32>(hook)(deer) };
                        let ev = if doe != 0 {
                            doe
                        } else if pts <= 5 {
                            0xce
                        } else if pts <= 7 {
                            0xcf
                        } else if pts <= 9 {
                            0xd0
                        } else if pts <= 0xb {
                            0xd1
                        } else {
                            0xd2
                        };
                        orig::thiscall1(0x0040_7df0, game(), ev);
                    }
                }
            }
            0x205 => {
                if up(aim()) {
                    if orig::thiscall0(0x0040_b5a0, gun()) == 0 && orig::thiscall0(0x0040_b5c0, gun()) != 0 {
                        release_cursor();
                        orig::thiscall0(0x0040_b510, gun());
                        orig::thiscall1(0x0041_fb00, aim(), 0);
                    }
                } else if up(scope()) {
                    release_cursor();
                    orig::thiscall1(0x0041_fb00, scope(), 0);
                }
            }
            _ => {}
        }
        def(this, msg, w, l)
    }
}

// --- batch 93 --------------------------------------------------------------------------

/// 0x00407e30 (thiscall, ret 8): with `chance` percent odds, plays a random guide line of
/// kind `kind` from the sound bank field_128 (reset with 0x419140 and 0x419300, then played
/// once with 0x419030): 0 = 0xbe/0xbf, 1 = 0xc0-0xc6 (the second and last picks depend on
/// the area field_20: 0xaa gives 0xc1, 0x8d gives 0xc5), 2 = 0xc7/0xc8/0xcd, 3 = 0xc9-0xcc,
/// 4 = 0xce-0xd2, 5 = 0xd3-0xd5, 6 = 0xd6-0xdc, 7 = 0xdd-0xdf.
pub unsafe extern "thiscall" fn guide_speech(this: *mut u8, kind: u32, chance: i32) -> u32 {
    unsafe {
        if rd::<u32>(this, 0x128) == 0 || crt_rand() % 100 >= chance {
            return 0;
        }
        let id: u32 = match kind {
            0 => {
                if crt_rand() % 2 == 0 { 0xbe } else { 0xbf }
            }
            1 => match crt_rand() % 7 {
                0 => 0xc0,
                1 => {
                    if rd::<u32>(this, 0x20) == 0xaa { 0xc1 } else { 0xc0 }
                }
                2 => 0xc2,
                3 => 0xc3,
                4 => 0xc4,
                5 => 0xc5,
                6 => {
                    if rd::<u32>(this, 0x20) != 0x8d { 0xc6 } else { 0xc5 }
                }
                _ => return 0,
            },
            2 => match crt_rand() % 3 {
                0 => 0xc7,
                1 => 0xc8,
                2 => 0xcd,
                _ => return 0,
            },
            3 => match crt_rand() % 4 {
                n @ 0..=3 => 0xc9 + n as u32,
                _ => return 0,
            },
            4 => match crt_rand() % 5 {
                n @ 0..=4 => 0xce + n as u32,
                _ => return 0,
            },
            5 => match crt_rand() % 3 {
                n @ 0..=2 => 0xd3 + n as u32,
                _ => return 0,
            },
            6 => match crt_rand() % 7 {
                n @ 0..=6 => 0xd6 + n as u32,
                _ => return 0,
            },
            7 => match crt_rand() % 3 {
                n @ 0..=2 => 0xdd + n as u32,
                _ => return 0,
            },
            _ => return 0,
        };
        orig::thiscall1(0x0041_9140, rd(this, 0x128), id);
        orig::thiscall2(0x0041_9300, rd(this, 0x128), id, 0);
        orig::thiscall2(0x0041_9030, rd(this, 0x128), id, 0)
    }
}

// --- batch 94 --------------------------------------------------------------------------

type Rect = [i32; 4];

unsafe fn rect_api(slot: u32) -> usize {
    unsafe { orig::import(slot) as usize }
}
unsafe fn set_rect(r: &mut Rect, l: i32, t: i32, rr: i32, b: i32) {
    unsafe {
        let f: unsafe extern "system" fn(*mut i32, i32, i32, i32, i32) -> i32 = transmute(rect_api(0x0045_3a3c));
        f(r.as_mut_ptr(), l, t, rr, b);
    }
}
unsafe fn intersect_rect(d: &mut Rect, a: *const i32, b: *const i32) {
    unsafe {
        let f: unsafe extern "system" fn(*mut i32, *const i32, *const i32) -> i32 = transmute(rect_api(0x0045_3a70));
        f(d.as_mut_ptr(), a, b);
    }
}
unsafe fn rect_empty(r: &Rect) -> bool {
    unsafe {
        let f: unsafe extern "system" fn(*const i32) -> i32 = transmute(rect_api(0x0045_39e8));
        f(r.as_ptr()) != 0
    }
}
unsafe fn offset_rect(r: &mut Rect, dx: i32, dy: i32) {
    unsafe {
        let f: unsafe extern "system" fn(*mut i32, i32, i32) -> i32 = transmute(rect_api(0x0045_3a18));
        f(r.as_mut_ptr(), dx, dy);
    }
}
unsafe fn read_rect(p: *const u8) -> Rect {
    unsafe { [rd(p, 0), rd(p, 4), rd(p, 8), rd(p, 0xc)] }
}

/// DirectDraw Blt(dst, dst_rect, src, src_rect, flags, 0); a failure goes to the display's
/// error handler (0x41d990 on game field_80) when `report` is set.
unsafe fn dd_blt(game: *const u8, dst: *mut u8, dr: *const i32, src: u32, sr: *const i32, flags: u32, report: bool) {
    unsafe {
        let blt: unsafe extern "system" fn(*mut u8, *const i32, u32, *const i32, u32, u32) -> u32 = transmute(vfn(dst, 0x14));
        let hr = blt(dst, dr, src, sr, flags, 0);
        if report && hr != 0 {
            orig::thiscall1(0x0041_d990, rd(game, 0x80), hr);
        }
    }
}

/// SetColorKey(DDCKEY_SRCBLT) on the surface of picture `pic` to colour `k` (both ends).
unsafe fn set_src_key(pic: *mut u8, k: u32) {
    unsafe {
        let s: *mut u8 = rd(pic, 8);
        if !s.is_null() {
            let key = [k, k];
            let f: unsafe extern "system" fn(*mut u8, u32, *const u32) -> u32 = transmute(vfn(s, 0x74));
            f(s, 8, key.as_ptr());
        }
    }
}

/// 0x00416210 (thiscall): renders the rifle scope. It saves the part of the play view
/// under the scope window (field_10, placed at the frame's rectangle), copies the
/// background from the backdrop into the scope picture field_14 (in two parts when the
/// view wraps around the panorama's right edge), redraws every sprite of the scene list
/// (tail first) magnified by the zoom field_18 into it, puts the scope frame (field_4)
/// over it, restores the play view and shows the result in the frame's rectangle.
pub unsafe extern "thiscall" fn render_scope(this: *mut u8) {
    unsafe {
        let game: *mut u8 = rd(this, 8);
        if game.is_null() || rd::<u32>(rd::<*const u8>(game, 0x118), 4) == 0 || rd::<u32>(rd::<*const u8>(game, 0x80), 0x2ec) == 0 {
            return;
        }
        let view = || rd::<*mut u8>(rd::<*const u8>(this, 8), 0x118);
        let back = || rd::<*mut u8>(rd::<*const u8>(rd::<*const u8>(this, 8), 0x80), 0x2ec);
        let pic: *mut u8 = rd(this, 0x14);
        let mut pic_rc: Rect = [0; 4];
        set_rect(&mut pic_rc, 0, 0, rd(pic, 0x14), rd(pic, 0x18));
        // Not in the original: when the art pack draws a lens circle wider than the
        // game's magnified square (field_0c), the square grows around its own centre
        // (so the aim point stays put) until it holds the whole circle.
        let hook = SCOPE_LENS_HOOK.load(core::sync::atomic::Ordering::Relaxed);
        if hook != 0 {
            let fr: *mut u8 = rd(this, 4);
            let fi: *const u8 = if fr.is_null() { core::ptr::null() } else { rd(fr, 0x74) };
            let fp: *const u8 = if fr.is_null() { core::ptr::null() } else { rd(fr, 0x84) };
            let zr: *mut i32 = rd(this, 0xc);
            if !fi.is_null() && !fp.is_null() && !zr.is_null() {
                let f: unsafe fn(*mut u8, *const i32, *mut i32) -> bool = transmute(hook);
                let mut b: Rect = [0; 4];
                if f(rd(fp, 8), fi.add(4) as *const i32, b.as_mut_ptr()) {
                    let z = [*zr, *zr.add(1), *zr.add(2), *zr.add(3)];
                    // Centre times two, to stay in whole pixels.
                    let (cx2, cy2) = (z[0] + z[2], z[1] + z[3]);
                    let hx2 = (z[2] - z[0]).max(cx2 - 2 * b[0]).max(2 * b[2] - cx2);
                    let hy2 = (z[3] - z[1]).max(cy2 - 2 * b[1]).max(2 * b[3] - cy2);
                    let n = [
                        ((cx2 - hx2) / 2).max(0),
                        ((cy2 - hy2) / 2).max(0),
                        ((cx2 + hx2 + 1) / 2).min(pic_rc[2]),
                        ((cy2 + hy2 + 1) / 2).min(pic_rc[3]),
                    ];
                    if n != z {
                        for (i, v) in n.iter().enumerate() {
                            *zr.add(i) = *v;
                        }
                        orig::thiscall0(0x0041_6190, this);
                    }
                }
            }
        }
        let frame: *mut u8 = rd(this, 4);
        let mut frame_rc: Rect = [0; 4];
        let get_rect: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(frame, 0x30));
        get_rect(frame, frame_rc.as_mut_ptr());
        let mut clip: Rect = [0; 4];
        orig::thiscall1(0x0041_99f0, view(), clip.as_mut_ptr() as u32);
        let c0 = clip;
        intersect_rect(&mut clip, c0.as_ptr(), frame_rc.as_ptr());
        if rect_empty(&clip) {
            return;
        }
        let mut src: Rect = read_rect(rd(this, 0x10));
        offset_rect(&mut src, frame_rc[0], frame_rc[1]);
        orig::thiscall2(0x0041_9920, view(), src.as_mut_ptr() as u32, 1);
        let vs: *mut u8 = rd(view(), 4);
        let w: i32 = rd(vs, 0x14);
        if src[3] > rd::<i32>(vs, 0x18) {
            return;
        }
        let mut split = false;
        let mut a: Rect;
        let mut b: Rect = [0; 4];
        if src[0] >= w {
            offset_rect(&mut src, -w, 0);
            a = src;
        } else if src[2] > w {
            a = [0; 4];
            set_rect(&mut a, src[0], src[1], w, src[3]);
            set_rect(&mut b, 0, src[1], src[2] - w, src[3]);
            split = true;
        } else {
            a = src;
        }
        let mut saved_rc: Rect = [0; 4];
        let mut view_rc: Rect = [0; 4];
        let saved_surf: u32 = rd(view(), 8);
        let vs2: *mut u8 = rd(view(), 4);
        orig::thiscall1(0x0041_99f0, view(), saved_rc.as_mut_ptr() as u32);
        orig::thiscall1(0x0041_9990, view(), view_rc.as_mut_ptr() as u32);
        let wraps = view_rc[2] > w;
        let dst: *const u8 = rd(this, 0xc);
        let fetch = |r: &mut Rect| {
            let f: unsafe extern "thiscall" fn(*mut u8, *mut u8, *mut i32, u32, u32) -> u32 = transmute(0x0041_c8e0usize);
            let hook = SCOPE_PIECE_HOOK.load(core::sync::atomic::Ordering::Relaxed);
            let tell = |piece: &Rect, start: bool| {
                if hook != 0 {
                    let h: unsafe fn(*mut u8, *const i32, bool) = transmute(hook);
                    h(rd(back(), 8), piece.as_ptr(), start);
                }
            };
            let piece = *r;
            tell(&piece, true);
            f(rd(vs2, 0xc), back(), r.as_mut_ptr(), 0, 0);
            tell(&piece, false);
        };
        let pic_surf = || rd::<*mut u8>(rd::<*const u8>(this, 0x14), 8);
        if split {
            let mut d1: Rect = read_rect(dst);
            let mut d2: Rect = read_rect(dst);
            let cut = ftol((a[2] - a[0]) as f64 * rd::<f64>(this, 0x18)) + rd::<i32>(dst, 0);
            d1[2] = cut;
            d2[0] = cut;
            fetch(&mut a);
            let r: Rect = [0, 0, a[2] - a[0], a[3] - a[1]];
            dd_blt(game, pic_surf(), d1.as_ptr(), rd(back(), 8), r.as_ptr(), 0x100_0000, true);
            fetch(&mut b);
            let r: Rect = [0, 0, b[2] - b[0], b[3] - b[1]];
            dd_blt(game, pic_surf(), d2.as_ptr(), rd(back(), 8), r.as_ptr(), 0x100_0000, true);
        } else {
            fetch(&mut a);
            let r: Rect = [0, 0, a[2] - a[0], a[3] - a[1]];
            dd_blt(game, pic_surf(), dst as *const i32, rd(back(), 8), r.as_ptr(), 0x100_0000, true);
        }
        let hook = SCOPE_PIECE_HOOK.load(core::sync::atomic::Ordering::Relaxed);
        if hook != 0 {
            let h: unsafe fn(*mut u8, *const i32, bool) = transmute(hook);
            h(rd(back(), 8), core::ptr::null(), false);
        }
        let dst: *const u8 = rd(this, 0xc);
        let mut lens: Rect = read_rect(dst);
        let list: *const u8 = rd(rd::<*const u8>(this, 8), 0xb4);
        let copy: unsafe extern "thiscall" fn(*mut u8, *mut u8, *mut u8, *const u8, i32, i32) -> u32 = transmute(0x0041_9af0usize);
        copy(view(), vs2, rd(this, 0x14), dst, src[0], src[1]);
        orig::thiscall2(0x0041_9920, view(), lens.as_mut_ptr() as u32, 1);
        lens[2] = src[2] + lens[0] - src[0];
        lens[3] = src[3] + lens[1] - src[1];
        let mut lens2: Rect = lens;
        if split {
            lens[2] = w;
            offset_rect(&mut lens2, -w, 0);
            lens2[0] = 0;
        } else {
            if lens2[2] + 100 > w {
                offset_rect(&mut lens2, -w, 0);
            } else {
                offset_rect(&mut lens2, w, 0);
            }
            lens2[2] += 100;
        }
        let bk = back();
        wr(bk, 0x20, 1u32);
        set_src_key(bk, 1);
        let bw: i32 = rd(back(), 0x14);
        let bh: i32 = rd(back(), 0x18);
        let zoom = || rd::<f64>(this, 0x18);
        let mut node = list;
        while !node.is_null() {
            let next: *const u8 = rd(node, 4);
            let spr: *mut u8 = rd(node, 8);
            node = next;
            let mut sr: Rect = [0; 4];
            let gr: unsafe extern "thiscall" fn(*mut u8, *mut i32) -> u32 = transmute(vfn(spr, 0x30));
            gr(spr, sr.as_mut_ptr());
            let mut i1: Rect = [0; 4];
            intersect_rect(&mut i1, sr.as_ptr(), lens.as_ptr());
            let mut i2: Rect = [0; 4];
            intersect_rect(&mut i2, sr.as_ptr(), lens2.as_ptr());
            if rect_empty(&i1) && rect_empty(&i2) {
                continue;
            }
            let vx: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(spr, 0x94));
            let x = vx(spr);
            let vy: unsafe extern "thiscall" fn(*mut u8) -> i32 = transmute(vfn(spr, 0x98));
            let y = vy(spr);
            let scale: f64 = rd(spr, 0xf8);
            let (dx, dy) = if !rect_empty(&i2) && sr[2] <= w {
                (x + w - src[0], y - src[1])
            } else if !split && wraps && view_rc[0] > src[0] && sr[2] > w {
                (x - src[0] - w, y - src[1])
            } else {
                (x - src[0], y - src[1])
            };
            let fdx = dx as f64;
            let fdy = dy as f64;
            let mut sx = ftol(zoom() * fdx - -0.5) + src[0];
            let mut sy = ftol(zoom() * fdy - -0.5) + src[1];
            let mut s2 = scale * zoom();
            let fr: *const u8 = rd(spr, 0x74);
            let fw = if fr.is_null() { 0 } else { rd::<i32>(fr, 0xc) - rd::<i32>(fr, 4) };
            let fwf = fw as f64;
            if ftol(fwf * s2 - -0.5) > bw {
                s2 = bw as f64 / fwf;
            }
            let fr: *const u8 = rd(spr, 0x74);
            let fh = if fr.is_null() { 0 } else { rd::<i32>(fr, 0x10) - rd::<i32>(fr, 8) };
            let fhf = fh as f64;
            if ftol(fhf * s2 - -0.5) > bh {
                let t = bh as f64 / fhf;
                if t < s2 {
                    s2 = t;
                }
            }
            let ratio = s2 / scale;
            let d = zoom() - ratio;
            if !(d == 0.0 || d.is_nan()) {
                let f10: *const u8 = rd(this, 0x10);
                let f0c: *const u8 = rd(this, 0xc);
                let ox = rd::<i32>(f10, 0) - rd::<i32>(f0c, 0);
                let t1 = ftol(ox as f64 * ratio / zoom() - -0.5);
                let t2 = ftol(d * fdx - -0.5);
                sx += rd::<i32>(f10, 0) - t1 - t2 - rd::<i32>(f0c, 0);
                let f10: *const u8 = rd(this, 0x10);
                let f0c: *const u8 = rd(this, 0xc);
                let oy = rd::<i32>(f10, 4) - rd::<i32>(f0c, 4);
                let t3 = ftol(oy as f64 * ratio / zoom() - -0.5);
                let t4 = ftol(d * fdy - -0.5);
                sy += rd::<i32>(f10, 4) - t3 - t4 - rd::<i32>(f0c, 4);
            }
            set_scale(spr, s2);
            place_scaled(spr, sx, sy);
            let draw: unsafe extern "thiscall" fn(*mut u8, u32, *mut u8, u32) -> u32 = transmute(vfn(spr, 0x6c));
            draw(spr, rd(this, 0xc), back(), 1);
            set_scale(spr, scale);
            place_scaled(spr, x, y);
        }
        let frame: *mut u8 = rd(this, 4);
        let frame_src: Rect = read_rect((rd::<*const u8>(frame, 0x74)).add(4));
        let fpic: *mut u8 = rd(frame, 0x84);
        let old_key: u32 = rd(fpic, 0x20);
        wr(fpic, 0x20, 2u32);
        set_src_key(fpic, 2);
        let fpic: *mut u8 = rd(rd::<*const u8>(this, 4), 0x84);
        dd_blt(game, pic_surf(), pic_rc.as_ptr(), rd(fpic, 8), frame_src.as_ptr(), 0x100_8000, true);
        let fpic: *mut u8 = rd(rd::<*const u8>(this, 4), 0x84);
        wr(fpic, 0x20, old_key);
        set_src_key(fpic, old_key);
        let restore: unsafe extern "thiscall" fn(*mut u8, *mut u8, u32, *const i32, i32, i32) -> u32 = transmute(0x0041_9af0usize);
        restore(view(), vs2, saved_surf, saved_rc.as_ptr(), view_rc[0], view_rc[1]);
        orig::thiscall0(0x0041_a380, view());
        let vsurf: *mut u8 = rd(rd::<*const u8>(view(), 8), 8);
        dd_blt(game, vsurf, frame_rc.as_ptr(), rd(rd::<*const u8>(this, 0x14), 8), pic_rc.as_ptr(), 0x100_8000, false);
        orig::thiscall0(0x0041_a3a0, view());
    }
}

// --- batch 95 --------------------------------------------------------------------------

/// 0x00414960 (thiscall): records the trophy just taken (game field_14) in the top-five
/// table kept in the app profile (sections First..Fifth, entries Name, Time, Info). Info
/// packs the deer's points << 10 with flags: area 0xaa 4, 0xab 1, 0x8d 2; weapon 0x15
/// 0x80, 0x16 0x100, 7 0x200; 0x40 / 0x10 / 0x20 when fields 1a0 / 1a4 / 19c are clear,
/// 8 when field_1ac is set. Ranks compare Info & 0xfff0; the new entry goes at the first
/// rank it reaches, lower ones shift down, field_5c gets the rank (1-5). Then the window
/// is updated; returns 1 when the trophy made the table.
pub unsafe extern "thiscall" fn save_trophy_score(this: *mut u8) -> u32 {
    unsafe {
        let game: *const u8 = rd(this, 0x44);
        if game.is_null() || rd::<u32>(game, 0x14) == 0 {
            return 0;
        }
        let mut ct = [0u32; 2];
        let now: unsafe extern "system" fn(*mut u32) -> *mut u32 = transmute(0x0043_16cdusize);
        now(ct.as_mut_ptr());
        let time = ct[0];
        let mut names = [0u32; 5];
        for n in names.iter_mut() {
            orig::thiscall0(0x0043_6087, n as *mut u32 as *mut u8);
        }
        let game: *const u8 = rd(this, 0x44);
        let mut points: u32 = rd(rd::<*const u8>(game, 0x14), 0x60);
        coat_hook(COAT_POINTS, rd(game, 0x14), &mut points as *mut u32 as *mut u8);
        let mut info: u32 = points << 10;
        let area: u32 = rd(game, 0x20);
        let weapon: u32 = rd(game, 0x1a8);
        if area == 0xaa {
            info |= 4;
        }
        if area == 0xab {
            info |= 1;
        }
        if weapon == 0x15 {
            info |= 0x80;
        }
        if area == 0x8d {
            info |= 2;
        }
        if rd::<u32>(game, 0x1a0) == 0 {
            info |= 0x40;
        }
        if weapon == 0x16 {
            info |= 0x100;
        }
        if rd::<u32>(game, 0x1a4) == 0 {
            info |= 0x10;
        }
        if rd::<u32>(game, 0x19c) == 0 {
            info |= 0x20;
        }
        if rd::<u32>(game, 0x1ac) != 0 {
            info |= 8;
        }
        if weapon == 7 {
            info |= 0x200;
        }
        const RANK: [u32; 5] = [0x0044_b390, 0x0044_b378, 0x0044_b370, 0x0044_b368, 0x0044_b360];
        const NAME: u32 = 0x0044_b1fc;
        const TIME: u32 = 0x0044_b388;
        const INFO: u32 = 0x0044_b380;
        let app = || rd::<*mut u8>(this, 0x48);
        let get_int = |sec: u32, key: u32| orig::thiscall3(0x0043_c7ff, app(), sec, key, 0);
        let mut times = [0u32; 5];
        for (k, &sec) in RANK.iter().enumerate() {
            times[k] = get_int(sec, TIME);
        }
        let mut infos = [0u32; 5];
        for (k, &sec) in RANK.iter().enumerate() {
            infos[k] = get_int(sec, INFO);
        }
        for (k, &sec) in RANK.iter().enumerate() {
            let mut tmp = 0u32;
            orig::thiscall4(0x0043_c86b, app(), &mut tmp as *mut u32 as u32, sec, NAME, 0);
            orig::thiscall1(0x0043_6286, &mut names[k] as *mut u32 as *mut u8, &tmp as *const u32 as u32);
            orig::thiscall0(0x0043_61d2, &mut tmp as *mut u32 as *mut u8);
        }
        let write_str = |sec: u32, key: u32, v: u32| orig::thiscall3(0x0043_9d27, app(), sec, key, v);
        let write_int = |sec: u32, key: u32, v: u32| orig::thiscall3(0x0043_9cb2, app(), sec, key, v);
        let key = info & 0xfff0;
        let rank = (0..5).find(|&k| !((key as i32) < ((infos[k] & 0xfff0) as i32)));
        let saved = if let Some(k) = rank {
            let sec = RANK[k];
            write_str(sec, NAME, rd(rd::<*const u8>(this, 0x44), 0x198));
            write_int(sec, TIME, time);
            write_int(sec, INFO, info);
            for j in k..4 {
                let sec = RANK[j + 1];
                write_str(sec, NAME, names[j]);
                write_int(sec, TIME, times[j]);
                write_int(sec, INFO, infos[j]);
            }
            wr(this, 0x5c, k as u32 + 1);
            let mut coat = [0u8; 32];
            coat_hook(COAT_BAGGED, rd(rd::<*const u8>(this, 0x44), 0x14), coat.as_mut_ptr());
            // The last trophy fell off the table: its coat goes too (a null value deletes).
            if times[4] != 0 && times[4] != time {
                write_str(COATS.as_ptr() as u32, coat_entry(times[4]).as_ptr() as u32, 0);
            }
            if coat[0] != 0 {
                write_str(COATS.as_ptr() as u32, coat_entry(time).as_ptr() as u32, coat.as_ptr() as u32);
            }
            1
        } else {
            0
        };
        let update: unsafe extern "system" fn(u32) -> i32 = transmute(orig::import(0x0045_3a04));
        update(rd(this, 0x1c));
        for n in names.iter_mut() {
            orig::thiscall0(0x0043_61d2, n as *mut u32 as *mut u8);
        }
        saved
    }
}

// --- batch 96 --------------------------------------------------------------------------

/// 0x00401240 (thiscall): forwards to 0x406300 on the object at field_c4.
pub unsafe extern "thiscall" fn fwd_c4_406300(this: *mut u8) -> u32 {
    unsafe { orig::thiscall0(0x0040_6300, rd::<*mut u8>(this, 0xc4)) }
}

/// 0x004177b0 (thiscall): draws this sprite with 0x4189b0 only when it is unscaled (the
/// scale at +0xf8 is exactly 1.0, or NaN as the x87 compare reports it).
pub unsafe extern "thiscall" fn draw_if_unscaled(this: *mut u8) -> u32 {
    unsafe {
        let s: f64 = rd(this, 0xf8);
        if s == 1.0 || s.is_nan() {
            orig::thiscall0(0x0041_89b0, this)
        } else {
            0
        }
    }
}

// --- batch 97 --------------------------------------------------------------------------

/// Not in the original: with an art pack the mod writes the trophy room's text itself, in
/// colors that can be read on the pack's wall (dh-ddraw's trophy_text.rs).
/// `fn(hdc, text, length, x, y, the trophy just taken) -> bool`; true when it does.
pub static TROPHY_TEXT_HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
unsafe fn trophy_text_hook(hdc: u32, text: u32, len: i32, x: i32, y: i32, new: bool) -> bool {
    let hook = TROPHY_TEXT_HOOK.load(core::sync::atomic::Ordering::Relaxed);
    if hook == 0 {
        return false;
    }
    let f: unsafe fn(u32, *const u8, i32, i32, i32, bool) -> bool = unsafe { transmute(hook) };
    unsafe { f(hdc, text as *const u8, len, x, y, new) }
}

/// 0x00415150 (thiscall, ret 24): draws one entry of the top-five trophy table on `hdc`:
/// the antler picture (image 0x23 from bank field_a8 of the game, frame 3..0 by points
/// 1-6, 7-10, 11-16, 17-20) at (`x`, `y`) in the scene list, and the entry's text (point
/// size, hunter, "Cheated!", date, weapon, location, other options) in a 100x300 box
/// at (`tx`, `ty`): black, then one pixel down-right in red for the rank just set
/// (field_5c) or yellow otherwise. `section` (First..Fifth) is a CString passed by
/// value, destroyed here. Nothing is drawn for an empty entry (Time 0).
pub unsafe extern "thiscall" fn draw_trophy_entry(this: *mut u8, hdc: u32, mut section: u32, x: u32, y: u32, tx: i32, ty: i32) -> u32 {
    unsafe {
        let cs = |p: &mut u32| p as *mut u32 as *mut u8;
        let mut text = 0u32;
        let mut rc: Rect = [0, 0, 0x64, 0x12c];
        orig::thiscall0(0x0043_6087, cs(&mut text));
        let app = || rd::<*mut u8>(this, 0x48);
        let info = orig::thiscall3(0x0043_c7ff, app(), section, 0x0044_b380, 0x154);
        let mut time = orig::thiscall3(0x0043_c7ff, app(), section, 0x0044_b388, 0);
        if time == 0 {
            orig::thiscall0(0x0043_61d2, cs(&mut text));
            orig::thiscall0(0x0043_61d2, cs(&mut section));
            return 0;
        }
        let m = orig::cdecl1(0x0043_31a5, 0xf4) as *mut u8;
        let spr = if m.is_null() {
            m
        } else {
            let g: *const u8 = rd(this, 0x44);
            let f: unsafe extern "thiscall" fn(*mut u8, u32, u32, u32, u32, u32, u32) -> *mut u8 = transmute(0x0041_7ad0usize);
            f(m, 0, 0, 0, rd(g, 0xa8), 0x23, rd(g, 0x124))
        };
        orig::thiscall2(0x0041_7c60, spr, rd(rd::<*const u8>(rd::<*const u8>(this, 0x44), 0x80), 0x2e8), 0);
        let points = (info as i32) >> 10;
        let frame = match points {
            1..=6 => Some(3),
            7..=10 => Some(2),
            11..=16 => Some(1),
            17..=20 => Some(0),
            _ => None,
        };
        let mut coat = 0u32;
        orig::thiscall4(0x0043_c86b, app(), cs(&mut coat) as u32, COATS.as_ptr() as u32, coat_entry(time).as_ptr() as u32, 0);
        // A doe of the mod: in the place of the smallest buck.
        let doe = points == 0 && coat != 0 && core::slice::from_raw_parts(coat as *const u8, 3) == b"doe";
        let frame = if doe { Some(3) } else { frame };
        if let Some(fr) = frame {
            orig::thiscall1(0x0041_8130, spr, fr);
        }
        coat_hook(COAT_MOUNT, coat as *mut u8, spr);
        orig::thiscall0(0x0043_61d2, cs(&mut coat));
        orig::thiscall2(0x0041_7fe0, spr, x, y);
        orig::thiscall1(0x0041_6ec0, (rd::<*mut u8>(this, 0x44)).add(0xac), spr as u32);
        let format: unsafe extern "C" fn(*mut u8, u32, i32) = transmute(0x0043_15d6usize);
        format(cs(&mut text), if doe { c"Doe\n\r".as_ptr() as u32 } else { 0x0044_b4e4 }, points);
        let mut name = 0u32;
        orig::thiscall4(0x0043_c86b, app(), &mut name as *mut u32 as u32, section, 0x0044_b1fc, 0);
        let mut r1 = 0u32;
        let mut r2 = 0u32;
        let cat_sz: unsafe extern "system" fn(*mut u32, u32, *const u32) -> *mut u32 = transmute(0x0043_63f0usize);
        cat_sz(&mut r1, 0x0044_b4d8, &name);
        let cat_zs: unsafe extern "system" fn(*mut u32, *const u32, u32) -> *mut u32 = transmute(0x0043_637cusize);
        cat_zs(&mut r2, &r1, 0x0044_b4d4);
        orig::thiscall1(0x0043_64ff, cs(&mut text), &r2 as *const u32 as u32);
        orig::thiscall0(0x0043_61d2, cs(&mut r2));
        orig::thiscall0(0x0043_61d2, cs(&mut r1));
        orig::thiscall0(0x0043_61d2, cs(&mut name));
        let add = |text: &mut u32, s: u32| {
            orig::thiscall1(0x0043_64c3, text as *mut u32 as *mut u8, s);
        };
        if info & 8 != 0 {
            add(&mut text, 0x0044_b4c8);
        }
        let mut date = 0u32;
        orig::thiscall2(0x0043_16e0, cs(&mut time), &mut date as *mut u32 as u32, 0x0044_b4ac);
        orig::thiscall1(0x0043_64ff, cs(&mut text), &date as *const u32 as u32);
        orig::thiscall0(0x0043_61d2, cs(&mut date));
        if info & 0x100 != 0 {
            add(&mut text, 0x0044_b498);
        } else if info & 0x80 != 0 {
            add(&mut text, 0x0044_b488);
        } else if info & 0x200 != 0 {
            add(&mut text, 0x0044_b478);
        }
        if info & 1 != 0 {
            add(&mut text, 0x0044_b460);
        } else if info & 2 != 0 {
            add(&mut text, 0x0044_b448);
        } else if info & 4 != 0 {
            add(&mut text, 0x0044_b434);
        }
        if info & 0x20 == 0 {
            add(&mut text, 0x0044_b410);
            if info & 0x40 == 0 {
                add(&mut text, 0x0044_b3fc);
            }
            if info & 0x10 == 0 {
                add(&mut text, 0x0044_b3c0);
            }
        } else if info & 0x40 == 0 {
            add(&mut text, 0x0044_b3d8);
            if info & 0x10 == 0 {
                add(&mut text, 0x0044_b3c0);
            }
        } else if info & 0x10 == 0 {
            add(&mut text, 0x0044_b398);
        }
        offset_rect(&mut rc, tx, ty);
        let color: unsafe extern "system" fn(u32, u32) -> u32 = transmute(orig::import(0x0045_3624));
        let draw: unsafe extern "system" fn(u32, u32, i32, *mut i32, u32) -> i32 = transmute(orig::import(0x0045_39f0));
        let len = |t: u32| *((t - 8) as *const i32);
        let rank: u32 = rd(this, 0x5c);
        const RANK: [u32; 5] = [0x0044_b390, 0x0044_b378, 0x0044_b370, 0x0044_b368, 0x0044_b360];
        let mine = (1..=5).contains(&rank) && {
            let a = core::ffi::CStr::from_ptr(section as *const core::ffi::c_char);
            let b = core::ffi::CStr::from_ptr(RANK[rank as usize - 1] as *const core::ffi::c_char);
            a == b
        };
        let r = if trophy_text_hook(hdc, text, len(text), tx, ty, mine) {
            0
        } else {
            color(hdc, 0);
            draw(hdc, text, len(text), rc.as_mut_ptr(), 0x10);
            offset_rect(&mut rc, 1, 1);
            color(hdc, if mine { 0xff } else { 0xffff });
            draw(hdc, text, len(text), rc.as_mut_ptr(), 0x10)
        };
        orig::thiscall0(0x0043_61d2, cs(&mut text));
        orig::thiscall0(0x0043_61d2, cs(&mut section));
        r as u32
    }
}
