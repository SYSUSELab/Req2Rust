"""封装 mini-swe-agent 调用与持续会话。"""

from __future__ import annotations

from dataclasses import dataclass
import contextlib
import difflib
import hashlib
import importlib
import io
from pathlib import Path
import json
import os
import shlex
import subprocess
import sys
import time
from typing import Any


@dataclass(frozen=True, slots=True)
class MiniSweAgentRun:
    """记录一次 mini-swe-agent 调用结果。"""

    task_path: Path
    trajectory_path: Path
    stdout_path: Path
    stderr_path: Path
    result_path: Path
    workspace_diff_path: Path
    cwd: Path
    started_at: str
    finished_at: str
    elapsed_sec: float
    returncode: int
    command: tuple[str, ...]
    timed_out: bool = False
    message_count: int = 0
    reused_session: bool = False

    def to_dict(self) -> dict[str, Any]:
        """转换为可落盘 JSON。"""
        return {
            "task_path": str(self.task_path),
            "trajectory_path": str(self.trajectory_path),
            "stdout_path": str(self.stdout_path),
            "stderr_path": str(self.stderr_path),
            "result_path": str(self.result_path),
            "workspace_diff_path": str(self.workspace_diff_path),
            "cwd": str(self.cwd),
            "started_at": self.started_at,
            "finished_at": self.finished_at,
            "elapsed_sec": self.elapsed_sec,
            "returncode": self.returncode,
            "command": list(self.command),
            "timed_out": self.timed_out,
            "message_count": self.message_count,
            "reused_session": self.reused_session,
        }


class MiniSweRunner:
    """按提示词调用本地 mini-swe-agent。"""

    def __init__(
        self,
        *,
        command: str = "",
        model: str = "",
        config_files: tuple[str, ...] = (),
        step_limit: int = 30,
        cost_limit: float | None = None,
        timeout_sec: float = 1800.0,
    ) -> None:
        """保存 mini-swe-agent 命令配置。"""
        default_command = Path(__file__).resolve().parents[2] / "scripts" / "run_local_mini_swe_agent.sh"
        self._command = str(command).strip() or str(default_command)
        self._model = str(model).strip()
        self._config_files = tuple(str(item).strip() for item in config_files if str(item).strip())
        self._step_limit = step_limit
        self._cost_limit = cost_limit
        self._timeout_sec = timeout_sec

    def run(
        self,
        *,
        task: str,
        cwd: str | Path,
        output_dir: str | Path,
        name: str,
        env: dict[str, str] | None = None,
    ) -> MiniSweAgentRun:
        """把任务提示词交给 mini-swe-agent，并保存轨迹和标准输出。"""
        task_text = str(task).strip()
        if not task_text:
            raise ValueError("mini-swe-agent task 不能为空。")
        workdir = Path(cwd).expanduser().resolve()
        if not workdir.is_dir():
            raise FileNotFoundError(f"mini-swe-agent 工作目录不存在：{workdir}")
        log_dir = Path(output_dir).expanduser().resolve()
        log_dir.mkdir(parents=True, exist_ok=True)

        task_path = log_dir / f"{name}.task.md"
        trajectory_path = log_dir / f"{name}.trajectory.json"
        stdout_path = log_dir / f"{name}.stdout.log"
        stderr_path = log_dir / f"{name}.stderr.log"
        result_path = log_dir / f"{name}.result.json"
        workspace_diff_path = log_dir / f"{name}.workspace.diff"
        task_path.write_text(task_text + "\n", encoding="utf-8")

        command = self._build_command(task_text, trajectory_path)
        process_env = dict(os.environ)
        process_env.setdefault("MSWEA_CONFIGURED", "true")
        process_env.setdefault("MSWEA_COST_TRACKING", "ignore_errors")
        if env:
            process_env.update(env)

        before_snapshot = _snapshot_workspace(workdir)
        started_at = _utc_now()
        started_time = time.time()
        timed_out = False
        try:
            completed = subprocess.run(
                command,
                cwd=workdir,
                env=process_env,
                capture_output=True,
                text=True,
                check=False,
                timeout=self._timeout_sec if self._timeout_sec > 0 else None,
            )
            stdout_text = completed.stdout
            stderr_text = completed.stderr
            returncode = completed.returncode
        except subprocess.TimeoutExpired as exc:
            timed_out = True
            stdout_text = _timeout_text(exc.stdout)
            stderr_text = _timeout_text(exc.stderr)
            stderr_text += f"\nmini-swe-agent 超时退出：timeout_sec={self._timeout_sec}\n"
            returncode = 124
        finished_at = _utc_now()
        elapsed_sec = round(time.time() - started_time, 3)
        after_snapshot = _snapshot_workspace(workdir)
        _write_workspace_diff(workspace_diff_path, before_snapshot, after_snapshot)
        stdout_path.write_text(stdout_text, encoding="utf-8")
        stderr_path.write_text(stderr_text, encoding="utf-8")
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
            command=tuple(command),
            timed_out=timed_out,
        )
        result_path.write_text(
            json.dumps(result.to_dict(), ensure_ascii=False, indent=2, sort_keys=True) + "\n",
            encoding="utf-8",
        )
        _append_run_trace(log_dir / "swe_agent_trace.md", name, task_text, result)
        return result

    def _build_command(self, task: str, trajectory_path: Path) -> list[str]:
        """构造 mini-swe-agent CLI 命令。"""
        command = [
            self._command,
            "-t",
            task,
            "-o",
            str(trajectory_path),
            "-y",
            "--exit-immediately",
            "--agent-class",
            "default",
        ]
        if self._model:
            command.extend(["-m", self._model])
        command.extend(["-c", "mini.yaml"])
        for config_file in self._config_files:
            command.extend(["-c", config_file])
        if self._step_limit > 0:
            command.extend(["-c", f"agent.step_limit={self._step_limit}"])
        if self._cost_limit is not None and self._cost_limit > 0:
            command.extend(["-c", f"agent.cost_limit={self._cost_limit}"])
        return command


