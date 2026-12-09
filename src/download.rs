use crate::{
    model::{self, Preview, Request},
    tools,
};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::{
    collections::HashSet,
    fs,
    io::{BufRead, BufReader, Write},
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};
use windows_sys::Win32::System::JobObjects::*;

#[cfg(test)]
mod integration {
    use super::*;
    use crate::model::SelectedItem;
    fn collect(root: &Path, request: Request, preview: bool) -> Result<Vec<Event>> {
        let (tx, rx) = mpsc::channel();
        run(
            root,
            request,
            preview,
            Default::default(),
            Arc::new(move |e| {
                let _ = tx.send(e);
            }),
        )?;
        let events: Vec<_> = rx.into_iter().collect();
        assert!(
            !events.iter().any(|event| matches!(event, Event::Error(_))),
            "{events:?}"
        );
        Ok(events)
    }

    fn check_streams(root: &Path, path: &Path, audio: bool) -> Result<()> {
        assert_eq!(
            path.extension().and_then(|s| s.to_str()),
            Some(if audio { "mp3" } else { "mp4" })
        );
        let check = tools::command(root.join("ffprobe.exe"))
            .args([
                "-v",
                "error",
                "-show_entries",
                "stream=codec_type",
                "-of",
                "csv=p=0",
            ])
            .arg(path)
            .output()?;
        assert!(check.status.success());
        let streams = String::from_utf8(check.stdout)?;
        assert!(streams.contains("audio"));
        assert_eq!(streams.contains("video"), !audio);
        Ok(())
    }

