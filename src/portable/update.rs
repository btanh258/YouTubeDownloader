//! Serialize updates for one portable EXE, independently of the configured data folder.
use anyhow::{Result, ensure};
use std::{
    fs, io,
    os::windows::{
        ffi::OsStrExt,
        fs::MetadataExt,
        io::{FromRawHandle, OwnedHandle},
    },
    path::Path,
};
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError, INVALID_HANDLE_VALUE},
    Storage::FileSystem::{
        FILE_ATTRIBUTE_REPARSE_POINT, FindClose, FindFirstFileW, MoveFileExW, WIN32_FIND_DATAW,
    },
    System::{
        SystemServices::{IO_REPARSE_TAG_CLOUD, IO_REPARSE_TAG_CLOUD_MASK},
        Threading::CreateMutexW,
    },
};

pub(super) fn key(exe: &Path) -> u64 {
    use sha2::{Digest, Sha256};
    // Both sides of an update must calculate the same key across Rust releases.
    let hash = Sha256::digest(exe.as_os_str().to_string_lossy().to_lowercase().as_bytes());
    u64::from_le_bytes(hash[..8].try_into().unwrap())
}
pub(super) fn lock(exe: &Path) -> Result<OwnedHandle> {
    let name = format!("Global\\YouTubeDownloader.Update.{:016x}\0", key(exe))
        .encode_utf16()
        .collect::<Vec<_>>();
    // The object's lifetime is the lock. No mutex ownership or waiting; Windows
    // closes the last non-inherited handle even if the updater crashes.
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        let error = GetLastError();
        ensure!(
            !handle.is_null(),
            "Không thể khóa tệp để cập nhật. Hãy kiểm tra quyền truy cập."
        );
        let handle = OwnedHandle::from_raw_handle(handle);
        ensure!(
            error != ERROR_ALREADY_EXISTS,
            "Ứng dụng đang cập nhật. Hãy chờ tiến trình trước hoàn tất."
        );
        Ok(handle)
    }
}
fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}
fn cloud_tag(tag: u32) -> bool {
    tag & !IO_REPARSE_TAG_CLOUD_MASK == IO_REPARSE_TAG_CLOUD
}

// OneDrive placeholders have reparse tags too. Never follow symlinks,
// junctions, or unknown reparse types when manipulating update files.
pub(super) fn check_path(path: &Path) -> Result<()> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.into()),
    };
    if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        let mut entry = WIN32_FIND_DATAW::default();
        // SAFETY: exact path, NUL-terminated, and a writable output buffer.
        unsafe {
            let h = FindFirstFileW(wide(path).as_ptr(), &mut entry);
            ensure!(
                h != INVALID_HANDLE_VALUE,
                "Không đọc được thuộc tính tệp cập nhật."
            );
            FindClose(h);
        }
        ensure!(
            cloud_tag(entry.dwReserved0),
            "Không thể cập nhật qua liên kết tệp hoặc thư mục."
        );
    }
    Ok(())
}

// Unlike std::fs::rename, MoveFileExW never overwrites another file.
pub(super) fn move_new(from: &Path, to: &Path) -> io::Result<()> {
    // SAFETY: both NUL-terminated paths live through the synchronous call.
    if unsafe { MoveFileExW(wide(from).as_ptr(), wide(to).as_ptr(), 0) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allow_cloud_files_but_not_links() {
        assert!(cloud_tag(0x9000601a));
        assert!(cloud_tag(0x9000001a));
        assert!(!cloud_tag(0xa000000c));
        assert!(!cloud_tag(0xa0000003));
    }
}
