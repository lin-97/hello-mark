"""Exercise preview and stable installation, relaunch and data isolation on disposable CI runners."""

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
BETA_BINARY = "hellomark-preview.exe" if WIN else "hellomark-preview"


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
    return source / "release", digest(target / "release" / BETA_BINARY)


def installed_binary(archive, staging, preview):
    if WIN:
        subprocess.run([archive, "/S"], check=True, timeout=90)
        name = "HelloMark Preview" if preview else "HelloMark"
        return Path(os.environ["LOCALAPPDATA"]) / "Programs" / name / f"{name}.exe"
    if archive.suffix == ".deb":
        subprocess.run(["sudo", "dpkg", "--install", archive], check=True)
        return Path("/usr/bin/hellomark-preview" if preview else "/usr/bin/hellomark")
    staging.mkdir()
    subprocess.run([archive, "--appimage-extract"], cwd=staging, check=True,
                   stdout=subprocess.DEVNULL)
    return staging / "squashfs-root/AppRun"


def check_windows_caption(app):
    """Exercise the installed window's non-client regions without moving the desktop cursor."""
    import ctypes as c
    from ctypes import wintypes as wt

    ui = c.windll.user32
    windows = []

    @c.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def collect(hwnd, _):
        pid = wt.DWORD()
        ui.GetWindowThreadProcessId(wt.HWND(hwnd), c.byref(pid))
        if pid.value == app.pid and ui.IsWindowVisible(wt.HWND(hwnd)):
            windows.append(wt.HWND(hwnd))
        return True

    ui.EnumWindows(collect, 0)
    hwnd, = windows
    scale = ui.GetDpiForWindow(hwnd) / 96
    send = ui.SendMessageW
    send.argtypes = [wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM]
    send.restype = wt.LPARAM

    def hit(inset, expected):
        bounds = wt.RECT()
        ui.GetClientRect(hwnd, c.byref(bounds))
        pt = wt.POINT(bounds.right - round(inset * scale), round(30 * scale))
        send(hwnd, 0x0200, 0, (pt.y << 16) | pt.x)  # WM_MOUSEMOVE updates GPUI's hitboxes
        ui.ClientToScreen(hwnd, c.byref(pt))
        point = ((pt.y & 0xffff) << 16) | (pt.x & 0xffff)
        actual = send(hwnd, 0x0084, 0, point)  # WM_NCHITTEST
        assert actual == expected, f"caption inset {inset}: hit {actual}, expected {expected}"
        return point

    def click(inset, code):
        point = hit(inset, code)
        send(hwnd, 0x00A1, code, point)  # WM_NCLBUTTONDOWN
        send(hwnd, 0x00A2, code, point)  # WM_NCLBUTTONUP
        time.sleep(0.5)

    hit(375, 2)  # HTCAPTION on the document title
    hit(151, 1)  # HTCLIENT on the More button
    click(70, 9)  # HTMAXBUTTON
    assert ui.IsZoomed(hwnd)
    click(70, 9)
    assert not ui.IsZoomed(hwnd)
    click(112, 8)  # HTMINBUTTON
    assert ui.IsIconic(hwnd)
    ui.ShowWindow(hwnd, 9)  # SW_RESTORE
    time.sleep(0.5)
    click(28, 20)  # HTCLOSE
    assert app.wait(timeout=10) == 0
    print("PASS Windows caption, toolbar, maximize/restore, minimize and close", flush=True)


def exercise(work, ext, builds):
    config = Path(os.environ["APPDATA"]) if WIN else Path.home() / ".config"
    histories = {True: [], False: []}
    installed = {}
    for index, (folder, expected) in enumerate(builds):
        archive, = folder.glob(f"HelloMark-*.{ext}")
        preview = "-beta.1-" in archive.name
        app_id = "app.hellomd.desktop.preview" if preview else "app.hellomd.desktop"
        prefs = config / app_id / "preferences.json"
        recent = histories[preview]
        checksum = archive.with_name(archive.name + ".sha256").read_text().split()[0]
        if digest(archive) != checksum:
            sys.exit(f"Incorrect checksum for {archive.name}")
        exe = installed_binary(archive, work / f"image-{index}", preview)
        installed[preview] = (exe, prefs)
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
                if (paths[:len(recent)] != recent or set(paths).intersection(histories[not preview])
                        or note.read_bytes() != content):
                    sys.exit(f"Open or history mismatch after {archive.name}")
                if WIN and not preview and len(recent) == 1:
                    check_windows_caption(app)
            finally:
                if app.poll() is None:
                    app.terminate()
        print(f"PASS {archive.name} installed, launched, reopened {len(recent)} records", flush=True)
    for preview, (exe, prefs) in installed.items():
        if WIN:
            # NSIS requires the final _?= argument without quotes, even for paths with spaces.
            uninstall = exe.with_name("Uninstall.exe")
            subprocess.run(f'"{uninstall}" /S _?={exe.parent}', check=True, timeout=90)
        elif ext == "deb":
            subprocess.run(["sudo", "dpkg", "--remove", "hellomark-preview" if preview else "hellomark"], check=True)
        if ext != "AppImage" and (exe.exists() or not prefs.is_file()):
            sys.exit("Uninstall left executable or deleted preferences")


if __name__ == "__main__":
    if os.getenv("RUNNER_ENVIRONMENT") != "github-hosted":
        sys.exit("Installer checks need a disposable GitHub-hosted runner")
    target = ROOT / "target"
    current = ROOT / "release", digest(target / "release" / ("hellomark.exe" if WIN else "hellomark"))
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp).resolve()
        beta = build_beta(work, target)
        for ext in (["exe"] if WIN else ["deb", "AppImage"]):
            exercise(work, ext, [beta, current, beta, current])