class PersistentMiniSweSession:
    """在同一 Python 进程中复用 mini-swe-agent 对话。"""

    def __init__(
        self,
        *,
        cwd: str | Path,
        output_dir: str | Path,
        model: str = "",
        config_files: tuple[str, ...] = (),
        step_limit: int = 30,
        cost_limit: float | None = None,
        timeout_sec: float = 1800.0,
        mini_swe_agent_dir: str | Path | None = None,
    ) -> None:
        """初始化持续会话，但延迟创建真实 agent。"""
        self._cwd = Path(cwd).expanduser().resolve()
        if not self._cwd.is_dir():
            raise FileNotFoundError(f"mini-swe-agent 工作目录不存在：{self._cwd}")
        self._output_dir = Path(output_dir).expanduser().resolve()
        self._output_dir.mkdir(parents=True, exist_ok=True)
        self._model = str(model).strip()
        self._config_files = tuple(str(item).strip() for item in config_files if str(item).strip())
        self._step_limit = int(step_limit)
        self._cost_limit = cost_limit
        self._timeout_sec = timeout_sec
        default_mini_dir = Path(__file__).resolve().parents[2] / "external" / "mini-swe-agent"
        self._mini_swe_agent_dir = Path(mini_swe_agent_dir or default_mini_dir).expanduser().resolve()
        self._agent: Any | None = None

    @classmethod
    def for_testing(
        cls,
        *,
        cwd: str | Path,
        output_dir: str | Path,
        model_outputs: list[dict[str, Any]],
        step_limit: int = 1,
    ) -> "PersistentMiniSweSession":
        """构造使用 deterministic model 的测试会话。"""
        session = cls(
            cwd=cwd,
            output_dir=output_dir,
            model="deterministic",
            config_files=(
                f"model.model_class=deterministic",
                f"model.outputs={json.dumps(model_outputs, ensure_ascii=False)}",
                "agent.cost_limit=0",
            ),
            step_limit=step_limit,
        )
        return session

    def run(self, *, task: str, name: str, env: dict[str, str] | None = None) -> MiniSweAgentRun:
        """追加一轮任务到同一 agent 对话并执行。"""
        task_text = str(task).strip()
        if not task_text:
            raise ValueError("mini-swe-agent task 不能为空。")
        log_dir = self._output_dir
        task_path = log_dir / f"{name}.task.md"
        trajectory_path = log_dir / f"{name}.trajectory.json"
        stdout_path = log_dir / f"{name}.stdout.log"
        stderr_path = log_dir / f"{name}.stderr.log"
        result_path = log_dir / f"{name}.result.json"
        workspace_diff_path = log_dir / f"{name}.workspace.diff"
        task_path.write_text(task_text + "\n", encoding="utf-8")

        before_snapshot = _snapshot_workspace(self._cwd)
        started_at = _utc_now()
        started_time = time.time()
        stdout_text = ""
        stderr_text = ""
        returncode = 0
        timed_out = False
        reused_session = self._agent is not None
        previous_env = _apply_env(env or {})
        try:
            with _pushd(self._cwd), _capture_stdio() as captured:
                agent = self._agent or self._create_agent(trajectory_path)
                self._agent = agent
                agent.config.output_path = trajectory_path
                self._set_round_limit(agent)
                if reused_session:
                    self._drop_previous_exit(agent)
                    agent.add_messages(agent.model.format_message(role="user", content=task_text))
                else:
                    self._start_agent(agent, task_text)
                self._run_agent_steps(agent)
                agent.save(trajectory_path)
            stdout_text = captured["stdout"]
            stderr_text = captured["stderr"]
        except TimeoutError as exc:
            timed_out = True
            returncode = 124
            stderr_text += f"\nmini-swe-agent 超时退出：{exc}\n"
        except Exception as exc:  # noqa: BLE001
            returncode = 127
            stderr_text += f"\nmini-swe-agent 持续会话失败：{type(exc).__name__}: {exc}\n"
            with contextlib.suppress(Exception):
                if self._agent is not None:
                    self._agent.save(trajectory_path)
        finally:
            _restore_env(previous_env)
        finished_at = _utc_now()
        elapsed_sec = round(time.time() - started_time, 3)
        after_snapshot = _snapshot_workspace(self._cwd)
        _write_workspace_diff(workspace_diff_path, before_snapshot, after_snapshot)
        stdout_path.write_text(stdout_text, encoding="utf-8")
        stderr_path.write_text(stderr_text, encoding="utf-8")
        result = MiniSweAgentRun(
            task_path=task_path,
            trajectory_path=trajectory_path,
            stdout_path=stdout_path,
            stderr_path=stderr_path,
            result_path=result_path,
            workspace_diff_path=workspace_diff_path,
            cwd=self._cwd,
            started_at=started_at,
            finished_at=finished_at,
            elapsed_sec=elapsed_sec,
            returncode=returncode,
            command=("persistent-mini-swe-agent", name),
            timed_out=timed_out,
            message_count=len(getattr(self._agent, "messages", []) or []),
            reused_session=reused_session,
        )
        result_path.write_text(
            json.dumps(result.to_dict(), ensure_ascii=False, indent=2, sort_keys=True) + "\n",
            encoding="utf-8",
        )
        _append_run_trace(log_dir / "swe_agent_trace.md", name, task_text, result)
        return result

    def continue_run(
        self,
        *,
        task: str,
        name: str,
        base_name: str = "",
        cwd: str | Path | None = None,
        output_dir: str | Path | None = None,
        env: dict[str, str] | None = None,
        allowed_write_paths: tuple[str | Path, ...] = (),
    ) -> MiniSweAgentRun:
        """兼容通用续写接口；PersistentMiniSweSession 自身已复用同一对话。"""
        del base_name, cwd, output_dir, allowed_write_paths
        return self.run(task=task, name=name, env=env)

    def _create_agent(self, trajectory_path: Path) -> Any:
        """用 mini-swe-agent Python API 创建 agent。"""
        self._prepare_import_path()
        config = self._load_config(trajectory_path)
        model = importlib.import_module("minisweagent.models").get_model(config=config.get("model", {}))
        env = importlib.import_module("minisweagent.environments").get_environment(
            config.get("environment", {}),
            default_type="local",
        )
        return importlib.import_module("minisweagent.agents").get_agent(
            model,
            env,
            config.get("agent", {}),
            default_type="default",
        )

    def _prepare_import_path(self) -> None:
        """确保本地 mini-swe-agent checkout 可 import。"""
        _load_local_mini_env()
        src_dir = self._mini_swe_agent_dir / "src"
        if not (src_dir / "minisweagent").is_dir():
            raise FileNotFoundError(f"mini-swe-agent 本地目录不存在：{self._mini_swe_agent_dir}")
        src_text = str(src_dir)
        if src_text not in sys.path:
            sys.path.insert(0, src_text)
        os.environ.setdefault("MSWEA_GLOBAL_CONFIG_DIR", str(Path(__file__).resolve().parents[2] / "output" / "mini-swe-agent-config"))
        os.environ.setdefault("MSWEA_CONFIGURED", "true")
        os.environ.setdefault("MSWEA_COST_TRACKING", "ignore_errors")

    def _load_config(self, trajectory_path: Path) -> dict[str, Any]:
        """读取 mini.yaml 和运行时覆盖项。"""
        config_module = importlib.import_module("minisweagent.config")
        serialize_module = importlib.import_module("minisweagent.utils.serialize")
        configs = [config_module.get_config_from_spec("mini.yaml")]
        configs.extend(config_module.get_config_from_spec(item) for item in self._config_files)
        runtime_config: dict[str, Any] = {
            "agent": {
                "agent_class": "default",
                "output_path": trajectory_path,
                "step_limit": self._step_limit if self._step_limit > 0 else 0,
                "mode": "yolo",
            },
            "environment": {
                "environment_class": "local",
                "cwd": str(self._cwd),
                "timeout": int(self._timeout_sec) if self._timeout_sec > 0 else 30,
            },
        }
        if self._model:
            runtime_config["model"] = {"model_name": self._model}
        if self._cost_limit is not None and self._cost_limit > 0:
            runtime_config["agent"]["cost_limit"] = self._cost_limit
        elif self._cost_limit is not None:
            runtime_config["agent"]["cost_limit"] = 0
        return serialize_module.recursive_merge(*configs, runtime_config)

    def _start_agent(self, agent: Any, task: str) -> None:
        """初始化第一轮 system/user message，不调用会清空状态的 run()。"""
        agent.extra_template_vars |= {"task": task}
        agent.messages = []
        agent.add_messages(
            agent.model.format_message(role="system", content=agent._render_template(agent.config.system_template)),
            agent.model.format_message(role="user", content=agent._render_template(agent.config.instance_template)),
        )

    def _set_round_limit(self, agent: Any) -> None:
        """把 step_limit 解释为每轮预算，而不是整个持续会话累计预算。"""
        if self._step_limit > 0:
            agent.config.step_limit = agent.n_calls + self._step_limit
        if self._cost_limit is not None and self._cost_limit > 0:
            agent.config.cost_limit = agent.cost + self._cost_limit

    def _drop_previous_exit(self, agent: Any) -> None:
        """继续下一轮前移除上一轮的 exit 控制消息。"""
        while agent.messages and agent.messages[-1].get("role") == "exit":
            agent.messages.pop()

    def _run_agent_steps(self, agent: Any) -> None:
        """执行当前轮，直到退出消息、预算耗尽或超时。"""
        exceptions = importlib.import_module("minisweagent.exceptions")
        deadline = time.time() + self._timeout_sec if self._timeout_sec > 0 else None
        while True:
            if deadline is not None and time.time() > deadline:
                raise TimeoutError(f"timeout_sec={self._timeout_sec}")
            try:
                agent.step()
            except exceptions.InterruptAgentFlow as exc:
                agent.add_messages(*exc.messages)
            finally:
                agent.save(agent.config.output_path)
            if agent.messages and agent.messages[-1].get("role") == "exit":
                break


