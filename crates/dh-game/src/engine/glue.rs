//! Small functions translated one for one: MFC `GetRuntimeClass` overrides, destructor
//! bodies that reset the vtable and chain to the base class, getters and setters.
//! Each keeps the original's calling convention.

/// 0x00401000 ("thiscall"): returns the class's static descriptor at 0x441000 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00401000(_this: *mut u8) -> u32 {
    0x441000
}

/// 0x00401280 ("thiscall"): returns the class's static descriptor at 0x4410f8 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00401280(_this: *mut u8) -> u32 {
    0x4410f8
}

/// 0x00401cf0 ("thiscall"): returns the class's static descriptor at 0x441158 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00401cf0(_this: *mut u8) -> u32 {
    0x441158
}

/// 0x004024d0 ("thiscall"): returns the class's static descriptor at 0x441240 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_004024d0(_this: *mut u8) -> u32 {
    0x441240
}

/// 0x00403440 ("thiscall"): returns the class's static descriptor at 0x4413f0 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00403440(_this: *mut u8) -> u32 {
    0x4413f0
}

/// 0x004036c0 ("thiscall"): `*this = vtable 0x441548`, then the base destructor at 0x420f30.
pub unsafe extern "thiscall" fn dtor_004036c0(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x441548;
        crate::orig::thiscall0(0x420f30, this)
    }
}

/// 0x00405e20 ("thiscall"): returns the class's static descriptor at 0x441578 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00405e20(_this: *mut u8) -> u32 {
    0x441578
}

/// 0x00409340 ("thiscall"): `*this = vtable 0x443334` (base class destructor body).
pub unsafe extern "thiscall" fn dtor_00409340(this: *mut u8) {
    unsafe { *(this as *mut u32) = 0x443334 }
}

/// 0x0040a680 ("thiscall"): returns the class's static descriptor at 0x4415d8 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0040a680(_this: *mut u8) -> u32 {
    0x4415d8
}

/// 0x0040a6d0 ("thiscall"): `*this = vtable 0x4415f0`, then the base destructor at 0x41f0d0.
pub unsafe extern "thiscall" fn dtor_0040a6d0(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x4415f0;
        crate::orig::thiscall0(0x41f0d0, this)
    }
}

/// 0x0040aaa0 ("stdcall"): returns 1; ignores its 3 stack argument(s) (callee pops 12 bytes; `this` unused).
pub unsafe extern "stdcall" fn const_0040aaa0(_a0: u32, _a1: u32, _a2: u32) -> u32 {
    1
}

/// 0x0040ab50 ("thiscall"): returns the class's static descriptor at 0x441788 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0040ab50(_this: *mut u8) -> u32 {
    0x441788
}

/// 0x0040b070 ("thiscall"): `this->field_b4 += 10`.
pub unsafe extern "thiscall" fn add_field_0040b070(this: *mut u8) {
    unsafe { let p = this.add(0xb4) as *mut i32; *p = (*p).wrapping_add(0xa) }
}

/// 0x0040b080 ("thiscall"): `this->field_b8 += 10`.
pub unsafe extern "thiscall" fn add_field_0040b080(this: *mut u8) {
    unsafe { let p = this.add(0xb8) as *mut i32; *p = (*p).wrapping_add(0xa) }
}

/// 0x0040b640 ("thiscall"): returns `this->field_90` (getter).
pub unsafe extern "thiscall" fn get_0040b640(this: *const u8) -> u32 {
    unsafe { *(this.add(0x90) as *const u32) }
}

/// 0x0040b650 ("thiscall"): returns the class's static descriptor at 0x4417d8 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0040b650(_this: *mut u8) -> u32 {
    0x4417d8
}

/// 0x0040ba10 ("thiscall"): `*this = vtable 0x4418c8`, then the base destructor at 0x41f3a0.
pub unsafe extern "thiscall" fn dtor_0040ba10(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x4418c8;
        crate::orig::thiscall0(0x41f3a0, this)
    }
}

/// 0x0040c6d0 ("thiscall"): returns the class's static descriptor at 0x4418e0 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0040c6d0(_this: *mut u8) -> u32 {
    0x4418e0
}

