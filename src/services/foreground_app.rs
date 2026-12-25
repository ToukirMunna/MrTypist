use crate::services::win32::{
    from_wide_nul, CloseHandle, GetForegroundWindow, GetWindowThreadProcessId, OpenProcess,
    QueryFullProcessImageNameW,
};
use std::time::{Duration, Instant};

const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

pub struct ForegroundAppService {
    last_check: Option<Instant>,
    cached_app: String,
}

impl Default for ForegroundAppService {
    fn default() -> Self {
        Self::new()
    }
}

impl ForegroundAppService {
    pub fn new() -> Self {
        Self {
            last_check: None,
            cached_app: "Unknown".to_string(),
        }
    }

    pub fn active_app_name(&mut self) -> String {
        let now = Instant::now();
        if let Some(last) = self.last_check {
            if now.duration_since(last) < Duration::from_millis(500) {
                return self.cached_app.clone();
            }
        }
        self.last_check = Some(now);

        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd == 0 {
                return self.cached_app.clone();
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == 0 {
                return self.cached_app.clone();
            }
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle == 0 {
                return self.cached_app.clone();
            }
            let mut buf = [0u16; 512];
            let mut size = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut size);
            CloseHandle(handle);
            if ok != 0 && size > 0 {
                let full = from_wide_nul(&buf[..size as usize]);
                let name = full
                    .rsplit(['\\', '/'])
                    .next()
                    .unwrap_or("Unknown");
                let stem = name.strip_suffix(".exe").or_else(|| name.strip_suffix(".EXE")).unwrap_or(name);
                if !stem.trim().is_empty() {
                    self.cached_app = stem.to_string();
                }
            }
        }
        self.cached_app.clone()
    }
}
