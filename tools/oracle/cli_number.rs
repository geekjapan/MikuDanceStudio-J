// The original passes no end pointer. Use the host C runtime so signs,
// numeric prefixes, overflow and the width of unsigned long match the capture.
pub fn number(arg: &str, base: i32) -> u32 {
    unsafe extern "C" {
        fn strtoul(
            s: *const std::ffi::c_char,
            end: *mut *mut std::ffi::c_char,
            base: i32,
        ) -> std::ffi::c_ulong;
    }
    let s = std::ffi::CString::new(arg).expect("command-line argument contains no NUL");
    // SAFETY: s remains NUL-terminated and live, and a null end pointer is permitted.
    unsafe { strtoul(s.as_ptr(), std::ptr::null_mut(), base) as u32 }
}