/// 0x0040c870 ("thiscall"): `this->field_2c = 3`.
pub unsafe extern "thiscall" fn set_field_0040c870(this: *mut u8) {
    unsafe { *(this.add(0x2c) as *mut u32) = 3 }
}

/// 0x0040ca00 ("thiscall"): returns 1.
pub unsafe extern "thiscall" fn const_0040ca00(_this: *mut u8) -> u32 {
    1
}

/// 0x0040eae0 ("thiscall"): returns the class's static descriptor at 0x441b10 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0040eae0(_this: *mut u8) -> u32 {
    0x441b10
}

/// 0x0040eaf0 ("thiscall"): returns the class's static descriptor at 0x441b28 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0040eaf0(_this: *mut u8) -> u32 {
    0x441b28
}

/// 0x0040f350 ("thiscall"): returns the class's static descriptor at 0x441c10 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0040f350(_this: *mut u8) -> u32 {
    0x441c10
}

/// 0x004106b0 ("thiscall"): returns the class's static descriptor at 0x441d00 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_004106b0(_this: *mut u8) -> u32 {
    0x441d00
}

/// 0x00411190 ("thiscall"): returns the class's static descriptor at 0x441d58 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00411190(_this: *mut u8) -> u32 {
    0x441d58
}

/// 0x00411850 ("thiscall"): returns the class's static descriptor at 0x441e18 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00411850(_this: *mut u8) -> u32 {
    0x441e18
}

/// 0x004123a0 ("thiscall"): returns the class's static descriptor at 0x441e70 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_004123a0(_this: *mut u8) -> u32 {
    0x441e70
}

/// 0x00412c30 ("thiscall"): returns the class's static descriptor at 0x441f58 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00412c30(_this: *mut u8) -> u32 {
    0x441f58
}

/// 0x004141f0 ("thiscall"): returns the class's static descriptor at 0x4420a0 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_004141f0(_this: *mut u8) -> u32 {
    0x4420a0
}

/// 0x00415b10 ("thiscall"): returns the class's static descriptor at 0x442180 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00415b10(_this: *mut u8) -> u32 {
    0x442180
}

/// 0x00415e70 ("thiscall"): returns the class's static descriptor at 0x442260 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00415e70(_this: *mut u8) -> u32 {
    0x442260
}

/// 0x00416d90 ("thiscall"): returns the class's static descriptor at 0x44b538 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00416d90(_this: *mut u8) -> u32 {
    0x44b538
}

/// 0x00417040 ("thiscall"): returns the class's static descriptor at 0x4422b8 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00417040(_this: *mut u8) -> u32 {
    0x4422b8
}

/// 0x00417880 ("thiscall"): returns `this->field_c->field_4`.
pub unsafe extern "thiscall" fn get2_00417880(this: *const u8) -> u32 {
    unsafe { *((*(this.add(0xc) as *const usize) + 4) as *const u32) }
}

/// 0x00417890 ("thiscall"): returns `this->field_c->field_8`.
pub unsafe extern "thiscall" fn get2_00417890(this: *const u8) -> u32 {
    unsafe { *((*(this.add(0xc) as *const usize) + 8) as *const u32) }
}

/// 0x004178b0 ("thiscall"): `this->field_18 = v` (setter).
pub unsafe extern "thiscall" fn set_004178b0(this: *mut u8, v: u32) {
    unsafe { *(this.add(0x18) as *mut u32) = v }
}

/// 0x00417950 ("thiscall"): returns the class's static descriptor at 0x442388 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00417950(_this: *mut u8) -> u32 {
    0x442388
}

/// 0x00418cb0 ("thiscall"): returns the class's static descriptor at 0x442470 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00418cb0(_this: *mut u8) -> u32 {
    0x442470
}

/// 0x004194f0 ("thiscall"): returns the class's static descriptor at 0x4424b8 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_004194f0(_this: *mut u8) -> u32 {
    0x4424b8
}

