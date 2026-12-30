"""Exercise two real CLI processes with separate OS-keyring identity profiles."""
import concurrent.futures
import pathlib
import socket
import subprocess
import sys
import tempfile
import uuid

engine = pathlib.Path(sys.argv[1]).resolve()
suffix = uuid.uuid4().hex[:8]
alice, bob = "demo-a-" + suffix, "demo-b-" + suffix

def run(*args):
    return subprocess.check_output([engine, *args], text=True, timeout=30).strip()

race_profile = "race-" + suffix
with concurrent.futures.ThreadPoolExecutor(max_workers=12) as executor:
    pins = list(executor.map(lambda _: run("identity", race_profile), range(12)))
assert len(set(pins)) == 1 and len(pins[0]) == 64
assert run("identity", race_profile) == pins[0]
print("Concurrent first-time identity creation passed (12 processes).")

ap, bp = run("identity", alice), run("identity", bob)
assert len(ap) == len(bp) == 64 and ap != bp
assert run("identity", alice) == ap

def exchange(mode, payload, directory=None):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        address = "127.0.0.1:" + str(sock.getsockname()[1])
    args = [engine, "listen", bob, address, ap]
    if directory is not None:
        args.append(str(directory))
    process = subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    try:
        assert process.stdout.readline().startswith("Listening on")
        ack = run(mode, alice, address, bp, str(payload))
        output, errors = process.communicate(timeout=30)
        assert process.returncode == 0, errors
        return ack, output
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()

assert exchange("send", "Veil process test") == ("received", "Veil process test\n")
with tempfile.TemporaryDirectory() as tmp:
    base = pathlib.Path(tmp)
    dest = base / "received"
    dest.mkdir()
    for size in (0, 57, 200_000):
        origin = base / f"data-{size}.bin"
        data = bytes(i % 251 for i in range(size))
        origin.write_bytes(data)
        ack, _ = exchange("file", origin, dest)
        assert ack == "file verified"
        assert (dest / origin.name).read_bytes() == data
print("Independent process test passed: persistent identities, messaging, empty/small/chunked files.")
print(f"Test keyring profiles: {alice}, {bob}")