def _timeout_text(value: str | bytes | None) -> str:
    """把 TimeoutExpired 捕获到的输出转换为文本。"""
    if value is None:
        return ""
    if isinstance(value, bytes):
        return value.decode("utf-8", errors="replace")
    return value


def _load_local_mini_env() -> None:
    """加载本地 mini-swe-agent env 文件中的 KEY=VALUE。"""
    env_file = Path(
        os.environ.get(
            "C2RUST_LOCAL_ENV_FILE",
            str(Path(__file__).resolve().parents[2] / "output" / "mini-swe-agent-config" / ".env"),
        )
    )
    if not env_file.is_file():
        return
    for raw_line in env_file.read_text(encoding="utf-8", errors="replace").splitlines():
        line = raw_line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, value = line.split("=", 1)
        key = key.strip()
        if not key or key in os.environ:
            continue
        os.environ[key] = value.strip().strip('"').strip("'")


@contextlib.contextmanager
def _pushd(path: Path):
    """临时切换进 mini-swe-agent 工作目录。"""
    previous = Path.cwd()
    os.chdir(path)
    try:
        yield
    finally:
        os.chdir(previous)


@contextlib.contextmanager
def _capture_stdio():
    """捕获持续会话在本进程中的 stdout/stderr。"""
    stdout = io.StringIO()
    stderr = io.StringIO()
    with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
        captured = {"stdout": "", "stderr": ""}
        try:
            yield captured
        finally:
            captured["stdout"] = stdout.getvalue()
            captured["stderr"] = stderr.getvalue()