/// 0x0041a3c0 ("thiscall"): `this->field_70 = v` (setter).
pub unsafe extern "thiscall" fn set_0041a3c0(this: *mut u8, v: u32) {
    unsafe { *(this.add(0x70) as *mut u32) = v }
}

/// 0x0041a3d0 ("thiscall"): returns the class's static descriptor at 0x4424e8 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041a3d0(_this: *mut u8) -> u32 {
    0x4424e8
}

/// 0x0041b220 ("stdcall"): returns 1; ignores its 1 stack argument(s) (callee pops 4 bytes; `this` unused).
pub unsafe extern "stdcall" fn const_0041b220(_a0: u32) -> u32 {
    1
}

/// 0x0041b230 ("thiscall"): returns the class's static descriptor at 0x4425e8 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041b230(_this: *mut u8) -> u32 {
    0x4425e8
}

/// 0x0041bd40 ("thiscall"): returns the class's static descriptor at 0x4426d0 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041bd40(_this: *mut u8) -> u32 {
    0x4426d0
}

/// 0x0041bd90 ("thiscall"): `*this = vtable 0x4426e8`, then the base destructor at 0x433d97.
pub unsafe extern "thiscall" fn dtor_0041bd90(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x4426e8;
        crate::orig::thiscall0(0x433d97, this)
    }
}

/// 0x0041bdd0 ("thiscall"): returns the class's static descriptor at 0x4427b0 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041bdd0(_this: *mut u8) -> u32 {
    0x4427b0
}

/// 0x0041c740 ("thiscall"): returns the class's static descriptor at 0x4427e0 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041c740(_this: *mut u8) -> u32 {
    0x4427e0
}

/// 0x0041ca00 ("thiscall"): returns the class's static descriptor at 0x442810 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041ca00(_this: *mut u8) -> u32 {
    0x442810
}

/// 0x0041da50 ("thiscall"): returns the class's static descriptor at 0x442840 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041da50(_this: *mut u8) -> u32 {
    0x442840
}

/// 0x0041da60 ("thiscall"): `this->field_7c = 0`.
pub unsafe extern "thiscall" fn set_field_0041da60(this: *mut u8) {
    unsafe { *(this.add(0x7c) as *mut u32) = 0 }
}

/// 0x0041db40 ("thiscall"): `*this = vtable 0x442858`, then the base destructor at 0x41b450.
pub unsafe extern "thiscall" fn dtor_0041db40(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x442858;
        crate::orig::thiscall0(0x41b450, this)
    }
}

/// 0x0041e0f0 ("thiscall"): returns the class's static descriptor at 0x442928 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041e0f0(_this: *mut u8) -> u32 {
    0x442928
}

/// 0x0041e100 ("thiscall"): returns the class's static descriptor at 0x442940 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041e100(_this: *mut u8) -> u32 {
    0x442940
}

/// 0x0041e110 ("thiscall"): `*this = vtable 0x441560`, then the base destructor at 0x420f30.
pub unsafe extern "thiscall" fn dtor_0041e110(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x441560;
        crate::orig::thiscall0(0x420f30, this)
    }
}

/// 0x0041e120 ("thiscall"): returns the class's static descriptor at 0x442958 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041e120(_this: *mut u8) -> u32 {
    0x442958
}

/// 0x0041e130 ("thiscall"): returns the class's static descriptor at 0x442970 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041e130(_this: *mut u8) -> u32 {
    0x442970
}

/// 0x0041e150 ("thiscall"): returns the class's static descriptor at 0x4429a0 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041e150(_this: *mut u8) -> u32 {
    0x4429a0
}

/// 0x0041e900 ("thiscall"): returns the class's static descriptor at 0x442a08 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041e900(_this: *mut u8) -> u32 {
    0x442a08
}

/// 0x0041e950 ("thiscall"): `*this = vtable 0x442a20`, then the base destructor at 0x420f30.
pub unsafe extern "thiscall" fn dtor_0041e950(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x442a20;
        crate::orig::thiscall0(0x420f30, this)
    }
}

/// 0x0041e960 ("thiscall"): returns the class's static descriptor at 0x442a38 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041e960(_this: *mut u8) -> u32 {
    0x442a38
}

