//! Forward launches to the window belonging to this EXE and data directory.
use anyhow::{Result, ensure};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
};
use windows_sys::Win32::{System::DataExchange::COPYDATASTRUCT, UI::WindowsAndMessaging::*};

const TAG: usize = 0x5944444c;

pub fn class(root: &Path) -> Result<String> {
    let mut h = DefaultHasher::new();
    std::env::current_exe()?.hash(&mut h);
    root.hash(&mut h);
    Ok(format!("YouTubeDownloader-{:x}", h.finish()))
}

// Lock only during startup so near-simultaneous clicks cannot both create a window.
pub fn launch_lock(root: &Path) -> Result<std::fs::File> {
    let file = std::fs::File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(root.join(".launch"))?;
    file.lock()?;
    Ok(file)
}

pub fn forward(root: &Path, arg: &str) -> Result<bool> {
    let class: Vec<u16> = class(root)?.encode_utf16().chain([0]).collect();
    ensure!(arg.len() <= 8192, "Liên kết quá dài.");
    let data = COPYDATASTRUCT {
        dwData: TAG,
        cbData: arg.len() as u32,
        lpData: arg.as_ptr().cast_mut().cast(),
    };
    let mut received = 0;
    // SAFETY: Windows copies the bytes synchronously. The string and structure
    // stay alive through the call. No pointers are passed through PostMessage.
    unsafe {
        let hwnd = FindWindowW(class.as_ptr(), std::ptr::null());
        if hwnd.is_null() {
            return Ok(false);
        }
        let sent = SendMessageTimeoutW(
            hwnd,
            WM_COPYDATA,
            0,
            (&data as *const COPYDATASTRUCT) as isize,
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            3000,
            &mut received,
        );
        ensure!(
            sent != 0 && received == 1,
            "Ứng dụng đang bận. Hãy thử gửi lại liên kết."
        );
        if IsIconic(hwnd) != 0 {
            ShowWindowAsync(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd);
    }
    Ok(true)
}

/// # Safety
/// Only call from a WM_COPYDATA callback with its original lParam.
pub unsafe fn receive(l: isize) -> Option<String> {
    let data = unsafe { (l as *const COPYDATASTRUCT).as_ref()? };
    if data.dwData != TAG || data.lpData.is_null() || !(1..=8192).contains(&data.cbData) {
        return None;
    }
    // Windows owns this buffer only for the duration of the callback.
    let bytes =
        unsafe { std::slice::from_raw_parts(data.lpData.cast::<u8>(), data.cbData as usize) };
    std::str::from_utf8(bytes).ok().map(str::to_owned)
}
