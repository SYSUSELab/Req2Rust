"""提供跨模块复用的 JSON 友好序列化工具。"""

from __future__ import annotations

from dataclasses import asdict, is_dataclass
from enum import Enum
import json
from typing import Any


def serialize_for_json(value: Any) -> Any:
    """把 dataclass / enum / tuple 递归转成 JSON 友好结构。"""
    if isinstance(value, Enum):
        return value.value
    if is_dataclass(value):
        return {key: serialize_for_json(item) for key, item in asdict(value).items()}
    if isinstance(value, tuple):
        return [serialize_for_json(item) for item in value]
    if isinstance(value, list):
        return [serialize_for_json(item) for item in value]
    if isinstance(value, dict):
        return {str(key): serialize_for_json(item) for key, item in value.items()}
    return value


def stable_json_dumps(value: Any, *, indent: int | None = 2) -> str:
    """把 prompt 载荷稳定渲染成 JSON 文本，保留 list 原始顺序。"""
    return json.dumps(
        serialize_for_json(value),
        ensure_ascii=False,
        indent=indent,
        sort_keys=True,
    )


__all__ = ["serialize_for_json", "stable_json_dumps"]