/// 0x0041ea00 ("thiscall"): `*this = vtable 0x442a50`, then the base destructor at 0x420f30.
pub unsafe extern "thiscall" fn dtor_0041ea00(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x442a50;
        crate::orig::thiscall0(0x420f30, this)
    }
}

/// 0x0041ea90 ("thiscall"): returns the class's static descriptor at 0x442a68 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041ea90(_this: *mut u8) -> u32 {
    0x442a68
}

/// 0x0041eae0 ("thiscall"): `*this = vtable 0x442a80`, then the base destructor at 0x420f30.
pub unsafe extern "thiscall" fn dtor_0041eae0(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x442a80;
        crate::orig::thiscall0(0x420f30, this)
    }
}

/// 0x0041eaf0 ("thiscall"): returns the class's static descriptor at 0x442a98 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041eaf0(_this: *mut u8) -> u32 {
    0x442a98
}

/// 0x0041ed80 ("thiscall"): returns the class's static descriptor at 0x442ac8 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041ed80(_this: *mut u8) -> u32 {
    0x442ac8
}

/// 0x0041ed90 ("thiscall"): `this->field_8 = this->field_c = 0`; returns 0.
pub unsafe extern "thiscall" fn clear2_0041ed90(this: *mut u8) -> u32 {
    unsafe {
        *(this.add(8) as *mut u32) = 0;
        *(this.add(0xc) as *mut u32) = 0;
    }
    0
}

/// 0x0041f080 ("thiscall"): returns the class's static descriptor at 0x442af8 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041f080(_this: *mut u8) -> u32 {
    0x442af8
}

/// 0x0041f0d0 ("thiscall"): `*this = vtable 0x442b10`, then the base destructor at 0x41bd90.
pub unsafe extern "thiscall" fn dtor_0041f0d0(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x442b10;
        crate::orig::thiscall0(0x41bd90, this)
    }
}

/// 0x0041f110 ("thiscall"): returns the class's static descriptor at 0x442bd8 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041f110(_this: *mut u8) -> u32 {
    0x442bd8
}

/// 0x0041f2b0 ("thiscall"): returns the class's static descriptor at 0x442c08 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041f2b0(_this: *mut u8) -> u32 {
    0x442c08
}

/// 0x0041f300 ("thiscall"): `*this = vtable 0x442c20`, then the base destructor at 0x420ef0.
pub unsafe extern "thiscall" fn dtor_0041f300(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x442c20;
        crate::orig::thiscall0(0x420ef0, this)
    }
}

/// 0x0041f310 ("thiscall"): returns the class's static descriptor at 0x442c80 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041f310(_this: *mut u8) -> u32 {
    0x442c80
}

/// 0x0041f3f0 ("thiscall"): returns the class's static descriptor at 0x442cb0 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041f3f0(_this: *mut u8) -> u32 {
    0x442cb0
}

/// 0x0041f440 ("thiscall"): `*this = vtable 0x442cc8`, then the base destructor at 0x420f30.
pub unsafe extern "thiscall" fn dtor_0041f440(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x442cc8;
        crate::orig::thiscall0(0x420f30, this)
    }
}

/// 0x0041f450 ("thiscall"): returns the class's static descriptor at 0x442ce0 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041f450(_this: *mut u8) -> u32 {
    0x442ce0
}

/// 0x0041f500 ("thiscall"): `*this = vtable 0x442cf8`, then the base destructor at 0x41b450.
pub unsafe extern "thiscall" fn dtor_0041f500(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x442cf8;
        crate::orig::thiscall0(0x41b450, this)
    }
}

/// 0x0041fb50 ("thiscall"): returns the class's static descriptor at 0x442dc8 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041fb50(_this: *mut u8) -> u32 {
    0x442dc8
}

/// 0x0041fb60 ("thiscall"): `this->field_3c = this->field_4c = 0`; returns 0.
pub unsafe extern "thiscall" fn clear2_0041fb60(this: *mut u8) -> u32 {
    unsafe {
        *(this.add(0x3c) as *mut u32) = 0;
        *(this.add(0x4c) as *mut u32) = 0;
    }
    0
}

