//! SDeer: the animal AI. Only the fields touched by ported code are named so far.

/// Field offsets inside the original object (class size still unknown).
pub mod off {
    /// u32: time of the next random event.
    pub const NEXT_EVENT: usize = 0x8c;
    /// u32: current time (game ticks, ms).
    pub const NOW: usize = 0xe8;
}

/// 0x004044e0 (thiscall, no args): returns 1 and schedules the next event 2.0-4.0 s
/// later when the current time has reached the scheduled one, otherwise 0.
///
/// Original:
/// ```c
/// if (m_now < m_nextEvent) return 0;
/// m_nextEvent = m_now + 2000 + rand() % 2000;
/// return 1;
/// ```
pub unsafe extern "thiscall" fn random_timer_elapsed(this: *mut u8) -> i32 {
    unsafe {
        let now = *(this.add(off::NOW) as *const u32);
        let next = this.add(off::NEXT_EVENT) as *mut u32;
        if now < *next {
            return 0;
        }
        let r = crate::orig::rand() % 2000;
        *next = now.wrapping_add(2000).wrapping_add(r as u32);
    }
    1
}
