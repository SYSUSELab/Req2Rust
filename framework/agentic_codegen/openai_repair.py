"""基于 OpenAI-compatible JSON 客户端执行本地 repair agent。"""

from __future__ import annotations

import json
import concurrent.futures
import re
import shlex
import shutil
import subprocess
import time
from pathlib import Path
from typing import Any

from framework.agentic_codegen.mini_swe import (
    MiniSweAgentRun,
    _append_run_trace,
    _snapshot_workspace,
    _utc_now,
    _write_workspace_diff,
)
from framework.agentic_codegen.prompts import STRICT_TEST_ISOLATION
from framework.io import OpenAICompatibleJsonClient
from framework.serialization import stable_json_dumps


_DEFAULT_OBSERVATION_CHARS = 16000
_DEFAULT_READ_LINES = 180
_MAX_READ_LINES = 600
_RG_TIMEOUT_SEC = 45.0

_SYSTEM_PROMPT = """你是本地 C++ 到 Rust repair agent。只能返回 JSON object。

你不能假装已经执行命令或读取文件；需要信息时输出 actions，由框架执行后返回 observation。
每轮 JSON schema：
{
  "summary": "本轮简短判断",
  "actions": [
    {"type": "read_file", "path": "src/lib.rs", "start_line": 1, "line_count": 120},
    {"type": "list_dir", "path": "."},
    {"type": "rg", "pattern": "symbol_name", "path": "."},
    {"type": "stat_path", "path": "src/lib.rs"},
    {"type": "list_tree", "path": ".", "max_entries": 80},
    {"type": "read_json", "path": "repair_progress.json"},
    {"type": "replace_text", "path": "src/lib.rs", "old": "exact text", "new": "replacement text"},
    {"type": "write_file", "path": "semantic_repair_trace.md", "content": "..."},
    {"type": "append_file", "path": "semantic_repair_trace.md", "content": "..."},
    {"type": "write_json", "path": "replacement_plan.agent_candidate.json", "content": {"schema_version": "..."}},
    {"type": "ensure_dir", "path": "c2rust_adapter"},
    {"type": "mkdir", "path": "c2rust_adapter"},
    {"type": "remove_file", "path": "stale_file.txt"},
    {"type": "copy_file", "src": "from.txt", "dst": "to.txt"},
    {"type": "move_file", "src": "from.txt", "dst": "to.txt"},
    {"type": "run_command", "command": ["python3", "-c", "print('ok')"], "timeout_sec": 30},
    {"type": "execute_command", "command": "python3 -c \"print('ok')\"", "timeout_sec": 30},
    {"type": "run_verify"},
    {"type": "run_replacement_self_check", "context_path": "/abs/path/replacement_plan_context.json"},
    {"type": "run_parallel_repair_plan", "plan_path": "/abs/path/repair_plan.json"},
    {"type": "finish", "status": "done|blocked", "message": "..."}
  ]
}

规则：
- 每轮至少给出一个 action。
- 修改文件优先用 replace_text；只有生成新文件或完整重写小文件时才用 write_file。
- 写入范围由框架严格控制：当前 Rust 项目、agent 输出目录、稳定 replacement 输入目录，以及任务显式放行的精确输出文件。
- ensure_dir/mkdir、remove_file、write_json、copy_file/move_file 的写入目标同样受写入范围控制；move_file 的 src 和 dst 都必须可写。
- run_command/execute_command 不使用 shell；command 可以是字符串或字符串数组，适合轻量查询和受控局部自检。
- run_verify 只会执行 agent context 中的 verify_commands.fast。
- run_replacement_self_check 只在 replacement plan context 提供 self_check 配置时可用；它会运行受控 replacement validation，并把 preflight/build/probe 诊断和 gate_failure_brief 返回给你。
- run_parallel_repair_plan 会读取 repair plan JSON，为每个 task 启动一个 repair subagent，并在所有 subagent 结束后返回 result/log/diff 路径。plan 校验失败会作为 observation 返回，请修正 plan 后重新调用。
- 认为任务完成时使用 finish；不要把完成 token 写进普通文件。
""" + STRICT_TEST_ISOLATION


