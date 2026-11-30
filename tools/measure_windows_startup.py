#!/usr/bin/env python3

import argparse
import csv
import hashlib
import json
import math
import os
import platform
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_LIMIT_MS = 2000.0
DEFAULT_SAMPLES = 5
PROCESS_TIMEOUT_SECONDS = 10.0
CLOSE_TIMEOUT_SECONDS = 5.0
POLL_INTERVAL_SECONDS = 0.001
TH32CS_SNAPPROCESS = 0x00000002
WM_CLOSE = 0x0010
SYNCHRONIZE = 0x00100000
PROCESS_TERMINATE = 0x00000001
WAIT_OBJECT_0 = 0x00000000


class MeasurementError(Exception):
    pass


def utc_now():
    return datetime.now(timezone.utc).isoformat()


def sha256_file(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def git_text(*args):
    result = subprocess.run(
        ["git", *args],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        encoding="utf-8",
    )
    return result.stdout.strip()


def validate_sample_count(sample_count):
    if sample_count < DEFAULT_SAMPLES:
        raise MeasurementError(f"at least {DEFAULT_SAMPLES} samples are required")


def validate_limit(limit_ms):
    if not math.isfinite(limit_ms) or limit_ms <= 0:
        raise MeasurementError("limit_ms must be finite and positive")


def validate_sample(sample, limit_ms):
    elapsed_ms = sample.get("elapsed_ms")
    if isinstance(elapsed_ms, bool) or not isinstance(elapsed_ms, (int, float)):
        raise MeasurementError("elapsed_ms must be numeric")
    if not math.isfinite(elapsed_ms) or elapsed_ms < 0:
        raise MeasurementError("elapsed_ms must be finite and nonnegative")
    width = sample.get("width")
    height = sample.get("height")
    if (
        isinstance(width, bool)
        or isinstance(height, bool)
        or not isinstance(width, int)
        or not isinstance(height, int)
        or width <= 0
        or height <= 0
    ):
        raise MeasurementError("visible window must have positive width and height")
    if sample.get("window_title") != "Verilite":
        raise MeasurementError("visible window title must be Verilite")
    expected = elapsed_ms <= limit_ms
    if sample.get("within_budget") is not expected:
        raise MeasurementError("within_budget contradicts elapsed_ms and limit_ms")


def summarize_samples(samples, limit_ms):
    validate_limit(limit_ms)
    validate_sample_count(len(samples))
    for sample in samples:
        validate_sample(sample, limit_ms)
    elapsed = [sample["elapsed_ms"] for sample in samples]
    return {
        "sample_count": len(samples),
        "min_ms": min(elapsed),
        "max_ms": max(elapsed),
        "mean_ms": sum(elapsed) / len(elapsed),
        "within_budget": all(value <= limit_ms for value in elapsed),
        "all_within_budget": all(value <= limit_ms for value in elapsed),
    }


def write_csv(path, samples):
    fields = (
        "sample",
        "elapsed_ms",
        "within_budget",
        "pid",
        "window_handle",
        "window_handle_hex",
        "window_title",
        "left",
        "top",
        "right",
        "bottom",
        "width",
        "height",
        "foreground",
        "closed_cleanly",
        "forced_terminated",
        "launch_started_at_utc",
        "visible_at_utc",
    )
    with path.open("w", encoding="utf-8", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=fields, lineterminator="\n")
        writer.writeheader()
        writer.writerows(samples)


def write_checksums(path, files):
    lines = [f"{sha256_file(item)}  {item.name}" for item in files]
    path.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")


def load_windows_api():
    import ctypes
    from ctypes import wintypes

    class PROCESSENTRY32W(ctypes.Structure):
        _fields_ = [
            ("dwSize", wintypes.DWORD),
            ("cntUsage", wintypes.DWORD),
            ("th32ProcessID", wintypes.DWORD),
            ("th32DefaultHeapID", ctypes.c_size_t),
            ("th32ModuleID", wintypes.DWORD),
            ("cntThreads", wintypes.DWORD),
            ("th32ParentProcessID", wintypes.DWORD),
            ("pcPriClassBase", wintypes.LONG),
            ("dwFlags", wintypes.DWORD),
            ("szExeFile", wintypes.WCHAR * wintypes.MAX_PATH),
        ]

    class RECT(ctypes.Structure):
        _fields_ = [
            ("left", wintypes.LONG),
            ("top", wintypes.LONG),
            ("right", wintypes.LONG),
            ("bottom", wintypes.LONG),
        ]

    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    user32 = ctypes.WinDLL("user32", use_last_error=True)

    kernel32.CreateToolhelp32Snapshot.argtypes = [wintypes.DWORD, wintypes.DWORD]
    kernel32.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
    kernel32.Process32FirstW.argtypes = [wintypes.HANDLE, ctypes.POINTER(PROCESSENTRY32W)]
    kernel32.Process32FirstW.restype = wintypes.BOOL
    kernel32.Process32NextW.argtypes = [wintypes.HANDLE, ctypes.POINTER(PROCESSENTRY32W)]
    kernel32.Process32NextW.restype = wintypes.BOOL
    kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel32.CloseHandle.restype = wintypes.BOOL
    kernel32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel32.OpenProcess.restype = wintypes.HANDLE
    kernel32.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
    kernel32.WaitForSingleObject.restype = wintypes.DWORD
    kernel32.TerminateProcess.argtypes = [wintypes.HANDLE, wintypes.UINT]
    kernel32.TerminateProcess.restype = wintypes.BOOL

    user32.EnumWindows.argtypes = [ctypes.c_void_p, wintypes.LPARAM]
    user32.EnumWindows.restype = wintypes.BOOL
    user32.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    user32.GetWindowThreadProcessId.restype = wintypes.DWORD
    user32.IsWindowVisible.argtypes = [wintypes.HWND]
    user32.IsWindowVisible.restype = wintypes.BOOL
    user32.GetWindowTextLengthW.argtypes = [wintypes.HWND]
    user32.GetWindowTextLengthW.restype = ctypes.c_int
    user32.GetWindowTextW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
    user32.GetWindowTextW.restype = ctypes.c_int
    user32.GetWindowRect.argtypes = [wintypes.HWND, ctypes.POINTER(RECT)]
    user32.GetWindowRect.restype = wintypes.BOOL
    user32.GetForegroundWindow.restype = wintypes.HWND
    user32.PostMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
    user32.PostMessageW.restype = wintypes.BOOL

    return ctypes, wintypes, PROCESSENTRY32W, RECT, kernel32, user32


def process_ids(api, executable_name):
    ctypes, _wintypes, entry_type, _rect, kernel32, _user32 = api
    snapshot = kernel32.CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
    if snapshot == ctypes.c_void_p(-1).value:
        raise MeasurementError(f"CreateToolhelp32Snapshot failed: {ctypes.get_last_error()}")
    found = []
    try:
        entry = entry_type()
        entry.dwSize = ctypes.sizeof(entry_type)
        if not kernel32.Process32FirstW(snapshot, ctypes.byref(entry)):
            raise MeasurementError(f"Process32FirstW failed: {ctypes.get_last_error()}")
        while True:
            if entry.szExeFile.casefold() == executable_name.casefold():
                found.append(int(entry.th32ProcessID))
            if not kernel32.Process32NextW(snapshot, ctypes.byref(entry)):
                error = ctypes.get_last_error()
                if error != 18:
                    raise MeasurementError(f"Process32NextW failed: {error}")
                break
    finally:
        kernel32.CloseHandle(snapshot)
    return found


def visible_window(api, pid):
    ctypes, wintypes, _entry_type, rect_type, _kernel32, user32 = api
    matches = []
    callback_type = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    def callback(hwnd, _param):
        window_pid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(window_pid))
        if int(window_pid.value) != pid or not user32.IsWindowVisible(hwnd):
            return True
        length = user32.GetWindowTextLengthW(hwnd)
        buffer = ctypes.create_unicode_buffer(length + 1)
        user32.GetWindowTextW(hwnd, buffer, len(buffer))
        if buffer.value != "Verilite":
            return True
        rect = rect_type()
        if not user32.GetWindowRect(hwnd, ctypes.byref(rect)):
            return True
        width = rect.right - rect.left
        height = rect.bottom - rect.top
        if width <= 0 or height <= 0:
            return True
        matches.append(
            {
                "window_handle": int(hwnd),
                "window_handle_hex": hex(int(hwnd)),
                "window_title": buffer.value,
                "left": rect.left,
                "top": rect.top,
                "right": rect.right,
                "bottom": rect.bottom,
                "width": width,
                "height": height,
                "foreground": int(user32.GetForegroundWindow()) == int(hwnd),
            }
        )
        return False

    user32.EnumWindows(callback_type(callback), 0)
    return matches[0] if matches else None


