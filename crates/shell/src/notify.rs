// User-session D-Bus only; no system bus, daemon installation, shell or schema parser.
use std::{
    ffi::{c_void, CStr, CString},
    os::raw::c_char,
    ptr,
};
type P = *mut c_void;
extern "C" {
    fn g_bus_get_sync(bus: i32, cancellable: P, err: P) -> P;
    fn g_dbus_connection_call_sync(
        con: P,
        dest: *const c_char,
        obj: *const c_char,
        iface: *const c_char,
        method: *const c_char,
        param: P,
        ty: P,
        flags: i32,
        ms: i32,
        cancel: P,
        err: P,
    ) -> P;
    fn g_variant_new_boolean(b: i32) -> P;
    fn g_variant_new_tuple(v: *const P, n: usize) -> P;
    fn g_variant_get_child_value(v: P, n: usize) -> P;
    fn g_variant_n_children(v: P) -> usize;
    fn g_variant_get_boolean(v: P) -> i32;
    fn g_variant_get_string(v: P, n: *mut usize) -> *const c_char;
    fn g_variant_get_type_string(v: P) -> *const c_char;
    fn g_variant_unref(v: P);
    fn g_object_unref(v: P);
}
struct V(P);
impl Drop for V {
    fn drop(&mut self) {
        unsafe { g_variant_unref(self.0) }
    }
}
impl V {
    fn child(&self, n: usize) -> V {
        V(unsafe { g_variant_get_child_value(self.0, n) })
    }
    fn string(&self) -> String {
        unsafe {
            CStr::from_ptr(g_variant_get_string(self.0, ptr::null_mut()))
                .to_string_lossy()
                .into()
        }
    }
}
fn call(name: &str, arg: Option<bool>, signature: &str) -> Result<V, ()> {
    unsafe {
        let bus = g_bus_get_sync(2, ptr::null_mut(), ptr::null_mut());
        if bus.is_null() {
            return Err(());
        }
        let args = arg
            .map(|x| g_variant_new_tuple(&g_variant_new_boolean(x as i32), 1))
            .unwrap_or(ptr::null_mut());
        let v = g_dbus_connection_call_sync(
            bus,
            b"org.freedesktop.Notifications\0".as_ptr().cast(),
            b"/org/keryxlinux/Notifications\0".as_ptr().cast(),
            b"org.keryxlinux.Notifications\0".as_ptr().cast(),
            CString::new(name).unwrap().as_ptr(),
            args,
            ptr::null_mut(),
            1,
            900,
            ptr::null_mut(),
            ptr::null_mut(),
        );
        g_object_unref(bus);
        if v.is_null() {
            return Err(());
        }
        let r = V(v);
        if CStr::from_ptr(g_variant_get_type_string(v)).to_bytes() != signature.as_bytes() {
            return Err(());
        }
        Ok(r)
    }
}
pub fn dnd() -> Result<bool, ()> {
    Ok(unsafe { g_variant_get_boolean(call("GetDnd", None, "(b)")?.child(0).0) } != 0)
}
pub fn set_dnd(on: bool) -> Result<(), ()> {
    call("SetDnd", Some(on), "()").map(|_| ())
}
pub fn history() -> Result<Vec<String>, ()> {
    let rows = call("GetRecent", None, "(a(usss))")?.child(0);
    let count = unsafe { g_variant_n_children(rows.0) };
    Ok((0..count.min(5))
        .map(|i| {
            let r = rows.child(i);
            let clean = |s: String| {
                s.split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .chars()
                    .take(120)
                    .collect::<String>()
            };
            let app = clean(r.child(1).string());
            let summary = clean(r.child(2).string());
            format!("{app} · {summary}")
        })
        .collect())
}

pub fn clear_history() -> Result<(), ()> {
    call("ClearHistory", None, "()").map(|_| ())
}
