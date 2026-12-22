//! Keys that work while another program is in front.

use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use viro_core::error::{Result, ViroError};
use viro_core::memory::Shortcut;
use windows::Win32::Foundation::{ERROR_HOTKEY_ALREADY_REGISTERED, LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey,
    UnregisterHotKey,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, WM_HOTKEY, WM_QUIT, WM_USER,
};

use crate::Context;

/// Tells the keys of a thread apart, and each thread here has one set.
const ID: i32 = 1;

/// The keys belong to VIRO for as long as this lives.
pub struct Hotkey {
    thread: u32,
    worker: Option<JoinHandle<()>>,
}

impl Hotkey {
    /// Calls `pressed` on a thread of its own, once for each press. Fails when
    /// another program has registered the same keys.
    pub fn register(shortcut: &Shortcut, pressed: impl Fn() + Send + 'static) -> Result<Self> {
        let code = shortcut.code().ok_or_else(|| ViroError::Unsupported {
            reason: format!("VIRO cannot use the key {}", shortcut.key),
        })?;
        let mut modifiers = MOD_NOREPEAT;
        for (held, modifier) in [
            (shortcut.ctrl, MOD_CONTROL),
            (shortcut.alt, MOD_ALT),
            (shortcut.shift, MOD_SHIFT),
        ] {
            if held {
                modifiers |= modifier;
            }
        }

        let (answer, answered) = mpsc::channel();
        let worker = thread::spawn(move || listen(modifiers, code.into(), &answer, pressed));
        match answered.recv() {
            Ok(Ok(thread)) => Ok(Self {
                thread,
                worker: Some(worker),
            }),
            Ok(Err(error)) if error.code() == ERROR_HOTKEY_ALREADY_REGISTERED.to_hresult() => {
                Err(ViroError::Unsupported {
                    reason: format!("Another program already uses {shortcut}"),
                })
            }
            Ok(Err(error)) => Err(error).context("register the shortcut"),
            Err(_) => Err(ViroError::Unsupported {
                reason: "VIRO could not start listening for the shortcut".into(),
            }),
        }
    }
}

/// Windows sends `WM_HOTKEY` to the thread that registered the keys.
fn listen(
    modifiers: HOT_KEY_MODIFIERS,
    code: u32,
    answer: &mpsc::Sender<windows::core::Result<u32>>,
    pressed: impl Fn(),
) {
    let mut message = MSG::default();
    // SAFETY: `message` outlives the call. This makes the queue of the thread,
    // so a message posted to it from now on is not lost.
    let _ = unsafe { PeekMessageW(&mut message, None, WM_USER, WM_USER, PM_NOREMOVE) };
    // SAFETY: takes no pointers.
    if let Err(error) = unsafe { RegisterHotKey(None, ID, modifiers, code) } {
        let _ = answer.send(Err(error));
        return;
    }
    // SAFETY: takes no pointers.
    let _ = answer.send(Ok(unsafe { GetCurrentThreadId() }));
    // SAFETY: `message` outlives each call. 0 is WM_QUIT and -1 is a failure.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        if message.message == WM_HOTKEY {
            pressed();
        }
    }
    // SAFETY: takes no pointers. It fails only when `drop` already did this.
    let _ = unsafe { UnregisterHotKey(None, ID) };
}

impl Drop for Hotkey {
    fn drop(&mut self) {
        // SAFETY: takes no pointers. The handle in `worker` keeps the thread's
        // number from going to another thread.
        let posted = unsafe { PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
        let Some(worker) = self.worker.take() else {
            return;
        };
        if worker.thread().id() == thread::current().id() {
            // `pressed` dropped this, and a thread cannot wait for itself.
            // SAFETY: takes no pointers.
            let _ = unsafe { UnregisterHotKey(None, ID) };
        } else if posted.is_ok() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use super::*;

    const LONG: Duration = Duration::from_secs(5);

    /// Keys that no program uses. Each test has its own, as they run at once.
    fn keys(key: &str) -> Shortcut {
        Shortcut {
            ctrl: true,
            alt: true,
            shift: true,
            key: key.into(),
        }
    }

    /// What Windows does for a press, without sending keys to this PC.
    fn press(hotkey: &Hotkey) {
        // SAFETY: takes no pointers.
        unsafe { PostThreadMessageW(hotkey.thread, WM_HOTKEY, WPARAM(1), LPARAM(0)) }.unwrap();
    }

    #[test]
    fn taken_keys_are_refused_until_they_are_given_back() {
        let first = Hotkey::register(&keys("F23"), || {}).unwrap();
        let second = Hotkey::register(&keys("F23"), || {});
        assert_eq!(
            second.err(),
            Some(ViroError::Unsupported {
                reason: "Another program already uses Ctrl + Alt + Shift + F23".into()
            })
        );
        drop(first);
        assert!(Hotkey::register(&keys("F23"), || {}).is_ok());
    }

    #[test]
    fn one_press_calls_once_and_drop_waits_for_a_running_call() {
        let (called, calls) = mpsc::channel();
        let hotkey = Hotkey::register(&keys("F22"), move || {
            called.send("start").unwrap();
            thread::sleep(Duration::from_millis(200));
            called.send("end").unwrap();
        })
        .unwrap();
        press(&hotkey);
        assert_eq!(calls.recv_timeout(LONG), Ok("start"));
        drop(hotkey);
        // The thread is gone, so this is all there ever was.
        assert_eq!(calls.try_iter().collect::<Vec<_>>(), ["end"]);
        assert!(Hotkey::register(&keys("F22"), || {}).is_ok());
    }

    #[test]
    fn the_call_itself_may_drop_the_keys() {
        let owner = Arc::new(Mutex::new(None::<Hotkey>));
        let (done, finished) = mpsc::channel();
        let held = Arc::clone(&owner);
        let hotkey = Hotkey::register(&keys("F21"), move || {
            held.lock().unwrap().take();
            done.send(Hotkey::register(&keys("F21"), || {}).is_ok())
                .unwrap();
        })
        .unwrap();
        let mut slot = owner.lock().unwrap();
        press(slot.insert(hotkey));
        drop(slot);
        assert_eq!(finished.recv_timeout(LONG), Ok(true));
    }
}
