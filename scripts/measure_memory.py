"""Measure peak resident working sets for a reproducible Windows CLI transfer."""
import ctypes
import json
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import time

class MemoryCounters(ctypes.Structure):
    _fields_ = [("cb", ctypes.c_ulong), ("PageFaultCount", ctypes.c_ulong)] + [
        (name, ctypes.c_size_t) for name in (
            "PeakWorkingSetSize", "WorkingSetSize", "QuotaPeakPagedPoolUsage",
            "QuotaPagedPoolUsage", "QuotaPeakNonPagedPoolUsage", "QuotaNonPagedPoolUsage",
            "PagefileUsage", "PeakPagefileUsage",
        )
    ]

def peak_working_set(process):
    counters = MemoryCounters()
    counters.cb = ctypes.sizeof(counters)
    ok = ctypes.windll.psapi.GetProcessMemoryInfo(
        ctypes.c_void_p(int(process._handle)), ctypes.byref(counters), counters.cb
    )
    return counters.PeakWorkingSetSize if ok else 0

engine = Path(sys.argv[1]).resolve()
alice, bob = sys.argv[2:4]
def fingerprint(profile):
    return subprocess.check_output([engine, "identity", profile], text=True, timeout=30).strip()

ap, bp = fingerprint(alice), fingerprint(bob)
size = 16 * 1024 * 1024
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    dest = root / "received"
    dest.mkdir()
    content = bytes(range(256)) * 4096
    source = root / "payload.bin"
    with source.open("wb") as stream:
        for _ in range(size // len(content)):
            stream.write(content)
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        address = "127.0.0.1:" + str(sock.getsockname()[1])
    server = subprocess.Popen([engine,"listen",bob,address,ap,str(dest)],stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    sender = None
    try:
        assert server.stdout.readline().startswith("Listening on")
        start = time.perf_counter()
        sender = subprocess.Popen([engine,"file",alice,address,bp,str(source)],stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
        peaks = [0,0]
        while sender.poll() is None or server.poll() is None:
            peaks[0] = max(peaks[0],peak_working_set(sender))
            peaks[1] = max(peaks[1],peak_working_set(server))
            if time.perf_counter() - start > 180:
                raise TimeoutError("transfer exceeded 180 seconds")
            time.sleep(0.02)
        elapsed = time.perf_counter() - start
        assert sender.communicate()[0].strip() == "file verified" and sender.returncode == 0
        assert server.communicate()[0].startswith("Received") and server.returncode == 0
        assert source.read_bytes() == (dest / source.name).read_bytes()
        result = {"bytes":size,"elapsed_seconds":elapsed,"throughput_mib_s":16/elapsed,
                  "sender_peak_working_set_bytes":peaks[0],"receiver_peak_working_set_bytes":peaks[1],
                  "profile":"release","sample_interval_seconds":0.02,"transport":"localhost"}
        assert all(peaks), "working-set measurement failed"
        Path("benchmarks/memory.json").write_text(json.dumps(result,indent=2)+"\n")
        print(json.dumps(result,indent=2))
    finally:
        for process in (sender,server):
            if process is not None and process.poll() is None:
                process.kill()
                process.wait()
