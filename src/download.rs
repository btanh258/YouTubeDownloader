use crate::{
    model::{self, PlaylistEntry, PlaylistInfo, Preview, Request, VideoInfo},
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

    #[test]
    fn streams_preview_batches_and_preserves_missing_positions() -> Result<()> {
        let (tx, rx) = mpsc::channel();
        let notify: Notify = Arc::new(move |e| tx.send(e).unwrap());
        let mut stream = PreviewStream::default();
        for i in (1..=73).filter(|&i| i != 3) {
            let line = format!(
                r#"{{"playlist_index":{i},"playlist_title":"Example","title":"Video {i}"}}"#
            );
            stream.push(&line, true, &notify)?;
            if i == 8 {
                let Event::Preview(Preview::Playlist(first), _) = rx.try_recv()? else {
                    panic!("missing first batch");
                };
                assert_eq!(first.title.as_deref(), Some("Example"));
                assert_eq!(first.entries.len(), 8);
                assert!(first.entries[2].is_none());
                assert_eq!(
                    first.entries[3].as_ref().unwrap().title.as_deref(),
                    Some("Video 4")
                );
            }
        }
        assert!(
            stream
                .push(r#"{"playlist_index":73}"#, true, &notify)
                .is_err()
        );
        stream.flush(&notify);
        stream.flush(&notify);
        let sizes: Vec<_> = rx
            .try_iter()
            .map(|e| match e {
                Event::Preview(Preview::Playlist(list), _) => list.entries.len(),
                _ => panic!("expected a playlist"),
            })
            .collect();
        assert_eq!(sizes, [64, 1]);
        Ok(())
    }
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

    #[test]
    #[ignore = "requires a public YouTube Mix and an existing yt-dlp"]
    fn mix_preview() -> Result<()> {
        let root = PathBuf::from(std::env::var("YTDL_TEST_TOOLS")?);
        let dir = tempfile::tempdir()?;
        let incoming = crate::browser::parse(&root, "ytdl://send/?list=RDCpnlt4psFbg&format=mp4")?;
        assert!(incoming.preview() && !incoming.quick);
        let request = Request {
            url: incoming.url,
            playlist: true,
            audio: false,
            items: vec![],
            folder: dir.path().into(),
            height: None,
        };
        let events = collect(&root, request, true)?;
        let mut rows = 0;
        for event in events {
            match event {
                Event::Preview(Preview::Playlist(batch), _) => {
                    if rows == 0 {
                        assert!(batch.mix);
                    }
                    rows += batch.entries.len();
                }
                Event::Preview(Preview::Video(_), _) | Event::Item(_) | Event::File(_) => {
                    panic!("unexpected fallback to single video or download")
                }
                _ => {}
            }
        }
        println!("Mix preview: {rows} rows");
        assert!((1..=model::MIX_LIMIT).contains(&rows));
        assert_eq!(fs::read_dir(dir.path())?.count(), 0);
        Ok(())
    }

    #[test]
    #[ignore = "requires test tools and network access to the non-music test clip"]
    fn mix_selected_clip() -> Result<()> {
        let root = PathBuf::from(std::env::var("YTDL_TEST_TOOLS")?);
        let dir = tempfile::tempdir()?;
        for audio in [false, true] {
            let req = Request {
                url: "https://www.youtube.com/watch?v=jNQXAC9IVRw&list=RDMM".into(),
                playlist: true,
                audio,
                items: vec![SelectedItem {
                    index: 7,
                    id: "jNQXAC9IVRw".into(),
                }],
                folder: dir.path().into(),
                height: Some(360),
            };
            let events = collect(&root, req, false)?;
            let mut count = 0;
            for event in events {
                match event {
                    Event::Item(item) => assert_eq!(
                        (
                            item.playlist_index,
                            item.playlist_autonumber,
                            item.n_entries
                        ),
                        (Some(7), Some(1), Some(1))
                    ),
                    Event::File(file) => {
                        assert_eq!(file.playlist_index, Some(7));
                        check_streams(&root, &file.filepath, audio)?;
                        count += 1;
                    }
                    _ => {}
                }
            }
            assert_eq!(count, 1);
        }
        Ok(())
    }

    fn check_streams(root: &Path, path: &Path, audio: bool) -> Result<()> {
        assert_eq!(
            path.extension().and_then(|s| s.to_str()),
            Some(if audio { "mp3" } else { "mp4" })
        );
        let check = tools::command(root.join("Tools/ffprobe.exe"))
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
        let preview = collect(
            &root,
            Request {
                url: url.clone(),
                folder: out.path().into(),
                audio: false,
                playlist: false,
                items: vec![],
                height: None,
            },
            true,
        )?;
        assert!(preview.iter().any(|e| matches!(e, Event::Preview(Preview::Video(v), _) if model::is_video_id(&v.id) && v.title.is_some())));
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
        let entries: Vec<_> = events
            .iter()
            .filter_map(|event| match event {
                Event::Preview(Preview::Playlist(info), _) => Some(info.entries.iter()),
                _ => None,
            })
            .flatten()
            .collect();
        assert!(entries.len() >= 4);
        // Select two non-consecutive rows so an unintended full-playlist download fails here.
        let pick = || {
            [1, 3]
                .into_iter()
                .map(|row| SelectedItem {
                    index: row + 1,
                    id: entries[row].as_ref().unwrap().id.clone().unwrap(),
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
    id: String,
    pub title: String,
    pub playlist_index: Option<usize>,
    pub playlist_autonumber: Option<usize>,
    pub n_entries: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct SavedFile {
    id: String,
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
#[derive(Deserialize)]
struct FlatEntry {
    playlist_index: Option<usize>,
    playlist_title: Option<String>,
    playlist_channel: Option<String>,
    playlist_uploader: Option<String>,
    playlist_count: Option<usize>,
    #[serde(flatten)]
    entry: PlaylistEntry,
}

#[derive(Default)]
struct PreviewStream {
    video: Option<VideoInfo>,
    batch: PlaylistInfo,
    last_index: usize,
}

impl PreviewStream {
    fn push(&mut self, line: &str, playlist: bool, notify: &Notify) -> Result<()> {
        if playlist {
            let row: FlatEntry = serde_json::from_str(line)?;
            if let Some(index) = row.playlist_index {
                // Keep the original positions even when YouTube omits an item.
                ensure!(
                    index > self.last_index && index - self.last_index <= 100_000,
                    "Vị trí video trong playlist không hợp lệ."
                );
                if self.last_index == 0 {
                    self.batch.title = row.playlist_title;
                    self.batch.channel = row.playlist_channel;
                    self.batch.uploader = row.playlist_uploader;
                    self.batch.playlist_count = row.playlist_count;
                }
                self.batch
                    .entries
                    .extend(std::iter::repeat_n(None, index - self.last_index - 1));
                self.batch.entries.push(Some(row.entry));
                self.last_index = index;
                if index == 8 || self.batch.entries.len() >= 64 {
                    self.flush(notify);
                }
                return Ok(());
            }
        }
        ensure!(
            self.last_index == 0 && self.video.is_none(),
            "Thiếu vị trí video trong playlist."
        );
        self.video = Some(serde_json::from_str(line)?);
        Ok(())
    }

    fn flush(&mut self, notify: &Notify) {
        if !self.batch.entries.is_empty() {
            notify(Event::Preview(
                Preview::Playlist(std::mem::take(&mut self.batch)),
                None,
            ));
        }
    }
}

pub fn run(
    root: &Path,
    r: Request,
    preview: bool,
    stop: Arc<AtomicBool>,
    notify: Notify,
) -> Result<()> {
    let mix = r.mix_url();
    if mix.is_some() && !preview {
        ensure!(
            (1..=model::MIX_LIMIT).contains(&r.items.len())
                && r.items
                    .iter()
                    .all(|item| (1..=model::MIX_LIMIT).contains(&item.index)
                        && model::is_video_id(&item.id)),
            "Hãy xem Mix và chọn video trước khi tải."
        );
    }
    if !preview {
        fs::create_dir_all(&r.folder)
            .with_context(|| format!("Không thể tạo thư mục {}.", r.folder.display()))?;
    }
    let note = |s: &str| send_note(&notify, s);
    let job = tools::Transfer {
        stop: &stop,
        note: &note,
    };
    let yt = tools::downloader(root, &job)?;
    job.check()?;
    if !preview {
        tools::ffmpeg(root, &job)?;
    }
    job.check()?;
    note(if preview {
        "Đang lấy thông tin…"
    } else {
        "Đang kết nối YouTube…"
    });
    let mut info = PreviewStream::default();
    let attempt = |use_js: bool, info: &mut PreviewStream| -> Result<()> {
        job.check()?;
        let mut cmd = tools::command(&yt);
        cmd.args([
            "--ignore-config",
            "--no-color",
            "--encoding",
            "utf-8",
            "--socket-timeout",
            "25",
        ]);
        if use_js {
            let deno = tools::deno(root, &job)?;
            cmd.arg("--js-runtimes")
                .arg(format!("deno:{}", deno.display()));
        } else {
            cmd.args(["--no-js-runtimes", "--ignore-no-formats-error"]);
        }
        if preview {
            cmd.arg("--simulate");
            if mix.is_some() {
                info.batch.mix = true;
                cmd.arg("--playlist-end").arg(model::MIX_LIMIT.to_string());
            }
            if r.playlist {
                cmd.args(["--yes-playlist","--flat-playlist","--lazy-playlist","--print",
                "%(.{playlist_index,playlist_title,playlist_channel,playlist_uploader,playlist_count,id,title,duration,availability,channel,uploader,upload_date})j"]);
            } else {
                cmd.args([
                    "--no-playlist",
                    "--print",
                    "%(.{id,title,channel,uploader,duration,upload_date})j",
                ]);
            }
            cmd.arg("--").arg(mix.as_ref().unwrap_or(&r.url));
        } else {
            cmd.arg("--ffmpeg-location").arg(root.join("Tools"));
        }
        execute(cmd, &r, &job, &notify, preview.then_some(info))?;
        if preview {
            if mix.is_some() && info.video.is_some() {
                bail!("Không mở được Mix. Hãy sao chép liên kết từ video đang phát trong Mix.");
            }
            if let Some(video) = &info.video {
                ensure!(model::is_video_id(&video.id), "Không tìm thấy ID video.");
                if !use_js {
                    ensure!(
                        video.title.as_ref().is_some_and(|t| !t.is_empty())
                            && video.duration.is_some()
                            && video.channel.as_ref().or(video.uploader.as_ref()).is_some()
                            && video.upload_date.is_some(),
                        "Thiếu thông tin video."
                    );
                }
            } else {
                ensure!(info.last_index > 0, "Không tìm thấy video trong playlist.");
            }
        }
        Ok(())
    };
    let result = attempt(!preview, &mut info);
    // Never restart a partially displayed playlist or retry real downloads.
    if preview && mix.is_some() && result.is_err() && info.last_index == 0 {
        job.check()?;
        if info.video.is_some()
            || result
                .as_ref()
                .is_err_and(|e| e.to_string().contains("playlist type is unviewable"))
        {
            bail!("Không mở được Mix. Hãy mở video trong Mix trên YouTube rồi chọn Xem playlist.");
        }
    }
    if preview && result.is_err() && info.last_index == 0 {
        job.check()?;
        note("Đang lấy thêm thông tin bằng Deno…");
        info = PreviewStream::default();
        attempt(true, &mut info)?;
    } else {
        result?;
    }
    if preview {
        if let Some(video) = info.video {
            let thumbnail = job.thumbnail(&video.id);
            job.check()?;
            notify(Event::Preview(Preview::Video(video), thumbnail));
        } else {
            info.flush(&notify);
        }
        let status = if mix.is_some() {
            format!(
                "Mix · Hiển thị tối đa {} video. Chọn video bạn muốn tải.",
                model::MIX_LIMIT
            )
        } else {
            "Đã lấy thông tin.".into()
        };
        notify(Event::Done(status));
    }
    Ok(())
}

fn execute(
    mut cmd: std::process::Command,
    r: &Request,
    job: &tools::Transfer<'_>,
    notify: &Notify,
    mut preview: Option<&mut PreviewStream>,
) -> Result<()> {
    let mix = r.mix_url().is_some();
    let mut selection = None;
    if preview.is_none() {
        if !mix && !r.items.is_empty() {
            let config = selection_config(r)?;
            cmd.arg("--config-locations").arg(config.path());
            selection = Some(config);
        }
        cmd.args(r.args());
    }
    job.check()?;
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
    let (tx, rx) = mpsc::sync_channel(128);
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

    let mut attempted = HashSet::new();
    let mut expected = (!r.items.is_empty()).then_some(r.items.len());
    loop {
        if job.stop.load(Ordering::Relaxed) {
            drop(tree);
            let _ = child.wait();
            return Err(tools::Cancelled.into());
        }
        match rx.recv_timeout(Duration::from_millis(150)) {
            Ok((true, s)) => {
                if !s.is_empty() {
                    last_error = s;
                }
            }
            Ok((false, s)) => {
                if let Some(info) = preview.as_deref_mut() {
                    if s.starts_with('{') {
                        info.push(&s, r.playlist, notify)
                            .context("Không đọc được thông tin YouTube.")?;
                    }
                } else if let Some(data) = s.strip_prefix("ITEM ") {
                    let mut item: ItemProgress = serde_json::from_str(data)?;
                    if mix {
                        let (order, index) = mix_position(r, &item.id)?;
                        item.playlist_index = Some(index);
                        item.playlist_autonumber = Some(order);
                        item.n_entries = Some(r.items.len());
                    }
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
                    let mut file: SavedFile = serde_json::from_str(data)?;
                    if mix {
                        file.playlist_index = Some(mix_position(r, &file.id)?.1);
                    }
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
    job.check()?;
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
    if preview.is_none() {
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

fn mix_position(request: &Request, id: &str) -> Result<(usize, usize)> {
    request
        .items
        .iter()
        .enumerate()
        .find(|(_, item)| item.id == id)
        .map(|(order, item)| (order + 1, item.index))
        .context("Video không có trong các mục đã chọn của Mix.")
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
