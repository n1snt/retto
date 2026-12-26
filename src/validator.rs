//! Browser entry point. Only the config parser and its domain types are linked.
pub mod animation;
pub mod config;
pub mod keys;
pub mod layout;

use std::cell::RefCell;

// The browser writes UTF-8 here and reads the diagnostic from the same fixed
// buffer after check returns. No allocator or host functions cross the ABI.
const CAPACITY: usize = 64 * 1024;
thread_local! {
    static BUFFER: RefCell<[u8; CAPACITY]> = const { RefCell::new([0; CAPACITY]) };
}

#[unsafe(no_mangle)]
pub extern "C" fn capacity() -> usize {
    CAPACITY
}

#[unsafe(no_mangle)]
pub extern "C" fn buffer() -> *mut u8 {
    BUFFER.with_borrow_mut(|bytes| bytes.as_mut_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn check(len: usize) -> usize {
    BUFFER.with_borrow_mut(|bytes| {
        let result = bytes
            .get(..len)
            .ok_or_else(|| "Config too large. Run retto check locally.".to_string())
            .and_then(|data| {
                std::str::from_utf8(data).map_err(|_| "Save your file as UTF-8.".to_string())
            })
            .and_then(config::Config::parse);
        let Err(message) = result else {
            return 0;
        };
        let size = message.floor_char_boundary(CAPACITY);
        bytes[..size].copy_from_slice(&message.as_bytes()[..size]);
        size
    })
}
