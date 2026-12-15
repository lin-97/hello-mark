"""Build a native HelloMark release with the current host's Rust toolchain."""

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
APP = "HelloMark"
LICENSES = ("LICENSE", "LICENSE-LUCIDE")
LINUX_LICENSES = (*LICENSES, "vendor/gpui_renderer_wgpu/LICENSE-APACHE")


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
    info = {
        "CFBundleIdentifier": "app.hellomd.desktop",
        "CFBundleDisplayName": APP,
        "CFBundleName": APP,
        "CFBundleExecutable": APP,
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": version,
        "CFBundleVersion": version,
        "CFBundleDocumentTypes": [{
            "CFBundleTypeName": "Markdown",
            "CFBundleTypeExtensions": ["md", "markdown", "mdown"],
            "CFBundleTypeMIMETypes": ["text/markdown"],
            "CFBundleTypeRole": "Editor",
            "LSHandlerRank": "Alternate",
        }],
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


def windows_installer(binary, output, version):
    flag = "/D" if sys.platform == "win32" else "-D"
    run("makensis", f"{flag}VERSION={version}", f"{flag}BINARY={binary}",
        f"{flag}OUTPUT={output}", ROOT / "scripts/windows.nsi")
    checksum(output)


def linux_installers(binary, base, version):
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        root = work / "AppDir"
        name = "hellomark"
        exe = root / "usr/bin" / name
        desktop = root / f"usr/share/applications/{name}.desktop"
        icon = root / f"usr/share/icons/hicolor/64x64/apps/{name}.png"
        docs = root / f"usr/share/doc/{name}"
        for folder in [exe.parent, desktop.parent, icon.parent, docs]:
            folder.mkdir(parents=True)
        shutil.copy2(binary, exe)
        shutil.copy2(ROOT / "assets/mark.png", icon)
        for item in LINUX_LICENSES:
            shutil.copy2(ROOT / item, docs)
        desktop.write_text(
            f"[Desktop Entry]\nType=Application\nName={APP}\nExec={name} %F\n"
            f"Icon={name}\nTerminal=false\nCategories=Utility;TextEditor;\nMimeType=text/markdown;\n",
            encoding="utf-8",
        )
        run("desktop-file-validate", desktop)
        control = root / "DEBIAN/control"
        control.parent.mkdir()
        control.write_text(
            f"Package: {name}\nVersion: {version.replace('-', '~', 1)}\n"
            "Architecture: amd64\nSection: editors\nPriority: optional\n"
            "Maintainer: HelloMark <lin-97@users.noreply.github.com>\n"
            "Depends: libc6 (>= 2.39), libgcc-s1, libssl3t64, libxcb1, libxkbcommon0, "
            "libxkbcommon-x11-0, libvulkan1, libegl1, libfontconfig1\n"
            "Description: Native Markdown editor (HelloMark)\n",
            encoding="utf-8",
        )
        deb = Path(f"{base}.deb")
        run("dpkg-deb", "--root-owner-group", "--build", root, deb)
        run("dpkg-deb", "--extract", deb, work / "deb")
        run("cmp", binary, work / "deb" / exe.relative_to(root))
        checksum(deb)
        control.unlink()
        control.parent.rmdir()
        for link, target in [("AppRun", exe), (desktop.name, desktop),
                             (icon.name, icon), (".DirIcon", icon)]:
            (root / link).symlink_to(target.relative_to(root))
        # Type 2 AppImage = pinned x86_64 runtime followed by a SquashFS filesystem.
        runtime = work / "runtime"
        if os.getenv("APPIMAGE_RUNTIME"):
            runtime = Path(os.environ["APPIMAGE_RUNTIME"])
        else:
            run("curl", "-fsSL", "-o", runtime,
                "https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64")
        header = runtime.read_bytes()
        if hashlib.sha256(header).hexdigest() != "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d":
            sys.exit("Unexpected AppImage runtime checksum")
        squash = work / "root.squashfs"
        run("mksquashfs", root, squash, "-all-root", "-noappend", "-no-progress")
        image = Path(f"{base}.AppImage")
        with image.open("wb") as stream, squash.open("rb") as payload:
            stream.write(header)
            shutil.copyfileobj(payload, stream)
        image.chmod(0o755)
        run("unsquashfs", "-no-progress", "-o", str(len(header)), "-d", work / "image", image)
        run("cmp", binary, work / "image/AppRun")
        if platform.machine() == "x86_64":
            subprocess.run([image, "--appimage-extract"], check=True, cwd=work)
            run("cmp", binary, work / "squashfs-root/AppRun")
        checksum(image)


def main():
    project = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"], cwd=ROOT
    ))
    package = project["packages"][0]
    version = package["version"]
    if "-" in version or "+" in version:
        sys.exit("Stable packages require a release version")
    if os.getenv("GITHUB_REF_TYPE") == "tag" and os.environ["GITHUB_REF_NAME"] != f"v{version}":
        sys.exit(f"Expected a tag matching Cargo.toml (v{version})")
    run("cargo", "build", "--release", "--locked")
    system = {"darwin": "macos", "win32": "windows", "linux": "linux"}[sys.platform]
    arch = platform.machine().lower()
    machine = {"amd64": "x64", "x86_64": "x64", "aarch64": "arm64"}.get(arch, arch)
    if system in ("linux", "windows") and machine != "x64":
        sys.exit("Windows and Linux installers require an x64 build")
    filename = package["name"] + (".exe" if system == "windows" else "")
    binary = Path(project["target_directory"]) / "release" / filename
    OUT.mkdir(exist_ok=True)
    extension = ".tar.gz" if system == "linux" else ".zip"
    base = OUT / f"HelloMark-{version}-{system}-{machine}"
    archive = Path(f"{base}{extension}")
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
        windows_installer(binary, Path(f"{base}.exe"), version)
    else:
        with tarfile.open(archive, "w:gz") as folder:
            folder.add(binary, arcname=filename)
            for name in LINUX_LICENSES:
                folder.add(ROOT / name, arcname=Path(name).name)
        with tarfile.open(archive) as folder:
            if not folder.getmember(filename).mode & 0o111:
                sys.exit("Missing executable bit in Linux archive")
        linux_installers(binary, base, version)
    checksum(archive)


if __name__ == "__main__":
    main()
