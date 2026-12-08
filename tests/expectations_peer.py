"""Exercise the typed Rust guest with independent Python RPC framing."""

import json
from pathlib import Path
import struct
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]
MAX_FRAME = 4096


def unique(pairs):
    result = {}
    for name, value in pairs:
        assert name not in result, f"duplicate member: {name}"
        result[name] = value
    return result


def receive(stream):
    length, = struct.unpack(">I", stream.read(4))
    assert 0 < length <= MAX_FRAME, length
    payload = stream.read(length)
    assert len(payload) == length
    return json.loads(payload, object_pairs_hook=unique)


def send(stream, message):
    wire = json.dumps(message, separators=(",", ":")).encode()
    assert 0 < len(wire) <= MAX_FRAME
    stream.write(struct.pack(">I", len(wire)) + wire)
    stream.flush()


def run(peer, vectors, directory, negative=False):
    with subprocess.Popen([peer], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, cwd=directory) as guest:
        assert receive(guest.stdout) == {
            "protocol": 1, "kind": "request", "method": "hello", "id": "hello",
            "params": {"min": 1, "max": 1, "max-frame-bytes": MAX_FRAME},
        }
        send(guest.stdin, {
            "protocol": 1, "id": "hello", "kind": "response",
            "result": {"protocol": 1, "min": 1, "max": 1, "max-frame-bytes": MAX_FRAME},
        })
        send(guest.stdin, {
            "protocol": 1, "id": "host-1", "invocation": "test", "kind": "request",
            "method": "stashd:plugin/input-plugin.acquire",
            "params": {
                "item": {"id": "book", "reference": "book", "source": None,
                         "size-bytes": None, "size-estimated": False, "metadata": []},
                "options": {"options": [], "credentials": []},
                "request": {
                    "intent": "new",
                    "position": {"scope-revision": "1", "capture-basis": "edition-2",
                                 "continuation": None, "coverage": None},
                    "maximum-changes-per-update": 64, "maximum-entries-per-page": 1,
                },
            },
        })
        updates = [message for message in vectors if message["method"] == "input-host.update-expectations"]
        assert len(updates) == 2
        for index, vector in enumerate(updates):
            request = receive(guest.stdout)
            assert request == {
                "protocol": 1, "id": f"guest-{index}", "invocation": "test", "kind": "request",
                "method": "stashd:plugin/" + vector["method"], "params": vector["params"],
            }, request
            result = vector["result"]
            if negative:
                result = {"ok": {key: value for key, value in result["ok"].items()
                                 if key != "continuation"}}
            send(guest.stdin, {
                "protocol": 1, "id": request["id"], "invocation": "test", "kind": "response",
                "result": result,
            })
            if negative:
                stdout, stderr = guest.communicate(timeout=5)
                assert guest.returncode != 0 and not stdout
                assert b'Missing WIT field \\"continuation\\"' in stderr, stderr
                return
        done = receive(guest.stdout)
        assert done == {
            "protocol": 1, "id": "host-1", "invocation": "test", "kind": "response",
            "result": {"ok": {"scope-revision": "3", "outcome": "complete"}},
        }, done
        stdout, stderr = guest.communicate(timeout=5)
        assert guest.returncode == 0 and not stdout, stderr


def main():
    vectors = json.loads((ROOT / "tests/vectors/input-acquisition-vectors.json").read_bytes())["wire"]
    # Give the peer its own build and run it outside the source directory.
    with tempfile.TemporaryDirectory() as directory:
        build = subprocess.run([
            "cargo", "build", "--locked", "--example", "expectations_peer", "--message-format=json",
        ], cwd=ROOT, check=True, stdout=subprocess.PIPE)
        artifacts = [json.loads(line) for line in build.stdout.splitlines()]
        peer, = [entry["executable"] for entry in artifacts
                 if entry.get("target", {}).get("name") == "expectations_peer" and entry.get("executable")]
        run(peer, vectors, directory)
        run(peer, vectors, directory, negative=True)
    print("Independent Python/Rust RPC: 2 canonical updates and required-nullable negative control passed")


if __name__ == "__main__":
    main()
