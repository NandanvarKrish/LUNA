import hmac
import http.server
import json
import os
import signal
import socket
import socketserver
import sys
from typing import Any

from .agent.planner import run_chat_turn
from .runtime.ollama_adapter import OllamaAdapter


class UnixHTTPServer(socketserver.ThreadingMixIn, socketserver.UnixStreamServer):
    daemon_threads = True


def make_handler(expected_token: str, runtime: OllamaAdapter):
    class Handler(http.server.BaseHTTPRequestHandler):
        def log_message(self, format: str, *args: Any) -> None:  # noqa: A002
            return

        def _send_json(self, code: int, body: dict[str, Any]) -> None:
            raw = json.dumps(body).encode("utf-8")
            self.send_response(code)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def _authorized(self) -> bool:
            auth = self.headers.get("Authorization", "")
            if not auth.startswith("Bearer "):
                return False
            token = auth[7:].strip()
            return hmac.compare_digest(token, expected_token)

        def do_GET(self) -> None:  # noqa: N802
            if not self._authorized():
                self._send_json(401, {"error": "unauthorized"})
                return
            if self.path == "/health":
                self._send_json(200, {"status": "ok", "pid": os.getpid(), "ollama": runtime.health()})
                return
            if self.path == "/models":
                try:
                    models = [
                        {"name": m.name, "size_bytes": m.size_bytes, "digest": m.digest}
                        for m in runtime.list_local_models()
                    ]
                    self._send_json(200, {"models": models})
                except Exception as exc:
                    self._send_json(503, {"models": [], "error": str(exc)})
                return
            if self.path == "/models/resident":
                self._send_json(200, {"resident": runtime.list_resident_models()})
                return
            self._send_json(404, {"error": "not_found"})

        def do_POST(self) -> None:  # noqa: N802
            if not self._authorized():
                self._send_json(401, {"error": "unauthorized"})
                return
            length = int(self.headers.get("Content-Length", "0"))
            raw = self.rfile.read(length) if length > 0 else b"{}"
            try:
                body = json.loads(raw.decode("utf-8"))
            except json.JSONDecodeError:
                self._send_json(400, {"error": "invalid_json"})
                return

            if self.path == "/chat":
                model = str(body.get("model", "qwen3:8b"))
                message = str(body.get("message", "")).strip()
                think = bool(body.get("think", False))
                history = body.get("history") if isinstance(body.get("history"), list) else None
                memories = body.get("memories") if isinstance(body.get("memories"), list) else None
                max_concurrent = int(body.get("max_concurrent", 2))
                tool_results = body.get("tool_results") if isinstance(body.get("tool_results"), list) else None
                if not message:
                    self._send_json(400, {"error": "empty_message"})
                    return
                result = run_chat_turn(
                    runtime,
                    model=model,
                    user_message=message,
                    think=think,
                    history=history,
                    memories=memories,
                    max_concurrent=max_concurrent,
                    tool_results=tool_results,
                )
                self._send_json(200, result)
                return

            if self.path == "/models/unload":
                model = str(body.get("model", "")).strip()
                if not model:
                    self._send_json(400, {"error": "missing_model"})
                    return
                self._send_json(200, runtime.unload_model(model))
                return

            if self.path == "/shutdown":
                self._send_json(200, {"status": "shutting_down"})
                os.kill(os.getpid(), signal.SIGTERM)
                return

            if self.path == "/models/resident":
                self._send_json(200, {"resident": runtime.list_resident_models()})
                return
            self._send_json(404, {"error": "not_found"})

    return Handler


def main() -> None:
    socket_path = os.environ.get("LUNA_IPC_SOCKET", "/tmp/luna-sidecar.sock")
    token = os.environ.get("LUNA_IPC_TOKEN", "")
    ollama_host = os.environ.get("LUNA_OLLAMA_HOST", "127.0.0.1:11434")

    if not token:
        print("LUNA_IPC_TOKEN is required", file=sys.stderr)
        sys.exit(2)

    if os.path.exists(socket_path):
        os.unlink(socket_path)

    runtime = OllamaAdapter(host=ollama_host)
    server = UnixHTTPServer(socket_path, make_handler(token, runtime))
    os.chmod(socket_path, 0o600)

    def _handle_sig(_sig: int, _frame: Any) -> None:
        server.shutdown()
        if os.path.exists(socket_path):
            os.unlink(socket_path)
        sys.exit(0)

    signal.signal(signal.SIGTERM, _handle_sig)
    signal.signal(signal.SIGINT, _handle_sig)

    try:
        server.serve_forever()
    finally:
        if os.path.exists(socket_path):
            os.unlink(socket_path)


if __name__ == "__main__":
    main()
