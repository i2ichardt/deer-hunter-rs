//! The decompilation itself: Rust reimplementations of DEERHUNT.EXE functions.
//!
//! Every ported function keeps the original's calling convention and memory layout so it
//! can be dropped into the running game in place of the original (see `dh-ddraw`, which
//! installs them). Each one is registered in [`ports`] and marked `ported` in
//! `config/functions.csv`; once it has been played with in-game and compared against the
//! original it becomes `verified`.
//!
//! Layout mirrors the original program:
//! - [`engine`]: Sunstorm's in-house engine (SGame, SSurface, SSprite, SScaledSprite, ...)
//! - [`game`]:   Deer Hunter itself (SDeer, SHunter, SHuntingMap, SScene, weapons, UI)
//! - [`orig`]:   addresses of original functions that ports still call into

#![cfg(target_arch = "x86")]
#![allow(clippy::missing_safety_doc)]

pub mod engine;
pub mod game;
pub mod orig;
pub mod win;

/// One original function replaced by Rust.
pub struct Port {
    /// Address of the original function in DEERHUNT.EXE.
    pub addr: u32,
    /// Name as used in config/functions.csv.
    pub name: &'static str,
    /// The Rust replacement (same calling convention and arguments).
    pub func: *const (),
}

/// Every ported function. Add new ports here.
pub fn ports() -> Vec<Port> {
    vec![
        Port { addr: 0x00401000, name: "GetRuntimeClass", func: engine::glue::runtime_class_00401000 as *const () },
        Port { addr: 0x00401100, name: "static_init_401100", func: engine::small::static_init_401100 as *const () },
        Port { addr: 0x00401110, name: "init_global_401110", func: engine::small::init_global_401110 as *const () },
        Port { addr: 0x00401130, name: "global_401130", func: engine::small::global_401130 as *const () },
        Port { addr: 0x00401220, name: "delete_401220", func: engine::small::delete_401220 as *const () },
        Port { addr: 0x00401280, name: "GetRuntimeClass", func: engine::glue::runtime_class_00401280 as *const () },
        Port { addr: 0x00401cf0, name: "GetRuntimeClass", func: engine::glue::runtime_class_00401cf0 as *const () },
        Port { addr: 0x004024b0, name: "disable_window", func: engine::small::disable_window as *const () },
        Port { addr: 0x004024c0, name: "enable_window", func: engine::small::enable_window as *const () },
        Port { addr: 0x004024d0, name: "GetRuntimeClass", func: engine::glue::runtime_class_004024d0 as *const () },
        Port { addr: 0x00403440, name: "GetRuntimeClass", func: engine::glue::runtime_class_00403440 as *const () },
        Port { addr: 0x004036c0, name: "destructor (vtable reset)", func: engine::glue::dtor_004036c0 as *const () },
        Port { addr: 0x004044e0, name: "SDeer::RandomTimerElapsed", func: game::deer::random_timer_elapsed as *const () },
        Port { addr: 0x00405e20, name: "GetRuntimeClass", func: engine::glue::runtime_class_00405e20 as *const () },
        Port { addr: 0x00408fe0, name: "child130_41ec80", func: engine::small::child130_41ec80 as *const () },
        Port { addr: 0x00409340, name: "destructor (vtable reset)", func: engine::glue::dtor_00409340 as *const () },
        Port { addr: 0x0040a680, name: "GetRuntimeClass", func: engine::glue::runtime_class_0040a680 as *const () },
        Port { addr: 0x0040a6d0, name: "destructor (vtable reset)", func: engine::glue::dtor_0040a6d0 as *const () },
        Port { addr: 0x0040aaa0, name: "returns 1", func: engine::glue::const_0040aaa0 as *const () },
        Port { addr: 0x0040ab50, name: "GetRuntimeClass", func: engine::glue::runtime_class_0040ab50 as *const () },
        Port { addr: 0x0040b070, name: "field +0xb4 += 10", func: engine::glue::add_field_0040b070 as *const () },
        Port { addr: 0x0040b080, name: "field +0xb8 += 10", func: engine::glue::add_field_0040b080 as *const () },
        Port { addr: 0x0040b5e0, name: "child98_19c", func: engine::small::child98_19c as *const () },
        Port { addr: 0x0040b600, name: "child98_1a0", func: engine::small::child98_1a0 as *const () },
        Port { addr: 0x0040b620, name: "child98_1a4", func: engine::small::child98_1a4 as *const () },
        Port { addr: 0x0040b640, name: "getter +0x90", func: engine::glue::get_0040b640 as *const () },
        Port { addr: 0x0040b650, name: "GetRuntimeClass", func: engine::glue::runtime_class_0040b650 as *const () },
        Port { addr: 0x0040b740, name: "member0c_4362d5", func: engine::small::member0c_4362d5 as *const () },
        Port { addr: 0x0040ba10, name: "destructor (vtable reset)", func: engine::glue::dtor_0040ba10 as *const () },
        Port { addr: 0x0040c6d0, name: "GetRuntimeClass", func: engine::glue::runtime_class_0040c6d0 as *const () },
        Port { addr: 0x0040c870, name: "field +0x2c = 3", func: engine::glue::set_field_0040c870 as *const () },
        Port { addr: 0x0040ca00, name: "returns 1", func: engine::glue::const_0040ca00 as *const () },
        Port { addr: 0x0040e6a0, name: "child3c_435daa", func: engine::small::child3c_435daa as *const () },
        Port { addr: 0x0040eae0, name: "GetRuntimeClass", func: engine::glue::runtime_class_0040eae0 as *const () },
        Port { addr: 0x0040eaf0, name: "GetRuntimeClass", func: engine::glue::runtime_class_0040eaf0 as *const () },
        Port { addr: 0x0040f350, name: "GetRuntimeClass", func: engine::glue::runtime_class_0040f350 as *const () },
        Port { addr: 0x004106b0, name: "GetRuntimeClass", func: engine::glue::runtime_class_004106b0 as *const () },
        Port { addr: 0x00411190, name: "GetRuntimeClass", func: engine::glue::runtime_class_00411190 as *const () },
        Port { addr: 0x00411850, name: "GetRuntimeClass", func: engine::glue::runtime_class_00411850 as *const () },
        Port { addr: 0x004123a0, name: "GetRuntimeClass", func: engine::glue::runtime_class_004123a0 as *const () },
        Port { addr: 0x00412c30, name: "GetRuntimeClass", func: engine::glue::runtime_class_00412c30 as *const () },
        Port { addr: 0x00413b60, name: "child48_435daa", func: engine::small::child48_435daa as *const () },
        Port { addr: 0x004141f0, name: "GetRuntimeClass", func: engine::glue::runtime_class_004141f0 as *const () },
        Port { addr: 0x00415b10, name: "GetRuntimeClass", func: engine::glue::runtime_class_00415b10 as *const () },
        Port { addr: 0x00415e70, name: "GetRuntimeClass", func: engine::glue::runtime_class_00415e70 as *const () },
        Port { addr: 0x00416d90, name: "GetRuntimeClass", func: engine::glue::runtime_class_00416d90 as *const () },
        Port { addr: 0x00416e80, name: "fwd_43198c", func: engine::small::fwd_43198c as *const () },
        Port { addr: 0x00417040, name: "GetRuntimeClass", func: engine::glue::runtime_class_00417040 as *const () },
        Port { addr: 0x004173b0, name: "fwd_417300", func: engine::small::fwd_417300 as *const () },
        Port { addr: 0x00417880, name: "getter +0xc->+4", func: engine::glue::get2_00417880 as *const () },
        Port { addr: 0x00417890, name: "getter +0xc->+8", func: engine::glue::get2_00417890 as *const () },
        Port { addr: 0x004178a0, name: "pitch_4178a0", func: engine::small::pitch_4178a0 as *const () },
        Port { addr: 0x004178b0, name: "setter +0x18", func: engine::glue::set_004178b0 as *const () },
        Port { addr: 0x004178f0, name: "get_2c_30", func: engine::small::get_2c_30 as *const () },
        Port { addr: 0x00417950, name: "GetRuntimeClass", func: engine::glue::runtime_class_00417950 as *const () },
        Port { addr: 0x00418080, name: "fwd_417fe0", func: engine::small::fwd_417fe0 as *const () },
        Port { addr: 0x004180d0, name: "set_2c_30", func: engine::small::set_2c_30 as *const () },
        Port { addr: 0x00418c90, name: "sum_1c_2c", func: engine::small::sum_1c_2c as *const () },
        Port { addr: 0x00418ca0, name: "sum_20_30", func: engine::small::sum_20_30 as *const () },
        Port { addr: 0x00418cb0, name: "GetRuntimeClass", func: engine::glue::runtime_class_00418cb0 as *const () },
        Port { addr: 0x004194f0, name: "GetRuntimeClass", func: engine::glue::runtime_class_004194f0 as *const () },
        Port { addr: 0x004199f0, name: "SRegion::GetRect", func: engine::region::get_rect as *const () },
        Port { addr: 0x0041a3c0, name: "setter +0x70", func: engine::glue::set_0041a3c0 as *const () },
        Port { addr: 0x0041a3d0, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041a3d0 as *const () },
        Port { addr: 0x0041b220, name: "returns 1", func: engine::glue::const_0041b220 as *const () },
        Port { addr: 0x0041b230, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041b230 as *const () },
        Port { addr: 0x0041bd40, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041bd40 as *const () },
        Port { addr: 0x0041bd50, name: "ctor_41bd50", func: engine::small::ctor_41bd50 as *const () },
        Port { addr: 0x0041bd90, name: "destructor (vtable reset)", func: engine::glue::dtor_0041bd90 as *const () },
        Port { addr: 0x0041bdd0, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041bdd0 as *const () },
        Port { addr: 0x0041c740, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041c740 as *const () },
        Port { addr: 0x0041c930, name: "child4_v24", func: engine::small::child4_v24 as *const () },
        Port { addr: 0x0041c940, name: "child4_v28", func: engine::small::child4_v28 as *const () },
        Port { addr: 0x0041c970, name: "child4_v34", func: engine::small::child4_v34 as *const () },
        Port { addr: 0x0041c980, name: "child4_v38", func: engine::small::child4_v38 as *const () },
        Port { addr: 0x0041c9d0, name: "child4_v50", func: engine::small::child4_v50 as *const () },
        Port { addr: 0x0041ca00, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041ca00 as *const () },
        Port { addr: 0x0041da50, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041da50 as *const () },
        Port { addr: 0x0041da60, name: "field +0x7c = 0", func: engine::glue::set_field_0041da60 as *const () },
        Port { addr: 0x0041db40, name: "destructor (vtable reset)", func: engine::glue::dtor_0041db40 as *const () },
        Port { addr: 0x0041e0f0, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041e0f0 as *const () },
        Port { addr: 0x0041e100, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041e100 as *const () },
        Port { addr: 0x0041e110, name: "destructor (vtable reset)", func: engine::glue::dtor_0041e110 as *const () },
        Port { addr: 0x0041e120, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041e120 as *const () },
        Port { addr: 0x0041e130, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041e130 as *const () },
        Port { addr: 0x0041e140, name: "ctor_41e140", func: engine::small::ctor_41e140 as *const () },
        Port { addr: 0x0041e150, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041e150 as *const () },
        Port { addr: 0x0041e900, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041e900 as *const () },
        Port { addr: 0x0041e910, name: "ctor_41e910", func: engine::small::ctor_41e910 as *const () },
        Port { addr: 0x0041e950, name: "destructor (vtable reset)", func: engine::glue::dtor_0041e950 as *const () },
        Port { addr: 0x0041e960, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041e960 as *const () },
        Port { addr: 0x0041ea00, name: "destructor (vtable reset)", func: engine::glue::dtor_0041ea00 as *const () },
        Port { addr: 0x0041ea10, name: "stamp_time", func: engine::small::stamp_time as *const () },
        Port { addr: 0x0041ea90, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041ea90 as *const () },
        Port { addr: 0x0041eae0, name: "destructor (vtable reset)", func: engine::glue::dtor_0041eae0 as *const () },
        Port { addr: 0x0041eaf0, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041eaf0 as *const () },
        Port { addr: 0x0041ed80, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041ed80 as *const () },
        Port { addr: 0x0041ed90, name: "clear +8,+0xc", func: engine::glue::clear2_0041ed90 as *const () },
        Port { addr: 0x0041f080, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041f080 as *const () },
        Port { addr: 0x0041f090, name: "ctor_41f090", func: engine::small::ctor_41f090 as *const () },
        Port { addr: 0x0041f0d0, name: "destructor (vtable reset)", func: engine::glue::dtor_0041f0d0 as *const () },
        Port { addr: 0x0041f110, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041f110 as *const () },
        Port { addr: 0x0041f2b0, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041f2b0 as *const () },
        Port { addr: 0x0041f2c0, name: "ctor_41f2c0", func: engine::small::ctor_41f2c0 as *const () },
        Port { addr: 0x0041f300, name: "destructor (vtable reset)", func: engine::glue::dtor_0041f300 as *const () },
        Port { addr: 0x0041f310, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041f310 as *const () },
        Port { addr: 0x0041f3f0, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041f3f0 as *const () },
        Port { addr: 0x0041f400, name: "ctor_41f400", func: engine::small::ctor_41f400 as *const () },
        Port { addr: 0x0041f440, name: "destructor (vtable reset)", func: engine::glue::dtor_0041f440 as *const () },
        Port { addr: 0x0041f450, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041f450 as *const () },
        Port { addr: 0x0041f500, name: "destructor (vtable reset)", func: engine::glue::dtor_0041f500 as *const () },
        Port { addr: 0x0041fb50, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041fb50 as *const () },
        Port { addr: 0x0041fb60, name: "clear +0x3c,+0x4c", func: engine::glue::clear2_0041fb60 as *const () },
        Port { addr: 0x0041ff30, name: "destructor (vtable reset)", func: engine::glue::dtor_0041ff30 as *const () },
        Port { addr: 0x0041ffc0, name: "GetRuntimeClass", func: engine::glue::runtime_class_0041ffc0 as *const () },
        Port { addr: 0x004204f0, name: "fwd_420500", func: engine::small::fwd_420500 as *const () },
        Port { addr: 0x00420560, name: "not_twelve", func: engine::small::not_twelve as *const () },
        Port { addr: 0x004205c0, name: "setter +8", func: engine::glue::set_004205c0 as *const () },
        Port { addr: 0x00420ae0, name: "GetRuntimeClass", func: engine::glue::runtime_class_00420ae0 as *const () },
        Port { addr: 0x00420b50, name: "destructor (vtable reset)", func: engine::glue::dtor_00420b50 as *const () },
        Port { addr: 0x00420b80, name: "GetRuntimeClass", func: engine::glue::runtime_class_00420b80 as *const () },
        Port { addr: 0x00420b90, name: "ctor_420b90", func: engine::small::ctor_420b90 as *const () },
        Port { addr: 0x00420bd0, name: "destructor (vtable reset)", func: engine::glue::dtor_00420bd0 as *const () },
        Port { addr: 0x00420be0, name: "GetRuntimeClass", func: engine::glue::runtime_class_00420be0 as *const () },
        Port { addr: 0x00420ea0, name: "GetRuntimeClass", func: engine::glue::runtime_class_00420ea0 as *const () },
        Port { addr: 0x00420ef0, name: "destructor (vtable reset)", func: engine::glue::dtor_00420ef0 as *const () },
        Port { addr: 0x00420f00, name: "GetRuntimeClass", func: engine::glue::runtime_class_00420f00 as *const () },
        Port { addr: 0x00420f30, name: "destructor (vtable reset)", func: engine::glue::dtor_00420f30 as *const () },
        Port { addr: 0x00420f40, name: "GetRuntimeClass", func: engine::glue::runtime_class_00420f40 as *const () },
        Port { addr: 0x00420f90, name: "destructor (vtable reset)", func: engine::glue::dtor_00420f90 as *const () },
        Port { addr: 0x00420fe0, name: "returns 0", func: engine::glue::const_00420fe0 as *const () },
        Port { addr: 0x00420ff0, name: "returns 0", func: engine::glue::const_00420ff0 as *const () },
        Port { addr: 0x00421000, name: "GetRuntimeClass", func: engine::glue::runtime_class_00421000 as *const () },
    ]
}
