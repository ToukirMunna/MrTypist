use crate::services::win32::{to_wide, GetProcAddress, LoadLibraryW};
use std::ffi::{c_char, c_double, c_int, c_void, CStr, CString};
use std::sync::OnceLock;

pub const SQLITE_OK: c_int = 0;
pub const SQLITE_ROW: c_int = 100;
pub const SQLITE_OPEN_READWRITE: c_int = 0x0000_0002;
pub const SQLITE_OPEN_CREATE: c_int = 0x0000_0004;
pub const SQLITE_OPEN_FULLMUTEX: c_int = 0x0001_0000;

#[repr(C)]
pub struct Sqlite3 {
    _private: [u8; 0],
}

#[repr(C)]
pub struct Sqlite3Stmt {
    _private: [u8; 0],
}

type FnOpenV2 = unsafe extern "C" fn(*const c_char, *mut *mut Sqlite3, c_int, *const c_char) -> c_int;
type FnClose = unsafe extern "C" fn(*mut Sqlite3) -> c_int;
type FnExec = unsafe extern "C" fn(
    *mut Sqlite3,
    *const c_char,
    Option<unsafe extern "C" fn(*mut c_void, c_int, *mut *mut c_char, *mut *mut c_char) -> c_int>,
    *mut c_void,
    *mut *mut c_char,
) -> c_int;
type FnPrepareV2 = unsafe extern "C" fn(
    *mut Sqlite3,
    *const c_char,
    c_int,
    *mut *mut Sqlite3Stmt,
    *mut *const c_char,
) -> c_int;
type FnStep = unsafe extern "C" fn(*mut Sqlite3Stmt) -> c_int;
type FnFinalize = unsafe extern "C" fn(*mut Sqlite3Stmt) -> c_int;
type FnBindText = unsafe extern "C" fn(*mut Sqlite3Stmt, c_int, *const c_char, c_int, isize) -> c_int;
type FnBindInt = unsafe extern "C" fn(*mut Sqlite3Stmt, c_int, c_int) -> c_int;
type FnBindDouble = unsafe extern "C" fn(*mut Sqlite3Stmt, c_int, c_double) -> c_int;
type FnColumnText = unsafe extern "C" fn(*mut Sqlite3Stmt, c_int) -> *const u8;
type FnColumnInt = unsafe extern "C" fn(*mut Sqlite3Stmt, c_int) -> c_int;
type FnColumnDouble = unsafe extern "C" fn(*mut Sqlite3Stmt, c_int) -> c_double;

const SQLITE_TRANSIENT: isize = -1;

struct Api {
    open_v2: FnOpenV2,
    close: FnClose,
    exec: FnExec,
    prepare_v2: FnPrepareV2,
    step: FnStep,
    finalize: FnFinalize,
    bind_text: FnBindText,
    bind_int: FnBindInt,
    bind_double: FnBindDouble,
    column_text: FnColumnText,
    column_int: FnColumnInt,
    column_double: FnColumnDouble,
}

unsafe fn load_sym<T: Copy>(module: isize, name: &[u8]) -> Option<T> {
    let ptr = GetProcAddress(module, name.as_ptr());
    if ptr.is_null() {
        return None;
    }
    Some(std::mem::transmute_copy::<*const c_void, T>(&ptr))
}

fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| unsafe {
        let dll = to_wide("winsqlite3.dll");
        let module = LoadLibraryW(dll.as_ptr());
        if module == 0 {
            return None;
        }
        Some(Api {
            open_v2: load_sym(module, b"sqlite3_open_v2\0")?,
            close: load_sym(module, b"sqlite3_close\0")?,
            exec: load_sym(module, b"sqlite3_exec\0")?,
            prepare_v2: load_sym(module, b"sqlite3_prepare_v2\0")?,
            step: load_sym(module, b"sqlite3_step\0")?,
            finalize: load_sym(module, b"sqlite3_finalize\0")?,
            bind_text: load_sym(module, b"sqlite3_bind_text\0")?,
            bind_int: load_sym(module, b"sqlite3_bind_int\0")?,
            bind_double: load_sym(module, b"sqlite3_bind_double\0")?,
            column_text: load_sym(module, b"sqlite3_column_text\0")?,
            column_int: load_sym(module, b"sqlite3_column_int\0")?,
            column_double: load_sym(module, b"sqlite3_column_double\0")?,
        })
    })
    .as_ref()
}

pub struct Connection {
    db: *mut Sqlite3,
    api: &'static Api,
}

impl Connection {
    pub fn open(path: &str) -> Option<Self> {
        let api = api()?;
        let c_path = CString::new(path).ok()?;
        let mut db: *mut Sqlite3 = std::ptr::null_mut();
        let flags = SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE | SQLITE_OPEN_FULLMUTEX;
        let rc = unsafe { (api.open_v2)(c_path.as_ptr(), &mut db, flags, std::ptr::null()) };
        if rc != SQLITE_OK || db.is_null() {
            if !db.is_null() {
                unsafe { (api.close)(db) };
            }
            return None;
        }
        Some(Self { db, api })
    }

    pub fn exec(&self, sql: &str) -> bool {
        let Ok(c_sql) = CString::new(sql) else {
            return false;
        };
        let rc = unsafe {
            (self.api.exec)(
                self.db,
                c_sql.as_ptr(),
                None,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        rc == SQLITE_OK
    }

    pub fn prepare(&self, sql: &str) -> Option<Statement<'_>> {
        let c_sql = CString::new(sql).ok()?;
        let mut stmt: *mut Sqlite3Stmt = std::ptr::null_mut();
        let rc = unsafe {
            (self.api.prepare_v2)(self.db, c_sql.as_ptr(), -1, &mut stmt, std::ptr::null_mut())
        };
        if rc != SQLITE_OK || stmt.is_null() {
            return None;
        }
        Some(Statement {
            stmt,
            api: self.api,
            _conn: self,
        })
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        if !self.db.is_null() {
            unsafe { (self.api.close)(self.db) };
        }
    }
}

pub struct Statement<'a> {
    stmt: *mut Sqlite3Stmt,
    api: &'static Api,
    _conn: &'a Connection,
}

impl Statement<'_> {
    pub fn bind_text(&self, idx: i32, val: &str) {
        unsafe {
            (self.api.bind_text)(
                self.stmt,
                idx,
                val.as_ptr() as *const c_char,
                val.len() as c_int,
                SQLITE_TRANSIENT,
            );
        }
    }

    pub fn bind_int(&self, idx: i32, val: i32) {
        unsafe {
            (self.api.bind_int)(self.stmt, idx, val);
        }
    }

    pub fn bind_double(&self, idx: i32, val: f64) {
        unsafe {
            (self.api.bind_double)(self.stmt, idx, val);
        }
    }

    pub fn step(&self) -> c_int {
        unsafe { (self.api.step)(self.stmt) }
    }

    pub fn column_text(&self, idx: i32) -> String {
        let ptr = unsafe { (self.api.column_text)(self.stmt, idx) };
        if ptr.is_null() {
            return String::new();
        }
        unsafe { CStr::from_ptr(ptr as *const c_char) }
            .to_string_lossy()
            .into_owned()
    }

    pub fn column_int(&self, idx: i32) -> i32 {
        unsafe { (self.api.column_int)(self.stmt, idx) }
    }

    pub fn column_double(&self, idx: i32) -> f64 {
        unsafe { (self.api.column_double)(self.stmt, idx) }
    }
}

impl Drop for Statement<'_> {
    fn drop(&mut self) {
        if !self.stmt.is_null() {
            unsafe { (self.api.finalize)(self.stmt) };
        }
    }
}