def terminate_process(api, pid):
    ctypes, _wintypes, _entry_type, _rect_type, kernel32, _user32 = api
    handle = kernel32.OpenProcess(PROCESS_TERMINATE, False, pid)
    if not handle:
        raise MeasurementError(f"OpenProcess(PROCESS_TERMINATE) failed: {ctypes.get_last_error()}")
    try:
        if not kernel32.TerminateProcess(handle, 0):
            raise MeasurementError(f"TerminateProcess failed: {ctypes.get_last_error()}")
    finally:
        kernel32.CloseHandle(handle)


def close_process(api, pid, hwnd):
    ctypes, _wintypes, _entry_type, _rect_type, kernel32, user32 = api
    if pid not in process_ids(api, "verilite.exe"):
        return True, False
    clean = False
    forced = False
    handle = kernel32.OpenProcess(SYNCHRONIZE, False, pid)
    if not handle:
        raise MeasurementError(f"OpenProcess failed: {ctypes.get_last_error()}")
    try:
        posted = bool(user32.PostMessageW(hwnd, WM_CLOSE, 0, 0))
        if posted:
            result = kernel32.WaitForSingleObject(handle, int(CLOSE_TIMEOUT_SECONDS * 1000))
            clean = result == WAIT_OBJECT_0
        if not clean:
            terminate_process(api, pid)
            forced = True
            kernel32.WaitForSingleObject(handle, int(CLOSE_TIMEOUT_SECONDS * 1000))
    finally:
        kernel32.CloseHandle(handle)
    return clean, forced


