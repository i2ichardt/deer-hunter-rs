//! Win32 types the 1997 code uses, laid out exactly as in windows.h.

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

pub type Bool = i32;
pub const TRUE: Bool = 1;
pub const FALSE: Bool = 0;
