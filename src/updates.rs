use crate::Editor;
use base64::prelude::*;
use gpui::{AppContext, Context, PromptButton, PromptLevel, Window};
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    env::consts,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const PAGE: &str = "https://github.com/lin-97/hello-mark/releases";
const RELEASES: &str = "https://api.github.com/repos/lin-97/hello-mark/releases";

const MANIFEST: &str = "hellomark.json";
const PUBLIC_KEY: &str = include_str!("../assets/updates.pub");

#[derive(Default)]
pub struct Updates {
    pub checking: bool,
    pub downloading: bool,
    available: Option<Update>,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    state: String,
    size: u64,
}

#[derive(Deserialize)]
struct Manifest {
    channel: String,
    version: String,
    packages: HashMap<String, Package>,
}

#[derive(Clone, Debug, Deserialize)]
struct Package {
    size: u64,
    sha256: String,
}

#[derive(Clone, Debug)]
struct Update {
    version: Version,
    name: String,
    package: Package,
}

fn extension(os: &str, installed_deb: bool) -> &'static str {
    match os {
        "macos" => "dmg",
        "windows" => "exe",
        "linux" if installed_deb => "deb",
        _ => "AppImage",
    }
}

fn package(version: &Version, os: &str, arch: &str, ext: &str) -> String {
    let arch = match arch {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        other => other,
    };
    format!("HelloMark-{version}-{os}-{arch}.{ext}")
}

fn latest(releases: Vec<Release>, os: &str, arch: &str, ext: &str) -> Option<Version> {
    let current = Version::parse(CURRENT).unwrap();
    releases
        .into_iter()
        .filter_map(|release| {
            let version = Version::parse(release.tag_name.strip_prefix('v')?).ok()?;
            if release.draft
                || release.prerelease
                || !version.pre.is_empty()
                || version.major != current.major
                || !version.cmp_precedence(&current).is_gt()
            {
                return None;
            }
            let file = package(&version, os, arch, ext);
            let uploaded = |name: &str| {
                release
                    .assets
                    .iter()
                    .any(|a| a.state == "uploaded" && a.size > 0 && a.name == name)
            };
            (uploaded(&file) && uploaded(MANIFEST) && uploaded(&format!("{MANIFEST}.sig")))
                .then_some(version)
        })
        .max()
}

fn agent(seconds: u64) -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_global(Some(Duration::from_secs(seconds)))
        .user_agent(concat!("HelloMark/", env!("CARGO_PKG_VERSION")))
        .build()
        .new_agent()
}

// Construct every URL from the repository, parsed tag and local platform.
fn asset(version: &Version, name: &str) -> String {
    format!("{PAGE}/download/v{version}/{name}")
}

fn signed_package(
    key: &str,
    data: &[u8],
    signature: &[u8],
    version: Version,
    name: String,
) -> gpui::Result<Update> {
    let sig = BASE64_STANDARD.decode(std::str::from_utf8(signature)?.trim())?;
    let sig = Signature::decode(std::str::from_utf8(&sig)?)?;
    PublicKey::from_base64(key.trim())?.verify(data, &sig, false)?;
    let mut manifest: Manifest = serde_json::from_slice(data)?;
    if manifest.channel != "hellomark" || manifest.version != version.to_string() {
        return Err(io::Error::other("Wrong release channel or version").into());
    }
    let package = manifest
        .packages
        .remove(&name)
        .filter(|p| p.size > 0)
        .ok_or_else(|| io::Error::other("Missing platform package"))?;
    Ok(Update {
        version,
        name,
        package,
    })
}

fn check() -> gpui::Result<Option<Update>> {
    let client = agent(12);
    let mut response = client
        .get(RELEASES)
        .header("Accept", "application/vnd.github+json")
        .call()?;
    let data = response.body_mut().read_to_vec()?;
    let ext = extension(
        consts::OS,
        cfg!(target_os = "linux") && std::env::current_exe()?.starts_with("/usr/bin"),
    );
    let Some(version) = latest(
        serde_json::from_slice(&data)?,
        consts::OS,
        consts::ARCH,
        ext,
    ) else {
        return Ok(None);
    };
    let fetch = |name: &str| {
        client
            .get(asset(&version, name))
            .call()?
            .body_mut()
            .with_config()
            .limit(64 * 1024)
            .read_to_vec()
    };
    let data = fetch(MANIFEST)?;
    let sig = fetch(&format!("{MANIFEST}.sig"))?;
    let name = package(&version, consts::OS, consts::ARCH, ext);
    Ok(Some(signed_package(
        PUBLIC_KEY, &data, &sig, version, name,
    )?))
}