class OpenAIRepairRunner:
    """使用抽取阶段同款 OpenAI-compatible 客户端驱动本地 JSON action loop。"""

    def __init__(
        self,
        *,
        client: OpenAICompatibleJsonClient,
        step_limit: int = 80,
        timeout_sec: float = 3600.0,
        observation_char_limit: int = _DEFAULT_OBSERVATION_CHARS,
    ) -> None:
        """保存 LLM 客户端和 repair loop 预算。"""
        self._client = client
        self._step_limit = max(1, int(step_limit))
        self._timeout_sec = float(timeout_sec)
        self._observation_char_limit = max(1000, int(observation_char_limit))
        self._sessions: dict[str, list[dict[str, Any]]] = {}

    def run(
        self,
        *,
        task: str,
        cwd: str | Path,
        output_dir: str | Path,
        name: str,
        env: dict[str, str] | None = None,
        allowed_write_paths: tuple[str | Path, ...] = (),
    ) -> MiniSweAgentRun:
        """执行一轮 OpenAI-compatible repair agent，并保存轨迹和 diff。"""
        del env
        task_text = str(task).strip()
        if not task_text:
            raise ValueError("OpenAI repair task 不能为空。")
        initial_messages: list[dict[str, Any]] = [{"role": "user", "content": _initial_user_prompt(task_text)}]
        result, messages = self._run_messages(
            task_text=task_text,
            cwd=cwd,
            output_dir=output_dir,
            name=name,
            allowed_write_paths=allowed_write_paths,
            messages=initial_messages,
            reused_session=False,
        )
        self._sessions[name] = messages
        return result

    def continue_run(
        self,
        *,
        task: str,
        cwd: str | Path,
        output_dir: str | Path,
        name: str,
        base_name: str,
        env: dict[str, str] | None = None,
        allowed_write_paths: tuple[str | Path, ...] = (),
    ) -> MiniSweAgentRun:
        """在已有 OpenAI-compatible agent 对话后追加一条用户消息继续运行。"""
        del env
        task_text = str(task).strip()
        if not task_text:
            raise ValueError("OpenAI repair continuation task 不能为空。")
        base_messages = self._sessions.get(str(base_name).strip())
        if not base_messages:
            return self.run(
                task=task_text,
                cwd=cwd,
                output_dir=output_dir,
                name=name,
                allowed_write_paths=allowed_write_paths,
            )
        messages = [dict(item) for item in base_messages]
        messages.append({"role": "user", "content": task_text})
        result, updated_messages = self._run_messages(
            task_text=task_text,
            cwd=cwd,
            output_dir=output_dir,
            name=name,
            allowed_write_paths=allowed_write_paths,
            messages=messages,
            reused_session=True,
        )
        self._sessions[str(base_name).strip()] = updated_messages
        self._sessions[name] = updated_messages
        return result

    def _run_messages(
        self,
        *,
        task_text: str,
        cwd: str | Path,
        output_dir: str | Path,
        name: str,
        allowed_write_paths: tuple[str | Path, ...],
        messages: list[dict[str, Any]],
        reused_session: bool,
    ) -> tuple[MiniSweAgentRun, list[dict[str, Any]]]:
        """执行一段已有 messages，并返回更新后的对话。"""
        workdir = Path(cwd).expanduser().resolve()
        if not workdir.is_dir():
            raise FileNotFoundError(f"OpenAI repair 工作目录不存在：{workdir}")
        log_dir = Path(output_dir).expanduser().resolve()
        log_dir.mkdir(parents=True, exist_ok=True)

        task_path = log_dir / f"{name}.task.md"
        trajectory_path = log_dir / f"{name}.trajectory.json"
        stdout_path = log_dir / f"{name}.stdout.log"
        stderr_path = log_dir / f"{name}.stderr.log"
        result_path = log_dir / f"{name}.result.json"
        workspace_diff_path = log_dir / f"{name}.workspace.diff"
        task_path.write_text(task_text + "\n", encoding="utf-8")

        before_snapshot = _snapshot_workspace(workdir)
        started_at = _utc_now()
        started_time = time.time()
        timed_out = False
        returncode = 1
        stdout_chunks: list[str] = []
        stderr_chunks: list[str] = []
        trajectory_messages: list[dict[str, Any]] = []
        steps: list[dict[str, Any]] = []
        write_roots = _write_roots(workdir, log_dir)
        extra_write_paths = _allowed_write_paths(allowed_write_paths)
        done_token = _done_token_from_task(task_text)
        try:
            for step in range(1, self._step_limit + 1):
                if self._timeout_sec > 0 and time.time() - started_time > self._timeout_sec:
                    raise TimeoutError(f"timeout_sec={self._timeout_sec}")
                response = self._client.generate_json_messages(
                    _SYSTEM_PROMPT,
                    messages,
                    metadata={"stage": "rust_openai_repair_agent", "name": name, "step": step},
                )
                actions = _normalize_actions(response)
                observations: list[dict[str, Any]] = []
                finish_status = ""
                finish_message = ""
                for action in actions:
                    observation = self._execute_action(
                        action,
                        cwd=workdir,
                        log_dir=log_dir,
                        write_roots=write_roots,
                        allowed_write_paths=extra_write_paths,
                        task_text=task_text,
                    )
                    observations.append(observation)
                    if observation.get("type") == "finish":
                        finish_status = str(observation.get("status", "")).strip()
                        finish_message = str(observation.get("message", "")).strip()
                step_payload = {"step": step, "response": response, "observations": observations}
                steps.append(step_payload)
                trajectory_messages.append({"role": "assistant", "content": stable_json_dumps(response, indent=None)})
                stdout_chunks.append(stable_json_dumps({"step": step, "observations": observations}, indent=None))
                messages.append({"role": "assistant", "content": stable_json_dumps(response, indent=None)})
                messages.append({"role": "user", "content": "执行结果 JSON：\n" + stable_json_dumps({"observations": observations}, indent=None)})
                if finish_status:
                    if finish_status in {"done", "complete", "completed", "submitted"}:
                        returncode = 0
                        if done_token:
                            stdout_chunks.append(done_token)
                    else:
                        returncode = 1
                    if finish_message:
                        stdout_chunks.append(finish_message)
                    break
            else:
                stderr_chunks.append(f"OpenAI repair agent 达到 step_limit={self._step_limit} 后仍未 finish。")
        except TimeoutError as exc:
            timed_out = True
            returncode = 124
            stderr_chunks.append(f"OpenAI repair agent 超时退出：{exc}")
        except Exception as exc:  # noqa: BLE001
            returncode = 127
            stderr_chunks.append(f"OpenAI repair agent 失败：{type(exc).__name__}: {exc}")

        finished_at = _utc_now()
        elapsed_sec = round(time.time() - started_time, 3)
        after_snapshot = _snapshot_workspace(workdir)
        _write_workspace_diff(workspace_diff_path, before_snapshot, after_snapshot)
        stdout_path.write_text("\n".join(stdout_chunks).rstrip() + "\n", encoding="utf-8")
        stderr_path.write_text("\n".join(stderr_chunks).rstrip() + ("\n" if stderr_chunks else ""), encoding="utf-8")
        trajectory_payload = {
            "info": {"exit_status": "Submitted" if returncode == 0 else "Incomplete"},
            "messages": trajectory_messages,
            "steps": steps,
        }
        trajectory_path.write_text(json.dumps(trajectory_payload, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        result = MiniSweAgentRun(
            task_path=task_path,
            trajectory_path=trajectory_path,
            stdout_path=stdout_path,
            stderr_path=stderr_path,
            result_path=result_path,
            workspace_diff_path=workspace_diff_path,
            cwd=workdir,
            started_at=started_at,
            finished_at=finished_at,
            elapsed_sec=elapsed_sec,
            returncode=returncode,
            command=("openai-compatible-repair-agent", name),
            timed_out=timed_out,
            message_count=len(messages),
            reused_session=reused_session,
        )
        result_path.write_text(
            json.dumps(result.to_dict(), ensure_ascii=False, indent=2, sort_keys=True) + "\n",
            encoding="utf-8",
        )
        _append_run_trace(log_dir / "swe_agent_trace.md", name, task_text, result)
        return result, messages

    def _execute_action(
        self,
        action: dict[str, Any],
        *,
        cwd: Path,
        log_dir: Path,
        write_roots: tuple[Path, ...],
        allowed_write_paths: tuple[Path, ...],
        task_text: str,
    ) -> dict[str, Any]:
        """执行单个 JSON action 并返回 observation。"""
        action_type = str(action.get("type") or action.get("action") or "").strip()
        if action_type == "read_file":
            return self._read_file(action, cwd=cwd)
        if action_type == "list_dir":
            return self._list_dir(action, cwd=cwd)
        if action_type == "rg":
            return self._rg(action, cwd=cwd)
        if action_type == "stat_path":
            return self._stat_path(action, cwd=cwd)
        if action_type == "list_tree":
            return self._list_tree(action, cwd=cwd)
        if action_type == "read_json":
            return self._read_json(action, cwd=cwd)
        if action_type == "replace_text":
            return self._replace_text(action, cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
        if action_type == "write_file":
            return self._write_file(action, cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths, append=False)
        if action_type == "append_file":
            return self._write_file(action, cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths, append=True)
        if action_type == "write_json":
            return self._write_json_action(action, cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
        if action_type in {"ensure_dir", "mkdir"}:
            return self._ensure_dir(action, cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths, action_type=action_type)
        if action_type == "remove_file":
            return self._remove_file(action, cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
        if action_type == "copy_file":
            return self._copy_file(action, cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
        if action_type == "move_file":
            return self._move_file(action, cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
        if action_type in {"run_command", "execute_command"}:
            return self._run_command(action, cwd=cwd, log_dir=log_dir, action_type=action_type)
        if action_type == "run_verify":
            return self._run_verify(action, cwd=cwd, log_dir=log_dir, task_text=task_text)
        if action_type == "run_replacement_self_check":
            return self._run_replacement_self_check(action, log_dir=log_dir, task_text=task_text)
        if action_type == "run_parallel_repair_plan":
            return self._run_parallel_repair_plan(
                action,
                cwd=cwd,
                log_dir=log_dir,
                write_roots=write_roots,
                allowed_write_paths=allowed_write_paths,
                task_text=task_text,
            )
        if action_type == "finish":
            return {
                "type": "finish",
                "ok": True,
                "status": str(action.get("status", "done")).strip() or "done",
                "message": str(action.get("message", "")).strip(),
            }
        return {"type": action_type or "unknown", "ok": False, "error": f"未知 action type：{action_type or '<empty>'}"}

    def _run_parallel_repair_plan(
        self,
        action: dict[str, Any],
        *,
        cwd: Path,
        log_dir: Path,
        write_roots: tuple[Path, ...],
        allowed_write_paths: tuple[Path, ...],
        task_text: str,
    ) -> dict[str, Any]:
        """按 repair plan 并行启动子 repair agent。"""
        try:
            plan_path = _resolve_write_path(action.get("plan_path"), cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
        except ValueError as exc:
            return _forbidden_write_observation("run_parallel_repair_plan", exc, write_roots, allowed_write_paths)
        try:
            plan = json.loads(plan_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            return {
                "type": "run_parallel_repair_plan",
                "ok": False,
                "plan_path": str(plan_path),
                "error": f"repair plan JSON invalid: {type(exc).__name__}: {exc}",
            }
        diagnostics = _repair_plan_diagnostics(plan)
        if diagnostics:
            return {
                "type": "run_parallel_repair_plan",
                "ok": False,
                "plan_path": str(plan_path),
                "diagnostics": diagnostics,
                "repair_hint": "Fix the repair plan JSON in the same conversation, then call run_parallel_repair_plan again.",
            }
        context_path = _agent_context_path(task_text, action.get("context_path"))
        tasks = [item for item in plan.get("tasks", []) if isinstance(item, dict)]
        max_workers = max(1, min(_optional_positive_int(action.get("max_workers"), default=len(tasks)) or len(tasks), len(tasks)))
        subagent_dir = log_dir / "parallel_repair_subagents" / plan_path.stem
        subagent_dir.mkdir(parents=True, exist_ok=True)

        def run_one(index: int, task_item: dict[str, Any]) -> dict[str, Any]:
            task_id = _safe_task_id(str(task_item.get("task_id", "")).strip() or f"task_{index:03d}")
            name = f"subrepair_{plan_path.stem}_{index:03d}_{task_id}"
            subtask = _build_subrepair_task(
                task_item=task_item,
                context_path=context_path,
                plan_path=plan_path,
                done_token=_done_token_from_task(task_text),
            )
            try:
                result, _messages = self._run_messages(
                    task_text=subtask,
                    cwd=cwd,
                    output_dir=subagent_dir,
                    name=name,
                    allowed_write_paths=allowed_write_paths,
                    messages=[{"role": "user", "content": _initial_user_prompt(subtask)}],
                    reused_session=False,
                )
                payload = result.to_dict()
                summary_text = _last_response_summary(result.trajectory_path)
                if summary_text:
                    payload["summary"] = summary_text
            except Exception as exc:  # noqa: BLE001
                payload = {
                    "returncode": 127,
                    "error_type": type(exc).__name__,
                    "error": str(exc),
                    "task_id": task_id,
                }
            payload["task_id"] = task_id
            payload["qids"] = _string_list(task_item.get("qids"))
            payload["target_files"] = _string_list(task_item.get("target_files") or task_item.get("files"))
            return payload

        if max_workers == 1:
            runs = [run_one(index, item) for index, item in enumerate(tasks, start=1)]
        else:
            with concurrent.futures.ThreadPoolExecutor(max_workers=max_workers) as executor:
                futures = [executor.submit(run_one, index, item) for index, item in enumerate(tasks, start=1)]
                runs = [future.result() for future in futures]
        summary_path = subagent_dir / f"{plan_path.stem}.parallel_summary.json"
        subagent_summaries = [
            {
                "task_id": str(item.get("task_id", "")).strip(),
                "returncode": item.get("returncode"),
                "summary": str(item.get("summary", "")).strip(),
            }
            for item in runs
        ]
        summary = {
            "schema_version": "parallel_repair_plan_result_v1",
            "plan_path": str(plan_path),
            "subagent_dir": str(subagent_dir),
            "task_count": len(tasks),
            "max_workers": max_workers,
            "subagent_summaries": subagent_summaries,
            "runs": runs,
        }
        summary_path.write_text(json.dumps(summary, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        return {
            "type": "run_parallel_repair_plan",
            "ok": True,
            "plan_path": str(plan_path),
            "summary_path": str(summary_path),
            "message": "all sub repair agents finished",
            "task_count": len(tasks),
            "subagent_summaries": subagent_summaries,
            "runs": runs,
        }

    def _read_file(self, action: dict[str, Any], *, cwd: Path) -> dict[str, Any]:
        """读取文本文件片段。"""
        path = _resolve_path(action.get("path"), cwd=cwd)
        if not path.is_file():
            return {"type": "read_file", "ok": False, "path": str(path), "error": "file not found"}
        try:
            lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
        except OSError as exc:
            return {"type": "read_file", "ok": False, "path": str(path), "error": str(exc)}
        start_line = max(1, _int_value(action.get("start_line"), 1))
        line_count = min(_MAX_READ_LINES, max(1, _int_value(action.get("line_count"), _DEFAULT_READ_LINES)))
        selected = lines[start_line - 1 : start_line - 1 + line_count]
        text = "\n".join(f"{line_no}: {line}" for line_no, line in enumerate(selected, start=start_line))
        return {
            "type": "read_file",
            "ok": True,
            "path": str(path),
            "start_line": start_line,
            "line_count": len(selected),
            "total_lines": len(lines),
            "content": _trim_text(text, self._observation_char_limit),
        }

    def _list_dir(self, action: dict[str, Any], *, cwd: Path) -> dict[str, Any]:
        """列出目录内容。"""
        path = _resolve_path(action.get("path") or ".", cwd=cwd)
        if not path.is_dir():
            return {"type": "list_dir", "ok": False, "path": str(path), "error": "directory not found"}
        try:
            entries = [item.name + ("/" if item.is_dir() else "") for item in sorted(path.iterdir(), key=lambda value: value.name)[:200]]
        except OSError as exc:
            return {"type": "list_dir", "ok": False, "path": str(path), "error": str(exc)}
        return {"type": "list_dir", "ok": True, "path": str(path), "entries": entries}

    def _rg(self, action: dict[str, Any], *, cwd: Path) -> dict[str, Any]:
        """执行受限 rg 检索。"""
        pattern = str(action.get("pattern", "")).strip()
        if not pattern:
            return {"type": "rg", "ok": False, "error": "pattern 不能为空"}
        path = _resolve_path(action.get("path") or ".", cwd=cwd)
        command = ["rg", "-n", "--hidden", "--glob", "!target", "--", pattern, str(path)]
        try:
            completed = subprocess.run(
                command,
                cwd=cwd,
                capture_output=True,
                text=True,
                check=False,
                timeout=_RG_TIMEOUT_SEC,
            )
        except Exception as exc:  # noqa: BLE001
            return {"type": "rg", "ok": False, "command": command, "error": str(exc)}
        return {
            "type": "rg",
            "ok": completed.returncode in {0, 1},
            "returncode": completed.returncode,
            "command": command,
            "stdout": _trim_text(completed.stdout, self._observation_char_limit),
            "stderr": _trim_text(completed.stderr, self._observation_char_limit // 2),
        }

    def _stat_path(self, action: dict[str, Any], *, cwd: Path) -> dict[str, Any]:
        """返回路径类型和基础元数据。"""
        path = _resolve_path(action.get("path") or ".", cwd=cwd)
        exists = path.exists()
        payload: dict[str, Any] = {
            "type": "stat_path",
            "ok": True,
            "path": str(path),
            "exists": exists,
            "is_file": path.is_file(),
            "is_dir": path.is_dir(),
            "is_symlink": path.is_symlink(),
        }
        if exists:
            try:
                stat_result = path.stat()
            except OSError as exc:
                payload.update({"ok": False, "error": str(exc)})
            else:
                payload.update({"size": stat_result.st_size, "mode": oct(stat_result.st_mode & 0o777)})
        return payload

    def _list_tree(self, action: dict[str, Any], *, cwd: Path) -> dict[str, Any]:
        """递归列出目录树的一小段。"""
        path = _resolve_path(action.get("path") or ".", cwd=cwd)
        if not path.is_dir():
            return {"type": "list_tree", "ok": False, "path": str(path), "error": "directory not found"}
        max_entries = max(1, min(500, _int_value(action.get("max_entries"), 120)))
        entries: list[str] = []
        try:
            for item in sorted(path.rglob("*"), key=lambda value: str(value.relative_to(path))):
                rel = str(item.relative_to(path))
                entries.append(rel + ("/" if item.is_dir() else ""))
                if len(entries) >= max_entries:
                    break
        except OSError as exc:
            return {"type": "list_tree", "ok": False, "path": str(path), "error": str(exc)}
        return {"type": "list_tree", "ok": True, "path": str(path), "entries": entries, "truncated": len(entries) >= max_entries}

    def _read_json(self, action: dict[str, Any], *, cwd: Path) -> dict[str, Any]:
        """读取 JSON 文件；大对象默认摘要，支持 JSON pointer 和 list 分页。"""
        path = _resolve_path(action.get("path"), cwd=cwd)
        if not path.is_file():
            return {"type": "read_json", "ok": False, "path": str(path), "error": "file not found"}
        try:
            payload = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            return {"type": "read_json", "ok": False, "path": str(path), "error": str(exc)}
        pointer = str(action.get("pointer") or "").strip()
        selected = payload
        if pointer:
            try:
                selected = _resolve_json_pointer(payload, pointer)
            except (KeyError, IndexError, TypeError, ValueError) as exc:
                return {"type": "read_json", "ok": False, "path": str(path), "pointer": pointer, "error": str(exc)}

        offset = max(0, _int_value(action.get("offset"), 0))
        limit = _optional_positive_int(action.get("limit"), default=None)
        if isinstance(selected, list) and (limit is not None or offset > 0):
            total_items = len(selected)
            limit_value = limit if limit is not None else min(len(selected), 100)
            selected_page = selected[offset : offset + limit_value]
            response = {
                "type": "read_json",
                "ok": True,
                "path": str(path),
                "pointer": pointer,
                "offset": offset,
                "limit": limit_value,
                "total_items": total_items,
            }
            serialized_page = stable_json_dumps(selected_page, indent=None)
            if len(serialized_page) <= self._observation_char_limit:
                response["content"] = selected_page
                return response
            response.update(
                {
                    "content_truncated": True,
                    "summary": _json_value_summary(selected_page),
                    "content_preview": _trim_text(serialized_page, self._observation_char_limit),
                    "read_more": {
                        "hint": "This page is still too large. Retry with the same pointer and a smaller limit.",
                        "example": {"type": "read_json", "path": str(path), "pointer": pointer, "offset": offset, "limit": max(1, min(50, limit_value // 2 or 1))},
                    },
                }
            )
            return response

        serialized = stable_json_dumps(selected, indent=None)
        if len(serialized) <= self._observation_char_limit:
            response = {"type": "read_json", "ok": True, "path": str(path), "content": selected}
            if pointer:
                response["pointer"] = pointer
            return response
        response = {
            "type": "read_json",
            "ok": True,
            "path": str(path),
            "content_truncated": True,
            "summary": _json_value_summary(selected),
            "content_preview": _trim_text(serialized, self._observation_char_limit),
            "read_more": {
                "hint": "Use read_json with pointer plus offset/limit for list nodes, or pointer for a smaller object.",
                "example": {"type": "read_json", "path": str(path), "pointer": "/items", "offset": 0, "limit": 50},
            },
        }
        if pointer:
            response["pointer"] = pointer
        if isinstance(selected, dict):
            response["top_level_keys"] = list(selected.keys())[:80]
        return response

    def _replace_text(
        self,
        action: dict[str, Any],
        *,
        cwd: Path,
        write_roots: tuple[Path, ...],
        allowed_write_paths: tuple[Path, ...],
    ) -> dict[str, Any]:
        """按 exact old/new 替换文本。"""
        try:
            path = _resolve_write_path(action.get("path"), cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
        except ValueError as exc:
            return _forbidden_write_observation("replace_text", exc, write_roots, allowed_write_paths)
        old = str(action.get("old", ""))
        new = str(action.get("new", ""))
        if not old:
            return {"type": "replace_text", "ok": False, "path": str(path), "error": "old 不能为空"}
        try:
            text = path.read_text(encoding="utf-8")
        except OSError as exc:
            return {"type": "replace_text", "ok": False, "path": str(path), "error": str(exc)}
        occurrence_count = text.count(old)
        if occurrence_count == 0:
            return {"type": "replace_text", "ok": False, "path": str(path), "error": "old text not found"}
        allow_multiple = bool(action.get("allow_multiple", False))
        if occurrence_count > 1 and not allow_multiple:
            return {
                "type": "replace_text",
                "ok": False,
                "path": str(path),
                "error": f"old text matched {occurrence_count} times; set allow_multiple=true only if intentional",
            }
        updated = text.replace(old, new) if allow_multiple else text.replace(old, new, 1)
        path.write_text(updated, encoding="utf-8")
        return {"type": "replace_text", "ok": True, "path": str(path), "replacements": occurrence_count if allow_multiple else 1}

    def _write_file(
        self,
        action: dict[str, Any],
        *,
        cwd: Path,
        write_roots: tuple[Path, ...],
        allowed_write_paths: tuple[Path, ...],
        append: bool,
    ) -> dict[str, Any]:
        """写入或追加文本文件。"""
        action_type = "append_file" if append else "write_file"
        try:
            path = _resolve_write_path(action.get("path"), cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
        except ValueError as exc:
            return _forbidden_write_observation(action_type, exc, write_roots, allowed_write_paths)
        if "content" not in action or action.get("content") is None:
            return {
                "type": action_type,
                "ok": False,
                "path": str(path),
                "error": "content 字段必填；如果确实要写空文件，也必须显式传 content=\"\"。",
            }
        content = str(action.get("content", ""))
        path.parent.mkdir(parents=True, exist_ok=True)
        try:
            if append:
                with path.open("a", encoding="utf-8") as handle:
                    handle.write(content)
            else:
                path.write_text(content, encoding="utf-8")
        except OSError as exc:
            return {"type": action_type, "ok": False, "path": str(path), "error": str(exc)}
        return {"type": action_type, "ok": True, "path": str(path), "bytes": len(content.encode("utf-8"))}

    def _write_json_action(
        self,
        action: dict[str, Any],
        *,
        cwd: Path,
        write_roots: tuple[Path, ...],
        allowed_write_paths: tuple[Path, ...],
    ) -> dict[str, Any]:
        """把 JSON content 写入文件。"""
        try:
            path = _resolve_write_path(action.get("path"), cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
        except ValueError as exc:
            return _forbidden_write_observation("write_json", exc, write_roots, allowed_write_paths)
        if "content" not in action or action.get("content") is None:
            return {"type": "write_json", "ok": False, "path": str(path), "error": "content 字段必填。"}
        try:
            content = json.dumps(action.get("content"), ensure_ascii=False, indent=2, sort_keys=True) + "\n"
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")
        except (TypeError, OSError) as exc:
            return {"type": "write_json", "ok": False, "path": str(path), "error": str(exc)}
        return {"type": "write_json", "ok": True, "path": str(path), "bytes": len(content.encode("utf-8"))}

    def _ensure_dir(
        self,
        action: dict[str, Any],
        *,
        cwd: Path,
        write_roots: tuple[Path, ...],
        allowed_write_paths: tuple[Path, ...],
        action_type: str,
    ) -> dict[str, Any]:
        """创建目录，mkdir 是 ensure_dir 的兼容别名。"""
        try:
            path = _resolve_write_path(action.get("path"), cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
        except ValueError as exc:
            return _forbidden_write_observation(action_type, exc, write_roots, allowed_write_paths)
        try:
            path.mkdir(parents=bool(action.get("parents", True)), exist_ok=bool(action.get("exist_ok", True)))
        except OSError as exc:
            return {"type": action_type, "ok": False, "path": str(path), "error": str(exc)}
        return {"type": action_type, "ok": True, "path": str(path), "is_dir": path.is_dir()}

    def _remove_file(
        self,
        action: dict[str, Any],
        *,
        cwd: Path,
        write_roots: tuple[Path, ...],
        allowed_write_paths: tuple[Path, ...],
    ) -> dict[str, Any]:
        """删除普通文件或符号链接。"""
        try:
            path = _resolve_write_path(action.get("path"), cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
        except ValueError as exc:
            return _forbidden_write_observation("remove_file", exc, write_roots, allowed_write_paths)
        if not path.exists() and not path.is_symlink():
            return {"type": "remove_file", "ok": True, "path": str(path), "removed": False}
        if path.is_dir():
            return {"type": "remove_file", "ok": False, "path": str(path), "error": "path is a directory"}
        try:
            path.unlink()
        except OSError as exc:
            return {"type": "remove_file", "ok": False, "path": str(path), "error": str(exc)}
        return {"type": "remove_file", "ok": True, "path": str(path), "removed": True}

    def _copy_file(
        self,
        action: dict[str, Any],
        *,
        cwd: Path,
        write_roots: tuple[Path, ...],
        allowed_write_paths: tuple[Path, ...],
    ) -> dict[str, Any]:
        """复制普通文件到受控写入目标。"""
        src = _resolve_path(action.get("src") or action.get("source"), cwd=cwd)
        try:
            dst = _resolve_write_path(action.get("dst") or action.get("dest") or action.get("target"), cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
        except ValueError as exc:
            return _forbidden_write_observation("copy_file", exc, write_roots, allowed_write_paths)
        if not src.is_file():
            return {"type": "copy_file", "ok": False, "src": str(src), "dst": str(dst), "error": "src file not found"}
        try:
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, dst)
        except OSError as exc:
            return {"type": "copy_file", "ok": False, "src": str(src), "dst": str(dst), "error": str(exc)}
        return {"type": "copy_file", "ok": True, "src": str(src), "dst": str(dst), "bytes": dst.stat().st_size}

    def _move_file(
        self,
        action: dict[str, Any],
        *,
        cwd: Path,
        write_roots: tuple[Path, ...],
        allowed_write_paths: tuple[Path, ...],
    ) -> dict[str, Any]:
        """移动普通文件，源和目标都必须在可写范围内。"""
        try:
            src = _resolve_write_path(action.get("src") or action.get("source"), cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
            dst = _resolve_write_path(action.get("dst") or action.get("dest") or action.get("target"), cwd=cwd, write_roots=write_roots, allowed_write_paths=allowed_write_paths)
        except ValueError as exc:
            return _forbidden_write_observation("move_file", exc, write_roots, allowed_write_paths)
        if not src.is_file():
            return {"type": "move_file", "ok": False, "src": str(src), "dst": str(dst), "error": "src file not found"}
        try:
            dst.parent.mkdir(parents=True, exist_ok=True)
            src.replace(dst)
        except OSError as exc:
            return {"type": "move_file", "ok": False, "src": str(src), "dst": str(dst), "error": str(exc)}
        return {"type": "move_file", "ok": True, "src": str(src), "dst": str(dst)}

    def _run_command(self, action: dict[str, Any], *, cwd: Path, log_dir: Path, action_type: str) -> dict[str, Any]:
        """执行不经 shell 的轻量命令。"""
        command = _command_args(action.get("command", action.get("cmd")))
        if not command:
            return {"type": action_type, "ok": False, "error": "command 不能为空"}
        timeout_sec = max(1.0, min(300.0, float(action.get("timeout_sec") or 60.0)))
        try:
            completed = subprocess.run(
                command,
                cwd=cwd,
                capture_output=True,
                text=True,
                check=False,
                timeout=timeout_sec,
            )
        except Exception as exc:  # noqa: BLE001
            return {"type": action_type, "ok": False, "command": command, "error": str(exc)}
        command_log = log_dir / f"openai_repair_{action_type}.log"
        command_log.write_text(
            "COMMAND: " + json.dumps(command, ensure_ascii=False) + "\n\nSTDOUT:\n"
            + completed.stdout
            + "\n\nSTDERR:\n"
            + completed.stderr,
            encoding="utf-8",
        )
        return {
            "type": action_type,
            "ok": completed.returncode == 0,
            "returncode": completed.returncode,
            "command": command,
            "log_path": str(command_log),
            "stdout": _trim_text(completed.stdout, self._observation_char_limit),
            "stderr": _trim_text(completed.stderr, self._observation_char_limit),
        }

    def _run_verify(self, action: dict[str, Any], *, cwd: Path, log_dir: Path, task_text: str) -> dict[str, Any]:
        """运行 agent context 中的 fast 验证命令。"""
        context_path = _agent_context_path(task_text, action.get("context_path"))
        if context_path is None or not context_path.is_file():
            return {"type": "run_verify", "ok": False, "error": "agent context not found"}
        try:
            context = json.loads(context_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            return {"type": "run_verify", "ok": False, "context_path": str(context_path), "error": str(exc)}
        verify = context.get("verify_commands") if isinstance(context, dict) else {}
        command = verify.get("fast") if isinstance(verify, dict) else None
        if not isinstance(command, list) or not all(isinstance(part, str) for part in command):
            return {"type": "run_verify", "ok": False, "context_path": str(context_path), "error": "verify_commands.fast missing"}
        timeout_sec = max(1.0, float(action.get("timeout_sec") or 900.0))
        try:
            completed = subprocess.run(
                command,
                cwd=cwd,
                capture_output=True,
                text=True,
                check=False,
                timeout=timeout_sec,
            )
        except Exception as exc:  # noqa: BLE001
            return {"type": "run_verify", "ok": False, "command": command, "error": str(exc)}
        verify_log = log_dir / "openai_repair_verify.log"
        verify_log.write_text(
            "COMMAND: " + json.dumps(command, ensure_ascii=False) + "\n\nSTDOUT:\n"
            + completed.stdout
            + "\n\nSTDERR:\n"
            + completed.stderr,
            encoding="utf-8",
        )
        return {
            "type": "run_verify",
            "ok": completed.returncode == 0,
            "returncode": completed.returncode,
            "command": command,
            "log_path": str(verify_log),
            "stdout": _trim_text(completed.stdout, self._observation_char_limit),
            "stderr": _trim_text(completed.stderr, self._observation_char_limit),
        }

    def _run_replacement_self_check(self, action: dict[str, Any], *, log_dir: Path, task_text: str) -> dict[str, Any]:
        """运行受控 replacement validation，把真实 gate 反馈给 agent。"""
        context_path = _agent_context_path(task_text, action.get("context_path"))
        if context_path is None or not context_path.is_file():
            return {"type": "run_replacement_self_check", "ok": False, "error": "replacement plan context not found"}
        try:
            context = json.loads(context_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            return {"type": "run_replacement_self_check", "ok": False, "context_path": str(context_path), "error": str(exc)}
        if not isinstance(context, dict):
            return {"type": "run_replacement_self_check", "ok": False, "context_path": str(context_path), "error": "context must be a JSON object"}
        paths = context.get("paths")
        self_check = context.get("self_check")
        if not isinstance(paths, dict) or not isinstance(self_check, dict):
            return {
                "type": "run_replacement_self_check",
                "ok": False,
                "context_path": str(context_path),
                "error": "context.paths and context.self_check are required",
            }
        allowed_candidate = _self_check_path(self_check.get("candidate_path") or paths.get("candidate_output_path"))
        requested_candidate = _self_check_path(action.get("candidate_path") or allowed_candidate)
        if allowed_candidate is None or requested_candidate is None:
            return {"type": "run_replacement_self_check", "ok": False, "context_path": str(context_path), "error": "self_check.candidate_path is required"}
        if requested_candidate != allowed_candidate:
            return {
                "type": "run_replacement_self_check",
                "ok": False,
                "context_path": str(context_path),
                "candidate_path": str(requested_candidate),
                "error": f"candidate_path must match context self_check candidate: {allowed_candidate}",
            }
        rendered_root = _self_check_path(paths.get("rendered_root"))
        ohos_root = _self_check_path(paths.get("ohos_source_root"))
        ohos_out_dir = _self_check_path(paths.get("ohos_out_dir"))
        if rendered_root is None or ohos_root is None or ohos_out_dir is None:
            return {
                "type": "run_replacement_self_check",
                "ok": False,
                "context_path": str(context_path),
                "error": "paths.rendered_root, paths.ohos_source_root and paths.ohos_out_dir are required",
            }
        output_root = _self_check_path(self_check.get("output_dir")) or (log_dir / "replacement_self_checks").resolve()
        try:
            output_root.relative_to(log_dir)
        except ValueError:
            try:
                output_root.relative_to(log_dir.parent)
            except ValueError:
                return {
                    "type": "run_replacement_self_check",
                    "ok": False,
                    "context_path": str(context_path),
                    "output_dir": str(output_root),
                    "error": "self_check.output_dir must be under agent output directory",
                }
        check_dir = _next_self_check_dir(output_root)
        try:
            from scripts.run_ohos_replacement_validation_e2e import run_replacement_validation

            result = run_replacement_validation(
                candidate_path=requested_candidate,
                rendered_artifact_root=rendered_root,
                output_dir=check_dir,
                ohos_root=ohos_root,
                ohos_out_dir=ohos_out_dir,
                run_behavior=bool(self_check.get("run_behavior", False)),
                max_consumers=max(1, _int_value(self_check.get("max_consumers"), 2)),
                lock_timeout_seconds=max(0.0, _float_value(self_check.get("lock_timeout_seconds"), 3600.0)),
                ninja_timeout_seconds=max(1.0, _float_value(self_check.get("ninja_timeout_seconds"), 900.0)),
                progress_interval_seconds=max(1.0, _float_value(self_check.get("progress_interval_seconds"), 600.0)),
                ninja_jobs=_optional_positive_int(self_check.get("ninja_jobs"), default=64),
                ninja_load_limit=_optional_positive_float(self_check.get("ninja_load_limit"), default=120.0),
            )
        except Exception as exc:  # noqa: BLE001
            return {
                "type": "run_replacement_self_check",
                "ok": False,
                "context_path": str(context_path),
                "candidate_path": str(requested_candidate),
                "output_dir": str(check_dir),
                "error": f"{type(exc).__name__}: {exc}",
            }
        summary = result.get("summary") if isinstance(result.get("summary"), dict) else {}
        preflight = result.get("replacement_preflight") if isinstance(result.get("replacement_preflight"), dict) else {}
        build_gate = result.get("build_replacement_gate") if isinstance(result.get("build_replacement_gate"), dict) else {}
        behavior_gate = result.get("behavior_equivalence_gate") if isinstance(result.get("behavior_equivalence_gate"), dict) else {}
        brief_path = check_dir / "gate_failure_brief.md"
        return {
            "type": "run_replacement_self_check",
            "ok": True,
            "context_path": str(context_path),
            "candidate_path": str(requested_candidate),
            "output_dir": str(check_dir),
            "accepted": bool(summary.get("accepted")),
            "build_accepted": bool(build_gate.get("accepted")),
            "final_status": str(summary.get("final_status", "")),
            "replacement_preflight_status": str(preflight.get("status", "")),
            "build_replacement_gate_status": str(build_gate.get("status", "")),
            "behavior_equivalence_gate_status": str(behavior_gate.get("status", "")),
            "summary_path": str(check_dir / "summary.json"),
            "replacement_preflight_path": str(check_dir / "replacement_preflight.json"),
            "build_replacement_gate_path": str(check_dir / "build_replacement_gate.json"),
            "behavior_equivalence_gate_path": str(check_dir / "behavior_equivalence_gate.json"),
            "gate_failure_brief_path": str(brief_path),
            "repair_agent_context_path": str(check_dir / "repair_agent_context.json"),
            "repair_agent_task_path": str(check_dir / "repair_agent_task.md"),
            "diagnostics": _collect_gate_diagnostics(preflight, build_gate, behavior_gate),
            "gate_failure_brief": _read_trimmed_file(brief_path, self._observation_char_limit),
        }


def _initial_user_prompt(task: str) -> str:
    """把原任务包装成 JSON action loop 的首轮输入。"""
    return (
        "下面是原 repair/audit 任务。先读取其中列出的 context、日志和源码路径；"
        "需要框架执行读取、搜索、写文件或验证时，按 system JSON schema 输出 actions。\n\n"
        + task
    )


def _normalize_actions(response: dict[str, Any]) -> list[dict[str, Any]]:
    """从 LLM JSON 中提取 action 列表。"""
    raw_actions = response.get("actions")
    if raw_actions is None and isinstance(response.get("action"), dict):
        raw_actions = [response["action"]]
    if not isinstance(raw_actions, list):
        return [{"type": "invalid", "error": "response.actions 必须是 array"}]
    actions = [item for item in raw_actions if isinstance(item, dict)]
    return actions or [{"type": "invalid", "error": "response.actions 没有 object action"}]


def _last_response_summary(trajectory_path: Path) -> str:
    """从 repair trajectory 中提取最后一轮 assistant summary。"""
    try:
        payload = json.loads(trajectory_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return ""
    steps = payload.get("steps")
    if not isinstance(steps, list):
        return ""
    for step in reversed(steps):
        if not isinstance(step, dict):
            continue
        response = step.get("response")
        if not isinstance(response, dict):
            continue
        summary = str(response.get("summary", "")).strip()
        if summary:
            return summary
    return ""


def _resolve_path(value: object, *, cwd: Path) -> Path:
    """解析读路径，允许绝对路径和相对当前工作目录路径。"""
    text = str(value or ".").strip()
    path = Path(text).expanduser()
    if not path.is_absolute():
        path = cwd / path
    return path.resolve()


def _resolve_write_path(value: object, *, cwd: Path, write_roots: tuple[Path, ...], allowed_write_paths: tuple[Path, ...]) -> Path:
    """解析写路径并校验在允许写入根内。"""
    path = _resolve_path(value, cwd=cwd)
    if path not in allowed_write_paths and not _is_under_any(path, write_roots):
        allowed = ", ".join(str(root) for root in write_roots)
        allowed_files = ", ".join(str(item) for item in allowed_write_paths)
        allowed_detail = f"allowed_roots={allowed}"
        if allowed_files:
            allowed_detail += f"；allowed_files={allowed_files}"
        raise ValueError(f"写路径不在允许范围内：{path}；{allowed_detail}")
    return path


def _forbidden_write_observation(
    action_type: str,
    exc: ValueError,
    write_roots: tuple[Path, ...],
    allowed_write_paths: tuple[Path, ...],
) -> dict[str, Any]:
    """把越界写入错误转成 agent 可见 observation，允许同轮修正。"""
    return {
        "type": action_type,
        "ok": False,
        "error_type": "forbidden_write_path",
        "error": str(exc),
        "allowed_write_roots": [str(root) for root in write_roots],
        "allowed_write_paths": [str(path) for path in allowed_write_paths],
        "repair_hint": "不要修改 OHOS 原始源码、需求或 RDS；请改 Rust rendered_artifacts、c2rust_adapter 或稳定 replacement candidate 输入。",
    }


def _write_roots(cwd: Path, log_dir: Path) -> tuple[Path, ...]:
    """生成 OpenAI repair agent 的写入白名单根。"""
    roots = [
        cwd.resolve(),
        log_dir.resolve(),
        (log_dir.resolve().parent / "replacement_inputs").resolve(),
    ]
    deduped: list[Path] = []
    for root in roots:
        if root not in deduped:
            deduped.append(root)
    return tuple(deduped)


def _allowed_write_paths(paths: tuple[str | Path, ...]) -> tuple[Path, ...]:
    """标准化本次任务额外放行的精确写入文件。"""
    deduped: list[Path] = []
    for path in paths:
        resolved = Path(path).expanduser().resolve()
        if resolved not in deduped:
            deduped.append(resolved)
    return tuple(deduped)


def _is_under_any(path: Path, roots: tuple[Path, ...]) -> bool:
    """判断路径是否位于任一允许根下。"""
    for root in roots:
        try:
            path.resolve().relative_to(root.resolve())
            return True
        except ValueError:
            continue
    return False


def _trim_text(text: str, limit: int) -> str:
    """裁剪 observation 文本，避免后续轮上下文失控。"""
    if len(text) <= limit:
        return text
    head = text[: limit // 2]
    tail = text[-limit // 2 :]
    return head + "\n...[truncated]...\n" + tail


def _resolve_json_pointer(payload: Any, pointer: str) -> Any:
    """按 JSON pointer 读取子树。"""
    if pointer in {"", "/"}:
        return payload
    if not pointer.startswith("/"):
        raise ValueError("JSON pointer must start with '/'")
    current = payload
    for raw_part in pointer.split("/")[1:]:
        part = raw_part.replace("~1", "/").replace("~0", "~")
        if isinstance(current, dict):
            if part not in current:
                raise KeyError(f"JSON pointer key not found: {part}")
            current = current[part]
            continue
        if isinstance(current, list):
            current = current[int(part)]
            continue
        raise TypeError(f"JSON pointer cannot descend into {type(current).__name__}")
    return current


def _json_value_summary(value: Any) -> Any:
    """生成 JSON 结构摘要，保留导航信息但不回灌大内容。"""
    if isinstance(value, dict):
        summary: dict[str, Any] = {}
        for key, child in value.items():
            if isinstance(child, list):
                summary[key] = {
                    "type": "list",
                    "length": len(child),
                    "sample": [_json_scalar_preview(item) for item in child[:3]],
                }
            elif isinstance(child, dict):
                summary[key] = {"type": "object", "key_count": len(child), "keys": list(child.keys())[:20]}
            else:
                summary[key] = {"type": type(child).__name__, "value": _json_scalar_preview(child)}
        return summary
    if isinstance(value, list):
        return {"type": "list", "length": len(value), "sample": [_json_scalar_preview(item) for item in value[:5]]}
    return {"type": type(value).__name__, "value": _json_scalar_preview(value)}


def _json_scalar_preview(value: Any) -> Any:
    """返回短预览；对象/数组只暴露结构和常用定位字段。"""
    if isinstance(value, dict):
        preview: dict[str, Any] = {"type": "object", "key_count": len(value), "keys": list(value.keys())[:10]}
        for key in ("id", "file", "function", "status", "classification", "verdict", "schema_version"):
            if key in value:
                preview[key] = value.get(key)
        return preview
    if isinstance(value, list):
        return {"type": "list", "length": len(value)}
    if isinstance(value, str):
        return _trim_text(value, 240)
    return value


def _repair_plan_diagnostics(plan: object) -> list[str]:
    """轻量校验并行 repair plan 是否可执行。"""
    diagnostics: list[str] = []
    if not isinstance(plan, dict):
        return ["repair plan must be a JSON object"]
    tasks = plan.get("tasks")
    if not isinstance(tasks, list) or not tasks:
        return ["repair plan must contain a non-empty tasks array"]
    seen: set[str] = set()
    for index, item in enumerate(tasks):
        if not isinstance(item, dict):
            diagnostics.append(f"tasks[{index}] must be an object")
            continue
        task_id = str(item.get("task_id", "")).strip()
        if not task_id:
            diagnostics.append(f"tasks[{index}].task_id is required")
        elif task_id in seen:
            diagnostics.append(f"duplicate task_id: {task_id}")
        seen.add(task_id)
        if not str(item.get("required_behavior", "")).strip():
            diagnostics.append(f"{task_id or f'tasks[{index}]'}.required_behavior is required")
    return diagnostics


def _safe_task_id(value: str) -> str:
    """把 task id 压成适合文件名的短标识。"""
    safe = re.sub(r"[^A-Za-z0-9_.-]+", "_", value.strip())
    safe = safe.strip("._-")
    return safe[:80] or "task"


def _string_list(value: object) -> list[str]:
    """读取字符串列表。"""
    if not isinstance(value, list):
        return []
    return [str(item).strip() for item in value if str(item).strip()]


def _build_subrepair_task(
    *,
    task_item: dict[str, Any],
    context_path: Path | None,
    plan_path: Path,
    done_token: str,
) -> str:
    """构造单个 repair subagent 的任务提示。"""
    token = done_token or "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT"
    task_payload = dict(task_item)
    plan_display = plan_path.expanduser().resolve()
    context_display = context_path.expanduser().resolve() if context_path is not None else ""
    source_roots_block = _source_roots_prompt_block(context_path)
    return f"""You are a repair subagent for one assigned task.

Read the task JSON, current agent context, semantic report, and relevant source files. Implement the required behavior in the current Rust project.
If local design choices are left to you, read the source evidence, current Rust code, and relevant callers/callees until the behavior is clear, then implement the complete repair; do not finish with only a plan.

Focus on this task's obligation IDs and target files. Other subagents may modify the same workspace in parallel, so verification errors may come from their in-progress changes. If a verification error is outside your assigned task and you have evidence it was not caused by your changes, do not fix it. Only edit outside target_files when required by this task.

Repair for source-level functional equivalence, not mechanical C++ structure copying. Prefer stable, Rust-native designs that preserve behavior, data format, error behavior, state transitions, and public API intent.

Resolve relative production source evidence under the C++ source root before editing.

Use only checks independently derived from production sources or specifications. Reuse a validator-generated check only when its provenance meets that rule. Report any verification blocker in finish. Passing a local check does not replace the next semantic audit.

Use run_verify / verify_commands.fast for compile verification. Do not run cargo check directly as proof.

Implement only with stable Rust. Do not add rust-toolchain.toml, #![feature(...)] attributes, nightly-only features, or type-system tricks that require nightly; choose a stable Rust-native design instead.

Plan path:
- {plan_display}

Agent context:
- {context_display}

{source_roots_block}

Assigned task:
{json.dumps(task_payload, ensure_ascii=False, indent=2, sort_keys=True)}

Finish message must briefly state changed files, behavior changed, and verification/probe result or blocker.

Finish by outputting: echo {token}
"""


def _source_roots_prompt_block(context_path: Path | None) -> str:
    """构造给 subrepair agent 的 C++ 源码根提示。"""
    roots = _source_roots_from_agent_context(context_path)
    if not roots:
        return "C++ source roots:\n- (not found in agent context)"
    lines = ["C++ source roots:"]
    lines.extend(f"- {path}" for path in roots)
    if _has_ohos_source_root(context_path):
        lines.extend(
            [
                "",
                "OHOS external dependency rule:",
                "- Use OHOS source roots as read-only evidence for external calls, shared constants, interfaces, adapters, and production dependencies.",
                "- Preserve the target module's external call relationship when the C++ source calls external production code.",
                "- Do not reimplement external OHOS production logic inside the current Rust module unless that logic is actually implemented by the target module source.",
                "- If an obligation depends on an external utility, constant, interface, or production helper, first find the real C++ definition to understand the call contract, then fix the Rust target module to call or represent that contract correctly.",
            ]
        )
    return "\n".join(lines)


def _source_roots_from_agent_context(context_path: Path | None) -> list[Path]:
    """从 agent context 读取原始 C/C++ 源码根目录。"""
    if context_path is None or not context_path.is_file():
        return []
    try:
        context = json.loads(context_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return []
    if not isinstance(context, dict):
        return []
    values: list[object] = []
    for key in ("source_module_root", "cpp_module_root", "source_root"):
        values.append(context.get(key))
    info = context.get("information_paths")
    if isinstance(info, dict):
        for key in ("ohos_source_root", "repository_search_roots", "source_module_root", "cpp_module_root", "source_root"):
            values.append(info.get(key))
    roots: list[Path] = []
    for value in values:
        for item in _source_root_values(value):
            path = Path(item).expanduser()
            if path.is_absolute() and path.is_dir():
                roots.append(path.resolve())
    return _dedupe_paths(roots)


def _has_ohos_source_root(context_path: Path | None) -> bool:
    """判断 agent context 是否提供了 OHOS 完整源码根。"""
    if context_path is None or not context_path.is_file():
        return False
    try:
        context = json.loads(context_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return False
    info = context.get("information_paths") if isinstance(context, dict) else None
    if not isinstance(info, dict):
        return False
    return bool(str(info.get("ohos_source_root", "") or "").strip())


def _source_root_values(value: object) -> list[str]:
    """读取 context 中可能是一项或多项的源码根。"""
    if isinstance(value, list):
        return [str(item).strip() for item in value if str(item).strip()]
    text = str(value or "").strip()
    if not text:
        return []
    return [item.strip() for item in re.split(r"[\n,;]+", text) if item.strip()]


def _dedupe_paths(paths: list[Path]) -> list[Path]:
    """保持顺序去重路径。"""
    seen: set[str] = set()
    result: list[Path] = []
    for path in paths:
        key = str(path)
        if key in seen:
            continue
        seen.add(key)
        result.append(path)
    return result


def _int_value(value: object, default: int) -> int:
    """安全读取整数。"""
    try:
        return int(value)
    except (TypeError, ValueError):
        return default


def _float_value(value: object, default: float) -> float:
    """安全读取浮点数。"""
    try:
        return float(value)
    except (TypeError, ValueError):
        return default


def _optional_positive_int(value: object, *, default: int | None) -> int | None:
    """读取可选正整数。"""
    if value is None:
        return default
    parsed = _int_value(value, 0)
    return parsed if parsed > 0 else None


def _optional_positive_float(value: object, *, default: float | None) -> float | None:
    """读取可选正浮点数。"""
    if value is None:
        return default
    parsed = _float_value(value, 0.0)
    return parsed if parsed > 0 else None


def _command_args(value: object) -> list[str]:
    """把 action command 转成不经 shell 的 argv。"""
    if isinstance(value, list):
        return [str(item) for item in value if str(item).strip()]
    text = str(value or "").strip()
    if not text:
        return []
    try:
        return shlex.split(text)
    except ValueError:
        return []


def _self_check_path(value: object) -> Path | None:
    """把 self-check 配置路径解析为绝对路径。"""
    text = str(value or "").strip()
    if not text:
        return None
    return Path(text).expanduser().resolve()


def _next_self_check_dir(output_root: Path) -> Path:
    """为一次 replacement self-check 分配稳定递增目录。"""
    output_root.mkdir(parents=True, exist_ok=True)
    for index in range(1, 1000):
        candidate = output_root / f"self_check_{index:03d}"
        if not candidate.exists():
            candidate.mkdir(parents=True)
            return candidate
    raise RuntimeError(f"too many replacement self-check runs under {output_root}")


def _collect_gate_diagnostics(*payloads: dict[str, Any]) -> list[str]:
    """收集 gate JSON 中最关键的错误文本。"""
    diagnostics: list[str] = []
    for payload in payloads:
        for key in ("errors", "diagnostics"):
            values = payload.get(key, [])
            if isinstance(values, list):
                diagnostics.extend(str(item) for item in values if str(item).strip())
    return diagnostics[:50]


def _read_trimmed_file(path: Path, limit: int) -> str:
    """读取并裁剪文本文件；不存在时返回空串。"""
    try:
        return _trim_text(path.read_text(encoding="utf-8", errors="replace"), limit)
    except OSError:
        return ""


def _agent_context_path(task_text: str, explicit: object = None) -> Path | None:
    """从 action 或原任务提示词中提取 agent context 路径。"""
    explicit_text = str(explicit or "").strip()
    if explicit_text:
        return Path(explicit_text).expanduser().resolve()
    for pattern in (
        r"agent context 路径[：:]\s*([^\s`]+)",
        r"agent context path[：:]\s*([^\s`]+)",
        r"agent_context(?:_path)?[\"']?\s*[:=]\s*[\"']?([/\w.\-+]+)",
        r"context_path[\"']?\s*[:=]\s*[\"']?([/\w.\-+]+)",
        r"上下文 JSON[：:]\s*([^\s`]+)",
        r"(?m)^Agent context[：:][ \t]*(?:\n[ \t]*-[ \t]*)?([^\s`]+)",
    ):
        for match in re.finditer(pattern, task_text, flags=re.IGNORECASE):
            candidate = _valid_agent_context_candidate(match.group(1))
            if candidate is not None:
                return candidate
    return None


def _valid_agent_context_candidate(value: object) -> Path | None:
    """只接受真实路径候选，避免把 Markdown bullet 标记当成路径。"""
    text = str(value or "").strip().strip("\"'")
    if not text or text in {"-", "—", "未提供", "None", "null"}:
        return None
    path = Path(text).expanduser()
    if not path.is_absolute():
        return None
    return path.resolve()


def _done_token_from_task(task_text: str) -> str:
    """从提示词中提取完成 token。"""
    match = re.search(r"echo\s+([A-Za-z0-9_:\-.]+)", task_text)
    if match:
        return match.group(1)
    if "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT" in task_text:
        return "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT"
    return ""


__all__ = ["OpenAIRepairRunner"]
