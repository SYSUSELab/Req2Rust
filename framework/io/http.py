"""提供统一的无代理 HTTP/LLM 出站客户端。"""

from __future__ import annotations

import errno
import fcntl
import json
import os
import queue
import time
from dataclasses import dataclass
from datetime import datetime, timezone
from email.utils import parsedate_to_datetime
from pathlib import Path
from threading import Lock, Thread
from typing import Any, Callable

import requests
from urllib3.util import Timeout

from framework.serialization import stable_json_dumps


_HTTP_LOG_LOCK = Lock()
_DEEPSEEK_DEFAULT_BASE_URL = "https://api.deepseek.com"
_DEEPSEEK_DEFAULT_MODEL = "deepseek-v4-pro"
_DEEPSEEK_DEFAULT_REASONING_EFFORT = "max"
_DEEPSEEK_DEFAULT_THINKING_TYPE = "enabled"
_DEFAULT_LOCAL_ENV_FILE = Path(__file__).resolve().parents[2] / "output" / "mini-swe-agent-config" / ".env"
_RETRY_BACKOFF_BASE_SEC = 2.0
_RETRY_BACKOFF_CEILING_SEC = 60.0
_MAX_LLM_HTTP_ATTEMPTS = 5
_LOCAL_ENV_LOAD_LOCK = Lock()
_GLOBAL_CONCURRENCY_LIMIT_ENV = "C2RUST_LLM_GLOBAL_CONCURRENCY_LIMIT"
_GLOBAL_CONCURRENCY_DIR_ENV = "C2RUST_LLM_GLOBAL_CONCURRENCY_DIR"
_GLOBAL_CONCURRENCY_WAIT_TIMEOUT_ENV = "C2RUST_LLM_GLOBAL_CONCURRENCY_WAIT_TIMEOUT_SEC"
_GLOBAL_CONCURRENCY_POLL_ENV = "C2RUST_LLM_GLOBAL_CONCURRENCY_POLL_SEC"
_DEFAULT_GLOBAL_CONCURRENCY_POLL_SEC = 0.2


@dataclass(slots=True)
class _LLMGlobalConcurrencySlot:
    """保存一次 LLM 全局并发令牌的锁句柄。"""

    limit: int = 0
    wait_sec: float = 0.0
    slot_index: int | None = None
    lock_path: Path | None = None
    _handle: Any | None = None

    def release(self) -> None:
        """释放已持有的全局并发令牌。"""
        handle = self._handle
        if handle is None:
            return
        self._handle = None
        try:
            fcntl.flock(handle.fileno(), fcntl.LOCK_UN)
        finally:
            handle.close()

    def log_fields(self) -> dict[str, Any]:
        """返回写入 LLM 日志和进度事件的限流字段。"""
        return {
            "global_concurrency_limit": self.limit,
            "global_concurrency_wait_sec": round(self.wait_sec, 3),
            "global_concurrency_slot": self.slot_index,
            "global_concurrency_lock_path": str(self.lock_path) if self.lock_path is not None else "",
        }


def _nonnegative_int_env(name: str, default: int) -> int:
    """读取非负整数环境变量，配置错误直接失败。"""
    raw_value = os.environ.get(name, "").strip()
    if not raw_value:
        return default
    try:
        value = int(raw_value)
    except ValueError as exc:
        raise ValueError(f"{name} 必须是非负整数：{raw_value}") from exc
    if value < 0:
        raise ValueError(f"{name} 必须是非负整数：{raw_value}")
    return value


def _nonnegative_float_env(name: str, default: float) -> float:
    """读取非负浮点环境变量，配置错误直接失败。"""
    raw_value = os.environ.get(name, "").strip()
    if not raw_value:
        return default
    try:
        value = float(raw_value)
    except ValueError as exc:
        raise ValueError(f"{name} 必须是非负数：{raw_value}") from exc
    if value < 0:
        raise ValueError(f"{name} 必须是非负数：{raw_value}")
    return value


def _global_concurrency_dir() -> Path:
    """返回跨进程 LLM 全局限流锁目录。"""
    configured = os.environ.get(_GLOBAL_CONCURRENCY_DIR_ENV, "").strip()
    if configured:
        return Path(configured).expanduser().resolve()
    return (Path(os.environ.get("TMPDIR", "/tmp")) / "c2rust_llm_global_concurrency").resolve()


