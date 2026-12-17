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
};

const CURRENT: &str = env!("CARGO_PKG_VERSION");
pub const PAGE: &str = "https://github.com/lin-97/hello-mark/releases";

const MANIFEST: &str = "hellomark.json";
const PUBLIC_KEY: &str = include_str!("../assets/updates.pub");

#[derive(Default)]
pub enum Updates {
    #[default]
    Idle,
    Checking,
    Current,
    Available(Update),
    Downloading(Version),
    Failed(&'static str),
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
pub struct Update {
    pub version: Version,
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

impl Manifest {
    fn update_for(
        &self,
        current: &str,
        os: &str,
        arch: &str,
        ext: &str,
    ) -> gpui::Result<Option<Update>> {
        let current = Version::parse(current)?;
        let version = Version::parse(&self.version)?;
        if !version.pre.is_empty()
            || version.major != current.major
            || !version.cmp_precedence(&current).is_gt()
        {
            return Ok(None);
        }
        let name = package(&version, os, arch, ext);
        let package = self
            .packages
            .get(&name)
            .filter(|p| p.size > 0)
            .ok_or_else(|| io::Error::other("Missing platform package"))?;
        Ok(Some(Update {
            version,
            name,
            package: package.clone(),
        }))
    }
}

// Construct the installer URL from the signed version and local platform.
fn asset(version: &Version, name: &str) -> String {
    format!("{PAGE}/download/v{version}/{name}")
}

fn signed_manifest(key: &str, data: &[u8], signature: &[u8]) -> gpui::Result<Manifest> {
    let sig = BASE64_STANDARD.decode(std::str::from_utf8(signature)?.trim())?;
    let sig = Signature::decode(std::str::from_utf8(&sig)?)?;
    PublicKey::from_base64(key.trim())?.verify(data, &sig, false)?;
    let manifest: Manifest = serde_json::from_slice(data)?;
    if manifest.channel != "hellomark" {
        return Err(io::Error::other("Wrong release channel").into());
    }
    Ok(manifest)
}

fn fetch_manifest() -> gpui::Result<Manifest> {
    // The public release assets do not use the shared, anonymous REST API quota.
    let client = crate::http_agent(30);
    let fetch = |name: &str| {
        client
            .get(format!("{PAGE}/latest/download/{name}"))
            .call()?
            .body_mut()
            .with_config()
            .limit(64 * 1024)
            .read_to_vec()
    };
    let data = fetch(MANIFEST)?;
    let signature = fetch(&format!("{MANIFEST}.sig"))?;
    signed_manifest(PUBLIC_KEY, &data, &signature)
}

fn check() -> gpui::Result<Option<Update>> {
    let ext = extension(
        consts::OS,
        cfg!(target_os = "linux") && std::env::current_exe()?.starts_with("/usr/bin"),
    );
    fetch_manifest()?.update_for(CURRENT, consts::OS, consts::ARCH, ext)
}

impl Update {
    fn download(&self) -> gpui::Result<PathBuf> {
        let dir = dirs::download_dir().ok_or_else(|| io::Error::other("No downloads directory"))?;
        fs::create_dir_all(&dir)?;
        let mut response = crate::http_agent(300)
            .get(asset(&self.version, &self.name))
            .call()?;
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
        match self {
            Self::Available(update) => Some(&update.version),
            Self::Downloading(version) => Some(version),
            _ => None,
        }
    }
}

impl Editor {
    pub fn view_update(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Updates::Available(update) = &self.updates else {
            return;
        };
        let update = update.clone();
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
                    if matches!(editor.updates, Updates::Downloading(_)) {
                        return None;
                    }
                    editor.updates = Updates::Downloading(update.version.clone());
                    cx.notify();
                    Some(cx.background_spawn(async move {
                        let result = update.download();
                        (update, result)
                    }))
                }) else {
                    return;
                };
                let (update, result) = task.await;
                let _ = view.update_in(cx, |editor, w, cx| {
                    editor.updates = Updates::Available(update);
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

    pub fn check_updates(&mut self, w: &Window, cx: &mut Context<Self>) {
        if matches!(self.updates, Updates::Checking | Updates::Downloading(_)) {
            return;
        }
        self.updates = Updates::Checking;
        cx.notify();
        let task = cx.background_spawn(async { check() });
        cx.spawn_in(w, async move |view, cx| {
            let result = task.await;
            let _ = view.update(cx, |editor, cx| {
                editor.updates = match result {
                    Ok(Some(update)) => Updates::Available(update),
                    Ok(None) => Updates::Current,
                    Err(err) => {
                        eprintln!("Cannot check GitHub releases: {err}");
                        Updates::Failed(match err.downcast_ref::<ureq::Error>() {
                            Some(ureq::Error::StatusCode(403 | 429)) => "GitHub 暂时限制了访问",
                            Some(ureq::Error::Timeout(_)) => "连接 GitHub 超时",
                            Some(_) => "无法从 GitHub 获取更新信息",
                            None => "更新信息验证失败",
                        })
                    }
                };
                cx.notify();
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn only_newer_stable_versions_in_the_same_major_are_offered() {
        let mut manifest = Manifest {
            channel: "hellomark".into(),
            version: String::new(),
            packages: HashMap::new(),
        };
        for v in [
            "2.0.1",
            "2.0.2",
            "2.0.2+build",
            "2.1.0-rc.1",
            "1.6.1",
            "3.0.0",
        ] {
            manifest.version = v.to_owned();
            assert!(
                manifest
                    .update_for("2.0.2", "macos", "aarch64", "dmg")
                    .unwrap()
                    .is_none()
            );
        }
        manifest.version = "2.10.0".into();
        let name = "HelloMark-2.10.0-linux-x64.deb";
        let select = |m: &Manifest| m.update_for("2.9.0", "linux", "x86_64", "deb");
        assert!(select(&manifest).is_err());
        manifest.packages.insert(
            name.into(),
            Package {
                size: 0,
                sha256: String::new(),
            },
        );
        assert!(select(&manifest).is_err());
        manifest.packages.get_mut(name).unwrap().size = 1;
        assert_eq!(select(&manifest).unwrap().unwrap().name, name);
    }

    // Signed by an ephemeral, test-only key using the release CLI.
    #[test]
    fn signed_manifest_binds_version_platform_and_download() {
        let key = "RWSp//Fs810rv7w2FHgEBb369t7P1JYKn6auB5x2NJn8F1MR4tjEl9TX";
        let data=br#"{"channel":"hellomark","version":"2.1.0","packages":{"HelloMark-2.1.0-macos-arm64.dmg":{"size":5,"sha256":"2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"}}}"#;
        let sig=b"dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVTcC8vRnM4MTBydnlhVlA1YWNkSDRYSHBtQ0tXQzdhVTNLaFRSR3grK3VOdUkraHhyaXVPU05iRHN2dElic0wxYlRWaW5RaUVnT2I2NkVOcW1OczA0MXgxdE53YWc3ZGdrPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk3MzY1NTI1CWZpbGU6aGVsbG9tYXJrLmpzb24JdmVyc2lvbjoyLjEuMApJd2hQQmdGNG1saU5kUVdjUS9OR3dNMHpKZU9XQXhxbjJSdHlQb3dRZWZUMHdPUGo4UnJXWnNLTEh3dFFHenZ6NmtkOE1uMUtBVkNGRU5kaW5DbGFEQT09Cg==";
        let manifest = signed_manifest(key, data, sig).unwrap();
        let update = manifest
            .update_for("2.0.2", "macos", "aarch64", "dmg")
            .unwrap()
            .unwrap();
        assert_eq!(update.version.to_string(), "2.1.0");
        assert_eq!(
            asset(&update.version, &update.name),
            format!("{PAGE}/download/v2.1.0/HelloMark-2.1.0-macos-arm64.dmg")
        );
        assert!(
            manifest
                .update_for("2.0.2", "macos", "x86_64", "dmg")
                .is_err()
        );
        assert!(signed_manifest(PUBLIC_KEY, data, sig).is_err());
        let mut bad = *data;
        bad[4] ^= 1;
        assert!(signed_manifest(key, &bad, sig).is_err());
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
    #[ignore = "requires GitHub access"]
    fn github_release_channel() {
        let manifest = fetch_manifest().unwrap();
        println!("Verified signed HelloMark {} manifest", manifest.version);
        for current in ["2.0.2", "2.0.3", CURRENT] {
            let update = manifest
                .update_for(
                    current,
                    consts::OS,
                    consts::ARCH,
                    extension(consts::OS, false),
                )
                .unwrap();
            println!(
                "GitHub 2.x update for {current}: {:?}",
                update.as_ref().map(|u| &u.version)
            );
        }
    }
}
