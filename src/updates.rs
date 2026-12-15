use crate::Editor;
use gpui::{AppContext, Context, PromptLevel, Window};
use semver::Version;
use serde::Deserialize;
use std::{env::consts, time::Duration};

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const PAGE: &str = "https://github.com/lin-97/hello-mark/releases";
const RELEASES: &str = "https://api.github.com/repos/lin-97/hello-mark/releases";

#[derive(Default)]
pub struct Updates {
    pub checking: bool,
    pub available: Option<Version>,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    state: String,
    size: u64,
}

fn package(version: &Version, os: &str, arch: &str) -> String {
    let arch = match arch {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        other => other,
    };
    let ext = if os == "linux" { "tar.gz" } else { "zip" };
    format!("HelloMark-{version}-{os}-{arch}.{ext}")
}

fn latest(releases: Vec<Release>, os: &str, arch: &str) -> Option<Version> {
    let current = Version::parse(CURRENT).unwrap();
    releases
        .into_iter()
        .filter_map(|release| {
            let version = Version::parse(release.tag_name.strip_prefix('v')?).ok()?;
            if release.draft
                || version.major != current.major
                || !version.cmp_precedence(&current).is_gt()
            {
                return None;
            }
            let file = package(&version, os, arch);
            let uploaded = |name: &str| {
                release
                    .assets
                    .iter()
                    .any(|a| a.state == "uploaded" && a.size > 0 && a.name == name)
            };
            (uploaded(&file) && uploaded(&format!("{file}.sha256"))).then_some(version)
        })
        .max()
}

// Only query public metadata. Never execute downloads or follow URLs from a response.
fn check() -> gpui::Result<Option<Version>> {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    let agent = ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_global(Some(Duration::from_secs(10)))
        .user_agent(concat!("HelloMark-Preview/", env!("CARGO_PKG_VERSION")))
        .build()
        .new_agent();
    let mut response = agent
        .get(RELEASES)
        .header("Accept", "application/vnd.github+json")
        .call()?;
    let data = response.body_mut().read_to_vec()?;
    from_metadata(&data)
}

fn from_metadata(data: &[u8]) -> gpui::Result<Option<Version>> {
    Ok(latest(
        serde_json::from_slice(data)?,
        consts::OS,
        consts::ARCH,
    ))
}

impl Editor {
    pub fn view_update(&mut self, cx: &mut Context<Self>) {
        self.popup = None;
        if let Some(version) = &self.updates.available {
            cx.open_url(&format!("{PAGE}/tag/v{version}"));
        }
        cx.notify();
    }

    pub fn check_updates(&mut self, manual: bool, w: &Window, cx: &mut Context<Self>) {
        if self.updates.checking {
            return;
        }
        self.updates.checking = true;
        cx.notify();
        let task = cx.background_spawn(async { check() });
        cx.spawn_in(w, async move |view, cx| {
            let result = task.await;
            let _ = view.update_in(cx, |editor, w, cx| {
                editor.updates.checking = false;
                let (title, url) = match result {
                    Ok(version) => {
                        editor.updates.available = version;
                        if let Some(v) = &editor.updates.available {
                            (
                                format!("发现 HelloMark {v}"),
                                Some(format!("{PAGE}/tag/v{v}")),
                            )
                        } else {
                            (format!("HelloMark {CURRENT} 暂无可用更新"), None)
                        }
                    }
                    Err(err) => {
                        eprintln!("Cannot check GitHub releases: {err}");
                        let message = match err.downcast_ref::<ureq::Error>() {
                            Some(ureq::Error::StatusCode(403 | 429)) => "GitHub 暂时限制了更新检查",
                            _ => "无法检查更新，请稍后再试",
                        };
                        (message.into(), Some(PAGE.to_owned()))
                    }
                };
                cx.notify();
                if manual {
                    let detail = Some("预览版只检查适用于当前平台的 2.x 版本。");
                    if let Some(url) = url {
                        let answer = w.prompt(
                            PromptLevel::Info,
                            &title,
                            detail,
                            &["查看发布页", "取消"],
                            cx,
                        );
                        cx.spawn_in(w, async move |view, cx| {
                            if matches!(answer.await, Ok(0)) {
                                let _ = view.update(cx, |_, cx| cx.open_url(&url));
                            }
                        })
                        .detach();
                    } else {
                        drop(w.prompt(PromptLevel::Info, &title, detail, &["好"], cx));
                    }
                }
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, os: &str, arch: &str) -> Release {
        let file = package(&Version::parse(tag).unwrap(), os, arch);
        Release {
            tag_name: format!("v{tag}"),
            draft: false,
            assets: [format!("{file}.sha256"), file]
                .map(|name| Asset {
                    name,
                    state: "uploaded".into(),
                    size: 1,
                })
                .into(),
        }
    }

    #[test]
    fn platform_packages_match_packaging_script() {
        let v = Version::parse("2.0.0-alpha.10").unwrap();
        assert_eq!(
            package(&v, "macos", "aarch64"),
            "HelloMark-2.0.0-alpha.10-macos-arm64.zip"
        );
        assert_eq!(
            package(&v, "windows", "x86_64"),
            "HelloMark-2.0.0-alpha.10-windows-x64.zip"
        );
        assert_eq!(
            package(&v, "linux", "x86_64"),
            "HelloMark-2.0.0-alpha.10-linux-x64.tar.gz"
        );
    }

    #[test]
    fn only_published_complete_packages_on_the_current_channel() {
        let make = |v| release(v, "macos", "aarch64");
        let mut draft = make("2.1.0");
        draft.draft = true;
        let mut partial = make("2.2.0");
        partial.assets.remove(0);
        let mut uploading = make("2.3.0");
        uploading.assets[1].state = "open".into();
        let list = vec![
            draft,
            partial,
            uploading,
            make("1.6.1"),
            make("3.0.0"),
            make(CURRENT),
            release("2.1.0", "macos", "x86_64"),
        ];
        assert_eq!(latest(list, "macos", "aarch64"), None);
        let list = vec![
            make("2.10.0-alpha.9"),
            make("2.10.0-alpha.10"),
            make("2.10.0-alpha.8"),
        ];
        assert_eq!(
            latest(list, "macos", "aarch64").unwrap().to_string(),
            "2.10.0-alpha.10"
        );
    }

    #[test]
    #[ignore = "requires GitHub access or HELLOMARK_RELEASES_FIXTURE"]
    fn github_preview_channel() {
        let update = match std::env::var_os("HELLOMARK_RELEASES_FIXTURE") {
            Some(file) => from_metadata(&std::fs::read(file).unwrap()),
            None => check(),
        };
        println!("GitHub 2.x update for {CURRENT}: {:?}", update.unwrap());
    }
}
