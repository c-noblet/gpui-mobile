//! Sends the `log` crate and panics to `NSLog`, which `devicectl --console` shows.

use objc2::runtime::AnyObject;
use objc2::{class, msg_send};

struct NsLog;

impl log::Log for NsLog {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        let level = record.level();
        nslog(&format!("[{level}] {}: {}", record.target(), record.args()));
    }

    fn flush(&self) {}
}

pub(crate) fn init() {
    // A second registration keeps the logger of the first.
    let _ = log::set_logger(&NsLog).map(|()| log::set_max_level(log::LevelFilter::Info));
    std::panic::set_hook(Box::new(|info| nslog(&format!("GPUI PANIC: {info}"))));
}

fn ns_string(text: &str) -> *mut AnyObject {
    let text = std::ffi::CString::new(text).unwrap_or_default();
    // SAFETY: `initWithUTF8String:` copies the NUL-terminated string it is given.
    unsafe {
        let string: *mut AnyObject = msg_send![class!(NSString), alloc];
        msg_send![string, initWithUTF8String: text.as_ptr()]
    }
}

fn nslog(message: &str) {
    unsafe extern "C" {
        fn NSLog(format: *mut AnyObject, ...);
    }
    // SAFETY: the format takes exactly the one object passed.
    unsafe { NSLog(ns_string("%@"), ns_string(message)) };
}
