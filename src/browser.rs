//! A browser request carries a YouTube ID and an optional Mix seed. Never accept paths, command
//! arguments or arbitrary URLs in the quick-download protocol.
use crate::model::{is_playlist_link, is_video_id, valid_list_id, youtube_url};
use anyhow::{Result, bail, ensure};
use std::{fs, path::Path};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Incoming {
    pub url: String,
    pub audio: bool,
    pub height: Option<u32>,
    pub quick: bool,
    playlist: bool,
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
    let mut seed = None;
    let mut list = None;
    let mut seen = std::collections::HashSet::new();
    for (name, val) in uri.query_pairs() {
        ensure!(seen.insert(name.clone()), "Tham số bị lặp.");
        match name.as_ref() {
            "video" if list.is_none() && is_video_id(&val) => {
                req.url = format!("https://www.youtube.com/watch?v={val}");
                video = true;
            }
            "list" if !video && valid_list_id(&val) => list = Some(val.into_owned()),
            "seed" if is_video_id(&val) => seed = Some(val.into_owned()),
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
    if let Some(seed) = seed {
        let Some(id) = list.as_deref().filter(|s| s.starts_with("RD")) else {
            bail!("Liên kết Mix không hợp lệ.");
        };
        req.playlist = true;
        req.url = format!("https://www.youtube.com/watch?v={seed}&list={id}");
    } else if let Some(id) = list {
        req.url = format!("https://www.youtube.com/playlist?list={id}");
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
        self.playlist || is_playlist_link(&self.url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mix_seed_cannot_become_a_quick_video() -> Result<()> {
        let root = tempfile::tempdir()?;
        let request = |query: &str| parse(root.path(), &format!("ytdl://send/?{query}"));
        for q in [
            "list=RDCpnlt4psFbg&seed=jNQXAC9IVRw",
            "seed=jNQXAC9IVRw&list=RDCpnlt4psFbg",
        ] {
            let req = request(q)?;
            assert!(req.preview() && !req.quick && !req.audio);
            assert_eq!(
                req.url,
                "https://www.youtube.com/watch?v=jNQXAC9IVRw&list=RDCpnlt4psFbg"
            );
        }
        assert!(request("list=RDCpnlt4psFbg&format=mp3")?.audio);
        for q in [
            "video=jNQXAC9IVRw&seed=jNQXAC9IVRw",
            "list=PL123&seed=jNQXAC9IVRw",
            "seed=no&list=RDMM",
            "list=RDMM&video=jNQXAC9IVRw",
            "seed=jNQXAC9IVRw",
        ] {
            assert!(request(q).is_err());
        }
        Ok(())
    }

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