def measure_one(api, executable, sample_number, limit_ms):
    executable_name = executable.name
    started_at = utc_now()
    start = time.perf_counter()
    os.startfile(str(executable))
    deadline = start + PROCESS_TIMEOUT_SECONDS
    pid = None
    while time.perf_counter() < deadline:
        pids = process_ids(api, executable_name)
        if pids:
            pid = pids[0]
            break
        time.sleep(POLL_INTERVAL_SECONDS)
    if pid is None:
        for leftover_pid in process_ids(api, executable_name):
            terminate_process(api, leftover_pid)
        raise MeasurementError(f"sample {sample_number}: process did not start within {PROCESS_TIMEOUT_SECONDS}s")

    window = None
    while time.perf_counter() < deadline:
        window = visible_window(api, pid)
        if window is not None:
            break
        time.sleep(POLL_INTERVAL_SECONDS)
    elapsed_ms = (time.perf_counter() - start) * 1000.0
    if window is None:
        terminate_process(api, pid)
        raise MeasurementError(f"sample {sample_number}: visible Verilite window not observed within {PROCESS_TIMEOUT_SECONDS}s")
    sample = {
        "sample": sample_number,
        "elapsed_ms": elapsed_ms,
        "within_budget": elapsed_ms <= limit_ms,
        "pid": pid,
        **window,
        "closed_cleanly": False,
        "forced_terminated": False,
        "visible_at_utc": utc_now(),
        "launch_started_at_utc": started_at,
    }
    clean, forced = close_process(api, pid, window["window_handle"])
    sample["closed_cleanly"] = clean
    sample["forced_terminated"] = forced
    validate_sample(sample, limit_ms)
    return sample


def parse_args(argv):
    parser = argparse.ArgumentParser()
    parser.add_argument("--exe", type=Path, default=ROOT / "target/release/verilite.exe")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--samples", type=int, default=DEFAULT_SAMPLES)
    parser.add_argument("--limit-ms", type=float, default=DEFAULT_LIMIT_MS)
    return parser.parse_args(argv)


def main(argv=None):
    args = parse_args(argv)
    validate_sample_count(args.samples)
    validate_limit(args.limit_ms)
    if os.name != "nt":
        raise MeasurementError("this collector requires Windows")
    executable = args.exe.resolve()
    if not executable.is_file():
        raise MeasurementError(f"executable not found: {executable}")
    output = args.output.resolve()
    if output.exists():
        raise MeasurementError(f"output path already exists: {output}")
    output.mkdir(parents=True)

    api = load_windows_api()
    existing = process_ids(api, executable.name)
    if existing:
        raise MeasurementError(f"close existing {executable.name} processes before measurement: {existing}")

    samples = []
    for sample_number in range(1, args.samples + 1):
        sample = measure_one(api, executable, sample_number, args.limit_ms)
        samples.append(sample)
        print(f"B4 sample {sample_number}: {sample['elapsed_ms']:.3f} ms")

    summary = summarize_samples(samples, args.limit_ms)
    status = git_text("status", "--porcelain")
    tracked_status = git_text("status", "--porcelain", "--untracked-files=no")
    evidence = {
        "schema_version": 1,
        "benchmark": "B4",
        "mode": "windows_shell_execute_to_visible_main_window",
        "launch_method": "Windows ShellExecute via os.startfile",
        "measurement": "first Win32-visible Verilite main window with positive window area",
        "limit_ms": args.limit_ms,
        "summary": summary,
        "samples": samples,
        "automated_window_visibility_measured": True,
        "physical_acceptance_evidence_complete": False,
        "recording_included": False,
        "human_signoff_complete": False,
        "acceptance": "supplemental automated B4 window-visibility evidence only",
        "limitations": [
            "Uses ShellExecute rather than a physical Explorer double-click gesture",
            "Does not prove first painted frame or human-perceived interactivity",
            "No screen recording is included",
            "Human sign-off remains required",
        ],
        "provenance": {
            "collected_at_utc": utc_now(),
            "code_commit": git_text("rev-parse", "HEAD"),
            "tracked_worktree_clean": not tracked_status,
            "git_status_porcelain": status,
            "collector": "tools/measure_windows_startup.py",
            "collector_sha256": sha256_file(Path(__file__)),
            "binary": str(executable),
            "binary_sha256": sha256_file(executable),
            "binary_size_bytes": executable.stat().st_size,
            "platform": platform.platform(),
            "python": platform.python_version(),
            "command": sys.argv,
        },
    }
    json_path = output / "b4-windows-startup.json"
    csv_path = output / "b4-windows-startup.csv"
    json_path.write_text(json.dumps(evidence, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    write_csv(csv_path, samples)
    write_checksums(output / "SHA256SUMS.txt", (json_path, csv_path))
    print(f"B4 max: {summary['max_ms']:.3f} ms; within budget: {summary['within_budget']}")
    print(f"Evidence: {output}")
    return 0 if summary["within_budget"] else 2


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except MeasurementError as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        raise SystemExit(1)
