//! Talking to the user on Windows outside the main window.
//!
//! The program is built as a windowed one, so that opening it from Explorer
//! does not also open a console. That leaves it with nowhere to print, which
//! this makes up for.

use windows_sys::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AllocConsole, AttachConsole, FreeConsole,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};

/// Print to the console that started the program, if one did.
pub fn attach() -> bool {
    // SAFETY: this takes no pointers, and failing changes nothing.
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) != 0 }
}

/// Open a console of our own. The one that started a windowed program does not
/// wait for it, so Ctrl-C there might not reach us.
pub fn open() {
    // SAFETY: neither call takes pointers, and nothing here holds on to the
    // handles of the old console.
    unsafe {
        FreeConsole();
        AllocConsole();
    }
}

/// Show an error in a box, and wait for it to be dismissed.
pub fn show_error(message: &str) {
    let wide = |text: &str| -> Vec<u16> { text.encode_utf16().chain([0]).collect() };
    let (message, title) = (wide(message), wide("Beep Boop"));
    // SAFETY: both strings end in a zero and outlive the call, and a null
    // window means that the box has no owner.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            message.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}