impl Update {
    fn download(&self) -> gpui::Result<PathBuf> {
        let dir = dirs::download_dir().ok_or_else(|| io::Error::other("No downloads directory"))?;
        fs::create_dir_all(&dir)?;
        let mut response = agent(300).get(asset(&self.version, &self.name)).call()?;
        Ok(self.save(&dir, response.body_mut().as_reader())?)
    }

    fn save(&self, dir: &Path, mut input: impl Read) -> io::Result<PathBuf> {
        let folder = tempfile::Builder::new()
            .prefix("HelloMark-")
            .tempdir_in(dir)?;
        let mut file = tempfile::NamedTempFile::new_in(folder.path())?;
        let mut hash = Sha256::new();
        let mut size = 0u64;
        let mut buf = [0; 65536];
        loop {
            let n = input.read(&mut buf)?;
            if n == 0 {
                break;
            }
            size += n as u64;
            if size > self.package.size {
                return Err(io::Error::other("Oversized download"));
            }
            hash.update(&buf[..n]);
            file.write_all(&buf[..n])?;
        }
        use std::fmt::Write as _;
        let mut digest = String::with_capacity(64);
        for byte in hash.finalize() {
            write!(digest, "{byte:02x}").unwrap();
        }
        if size != self.package.size || digest != self.package.sha256 {
            return Err(io::Error::other("Incomplete or corrupt package"));
        }
        #[cfg(target_os = "linux")]
        if self.name.ends_with(".AppImage") {
            use std::os::unix::fs::PermissionsExt;
            file.as_file()
                .set_permissions(fs::Permissions::from_mode(0o755))?;
        }
        file.persist(folder.path().join(&self.name))?;
        Ok(folder.keep().join(&self.name))
    }
}

impl Updates {
    pub fn version(&self) -> Option<&Version> {
        self.available.as_ref().map(|update| &update.version)
    }
}

impl Editor {
    pub fn view_update(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.popup = None;
        if self.updates.checking || self.updates.downloading {
            return;
        }
        let Some(update) = self.updates.available.clone() else {
            return;
        };
        let answer = w.prompt(
            PromptLevel::Info,
            &format!("发现 HelloMark {}", update.version),
            Some(&format!(
                "安装包约 {:.1} MB。下载和校验时可继续编辑。",
                update.package.size as f64 / 1_000_000.
            )),
            &[
                PromptButton::new("下载更新"),
                PromptButton::new("查看发布页"),
                PromptButton::cancel("取消"),
            ],
            cx,
        );
        cx.spawn_in(w, async move |view, cx| match answer.await {
            Ok(0) => {
                let Ok(Some(task)) = view.update_in(cx, |editor, _, cx| {
                    if editor.updates.downloading {
                        return None;
                    }
                    editor.updates.downloading = true;
                    cx.notify();
                    Some(cx.background_spawn(async move { update.download() }))
                }) else {
                    return;
                };
                let result = task.await;
                let _ = view.update_in(cx, |editor, w, cx| {
                    editor.updates.downloading = false;
                    cx.notify();
                    match result {
                        Ok(path) => editor.offer_install(path, w, cx),
                        Err(err) => {
                            eprintln!("Cannot download update: {err}");
                            drop(w.prompt(
                                PromptLevel::Warning,
                                "更新下载或校验失败",
                                Some("未安装更新。请检查网络和下载目录后重试。"),
                                &["好"],
                                cx,
                            ));
                        }
                    }
                });
            }
            Ok(1) => {
                let _ = view.update(cx, |_, cx| {
                    cx.open_url(&format!("{PAGE}/tag/v{}", update.version))
                });
            }
            _ => {}
        })
        .detach();
    }

