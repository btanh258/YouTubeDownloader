//! Public release pages remain available when the unauthenticated API quota is exhausted.
use super::{Asset, Cancelled, Release, Transfer, version};
use anyhow::{Context, Result, ensure};

pub(super) fn latest(job: &Transfer<'_>, repo: &str, name: &str) -> Result<Release> {
    match super::release(job, repo) {
        Ok(release) => Ok(release),
        Err(e) if e.is::<Cancelled>() => Err(e),
        Err(_) => {
            job.check()?;
            (job.note)("Đang kiểm tra trực tiếp trang phát hành GitHub…");
            let result = from_page(repo, name, |url| Ok(String::from_utf8(job.get(url)?)?));
            job.check()?;
            result.map_err(|_| {
                anyhow::anyhow!(
                    "Chưa lấy được thông tin xác minh từ GitHub. Kiểm tra mạng hoặc thử lại sau."
                )
            })
        }
    }
}

fn from_page(
    repo: &str,
    name: &str,
    mut get: impl FnMut(&str) -> Result<String>,
) -> Result<Release> {
    let base = format!("https://github.com/{repo}/releases");
    let page = get(&format!("{base}/latest"))?;
    // Accept only the repository's own asset fragment and a numeric stable tag.
    // Never use a download URL supplied by HTML.
    let marker = format!("src=\"{base}/expanded_assets/");
    let mut tags = page.match_indices(&marker);
    let (start, _) = tags.next().context("Thiếu phiên bản.")?;
    let (tag, _) = page[start + marker.len()..]
        .split_once('"')
        .context("Thiếu phiên bản.")?;
    let numbers = tag.strip_prefix('v').unwrap_or(tag);
    ensure!(
        tags.next().is_none()
            && numbers.split('.').count() == 3
            && numbers.bytes().all(|b| b.is_ascii_digit() || b == b'.'),
        "Phiên bản không hợp lệ."
    );
    version(tag)?;
    let mut assets = vec![];
    if repo != super::REPO || version(tag)? > version(env!("CARGO_PKG_VERSION"))? {
        let listing = get(&format!("{base}/expanded_assets/{tag}"))?;
        let path = format!("/{repo}/releases/download/{tag}/{name}");
        let link = format!("href=\"{path}\"");
        let mut rows = listing.split("</li>").filter(|row| row.contains(&link));
        let row = rows.next().context("Thiếu tệp.")?;
        ensure!(rows.next().is_none(), "Trùng tệp.");
        let digest = digest_for(row, name).context("Thiếu mã xác minh.")?;
        assets.push(Asset {
            name: name.into(),
            browser_download_url: format!("https://github.com{path}"),
            digest: Some(digest.into()),
        });
    }
    Ok(Release {
        tag_name: tag.into(),
        assets,
    })
}

// Bind the hash to the named asset in the same list item, never a neighboring package.
fn digest_for<'a>(row: &'a str, name: &str) -> Option<&'a str> {
    let label = format!("aria-label=\"Copy to clipboard digest for {name}\"");
    let mut tags = row
        .split("<clipboard-copy ")
        .skip(1)
        .filter_map(|s| s.split_once('>').map(|(attrs, _)| attrs))
        .filter(|args| args.contains(&label));
    let attrs = tags.next()?;
    let digest = attrs.split_once(" value=\"")?.1.split_once('"')?.0;
    let hex = digest.strip_prefix("sha256:")?;
    (tags.next().is_none() && hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .then_some(digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_version_and_digest_to_the_right_file() -> Result<()> {
        let hash = format!("sha256:{}", "a".repeat(64));
        let page =
            r#"<include-fragment src="https://github.com/a/b/releases/expanded_assets/v2.3.4">"#;
        let link = r#"<li><a href="/a/b/releases/download/v2.3.4/tool.exe">"#;
        let digest = format!(
            r#"<clipboard-copy aria-label="Copy to clipboard digest for tool.exe" value="{hash}"></clipboard-copy></li>"#
        );
        let load = |page: &str, body: &str| {
            from_page("a/b", "tool.exe", |url| {
                Ok(if url.ends_with("/latest") { page } else { body }.into())
            })
        };
        let r = load(page, &format!("{link}{digest}"))?;
        assert_eq!(r.assets[0].digest.as_ref(), Some(&hash));
        assert_eq!(
            r.assets[0].browser_download_url,
            "https://github.com/a/b/releases/download/v2.3.4/tool.exe"
        );
        for body in [
            format!("{link}</li><li>{digest}"),
            format!("{link}{}", digest.replace("tool.exe", "other.exe")),
            format!("{link}{}", digest.replace(&hash, "sha256:abc")),
            format!("{link}{digest}{link}{digest}"),
        ] {
            assert!(load(page, &body).is_err());
        }
        for tag in ["../x", "v2.3.4-rc", "v2.3.4?x", "2..4"] {
            assert!(load(&page.replace("v2.3.4", tag), &format!("{link}{digest}")).is_err());
        }
        Ok(())
    }
    #[test]
    fn current_version_skips_asset_listing() -> Result<()> {
        let release = from_page(super::super::REPO, crate::portable::EXE, |url| {
            assert!(url.ends_with("/latest"));
            Ok(format!(
                "src=\"https://github.com/{}/releases/expanded_assets/v{}\"",
                super::super::REPO,
                env!("CARGO_PKG_VERSION")
            ))
        })?;
        assert!(release.assets.is_empty());
        Ok(())
    }
    #[test]
    #[ignore = "requires public GitHub release pages"]
    fn live_release_pages() -> Result<()> {
        let job = Transfer {
            stop: &Default::default(),
            note: &|_| {},
        };
        for (repo, name) in [
            (super::super::REPO, crate::portable::EXE),
            ("yt-dlp/yt-dlp", "yt-dlp.exe"),
            ("denoland/deno", "deno-x86_64-pc-windows-msvc.zip"),
        ] {
            let r = from_page(repo, name, |url| Ok(String::from_utf8(job.get(url)?)?))?;
            println!("{repo} {}", r.tag_name);
            if repo != super::super::REPO {
                assert_eq!(r.assets[0].name, name);
            }
        }
        Ok(())
    }
}
