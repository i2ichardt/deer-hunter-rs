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
unsafe fn derived_ctor(this: *mut u8, base: u32, vtable: u32) -> *mut u8 {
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