    fn offer_install(&self, path: PathBuf, w: &mut Window, cx: &mut Context<Self>) {
        let portable = path.extension().is_some_and(|ext| ext == "AppImage");
        let ready = !self.docs.iter().any(|d| d.dirty() || d.saving);
        let detail = if portable {
            "退出 HelloMark 后，使用下载的新 AppImage 替换旧文件。"
        } else if !ready {
            "当前有文档尚未保存完成。请先保存并退出 HelloMark，再打开安装包。"
        } else {
            "打开系统安装包后将退出 HelloMark。请按系统提示完成安装。"
        };
        let mut buttons = vec![PromptButton::new("显示文件"), PromptButton::cancel("稍后")];
        let can_install = ready && !portable;
        if can_install {
            buttons.insert(0, PromptButton::new("退出并打开安装包"));
        }
        let answer = w.prompt(
            PromptLevel::Info,
            "更新已下载并通过校验",
            Some(&format!("{detail}\n{}", path.display())),
            &buttons,
            cx,
        );
        cx.spawn_in(w, async move |view, cx| {
            let Ok(choice) = answer.await else {
                return;
            };
            let _ = view.update_in(cx, |editor, w, cx| match (can_install, choice) {
                (true, 1) | (false, 0) => cx.reveal_path(&path),
                (true, 0) => {
                    if editor.docs.iter().any(|d| d.dirty() || d.saving) {
                        cx.reveal_path(&path);
                    } else if let Err(err) = open::that_detached(&path) {
                        eprintln!("Cannot open installer: {err}");
                        cx.reveal_path(&path);
                    } else {
                        editor.close(true, w, cx);
                    }
                }
                _ => {}
            });
        })
        .detach();
    }

