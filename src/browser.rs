//! A browser request carries one YouTube ID. Never accept paths, command
//! arguments or arbitrary URLs in the quick-download protocol.
use crate::model::{is_playlist_link, is_video_id, youtube_url};
use anyhow::{Result, bail, ensure};
use std::{fs, path::Path};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Incoming {
    pub url: String,
    pub audio: bool,
    pub height: Option<u32>,
    pub quick: bool,
}

pub fn parse(root: &Path, raw: &str) -> Result<Incoming> {
    ensure!(raw.len() <= 8192, "Liên kết quá dài.");
    if raw.eq_ignore_ascii_case("ytdl://open/") {
        return Ok(Incoming::default());
    }
    if !raw.starts_with("ytdl://send/?") {
        return Ok(Incoming {
            url: youtube_url(raw)?,
            ..Default::default()
        });
    }
    let uri = url::Url::parse(raw)?;
    let mut req = Incoming::default();
    let mut key = String::new();
    let mut video = false;
    let mut seen = std::collections::HashSet::new();
    for (name, val) in uri.query_pairs() {
        ensure!(seen.insert(name.clone()), "Tham số bị lặp.");
        match name.as_ref() {
            "video" if req.url.is_empty() && is_video_id(&val) => {
                req.url = format!("https://www.youtube.com/watch?v={val}");
                video = true;
            }
            "list"
                if req.url.is_empty()
                    && (1..=128).contains(&val.len())
                    && val
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c)) =>
            {
                req.url = format!("https://www.youtube.com/playlist?list={val}");
            }
            "format" if matches!(val.as_ref(), "mp3" | "mp4") => req.audio = val == "mp3",
            "height"
                if matches!(
                    val.as_ref(),
                    "360" | "480" | "720" | "1080" | "1440" | "2160"
                ) =>
            {
                req.height = Some(val.parse()?)
            }
            "quick" => key = val.into_owned(),
            _ => bail!("Liên kết tiện ích không hợp lệ."),
        }
    }
    ensure!(!req.url.is_empty(), "Thiếu mã video hoặc playlist.");
    if video && key.len() == 32 && key.bytes().all(|b| b.is_ascii_hexdigit()) {
        req.quick = fs::read_to_string(root.join("extension/pair.js"))
            .is_ok_and(|s| s == format!("const YTDL_PAIR = '{key}';"));
    }
    Ok(req)
}

impl Incoming {
    pub fn preview(&self) -> bool {
        is_playlist_link(&self.url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paired_quick_download_only_for_single_video() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let dir = crate::tools::extension(root)?;
        let pair = fs::read_to_string(dir.join("pair.js"))?;
        crate::tools::extension(root)?;
        let key = pair.split('\'').nth(1).unwrap();
        let send = |q: &str| parse(root, &format!("ytdl://send/?{q}&quick={key}"));
        let req = send("video=jNQXAC9IVRw&format=mp3&height=720")?;
        assert!(req.quick && req.audio && !req.preview());
        assert_eq!(req.height, Some(720));
        let list = send("list=UU9V9zPoCrCjFYCztJOAu22A&format=mp4")?;
        assert!(list.preview() && !list.quick);
        assert!(!parse(root, "ytdl://send/?video=jNQXAC9IVRw&quick=1")?.quick);
        for bad in [
            "video=invalid",
            "video=jNQXAC9IVRw&list=x",
            "list=../",
            "list=x&list=y",
            "list=x&height=0",
            "list=x&folder=c",
        ] {
            assert!(send(bad).is_err());
        }
        assert!(
            parse(
                root,
                "ytdl://https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3DjNQXAC9IVRw"
            )
            .is_ok()
        );
        Ok(())
    }
}
