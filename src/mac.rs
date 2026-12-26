use crate::{
    keys::Shortcut,
    layout::{Alignment, Frame},
};
use std::{
    ffi::{CStr, CString, c_char, c_void},
    path::Path,
    ptr::NonNull,
};

type Handle = *mut c_void;
unsafe extern "C" {
    fn trusted(ask: bool) -> bool;
    fn focused() -> Handle;
    fn readFrame(win: Handle, frame: &mut Frame) -> bool;
    fn readSize(win: Handle, frame: &mut Frame) -> bool;
    fn applyFrame(win: Handle, frame: Frame, resize: bool, reposition: bool, last: bool) -> i32;
    fn raiseWindow(win: Handle);
    fn CFRelease(win: Handle);
    fn CFEqual(a: Handle, b: Handle) -> u8;
    fn screenInfo(index: usize, frame: &mut Frame, number: &mut u32) -> *const c_char;
    fn reduced() -> bool;
    fn startClock(display: u32) -> bool;
    fn hotkeys(keys: *const Shortcut, len: usize) -> usize;
    fn runHost(path: *const c_char) -> i32;
    fn stopHost();
    fn cliAlert(title: *const c_char, message: *const c_char, confirm: bool) -> bool;
    fn dirWritable(path: *const c_char) -> bool;
    fn loginItem(enable: bool) -> bool;
    fn updateMenu(show: bool, pause: bool, reload: bool);
}

// focused returns one retained AX element. Keep ownership on the AppKit thread.
pub struct Window(NonNull<c_void>);
impl Drop for Window {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0.as_ptr()) }
    }
}
impl PartialEq for Window {
    fn eq(&self, other: &Self) -> bool {
        unsafe { CFEqual(self.0.as_ptr(), other.0.as_ptr()) != 0 }
    }
}
impl Window {
    pub fn current() -> Result<Self, String> {
        if !access(false) {
            return Err(
                "Allow Retto in System Settings > Privacy & Security > Accessibility".into(),
            );
        }
        NonNull::new(unsafe { focused() })
            .map(Self)
            .ok_or_else(|| "focus a resizable standard window outside fullscreen".into())
    }
    fn accepted_size(&self, mut frame: Frame) -> Result<Frame, String> {
        unsafe { readSize(self.0.as_ptr(), &mut frame) }
            .then_some(frame)
            .ok_or_else(|| "could not read window size".into())
    }
    pub fn frame(&self) -> Result<Frame, String> {
        let mut frame = Frame::default();
        unsafe { readFrame(self.0.as_ptr(), &mut frame) }
            .then_some(frame)
            .ok_or_else(|| "could not read window bounds".into())
    }
    pub fn apply(
        &self,
        previous: Frame,
        frame: Frame,
        last: bool,
        alignment: Option<Alignment>,
    ) -> Result<(), String> {
        let (resize, reposition) = frame.changes(previous, last);
        if !resize && !reposition {
            return Ok(());
        }
        if let Some(anchor) = alignment {
            // Resolve constraints before moving, including during animation.
            if resize {
                self.write(frame, true, false, false)?;
            }
            let accepted = self.accepted_size(frame)?;
            if last && (accepted.w < frame.w.round() || accepted.h < frame.h.round()) {
                let destination = anchor.destination(frame, accepted);
                // Move first, then let AX retry the requested size at the new origin.
                self.write(
                    Frame {
                        x: destination.x,
                        y: destination.y,
                        ..frame
                    },
                    false,
                    true,
                    true,
                )?;
                let settled = anchor.fit(frame, self.accepted_size(frame)?);
                if settled.changes(destination, false).1 {
                    self.write(settled, false, true, false)?;
                }
                return Ok(());
            }
            return self.write(anchor.fit(frame, accepted), false, true, false);
        }
        self.write(frame, resize, reposition, last)
    }
    fn write(
        &self,
        frame: Frame,
        resize: bool,
        reposition: bool,
        last: bool,
    ) -> Result<(), String> {
        let code = unsafe { applyFrame(self.0.as_ptr(), frame, resize, reposition, last) };
        if code != 0 {
            return Err(format!("macOS refused window frame (AX {code})"));
        }
        Ok(())
    }
    pub fn raise(&self) {
        unsafe { raiseWindow(self.0.as_ptr()) }
    }
}
pub struct Screen {
    pub area: Frame,
    pub id: u32,
    pub name: String,
}
pub fn screens() -> Vec<Screen> {
    (0..)
        .map_while(|i| {
            let mut area = Frame::default();
            let mut id = 0;
            let ptr = unsafe { screenInfo(i, &mut area, &mut id) };
            if ptr.is_null() {
                return None;
            }
            let name = unsafe { CStr::from_ptr(ptr) }
                .to_string_lossy()
                .into_owned();
            Some(Screen { area, id, name })
        })
        .filter(|s| s.area.w > 0. && s.area.h > 0.)
        .collect()
}
pub fn access(prompt: bool) -> bool {
    unsafe { trusted(prompt) }
}
pub fn reduce_motion() -> bool {
    unsafe { reduced() }
}
pub fn clock(display: u32) -> bool {
    unsafe { startClock(display) }
}
pub fn writable(path: &Path) -> bool {
    CString::new(path.as_os_str().as_encoded_bytes())
        .is_ok_and(|s| unsafe { dirWritable(s.as_ptr()) })
}
pub fn cli_alert(title: &CStr, message: &str, confirm: bool) -> bool {
    let Ok(body) = CString::new(message) else {
        return false;
    };
    unsafe { cliAlert(title.as_ptr(), body.as_ptr(), confirm) }
}
pub fn stop() {
    unsafe { stopHost() }
}
pub fn bind(keys: &[Shortcut]) -> usize {
    unsafe { hotkeys(keys.as_ptr(), keys.len()) }
}
pub fn menu(show: bool, paused: bool, watch: bool) {
    unsafe { updateMenu(show, paused, watch) }
}
pub fn login(enable: bool) -> Result<(), String> {
    if unsafe { loginItem(enable) } {
        return Ok(());
    }
    Err("login item unavailable: use /Applications/Retto.app and approve Login Items in System Settings".into())
}
pub fn run(path: &Path) -> Result<(), String> {
    let path = CString::new(path.as_os_str().as_encoded_bytes()).map_err(|e| e.to_string())?;
    match unsafe { runHost(path.as_ptr()) } {
        0 => Ok(()),
        1 => Err("cannot register hotkey handler".into()),
        _ => Err("cannot watch configuration directory".into()),
    }
}
