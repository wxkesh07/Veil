"""Small authenticated signaling service for Veil WebRTC sessions."""
import base64
import collections
import hashlib
import hmac
import json
import os
import re
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

TOKEN = os.environ["VEIL_ACCESS_TOKEN"]
SECRET = os.environ["TURN_SHARED_SECRET"]
TURN_HOST = os.environ["TURN_HOST"]
if len(TOKEN) < 32 or len(SECRET) < 32:
    raise RuntimeError("Use independent random secrets of at least 32 characters")
KEY = re.compile(r"^[0-9a-f-]{36}$")
MAX_BODY = 128 * 1024
MAX_ROUTES = 64
MAX_QUEUE = 8
TTL = 90
queues = {}
condition = threading.Condition()
slots = threading.BoundedSemaphore(32)


def clean():
    now = time.monotonic()
    for route in list(queues):
        queue = queues[route]
        while queue and now - queue[0][0] > TTL:
            queue.popleft()
        if not queue:
            del queues[route]


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_args):
        pass

    def reply(self, code, body):
        data = json.dumps(body).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Headers", "Authorization, Content-Type")
        self.send_header("Access-Control-Allow-Methods", "POST, OPTIONS")
        self.end_headers()
        self.wfile.write(data)

    def do_OPTIONS(self):
        self.reply(200, {})

    def do_POST(self):
        header = self.headers.get("Authorization", "")
        if not hmac.compare_digest(header.encode(), ("Bearer " + TOKEN).encode()):
            self.reply(401, {"error": "Authorization required"})
            return
        try:
            length = int(self.headers.get("Content-Length", "0"))
            if not 0 < length <= MAX_BODY:
                raise ValueError("Invalid request size")
            data = json.loads(self.rfile.read(length))
            if not isinstance(data, dict):
                raise ValueError("Invalid request")
            if self.path == "/ice":
                username = str(int(time.time()) + 3600) + ":veil"
                credential = base64.b64encode(hmac.new(SECRET.encode(), username.encode(), hashlib.sha1).digest()).decode()
                self.reply(200, {"iceServers": [
                    {"urls": ["stun:" + TURN_HOST + ":3478"]},
                    {"urls": ["turn:" + TURN_HOST + ":3478?transport=udp", "turn:" + TURN_HOST + ":3478?transport=tcp", "turns:" + TURN_HOST + ":5349?transport=tcp"], "username": username, "credential": credential},
                ]})
            elif self.path == "/signal":
                target, source, session = (data.get(key, "") for key in ("to", "from", "session"))
                if not all(isinstance(v, str) and KEY.fullmatch(v) for v in (target, source, session)):
                    raise ValueError("Invalid route")
                description = data.get("description")
                if not isinstance(description, dict) or description.get("type") not in ("offer", "answer") or not isinstance(description.get("sdp"), str):
                    raise ValueError("Invalid session description")
                with condition:
                    clean()
                    if target not in queues and len(queues) >= MAX_ROUTES:
                        self.reply(429, {"error": "Signaling capacity reached"})
                        return
                    queue = queues.setdefault(target, collections.deque())
                    if len(queue) >= MAX_QUEUE:
                        self.reply(429, {"error": "Inbox full"})
                        return
                    queue.append((time.monotonic(), {"from": source, "session": session, "description": description}))
                    condition.notify_all()
                self.reply(200, {})
            elif self.path == "/poll":
                route = data.get("route", "")
                if not isinstance(route, str) or not KEY.fullmatch(route):
                    raise ValueError("Invalid route")
                if not slots.acquire(blocking=False):
                    self.reply(429, {"error": "Signaling capacity reached"})
                    return
                try:
                    with condition:
                        condition.wait_for(lambda: bool(queues.get(route)), timeout=10)
                        clean()
                        queue = queues.pop(route, ())
                        messages = [message for _, message in queue]
                    self.reply(200, {"messages": messages})
                finally:
                    slots.release()
            else:
                self.reply(404, {"error": "Unknown endpoint"})
        except (ValueError, TypeError, KeyError, json.JSONDecodeError):
            self.reply(400, {"error": "Invalid request"})
        except (BrokenPipeError, ConnectionResetError):
            pass


class Server(ThreadingHTTPServer):
    daemon_threads = True

    def get_request(self):
        connection, address = super().get_request()
        connection.settimeout(20)
        return connection, address


if __name__ == "__main__":
    Server(("127.0.0.1", 8080), Handler).serve_forever()