def _apply_env(env: dict[str, str]) -> dict[str, str | None]:
    """临时写入环境变量并返回旧值。"""
    previous: dict[str, str | None] = {}
    for key, value in env.items():
        previous[key] = os.environ.get(key)
        os.environ[key] = str(value)
    return previous


def _restore_env(previous: dict[str, str | None]) -> None:
    """恢复 _apply_env 修改过的环境变量。"""
    for key, value in previous.items():
        if value is None:
            os.environ.pop(key, None)
        else:
            os.environ[key] = value


def _utc_now() -> str:
    """返回 UTC 时间戳。"""
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())


def _snapshot_workspace(root: Path) -> dict[str, dict[str, str | bool]]:
    """记录工作区文本文件快照，用于留存 agent 修改 diff。"""
    snapshot: dict[str, dict[str, str | bool]] = {}
    for path in sorted(root.rglob("*")):
        if not path.is_file() or _is_ignored_path(path, root):
            continue
        rel_path = path.relative_to(root).as_posix()
        try:
            data = path.read_bytes()
        except OSError:
            continue
        entry: dict[str, str | bool] = {
            "sha256": hashlib.sha256(data).hexdigest(),
            "text": "",
            "is_text": False,
        }
        if len(data) <= 1024 * 1024:
            try:
                entry["text"] = data.decode("utf-8")
                entry["is_text"] = True
            except UnicodeDecodeError:
                pass
        snapshot[rel_path] = entry
    return snapshot


