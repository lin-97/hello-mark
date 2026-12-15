"""Exercise beta.1 → candidate → rollback → candidate on disposable CI runners."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import zipfile

ROOT = Path(__file__).resolve().parents[1]
BETA = "9cdbe5641a6da94fd372401e3e5890b4d54472d4"
WIN = sys.platform == "win32"
BINARY = "hellomark-preview.exe" if WIN else "hellomark-preview"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def build_beta(work, target):
    archive = work / "beta.zip"
    subprocess.run(["git", "archive", "--format=zip", "-o", archive, BETA], cwd=ROOT, check=True)
    source = work / "beta"
    with zipfile.ZipFile(archive) as package:
        package.extractall(source)
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), GITHUB_REF_TYPE="branch")
    subprocess.run([sys.executable, "scripts/package.py"], cwd=source, env=env, check=True)
    return source / "release", digest(target / "release" / BINARY)


def installed_binary(archive, staging):
    if WIN:
        subprocess.run([archive, "/S"], check=True, timeout=90)
        return Path(os.environ["LOCALAPPDATA"]) / "Programs/HelloMark Preview/HelloMark Preview.exe"
    if archive.suffix == ".deb":
        subprocess.run(["sudo", "dpkg", "--install", archive], check=True)
        return Path("/usr/bin/hellomark-preview")
    staging.mkdir()
    subprocess.run([archive, "--appimage-extract"], cwd=staging, check=True,
                   stdout=subprocess.DEVNULL)
    return staging / "squashfs-root/AppRun"


def exercise(work, ext, builds):
    config = Path(os.environ["APPDATA"]) if WIN else Path.home() / ".config"
    prefs = config / "app.hellomd.desktop.preview/preferences.json"
    recent = []
    for index, (folder, expected) in enumerate(builds):
        archive, = folder.glob(f"HelloMark-*.{ext}")
        checksum = archive.with_name(archive.name + ".sha256").read_text().split()[0]
        if digest(archive) != checksum:
            sys.exit(f"Incorrect checksum for {archive.name}")
        exe = installed_binary(archive, work / f"image-{index}")
        if digest(exe) != expected:
            sys.exit(f"Incorrect executable installed from {archive.name}")
        note = work / f"文档 {ext} {index}.md"
        content = "\ufeff# 写作\r\nHello **世界** 🌏\n".encode()
        note.write_bytes(content)
        recent.insert(0, note)
        with subprocess.Popen([exe, note]) as app:
            try:
                time.sleep(6)
                if app.poll() is not None:
                    sys.exit(f"Editor exited at startup with {app.returncode}")
                data = json.loads(prefs.read_bytes())
                paths = [Path(p) for p in data["recent"]]
                if paths[:len(recent)] != recent or note.read_bytes() != content:
                    sys.exit(f"Open or history mismatch after {archive.name}")
            finally:
                if app.poll() is None:
                    app.terminate()
        print(f"PASS {archive.name} installed, launched, reopened {len(recent)} records", flush=True)
    if WIN:
        # NSIS requires the final _?= argument without quotes, even for paths with spaces.
        uninstall = exe.with_name("Uninstall.exe")
        subprocess.run(f'"{uninstall}" /S _?={exe.parent}', check=True, timeout=90)
    elif ext == "deb":
        subprocess.run(["sudo", "dpkg", "--remove", "hellomark-preview"], check=True)
    if ext != "AppImage" and (exe.exists() or not prefs.is_file()):
        sys.exit("Uninstall left executable or deleted preferences")


if __name__ == "__main__":
    if os.getenv("RUNNER_ENVIRONMENT") != "github-hosted":
        sys.exit("Installer checks need a disposable GitHub-hosted runner")
    target = ROOT / "target"
    current = ROOT / "release", digest(target / "release" / BINARY)
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp).resolve()
        beta = build_beta(work, target)
        for ext in (["exe"] if WIN else ["deb", "AppImage"]):
            exercise(work, ext, [beta, current, beta, current])
