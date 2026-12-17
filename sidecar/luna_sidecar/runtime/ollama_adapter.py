import json
import time
import urllib.error
import urllib.request
from typing import Any

from .base import ChatTurnResult, ModelDescriptor, ModelRuntime

FORBIDDEN_LLM_ARG_KEYS = frozenset({"user_confirmed", "approved", "bypass_policy", "confirm_token"})


def is_cloud_model_tag(name: str) -> bool:
    """Strictly detect remote Ollama :cloud tags (DEC-011)."""
    lowered = name.strip().lower()
    return ":cloud" in lowered or lowered.endswith("-cloud")


def sanitize_llm_arguments(raw_args: Any) -> dict[str, Any]:
    """Strip any authorization/confirmation fields that an LLM may try to forge (OQ-10)."""
    if isinstance(raw_args, str):
        try:
            raw_args = json.loads(raw_args)
        except json.JSONDecodeError:
            return {}
    if not isinstance(raw_args, dict):
        return {}
    return {k: v for k, v in raw_args.items() if k not in FORBIDDEN_LLM_ARG_KEYS}


class OllamaAdapter(ModelRuntime):
    """Local-only Ollama adapter bound strictly to 127.0.0.1."""

    def __init__(self, host: str = "127.0.0.1:11434") -> None:
        clean = host.replace("http://", "").replace("https://", "").strip("/")
        if not clean.startswith(("127.0.0.1:", "localhost:")):
            raise ValueError(f"Refusing non-local Ollama host: {host}")
        self.base_url = f"http://{clean}"

    def _get(self, path: str, timeout: float = 3.0) -> dict[str, Any]:
        req = urllib.request.Request(f"{self.base_url}{path}", method="GET")
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            return json.loads(resp.read().decode("utf-8"))

    def _post(self, path: str, payload: dict[str, Any], timeout: float = 90.0) -> dict[str, Any]:
        req = urllib.request.Request(
            f"{self.base_url}{path}",
            data=json.dumps(payload).encode("utf-8"),
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            return json.loads(resp.read().decode("utf-8"))

    def health(self) -> dict[str, Any]:
        try:
            tags = self._get("/api/tags", timeout=2.0)
            all_models = tags.get("models", [])
            local_only = [m["name"] for m in all_models if not is_cloud_model_tag(m.get("name", ""))]
            excluded_cloud = [m["name"] for m in all_models if is_cloud_model_tag(m.get("name", ""))]
            return {
                "reachable": True,
                "host": self.base_url,
                "local_models": local_only,
                "excluded_cloud_models": excluded_cloud,
            }
        except Exception as exc:
            return {
                "reachable": False,
                "host": self.base_url,
                "local_models": [],
                "excluded_cloud_models": [],
                "error": str(exc),
            }

    def list_local_models(self) -> list[ModelDescriptor]:
        data = self._get("/api/tags", timeout=3.0)
        models: list[ModelDescriptor] = []
        for item in data.get("models", []):
            name = item.get("name", "")
            if is_cloud_model_tag(name):
                continue
            models.append(
                ModelDescriptor(
                    name=name,
                    size_bytes=int(item.get("size", 0)),
                    digest=str(item.get("digest", "")),
                    is_cloud=False,
                )
            )
        return models

    def list_resident_models(self) -> list[dict[str, Any]]:
        try:
            data = self._get("/api/ps", timeout=2.0)
            out = []
            for m in data.get("models", []):
                name = m.get("name", "")
                if is_cloud_model_tag(name):
                    continue
                out.append(
                    {
                        "name": name,
                        "size_gb": round(m.get("size", 0) / (1024**3), 2),
                        "vram_gb": round(m.get("size_vram", 0) / (1024**3), 2),
                    }
                )
            return out
        except Exception:
            return []

    def unload_model(self, model: str) -> dict[str, Any]:
        if is_cloud_model_tag(model):
            return {"status": "ignored_cloud", "model": model}
        try:
            self._post("/api/generate", {"model": model, "keep_alive": 0}, timeout=15.0)
            return {"status": "unloaded", "model": model}
        except Exception as exc:
            return {"status": "error", "model": model, "error": str(exc)}

    def ensure_residency(
        self,
        target_model: str,
        max_concurrent: int = 2,
        heavy_solo_models: frozenset[str] = frozenset({"qwen3.5:9b"}),
    ) -> list[str]:
        """Enforce 1-2 model residency cap and solo execution for heavy 9B models (DEC-010)."""
        resident = [m["name"] for m in self.list_resident_models()]
        unloaded: list[str] = []

        if target_model in heavy_solo_models:
            for name in resident:
                if name != target_model:
                    self.unload_model(name)
                    unloaded.append(name)
            return unloaded

        # Unload any heavy solo model before loading a different model
        for name in resident:
            if name in heavy_solo_models and name != target_model:
                self.unload_model(name)
                unloaded.append(name)

        remaining = [m for m in resident if m not in unloaded]
        if target_model not in remaining and len(remaining) >= max(1, max_concurrent):
            to_evict = remaining[: len(remaining) - max(1, max_concurrent) + 1]
            for name in to_evict:
                self.unload_model(name)
                unloaded.append(name)
        return unloaded

    def chat(
        self,
        model: str,
        messages: list[dict[str, Any]],
        tools: list[dict[str, Any]] | None = None,
        think: bool = False,
        num_ctx: int = 4096,
    ) -> ChatTurnResult:
        if is_cloud_model_tag(model):
            return ChatTurnResult(
                model=model,
                content="",
                error=f"Blocked cloud model tag '{model}' per local-first policy (DEC-011).",
            )

        payload: dict[str, Any] = {
            "model": model,
            "messages": messages,
            "think": think,
            "stream": False,
            "keep_alive": "3m",
            "options": {"num_ctx": num_ctx, "temperature": 0.1},
        }
        if tools:
            payload["tools"] = tools

        t0 = time.perf_counter()
        try:
            data = self._post("/api/chat", payload, timeout=120.0)
        except Exception as exc:
            return ChatTurnResult(
                model=model,
                content="",
                total_ms=round((time.perf_counter() - t0) * 1000, 1),
                error=f"Ollama request failed: {exc}",
            )

        total_ms = round((time.perf_counter() - t0) * 1000, 1)
        msg = data.get("message", {})
        proposals: list[dict[str, Any]] = []
        for idx, call in enumerate(msg.get("tool_calls") or []):
            fn = call.get("function", {})
            proposals.append(
                {
                    "proposal_id": f"prop-{idx + 1}",
                    "tool_id": str(fn.get("name", "")),
                    "args": sanitize_llm_arguments(fn.get("arguments", {})),
                    "untrusted": True,
                }
            )
        return ChatTurnResult(
            model=model,
            content=str(msg.get("content") or "").strip(),
            proposals=proposals,
            total_ms=total_ms,
        )
