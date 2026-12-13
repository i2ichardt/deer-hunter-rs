//! Scalar deleting destructors (`delete obj` support the compiler generates per class)
//! and constructors that only chain to the base class and set fields.

use crate::engine::small::derived_ctor;
use crate::orig::{self, wr};

/// Shared body of a scalar deleting destructor.
unsafe fn deleting_dtor(this: *mut u8, flags: u32, dtor: u32) -> *mut u8 {
    unsafe {
        orig::thiscall0(dtor, this);
        if flags & 1 != 0 {
            orig::cdecl1(0x0043_31e1, this as u32);
        }
    }
    this
}

/// 0x00401060 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x401080,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00401060(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x401080) }
}

/// 0x00401360 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x401380,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00401360(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x401380) }
}

/// 0x004020a0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x4021e0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_004020a0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x4021e0) }
}

/// 0x00402520 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x402640,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00402520(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x402640) }
}

/// 0x00402870 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x402890,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00402870(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x402890) }
}

/// 0x00403680 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41e110,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00403680(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41e110) }
}

/// 0x004036a0 (thiscall): constructor: base 0x41e140, vtable 0x441548, `field_8 = 0`, `field_10 = 0`, `field_c = 0`, `field_14 = 0`.
pub unsafe extern "thiscall" fn ctor_004036a0(this: *mut u8) -> *mut u8 {
    unsafe { derived_ctor(this, 0x41e140, 0x441548); wr(this, 8, 0u32); wr(this, 0x10, 0u32); wr(this, 0xc, 0u32); wr(this, 0x14, 0u32); }
    this
}

/// 0x004036d0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x4036c0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_004036d0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x4036c0) }
}

/// 0x00403770 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x4036f0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00403770(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x4036f0) }
}

/// 0x00403790 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x4037b0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00403790(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x4037b0) }
}

/// 0x00406040 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x406060,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00406040(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x406060) }
}

/// 0x00409350 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x409370,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00409350(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x409370) }
}

/// 0x004093c0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x4093e0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_004093c0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x4093e0) }
}

/// 0x0040a6b0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x40a6d0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0040a6b0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x40a6d0) }
}

/// 0x0040a8e0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x40a900,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0040a8e0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x40a900) }
}

/// 0x0040ac50 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x40ac70,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0040ac50(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x40ac70) }
}

/// 0x0040b750 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x40b770,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0040b750(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x40b770) }
}

/// 0x0040b9f0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x40ba10,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0040b9f0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x40ba10) }
}

/// 0x0040c790 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x40c7b0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0040c790(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x40c7b0) }
}

/// 0x0040cb00 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x40cb20,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0040cb00(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x40cb20) }
}

/// 0x0040d6d0 (thiscall): constructor: base 0x41bd50, vtable 0x441a00, `field_4c = 0`, `field_48 = 0`, `field_3c = 0`, `field_50 = 0`, `field_54 = 0`, `field_58 = 0`, `field_5c = 0`, `field_64 = 0`, `field_68 = 0`, `field_60 = 0`, `field_40 = 0`, `field_44 = 0xffffffff`.
pub unsafe extern "thiscall" fn ctor_0040d6d0(this: *mut u8) -> *mut u8 {
    unsafe { derived_ctor(this, 0x41bd50, 0x441a00); wr(this, 0x4c, 0u32); wr(this, 0x48, 0u32); wr(this, 0x3c, 0u32); wr(this, 0x50, 0u32); wr(this, 0x54, 0u32); wr(this, 0x58, 0u32); wr(this, 0x5c, 0u32); wr(this, 0x64, 0u32); wr(this, 0x68, 0u32); wr(this, 0x60, 0u32); wr(this, 0x40, 0u32); wr(this, 0x44, 0xffffffffu32); }
    this
}

/// 0x0040d710 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x40d730,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0040d710(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x40d730) }
}

/// 0x0040ecc0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x40ece0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0040ecc0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x40ece0) }
}

/// 0x0040f360 (thiscall): constructor: base 0x41bd50, vtable 0x441c38, `field_44 = 0`, `field_40 = 0`, `field_48 = 0`, `field_4c = 0`, `field_50 = 0`, `field_58 = 0`, `field_54 = 0`, `field_60 = 0`, `field_5c = 0`, `field_64 = 0`, `field_68 = 0`, `field_6c = 0`, `field_80 = 0`, `field_84 = 0`, `field_3c = 0`.
pub unsafe extern "thiscall" fn ctor_0040f360(this: *mut u8) -> *mut u8 {
    unsafe { derived_ctor(this, 0x41bd50, 0x441c38); wr(this, 0x44, 0u32); wr(this, 0x40, 0u32); wr(this, 0x48, 0u32); wr(this, 0x4c, 0u32); wr(this, 0x50, 0u32); wr(this, 0x58, 0u32); wr(this, 0x54, 0u32); wr(this, 0x60, 0u32); wr(this, 0x5c, 0u32); wr(this, 0x64, 0u32); wr(this, 0x68, 0u32); wr(this, 0x6c, 0u32); wr(this, 0x80, 0u32); wr(this, 0x84, 0u32); wr(this, 0x3c, 0u32); }
    this
}