def _try_acquire_llm_global_slot(lock_dir: Path, limit: int, *, url: str) -> _LLMGlobalConcurrencySlot | None:
    """尝试非阻塞获取一个全局并发槽位。"""
    lock_dir.mkdir(parents=True, exist_ok=True)
    for slot_index in range(limit):
        lock_path = lock_dir / f"slot_{slot_index:04d}.lock"
        handle = lock_path.open("a+", encoding="utf-8")
        try:
            fcntl.flock(handle.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError as exc:
            handle.close()
            if exc.errno in {errno.EACCES, errno.EAGAIN}:
                continue
            raise
        handle.seek(0)
        handle.truncate()
        handle.write(
            json.dumps(
                {
                    "pid": os.getpid(),
                    "slot": slot_index,
                    "url": url,
                    "acquired_at": datetime.now(timezone.utc).isoformat(),
                },
                ensure_ascii=False,
                sort_keys=True,
            )
            + "\n"
        )
        handle.flush()
        return _LLMGlobalConcurrencySlot(
            limit=limit,
            slot_index=slot_index,
            lock_path=lock_path,
            _handle=handle,
        )
    return None


def _acquire_llm_global_slot(*, url: str) -> _LLMGlobalConcurrencySlot:
    """按环境变量获取 LLM 全局并发令牌；默认关闭。"""
    limit = _nonnegative_int_env(_GLOBAL_CONCURRENCY_LIMIT_ENV, 0)
    if limit <= 0:
        return _LLMGlobalConcurrencySlot()
    wait_timeout_sec = _nonnegative_float_env(_GLOBAL_CONCURRENCY_WAIT_TIMEOUT_ENV, 0.0)
    poll_sec = _nonnegative_float_env(_GLOBAL_CONCURRENCY_POLL_ENV, _DEFAULT_GLOBAL_CONCURRENCY_POLL_SEC)
    if poll_sec <= 0:
        raise ValueError(f"{_GLOBAL_CONCURRENCY_POLL_ENV} 必须大于 0。")
    lock_dir = _global_concurrency_dir()
    wait_started = time.perf_counter()
    while True:
        slot = _try_acquire_llm_global_slot(lock_dir, limit, url=url)
        if slot is not None:
            slot.wait_sec = time.perf_counter() - wait_started
            return slot
        waited_sec = time.perf_counter() - wait_started
        if wait_timeout_sec > 0 and waited_sec >= wait_timeout_sec:
            raise TimeoutError(
                f"等待 LLM 全局并发令牌超时：limit={limit} dir={lock_dir} timeout={wait_timeout_sec:.3f}s"
            )
        time.sleep(min(poll_sec, wait_timeout_sec - waited_sec) if wait_timeout_sec > 0 else poll_sec)


def _request_total_timeout_sec(connect_timeout_sec: float, read_timeout_sec: float) -> float:
    """计算单次 LLM HTTP 请求的总墙钟超时。"""
    return float(connect_timeout_sec) + float(read_timeout_sec)


def _request_timeout(connect_timeout_sec: float, read_timeout_sec: float) -> Timeout:
    """构造同时包含连接、读取和总耗时上限的 requests timeout。"""
    return Timeout(
        connect=float(connect_timeout_sec),
        read=float(read_timeout_sec),
        total=_request_total_timeout_sec(connect_timeout_sec, read_timeout_sec),
    )


def _post_with_total_timeout(
    session: requests.Session,
    *,
    url: str,
    headers: dict[str, str],
    payload: dict[str, Any],
    timeout: Timeout,
) -> requests.Response:
    """给 requests.post 外层增加线程级总墙钟超时。"""
    result_queue: queue.Queue[tuple[str, Any]] = queue.Queue(maxsize=1)

    def _worker() -> None:
        """执行真实 HTTP 请求并把结果传回调用线程。"""
        try:
            response = session.post(url, headers=headers, json=payload, timeout=timeout)
            result_queue.put(("ok", response))
        except Exception as exc:  # noqa: BLE001
            result_queue.put(("error", exc))

    thread = Thread(target=_worker, name="llm-http-request", daemon=True)
    thread.start()
    total_timeout_sec = float(timeout.total or 0)
    thread.join(total_timeout_sec)
    if thread.is_alive():
        close = getattr(session, "close", None)
        if callable(close):
            close()
        raise requests.Timeout(f"LLM HTTP request exceeded total timeout {total_timeout_sec:.3f}s.")
    status, value = result_queue.get_nowait()
    if status == "error":
        raise value
    return value


def _retry_backoff_seconds(attempt: int) -> float:
    """计算第 ``attempt`` 次失败之后到下一次重试前的退避秒数（指数 + ceiling）。

    指数退避能让客户端在服务端持续异常时把重试拉长，避免连环 30s 即 timeout 的请求把
    本就脆弱的服务再压崩；ceiling 防止单次睡眠过久阻塞调用链。
    """
    return min(_RETRY_BACKOFF_CEILING_SEC, _RETRY_BACKOFF_BASE_SEC * (2 ** max(0, attempt - 1)))


def _response_retry_after_seconds(response: Any | None) -> float | None:
    """解析 HTTP Retry-After，支持秒数和 HTTP-date。"""
    if response is None:
        return None
    headers = getattr(response, "headers", None)
    if headers is None:
        return None
    retry_after = None
    getter = getattr(headers, "get", None)
    if callable(getter):
        retry_after = getter("Retry-After") or getter("retry-after")
    if retry_after is None:
        try:
            for key, value in headers.items():
                if str(key).lower() == "retry-after":
                    retry_after = value
                    break
        except AttributeError:
            return None
    if retry_after is None:
        return None
    text = str(retry_after).strip()
    if not text:
        return None
    try:
        return max(0.0, min(_RETRY_BACKOFF_CEILING_SEC, float(text)))
    except ValueError:
        pass
    try:
        retry_at = parsedate_to_datetime(text)
    except (TypeError, ValueError, IndexError, OverflowError):
        return None
    if retry_at.tzinfo is None:
        retry_at = retry_at.replace(tzinfo=timezone.utc)
    return max(0.0, min(_RETRY_BACKOFF_CEILING_SEC, (retry_at - datetime.now(timezone.utc)).total_seconds()))


def _retry_delay_seconds(attempt: int, response: Any | None) -> float:
    """计算重试等待秒数；服务端 Retry-After 优先延长退避。"""
    backoff = _retry_backoff_seconds(attempt)
    retry_after = _response_retry_after_seconds(response)
    if retry_after is None:
        return backoff
    return min(_RETRY_BACKOFF_CEILING_SEC, max(backoff, retry_after))


def _env_value(name: str, default: str = "") -> str:
    """读取 DeepSeek 环境变量。"""
    return os.environ.get(name, "").strip() or default


def _local_env_file() -> Path:
    """返回本地 DeepSeek 配置文件路径。"""
    configured = os.environ.get("C2RUST_LOCAL_ENV_FILE", "").strip()
    if configured:
        return Path(configured).expanduser().resolve()
    return _DEFAULT_LOCAL_ENV_FILE


def _load_local_env_file_once() -> None:
    """按需加载本地 .env，避免直接 Python 入口漏掉 key。"""
    if getattr(_load_local_env_file_once, "_loaded", False):
        return
    with _LOCAL_ENV_LOAD_LOCK:
        if getattr(_load_local_env_file_once, "_loaded", False):
            return
        env_path = _local_env_file()
        if env_path.is_file():
            for raw_line in env_path.read_text(encoding="utf-8").splitlines():
                line = raw_line.strip()
                if not line or line.startswith("#") or "=" not in line:
                    continue
                key, value = line.split("=", 1)
                key = key.strip()
                value = value.strip()
                if (value.startswith('"') and value.endswith('"')) or (value.startswith("'") and value.endswith("'")):
                    value = value[1:-1]
                if key and key not in os.environ:
                    os.environ[key] = value
        _load_local_env_file_once._loaded = True


def _response_status_code(response: Any | None) -> int | None:
    """提取响应状态码。"""
    if response is None:
        return None
    status_code = getattr(response, "status_code", None)
    return status_code if isinstance(status_code, int) else None


def _response_text(response: Any | None) -> str | None:
    """提取响应原始文本。"""
    if response is None:
        return None
    text = getattr(response, "text", None)
    return text if isinstance(text, str) else None


def _error_response(exc: Exception) -> Any | None:
    """从异常对象里回收 requests.Response。"""
    response = getattr(exc, "response", None)
    return response


def _usage_int(usage: Any, key: str) -> int:
    """从 provider usage 中读取非负整数 token 数。"""
    if not isinstance(usage, dict):
        return 0
    value = usage.get(key)
    try:
        return max(0, int(value))
    except (TypeError, ValueError):
        return 0


def _prompt_cache_usage(response_payload: Any) -> dict[str, Any]:
    """提取 DeepSeek prompt cache 命中统计。"""
    usage = response_payload.get("usage") if isinstance(response_payload, dict) else {}
    hit_tokens = _usage_int(usage, "prompt_cache_hit_tokens")
    miss_tokens = _usage_int(usage, "prompt_cache_miss_tokens")
    total_tokens = hit_tokens + miss_tokens
    hit_rate = round(hit_tokens / total_tokens, 6) if total_tokens > 0 else None
    return {
        "prompt_cache_hit_tokens": hit_tokens,
        "prompt_cache_miss_tokens": miss_tokens,
        "prompt_cache_total_tokens": total_tokens,
        "prompt_cache_hit_rate": hit_rate,
    }


def build_no_proxy_session() -> requests.Session:
    """构造默认不继承环境代理的 requests Session。"""
    session = requests.Session()
    session.trust_env = False
    return session


@dataclass(frozen=True, slots=True)
class OpenAICompatibleJsonClient:
    """封装 OpenAI-compatible JSON 输出调用。"""

    base_url: str
    api_key: str
    model: str
    connect_timeout_sec: float = 120.0
    read_timeout_sec: float = 1200.0
    max_retries: int = 5
    log_path: Path | None = None
    progress_callback: Callable[[str, dict[str, Any]], None] | None = None
    reasoning_effort: str = ""
    thinking_type: str = ""

    def _is_deepseek_request(self) -> bool:
        """判断当前请求是否发往 DeepSeek 兼容模型。"""
        base_url = self.base_url.lower()
        model = self.model.lower()
        return "deepseek" in base_url or "deepseek" in model

    def _effective_reasoning_effort(self) -> str:
        """返回真实发送到请求体和日志的 reasoning_effort。"""
        if self._is_deepseek_request():
            return _DEEPSEEK_DEFAULT_REASONING_EFFORT
        return self.reasoning_effort.strip()

    def _effective_thinking_type(self) -> str:
        """返回真实发送到请求体和日志的 thinking type。"""
        if self._is_deepseek_request():
            return _DEEPSEEK_DEFAULT_THINKING_TYPE
        return self.thinking_type.strip()

    @classmethod
    def from_env(cls, *, log_path: str | Path | None = None) -> "OpenAICompatibleJsonClient":
        """按 DeepSeek 环境变量构造客户端。"""
        _load_local_env_file_once()
        api_key = _env_value("DEEPSEEK_API_KEY")
        if not api_key:
            raise ValueError("缺少 DEEPSEEK_API_KEY。")
        base_url = _env_value("DEEPSEEK_BASE_URL", _DEEPSEEK_DEFAULT_BASE_URL)
        model = _env_value("DEEPSEEK_MODEL", _DEEPSEEK_DEFAULT_MODEL)
        reasoning_effort = _DEEPSEEK_DEFAULT_REASONING_EFFORT
        thinking_type = _DEEPSEEK_DEFAULT_THINKING_TYPE
        return cls(
            base_url=base_url,
            api_key=api_key,
            model=model,
            reasoning_effort=reasoning_effort,
            thinking_type=thinking_type,
            log_path=Path(log_path) if log_path is not None else None,
        )

    def _record(self, payload: dict[str, Any]) -> None:
        """记录最小请求日志。"""
        if self.log_path is None:
            return
        self.log_path.parent.mkdir(parents=True, exist_ok=True)
        with _HTTP_LOG_LOCK:
            with self.log_path.open("a", encoding="utf-8") as handle:
                handle.write(json.dumps(payload, ensure_ascii=False) + "\n")

    def _progress(self, event: str, payload: dict[str, Any]) -> None:
        """向 CLI 进度回调报告一次 LLM 调用状态。"""
        if self.progress_callback is None:
            return
        self.progress_callback(event, payload)

    def _request_payload(self, system_prompt: str, user_prompt: str) -> dict[str, Any]:
        """构造 OpenAI-compatible chat/completions 请求体。"""
        return self._request_payload_from_messages(
            [
                {"role": "system", "content": system_prompt},
                {"role": "user", "content": user_prompt},
            ]
        )

    def _request_payload_from_messages(self, messages: list[dict[str, Any]]) -> dict[str, Any]:
        """基于完整 messages 构造 chat/completions 请求体。"""
        normalized_messages: list[dict[str, Any]] = []
        for index, message in enumerate(messages):
            if not isinstance(message, dict):
                raise ValueError(f"messages[{index}] 必须是 dict。")
            role = str(message.get("role", "")).strip()
            if not role:
                raise ValueError(f"messages[{index}].role 不能为空。")
            normalized: dict[str, Any] = {str(key): value for key, value in message.items()}
            normalized["role"] = role
            if "content" in normalized and normalized["content"] is not None and not isinstance(normalized["content"], str):
                normalized["content"] = stable_json_dumps(normalized["content"], indent=None)
            normalized_messages.append(normalized)
        payload: dict[str, Any] = {
            "model": self.model,
            "messages": normalized_messages,
            "response_format": {"type": "json_object"},
        }
        reasoning_effort = self._effective_reasoning_effort()
        thinking_type = self._effective_thinking_type()
        if reasoning_effort:
            payload["reasoning_effort"] = reasoning_effort
        if thinking_type:
            payload["thinking"] = {"type": thinking_type}
        return payload

    def generate_json(self, system_prompt: str, user_prompt: str, metadata: dict[str, Any] | None = None) -> dict[str, Any]:
        """发起一次 JSON 输出请求，并默认禁用环境代理。"""
        return self._generate_json_with_payload(self._request_payload(system_prompt, user_prompt), metadata=metadata)

    def generate_json_messages(
        self,
        system_prompt: str,
        messages: list[dict[str, Any]],
        metadata: dict[str, Any] | None = None,
    ) -> dict[str, Any]:
        """发起一次携带完整多轮 messages 的 JSON 输出请求。"""
        request_messages = [{"role": "system", "content": system_prompt}, *messages]
        return self._generate_json_with_payload(self._request_payload_from_messages(request_messages), metadata=metadata)

    def _generate_json_with_payload(self, request_payload: dict[str, Any], *, metadata: dict[str, Any] | None = None) -> dict[str, Any]:
        """使用已构造好的请求体发起 JSON 输出请求。"""
        session = build_no_proxy_session()
        last_error: Exception | None = None
        metadata_payload = dict(metadata or {})
        attempt_limit = min(_MAX_LLM_HTTP_ATTEMPTS, max(1, self.max_retries))
        url = self.base_url.rstrip("/") + "/chat/completions"
        request_body_text = stable_json_dumps(request_payload, indent=None)
        effective_reasoning_effort = str(request_payload.get("reasoning_effort", "")).strip()
        effective_thinking_type = ""
        thinking_payload = request_payload.get("thinking")
        if isinstance(thinking_payload, dict):
            effective_thinking_type = str(thinking_payload.get("type", "")).strip()
        try:
            for attempt in range(1, attempt_limit + 1):
                total_timeout_sec = _request_total_timeout_sec(self.connect_timeout_sec, self.read_timeout_sec)
                response: Any | None = None
                concurrency_slot = _acquire_llm_global_slot(url=url)
                concurrency_fields = concurrency_slot.log_fields()
                sleep_after_release_sec = 0.0
                started = time.perf_counter()
                self._progress(
                    "llm_attempt_start",
                    {
                        "metadata": metadata_payload,
                        "attempt": attempt,
                        "attempt_limit": attempt_limit,
                        "connect_timeout_sec": self.connect_timeout_sec,
                        "read_timeout_sec": self.read_timeout_sec,
                        "total_timeout_sec": total_timeout_sec,
                        "model": self.model,
                        "reasoning_effort": effective_reasoning_effort,
                        "thinking_type": effective_thinking_type,
                        "url": url,
                        "log_path": str(self.log_path) if self.log_path is not None else "",
                        **concurrency_fields,
                    },
                )
                try:
                    response = _post_with_total_timeout(
                        session,
                        url=url,
                        headers={
                            "Authorization": f"Bearer {self.api_key}",
                            "Content-Type": "application/json",
                        },
                        payload=request_payload,
                        timeout=_request_timeout(self.connect_timeout_sec, self.read_timeout_sec),
                    )
                    response.raise_for_status()
                    response_payload = response.json()
                    message = response_payload["choices"][0]["message"]
                    payload = json.loads(message["content"])
                    if not isinstance(payload, dict):
                        raise ValueError("LLM 返回结果必须是 JSON object。")
                    elapsed_sec = round(time.perf_counter() - started, 3)
                    cache_usage = _prompt_cache_usage(response_payload)
                    self._record(
                        {
                            "metadata": metadata_payload,
                            "attempt": attempt,
                            "attempt_limit": attempt_limit,
                            "status": "ok",
                            "elapsed_sec": elapsed_sec,
                            "connect_timeout_sec": self.connect_timeout_sec,
                            "read_timeout_sec": self.read_timeout_sec,
                            "total_timeout_sec": total_timeout_sec,
                            "model": self.model,
                            "reasoning_effort": effective_reasoning_effort,
                            "thinking_type": effective_thinking_type,
                            "url": url,
                            "messages": request_payload["messages"],
                            "request_body_text": request_body_text,
                            **concurrency_fields,
                            "response_status_code": _response_status_code(response),
                            "response_text": _response_text(response),
                            "reasoning_content": message.get("reasoning_content"),
                            "response": payload,
                            "cache_usage": cache_usage,
                            **cache_usage,
                            "will_retry": False,
                            "retries_remaining": attempt_limit - attempt,
                        }
                    )
                    self._progress(
                        "llm_attempt_ok",
                        {
                            "metadata": metadata_payload,
                            "attempt": attempt,
                            "attempt_limit": attempt_limit,
                            "elapsed_sec": elapsed_sec,
                            "connect_timeout_sec": self.connect_timeout_sec,
                            "read_timeout_sec": self.read_timeout_sec,
                            "total_timeout_sec": total_timeout_sec,
                            "model": self.model,
                            "reasoning_effort": effective_reasoning_effort,
                            "thinking_type": effective_thinking_type,
                            "url": url,
                            "log_path": str(self.log_path) if self.log_path is not None else "",
                            **concurrency_fields,
                            "response_status_code": _response_status_code(response),
                            "cache_usage": cache_usage,
                            **cache_usage,
                            "will_retry": False,
                            "retries_remaining": attempt_limit - attempt,
                        },
                    )
                    return payload
                except Exception as exc:  # noqa: BLE001
                    last_error = exc
                    elapsed_sec = round(time.perf_counter() - started, 3)
                    response = response or _error_response(exc)
                    retries_remaining = attempt_limit - attempt
                    will_retry = retries_remaining > 0
                    retry_after_sec = _response_retry_after_seconds(response)
                    retry_delay_sec = _retry_delay_seconds(attempt, response) if will_retry else 0.0
                    self._record(
                        {
                            "metadata": metadata_payload,
                            "attempt": attempt,
                            "attempt_limit": attempt_limit,
                            "status": "error",
                            "elapsed_sec": elapsed_sec,
                            "connect_timeout_sec": self.connect_timeout_sec,
                            "read_timeout_sec": self.read_timeout_sec,
                            "total_timeout_sec": total_timeout_sec,
                            "model": self.model,
                            "reasoning_effort": effective_reasoning_effort,
                            "thinking_type": effective_thinking_type,
                            "url": url,
                            "messages": request_payload["messages"],
                            "request_body_text": request_body_text,
                            **concurrency_fields,
                            "response_status_code": _response_status_code(response),
                            "response_text": _response_text(response),
                            "error": type(exc).__name__,
                            "detail": str(exc),
                            "will_retry": will_retry,
                            "retry_after_sec": retry_after_sec,
                            "retry_delay_sec": retry_delay_sec,
                            "retries_remaining": retries_remaining,
                        }
                    )
                    self._progress(
                        "llm_attempt_error",
                        {
                            "metadata": metadata_payload,
                            "attempt": attempt,
                            "attempt_limit": attempt_limit,
                            "elapsed_sec": elapsed_sec,
                            "connect_timeout_sec": self.connect_timeout_sec,
                            "read_timeout_sec": self.read_timeout_sec,
                            "total_timeout_sec": total_timeout_sec,
                            "model": self.model,
                            "reasoning_effort": effective_reasoning_effort,
                            "thinking_type": effective_thinking_type,
                            "url": url,
                            "log_path": str(self.log_path) if self.log_path is not None else "",
                            **concurrency_fields,
                            "response_status_code": _response_status_code(response),
                            "error_type": type(exc).__name__,
                            "error": str(exc),
                            "will_retry": will_retry,
                            "retry_after_sec": retry_after_sec,
                            "retry_delay_sec": retry_delay_sec,
                            "retries_remaining": retries_remaining,
                        },
                    )
                    if will_retry:
                        sleep_after_release_sec = retry_delay_sec
                finally:
                    concurrency_slot.release()
                if sleep_after_release_sec > 0:
                    time.sleep(sleep_after_release_sec)
            raise RuntimeError(f"generate_json failed after retries: {last_error}")
        finally:
            close = getattr(session, "close", None)
            if callable(close):
                close()


__all__ = ["OpenAICompatibleJsonClient", "build_no_proxy_session"]
