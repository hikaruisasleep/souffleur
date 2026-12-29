#!/usr/bin/env python3
"""Dev-time hot-reload runner for souffleur-ui.

Watches Rust/TOML sources, runs `cargo build --bin souffleur-ui` in the
background while keeping the running window alive, copies the built binary to
`target/hot-reload/souffleur-ui-<gen>.exe` (avoiding Windows .exe locks),
signals the running app via `SOUFFLEUR_RELOAD_TOKEN_FILE` to flush its session
and exit, and immediately launches the updated binary.
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HOT_RELOAD_DIR = ROOT / "target" / "hot-reload"
TOKEN_FILE = HOT_RELOAD_DIR / "reload.token"


def exe_suffix() -> str:
    return ".exe" if os.name == "nt" else ""


def scan_watched_files(root: Path = ROOT) -> dict[Path, float]:
    watched: dict[Path, float] = {}
    root_toml = root / "Cargo.toml"
    if root_toml.is_file():
        watched[root_toml] = root_toml.stat().st_mtime

    crates_dir = root / "crates"
    if crates_dir.is_dir():
        for dirpath, dirnames, filenames in os.walk(crates_dir):
            dirnames[:] = [d for d in dirnames if d not in ("target", ".git")]
            for name in filenames:
                if name.endswith((".rs", ".toml")):
                    path = Path(dirpath) / name
                    try:
                        watched[path] = path.stat().st_mtime
                    except OSError:
                        pass
    return watched


def has_changes(prev: dict[Path, float], curr: dict[Path, float]) -> bool:
    if prev.keys() != curr.keys():
        return True
    return any(curr[k] != prev[k] for k in curr)


def build_ui() -> bool:
    print("[hot-reload] Building souffleur-ui...", flush=True)
    result = subprocess.run(
        ["cargo", "build", "--bin", "souffleur-ui"],
        cwd=ROOT,
    )
    if result.returncode == 0:
        print("[hot-reload] Build succeeded.", flush=True)
        return True
    print(f"[hot-reload] Build failed (exit {result.returncode}); keeping current window.", flush=True)
    return False


def stage_binary(gen: int) -> Path:
    HOT_RELOAD_DIR.mkdir(parents=True, exist_ok=True)
    src = ROOT / "target" / "debug" / f"souffleur-ui{exe_suffix()}"
    dst = HOT_RELOAD_DIR / f"souffleur-ui-{gen}{exe_suffix()}"
    shutil.copy2(src, dst)
    return dst


def launch_ui(binary: Path) -> subprocess.Popen[bytes]:
    if TOKEN_FILE.exists():
        try:
            TOKEN_FILE.unlink()
        except OSError:
            pass
    env = os.environ.copy()
    env["SOUFFLEUR_RELOAD_TOKEN_FILE"] = str(TOKEN_FILE)
    print(f"[hot-reload] Launching {binary.name}...", flush=True)
    return subprocess.Popen([str(binary)], cwd=ROOT, env=env)


def stop_ui(proc: subprocess.Popen[bytes]) -> None:
    if proc.poll() is not None:
        return
    HOT_RELOAD_DIR.mkdir(parents=True, exist_ok=True)
    TOKEN_FILE.write_text("reload\n", encoding="utf-8")
    deadline = time.monotonic() + 3.0
    while proc.poll() is None and time.monotonic() < deadline:
        time.sleep(0.05)
    if proc.poll() is None:
        proc.terminate()
        try:
            proc.wait(timeout=2.0)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait()


def cleanup_old_binary(path: Path | None) -> None:
    if path is not None and path.exists():
        try:
            path.unlink()
        except OSError:
            pass


def run_watcher() -> int:
    if not build_ui():
        return 1

    gen = 0
    current_bin = stage_binary(gen)
    proc = launch_ui(current_bin)
    snapshot = scan_watched_files()

    try:
        while True:
            if proc.poll() is not None:
                code = proc.returncode or 0
                print(f"[hot-reload] souffleur-ui exited ({code}). Stopping watcher.", flush=True)
                cleanup_old_binary(current_bin)
                return code

            time.sleep(0.3)
            latest = scan_watched_files()
            if not has_changes(snapshot, latest):
                continue

            # Brief debounce for multi-file saves.
            time.sleep(0.15)
            snapshot = scan_watched_files()

            if proc.poll() is not None:
                continue

            if not build_ui():
                snapshot = scan_watched_files()
                continue

            # If more edits arrived during build, incorporate them before restarting.
            post_build = scan_watched_files()
            if has_changes(snapshot, post_build):
                snapshot = post_build
                if not build_ui():
                    continue

            gen += 1
            next_bin = stage_binary(gen)
            prev_bin = current_bin
            stop_ui(proc)
            cleanup_old_binary(prev_bin)
            current_bin = next_bin
            proc = launch_ui(current_bin)
            snapshot = scan_watched_files()
    except KeyboardInterrupt:
        print("\n[hot-reload] Interrupted; shutting down.", flush=True)
        stop_ui(proc)
        cleanup_old_binary(current_bin)
        return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Dev-time hot-reload watcher for souffleur-ui.")
    parser.add_argument(
        "--dry-run-scan",
        action="store_true",
        help="Scan watched source files and exit without building or launching.",
    )
    args = parser.parse_args(argv)

    if args.dry_run_scan:
        files = scan_watched_files()
        print(f"Scanned {len(files)} watched files under {ROOT}")
        return 0 if files else 1

    return run_watcher()


if __name__ == "__main__":
    sys.exit(main())
