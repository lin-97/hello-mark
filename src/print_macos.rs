use futures_channel::oneshot;
use std::{
    ffi::{CString, c_char, c_void},
    io,
    os::unix::ffi::OsStrExt,
    path::Path,
};

unsafe extern "C" {
    fn hm_print(
        html: *const u8,
        length: usize,
        path: *const c_char,
        context: *mut c_void,
        completion: extern "C" fn(*mut c_void, bool),
    );
}

extern "C" fn complete(context: *mut c_void, ok: bool) {
    // SAFETY: hm_print returns this sender once, when the native job ends.
    let sender = unsafe { Box::from_raw(context.cast::<oneshot::Sender<bool>>()) };
    let _ = sender.send(ok);
}

/// Called on the GPUI foreground executor. Only PDF export supplies a path.
pub async fn print(html: &str, pdf: Option<&Path>) -> io::Result<()> {
    let path = pdf
        .map(|p| CString::new(p.as_os_str().as_bytes()))
        .transpose()?;
    let (tx, rx) = oneshot::channel::<bool>();
    // SAFETY: AppKit copies both strings during this call. The boxed sender
    // stays alive until the completion callback, independently of the window.
    unsafe {
        hm_print(
            html.as_ptr(),
            html.len(),
            path.as_ref().map_or(std::ptr::null(), |p| p.as_ptr()),
            Box::into_raw(Box::new(tx)).cast(),
            complete,
        );
    }
    if rx.await.map_err(io::Error::other)? {
        Ok(())
    } else {
        Err(io::Error::other("系统未能完成打印或 PDF 导出。"))
    }
}
