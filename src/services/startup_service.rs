use crate::services::win32::{
    from_wide_nul, to_wide, GetModuleFileNameW, RegCloseKey, RegDeleteValueW, RegOpenKeyExW,
    RegQueryValueExW, RegSetValueExW, ERROR_SUCCESS, HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE,
    REG_SZ,
};

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const APP_NAME: &str = "MrTypist";

pub fn is_enabled() -> bool {
    unsafe {
        let sub_key = to_wide(RUN_KEY);
        let val_name = to_wide(APP_NAME);
        let mut hkey: HKEY = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub_key.as_ptr(), 0, KEY_READ, &mut hkey) != ERROR_SUCCESS {
            return false;
        }
        let mut size = 0u32;
        let mut kind = 0u32;
        let rc = RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            std::ptr::null_mut(),
            &mut kind,
            std::ptr::null_mut(),
            &mut size,
        );
        RegCloseKey(hkey);
        rc == ERROR_SUCCESS && kind == REG_SZ
    }
}

pub fn set_enabled(enabled: bool) {
    unsafe {
        let sub_key = to_wide(RUN_KEY);
        let val_name = to_wide(APP_NAME);
        let mut hkey: HKEY = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub_key.as_ptr(), 0, KEY_WRITE, &mut hkey) != ERROR_SUCCESS {
            return;
        }
        if enabled {
            let mut buf = [0u16; 1024];
            let len = GetModuleFileNameW(0, buf.as_mut_ptr(), buf.len() as u32);
            if len > 0 {
                let exe = from_wide_nul(&buf[..len as usize]);
                let cmd = to_wide(&format!("\"{exe}\" --minimized"));
                RegSetValueExW(
                    hkey,
                    val_name.as_ptr(),
                    0,
                    REG_SZ,
                    cmd.as_ptr() as *const u8,
                    (cmd.len() * 2) as u32,
                );
            }
        } else {
            RegDeleteValueW(hkey, val_name.as_ptr());
        }
        RegCloseKey(hkey);
    }
}
