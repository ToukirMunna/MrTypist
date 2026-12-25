use crate::domain::AppThemeMode;
use crate::services::win32::{
    to_wide, RegCloseKey, RegOpenKeyExW, RegQueryValueExW, ERROR_SUCCESS, HKEY, HKEY_CURRENT_USER,
    KEY_READ,
};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub bg: [u8; 3],
    pub surface: [u8; 3],
    pub container: [u8; 3],
    pub outline: [u8; 3],
    pub text_primary: [u8; 3],
    pub text_secondary: [u8; 3],
    pub text_muted: [u8; 3],
    pub accent: [u8; 3],
    pub accent_soft: [u8; 4],
    pub error: [u8; 3],
    pub idle: [u8; 3],
    pub hud_bg: [u8; 4],
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            is_dark: true,
            bg: [0x12, 0x13, 0x16],
            surface: [0x1A, 0x1C, 0x1E],
            container: [0x22, 0x24, 0x28],
            outline: [0x2F, 0x33, 0x3B],
            text_primary: [0xF9, 0xFA, 0xFB],
            text_secondary: [0xB0, 0xB7, 0xC3],
            text_muted: [0x7C, 0x85, 0x94],
            accent: [0x34, 0xD3, 0x99],
            accent_soft: [0x34, 0xD3, 0x99, 0x26],
            error: [0xF8, 0x71, 0x71],
            idle: [0x4B, 0x55, 0x63],
            hud_bg: [0x1A, 0x1C, 0x1E, 0xE6],
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            bg: [0xF8, 0xF9, 0xFA],
            surface: [0xFE, 0xFE, 0xFE],
            container: [0xF1, 0xF3, 0xF5],
            outline: [0xD1, 0xD5, 0xDB],
            text_primary: [0x11, 0x18, 0x27],
            text_secondary: [0x4B, 0x55, 0x63],
            text_muted: [0x6B, 0x72, 0x80],
            accent: [0x05, 0x96, 0x69],
            accent_soft: [0x05, 0x96, 0x69, 0x20],
            error: [0xDC, 0x26, 0x26],
            idle: [0x9C, 0xA3, 0xAF],
            hud_bg: [0xFE, 0xFE, 0xFE, 0xEB],
        }
    }

    pub fn resolve(mode: AppThemeMode) -> Self {
        let use_dark = match mode {
            AppThemeMode::Dark => true,
            AppThemeMode::Light => false,
            AppThemeMode::System => is_system_dark_mode(),
        };
        if use_dark {
            Self::dark()
        } else {
            Self::light()
        }
    }
}

pub fn is_system_dark_mode() -> bool {
    unsafe {
        let sub_key = to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
        let val_name = to_wide("AppsUseLightTheme");
        let mut hkey: HKEY = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub_key.as_ptr(), 0, KEY_READ, &mut hkey) != ERROR_SUCCESS {
            return true;
        }
        let mut data = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        let mut kind = 0u32;
        let rc = RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            std::ptr::null_mut(),
            &mut kind,
            &mut data as *mut u32 as *mut u8,
            &mut size,
        );
        RegCloseKey(hkey);
        if rc == ERROR_SUCCESS {
            data == 0
        } else {
            true
        }
    }
}