def _is_ignored_path(path: Path, root: Path) -> bool:
    """过滤编译缓存和依赖缓存，避免 trace 被噪音淹没。"""
    ignored_parts = {
        ".cargo-home",
        ".git",
        "__pycache__",
        "node_modules",
        "target",
    }
    try:
        relative_parts = set(path.relative_to(root).parts)
    except ValueError:
        return True
    return bool(relative_parts & ignored_parts)


def _write_workspace_diff(
    diff_path: Path,
    before: dict[str, dict[str, str | bool]],
    after: dict[str, dict[str, str | bool]],
) -> None:
    """把 agent 对工作区源码的改动写成统一 diff。"""
    lines: list[str] = []
    for rel_path in sorted(set(before) | set(after)):
        before_entry = before.get(rel_path)
        after_entry = after.get(rel_path)
        if before_entry and after_entry and before_entry["sha256"] == after_entry["sha256"]:
            continue
        if before_entry and after_entry and before_entry.get("is_text") and after_entry.get("is_text"):
            lines.extend(
                difflib.unified_diff(
                    str(before_entry["text"]).splitlines(),
                    str(after_entry["text"]).splitlines(),
                    fromfile=f"a/{rel_path}",
                    tofile=f"b/{rel_path}",
                    lineterm="",
                )
            )
            lines.append("")
            continue
        if before_entry is None and after_entry and after_entry.get("is_text"):
            lines.extend(
                difflib.unified_diff(
                    [],
                    str(after_entry["text"]).splitlines(),
                    fromfile=f"/dev/null",
                    tofile=f"b/{rel_path}",
                    lineterm="",
                )
            )
            lines.append("")
            continue
        if after_entry is None and before_entry and before_entry.get("is_text"):
            lines.extend(
                difflib.unified_diff(
                    str(before_entry["text"]).splitlines(),
                    [],
                    fromfile=f"a/{rel_path}",
                    tofile=f"/dev/null",
                    lineterm="",
                )
            )
            lines.append("")
            continue
        lines.append(f"# {rel_path}: 二进制文件、超大文件或无法读取文件发生变化。")
    if not lines:
        lines.append("# mini-swe-agent 未修改可追踪的工作区文本文件。")
    diff_path.write_text("\n".join(lines).rstrip() + "\n", encoding="utf-8")


