"""Build a separate export assistant from the exact 1.x reader, outside the 2.x app."""
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parents[1]
(root / ".tools").mkdir(exist_ok=True)
parent = Path(sys.argv[1]) if len(sys.argv) > 1 else root / ".tools"
out = Path(tempfile.mkdtemp(prefix="export-1x-", dir=parent))
legacy = "0a6d326d817bea211a57a13ae1a74c6503e51f01"  # v1.6.1


def source(name):
    return subprocess.check_output(["git", "show", f"{legacy}:{name}"], cwd=root)


for file in [
    "index.html", "package.json", "package-lock.json", "vite.config.ts", "tsconfig.json",
    "src-tauri/build.rs", "src-tauri/Cargo.toml", "src-tauri/Cargo.lock",
    "src/document.ts", "src/draft.ts", "src/files.ts", "src/editor/links.ts",
    "src-tauri/icons/icon.icns", "src-tauri/icons/icon.ico", "src-tauri/icons/icon.png",
    "src-tauri/icons/32x32.png", "src-tauri/icons/128x128.png", "src-tauri/icons/128x128@2x.png",
]:
    target = out / file
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(source(file))

# Only the old bundle ID and production WebView origin can see 1.x local storage.
config = json.loads(source("src-tauri/tauri.conf.json"))
config["productName"] = "HelloMark Export"
config["app"]["windows"] = [{"title": "HelloMark 1.x · 导出", "width": 480, "height": 290}]
config["bundle"].pop("fileAssociations")
config["plugins"] = {}
native = out / "src-tauri"
(native / "tauri.conf.json").write_text(json.dumps(config), encoding="utf-8")
(native / "capabilities").mkdir()
(native / "capabilities/main.json").write_text(json.dumps({
    "identifier": "main", "windows": ["main"], "permissions": ["dialog:allow-save"],
}), encoding="utf-8")
(native / "src").mkdir()
shutil.copyfile(here / "export.rs", native / "src/main.rs")
shutil.copyfile(here / "export.ts", out / "src/main.tsx")
shutil.copyfile(here / "fixture.mjs", out / "fixture.mjs")
print(out)
