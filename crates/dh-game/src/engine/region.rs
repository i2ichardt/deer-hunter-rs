//! A rectangular region holder used by the renderer (class name not yet confirmed;
//! called from the large draw routine at 0x0041d260).

use crate::win::{Bool, Rect, FALSE, TRUE};

#[repr(C)]
pub struct SRegion {
    _unk00: [u8; 0x0c],
    /// 0x0c: bounds, or null when the region is empty.
    pub bounds: *const Rect,
}

/// 0x004199f0 `SRegion::GetRect(RECT* out)` (thiscall, ret 4).
///
/// Original: `if (!m_bounds) SetRect(out, 0,0,0,0); else CopyRect(out, m_bounds);`
/// and returns the USER32 result.
pub unsafe extern "thiscall" fn get_rect(this: *const SRegion, out: *mut Rect) -> Bool {
    if out.is_null() {
        return FALSE;
    }
    unsafe {
        let b = (*this).bounds;
        *out = if b.is_null() { Rect::default() } else { *b };
    }
    TRUE
}
