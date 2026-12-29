"""Test signaling without contacting an external TURN server."""
import base64
import hashlib
import hmac
import json
import os
import threading
import unittest
import urllib.error
import urllib.request
import uuid

os.environ["VEIL_ACCESS_TOKEN"] = "test-token-" + "a" * 40
os.environ["TURN_SHARED_SECRET"] = "test-secret-" + "b" * 40
os.environ["TURN_HOST"] = "turn.example.invalid"

import signaling


class SignalingTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.server = signaling.Server(("127.0.0.1", 0), signaling.Handler)
        cls.thread = threading.Thread(target=cls.server.serve_forever, daemon=True)
        cls.thread.start()

    @classmethod
    def tearDownClass(cls):
        cls.server.shutdown()
        cls.server.server_close()

    def post(self, path, body, token=signaling.TOKEN):
        request = urllib.request.Request(
            f"http://127.0.0.1:{self.server.server_port}{path}",
            data=json.dumps(body).encode(),
            headers={"Authorization": "Bearer " + token, "Content-Type": "application/json"},
        )
        with urllib.request.urlopen(request, timeout=12) as response:
            return json.load(response)

    def test_authentication_and_turn_credentials(self):
        with self.assertRaises(urllib.error.HTTPError) as failure:
            self.post("/ice", {}, "wrong-token")
        self.assertEqual(failure.exception.code, 401)
        turn = self.post("/ice", {})["iceServers"][1]
        expected = base64.b64encode(hmac.new(signaling.SECRET.encode(), turn["username"].encode(), hashlib.sha1).digest()).decode()
        self.assertEqual(turn["credential"], expected)
        self.assertTrue(any(url.startswith("turns:") for url in turn["urls"]))

    def test_offer_and_answer_delivery(self):
        a, b, session = (str(uuid.uuid4()) for _ in range(3))
        for source, target, kind in ((a, b, "offer"), (b, a, "answer")):
            description = {"type": kind, "sdp": "v=0\r\n"}
            self.post("/signal", {"from": source, "to": target, "session": session, "description": description})
            self.assertEqual(self.post("/poll", {"route": target})["messages"], [
                {"from": source, "session": session, "description": description}
            ])


if __name__ == "__main__":
    unittest.main()
