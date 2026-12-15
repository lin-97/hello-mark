"""Run on an isolated Xvfb desktop. A low RSS from a window that failed to open is invalid."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

from check_editor import BINARY, REPORT, ROOT
from measure import memory


def command(*args):
    return subprocess.check_output(args, timeout=15)


def snapshot(window, label):
    path = REPORT / f"x11-{label}.png"
    command("import", "-window", window, path)
    return command("convert", path, "-depth", "8", "rgb:-")


def exercise(home):
    env = dict(os.environ, HOME=str(home), XDG_CONFIG_HOME=str(home / "config"),
               XDG_DATA_HOME=str(home / "data"), XDG_CACHE_HOME=str(home / "cache"))
    doc = home / "测试文档.md"
    command("convert", "-size", "80x80", "xc:#f12c47", home / "tile.png")
    original = (ROOT / "target/fixtures/mixed.md").read_text(encoding="utf-8")
    doc.write_text("![test](tile.png)\n\n" + original, encoding="utf-8")
    with subprocess.Popen([BINARY], env=env) as app:
        try:
            window = command("xdotool", "search", "--sync", "--onlyvisible", "--name",
                             "HelloMark").splitlines()[0].decode()
            time.sleep(30)
            sample = memory(app.pid)
            if not sample["processes"] or app.poll() is not None:
                raise RuntimeError("Editor exited before the blank sample")
            snapshot(window, "blank")
            print("Visible X11 blank at 30s", sample, flush=True)
            (REPORT / "x11-memory.json").write_text(json.dumps(sample) + "\n")
        finally:
            app.terminate()
    with subprocess.Popen([BINARY, doc], env=env) as app:
        try:
            window = command("xdotool", "search", "--sync", "--onlyvisible", "--name",
                             "HelloMark").splitlines()[0].decode()
            command("xdotool", "windowfocus", "--sync", window)
            time.sleep(2)
            tile = bytes.fromhex("f12c47")
            if snapshot(window, "mixed").count(tile) < 1000:
                raise RuntimeError("Color image not visible in the initial viewport")
            command("xdotool", "mousemove", "--window", window, "600", "380",
                    "click", "--repeat", "12", "--delay", "45", "5")
            time.sleep(1)
            if snapshot(window, "scroll").count(tile) >= 1000:
                raise RuntimeError("Scroll did not move the image out of view")
            command("xdotool", "key", "ctrl+End")
            command("xdotool", "type", "--delay", "50", "CheckX11")
            command("xdotool", "key", "ctrl+s")
            time.sleep(1)
            if "CheckX11" not in doc.read_text(encoding="utf-8"):
                raise RuntimeError("Visible editor did not save the typed text")
            print("PASS X11 visible image, scroll, keyboard and save")
        finally:
            app.terminate()


if __name__ == "__main__":
    REPORT.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(prefix="hellomark-x11-") as folder:
        exercise(Path(folder))
