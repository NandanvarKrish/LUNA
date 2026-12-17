from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from typing import Any


@dataclass(frozen=True)
class ModelDescriptor:
    name: str
    size_bytes: int
    digest: str = ""
    is_cloud: bool = False


@dataclass
class ChatTurnResult:
    model: str
    content: str
    proposals: list[dict[str, Any]] = field(default_factory=list)
    ttft_ms: float | None = None
    total_ms: float = 0.0
    error: str | None = None


class ModelRuntime(ABC):
    """Swappable local model runtime contract (Ollama initially, MLX/llama.cpp later)."""

    @abstractmethod
    def health(self) -> dict[str, Any]:
        raise NotImplementedError

    @abstractmethod
    def list_local_models(self) -> list[ModelDescriptor]:
        raise NotImplementedError

    @abstractmethod
    def list_resident_models(self) -> list[dict[str, Any]]:
        raise NotImplementedError

    @abstractmethod
    def unload_model(self, model: str) -> dict[str, Any]:
        raise NotImplementedError

    @abstractmethod
    def chat(
        self,
        model: str,
        messages: list[dict[str, Any]],
        tools: list[dict[str, Any]] | None = None,
        think: bool = False,
        num_ctx: int = 4096,
    ) -> ChatTurnResult:
        raise NotImplementedError
