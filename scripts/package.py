"""Build a native HelloMark preview with the current host's Rust toolchain."""

import hashlib
import json
import os
import platform
import plistlib
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "release"
APP = "HelloMark Preview"
LICENSES = ("LICENSE", "LICENSE-LUCIDE")


def run(*args):
    subprocess.run(args, cwd=ROOT, check=True)


def checksum(archive):
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    archive.with_name(archive.name + ".sha256").write_text(
        f"{digest}  {archive.name}\n", encoding="utf-8", newline="\n"
    )
    print(archive)


def disk_image(bundle, dmg, arch):
    with tempfile.TemporaryDirectory() as tmp:
        stage = Path(tmp) / "stage"
        stage.mkdir()
        app = f"{APP}.app"
        run("ditto", bundle, stage / app)
        (stage / "Applications").symlink_to("/Applications")
        run("hdiutil", "create", "-quiet", "-ov", "-format", "UDZO", "-volname", APP,
            "-srcfolder", stage, dmg)
        run("hdiutil", "verify", "-quiet", dmg)
        mount = Path(tmp) / "mounted"
        mount.mkdir()
        run("hdiutil", "attach", "-quiet", "-readonly", "-nobrowse", "-mountpoint", mount, dmg)
        try:
            installed = mount / app
            run("codesign", "--verify", "--deep", "--strict", installed)
            run("lipo", installed / "Contents/MacOS" / APP, "-verify_arch", arch)
            run("cmp", bundle / "Contents/MacOS" / APP, installed / "Contents/MacOS" / APP)
        finally:
            run("hdiutil", "detach", "-quiet", mount)
    checksum(dmg)


def macos(binary, archive, version, arch):
    bundle = archive.with_suffix(".app")
    contents = bundle / "Contents"
    executable = contents / "MacOS" / APP
    resources = contents / "Resources"
    executable.parent.mkdir(parents=True, exist_ok=True)
    resources.mkdir(exist_ok=True)
    shutil.copy2(binary, executable)
    shutil.copy2(ROOT / "assets/HelloMark.icns", resources)
    for name in LICENSES:
        shutil.copy2(ROOT / name, resources)
    short_version, _, preview = version.partition("-")
    info = {
        "CFBundleIdentifier": "app.hellomd.desktop.preview",
        "CFBundleDisplayName": APP,
        "CFBundleName": APP,
        "CFBundleExecutable": APP,
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": short_version,
        "CFBundleVersion": preview.split(".")[-1] if preview else short_version,
        "CFBundleIconFile": "HelloMark.icns",
        "NSHighResolutionCapable": True,
    }
    (contents / "Info.plist").write_bytes(plistlib.dumps(info))
    run("lipo", executable, "-verify_arch", arch)
    run("codesign", "--force", "--sign", "-", "--timestamp=none", bundle)
    run("codesign", "--verify", "--deep", "--strict", bundle)
    run("ditto", "-c", "-k", "--keepParent", bundle, archive)
    with tempfile.TemporaryDirectory() as tmp:
        run("ditto", "-x", "-k", archive, tmp)
        unpacked = Path(tmp) / bundle.name
        run("codesign", "--verify", "--deep", "--strict", unpacked)
        run("cmp", executable, unpacked / "Contents/MacOS" / APP)
    disk_image(bundle, archive.with_suffix(".dmg"), arch)


def main():
    project = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"], cwd=ROOT
    ))
    package = project["packages"][0]
    version = package["version"]
    if os.getenv("GITHUB_REF_TYPE") == "tag" and os.environ["GITHUB_REF_NAME"] != f"v{version}":
        sys.exit(f"Expected a tag matching Cargo.toml (v{version})")
    run("cargo", "build", "--release", "--locked")
    system = {"darwin": "macos", "win32": "windows", "linux": "linux"}[sys.platform]
    arch = platform.machine().lower()
    machine = {"amd64": "x64", "x86_64": "x64", "aarch64": "arm64"}.get(arch, arch)
    filename = package["name"] + (".exe" if system == "windows" else "")
    binary = Path(project["target_directory"]) / "release" / filename
    OUT.mkdir(exist_ok=True)
    extension = ".tar.gz" if system == "linux" else ".zip"
    archive = OUT / f"HelloMark-{version}-{system}-{machine}{extension}"
    if system == "macos":
        macos(binary, archive, version, arch)
    elif system == "windows":
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as folder:
            folder.write(binary, f"{APP}.exe")
            for name in LICENSES:
                folder.write(ROOT / name, name)
        with zipfile.ZipFile(archive) as folder:
            if folder.testzip() is not None:
                sys.exit("Invalid Windows archive")
    else:
        with tarfile.open(archive, "w:gz") as folder:
            folder.add(binary, arcname=filename)
            for name in LICENSES:
                folder.add(ROOT / name, arcname=name)
        with tarfile.open(archive) as folder:
            if not folder.getmember(filename).mode & 0o111:
                sys.exit("Missing executable bit in Linux archive")
    checksum(archive)


if __name__ == "__main__":
    main()
