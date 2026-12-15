"""Collect the four installer digests signed by the preview release job."""

import hashlib
import json
import sys
from pathlib import Path

INSTALLERS = {
    "macOS-arm64": ["dmg"],
    "Windows-x64": ["exe"],
    "Linux-x64": ["deb", "AppImage"],
}


def manifest(version, root):
    packages = {}
    for platform, formats in INSTALLERS.items():
        for ext in formats:
            name = f"HelloMark-{version}-{platform.lower()}.{ext}"
            path = root / f"HelloMark-{platform}" / name
            sha = hashlib.sha256(path.read_bytes()).hexdigest()
            checksum = path.with_name(name + ".sha256").read_text(encoding="utf-8")
            if not path.stat().st_size or checksum.strip() != f"{sha}  {name}":
                sys.exit(f"Invalid installer or checksum: {name}")
            packages[name] = {"size": path.stat().st_size, "sha256": sha}
    return {"channel": "hellomark-preview", "version": version, "packages": packages}


if __name__ == "__main__":
    print(json.dumps(manifest(sys.argv[1], Path(sys.argv[2])), indent=2))
