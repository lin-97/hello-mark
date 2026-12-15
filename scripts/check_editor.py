"""Exercise the native editor in an isolated, non-interactive desktop session."""

import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
REPORT = ROOT / "target/editor-tests"
BINARY = ROOT / "target/release" / ("hellomark-preview.exe" if os.name == "nt" else "hellomark-preview")


def check(name, marker, **options):
    log = REPORT / f"{name}.log"
    env = dict(os.environ, HELLOMARK_FIXTURES=str(ROOT / "target/fixtures"))
    for key in ("HELLOMARK_VERIFY_DRAFTS", "HELLOMARK_VERIFY_OUTPUT", "HELLOMARK_TIMED"):
        env.pop(key, None)
    env.update(options)
    with log.open("wb") as output:
        result = subprocess.run([BINARY], cwd=ROOT, env=env, stdout=output, timeout=90)
    lines = log.read_text(encoding="utf-8").splitlines()
    for line in lines:
        if not line.startswith(("samples_us,", "wrap_us,", "unwrap_us,")):
            print(line, flush=True)
    result.check_returncode()
    if not any(line.startswith(marker) for line in lines):
        sys.exit(f"Missing completion marker for {name}")


def export_document():
    with tempfile.TemporaryDirectory(prefix="hellomark-export-") as tmp:
        output = Path(tmp)
        check("export", "PASS standalone HTML", HELLOMARK_VERIFY_OUTPUT=tmp)
        html, pdf = output / "report.html", output / "report.pdf"
        shutil.copy2(html, REPORT)
        if sys.platform == "darwin":
            subprocess.run(["swift", "scripts/check-pdf.swift", pdf], cwd=ROOT, check=True)
        elif os.getenv("GITHUB_ACTIONS"):
            # Exercise print CSS with the runner's browser without submitting a physical print job.
            browser = (Path(os.environ["ProgramFiles"]) / "Google/Chrome/Application/chrome.exe"
                       if os.name == "nt" else "google-chrome")
            subprocess.run([browser, "--headless", "--no-pdf-header-footer",
                            f"--user-data-dir={output / 'profile'}", f"--print-to-pdf={pdf}",
                            html.as_uri()], check=True, timeout=60)
        else:
            return
        if not pdf.read_bytes().startswith(b"%PDF-"):
            sys.exit("Invalid PDF output")
        shutil.copy2(pdf, REPORT)


if __name__ == "__main__":
    REPORT.mkdir(exist_ok=True, parents=True)
    subprocess.run([sys.executable, "scripts/measure.py", "--memory",
                    "--output", REPORT / "opening.json"], cwd=ROOT, check=True)
    check("interactions", "PASS", HELLOMARK_TIMED="interactions", HELLOMARK_WIDTH="1280")
    with tempfile.TemporaryDirectory(prefix="hellomark-drafts-") as drafts:
        check("paste", "PASS image paste", HELLOMARK_VERIFY_DRAFTS=drafts)
        check("restart", "PASS real process restart", HELLOMARK_VERIFY_DRAFTS=drafts)
    check("navigation", "PASS query replacement", HELLOMARK_TIMED="navigation")
    export_document()
