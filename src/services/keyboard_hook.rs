use crate::domain::KeyCategory;
use crate::services::win32::{DWORD, GetModuleHandleW, HMODULE, LPARAM, LRESULT, WPARAM};
use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};

const WH_KEYBOARD_LL: i32 = 13;
const WM_KEYDOWN: WPARAM = 0x0100;
const WM_KEYUP: WPARAM = 0x0101;
const WM_SYSKEYDOWN: WPARAM = 0x0104;
const WM_SYSKEYUP: WPARAM = 0x0105;
const VK_PROCESSKEY: u32 = 0xE5;
const VK_PACKET: u32 = 0xE7;
const VK_CONTROL: i32 = 0x11;
const VK_MENU: i32 = 0x12;
const VK_LWIN: i32 = 0x5B;
const VK_RWIN: i32 = 0x5C;

#[repr(C)]
struct KbdLlHookStruct {
    vk_code: DWORD,
    scan_code: DWORD,
    flags: DWORD,
    time: DWORD,
    dw_extra_info: usize,
}

type HookCallbackFn = Arc<dyn Fn(Option<KeyCategory>, bool) + Send + Sync>;

struct HookState {
    pressed: HashSet<u32>,
    hook_handle: isize,
    callback: HookCallbackFn,
}

static HOOK_STATE: OnceLock<Mutex<Option<HookState>>> = OnceLock::new();

fn state_slot() -> &'static Mutex<Option<HookState>> {
    HOOK_STATE.get_or_init(|| Mutex::new(None))
}

/// Installs the global WH_KEYBOARD_LL hook on the current message-pumping thread.
/// Emits only coarse KeyCategory values and a boolean shortcut flag — never logs typed characters.
pub fn install<F>(callback: F) -> bool
where
    F: Fn(Option<KeyCategory>, bool) + Send + Sync + 'static,
{
    let mut guard = state_slot().lock().unwrap();
    if guard.is_some() {
        return true;
    }

    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        let handle = SetWindowsHookExW(WH_KEYBOARD_LL, hook_proc, module, 0);
        if handle == 0 {
            return false;
        }
        *guard = Some(HookState {
            pressed: HashSet::new(),
            hook_handle: handle,
            callback: Arc::new(callback),
        });
        true
    }
}

pub fn uninstall() {
    let mut guard = state_slot().lock().unwrap();
    if let Some(st) = guard.take() {
        unsafe {
            UnhookWindowsHookEx(st.hook_handle);
        }
    }
}

extern "system" fn hook_proc(n_code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    let mut next_hook = 0isize;
    let mut emit: Option<(Option<KeyCategory>, bool, HookCallbackFn)> = None;

    if n_code >= 0 && l_param != 0 {
        let kbd = unsafe { &*(l_param as *const KbdLlHookStruct) };
        let vk = kbd.vk_code;

        if let Ok(mut guard) = state_slot().lock() {
            if let Some(st) = guard.as_mut() {
                next_hook = st.hook_handle;
                if w_param == WM_KEYDOWN || w_param == WM_SYSKEYDOWN {
                    if vk == VK_PACKET {
                        emit = Some((Some(KeyCategory::Letter), false, Arc::clone(&st.callback)));
                    } else if st.pressed.insert(vk) {
                        let is_mod = is_modifier_key(vk);
                        let is_shortcut = !is_mod && unsafe {
                            (GetAsyncKeyState(VK_CONTROL) as u16 & 0x8000) != 0
                                || (GetAsyncKeyState(VK_MENU) as u16 & 0x8000) != 0
                                || (GetAsyncKeyState(VK_LWIN) as u16 & 0x8000) != 0
                                || (GetAsyncKeyState(VK_RWIN) as u16 & 0x8000) != 0
                        };
                        let cat = if is_shortcut { None } else { classify_key(vk) };
                        if cat.is_some() || is_shortcut {
                            emit = Some((cat, is_shortcut, Arc::clone(&st.callback)));
                        }
                    }
                } else if w_param == WM_KEYUP || w_param == WM_SYSKEYUP {
                    st.pressed.remove(&vk);
                }
            }
        }
    }

    if let Some((cat, is_shortcut, cb)) = emit {
        cb(cat, is_shortcut);
    }

    unsafe { CallNextHookEx(next_hook, n_code, w_param, l_param) }
}

fn is_modifier_key(vk: u32) -> bool {
    matches!(
        vk,
        0x10 | 0x11 | 0x12 | 0x5B | 0x5C | 0xA0..=0xA5
    )
}

fn classify_key(vk: u32) -> Option<KeyCategory> {
    match vk {
        0x08 => Some(KeyCategory::Backspace),
        0x41..=0x5A => Some(KeyCategory::Letter),
        0x30..=0x39 | 0x60..=0x69 => Some(KeyCategory::Digit),
        0x20 | 0x0D | 0x09 => Some(KeyCategory::Whitespace),
        VK_PROCESSKEY => Some(KeyCategory::Letter),
        0x6A..=0x6F | 0xBA..=0xC0 | 0xDB..=0xDF | 0xE2 => Some(KeyCategory::Punctuation),
        _ => None,
    }
}

#[link(name = "user32")]
extern "system" {
    fn SetWindowsHookExW(
        id_hook: i32,
        lpfn: extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT,
        h_mod: HMODULE,
        dw_thread_id: DWORD,
    ) -> isize;
    fn UnhookWindowsHookEx(hhk: isize) -> i32;
    fn CallNextHookEx(hhk: isize, n_code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    fn GetAsyncKeyState(v_key: i32) -> i16;
}