    #[test]
    #[ignore = "requires network access and a fixture URL"]
    fn media_pipeline() -> Result<()> {
        let root = PathBuf::from(std::env::var("YTDL_TEST_TOOLS")?);
        let out = tempfile::tempdir()?;
        let url = std::env::var("YTDL_TEST_URL")?;
        for audio in [false, true] {
            let events = collect(
                &root,
                Request {
                    url: url.clone(),
                    folder: out.path().into(),
                    audio,
                    playlist: false,
                    items: vec![],
                    height: Some(360),
                },
                false,
            )?;
            let file = events
                .iter()
                .find_map(|event| match event {
                    Event::File(file) => Some(&file.filepath),
                    _ => None,
                })
                .context("missing completed file")?;
            check_streams(&root, file, audio)?;
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires network access and a public playlist fixture"]
    fn playlist_pipeline() -> Result<()> {
        let root = PathBuf::from(std::env::var("YTDL_TEST_TOOLS")?);
        let out = tempfile::tempdir()?;
        let url = std::env::var("YTDL_TEST_PLAYLIST")?;
        let request = |audio, items| Request {
            url: url.clone(),
            folder: out.path().into(),
            audio,
            playlist: true,
            items,
            height: Some(360),
        };
        let events = collect(&root, request(false, vec![]), true)?;
        let info = events
            .iter()
            .find_map(|event| match event {
                Event::Preview(Preview::Playlist(info), _) => Some(info),
                _ => None,
            })
            .context("missing playlist preview")?;
        assert!(info.entries.len() >= 4);
        // Select two non-consecutive rows so an unintended full-playlist download fails here.
        let pick = || {
            [1, 3]
                .into_iter()
                .map(|row| SelectedItem {
                    index: row + 1,
                    id: info.entries[row].as_ref().unwrap().id.clone().unwrap(),
                })
                .collect()
        };
        for audio in [false, true] {
            let events = collect(&root, request(audio, pick()), false)?;
            let items: Vec<_> = events
                .iter()
                .filter_map(|event| match event {
                    Event::Item(item) => Some((
                        item.playlist_index,
                        item.playlist_autonumber,
                        item.n_entries,
                    )),
                    _ => None,
                })
                .collect();
            assert_eq!(
                items,
                [(Some(2), Some(1), Some(2)), (Some(4), Some(2), Some(2))],
                "{events:?}"
            );
            let mut current = None;
            let mut progress = HashSet::new();
            let mut saved = Vec::new();
            for event in &events {
                match event {
                    Event::Item(item) => current = item.playlist_index,
                    Event::Percent(_, _) => progress.extend(current),
                    Event::File(file) => {
                        saved.push(file.playlist_index);
                        check_streams(&root, &file.filepath, audio)?;
                    }
                    _ => {}
                }
            }
            assert_eq!(progress, HashSet::from([2, 4]));
            assert_eq!(saved, [Some(2), Some(4)]);
        }
        Ok(())
    }
}

#[derive(Debug)]
pub enum Event {
    Note(String),
    Percent(f32, &'static str),
    Item(ItemProgress),
    File(SavedFile),
    Preview(Preview, Option<image::RgbaImage>),
    Done(String),
    Error(String),
    Updated,
    UpdateAvailable(tools::Update),
    Cancelled,
}
#[derive(Debug, Deserialize)]
pub struct ItemProgress {
    pub title: String,
    pub playlist_index: Option<usize>,
    pub playlist_autonumber: Option<usize>,
    pub n_entries: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct SavedFile {
    pub playlist_index: Option<usize>,
    pub filepath: PathBuf,
}

pub type Notify = Arc<dyn Fn(Event) + Send + Sync>;
pub fn send_note(notify: &Notify, v: &str) {
    notify(Event::Note(v.to_owned()));
}

fn process_tree(child: &Child) -> Result<OwnedHandle> {
    // The handle owns the job. Closing it also stops ffmpeg or Deno spawned by yt-dlp.
    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        ensure!(!job.is_null(), "Không tạo được nhóm tiến trình.");
        let owner = OwnedHandle::from_raw_handle(job);
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            std::ptr::from_ref(&limits).cast(),
            std::mem::size_of_val(&limits) as u32,
        ) == 0
            || AssignProcessToJobObject(job, child.as_raw_handle()) == 0
        {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(owner)
    }
}
pub fn run(
    root: &Path,
    r: Request,
    preview: bool,
    stop: Arc<AtomicBool>,
    notify: Notify,
) -> Result<()> {
    if !preview {
        fs::create_dir_all(&r.folder)
            .with_context(|| format!("Không thể tạo thư mục {}.", r.folder.display()))?;
    }
    let note = |s: &str| send_note(&notify, s);
    let job = tools::Transfer {
        stop: &stop,
        note: &note,
    };
    let (yt, deno) = tools::engine(root, &job)?;
    if stop.load(Ordering::Relaxed) {
        notify(Event::Cancelled);
        return Ok(());
    }
    if !preview {
        tools::ffmpeg(root, &job)?;
    }
    if stop.load(Ordering::Relaxed) {
        notify(Event::Cancelled);
        return Ok(());
    }
    note(if preview {
        "Đang lấy thông tin…"
    } else {
        "Đang kết nối YouTube…"
    });
    let mut cmd = tools::command(yt);
    cmd.args([
        "--ignore-config",
        "--no-color",
        "--encoding",
        "utf-8",
        "--socket-timeout",
        "25",
        "--js-runtimes",
    ])
    .arg(format!("deno:{}", deno.display()));
    let mut selection = None;
    if preview {
        cmd.args([
            "--simulate",
            if r.playlist {
                "--yes-playlist"
            } else {
                "--no-playlist"
            },
            "--flat-playlist",
            "--dump-single-json",
            "--",
        ])
        .arg(&r.url);
    } else {
        if !r.items.is_empty() {
            let config = selection_config(&r)?;
            cmd.arg("--config-locations").arg(config.path());
            selection = Some(config);
        }
        cmd.arg("--ffmpeg-location").arg(root).args(r.args());
    }
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Không mở được yt-dlp.")?;
    let tree = match process_tree(&child) {
        Ok(job) => job,
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
    };
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let (tx, rx) = mpsc::channel();
    let stdout_tx = tx.clone();
    let reader = thread::spawn(move || {
        for s in BufReader::new(stdout).lines().map_while(Result::ok) {
            if stdout_tx.send((false, s)).is_err() {
                break;
            }
        }
    });
    let errors = thread::spawn(move || {
        for s in BufReader::new(stderr).lines().map_while(Result::ok) {
            if tx.send((true, s)).is_err() {
                break;
            }
        }
    });
    let mut files = 0;
    let mut last_error = String::new();
    let mut info = None;
    let mut attempted = HashSet::new();
    let mut expected = (!r.items.is_empty()).then_some(r.items.len());
    loop {
        if stop.load(Ordering::Relaxed) {
            drop(tree);
            let _ = child.wait();
            notify(Event::Cancelled);
            return Ok(());
        }
        match rx.recv_timeout(Duration::from_millis(150)) {
            Ok((true, s)) => {
                if !s.is_empty() {
                    last_error = s;
                }
            }
            Ok((false, s)) => {
                if preview {
                    if s.starts_with('{') {
                        info = Some(
                            serde_json::from_str::<Preview>(&s)
                                .context("Không đọc được thông tin YouTube.")?,
                        );
                    }
                } else if let Some(data) = s.strip_prefix("ITEM ") {
                    let item: ItemProgress = serde_json::from_str(data)?;
                    expected = expected.or(item.n_entries);
                    attempted.extend(item.playlist_index);
                    notify(Event::Item(item));
                } else if let Some(data) = s.strip_prefix("PROGRESS ") {
                    let mut fields = data.splitn(3, ' ');
                    let video = fields
                        .next()
                        .is_some_and(|codec| !matches!(codec, "none" | "NA"));
                    let audio = fields
                        .next()
                        .is_some_and(|codec| !matches!(codec, "none" | "NA"));
                    if let Some(percent) = fields
                        .next()
                        .and_then(|p| p.trim().trim_end_matches('%').parse::<f32>().ok())
                        .filter(|p| p.is_finite())
                    {
                        let stream = match (video, audio) {
                            (true, false) => "luồng hình",
                            (false, true) => "luồng âm thanh",
                            _ => "tệp",
                        };
                        notify(Event::Percent((percent / 100.).clamp(0., 1.), stream));
                    }
                } else if let Some(data) = s.strip_prefix("FILE ") {
                    let file: SavedFile = serde_json::from_str(data)?;
                    if file.filepath.is_file() {
                        files += 1;
                        notify(Event::File(file));
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    let status = child.wait()?;
    let _ = reader.join();
    let _ = errors.join();
    drop(selection);
    if files == 0 && !status.success() {
        bail!(
            "{}",
            if last_error.is_empty() {
                format!("yt-dlp dừng với mã {status}")
            } else {
                last_error
            }
        );
    }
    if preview {
        let info = info.context("Không tìm thấy thông tin video hoặc playlist.")?;
        let thumbnail = match &info {
            Preview::Video(video) if model::is_video_id(&video.id) => job.thumbnail(&video.id),
            _ => None,
        };
        job.check()?;
        notify(Event::Preview(info, thumbnail));
        notify(Event::Done("Đã lấy thông tin.".into()));
    } else {
        let missed = expected.unwrap_or(attempted.len()).saturating_sub(files);
        ensure!(
            files > 0,
            if !r.items.is_empty() {
                "Không lưu được video đã chọn. Hãy xem lại playlist và thử lại."
            } else {
                "Không tìm thấy tệp đầu ra."
            }
        );
        let mut summary = format!("Đã lưu {files} tệp.");
        if missed > 0 {
            summary.push_str(&format!(" {missed} mục chưa lưu."));
        }
        if !status.success() && !last_error.is_empty() {
            summary.push('\n');
            summary.push_str(&last_error);
        }
        if !status.success() || missed > 0 {
            notify(Event::Error(summary));
        } else {
            notify(Event::Done(summary));
        }
    }
    Ok(())
}

fn selection_config(request: &Request) -> Result<tempfile::NamedTempFile> {
    ensure!(
        request.playlist
            && request
                .items
                .iter()
                .all(|item| { item.index > 0 && model::is_video_id(&item.id) }),
        "Lựa chọn playlist không hợp lệ."
    );
    let mut config = tempfile::NamedTempFile::new()?;
    let indices: Vec<_> = request
        .items
        .iter()
        .map(|item| item.index.to_string())
        .collect();
    writeln!(config, "--playlist-items {}", indices.join(","))?;
    // Pin both the position and the video ID in case the playlist changes after preview.
    for item in &request.items {
        writeln!(
            config,
            "--match-filters \"playlist_index={} & id={}\"",
            item.index, item.id
        )?;
    }
    config.flush()?;
    Ok(config)
}