    pub fn check_updates(&mut self, manual: bool, w: &Window, cx: &mut Context<Self>) {
        if self.updates.checking || self.updates.downloading {
            return;
        }
        self.updates.checking = true;
        cx.notify();
        let task = cx.background_spawn(async { check() });
        cx.spawn_in(w, async move |view, cx| {
            let result = task.await;
            let _ = view.update_in(cx, |editor, w, cx| {
                editor.updates.checking = false;
                cx.notify();
                match result {
                    Ok(update) => {
                        editor.updates.available = update;
                        if manual {
                            if editor.updates.available.is_some() {
                                editor.view_update(w, cx);
                            } else {
                                drop(w.prompt(
                                    PromptLevel::Info,
                                    &format!("HelloMark {CURRENT} 暂无可用更新"),
                                    Some("仅检查适用于当前平台的 2.x 正式版。"),
                                    &["好"],
                                    cx,
                                ));
                            }
                        }
                    }
                    Err(err) => {
                        eprintln!("Cannot check GitHub releases: {err}");
                        if !manual {
                            return;
                        }
                        let message = match err.downcast_ref::<ureq::Error>() {
                            Some(ureq::Error::StatusCode(403 | 429)) => "GitHub 暂时限制了更新检查",
                            _ => "无法获取或验证更新信息",
                        };
                        let answer = w.prompt(
                            PromptLevel::Warning,
                            message,
                            None,
                            &["查看发布页", "取消"],
                            cx,
                        );
                        cx.spawn_in(w, async move |view, cx| {
                            if matches!(answer.await, Ok(0)) {
                                let _ = view.update(cx, |_, cx| cx.open_url(PAGE));
                            }
                        })
                        .detach();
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
        let file = package(
            &Version::parse(tag).unwrap(),
            os,
            arch,
            extension(os, false),
        );
        Release {
            tag_name: format!("v{tag}"),
            draft: false,
            prerelease: false,
            assets: [MANIFEST.to_owned(), format!("{MANIFEST}.sig"), file]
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
        assert_eq!(extension("linux", true), "deb");
        let v = Version::parse("2.0.0-alpha.10").unwrap();
        assert_eq!(
            package(&v, "macos", "aarch64", extension("macos", false)),
            "HelloMark-2.0.0-alpha.10-macos-arm64.dmg"
        );
        assert_eq!(
            package(&v, "windows", "x86_64", extension("windows", false)),
            "HelloMark-2.0.0-alpha.10-windows-x64.exe"
        );
        assert_eq!(
            package(&v, "linux", "x86_64", extension("linux", false)),
            "HelloMark-2.0.0-alpha.10-linux-x64.AppImage"
        );
    }

    #[test]
    fn only_published_complete_packages_on_the_current_channel() {
        let make = |v| release(v, "macos", "aarch64");
        let mut draft = make("2.1.0");
        draft.draft = true;
        let mut prerelease = make("2.3.1");
        prerelease.prerelease = true;
        let mut partial = make("2.2.0");
        partial.assets.remove(0);
        let mut uploading = make("2.3.0");
        uploading.assets[1].state = "open".into();
        let list = vec![
            draft,
            prerelease,
            make("2.10.0-rc.1"),
            partial,
            uploading,
            make("1.6.1"),
            make("3.0.0"),
            make(CURRENT),
            release("2.1.0", "macos", "x86_64"),
        ];
        assert_eq!(latest(list, "macos", "aarch64", "dmg"), None);
        let list = vec![make("2.9.0"), make("2.10.0"), make("2.8.0")];
        assert_eq!(
            latest(list, "macos", "aarch64", "dmg").unwrap().to_string(),
            "2.10.0"
        );
    }

    // Signed by an ephemeral, test-only key using the release CLI.
    #[test]
    fn signed_manifest_binds_version_platform_and_download() {
        let key = "RWSp//Fs810rv7w2FHgEBb369t7P1JYKn6auB5x2NJn8F1MR4tjEl9TX";
        let data=br#"{"channel":"hellomark","version":"2.1.0","packages":{"HelloMark-2.1.0-macos-arm64.dmg":{"size":5,"sha256":"2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"}}}"#;
        let sig=b"dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVTcC8vRnM4MTBydnlhVlA1YWNkSDRYSHBtQ0tXQzdhVTNLaFRSR3grK3VOdUkraHhyaXVPU05iRHN2dElic0wxYlRWaW5RaUVnT2I2NkVOcW1OczA0MXgxdE53YWc3ZGdrPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk3MzY1NTI1CWZpbGU6aGVsbG9tYXJrLmpzb24JdmVyc2lvbjoyLjEuMApJd2hQQmdGNG1saU5kUVdjUS9OR3dNMHpKZU9XQXhxbjJSdHlQb3dRZWZUMHdPUGo4UnJXWnNLTEh3dFFHenZ6NmtkOE1uMUtBVkNGRU5kaW5DbGFEQT09Cg==";
        let version = Version::parse("2.1.0").unwrap();
        let name = package(&version, "macos", "aarch64", "dmg");
        let verify = |k, d: &[u8], v, n| signed_package(k, d, sig, v, n);
        let update = verify(key, data, version.clone(), name.clone()).unwrap();
        assert!(verify(PUBLIC_KEY, data, version.clone(), name.clone()).is_err());
        assert!(verify(key, data, Version::parse("2.1.1").unwrap(), name.clone()).is_err());
        assert!(verify(key, data, version.clone(), "other.exe".into()).is_err());
        let mut bad = *data;
        bad[4] ^= 1;
        assert!(verify(key, &bad, version, name).is_err());
        let tmp = tempfile::tempdir().unwrap();
        for content in ["hell", "hellO", "hello!"] {
            assert!(update.save(tmp.path(), content.as_bytes()).is_err());
            assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 0);
        }
        let saved = update.save(tmp.path(), b"hello".as_slice()).unwrap();
        assert_eq!(fs::read(saved).unwrap(), b"hello");
    }

    // Exercise the same streaming verifier that receives the HTTP body.
    #[test]
    #[ignore = "requires installers from scripts/package.py"]
    fn packaged_download_integrity() {
        let version = Version::parse(CURRENT).unwrap();
        let release = Path::new("release");
        let mut formats = vec![extension(consts::OS, false)];
        if cfg!(target_os = "linux") {
            formats.push("deb");
        }
        for ext in formats {
            let name = package(&version, consts::OS, consts::ARCH, ext);
            let data = fs::read(release.join(&name)).unwrap();
            let checksum = fs::read_to_string(release.join(format!("{name}.sha256"))).unwrap();
            let update = Update {
                version: version.clone(),
                name,
                package: Package {
                    size: data.len() as u64,
                    sha256: checksum.split_whitespace().next().unwrap().to_owned(),
                },
            };
            let dir = tempfile::tempdir().unwrap();
            let mut corrupt = data;
            assert!(
                update
                    .save(dir.path(), &corrupt[..corrupt.len() - 1])
                    .is_err()
            );
            corrupt[0] ^= 1;
            assert!(update.save(dir.path(), corrupt.as_slice()).is_err());
            assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
            corrupt[0] ^= 1;
            let file = update.save(dir.path(), corrupt.as_slice()).unwrap();
            assert_eq!(fs::read(file).unwrap(), corrupt);
            println!(
                "PASS {} verified, truncated and modified copies rejected",
                update.name
            );
        }
    }

    #[test]
    #[ignore = "requires GitHub access or HELLOMARK_RELEASES_FIXTURE"]
    fn github_release_channel() {
        let update = match std::env::var_os("HELLOMARK_RELEASES_FIXTURE") {
            Some(file) => {
                let releases = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
                println!(
                    "GitHub metadata for {CURRENT}: {:?}",
                    latest(
                        releases,
                        consts::OS,
                        consts::ARCH,
                        extension(consts::OS, false)
                    )
                );
                return;
            }
            None => check(),
        };
        println!("GitHub 2.x update for {CURRENT}: {:?}", update.unwrap());
    }
}
