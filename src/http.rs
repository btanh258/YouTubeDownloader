//! Synchronous WinHTTP, used only from a worker. Keep network buffers bounded.
use crate::tools::Transfer;
use anyhow::{Context, Result, ensure};
use std::{
    ffi::c_void,
    io::{self, Write},
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::Networking::WinHttp::*;

struct Handle(*mut c_void);
impl Handle {
    fn new(raw: *mut c_void) -> io::Result<Self> {
        if raw.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self(raw))
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: each successful WinHTTP call returns a unique owned handle.
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn check(ok: i32) -> io::Result<()> {
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub fn download(
    job: &Transfer<'_>,
    url: &str,
    mut output: impl Write,
    label: Option<&str>,
) -> Result<()> {
    job.check()?;
    let url = url::Url::parse(url)?;
    ensure!(
        url.scheme() == "https" && url.port().is_none(),
        "Liên kết tải không hợp lệ."
    );
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    let host = wide(url.host_str().context("Thiếu máy chủ.")?);
    let path = wide(&url[url::Position::BeforePath..url::Position::AfterQuery]);
    let started = Instant::now();
    let timeout = Duration::from_secs(if label.is_some() { 900 } else { 45 });
    // SAFETY: synchronous session. All strings are NUL terminated and all
    // buffers remain live until their respective calls finish.
    unsafe {
        let session = Handle::new(WinHttpOpen(
            windows_sys::core::w!("YouTubeDownloader"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        check(WinHttpSetTimeouts(session.0, 10000, 15000, 15000, 15000))?;
        let connection = Handle::new(WinHttpConnect(session.0, host.as_ptr(), 443, 0))?;
        let request = Handle::new(WinHttpOpenRequest(
            connection.0,
            null(),
            path.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        check(WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0))?;
        job.check()?;
        check(WinHttpReceiveResponse(request.0, null_mut()))?;
        let mut status = 0u32;
        let mut len = size_of::<u32>() as u32;
        check(WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            std::ptr::from_mut(&mut status).cast(),
            &mut len,
            null_mut(),
        ))?;
        ensure!(
            !matches!(status, 403 | 429),
            "Máy chủ từ chối hoặc giới hạn lượt tải. Hãy thử lại sau (HTTP {status})."
        );
        ensure!(status == 200, "Máy chủ trả về HTTP {status}.");
        let mut buf = vec![0u8; 64 * 1024];
        let mut total = 0u64;
        let mut last = Instant::now();
        loop {
            job.check()?;
            ensure!(
                started.elapsed() < timeout,
                "Kết nối tải xuống quá thời gian chờ."
            );
            let mut read = 0u32;
            check(WinHttpReadData(
                request.0,
                buf.as_mut_ptr().cast(),
                buf.len() as u32,
                &mut read,
            ))?;
            if read == 0 {
                break;
            }
            total += u64::from(read);
            ensure!(
                label.is_some() || total <= 8 * 1024 * 1024,
                "Phản hồi vượt giới hạn."
            );
            output.write_all(&buf[..read as usize])?;
            if let Some(label) = label
                && last.elapsed() >= Duration::from_millis(800)
            {
                last = Instant::now();
                (job.note)(&format!(
                    "Đang tải {label}… {:.1} MiB",
                    total as f64 / 1_048_576.
                ));
            }
        }
    }
    output.flush()?;
    job.check()
}