def _append_run_trace(trace_path: Path, name: str, task_text: str, result: MiniSweAgentRun) -> None:
    """把一次 mini-swe-agent 调用追加到统一 Markdown 留痕文档。"""
    if not trace_path.exists():
        trace_path.write_text(
            "# SWE Agent 留痕\n\n"
            "本文档由框架自动追加生成，记录每次 mini-swe-agent 调用的任务、命令、轨迹、日志和工作区 diff。\n"
            "如果需要看 agent 具体改了什么，优先看每节的 `workspace_diff`。\n\n",
            encoding="utf-8",
        )
    command_text = shlex.join(result.command)
    section = (
        f"## {name}\n\n"
        f"- started_at: `{result.started_at}`\n"
        f"- finished_at: `{result.finished_at}`\n"
        f"- elapsed_sec: `{result.elapsed_sec}`\n"
        f"- cwd: `{result.cwd}`\n"
        f"- returncode: `{result.returncode}`\n"
        f"- timed_out: `{str(result.timed_out).lower()}`\n"
        f"- task: `{result.task_path}`\n"
        f"- trajectory: `{result.trajectory_path}`\n"
        f"- stdout: `{result.stdout_path}`\n"
        f"- stderr: `{result.stderr_path}`\n"
        f"- result: `{result.result_path}`\n"
        f"- workspace_diff: `{result.workspace_diff_path}`\n\n"
        "### Command\n\n"
        "```bash\n"
        f"{command_text}\n"
        "```\n\n"
        "### Task Prompt\n\n"
        "```text\n"
        f"{task_text}\n"
        "```\n\n"
    )
    with trace_path.open("a", encoding="utf-8") as handle:
        handle.write(section)