/// 0x0041ff30 ("thiscall"): `*this = vtable 0x442ea0`, then the base destructor at 0x420f30.
pub unsafe extern "thiscall" fn dtor_0041ff30(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x442ea0;
        crate::orig::thiscall0(0x420f30, this)
    }
}

/// 0x0041ffc0 ("thiscall"): returns the class's static descriptor at 0x442eb8 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_0041ffc0(_this: *mut u8) -> u32 {
    0x442eb8
}

/// 0x004205c0 ("thiscall"): `this->field_8 = v` (setter).
pub unsafe extern "thiscall" fn set_004205c0(this: *mut u8, v: u32) {
    unsafe { *(this.add(8) as *mut u32) = v }
}

/// 0x00420ae0 ("thiscall"): returns the class's static descriptor at 0x442f38 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00420ae0(_this: *mut u8) -> u32 {
    0x442f38
}

/// 0x00420b50 ("thiscall"): `*this = vtable 0x442f50`, then the base destructor at 0x420f30.
pub unsafe extern "thiscall" fn dtor_00420b50(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x442f50;
        crate::orig::thiscall0(0x420f30, this)
    }
}

/// 0x00420b80 ("thiscall"): returns the class's static descriptor at 0x442f68 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00420b80(_this: *mut u8) -> u32 {
    0x442f68
}

/// 0x00420bd0 ("thiscall"): `*this = vtable 0x442f80`, then the base destructor at 0x420f30.
pub unsafe extern "thiscall" fn dtor_00420bd0(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x442f80;
        crate::orig::thiscall0(0x420f30, this)
    }
}

/// 0x00420be0 ("thiscall"): returns the class's static descriptor at 0x442f98 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00420be0(_this: *mut u8) -> u32 {
    0x442f98
}

/// 0x00420ea0 ("thiscall"): returns the class's static descriptor at 0x443010 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00420ea0(_this: *mut u8) -> u32 {
    0x443010
}

/// 0x00420ef0 ("thiscall"): `*this = vtable 0x443028`, then the base destructor at 0x436763.
pub unsafe extern "thiscall" fn dtor_00420ef0(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x443028;
        crate::orig::thiscall0(0x436763, this)
    }
}

/// 0x00420f00 ("thiscall"): returns the class's static descriptor at 0x443088 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00420f00(_this: *mut u8) -> u32 {
    0x443088
}

/// 0x00420f30 ("thiscall"): `*this = vtable 0x443334` (base class destructor body).
pub unsafe extern "thiscall" fn dtor_00420f30(this: *mut u8) {
    unsafe { *(this as *mut u32) = 0x443334 }
}

/// 0x00420f40 ("thiscall"): returns the class's static descriptor at 0x4430a0 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00420f40(_this: *mut u8) -> u32 {
    0x4430a0
}

/// 0x00420f90 ("thiscall"): `*this = vtable 0x4430b8`, then the base destructor at 0x420f30.
pub unsafe extern "thiscall" fn dtor_00420f90(this: *mut u8) -> u32 {
    unsafe {
        *(this as *mut u32) = 0x4430b8;
        crate::orig::thiscall0(0x420f30, this)
    }
}

/// 0x00420fe0 ("stdcall"): returns 0; ignores its 1 stack argument(s) (callee pops 4 bytes; `this` unused).
pub unsafe extern "stdcall" fn const_00420fe0(_a0: u32) -> u32 {
    0
}

/// 0x00420ff0 ("stdcall"): returns 0; ignores its 2 stack argument(s) (callee pops 8 bytes; `this` unused).
pub unsafe extern "stdcall" fn const_00420ff0(_a0: u32, _a1: u32) -> u32 {
    0
}

/// 0x00421000 ("thiscall"): returns the class's static descriptor at 0x443120 (MFC GetRuntimeClass).
pub unsafe extern "thiscall" fn runtime_class_00421000(_this: *mut u8) -> u32 {
    0x443120
}