/// 0x0040f3b0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x40f3d0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0040f3b0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x40f3d0) }
}

/// 0x00410780 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x4107a0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00410780(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x4107a0) }
}

/// 0x004112a0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x4112c0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_004112a0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x4112c0) }
}

/// 0x00411920 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x411940,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00411920(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x411940) }
}

/// 0x00412570 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x412590,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00412570(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x412590) }
}

/// 0x00412cb0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x412cd0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00412cb0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x412cd0) }
}

/// 0x00414280 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x4142a0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00414280(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x4142a0) }
}

/// 0x00415b20 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x415c40,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00415b20(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x415c40) }
}

/// 0x00415ef0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x416120,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00415ef0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x416120) }
}

/// 0x00416e10 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x416e30,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00416e10(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x416e30) }
}

/// 0x004170c0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x417150,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_004170c0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x417150) }
}

/// 0x00417a70 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x417bd0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00417a70(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x417bd0) }
}

/// 0x00417ab0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x417a90,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00417ab0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x417a90) }
}

/// 0x00418d30 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x418d50,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00418d30(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x418d50) }
}

/// 0x004195b0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x4195d0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_004195b0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x4195d0) }
}

/// 0x0041a480 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41a4a0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041a480(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41a4a0) }
}

/// 0x0041b2e0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41b450,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041b2e0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41b450) }
}

/// 0x0041bd70 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41bd90,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041bd70(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41bd90) }
}

/// 0x0041be70 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41bfd0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041be70(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41bfd0) }
}

/// 0x0041c770 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41c790,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041c770(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41c790) }
}

/// 0x0041cb80 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41cba0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041cb80(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41cba0) }
}

/// 0x0041da70 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41db40,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041da70(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41db40) }
}

/// 0x0041e1d0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41e1f0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041e1d0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41e1f0) }
}

/// 0x0041e8c0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x417aa0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041e8c0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x417aa0) }
}

/// 0x0041e8e0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x420f30,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041e8e0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x420f30) }
}

/// 0x0041e930 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41e950,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041e930(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41e950) }
}

/// 0x0041e9e0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41ea00,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041e9e0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41ea00) }
}

/// 0x0041eaa0 (thiscall): constructor: base 0x41e140, vtable 0x442a80, `field_4 = 0`, `field_8 = 0`, `field_10 = 0`, `field_c = 0`.
pub unsafe extern "thiscall" fn ctor_0041eaa0(this: *mut u8) -> *mut u8 {
    unsafe { derived_ctor(this, 0x41e140, 0x442a80); wr(this, 4, 0u32); wr(this, 8, 0u32); wr(this, 0x10, 0u32); wr(this, 0xc, 0u32); }
    this
}

/// 0x0041eac0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41eae0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041eac0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41eae0) }
}

/// 0x0041ebe0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41ec00,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041ebe0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41ec00) }
}

/// 0x0041edf0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41ee10,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041edf0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41ee10) }
}

/// 0x0041f0b0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41f0d0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041f0b0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41f0d0) }
}

/// 0x0041f200 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41f220,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041f200(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41f220) }
}

/// 0x0041f2e0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41f300,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041f2e0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41f300) }
}

/// 0x0041f380 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41f3a0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041f380(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41f3a0) }
}

/// 0x0041f420 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41f440,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041f420(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41f440) }
}

/// 0x0041f460 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41f500,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041f460(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41f500) }
}

/// 0x0041fb70 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41fc00,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041fb70(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41fc00) }
}

/// 0x0041ff10 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x41ff30,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_0041ff10(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x41ff30) }
}

/// 0x00420030 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x420050,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00420030(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x420050) }
}

/// 0x00420b60 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x420b50,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00420b60(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x420b50) }
}

/// 0x00420bb0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x420bd0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00420bb0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x420bd0) }
}

/// 0x00420bf0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x420c10,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00420bf0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x420c10) }
}

/// 0x00420ed0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x420ef0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00420ed0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x420ef0) }
}

/// 0x00420f70 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x420f90,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00420f70(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x420f90) }
}

/// 0x00421010 (thiscall): constructor: base 0x420eb0, vtable 0x443138, `field_10 = 0`, `field_14 = 0`, `field_18 = 0`.
pub unsafe extern "thiscall" fn ctor_00421010(this: *mut u8) -> *mut u8 {
    unsafe { derived_ctor(this, 0x420eb0, 0x443138); wr(this, 0x10, 0u32); wr(this, 0x14, 0u32); wr(this, 0x18, 0u32); }
    this
}

/// 0x00421030 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x421050,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_00421030(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x421050) }
}

/// 0x004214d0 (thiscall, ret 4): scalar deleting destructor: runs the destructor at 0x4214f0,
/// then `operator delete(this)` when `flags & 1`; returns `this`.
pub unsafe extern "thiscall" fn sdd_004214d0(this: *mut u8, flags: u32) -> *mut u8 {
    unsafe { deleting_dtor(this, flags, 0x4214f0) }
}
