"""Build the optional 1.x data exporter separately from the native editor."""

import platform
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zipfile
from pathlib import Path

from package import LICENSES, OUT, ROOT, checksum, run


def build(staging):
    helper = Path(subprocess.check_output(
        [sys.executable, "scripts/migration/prepare.py", staging], text=True, cwd=ROOT
    ).strip())
    npm = shutil.which("npm")
    subprocess.run([npm, "ci"], cwd=helper, check=True)
    mac = sys.platform == "darwin"
    win = sys.platform == "win32"
    options = ["--bundles", "app"] if mac else ["--no-bundle"]
    subprocess.run([npm, "run", "package", "--", "--no-sign", *options], cwd=helper, check=True)
    built = helper / "src-tauri/target/release"
    system = {"darwin": "macos", "win32": "windows", "linux": "linux"}[sys.platform]
    machine = {"amd64": "x64", "x86_64": "x64", "aarch64": "arm64", "arm64": "arm64"}
    arch = machine[platform.machine().lower()]
    OUT.mkdir(exist_ok=True)
    ext = "zip" if win or mac else "tar.gz"
    archive = OUT / f"HelloMark-Export-1x-{system}-{arch}.{ext}"
    if mac:
        bundle = built / "bundle/macos/HelloMark Export.app"
        resources = bundle / "Contents/Resources"
        for name in LICENSES:
            shutil.copy2(ROOT / name, resources)
        run("codesign", "--force", "--sign", "-", "--timestamp=none", bundle)
        run("ditto", "-c", "-k", "--keepParent", bundle, archive)
        with tempfile.TemporaryDirectory() as tmp:
            run("ditto", "-x", "-k", archive, tmp)
            run("codesign", "--verify", "--strict", "--deep", Path(tmp) / bundle.name)
    elif win:
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as out:
            out.write(built / "hellomark.exe", "HelloMark Export.exe")
            for name in LICENSES:
                out.write(ROOT / name, name)
    else:
        with tarfile.open(archive, "w:gz") as out:
            out.add(built / "hellomark", arcname="hellomark-export")
            for name in LICENSES:
                out.add(ROOT / name, arcname=name)
    checksum(archive)


if __name__ == "__main__":
    (ROOT / ".tools").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="pack-export-", dir=ROOT / ".tools") as tmp:
        build(tmp)
