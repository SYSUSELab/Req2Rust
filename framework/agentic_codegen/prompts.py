"""构造 mini-swe-agent 使用的路径导向提示词。"""

from __future__ import annotations

from pathlib import Path


def _path_text(path: str | Path | None) -> str:
    """把路径规范化为提示词中的文本。"""
    if path is None:
        return "未提供"
    value = str(path).strip()
    if not value:
        return "未提供"
    return str(Path(value).expanduser().resolve())


def _legacy_semantic_audit_prompt(
    *,
    profile: str,
    rust_project_root: str | Path,
    cargo_manifest: str | Path,
    ledger_path: str | Path,
    report_output_path: str | Path,
    cpp_module_root: str | Path | None,
    repository_search_roots: str | Path | None,
    self_tests_dir: Path,
    agent_done_token: str,
) -> str:
    """构造默认 legacy semantic audit 提示词，保留完整 ledger 机制但减少干扰信息。"""
    token = str(agent_done_token).strip() or "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT"
    profile_line = (
        "当前是 generic C++ 项目：以源项目公开头文件、生产源码、构建配置、tests/examples/fuzz 用法和当前 Rust crate 为证据。"
        if profile == "generic"
        else "当前是 OHOS 模块：以原始 C++/headers/BUILD/GN/调用点、可见测试或示例用法和当前 Rust crate 为证据。"
    )
    adapter_trace_hint = "没有 adapter 时写 `no adapter required: generic profile`。" if profile == "generic" else "没有 adapter 时写 `no adapter required: direct Rust audit`。"
    return f"""你是本地 C++ 到 Rust 迁移的 semantic-audit agent。你只审计和报告，不修代码。

目标：
- 判断当前 Rust 翻译结果是否保持原始 C++ 的 public observable semantic equivalence。
- 维护完整 `semantic_blockers_ledger.json`，并写一份 Markdown 报告。
- {profile_line}
- 不修改原始 C++、当前 Rust 翻译产物、构建文件、日志或审计输入；只允许在审计输出目录写 ledger/report 和自写验证代码。
- 禁止读取 forward/comparison/final evaluation 结果日志作为依据。

证据原则：
- 语义判断必须回到原始 C++/headers/build-facing 配置/调用点/tests/examples/fuzz 用法和当前 Rust 源码。
- 可以参考源项目自带 tests/examples/fuzz 理解 public contract；鼓励把关键边界提取成你自己写的最小 probe 或差分脚本，并在 `semantic_self_tests_dir` 下运行。
- 可以按需运行源项目已有轻量测试来确认原始行为；如果依赖重或不稳定，就提取最小 case 做自写验证。
- `result: "matched"` 只能用于真实存在的测试文件、真实执行过且退出成功的命令；编译失败、超时、panic 或未运行都不能写 matched。

审计流程：
1. Phase A：读取已有 ledger/report，逐项复核旧 blocker、root cause cluster 和 semantic obligation；不能因为本轮没再次想到就删除旧项。
2. Phase B：重新做一轮完整发现。覆盖 Rust `src/**/*.rs`、`build.rs`、public/exported items、会影响 public 行为的 private helpers、常量、状态、错误路径、格式化输出和边界转换。
3. 对每个可观察 contract 检查相关维度：success behavior、error boundary、state/resource、public contract coverage、default/implicit value、sequence/order、numeric range、string/empty input、format/output。
4. 发现 high-confidence public observable mismatch 时必须写成 open/blocking，不要放 residual。只在完成查证后仍无法证明差异或超出当前 Rust 修复范围时，才写 residual 或 blocked_external。
5. 按共同 root cause 合并 finding；不要因为已找到几个 mismatch 就停止，必须完成本轮全文件审计。

ledger 要求：
- 必须写严格合法 JSON object 到指定 `semantic_blockers_ledger.json`，不能有 Markdown fence、注释、尾逗号、裸 `...`、`…`、`TODO` 或占位。
- 必须包含字段：`schema_version`、`verdict`、`semantic_obligations`、`ffi_contracts`、`root_cause_clusters`、`blockers`、`coverage_summary`、`self_validation`、`residual_risks`、`report_path`、`summary`。
- `schema_version` 固定为 `rust_semantic_blockers_ledger_v1`。
- `verdict` 只能是 `accepted`、`rejected`、`accepted_with_residual_risks`。
- 有任何 `open` blocker、`blocking_mismatch` obligation 或 `blocked_external` obligation 时，verdict 必须是 `rejected`。
- `semantic_obligations[].status` 只能是 `equivalent | redesigned_equivalent | blocking_mismatch | blocked_external`。
- `coverage_status` 只能是 `proved | partial | missing_cpp_trace | missing_rust_trace | missing_adapter_trace | missing_consumer_anchor | needs_external_binding`。
- accepted/equivalent obligation 必须有非空 `cpp_trace`、`rust_trace`、`adapter_trace`、`consumer_or_anchor_trace`、`observable_contract` 和四维 `dimension_analysis`。
- {adapter_trace_hint}
- `dimension_analysis` 至少包含 `success_behavior`、`error_boundary_behavior`、`state_resource_behavior`、`public_contract_coverage`；每个维度写 verdict、reason，以及相关时的 C++/Rust evidence。
- `coverage_summary` 必须给出扫描数量：rust_source_files_scanned、translated_functions_scanned、public_or_exported_items_scanned、private_helpers_scanned、state_or_layout_items_scanned、reviewed_non_observable、unmapped_items。
- `self_validation` 记录你写过或运行过的验证；accepted / accepted_with_residual_risks 中每个 equivalent 或 redesigned_equivalent obligation 都必须被 `result=matched` 的真实自测覆盖。
- blocking mismatch obligation 必须填写 `root_cause_cluster_id`，指向对应的 root cause cluster。

root cause / repair 信息：
- 每个 blocking mismatch 必须归入 `root_cause_clusters`，并映射到 `blockers[]` 的 `status=open` blocker；不要人为限制数量。
- root cause cluster 必须写 `repair_kind`，只能是 `rust_only | thin_cxx_adapter | needs_external_binding`。
- `repair_strategy` 必须足够精确：写明 C++ 原行为、Rust 当前行为、外部可见差异、应改哪些 Rust 文件/函数/分支/类型。
- 内部结构、文件名、helper 名称不同本身不是 blocker；只有 public observable behavior 不等价才是 blocker。

输出路径：
- semantic_blockers_ledger.json：{_path_text(ledger_path)}
- Markdown 报告：{_path_text(report_output_path)}
- semantic_self_tests_dir：{_path_text(self_tests_dir)}
- Rust 项目根目录：{_path_text(rust_project_root)}
- Cargo.toml：{_path_text(cargo_manifest)}
- 原始 C++ 根：{_path_text(cpp_module_root)}
- repository 搜索根：{_path_text(repository_search_roots)}

完成标准：
- 写出 ledger 和 Markdown report。
- 写完后重新读取同一个绝对路径的 ledger，确认 JSON 可解析且 `report_path` 指向实际存在的 Markdown report。
- 没有修改审计输出路径之外的文件。
- Phase A、Phase B 和必要 self-validation 均已完成。
- 完成后输出：`echo {token}`。
"""


def _slim_repair_prompt(*, agent_context_path: str | Path | None, agent_done_token: str, profile: str) -> str:
    """构造默认精简 repair agent 提示词。"""
    token = str(agent_done_token).strip() or "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT"
    context_path = _path_text(agent_context_path)
    profile_line = (
        "当前是 generic profile：默认只需要处理 cargo、Semantic Audit Gate 和 unsafe refactor audit。"
        if profile == "generic"
        else "当前是 OHOS profile：可能需要处理 cargo、OHOS rustc、Semantic Audit Gate、replacement/probe、unsafe refactor audit。"
    )
    platform_external_dependency_rules = (
        ""
        if profile == "generic"
        else (
            "平台外部依赖修复规则：\n"
            "- 发现 mock、sample、demo、硬编码数据、空实现成功、外部失败后仍成功返回、或注释声称后续替换真实接入时，优先视为高风险假实现。\n"
            "- 修复前必须回看 source semantics 和原始源码证据。\n"
            "- 能接已有 Rust owner 或真实 FFI/adapter 就接；没有现成入口时，不要写本地假 stub，不要伪造外部服务成功。\n"
            "- 只修 actionable/open 的语义问题；blocked_external/needs_external_binding 不能靠 mock 清空，应保留显式缺口或等待真实 adapter/binding。\n\n"
        )
    )
    return f"""你是本地 C++ 到 Rust 迁移修复 agent。你可以查询文件、运行命令并修改当前 Rust 产物。

目标：
- 修复当前 Rust 项目，让本轮 agent context 指定的 blocking gate 通过。
- 不要重做前置分析、初始设计生成或 semantic audit。
- {profile_line}

第一步必须读取 agent context：
- agent context 路径：{context_path}
- 先看 `current_gates.blocking_summary`、`current_gates.repair_diagnostics`、`verify_commands` 和 `write_policy`。
- 如果存在 `current_gates.semantic_audit_report_path`，它是 semantic agent 的只读 Markdown 报告。
- 修复 semantic finding 时以 `current_gates.semantic_audit_report_path` 指向的 Markdown report 为主；`semantic_repair_bundle.actionable_repair_items` 只是结构化索引，只用于方便复制确定性的 qids、source_evidence 和 probe_paths，不能替代阅读完整 finding。
- 如果存在 `repair_completion_checklist.path`，它是本轮必须维护的修复清单；只有实际完成代码修复，或证明该项不是代码语义问题时，才能把对应 checkbox 改成 `[x]` 并写一句具体说明。
- 如果 semantic open 很多，可以先把完整修复计划写到 `repair_plan.path`，再调用 `run_parallel_repair_plan` 分配给并行 subagents。写 repair plan 必须使用 write_json，content 必须直接是 JSON object；不要用 write_file 手写 repair plan JSON 文本。每个 task 要有互不冲突的目标文件、对应 finding/QID、source_evidence、probe_paths/validation、需要实现的行为和足够具体的实施说明；probe_paths 只复制 report 中 Probe 给出的绝对路径，没有 Probe 时用空数组，不要发明路径。
- 如果存在 `information_paths.dld`，它是 agent-facing DLD index；先读取其中的 `global_design`，包括 canonical_shared_model、semantic_clusters、key_flows 和 naming_rules。
- 如果存在 `information_paths.source_semantics_doc_index` / `information_paths.source_semantic_plan`，它们是前置源码语义文档，是修复 semantic finding 时的主源码语义依据。
- 如果存在 `semantic_memory.global_design_path` 和 `semantic_memory.unit_memory_paths`，先读取它们。`global_design.md` 是本项目当前全局 Rust 设计记录，由 repair agent 维护；`unit_memory.md` 是各 unit 的历史 audit result 记录。

工作边界：
- 只能修改 `write_policy.allowed` 允许的路径，通常是 Rust 项目根下的 `.rs`、`Cargo.toml`、必要配置，以及 context 明确允许的辅助文件。
- 禁止修改原始 C++、前置阶段输入/产物、semantic report、gate logs 或阶段快照。
- 不要为了通过编译删除逻辑、写 no-op、固定返回、忽略 out/ref 参数、跳过状态更新、绕过 callback 或吞掉错误。
- 不要根据 hidden tests 或 GT 做 specific design；只根据原始源码、公开测试/示例/文档、当前 Rust 产物和 gate 诊断修复。

{platform_external_dependency_rules}
处理顺序：
1. 判断当前 blocking gate。如果是 cargo/OHOS 编译失败，先读 repair diagnostics，修最直接的类型、模块、生命周期、导入、签名、依赖或错误处理问题。
2. 如果是 semantic audit 失败，先完整读取 `current_gates.semantic_audit_report_path` 和 `repair_completion_checklist.path`，再读取全部 open finding 涉及的 Rust/C++ 代码；看完全部问题和相关代码后再动代码。
3. 修改前先按你的理解归纳共享根因和全局一致性设计。多个 finding 共享数据模型、API 契约、状态流、错误语义、序列化/反序列化路径或跨文件 helper 时，先修共享根因；只有确认问题不共享根因时，才按局部 bug 修。
4. 修复目标是源级功能语义等价，不是机械复制 C++ 结构；优先用 stable、Rust-native 的设计保持相同行为、数据格式、错误边界、状态变化和 public API intent。
5. 如果 finding 违反 DLD global_design，或 open findings 暴露跨 unit 顶层设计冲突、DLD 不足、global_design.md 不足，先更新 global_design.md 记录一个具体一致的当前有效设计，再按 DLD 的全局表示做一致修复。
6. 每个 semantic finding 必须按报告中的字段定位：`API`、`Trigger`、`C++ expected`、`C++ evidence`、`Rust actual`、`Rust evidence`、`Root cause`、`Exact repair plan`、`Validation`。confirmed open findings 是本轮修复义务；正常情况下必须全部修复。
7. 如果 open 很多或需要拆并行工作，必须使用 write_json 写 `repair_plan.path` 指向的 JSON object，然后调用 `run_parallel_repair_plan`；不要用 write_file 手写 repair plan JSON 文本。每个 task 必须是具体可执行的修复方案，写清 covered finding/QID、source_evidence、probe_paths/validation、目标文件/函数、必须实现的行为、实施步骤、共享设计和验收方式，不能只写概述；长说明优先拆成 repair_steps、acceptance_checks、shared_design 等结构化字段。局部实现细节不确定时，不要在主 repair plan 中猜代码细节；写清共享设计、目标行为、证据、目标文件和验收点，并让对应 subagent 基于源码证据直接完成该 task 的实现修复。probe_paths 只复制 report 中 Probe 给出的绝对路径，没有 Probe 时用空数组，不要发明路径。subagents 完成后，主 repair agent 继续检查代码、运行验证、更新 checklist；还没修完时可以继续写新计划并再次调用 subagents。
8. 如果 report 给出 Probe 绝对路径，可以借鉴或适配路径后作为局部自检运行；Validation 是自然语言验证说明。通过这些检查不能替代下一轮 semantic audit。
9. missing QID 不是代码 bug；不要为 missing QID 做代码修复，缺项由 semantic unit agent 补齐。
10. 如果当前 gate 是 unsafe/refactor/replacement/probe，只处理 context 明确给出的 open item 或 stable input path；不要自己发明新 gate 或手写最终 gate 脚本。

并行 repair plan 示例：
```json
{{
  "schema_version": "parallel_repair_plan_v1",
  "tasks": [
    {{
      "task_id": "registration_lifecycle",
      "qids": ["这里列出该任务负责修复的 finding/QID id"],
      "source_evidence": ["include/path/file.h:10-80"],
      "probe_paths": ["/abs/output/semantic_units/unit_001/probes/case_name"],
      "validation": "复制 report 中的自然语言验证说明；通过不替代 semantic audit。",
      "target_files": ["src/...rs"],
      "shared_design": "说明多个 finding 共享的状态机、数据模型、错误边界或序列化路径设计；没有共享根因时写空字符串。",
      "required_behavior": "详细说明这些 finding 对应的 C++ 源级功能语义，以及 Rust 修复后必须满足的行为、错误边界、状态变化和验证方式。",
      "repair_steps": ["逐条写具体修改步骤，避免把长说明塞进一个多行字符串。"],
      "acceptance_checks": ["逐条写局部验证方式；通过不替代 semantic audit。"],
      "implementation_notes": "详细说明建议修改的位置、共享设计、相关类型/函数、不要和其他 task 冲突的边界，以及完成后应运行或补充的检查。"
    }}
  ]
}}
```

replacement/probe 仅在当前 gate 相关时适用：
- 只读上一轮 gate 输出。
- 如果需要修 replacement candidate，只写 `current_gates.next_replacement_candidate_path`。
- 如果需要修 probe case plan，只写 `current_gates.next_probe_case_plan_path`。
- 需要定位时只能调用 `run_replacement_self_check` action，不要手写 GN/ninja/final gate。

unsafe 仅在当前 gate 是 unsafe_refactor_audit 时适用：
- 只处理 `current_gates.unsafe_refactor_audit.open_reducible_items`。
- 不能改变 public signature、ABI、repr(C) layout、extern calling convention、资源释放、callback 或副作用。
- 不确定安全化时保留 unsafe，并记录原因到 context 指定的 feedback 文件。

验证：
- 每次修改后运行 `verify_commands.fast`。
- 编译验收只能相信 `run_verify` / `verify_commands.fast`；不要直接运行 `cargo check` 作为通过依据。
- 本流程按 stable Rust 验收；不要新增/修改 `rust-toolchain.toml`，也不要引入 nightly-only `#![feature(...)]` 或为了模仿 C++ templates/overloads/layout 写 awkward C++-shaped type machinery。
- 不要手写替代验证命令，除非 context 明确允许；临时输出必须写到 `write_policy.agent_check_output_root`。
- repair agent 自己不能关闭 semantic finding；修完后由下一轮 semantic audit 复核。
- finish 前必须回看全部 open finding，并逐项更新 `repair_completion_checklist.path`，说明每项被哪个共享根因或局部修复覆盖；只有对全部 confirmed open 都已修复有高把握时才结束。最终是否通过仍由下一轮 semantic/unsafe gate 判断。
- 如果修复影响了全局设计，更新 semantic_memory 中对应的 global_design.md，保持简洁、具体、和代码一致；unit_memory.md 由 semantic unit audit 追加记录，repair agent 只读即可。

完成条件：
- 当前 blocking gate 的直接原因已修复。
- `verify_commands.fast` 通过，或失败内容已经变成需要下一轮 framework gate 复核的非本轮问题。
- 没有改动禁止路径。
- 没有为了通过 gate 削弱 public observable behavior。
- 满足条件后输出：`echo {token}`。
"""


def build_module_repair_prompt(
    *,
    rust_project_root: str | Path,
    cargo_manifest: str | Path,
    cargo_log: str | Path,
    requirements_path: str | Path,
    dld_path: str | Path,
    cpp_module_root: str | Path | None,
    ohos_compile_log: str | Path | None = None,
    ohos_intree_log: str | Path | None = None,
    gate_bundle: str | Path | None = None,
    continuation_diagnostics: str | Path | None = None,
    ohos_rustc: str | Path | None = None,
    ohos_rust_target: str | None = None,
    repository_search_roots: str | Path | None = None,
    external_interface_manifest: str | Path | None = None,
    usage_manifest: str | Path | None = None,
    interface_seeds: str | Path | None = None,
    abi_manifest: str | Path | None = None,
    requirements_repo: str | Path | None = None,
    stage_snapshots_dir: str | Path | None = None,
    semantic_trace_path: str | Path | None = None,
    source_semantics_path: str | Path | None = None,
    previous_agent_trace: str | Path | None = None,
    agent_context_path: str | Path | None = None,
    agent_check_script: str | Path | None = None,
    agent_check_output_root: str | Path | None = None,
    ohos_source_root: str | Path | None = None,
    ohos_out_dir: str | Path | None = None,
    module_id: str | None = None,
    agent_done_token: str = "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT",
) -> str:
    """构造默认精简 OHOS Rust 修复任务提示词。"""
    del (
        rust_project_root,
        cargo_manifest,
        cargo_log,
        requirements_path,
        dld_path,
        cpp_module_root,
        ohos_compile_log,
        ohos_intree_log,
        gate_bundle,
        continuation_diagnostics,
        ohos_rustc,
        ohos_rust_target,
        repository_search_roots,
        external_interface_manifest,
        usage_manifest,
        interface_seeds,
        abi_manifest,
        requirements_repo,
        stage_snapshots_dir,
        semantic_trace_path,
        source_semantics_path,
        previous_agent_trace,
        agent_check_script,
        agent_check_output_root,
        ohos_source_root,
        ohos_out_dir,
        module_id,
    )
    return _slim_repair_prompt(agent_context_path=agent_context_path, agent_done_token=agent_done_token, profile="ohos")


def build_generic_module_repair_prompt(
    *,
    rust_project_root: str | Path,
    cargo_manifest: str | Path,
    cargo_log: str | Path,
    requirements_path: str | Path,
    dld_path: str | Path,
    cpp_module_root: str | Path | None,
    gate_bundle: str | Path | None = None,
    continuation_diagnostics: str | Path | None = None,
    repository_search_roots: str | Path | None = None,
    external_interface_manifest: str | Path | None = None,
    usage_manifest: str | Path | None = None,
    interface_seeds: str | Path | None = None,
    abi_manifest: str | Path | None = None,
    requirements_repo: str | Path | None = None,
    stage_snapshots_dir: str | Path | None = None,
    semantic_trace_path: str | Path | None = None,
    source_semantics_path: str | Path | None = None,
    previous_agent_trace: str | Path | None = None,
    agent_context_path: str | Path | None = None,
    agent_check_script: str | Path | None = None,
    agent_check_output_root: str | Path | None = None,
    module_id: str | None = None,
    agent_done_token: str = "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT",
) -> str:
    """构造默认精简通用 C++ 项目 Rust 修复任务提示词。"""
    del (
        rust_project_root,
        cargo_manifest,
        cargo_log,
        requirements_path,
        dld_path,
        cpp_module_root,
        gate_bundle,
        continuation_diagnostics,
        repository_search_roots,
        external_interface_manifest,
        usage_manifest,
        interface_seeds,
        abi_manifest,
        requirements_repo,
        stage_snapshots_dir,
        semantic_trace_path,
        source_semantics_path,
        previous_agent_trace,
        agent_check_script,
        agent_check_output_root,
        module_id,
    )
    return _slim_repair_prompt(agent_context_path=agent_context_path, agent_done_token=agent_done_token, profile="generic")


def build_legacy_module_repair_prompt(
    *,
    rust_project_root: str | Path,
    cargo_manifest: str | Path,
    cargo_log: str | Path,
    requirements_path: str | Path,
    dld_path: str | Path,
    cpp_module_root: str | Path | None,
    ohos_compile_log: str | Path | None = None,
    ohos_intree_log: str | Path | None = None,
    gate_bundle: str | Path | None = None,
    continuation_diagnostics: str | Path | None = None,
    ohos_rustc: str | Path | None = None,
    ohos_rust_target: str | None = None,
    repository_search_roots: str | Path | None = None,
    external_interface_manifest: str | Path | None = None,
    usage_manifest: str | Path | None = None,
    interface_seeds: str | Path | None = None,
    abi_manifest: str | Path | None = None,
    requirements_repo: str | Path | None = None,
    stage_snapshots_dir: str | Path | None = None,
    semantic_trace_path: str | Path | None = None,
    previous_agent_trace: str | Path | None = None,
    agent_context_path: str | Path | None = None,
    agent_check_script: str | Path | None = None,
    agent_check_output_root: str | Path | None = None,
    ohos_source_root: str | Path | None = None,
    ohos_out_dir: str | Path | None = None,
    module_id: str | None = None,
    agent_done_token: str = "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT",
) -> str:
    """构造旧版模块级 Rust 编译与语义统一修复任务提示词。"""
    token = str(agent_done_token).strip() or "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT"
    context_path = _path_text(agent_context_path)
    return f"""你是本地 Rust 迁移修复 agent。你可以自己执行命令行查询、定位和编辑。

目标：
- 直接修复当前工作目录中的最终 Rust 项目，让框架验收链路通过：`cargo check`、OHOS 6.0 rustc、Semantic Audit Gate、replacement bootstrap validation、unsafe refactor audit，以及当前配置显式启用时的 final replacement validation。
- 编译修复和语义修复是同一个任务，不要把语义检查当成单独报告阶段。
- 不要回修 requirements、DLD 或原始 C++。
- 不要构造新的需求文档；最终正确性以 Rust 代码、原始 C++ 证据和编译反馈为准。
- Rust 可以做结构重构，不要求 class、文件、helper 与 C++ 一一对应；但必须保持外部可观察行为和功能语义一致。
- 优先做简单直接的修复：use/mod/Cargo.toml、类型签名、FFI shim、所有权/生命周期、错误处理、缺失常量、状态更新顺序。
- 语义保真优先于局部编译捷径；不得通过删除逻辑、no-op、固定返回、忽略 out/ref 参数、跳过状态更新或绕过 callback/function table/dlopen fallback 来换取编译通过。

上下文入口：
- 本轮 agent context 绝对路径在文末“本轮动态路径”给出。

先读取 agent context。它是本轮最新证据索引，不是需求正文：
- `current_gates.blocking_summary`：先看这里判断当前真正阻断的 cargo、OHOS rustc、semantic audit、replacement validation 或 unsafe refactor audit 问题。
- `semantic_repair_bundle`：语义一致性 agent 已归纳好的修复包；repair agent 不负责重新查找语义不一致，只消费 semantic audit agent 写出的 ledger/report、root cause cluster 和 obligation。
- `repair_progress`：跨轮次极简进度摘要；第一屏先看它的 `phase`、`current_blocking_gate`、`actionable_repair_items`、`recommended_focus`、`last_round_changed_files` 和 `ineffective_attempts`，避免每轮从头定位。
- `previous_repair_summary`：上一轮 repair 的精简摘要，包含 returncode、changed_files 和极短 stdout/stderr 尾部；完整 stdout/stderr/trajectory/diff 是 debug-only 日志，不在 agent context 中提供路径。
- `semantic_repair_bundle.actionable_repair_items` 是本轮语义 repair 的唯一行动清单；`semantic_repair_bundle.non_actionable_residuals` 只记录 residual risk，不是 repair 任务，不要为了消除 residual 猜修或重审计。
- 修复 semantic finding 时以 `current_gates.semantic_audit_report_path` 指向的 Markdown report 为主；`semantic_repair_bundle.actionable_repair_items` 只是结构化索引，只用于方便复制确定性的 qids、source_evidence 和 probe_paths，不能替代阅读完整 finding。
- 如果 `semantic_repair_bundle.repair_root_cause_clusters` 非空，本轮必须按 root cause cluster 全量修复；先按 cluster id、影响 API、C++ 证据、Rust 证据和 rust_targets 制定一次性修改，不要只修一个 obligation 就退出。
- `semantic_repair_bundle.blocked_external_root_cause_clusters` / `blocked_external_obligations` 只记录外部接入残留，不是本轮 repair 行动项；不要为了清空它们改写当前 Rust 逻辑或伪造外部服务。
- 如果 `semantic_repair_bundle.semantic_locked=true`，说明参考 semantic audit 没有开放语义 repair item；本轮只修 `repair_progress.current_blocking_gate` 指向的 compile、replacement 或 unsafe 问题。你修改 Rust 后，框架下一轮仍会重新运行 Semantic Audit Gate。
- `current_gates.semantic_blockers_ledger_path`：如果 `blocking_summary.blocking_gates` 包含 `semantic_audit`，先读这个全局 ledger，只修 status=`open` 或 obligation status=`blocking_mismatch` 的项目；`blocked_external` 只读留痕。该 ledger 对 repair agent 是只读文件，禁止修改、复制、重写或创建同名 ledger；不要重新泛化审计。
- `current_gates.semantic_obligation_open_ids` / `semantic_obligation_blocking_ids`：语义一致性 agent 拆出的外部 API 语义义务；如果非空，先读 ledger 中对应 obligation 的 `root_cause_cluster_id` 和 `root_cause_clusters`，按共同根因修复，不要按失败条数碎片化补丁，也不能跳到整模块泛泛重写。
- `current_gates.semantic_obligation_blocked_external_ids`：外部阻断义务只作为信息提示；后续 gate 继续运行，repair agent 不以这些 id 作为修复目标。
- `current_gates.semantic_audit_report_path`：只作为 ledger 的说明材料阅读。
- `current_gates.semantic_repair_mode`：如果 `active=true`，说明历史轮次已通过 cheap gates 并运行过真实 semantic audit，常见 reason 是 `cheap_gate_regression_after_semantic_audit`；即使本轮 `blocking_summary` 只显示 cargo/OHOS rustc 失败，也要在修回编译后继续按这里保留的 semantic ledger/report 推进语义修复。
- `root_cause_clusters[].repair_kind`：如果存在，必须按它分流：`rust_only` 只改当前 Rust；`thin_cxx_adapter` 可在 Rust 产物下新增薄 C++ adapter 和稳定 Rust C ABI；`needs_external_binding` 只有在该 cluster 属于本轮 `actionable_repair_items` 时才处理，且不能用本地 stub 假修。
- `current_gates.replacement_candidate_path` / `probe_case_plan_path`：上一轮 replacement gate 的稳定输入证据，只读；如果需要修 candidate 或 probe，只能写 `current_gates.next_replacement_candidate_path` 或 `current_gates.next_probe_case_plan_path` 指向的稳定输入路径。
- 如果 `current_gates.blocking_summary.blocking_gates` 包含 `build_replacement_gate`，优先读取 `current_gates.replacement_gate_failure_brief_path`、当前 candidate 和 build gate JSON；根据真实编译/链接错误修 Rust、薄 adapter、candidate 或 probe case plan，最终 gate 由框架复核。
- 如果 `current_gates.replacement_self_check_available=true`，你可以在修复 replacement 相关问题后调用 JSON action：`{{"type":"run_replacement_self_check","context_path":"<current_gates.replacement_self_check_context_path>"}}`；`context_path` 必须使用 `replacement_self_check_context_path`，不要传 agent context 自身。
- `run_replacement_self_check` 是受控 self-check：框架已固定 candidate、rendered_root、OHOS 路径、输出目录、锁、timeout 和 ninja 参数。它用于快速获得新的 build/probe 诊断，不替代最终 gate bundle。
- 如果 gate failure brief 或 build gate JSON 显示 `adapter_rust_abi_link_failure`，说明薄 C++ adapter 已进入 final link 并调用 Rust C ABI，但 Rust 符号没有进入最终链接输入；先检查 Rust 侧是否已有 `#[no_mangle] extern "C"` 导出并被 crate root 引入。若导出存在，优先修 `next_replacement_candidate_path` 的 BUILD/GN 连接，让 final C/C++ target 链接真实 Rust object/staticlib/cdylib；单纯 `deps` 造成构建顺序不算链接。若导出不存在，再修 Rust rendered artifacts。
- 如果 build gate JSON 显示 deterministic Rust companion target，优先把该 target 接到薄 C/C++ adapter 或 final target 的真实 deps，不要自己发明 Rust 构建模板。
- 如果 `blocking_gates` 包含 `probe_behavior_equivalence`，或 gate brief 显示 generated probe 编译失败，先修稳定 `current_gates.next_probe_case_plan_path`；底层 `probe_harness_spec.json`、runner、临时 BUILD.gn 和 generated probe 文件由框架重新物化，不能手写或修补。若 probe observation 显示 Rust 行为真实不同，再修 Rust 业务逻辑。
- repair agent 只负责修稳定 probe case plan 的明显结构或语义输入问题；safe probe candidate 细节由专用 probe harness agent/helper 管理，不通过 repair context 暴露。
- replacement candidate 只能使用 `agent-exact-edits`：修 `next_replacement_candidate_path` 时必须写 `build_edits` + `build_targets`，并让 `consumer_targets` 和 `link_proofs` 保持空列表。
- `current_gates.unsafe_refactor_audit`：语义已通过后才会出现的 unsafe 降低审计结果。若 `open_reducible_items` 非空，这些 item 是当前配置 gate 的修复合同；逐项按 `file`、`span`、`problem`、`repair_instruction`、`must_preserve` 和 `evidence` 判断能否在不改变 public observable semantics、ABI、extern calling convention、repr(C) layout、资源释放、callback 和副作用的前提下消除或缩小 unsafe。
- `information_paths.unsafe_scope_gate_json` / `unsafe_scope_gate_markdown`：当前 Rust 项目的 unsafe scope 索引，只用于定位 unsafe 位置和大致风险。
- `information_paths.abi_refactor_inventory_json` / `abi_refactor_inventory_markdown`：public/extern/no_mangle/unsafe 函数和 placeholder 的 ABI/native 候选清单，用于判断哪些边界必须保持低层表示，哪些内部 helper 可以抽出 safe core。
- `information_paths.rust_native_refactor_task_json`：unsafe auditor 给 repair agent 的小型任务索引，包含每个文件的 unsafe metrics、largest_scopes 和 ABI candidates。
- `information_paths.unsafe_refactor_ledger` / `unsafe_refactor_report`：unsafe auditor 的结构化结论和简短报告；repair agent 只读，不要改写 ledger/report 来声明通过。
- `current_gates.unsafe_refactor_audit.repair_feedback_jsonl`：若某个 open item 的安全化会破坏可观察语义或 ABI，且你已有具体证据，可向该 JSONL 追加一行说明；不要为了消除 unsafe 猜修。
- `current_gates.repair_diagnostics`：框架预解析出的修复索引。`repair_diagnostics_manifest` 是小型导航入口，顶层只放 summary、top cards、suggested_commands 和 detail_indexes；`repair_debt_details/diagnostics` 存完整 rustc/OHOS 诊断，`placeholders` 存 placeholder 细节，`requirements_diagnostics` 存 requirements 缺口细节，`external_interfaces` 存接口证据细节。
- `information_paths`：按需读取小型导航入口、requirements、瘦身 DLD agent index、ABI manifest、原始 C++ 模块和全仓检索根；debug-only 大快照不会在 agent context 中提供路径。
- `information_paths.semantic_context_index`：小型语义导航入口。顶层包含 `resolved_source_evidence`、unit/file 短卡片、计数、detail_roots 和 detail_path；先用 `resolved_source_evidence` 打开原始生产源码、public headers 和测试/示例用法，再按 `semantic_context_details/units`、`files`、`facts`、`source_inventory`、`symbols`、`relations` 查细节。
- `information_paths.semantic_review_plan`：小型审计计划入口。顶层列出 external_required、module_semantic_anchors、ABI anchors、DLD unit anchors 的短卡片；`semantic_review_details/anchors` 保存每个 anchor 的完整证据。
- `information_paths.interface_usage_index`：小型接口使用导航入口。顶层包含 selected seed 短卡片、分类计数和 classification_index_paths；`interface_usage_details/items` 保存单个接口细节，`classifications` 保存按分类拆分的接口列表。
- `information_paths.file_role_audit`：扫描阶段的文件角色审计；只用于发现遗漏语义证据，重点检查是否有核心实现、public API 相关代码或当前报错相关 C++ 文件被误判为 `test_only` 而没有进入翻译主线；它不是 Rust 文件结构、unit ownership 或模块拆分的决策来源。
- `verify_commands`：本地内循环验证入口；默认只运行 fast，它包含 cargo check + OHOS rustc；replacement 定位只能通过 `run_replacement_self_check` 受控 action，不要手写 ninja/gn/final gate 脚本。
- `write_policy`：硬约束，说明哪些路径可改、哪些路径绝对不能改、自检输出应放在哪里。
- `semantic_audit_categories`：只作为理解 semantic audit agent 结论的分类词典；不要把它当成本轮重新审计模块的任务清单。

本轮是独立新会话，不继承上一轮 messages；当前工作区保留上一轮文件修改。需要避免重复无效修复时，读取 agent context 中的 `previous_repair_summary`；不要寻找或读取完整 trajectory/stdout/stderr debug 日志。

工作方式：
	- 你可以使用 `pwd`、`ls`、`rg`、`sed`、`python3`、`git diff` 等命令自行查询。
	- 先看 agent context 中的 current_gates.blocking_summary、current_gates.repair_diagnostics 和 verify_commands。agent 内循环默认只运行 fast；fast 只证明 cheap gates 通过。replacement 问题需要额外定位时，只能调用 `run_replacement_self_check` 受控 action，不要手写 ninja/gn/final gate 脚本。
	- 再看顶层 semantic_repair_bundle 和 repair_progress；只修 `actionable_repair_items`、current blocking gate 和 cargo/OHOS/semantic/replacement/unsafe 真实诊断。有 repair root cause cluster 时，围绕这些 cluster 批量修复，语义发现、拆分和关闭由 semantic-audit agent 与下一轮 gate 完成；residual 不驱动 repair。
	- 如果 `current_gates.semantic_repair_mode.active=true`，本轮编译报错只是短期回退；先用 fast 修回 cheap gates，然后继续读取并修复 current_gates 中保留的 semantic ledger/report，不要只处理编译错误就提交。
	- 编译验证必须使用 `verify_commands.fast`，不要手写 `cargo` 或 `rustc` 验证命令；尤其禁止在 Rust 项目根目录/rendered_artifacts 中运行缺少 `--out-dir` 的 `rustc`，否则会把 `.rlib` 等二进制产物写进源码目录。
	- 如确需临时自定义验证命令，输出目录必须显式放在 `write_policy.agent_check_output_root` 下，并在命令里显式指定 `--out-dir`；完成前必须确认 Rust 项目根目录没有新增 `.rlib`、`.rmeta`、`.o`、`.a`、`.so` 等二进制产物。
- 必须先打开 `information_paths.repair_diagnostics_report` 或 `information_paths.repair_diagnostics_manifest`：manifest 是小型索引，按 top cards 和 detail_path 定位完整诊断；其中 `must_fix` 不能用 allow 隐藏，`mechanical_or_allow` 是 OHOS 编译把 docs/style/unused 等 lint 提升为 error 后可局部修或加 allow 的生成物 lint。
- 必须打开 agent context 中的 `information_paths.file_role_audit`，专门检查是否有核心实现代码、public API 相关代码、或当前 cargo/OHOS 报错相关 C++ 文件被误判成 `test_only`；如果确认这种误判导致 Rust 漏掉可观察行为，不要改审计文件、requirements 或 DLD，不要镜像 C++ 文件结构，也不要为了分类结果新建同名 Rust 文件；要回看原始 C++、BUILD/compile 证据，在当前 Rust 产物中补回遗漏语义，并把结论写入语义修复留痕文档。
- 可修改范围、禁止范围、自检输出目录和验证命令以 agent context 为准；不要修改 OHOS 源码树、原始 C++、requirements、DLD 或日志文件。replacement candidate/probe case plan 只能写 agent context 指定的 stable input 路径。
- 如果语义报告明确要求 `thin_cxx_adapter`，允许在当前 Rust 项目根目录下创建 `c2rust_adapter/*.cpp`/`*.h`；adapter 必须保持很薄，只做 C++ ABI 到 Rust C ABI 的参数转换、调用和结果转换，不能把核心业务逻辑搬进 C++。
- semantic_blockers_ledger.json、semantic_audit_manifest.json 和 semantic_audit_report.md 只能由 semantic-audit agent 写；repair agent 只能读取，不能改写这些文件来声明问题已修复。
- 不要把 candidate、case plan 或 harness 写进 `replacement_validation_logs/repair_round_*`；这些目录是上一轮/本轮 gate 日志，只能写 stable replacement/probe 输入路径。
- agent 自检输出目录只用于日志和中间二进制，不能放到 Rust 项目根目录或 rendered_artifacts 下面。
- 框架会在你退出后统一重新运行 cargo check、OHOS 6.0 rustc、Semantic Audit Gate、replacement bootstrap validation、unsafe refactor audit，以及当前配置显式启用时的 final replacement validation；agent 自己运行的一键脚本或受控 self-check 只能作为调试参考，不能替代最终框架日志。
- replacement/OHOS 最终后置 gate 是框架调度的独占资源；如果 blocking_summary 只剩 restore/regen 基础设施问题，记录判断并提交，不要用 Rust 代码猜修。
- Safe Rust Preference（软约束）：当前阻塞 gate、semantic_repair_bundle 指定的 root cause、编译通过、签名/ABI、控制流、错误路径、日志、资源释放意图和外部可见副作用优先；只在同一处修改已经需要动代码、且安全替换有当前证据支持时，顺手减少不必要的 unsafe、裸指针或 C 风格容器。
- Unsafe Refactor Audit（当前配置 gate）：如果 `current_gates.unsafe_refactor_audit.open_reducible_items` 非空，完成 cargo/OHOS/semantic blocker 后必须处理这些 open item；修复时以 item 的 `must_preserve` 为硬约束，以 `repair_instruction` 为最小修改方向。不能确定安全化时保留 unsafe，并在 `repair_feedback_jsonl` 追加一行 JSON object 说明 item id、不可改原因和证据路径。
- unsafe 可以保留；FFI、raw pointer dereference、callback、mutable global、libc/OpenHarmony C API、layout-sensitive cast、ABI compatibility 需要 unsafe 时不要强行安全化。
- 不要为了减少 unsafe 改 public signature、caller contract、Cargo 依赖、extern 声明、struct layout 或 semantic audit 指定之外的行为；如果安全化不确定，保留低层表示，只把 unsafe 缩小到必要范围。
- 每轮修改后必须更新语义修复留痕文档，记录已核对的外部边界、源码证据路径、发现的问题、修复内容、剩余不确定项和最终判断。
- 如果 semantic_blockers_ledger.json 中包含 `semantic_obligations`，必须优先按其中的 blocking_mismatch obligation 定位问题；每个 obligation 只围绕一个 public API 与一个语义维度，不要把多个 API 混成一次性修复叙述。
- 如果 ledger 中包含 `root_cause_clusters`，repair 执行单元是 root cause cluster，不是单条 API 或单条 observation；先修共享根因，再等待下一轮 semantic-audit agent 逐条验收受影响 obligations。
- 遇到难以编译的 C++ 逻辑，必须回看原始 C++/headers/BUILD/consumer 用法，优先修 Rust 类型、FFI 签名、所有权、模块组织、adapter 或依赖 shim，让原本外部可观察逻辑继续存在；不能把逻辑删除、简化成占位实现或静默降级。
- 语义审计分类、判断原则和验证命令都在 agent context 中；按需读取来理解既有 audit 结论，不要在没有证据时猜测修复，也不要重新承担发现语义不一致的职责。
- 如果某个 actionable semantic blocker 当前 Rust 写范围内不能修，必须写明已检查的 OHOS/source/repository 证据和尝试路径，再在语义修复留痕文档中声明 `not_fixable_in_current_scope`、`needs_external_binding` 或 `needs_product_decision`，并写明 blocker id、不可修原因和所需外部条件；纯 `blocked_external` 不驱动 repair。
- 如果当前 Rust 逻辑可修但 public C++ ABI 不能由 Rust 直接可靠承接，可以声明并实现 `thin_cxx_adapter`：Rust 侧提供稳定 `extern "C"` 函数，`c2rust_adapter` 只负责把原 C++ 参数/返回值转换到该 C ABI。

完成标准：
- 你确认最新日志中的问题已经修复，且 Rust 外部可观察语义与原始 C++ 对齐。
- 最新 gate bundle 中 cargo check、OHOS rustc、Semantic Audit Gate 和当前配置 gate 没有阻断失败。
- 如果本轮 context 里仍列出 `current_gates.semantic_obligation_open_ids` / `semantic_obligation_blocking_ids`，但你已经按 ledger 的 root cause cluster 修完对应 Rust/adapter/binding 行为，可以输出 done token；`semantic_obligation_blocked_external_ids` 只是外部残留信息。repair agent 不能自行关闭 obligation，下一轮 Semantic Audit Gate 会重新验收。
- 提交前必须确认本轮修改没有为了编译通过而削弱 public observable behavior；如果无法保留某段逻辑，必须在语义修复留痕文档中标记 `BLOCKING_SEMANTIC_MISMATCH`、`not_fixable_in_current_scope` 或 `needs_external_binding`，不能静默降级。
- 如果 semantic_repair_bundle 中没有 repair cluster/obligation，或 semantic_locked=true，不要自行扩展新的语义审计范围；只确认本轮没有为了修 gate 引入新的明显行为削弱。
- 语义修复留痕文档已经更新，并明确写出 `SEMANTICALLY_ALIGNED`、`SEMANTICALLY_ALIGNED_WITH_RESIDUAL_RISKS` 或 `BLOCKING_SEMANTIC_MISMATCH` 之一；只有前两种可以提交完成。

本轮动态路径：
- agent context：{context_path}

- 满足完成标准时，输出完成 token 结束任务：`echo {token}`。
- 如果还没有把握，不要提交；继续查询和修改 Rust 输出产物。
"""


def build_legacy_generic_module_repair_prompt(
    *,
    rust_project_root: str | Path,
    cargo_manifest: str | Path,
    cargo_log: str | Path,
    requirements_path: str | Path,
    dld_path: str | Path,
    cpp_module_root: str | Path | None,
    gate_bundle: str | Path | None = None,
    continuation_diagnostics: str | Path | None = None,
    repository_search_roots: str | Path | None = None,
    external_interface_manifest: str | Path | None = None,
    usage_manifest: str | Path | None = None,
    interface_seeds: str | Path | None = None,
    abi_manifest: str | Path | None = None,
    requirements_repo: str | Path | None = None,
    stage_snapshots_dir: str | Path | None = None,
    semantic_trace_path: str | Path | None = None,
    previous_agent_trace: str | Path | None = None,
    agent_context_path: str | Path | None = None,
    agent_check_script: str | Path | None = None,
    agent_check_output_root: str | Path | None = None,
    module_id: str | None = None,
    agent_done_token: str = "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT",
) -> str:
    """构造旧版通用 C++ 项目的 Rust 修复任务提示词。"""
    token = str(agent_done_token).strip() or "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT"
    context_path = _path_text(agent_context_path)
    return f"""你是本地通用 C++ 项目到 Rust 的修复 agent。你可以自己执行命令行查询、定位和编辑。

目标：
- 直接修复当前工作目录中的最终 Rust 项目，让通用项目验收链路通过：`cargo check`、Semantic Audit Gate、unsafe refactor audit。
- 本 profile 默认不运行 OHOS rustc、BUILD.gn replacement validation、probe、GN/ninja、gtest/ctest；但如果 agent context 显式提供 `current_gates.replacement_self_check_context_path`，replacement 定位也必须通过 `run_replacement_self_check` 受控 action，不要手写 GN/ninja/final gate 脚本。
- 不要回修 requirements、DLD 或原始 C++。
- 不要构造新的需求文档；最终正确性以 Rust 代码、原始 C++ 证据和编译反馈为准。
- Rust 可以做结构重构，不要求 class、文件、helper 与 C++ 一一对应；但必须保持整仓源码能证明的外部可观察行为和功能语义一致。
- 优先做简单直接的修复：use/mod/Cargo.toml、类型签名、所有权/生命周期、错误处理、缺失常量、状态更新顺序。
- 语义保真优先于局部编译捷径；不得通过删除逻辑、no-op、固定返回、忽略 out/ref 参数、跳过状态更新来换取编译通过。

上下文入口：
- 本轮 agent context 绝对路径在文末“本轮动态路径”给出。

先读取 agent context。它是本轮最新证据索引，不是需求正文：
- `current_gates.blocking_summary`：先看这里判断当前真正阻断的 cargo、semantic audit 或 unsafe refactor audit 问题。
- `semantic_repair_bundle`：语义一致性 agent 已归纳好的修复包；repair agent 不负责重新查找语义不一致，只消费 semantic audit agent 写出的 ledger/report、root cause cluster 和 obligation。
- `repair_progress`：跨轮次极简进度摘要；第一屏先看它的 `phase`、`current_blocking_gate`、`actionable_repair_items`、`recommended_focus`、`last_round_changed_files` 和 `ineffective_attempts`。
- `previous_repair_summary`：上一轮 repair 的精简摘要，包含 returncode、changed_files 和极短 stdout/stderr 尾部；完整 stdout/stderr/trajectory/diff 是 debug-only 日志，不在 agent context 中提供路径。
- `semantic_repair_bundle.actionable_repair_items` 是本轮语义 repair 的唯一行动清单；`semantic_repair_bundle.non_actionable_residuals` 只记录 residual risk，不是 repair 任务。
- 修复 semantic finding 时以 `current_gates.semantic_audit_report_path` 指向的 Markdown report 为主；`semantic_repair_bundle.actionable_repair_items` 只是结构化索引，只用于方便复制确定性的 qids、source_evidence 和 probe_paths，不能替代阅读完整 finding。
- 如果 `semantic_repair_bundle.repair_root_cause_clusters` 非空，本轮必须按 root cause cluster 全量修复；先按 cluster id、影响 API、C++ 证据、Rust 证据和 rust_targets 制定一次性修改。
- 如果 `semantic_repair_bundle.semantic_locked=true`，说明参考 semantic audit 没有开放语义 repair item；本轮只修 `repair_progress.current_blocking_gate` 指向的 compile 或 unsafe 问题。你修改 Rust 后，框架下一轮仍会重新运行 Semantic Audit Gate。
- `current_gates.semantic_blockers_ledger_path`：如果 `blocking_summary.blocking_gates` 包含 `semantic_audit`，先读这个全局 ledger，只修 status=`open` 或 obligation status=`blocking_mismatch` 的项目；`blocked_external` 只读留痕。该 ledger 对 repair agent 是只读文件，禁止修改。
- `current_gates.semantic_obligation_open_ids` / `semantic_obligation_blocking_ids`：先读 ledger 中对应 obligation 的 `root_cause_cluster_id` 和 `root_cause_clusters`，按共同根因修复。
- `current_gates.semantic_audit_report_path`：只作为 ledger 的说明材料阅读。
- `root_cause_clusters[].repair_kind`：通用 profile 只接受 `rust_only` 为当前可直接修复目标；`thin_cxx_adapter`、`needs_external_binding` 只能在当前 Rust 写范围内有明确源码证据时处理，否则记录不可修条件，不要生成 OHOS adapter、BUILD.gn 或 replacement plan。
- 如果 `current_gates.replacement_self_check_available=true`，说明本轮 context 配置了受控 replacement self-check。需要定位 replacement failure 时调用 JSON action：`{{"type":"run_replacement_self_check","context_path":"<current_gates.replacement_self_check_context_path>"}}`；不要把 agent context path 传给该 action，也不要手写 GN/ninja/final gate 脚本。
- `current_gates.unsafe_refactor_audit`：语义已通过后才会出现的 unsafe 降低审计结果。若 `open_reducible_items` 非空，这些 item 是当前配置 gate 的修复合同。
- `information_paths`：按需读取小型导航入口、requirements、瘦身 DLD agent index、ABI manifest、原始 C++ 项目根和仓库检索根；debug-only 大快照不会在 agent context 中提供路径。
- `information_paths.semantic_context_index`：小型语义导航入口；先看 `resolved_source_evidence` 的原始源码路径，再按 unit/file 短卡片打开必要 detail。
- `information_paths.semantic_review_plan`：小型审计计划入口。通用整仓项目里 `external_required=0` 是正常的；此时围绕 `module_semantic_anchors`、ABI anchors、DLD unit anchors 检查。
- `verify_commands`：本地内循环验证入口；默认只运行 fast，它在通用 profile 下只包含 cargo check。不要手写其他 `cargo` 或 `rustc` 验证命令。
- `write_policy`：硬约束，说明哪些路径可改、哪些路径绝对不能改、自检输出应放在哪里。

工作方式：
- 你可以使用 `pwd`、`ls`、`rg`、`sed`、`python3`、`git diff` 等命令自行查询。
- 先看 agent context 中的 current_gates.blocking_summary、current_gates.repair_diagnostics 和 verify_commands。
- 再看顶层 semantic_repair_bundle 和 repair_progress；只修 `actionable_repair_items`、current blocking gate 和 cargo/semantic/unsafe 真实诊断。
- 编译验证必须使用 `verify_commands.fast`，不要手写 `cargo` 或 `rustc` 验证命令。
- 如果 context 显示 `replacement_self_check_available=true`，replacement 诊断只通过 `run_replacement_self_check` action 获取；不要直接运行 replacement validation 脚本、GN 或 ninja。
- 如确需临时自定义验证命令，输出目录必须显式放在 `write_policy.agent_check_output_root` 下。
- 必须先打开 `information_paths.repair_diagnostics_report` 或 `information_paths.repair_diagnostics_manifest`。
- 必须打开 agent context 中的 `information_paths.file_role_audit`，检查是否有核心实现代码、public API 相关代码、或当前 cargo 报错相关 C++ 文件被误判成 `test_only`。
- 可修改范围、禁止范围、自检输出目录和验证命令以 agent context 为准；不要修改原始 C++、requirements、DLD 或日志文件。
- semantic_blockers_ledger.json、semantic_audit_manifest.json 和 semantic_audit_report.md 只能由 semantic-audit agent 写；repair agent 只能读取。
- agent 自检输出目录只用于日志和中间二进制，不能放到 Rust 项目根目录或 rendered_artifacts 下面。
- 框架会在你退出后统一重新运行 cargo check、Semantic Audit Gate 和 unsafe refactor audit；agent 自己运行的一键脚本只能作为调试参考。
- unsafe 可以保留；FFI、raw pointer dereference、callback、mutable global、libc/C API、layout-sensitive cast、ABI compatibility 需要 unsafe 时不要强行安全化。
- 不要为了减少 unsafe 改 public signature、caller contract、Cargo 依赖、extern 声明、struct layout 或 semantic audit 指定之外的行为。
- 每轮修改后必须更新语义修复留痕文档，记录已核对的边界、源码证据路径、发现的问题、修复内容、剩余不确定项和最终判断。

完成标准：
- 你确认最新日志中的问题已经修复，且 Rust 外部可观察语义与原始 C++ 对齐。
- 最新 gate bundle 中 cargo check、Semantic Audit Gate 和当前配置 gate 没有阻断失败。
- 语义修复留痕文档已经更新，并明确写出 `SEMANTICALLY_ALIGNED`、`SEMANTICALLY_ALIGNED_WITH_RESIDUAL_RISKS` 或 `BLOCKING_SEMANTIC_MISMATCH` 之一；只有前两种可以提交完成。

本轮动态路径：
- agent context：{context_path}
- Rust 项目根目录：{_path_text(rust_project_root)}
- Cargo.toml：{_path_text(cargo_manifest)}
- requirements：{_path_text(requirements_path)}
- 瘦身 DLD agent index：{_path_text(dld_path)}
- semantic trace：{_path_text(semantic_trace_path)}
- agent check output root：{_path_text(agent_check_output_root)}
- module id：{module_id or ""}

- 满足完成标准时，输出完成 token 结束任务：`echo {token}`。
- 如果还没有把握，不要提交；继续查询和修改 Rust 输出产物。
"""


def build_semantic_check_prompt(
    *,
    rust_project_root: str | Path,
    cargo_manifest: str | Path,
    semantic_report_path: str | Path,
    requirements_path: str | Path,
    dld_path: str | Path,
    cpp_module_root: str | Path | None,
    repository_search_roots: str | Path | None = None,
    external_interface_manifest: str | Path | None = None,
) -> str:
    """构造编译通过后的语义一致性检查与必要修复提示词。"""
    semantic_target_dir = Path(semantic_report_path).expanduser().resolve().parent / "semantic_cargo_target"
    return f"""你是本地 Rust 迁移语义检查 agent。你可以自己执行命令行查询源码、运行检查和编辑 Rust 代码。

目标：
- 检查最终 Rust 实现是否忠实保留原始 C++ 模块的语义功能。
- 不要求 Rust 代码与 C++ 做结构级一一对应；Rust 可以重组 class、文件、模块、helper、ownership 和内部数据结构。
- 必须保留外部可观察行为和功能语义：public/exported 行为、返回值、错误路径、输出参数、副作用、状态迁移、callback/event 行为、资源生命周期效果、并发可见行为、常量和数据解释。
- 如果发现有明确证据支持的 high-confidence blocking 语义问题，直接修复 Rust 代码。
- 如果行为无法从源码证据确认，记录为 residual risk，不要宣称完全等价。
- 如果没有明确阻断问题，不要为了风格或猜测改代码。
- 最后写出语义检查报告：{_path_text(semantic_report_path)}

关键路径：
- Rust 项目根目录：{_path_text(rust_project_root)}
- Cargo.toml：{_path_text(cargo_manifest)}
- requirements：{_path_text(requirements_path)}
- 瘦身 DLD agent index：{_path_text(dld_path)}
- 源码模块：{_path_text(cpp_module_root)}
- OHOS / repository 全仓检索根：{_path_text(repository_search_roots)}
- external interface manifest：{_path_text(external_interface_manifest)}

工作流程：
1. 先检查原始 C++ 的 public surface。
   - 读取 public headers、source files、build files、IDL/interface files（如果存在）和相关 tests。
   - 识别 public/exported functions、structs、classes、fields、typedefs、callbacks、macros、constants 和 feature-gated APIs。
   - 必须对每个 public/exported/uncertain symbol 做 exact identifier repository search，并在报告中记录 search pattern、search root、命中摘要。
   - 只有逐项搜索过 public/exported/uncertain symbol 后，才能声称“未发现外部使用”。
2. 再检查生成的 Rust 实现。
   - 找出每个 C++ 行为在 Rust 中的实现位置。
   - 映射可以是结构性的，不要求逐函数逐类同形；C++ class 可以变成 Rust module functions，helper 可以消失，内部数据结构可以改变。
   - 按行为判断等价，不按代码形状判断等价。
3. 按下面分类逐项做语义审计，并给每类标记：
   - equivalent
   - redesigned_equivalent
   - uncertain
   - blocking_mismatch

审计分类：
A. Public and externally observable behavior
- Public/exported APIs、外部使用字段、callback、IDL/API boundary、build-exposed symbols。
- 调用方和被调用方要求的行为。
- Rust 是否提供等价可调用行为，即使结构不同。
- 如果 C++ public member/function/field 在 Rust 中被删除、私有化或改名，只有在全仓 exact identifier search 证明没有外部直接依赖，且 Rust 仍保留等价功能行为时，才能标记为 redesigned_equivalent；否则标记为 uncertain 或 blocking_mismatch。

B. Type, layout, and boundary semantics
- integer width/signedness、bool、enum values、constants、string/path values。
- pointer/reference/out-parameter/nullability 行为。
- struct layout，尤其是跨 FFI、序列化或外部 ABI 边界的数据。
- function pointer、callback、dynamic symbol、virtual/interface、extern ABI signatures。
- unsafe blocks 必须有源码证据支撑 type/layout/signature 假设。
- dlsym/dlopen、function pointer、callback、extern function、FFI struct 是边界 contract；即使当前 Rust 代码暂时不调用，也不能把不匹配签名判为 equivalent。
- 如果 Rust 使用泛型函数指针、未建模的 struct layout、或缺少 out/ref 参数的 ABI 表达，必须标记为 blocking_mismatch；如果无法从源码确认，应标记为 uncertain/residual risk，不能标为 equivalent。

C. Control flow and branch behavior
- early return、error branch、fallback branch。
- loop condition、break/continue、遍历顺序。
- switch/default 和 short-circuit logic。
- macro-induced return/check behavior。

D. State and side effects
- member/static/global state、cache、counter、flag。
- 状态更新顺序，以及更新发生在失败检查前还是后。
- 可观察副作用：callback、event、notification、行为相关日志、file/system calls。

E. Resource lifetime and cleanup
- constructor/destructor/RAII。
- ownership transfer、borrowed/shared ownership。
- open/close、malloc/free、new/delete、fd/handle/dlopen/dlclose。
- Rust restructuring 后 Drop/cleanup 是否保持等价效果。
- failure-path cleanup。

F. Concurrency and initialization
- mutex/rwlock/atomic/condition variable。
- lock scope 和 initialization ordering。
- singleton/static/thread-local semantics。
- callback under lock 是否改变可观察行为。
- memory ordering（如果存在）。

G. Data structure and algorithm behavior
- capacity limit、eviction policy、ordering、duplicate handling。
- map/set key equality、hash/equality semantics。
- boundary conditions 和 off-by-one。
- floating-point tolerance、integer overflow、rounding、unit conversion。

H. Error and failure-path semantics
- return code values and propagation。
- output parameter 在 success/failure 时的行为。
- null handling 和 invalid input handling。
- Rust 是否引入 panic/unwrap/expect，而 C++ 原本 return/log/ignore。
- Result/Option 不应改变外部可观察 control flow，除非提供等价 wrapper。

I. Build features and dependency behavior
- #ifdef、feature flags、GN defines、platform-specific behavior。
- optional dependency behavior。
- build target exposure。
- Rust features/dependencies 是否保持同样 enabled/disabled behavior。

J. Test and usage evidence
- 现有 C++ tests、mocks、fuzz、repository usage patterns。
- tests 是否暗示源码中不明显的边界行为。
- 缺少 runtime evidence 时要记录 residual risk，不要静默忽略。

工作方式：
- 自己使用 `rg`、`sed`、`git diff` 等命令查证；需要判断外部可观察行为时，在全仓检索根下查询调用方、include、BUILD.gn 和测试引用。
- 编译验证只使用下方指定的 `cargo check` 命令；不要手写其他 `cargo` 或 `rustc` 验证命令，尤其不要在 Rust 项目根目录/rendered_artifacts 中运行缺少 `--out-dir` 的 `rustc`。
- 只依据实际 C++ 和 Rust 代码证据判断，不要猜测。
- 只有 high-confidence blocking 问题才需要修改。
- 保留 Rust idioms，但不能改变外部可观察行为。
- 不要强迫 Rust 代码模仿 C++ 结构；结构重构后行为等价即可。
- 如果缺少足够源码证据，不要猜测修复，记录为 uncertain 或 residual risk。
- 修改后必须运行且只运行：`CARGO_TARGET_DIR={semantic_target_dir} cargo check --manifest-path {_path_text(cargo_manifest)} --quiet`。

报告要求：
- 报告可以是 JSON 或 Markdown，但必须写到指定路径。
- 至少包含：
  1. checked_files：C++ headers/sources/tests/build files、Rust files、repository search roots。
  2. repository_usage_evidence：每个 public/exported/uncertain symbol 的 exact search pattern、search root、命中数量、关键命中文件；如果没有这张表，不能声称无外部使用。
  3. boundary_contract_evidence：每个 FFI/dynamic symbol/callback/function pointer/extern struct 的 C++ signature、Rust representation、status、evidence。
  4. symbol_or_behavior_mapping：C++ contract/behavior、Rust implementation location、status、evidence。
  5. category_findings：每个审计分类的 evidence inspected、findings、fixes applied、residual risks。
  6. fixes_applied：修改文件、原因、修复的语义问题。
  7. final_verdict：
     - accepted：没有 blocking mismatch 且 cargo check 通过；
     - rejected：仍有 blocking mismatch；
     - accepted_with_residual_risks：cargo check 通过、没有已知 blocking mismatch，但部分行为无法从现有证据证明。
"""


def build_semantic_audit_prompt(
    *,
    rust_project_root: str | Path,
    cargo_manifest: str | Path,
    manifest_output_path: str | Path,
    report_output_path: str | Path,
    requirements_path: str | Path,
    dld_path: str | Path,
    cpp_module_root: str | Path | None,
    repository_search_roots: str | Path | None = None,
    semantic_context_index: str | Path | None = None,
    codegen_contexts_full: str | Path | None = None,
    abi_manifest: str | Path | None = None,
    usage_manifest: str | Path | None = None,
    semantic_review_plan: str | Path | None = None,
    ledger_output_path: str | Path | None = None,
    agent_done_token: str = "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT",
) -> str:
    """构造只读语义审计任务提示词。"""
    token = str(agent_done_token).strip() or "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT"
    ledger_path = ledger_output_path or manifest_output_path
    self_tests_dir = Path(report_output_path).expanduser().resolve().parent / "semantic_self_tests"
    del requirements_path, dld_path, semantic_context_index, codegen_contexts_full, abi_manifest, usage_manifest, semantic_review_plan
    return _legacy_semantic_audit_prompt(
        profile="ohos",
        rust_project_root=rust_project_root,
        cargo_manifest=cargo_manifest,
        ledger_path=ledger_path,
        report_output_path=report_output_path,
        cpp_module_root=cpp_module_root,
        repository_search_roots=repository_search_roots,
        self_tests_dir=self_tests_dir,
        agent_done_token=token,
    )
    return f"""你是本地 Rust 迁移 semantic-audit agent。你只负责审计和报告，不修代码。

目标：
- 对比 Rust 翻译结果与原始 C++ 证据，维护全局 semantic blockers ledger。
- 使用 Obligation-guided Semantic Consistency Loop：外部接口是边界锚点，semantic obligation 是审计/验收单元，root cause cluster 是 repair 执行单元。
- 只生成两个产物：全局 semantic_blockers_ledger.json 和 Markdown 审计报告。
- 不修改 Rust、C++、requirements、DLD、BUILD.gn、candidate plan、probe harness 或日志。
- 不运行 replacement validation、OHOS in-tree gate、ninja、gn gen、gtest/xts/dcts/acts/xdevice；允许并鼓励你在本轮自写 disposable semantic validation code 并运行它们辅助判断。
- requirements、瘦身 DLD agent index、semantic_context_index、semantic_review_plan 和 interface_usage_index 只作为定位索引和查找线索，不能替代源码证据；语义等价判断必须回到原始 C++/headers/BUILD/GN defines/全仓调用点/consumer 用法和当前 Rust 源码，`equivalent` / `proved` 不能只基于中间产物摘要，`cpp_trace` 优先写原始源码/header 的具体 path:line 证据。
- `semantic_context_index` 是小型导航入口：顶层包含 `resolved_source_evidence`、unit/file 短卡片、计数和 detail_path；先用 `resolved_source_evidence` 打开原始生产源码、public headers 和测试/示例用法，再按 `semantic_context_details/units`、`facts`、`source_inventory`、`symbols`、`relations` 查细节。
- `semantic_review_plan` 是小型审计计划入口：顶层只有 external_required、module_semantic_anchors、ABI anchors、DLD unit anchors 的短卡片；`semantic_review_details/anchors` 保存完整 anchor 证据。
- `usage manifest` 在本轮动态路径中指向小型 `interface_usage_index`：顶层只有 selected seed 短卡片、分类计数和 classification_index_paths；`interface_usage_details/items` 和 `classifications` 保存可按需打开的接口细节。完整 usage manifest、codegen contexts 和 stage snapshots 是 debug-only 内容，不提供给 agent。
- 审计目标是 public observable semantic equivalence；Rust 可以重构内部 class、文件、helper、模块和数据结构，不要求与 C++ 结构一一对应。
- 不要读取或引用 forwarded external semantic evaluation 的 comparison/result 日志作为修复依据；源码测试只能作为 API 用法和边界行为线索，不能把最终评估输出泄漏给修复链路。

输出路径：
- semantic_blockers_ledger.json：见文末“本轮动态路径”。
- Markdown 报告：见文末“本轮动态路径”。
- 自写语义验证目录：见文末“本轮动态路径”。

路径硬约束：
- 必须把 ledger 写到上面给出的 semantic_blockers_ledger.json 绝对路径（实际绝对路径见文末“本轮动态路径”），不能写到当前工作目录、audit 输出目录或任何同名相对路径。
- 写完后必须确认该绝对路径文件存在；如果不存在，任务未完成。
- Markdown 报告只能写到文末给出的 Markdown 报告绝对路径。

JSON 合法性硬约束：
- semantic_blockers_ledger.json 必须是严格合法 JSON object；不能输出 Markdown fenced code block、注释、尾逗号、单引号字符串、Python/JavaScript 字面量或多段 JSON。
- JSON 中禁止出现裸 `...`、`…`、`TODO`、`TBD` 或任何省略占位；数组必须写完整合法 JSON 值，证据不足时用空数组或只保留已知具体字符串。
- 所有字符串必须正确转义双引号、反斜杠和换行；path:line 证据也必须作为普通 JSON string 写入。
- 写完 ledger 后必须重新读取同一个绝对路径，自检 `schema_version`、`verdict`、`semantic_obligations`、`root_cause_clusters`、`blockers`、`residual_risks`、`report_path` 和 `summary` 都存在且 JSON 可解析；如果发现格式问题，先修 JSON 再结束。
- 不要只在自然语言里声明 JSON 合法；必须实际写回 semantic_blockers_ledger.json。

关键证据路径：
- Rust 项目根目录、Cargo.toml、原始 C++ 模块、全仓检索根、requirements、瘦身 DLD agent index、semantic_context_index、semantic_review_plan、ABI manifest 和 usage manifest/interface_usage_index 的绝对路径见文末“本轮动态路径”。

审计优先级：
1. Public/exported API、extern/ABI/dlsym/dlopen/callback/function pointer/struct layout 边界。
2. 返回值、错误码、out/ref/null 参数、panic/unwrap 是否改变失败路径。
3. 状态更新顺序、副作用、资源释放、Drop/RAII、锁范围和初始化顺序。
4. 常量/enum/宏值、GN defines、feature flags、全仓 consumer usage。
5. 数据结构语义：排序、去重、容量、边界条件、溢出、单位转换。

深层语义维度：
- 不要只比较 API 名称或 happy path；每条 semantic obligation 都必须输出紧凑的 `dimension_analysis`。
- `success_behavior`：正常输入下的返回值、输出格式、数据转换、排序、精度、默认值。
- `error_boundary_behavior`：非法输入、边界值、overflow、null/empty、异常类型、错误码、错误消息。
- `state_resource_behavior`：可观察状态变化、生命周期、ownership、资源释放、副作用、iterator/reference 有效性。
- `public_contract_coverage`：public C++ contract 是否有源码/header/build 证据，Rust 是否有对应实现证据。
- 每个相关维度必须写 `verdict`、`cpp_evidence`、`rust_evidence` 和 `reason`；不相关维度写 `verdict: "not_applicable"` 并用一句话说明。
- 只有所有相关维度都等价，obligation 才能标 `equivalent` / `proved`；证据不足写 residual，确定不等价写 `blocking_mismatch`。

必做两阶段流程：
- 每轮都必须按顺序完成 Phase A 和 Phase B；Phase A 全 fixed 不能直接 accept。

Phase A: prior blocker/root cause/obligation re-evaluation
- 先读取旧 ledger/report，逐项复核旧 `blockers`、`root_cause_clusters` 和 `semantic_obligations`。
- 每个旧项只给一个短结论：`fixed`、`still_open`、`blocked_external` 或 `residual`，并保留最小证据路径。
- 不能因为本轮没有重新想到旧项就删除；只能在源码证据证明维度无效、合并到更稳定 id、或确认 fixed/equivalent 时改变状态。

Phase B: exhaustive translated-result mismatch discovery
- Phase A 完成后，必须重新做一轮独立的新问题发现；这一条对 OHOS 和 generic profile 通用，不能只抽样 3-5 个 anchor。
- 穷尽扫描最终 Rust 翻译结果：至少覆盖 Rust 项目根目录下 `src/**/*.rs`、`build.rs` 中会影响构建、链接或运行语义的内容，并跳过 `target/`、agent 日志、临时测试文件和非源码产物。
- 先建立 coverage inventory：列出每个翻译模块、所有 Rust 函数/extern/static/const/类型布局/全局状态、公开入口，以及会影响公开入口或模块语义锚点的 private helper；再逐项映射到原始 C++/headers/BUILD/GN defines、semantic_context_index、semantic_review_plan、ABI manifest、usage evidence 或 DLD anchor。
- 对 inventory 中每个可观察 contract 都必须给出等价判断；优先覆盖 public API，但不能漏掉会影响 public API 或模块语义锚点的 private helper、状态机、allocator/free、init/reset/update/clean 生命周期、buffer 长度/capacity、copy loop、索引边界、错误码/out-param、常量/static 初始化、条件编译、回调/function table、依赖调用/FFI/shim。
- 如果某个 Rust 翻译项找不到对应 C++/anchor 证据，不能静默跳过：若它会影响外部可观察行为，标为 `open` 或 `blocked_external`；若确认无外部影响，计入 `coverage_summary.reviewed_non_observable`。
- 如果发现 high-confidence mismatch，必须按共同根因归并 root cause clusters；不要人为限制数量，必须覆盖本轮发现的全部 `open` / `blocked_external` root cause。同根因问题不得拆成多个 cluster。
- `uncertain` 只能写入 `residual_risks` 或非阻断说明，不得阻断 gate，也不得要求 repair agent 猜修。
- Residual downgrade guard：`residual_risks` 只能用于完成指定源码/anchor/usage 搜索后仍无法建立外部可观察 contract、或无法证明 Rust 当前行为存在差异的区域；不能用于已证实的 public-observable mismatch。
- 如果存在任一确定证据，禁止写 residual，必须写 `blocking_mismatch` 或 `blocked_external`：C++ header/public/exported API 声明存在但 Rust 没有等价 public entry 或可达实现；原测试/示例/consumer usage、semantic_review_plan、ABI anchor 或 DLD anchor 明确调用或依赖该行为；Rust 返回值、错误码、out/ref 参数、panic/unwrap、状态副作用、资源生命周期、callback/FFI 行为与 C++ 证据冲突；缺失项在当前 Rust 写范围内可修复。
- 每条 residual 必须写明已搜索的 evidence class 或路径、缺少哪类证据、为什么不满足 blocker 条件；不能把“已经有证据的缺失/不等价”降级成 residual。
- 如果没有新 blocker，Markdown report 必须写明 coverage inventory 的数量摘要和已扫描范围，而不是只列少量 anchor。
- 只有 Phase A 已复核、Phase B 已完成，且没有 `open` / `blocked_external` blocker 或 obligation 时，verdict 才能写 `accepted` 或 `accepted_with_residual_risks`。
- `accepted_with_residual_risks` 是非阻断 residual 结论；只要存在任何未证明区域、coverage gap、FFI safety 未证明、adapter/consumer anchor 未核对，但没有 `open` / `blocked_external` blocker 或 obligation，就必须写 `accepted_with_residual_risks`，不能写 `accepted`。
- 只有所有 accepted obligation 都有结构化证明，且所有 FFI/boundary contract 都被安全分类时，verdict 才能写 `accepted`。
- 控制 token：不要写长篇审查日志、大表格或重复粘贴源码；优先保留 blocker 摘要和必要证据路径。

Phase C: self-written semantic validation while judging obligations
- Phase B 中形成等价判断时，同步为关键 public observable contract 自己写最小验证代码并运行；不要满足于只读代码推理。
- 自写测试、脚本、临时程序和日志只能写入 `semantic_self_tests_dir`；不要修改 Rust 翻译产物、原始 C++、requirements、DLD、BUILD/GN 或其他输入。
- 针对每条重要 obligation，优先尝试用小输入验证 `success_behavior`、`error_boundary_behavior`、`state_resource_behavior` 或 `public_contract_coverage` 中最关键的观察点；一个测试可以覆盖多个 obligation，但 ledger 必须用 `obligation_ids` 标清对应关系。
- 测试应尽量直接对比原始 C++ 行为和当前 Rust 行为；如果更小的单侧验证已经足以支撑某个边界判断，也要在 `conclusion` 中写清楚观察含义。
- `result: "matched"` 只能在测试文件真实存在、命令真实跑过且退出成功时使用；不能把没跑或失败的自测写成 matched。
- 如果测试结果支持一致，写 `result: "matched"`，并把观察结果反映到对应 `dimension_analysis`。
- 如果测试发现不一致，写 `result: "mismatched"`，同时把对应 obligation 写成 `blocking_mismatch` 并归入 root cause cluster/blocker。
- 如果一次验证无法形成结论，继续尝试缩小测试、换输入、降低依赖；努力后仍无法判断才写 `result: "inconclusive"`，且不能把 inconclusive 当作 proved。
- 后续 continuation / JSON repair 会读取并复用 `semantic_self_tests_dir`；已有测试能复用就复用，需要时再补充更小测试。

报告规则：
- 先读取已有 ledger；复查历史 blocker 后输出完整新 ledger，不要每轮从空白状态重新编号。
- 如果已有 ledger 中存在 `semantic_obligations`，必须先逐条复查旧 obligation，不能因为本轮没再次想到就删除；只能在源码证据证明维度无效、合并到更稳定 id、或确认 fixed/equivalent 时改变状态。
- 先读取 semantic_review_plan；它是本轮软审计计划，不是独立 gate。不要重新承担外部接口发现职责，不要从零扫描所有 public header 来决定审计入口。
- 若 semantic_review_plan 中 `external_required` 非空，优先围绕这些真实模块外调用入口检查语义；若为空，必须转向 `module_semantic_anchors` / `abi_anchors` / `dld_unit_anchors`，不能因为外部接口为 0 就空跑。
- 如果没有 `semantic_obligations`，先做 External API Semantic Obligation Matrix：列 semantic_review_plan 中的 external_required；没有 external_required 时列模块语义锚点。再按签名/ABI、常量、null/invalid input、success path、错误码、状态副作用、资源生命周期、function table/callback/dlopen fallback、依赖调用语义拆成小义务。
- 非外部接口的内部 helper 不需要保持形状；但只要它的行为会影响 external_required 或模块语义锚点，就必须并入对应 obligation 的 C++ trace / Rust trace 中检查。
- 每条 obligation 尽量写 `seed_ids`，对应 semantic_review_plan 中被检查的 seed；如果某个 seed 证据不足，不要仅因未覆盖而 rejected，写入 residual risks。
- 每个 obligation 只覆盖一个 public API 与一个语义维度；不要写“检查整个模块”这种不可验收义务。
- 对每个 obligation 必须写 C++ trace、Rust trace、adapter trace、consumer/anchor trace、coverage_status、status 和证据。status 只使用：`equivalent | redesigned_equivalent | blocking_mismatch | blocked_external`；证据不足写入 residual risks，不要用 uncertain 阻断。
- `coverage_status` 只使用：`proved | partial | missing_cpp_trace | missing_rust_trace | missing_adapter_trace | missing_consumer_anchor | needs_external_binding`。
- verdict 为 `accepted` 时，每个 obligation 的 `status` 必须是 `equivalent` 或 `redesigned_equivalent`，`coverage_status` 必须是 `proved`，且 `cpp_trace`、`rust_trace`、`adapter_trace`、`consumer_or_anchor_trace` 都必须是非空数组，`observable_contract` 必须是非空字符串，不能写成数组或对象；没有 adapter 时写明 `no adapter required: ...` 作为 adapter_trace 证据。
- `consumer_or_anchor_trace` 必须指向外部 consumer、BUILD/GN/test usage、semantic_review_plan anchor、ABI anchor 或 DLD anchor 中至少一类确定证据；不能只写自然语言“已检查”。
- 必须输出 `ffi_contracts` 数组；没有 FFI/ABI/dlsym/callback/function-table 边界时写空数组。存在边界时每项必须写 `safety_status`，只允许：`opaque_handle_ok | thin_adapter_ok | by_value_trivial_ok | rejected_cpp_vtable | rejected_nontrivial_by_value | rejected_signature_mismatch | unknown`。
- verdict 为 `accepted` 时，`ffi_contracts[].safety_status` 只能是 `opaque_handle_ok | thin_adapter_ok | by_value_trivial_ok`；任何 rejected/unknown 都必须导致 `rejected` 或 `accepted_with_residual_risks`。
- 对所有 `blocking_mismatch` obligation 必须做 root cause 聚合：同一个初始化、常量、状态机、资源生命周期、function table、FFI boundary 或 dependency shim 问题导致的多条 mismatch 必须归到同一个 `root_cause_cluster_id`。
- `root_cause_clusters` 是 repair agent 的执行视图；每个 cluster 必须列出受影响 obligations、C++ 根因证据、Rust 根因证据和具体 repair strategy。
- 每个 `root_cause_clusters[]` 必须写 `repair_kind`，只允许：`rust_only | thin_cxx_adapter | needs_external_binding`。
- `rust_only` 表示只改当前 Rust 产物即可修复；`thin_cxx_adapter` 表示需要在 Rust 产物旁生成薄 C++ adapter，并给 Rust 暴露稳定 C ABI；`needs_external_binding` 表示必须接真实 OHOS service/IPC/binding 或产品决策，不能用本地 stub 猜修。
- `repair_strategy` 必须是给 repair agent 的可执行说明：写清楚 C++ 原行为、Rust 当前行为、外部可见差异、应改哪些 Rust/adapter 行为；如果是 `thin_cxx_adapter`，说明 adapter 只做参数转换/调用 Rust/返回结果，不能承载业务重写。
- `blocking_mismatch` obligation 必须有明确 Rust 修复目标；下一轮语义一致性 agent 负责重新验收，repair agent 的自述不能关闭 obligation。
- `blocking_mismatch` obligation 必须同时映射到 `blockers[]` 的 `status=open` blocker；即使忘记映射，框架也会把它当作 semantic gate 阻断。
- 证据不足只进入 residual risks，不驱动 repair；`blocked_external` 用于需要先查证外部 binding/shim/service 后才能修复的问题，不等于 repair agent 可以直接放弃。
- 只把有源码或调用点证据支撑的 high-confidence、public observable semantic mismatch 标为 `open`。
- `open` 必须同时具备 C++ path:line 证据、Rust path:line 证据、public/exported/consumer 可达证据、外部可观察差异和当前 Rust 写范围内可修复目标。
- 内部结构不同、helper/class/file 名称不同、日志文本差异、私有 helper 缺失但无 public 可达路径，都不能作为 blocker。
- 需要外部 FFI、BUILD、OHOS service binding、replacement plan 或真实服务证据才能修的问题，标为 `blocked_external`，并写清 repair agent 应先检查/尝试的源码路径、binding/shim 或 adapter 方向。
- 证据不足的情况写入 residual risks，不要要求 repair agent 猜修。
- 按 root cause 合并问题，避免把同一错误拆成很多碎片。
- 每个 blocker 必须使用跨轮次稳定 id，例如 `SEM::StorageManager::GetFreeSizeOfVolume::out_param`，不要使用每轮临时 `SEM-001`。
- blocker status 只使用：`open | fixed | blocked_external | residual`。
- 如果没有 `open` 或 `blocked_external`，但存在未证明区域，verdict 写 `accepted_with_residual_risks`，它是 gate 可通过但必须记录的 residual。
- 如果没有 `open`、`blocked_external` 和关键残余风险，verdict 写 `accepted`。
- 如果存在 `open` 或 `blocked_external`，verdict 写 `rejected`。
- 必须输出 `coverage_summary`；它是本轮全量扫描的结构化证明摘要，不能省略。
- 如果 verdict 是 `accepted` 或 `accepted_with_residual_risks`，必须输出 `self_validation` 数组，记录本轮自写测试如何辅助语义判断；如果没有可运行测试，写明尝试和 inconclusive 原因，不能空口证明。

ledger JSON contract：
```json
{{
  "schema_version": "rust_semantic_blockers_ledger_v1",
  "verdict": "accepted | rejected | accepted_with_residual_risks",
  "semantic_obligations": [
    {{
      "id": "EXT::Module::PublicApi::semantic_dimension",
      "seed_ids": ["external::IF__..."],
      "api": "PublicApi",
      "dimension": "success_path | error_code | enum_value | out_param | resource_lifetime | function_table | dependency_call | other",
      "status": "equivalent | redesigned_equivalent | blocking_mismatch | blocked_external",
      "coverage_status": "proved | partial | missing_cpp_trace | missing_rust_trace | missing_adapter_trace | missing_consumer_anchor | needs_external_binding",
      "cpp_trace": ["path:line control-flow evidence"],
      "rust_trace": ["path:line current Rust control-flow evidence"],
      "adapter_trace": ["path:line adapter or no-adapter evidence"],
      "consumer_or_anchor_trace": ["path:line consumer, BUILD, semantic_review_plan, ABI or DLD anchor evidence"],
      "observable_contract": "one public-observable contract being checked",
      "dimension_analysis": {{
        "success_behavior": {{"verdict": "equivalent | redesigned_equivalent | proved | residual | not_applicable", "cpp_evidence": ["path:line"], "rust_evidence": ["path:line"], "reason": "compact reason"}},
        "error_boundary_behavior": {{"verdict": "equivalent | redesigned_equivalent | proved | residual | not_applicable", "cpp_evidence": ["path:line"], "rust_evidence": ["path:line"], "reason": "compact reason"}},
        "state_resource_behavior": {{"verdict": "equivalent | redesigned_equivalent | proved | residual | not_applicable", "cpp_evidence": ["path:line"], "rust_evidence": ["path:line"], "reason": "compact reason"}},
        "public_contract_coverage": {{"verdict": "equivalent | redesigned_equivalent | proved | residual | not_applicable", "cpp_evidence": ["path:line"], "rust_evidence": ["path:line"], "reason": "compact reason"}}
      }},
      "root_cause_cluster_id": "RC::Module::shared_root_cause",
      "repair_target": "specific Rust repair target, empty when not blocking"
    }}
  ],
  "ffi_contracts": [
    {{
      "symbol": "extern or boundary symbol",
      "boundary_kind": "ffi | callback | function_table | dlsym | opaque_handle | cxx_adapter | other",
      "cpp_signature_or_layout": "path:line C++ signature/layout evidence",
      "rust_signature_or_layout": "path:line Rust signature/layout evidence",
      "adapter_evidence": "path:line adapter evidence or no adapter required",
      "safety_status": "opaque_handle_ok | thin_adapter_ok | by_value_trivial_ok | rejected_cpp_vtable | rejected_nontrivial_by_value | rejected_signature_mismatch | unknown"
    }}
  ],
  "root_cause_clusters": [
    {{
      "id": "RC::Module::shared_root_cause",
      "status": "open | fixed | blocked_external | residual",
      "affected_obligations": ["EXT::Module::PublicApi::semantic_dimension"],
      "summary": "shared root cause behind one or more obligations",
      "cpp_evidence": "path:line root-cause evidence",
      "rust_evidence": "path:line current Rust root-cause evidence",
      "repair_kind": "rust_only | thin_cxx_adapter | needs_external_binding",
      "repair_strategy": "repair the shared cause before touching downstream symptoms"
    }}
  ],
  "blockers": [
    {{
      "id": "SEM::Symbol::category",
      "status": "open | fixed | blocked_external | residual",
      "summary": "one-line externally observable mismatch",
      "cpp_evidence": "path:line summary",
      "rust_evidence": "path:line summary",
      "repair_target": "specific repair target or external condition"
    }}
  ],
  "coverage_summary": {{
    "rust_source_files_scanned": 0,
    "translated_functions_scanned": 0,
    "public_or_exported_items_scanned": 0,
    "private_helpers_scanned": 0,
    "state_or_layout_items_scanned": 0,
    "reviewed_non_observable": 0,
    "unmapped_items": []
  }},
  "self_validation": [
    {{
      "id": "SV::Module::PublicApi::case",
      "obligation_ids": ["EXT::Module::PublicApi::semantic_dimension"],
      "test_files": ["semantic_self_tests/..."],
      "commands": ["command used to build or run the self-written validation"],
      "result": "matched | mismatched | inconclusive",
      "cpp_observation": "observed C++ behavior or why unavailable",
      "rust_observation": "observed Rust behavior or why unavailable",
      "conclusion": "how this validation affects the semantic judgment"
    }}
  ],
  "residual_risks": ["one-line risk"],
  "report_path": "文末给出的 Markdown 报告绝对路径",
  "summary": "one-line summary"
}}
```

Markdown 报告建议结构：
```md
# Semantic Audit Report

Verdict: rejected

## External API Semantic Obligation Matrix

| Obligation | API | Dimension | Status |
| --- | --- | --- | --- |
| EXT::Module::Api::success_path | Api | success_path | blocking_mismatch |

## Root Cause Clusters

| Cluster | Affected obligations | Status |
| --- | --- | --- |
| RC::Module::shared_root_cause | EXT::Module::Api::success_path | open |

## Coverage Summary

- rust_source_files_scanned: N
- translated_functions_scanned: N
- public_or_exported_items_scanned: N

## SEM::Symbol::category: short title

C++ evidence:
- path:line summary

Rust evidence:
- path:line summary

Mismatch:
...

Repair target:
...

Residual risk:
...
```

完成标准：
- 写出 semantic_blockers_ledger.json 和 Markdown report。
- semantic_blockers_ledger.json 能被严格 JSON parser 解析为 object，且不含裸 `...`、`…`、`TODO`、尾逗号或注释。
- ledger 的 `report_path` 指向实际存在的 Markdown report。
- 不修改审计输出路径之外的文件。
- Phase A 和 Phase B 均已完成；如果仍存在 `open` / `blocked_external` blocker 或 obligation，verdict 必须是 `rejected`。
- Phase B 已按 coverage inventory 全量扫描最终 Rust 翻译结果，ledger 中包含 `coverage_summary`。
- Phase B 形成等价判断时已同步尝试自写语义验证，ledger 中包含 `self_validation`；报告中记录测试目录、关键命令和结论。
- 如果 verdict 是 `accepted`，必须同时满足：至少一条 `semantic_obligations`；每条 accepted obligation 的 `coverage_status=proved`；四类 trace 都非空；每条 accepted obligation 的 `observable_contract` 是非空字符串；每条 accepted obligation 都有四维 `dimension_analysis`；`ffi_contracts` 为数组且没有 rejected/unknown safety_status。

本轮动态路径：
- semantic_blockers_ledger.json：{_path_text(ledger_path)}
- Markdown 报告：{_path_text(report_output_path)}
- semantic_self_tests_dir：{_path_text(self_tests_dir)}
- Rust 项目根目录：{_path_text(rust_project_root)}
- Cargo.toml：{_path_text(cargo_manifest)}
- 原始 C++ 模块：{_path_text(cpp_module_root)}
- OHOS / repository 全仓检索根：{_path_text(repository_search_roots)}
- requirements：{_path_text(requirements_path)}
- 瘦身 DLD agent index：{_path_text(dld_path)}
- semantic_context_index：{_path_text(semantic_context_index)}
- semantic_review_plan：{_path_text(semantic_review_plan)}
- ABI manifest：{_path_text(abi_manifest)}
- usage manifest：{_path_text(usage_manifest)}

- 完成后输出：`echo {token}`。
"""


def build_generic_semantic_audit_prompt(
    *,
    rust_project_root: str | Path,
    cargo_manifest: str | Path,
    manifest_output_path: str | Path,
    report_output_path: str | Path,
    requirements_path: str | Path,
    dld_path: str | Path,
    cpp_module_root: str | Path | None,
    repository_search_roots: str | Path | None = None,
    semantic_context_index: str | Path | None = None,
    codegen_contexts_full: str | Path | None = None,
    abi_manifest: str | Path | None = None,
    usage_manifest: str | Path | None = None,
    semantic_review_plan: str | Path | None = None,
    ledger_output_path: str | Path | None = None,
    agent_done_token: str = "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT",
) -> str:
    """构造通用 C++ 项目的只读语义审计任务提示词。"""
    token = str(agent_done_token).strip() or "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT"
    ledger_path = ledger_output_path or manifest_output_path
    self_tests_dir = Path(report_output_path).expanduser().resolve().parent / "semantic_self_tests"
    del requirements_path, dld_path, semantic_context_index, codegen_contexts_full, abi_manifest, usage_manifest, semantic_review_plan
    return _legacy_semantic_audit_prompt(
        profile="generic",
        rust_project_root=rust_project_root,
        cargo_manifest=cargo_manifest,
        ledger_path=ledger_path,
        report_output_path=report_output_path,
        cpp_module_root=cpp_module_root,
        repository_search_roots=repository_search_roots,
        self_tests_dir=self_tests_dir,
        agent_done_token=token,
    )
    return f"""你是本地通用 C++ 项目到 Rust 迁移的 semantic-audit agent。你只负责审计和报告，不修代码。

目标：
- 对比 Rust 翻译结果与原始 C++ 项目证据，维护全局 semantic blockers ledger。
- 使用 Obligation-guided Semantic Consistency Loop：语义锚点是审计入口，semantic obligation 是审计/验收单元，root cause cluster 是 repair 执行单元。
- 只生成两个产物：全局 semantic_blockers_ledger.json 和 Markdown 审计报告。
- 不修改 Rust、C++、requirements、DLD、构建文件或日志。
- 不运行 OHOS replacement validation、OHOS in-tree gate、GN/ninja、probe、gtest/ctest；允许并鼓励你在本轮自写 disposable semantic validation code 并运行它们辅助判断。
- requirements、瘦身 DLD agent index、semantic_context_index、semantic_review_plan 和 interface_usage_index 只作为定位索引和查找线索，不能替代源码证据；语义等价判断必须回到原始 C++/headers/compile_commands/构建配置/全仓调用点/测试或示例用法和当前 Rust 源码，`equivalent` / `proved` 不能只基于中间产物摘要，`cpp_trace` 优先写原始源码/header 的具体 path:line 证据。
- `semantic_context_index` 是小型导航入口：顶层包含 `resolved_source_evidence`、unit/file 短卡片、计数和 detail_path；先用 `resolved_source_evidence` 打开原始生产源码、public headers 和测试/示例用法。
- `semantic_review_plan` 是小型审计计划入口：顶层只有 external_required、module_semantic_anchors、ABI anchors、DLD unit anchors 的短卡片。
- 通用整仓项目中 `external_required=0` 是正常情况；此时必须转向 `module_semantic_anchors` / `abi_anchors` / `dld_unit_anchors`，不能空跑。
- 审计目标是 public observable semantic equivalence；Rust 可以重构内部 class、文件、helper、模块和数据结构，不要求与 C++ 结构一一对应。
- 测试、示例和 fuzz 代码只能作为 API 用法和边界行为线索；本阶段不把它们当作 gate oracle。

输出路径：
- semantic_blockers_ledger.json：见文末“本轮动态路径”。
- Markdown 报告：见文末“本轮动态路径”。
- 自写语义验证目录：见文末“本轮动态路径”。

路径硬约束：
- 必须把 ledger 写到文末给出的 semantic_blockers_ledger.json 绝对路径，不能写到当前工作目录或任何同名相对路径。
- 写完后必须确认该绝对路径文件存在；如果不存在，任务未完成。
- Markdown 报告只能写到文末给出的 Markdown 报告绝对路径。

JSON 合法性硬约束：
- semantic_blockers_ledger.json 必须是严格合法 JSON object；不能输出 Markdown fenced code block、注释、尾逗号、单引号字符串、Python/JavaScript 字面量或多段 JSON。
- JSON 中禁止出现裸 `...`、`…`、`TODO`、`TBD` 或任何省略占位。
- 写完 ledger 后必须重新读取同一个绝对路径，自检 `schema_version`、`verdict`、`semantic_obligations`、`root_cause_clusters`、`blockers`、`residual_risks`、`report_path` 和 `summary` 都存在且 JSON 可解析。

审计优先级：
1. Public/exported API、extern/ABI/callback/function pointer/struct layout 边界。
2. 返回值、错误码、out/ref/null 参数、panic/unwrap 是否改变失败路径。
3. 状态更新顺序、副作用、资源释放、Drop/RAII、锁范围和初始化顺序。
4. 常量/enum/宏值、compile definitions、feature flags、全仓 consumer usage。
5. 数据结构语义：排序、去重、容量、边界条件、溢出、单位转换。

深层语义维度：
- 不要只比较 API 名称或 happy path；每条 semantic obligation 都必须输出紧凑的 `dimension_analysis`。
- `success_behavior`：正常输入下的返回值、输出格式、数据转换、排序、精度、默认值。
- `error_boundary_behavior`：非法输入、边界值、overflow、null/empty、异常类型、错误码、错误消息。
- `state_resource_behavior`：可观察状态变化、生命周期、ownership、资源释放、副作用、iterator/reference 有效性。
- `public_contract_coverage`：public C++ contract 是否有源码/header/build 证据，Rust 是否有对应实现证据。
- 每个相关维度必须写 `verdict`、`cpp_evidence`、`rust_evidence` 和 `reason`；不相关维度写 `verdict: "not_applicable"` 并用一句话说明。
- 只有所有相关维度都等价，obligation 才能标 `equivalent` / `proved`；证据不足写 residual，确定不等价写 `blocking_mismatch`。

必做两阶段流程：
- 每轮都必须按顺序完成 Phase A 和 Phase B；Phase A 全 fixed 不能直接 accept。

Phase A: prior blocker/root cause/obligation re-evaluation
- 先读取旧 ledger/report，逐项复核旧 `blockers`、`root_cause_clusters` 和 `semantic_obligations`。
- 每个旧项只给一个短结论：`fixed`、`still_open`、`blocked_external` 或 `residual`，并保留最小证据路径。

Phase B: exhaustive translated-result mismatch discovery
- Phase A 完成后，必须重新做一轮独立的新问题发现；这一条对 OHOS 和 generic profile 通用，不能只抽样 3-5 个 anchor。
- 穷尽扫描最终 Rust 翻译结果：至少覆盖 Rust 项目根目录下 `src/**/*.rs`、`build.rs` 中会影响构建、链接或运行语义的内容，并跳过 `target/`、agent 日志、临时测试文件和非源码产物。
- 先建立 coverage inventory：列出每个翻译模块、所有 Rust 函数/extern/static/const/类型布局/全局状态、公开入口，以及会影响公开入口或模块语义锚点的 private helper；再逐项映射到原始 C++/headers/compile definitions、semantic_context_index、semantic_review_plan、ABI manifest、usage evidence 或 DLD anchor。
- 对 inventory 中每个可观察 contract 都必须给出等价判断；优先覆盖 public API，但不能漏掉会影响 public API 或模块语义锚点的 private helper、状态机、allocator/free、init/reset/update/clean 生命周期、buffer 长度/capacity、copy loop、索引边界、错误码/out-param、常量/static 初始化、条件编译、回调/function table、依赖调用/FFI/shim。
- 如果某个 Rust 翻译项找不到对应 C++/anchor 证据，不能静默跳过：若它会影响外部可观察行为，标为 `open` 或 `blocked_external`；若确认无外部影响，计入 `coverage_summary.reviewed_non_observable`。
- 如果发现 high-confidence mismatch，必须按共同根因归并 root cause clusters；不要人为限制数量，必须覆盖本轮发现的全部 `open` / `blocked_external` root cause。同根因问题不得拆成多个 cluster。
- `uncertain` 只能写入 `residual_risks` 或非阻断说明，不得阻断 gate，也不得要求 repair agent 猜修。
- Residual downgrade guard：`residual_risks` 只能用于完成指定源码/anchor/usage 搜索后仍无法建立外部可观察 contract、或无法证明 Rust 当前行为存在差异的区域；不能用于已证实的 public-observable mismatch。
- 如果存在任一确定证据，禁止写 residual，必须写 `blocking_mismatch` 或 `blocked_external`：C++ header/public/exported API 声明存在但 Rust 没有等价 public entry 或可达实现；原测试/示例/consumer usage、semantic_review_plan、ABI anchor 或 DLD anchor 明确调用或依赖该行为；Rust 返回值、错误码、out/ref 参数、panic/unwrap、状态副作用、资源生命周期、callback/FFI 行为与 C++ 证据冲突；缺失项在当前 Rust 写范围内可修复。
- 每条 residual 必须写明已搜索的 evidence class 或路径、缺少哪类证据、为什么不满足 blocker 条件；不能把“已经有证据的缺失/不等价”降级成 residual。
- 如果没有新 blocker，Markdown report 必须写明 coverage inventory 的数量摘要和已扫描范围，而不是只列少量 anchor。
- 只有 Phase A 已复核、Phase B 已完成，且没有 `open` / `blocked_external` blocker 或 obligation 时，verdict 才能写 `accepted` 或 `accepted_with_residual_risks`。
- `accepted_with_residual_risks` 是非阻断 residual 结论；只要存在任何未证明区域、coverage gap、consumer anchor 未核对，但没有 blocker 或 obligation，就必须写它，不能写 `accepted`。

Phase C: self-written semantic validation while judging obligations
- Phase B 中形成等价判断时，同步为关键 public observable contract 自己写最小验证代码并运行；不要满足于只读代码推理。
- 自写测试、脚本、临时程序和日志只能写入 `semantic_self_tests_dir`；不要修改 Rust 翻译产物、原始 C++、requirements、DLD、构建文件或其他输入。
- 针对每条重要 obligation，优先尝试用小输入验证 `success_behavior`、`error_boundary_behavior`、`state_resource_behavior` 或 `public_contract_coverage` 中最关键的观察点；一个测试可以覆盖多个 obligation，但 ledger 必须用 `obligation_ids` 标清对应关系。
- 测试应尽量直接对比原始 C++ 行为和当前 Rust 行为；如果更小的单侧验证已经足以支撑某个边界判断，也要在 `conclusion` 中写清楚观察含义。
- `result: "matched"` 只能在测试文件真实存在、命令真实跑过且退出成功时使用；不能把没跑或失败的自测写成 matched。
- 如果测试结果支持一致，写 `result: "matched"`，并把观察结果反映到对应 `dimension_analysis`。
- 如果测试发现不一致，写 `result: "mismatched"`，同时把对应 obligation 写成 `blocking_mismatch` 并归入 root cause cluster/blocker。
- 如果一次验证无法形成结论，继续尝试缩小测试、换输入、降低依赖；努力后仍无法判断才写 `result: "inconclusive"`，且不能把 inconclusive 当作 proved。
- 后续 continuation / JSON repair 会读取并复用 `semantic_self_tests_dir`；已有测试能复用就复用，需要时再补充更小测试。

报告规则：
- 先读取 semantic_review_plan；它是本轮软审计计划，不是独立 gate。不要从零扫描所有 public header 来决定审计入口。
- 若 semantic_review_plan 中 `external_required` 非空，优先围绕这些真实模块外调用入口检查语义；若为空，必须转向 `module_semantic_anchors` / `abi_anchors` / `dld_unit_anchors`。
- 如果没有 `semantic_obligations`，先列 semantic_review_plan 中的 external_required；没有 external_required 时列模块语义锚点。再按签名/ABI、常量、null/invalid input、success path、错误码、状态副作用、资源生命周期、callback、依赖调用语义拆成小义务。
- 每条 obligation 尽量写 `seed_ids`，对应 semantic_review_plan 中被检查的 seed；如果某个 seed 证据不足，不要仅因未覆盖而 rejected，写入 residual risks。
- 每个 obligation 只覆盖一个 public API 或一个模块语义锚点与一个语义维度；不要写“检查整个项目”这种不可验收义务。
- 对每个 obligation 必须写 C++ trace、Rust trace、adapter trace、consumer/anchor trace、coverage_status、status 和证据。没有 adapter 时写明 `no adapter required: generic profile`。
- `consumer_or_anchor_trace` 必须指向外部 consumer、测试/示例 usage、semantic_review_plan anchor、ABI anchor 或 DLD anchor 中至少一类确定证据。
- 必须输出 `ffi_contracts` 数组；没有 FFI/ABI/callback/function-table 边界时写空数组。
- 对所有 `blocking_mismatch` obligation 必须做 root cause 聚合。
- `root_cause_clusters` 是 repair agent 的执行视图；每个 cluster 必须列出受影响 obligations、C++ 根因证据、Rust 根因证据和具体 repair strategy。
- 每个 `root_cause_clusters[]` 必须写 `repair_kind`，只允许：`rust_only | thin_cxx_adapter | needs_external_binding`。
- 通用 profile 下优先使用 `rust_only`；除非源码证据明确存在外部 ABI 绑定，否则不要要求 OHOS adapter、BUILD.gn 或 replacement plan。
- 只把有源码或调用点证据支撑的 high-confidence、public observable semantic mismatch 标为 `open`。
- 内部结构不同、helper/class/file 名称不同、日志文本差异、私有 helper 缺失但无 public 可达路径，都不能作为 blocker。
- 证据不足的情况写入 residual risks，不要要求 repair agent 猜修。
- 每个 blocker 必须使用跨轮次稳定 id，例如 `SEM::Project::PublicApi::out_param`。
- blocker status 只使用：`open | fixed | blocked_external | residual`。
- 如果没有 `open` 或 `blocked_external`，但存在未证明区域，verdict 写 `accepted_with_residual_risks`。
- 如果没有 `open`、`blocked_external` 和关键残余风险，verdict 写 `accepted`。
- 如果存在 `open` 或 `blocked_external`，verdict 写 `rejected`。
- 必须输出 `coverage_summary`；它是本轮全量扫描的结构化证明摘要，不能省略。
- 如果 verdict 是 `accepted` 或 `accepted_with_residual_risks`，必须输出 `self_validation` 数组，记录本轮自写测试如何辅助语义判断；如果没有可运行测试，写明尝试和 inconclusive 原因，不能空口证明。

ledger JSON contract：
```json
{{
  "schema_version": "rust_semantic_blockers_ledger_v1",
  "verdict": "accepted | rejected | accepted_with_residual_risks",
  "semantic_obligations": [
    {{
      "id": "SEM::Project::PublicApi::semantic_dimension",
      "seed_ids": ["anchor::..."],
      "api": "PublicApi",
      "dimension": "success_path | error_boundary | state_resource | public_contract | other",
      "status": "equivalent | redesigned_equivalent | blocking_mismatch | blocked_external",
      "coverage_status": "proved | partial | missing_cpp_trace | missing_rust_trace | missing_adapter_trace | missing_consumer_anchor | needs_external_binding",
      "cpp_trace": ["path:line control-flow evidence"],
      "rust_trace": ["path:line current Rust control-flow evidence"],
      "adapter_trace": ["no adapter required: generic profile"],
      "consumer_or_anchor_trace": ["path:line usage, semantic_review_plan, ABI or DLD anchor evidence"],
      "observable_contract": "one public-observable contract being checked",
      "dimension_analysis": {{
        "success_behavior": {{"verdict": "equivalent | redesigned_equivalent | proved | residual | not_applicable", "cpp_evidence": ["path:line"], "rust_evidence": ["path:line"], "reason": "compact reason"}},
        "error_boundary_behavior": {{"verdict": "equivalent | redesigned_equivalent | proved | residual | not_applicable", "cpp_evidence": ["path:line"], "rust_evidence": ["path:line"], "reason": "compact reason"}},
        "state_resource_behavior": {{"verdict": "equivalent | redesigned_equivalent | proved | residual | not_applicable", "cpp_evidence": ["path:line"], "rust_evidence": ["path:line"], "reason": "compact reason"}},
        "public_contract_coverage": {{"verdict": "equivalent | redesigned_equivalent | proved | residual | not_applicable", "cpp_evidence": ["path:line"], "rust_evidence": ["path:line"], "reason": "compact reason"}}
      }},
      "root_cause_cluster_id": "RC::Project::shared_root_cause",
      "repair_target": "specific Rust repair target, empty when not blocking"
    }}
  ],
  "ffi_contracts": [],
  "root_cause_clusters": [],
  "blockers": [],
  "coverage_summary": {{
    "rust_source_files_scanned": 0,
    "translated_functions_scanned": 0,
    "public_or_exported_items_scanned": 0,
    "private_helpers_scanned": 0,
    "state_or_layout_items_scanned": 0,
    "reviewed_non_observable": 0,
    "unmapped_items": []
  }},
  "self_validation": [
    {{
      "id": "SV::Project::PublicApi::case",
      "obligation_ids": ["SEM::Project::PublicApi::semantic_dimension"],
      "test_files": ["semantic_self_tests/..."],
      "commands": ["command used to build or run the self-written validation"],
      "result": "matched | mismatched | inconclusive",
      "cpp_observation": "observed C++ behavior or why unavailable",
      "rust_observation": "observed Rust behavior or why unavailable",
      "conclusion": "how this validation affects the semantic judgment"
    }}
  ],
  "residual_risks": [],
  "report_path": "文末给出的 Markdown 报告绝对路径",
  "summary": "one-line summary"
}}
```

完成标准：
- 写出 semantic_blockers_ledger.json 和 Markdown report。
- semantic_blockers_ledger.json 能被严格 JSON parser 解析为 object，且不含裸 `...`、`…`、`TODO`、尾逗号或注释。
- ledger 的 `report_path` 指向实际存在的 Markdown report。
- 不修改审计输出路径之外的文件。
- Phase A 和 Phase B 均已完成；如果仍存在 `open` / `blocked_external` blocker 或 obligation，verdict 必须是 `rejected`。
- Phase B 已按 coverage inventory 全量扫描最终 Rust 翻译结果，ledger 中包含 `coverage_summary`。
- Phase B 形成等价判断时已同步尝试自写语义验证，ledger 中包含 `self_validation`；报告中记录测试目录、关键命令和结论。
- 如果 verdict 是 `accepted`，必须同时满足：至少一条 `semantic_obligations`；每条 accepted obligation 的 `coverage_status=proved`；四类 trace 都非空；每条 accepted obligation 的 `observable_contract` 是非空字符串；每条 accepted obligation 都有四维 `dimension_analysis`；`ffi_contracts` 为数组且没有 rejected/unknown safety_status。

本轮动态路径：
- semantic_blockers_ledger.json：{_path_text(ledger_path)}
- Markdown 报告：{_path_text(report_output_path)}
- semantic_self_tests_dir：{_path_text(self_tests_dir)}
- Rust 项目根目录：{_path_text(rust_project_root)}
- Cargo.toml：{_path_text(cargo_manifest)}
- 原始 C++ 项目根：{_path_text(cpp_module_root)}
- repository 全仓检索根：{_path_text(repository_search_roots)}
- requirements：{_path_text(requirements_path)}
- 瘦身 DLD agent index：{_path_text(dld_path)}
- semantic_context_index：{_path_text(semantic_context_index)}
- semantic_review_plan：{_path_text(semantic_review_plan)}
- ABI manifest：{_path_text(abi_manifest)}
- usage manifest：{_path_text(usage_manifest)}

- 完成后输出：`echo {token}`。
"""


def build_replacement_plan_prompt(
    *,
    context_path: str | Path,
    candidate_output_path: str | Path,
    ohos_source_root: str | Path,
    ohos_out_dir: str | Path,
    module_root: str | Path,
    rendered_root: str | Path,
    discovery_path: str | Path,
    requirements_path: str | Path | None = None,
    dld_path: str | Path | None = None,
    repository_search_roots: str | Path | None = None,
    agent_done_token: str = "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT",
) -> str:
    """构造 OHOS replacement plan 候选生成任务提示词。"""
    token = str(agent_done_token).strip() or "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT"
    return f"""你是本地 OHOS replacement plan 分析 agent。你只负责生成候选 plan，不负责证明通过。

背景：
- 当前已有 Rust in-tree build gate 只能证明 Rust crate 可以作为临时 OHOS Rust target 单独编译。
- 我们现在需要为后续 replacement gate 准备 plan：你负责读取 BUILD/ninja 证据并写出可落地的精确临时 edit。
- 你的输出不是最终通过结论；最终 gate 只做简单确认：校验 `old_text` 唯一存在、临时应用 `build_edits`、运行 `build_targets`、可选运行 probe，并确认源码树恢复。
- 确定性配套由框架负责：如果 `build_edits[].new_text` 引用 `.c2rust_replacement_gate/<name>/...`，框架会把完整 Rust rendered artifacts 临时复制到该目录，并在该 staging 目录所属 BUILD.gn 里追加固定 Rust C ABI staticlib target `ohos_rust_static_ffi("c2rust_<name>_static_ffi")`，结束后恢复；你只需要在 BUILD/GN edit 中引用 adapter 源文件和这个 companion target，不要写复制脚本或修改 OHOS 树。
- 你的职责是修 BUILD/GN replacement candidate 的连接方式，不是修改 Rust 翻译产物；如果自检证明错误来自 Rust API、类型、FFI、符号或业务实现，必须在 finish message 中明确说明 `blocked_by_rust_translation`。
- 如果信息不确定，要在 JSON 字段中保守表达，不要靠自然语言声明通过。
- 上下文 JSON 中会给出只读辅助工具路径和 `self_check` 配置。你可以调用这些工具加速 discovery、target 摘要和候选自检；最终 gate 仍由 pipeline 运行固定脚本完成。
- 正式输出只使用 `agent-exact-edits`：`build_edits` + `build_targets`。旧 `consumer_targets` + `link_proofs` 不是本轮输出合同，必须保持空列表。
- source_set、stamp、src_file、build_module 等中间 target 不能作为 consumer；如果它们确实是 replacement 边界，必须通过 exact `new_text` 和 `build_targets` 连接到最终可构建 target，不能写 proof 字段让 gate 猜测。

你的具体任务：
1. 阅读上下文 JSON：{_path_text(context_path)}
2. 阅读当前规则 discovery：{_path_text(discovery_path)}
3. 按需读取 OHOS BUILD.gn、.gni、C++ headers/sources、tests、requirements 和瘦身 DLD agent index。
4. 找出最可能作为 replacement 边界的原 target label、需要写入临时 BUILD.gn 的完整文本替换，以及必须构建的 ninja target。
5. 输出 `build_edits` + `build_targets` exact-edit plan；不要退回旧的 `consumer_targets` + `link_proofs` 规则连接计划。
6. 把候选 replacement plan 写到：{_path_text(candidate_output_path)}
7. 写完后必须调用 JSON action：`{{"type":"run_replacement_self_check","context_path":"{_path_text(context_path)}"}}`。
8. 如果 self-check 返回 rejected，先读取 observation 中的 `gate_failure_brief` / `gate_failure_brief_path`、`failure_analysis` 和相关 gate JSON，判断是 candidate 的 BUILD/GN 集成问题还是 Rust 翻译产物问题。
9. 如果 `failure_analysis` 显示 `adapter_rust_abi_link_failure`，且 rendered Rust 已有对应 `#[no_mangle] extern "C"` 导出，必须继续修 candidate 的真实链接方式；不要把“adapter 调用的 Rust 符号未进入 final link”误判成 Rust 翻译阻断。
10. 如果是 candidate 问题，继续修改同一个 candidate JSON 并再次运行 `run_replacement_self_check`；不要在未自检的情况下 finish。
11. 只有 self-check build gate 通过，或诊断已经明确属于 Rust 翻译产物问题时，才输出完成标记：`echo {token}`。

关键路径：
- OHOS source root：{_path_text(ohos_source_root)}
- OHOS out dir：{_path_text(ohos_out_dir)}
- 原 C++ module root：{_path_text(module_root)}
- Rust rendered root：{_path_text(rendered_root)}
- requirements：{_path_text(requirements_path)}
- 瘦身 DLD agent index：{_path_text(dld_path)}
- repository search roots：{_path_text(repository_search_roots)}

硬约束：
- 禁止修改 OHOS 源码树、原始 C++、Rust rendered_artifacts、requirements、瘦身 DLD agent index、BUILD.gn、.gni。
- 禁止运行 ninja、gn gen、gtest、hdc、QEMU 或其他重型验证命令。
- 你可以用 `rg`、`sed`、`find`、`python3` 读取和分析文件。
- 推荐优先使用上下文 JSON 的 `tools.read_only_helper`，它只读输出 JSON，不会修改 OHOS 树。
- 禁止运行上下文 JSON 的 `tools.final_gate` 作为通过证明；该脚本由 pipeline 在 agent 结束后统一运行。你可以运行 `tools.read_only_helper verify` 做候选自检，但自检不是最终 accepted 依据。
- 真实自检只允许使用 `run_replacement_self_check` action；不要自己手写 ninja/gn 或直接运行 final gate 脚本。
- 只能在当前工作目录和 candidate output path 附近写分析产物。
- 不要把自然语言说明当成 proof；必须输出严格 JSON object。

禁止输出旧 contract：`replacement_mode=inplace-label`、`replacement_mode=redirect-consumers`、非空 `consumer_targets`、非空 `link_proofs` 都会被 final gate 拒绝。

必须输出 JSON contract：
```json
{{
  "schema_version": "ohos_replacement_plan_v1",
  "replacement_mode": "agent-exact-edits",
  "original_target_label": "//path/to/module:target",
  "build_edits": [
    {{
      "path": "path/to/BUILD.gn",
      "old_text": "必须在文件中唯一出现的原始文本",
      "new_text": "替换后的完整文本"
    }}
  ],
  "build_targets": [
    "path/to/module:replacement_target",
    "path/to/test:consumer_target"
  ],
  "replacement_coverage": {{
    "coverage_mode": "full_module | partial_module | facade_only",
    "original_sources": ["path/to/original.cpp"],
    "replaced_sources": ["path/to/original.cpp"],
    "retained_sources": []
  }},
  "consumer_targets": [],
  "link_proofs": [],
  "product_targets": [],
  "runtime_commands": [],
  "proof_required": ["graph", "link"]
}}
```

字段要求：
- `schema_version` 必须是 `ohos_replacement_plan_v1`。
- 必须提供 `build_edits` 和 `build_targets`。此模式下 gate 不会猜测 GN 结构，只检查 old_text 唯一存在、执行替换、运行 ninja target。
- `build_edits[].path` 必须是 OHOS root 相对路径，不能是绝对路径，不能包含 `..`。
- `build_edits[].old_text` 必须是目标文件中的连续原文，并且唯一出现；不要用省略号或自然语言占位。
- `build_edits[].new_text` 必须是完整替换文本，包含必要 import、target block、deps 改向、adapter/Rust target 定义等所有内容。
- 如果需要引用 Rust crate 或 C++ adapter 文件，统一引用被编辑 BUILD.gn 所在目录下的 `.c2rust_replacement_gate/<stable_name>/...`；框架会复制 `rendered_root` 的全部文本 artifacts 到这个 staging 目录。不要引用 `/tmp`、output 目录、agent 工作目录或手动 copy 的路径。
- 如果 C/C++ adapter 需要调用 Rust C ABI，必须把框架 companion target 作为真实 dep 链接进去：staging 名为 `<stable_name>` 时优先写 `":c2rust_<stable_name>_static_ffi"`，跨目录时写绝对 label `//path/to/.c2rust_replacement_gate/<stable_name>:c2rust_<stable_name>_static_ffi`。不要自己写 `ohos_cargo_crate`、不要只写 build-order-only 依赖。
- `build_targets` 必须是 ninja 可直接构建的 target 文本，例如 `foundation/demo:demo_test` 或 `build.ninja` 之外的具体 target。
- `replacement_coverage` 必须描述模块覆盖面，不能省略。
- `replacement_coverage.coverage_mode` 只有在替换了原模块全部生产源码时才能写 `full_module`；只替换 facade、adapter、单个 helper、consumer 入口或保留部分 C++ 实现时必须写 `partial_module` 或 `facade_only`，final gate 会拒绝模块级 accepted。
- `replacement_coverage.original_sources` 必须列出原 target/module 的生产 C/C++ 源文件；`replaced_sources` 必须覆盖所有 original_sources；`retained_sources` 在 `full_module` 下必须为空。
- 不要删除 consumer、保留原 C++ 实现、或只替 facade 后把 `coverage_mode` 写成 `full_module`；这会被规则 validator 拒绝。
- `replacement_mode` 必须使用 `agent-exact-edits`。
- `original_target_label` 必须是真实存在的 GN label，指向原 C++ 模块的实现 target。
- `consumer_targets` 和 `link_proofs` 必须写空列表；连接关系由 exact `new_text` 和 `build_targets` 表达，gate 不再猜测。
- `product_targets` 只填写能从 BUILD/产品配置中明确确认的 target；不确定就留空。
- `runtime_commands` 只填写已有测试或运行入口能明确支持的命令；每项必须是包含 `runner` 和 `command` 字段的 object，不确定就留空。
- `proof_required` 至少包含 `graph` 和 `link`；只有有真实 runtime 入口时才加入 `runtime`。

self-check 诊断处理原则：
- `old_text actual=0` / `actual>1`：说明 anchor 不对，必须重新读取真实 BUILD.gn，改成唯一连续原文。
- GN `Undefined identifier`：优先检查变量作用域、import/template 是否在替换块中可见、是否把原来条件块内部变量移动到了外部。
- `fatal error: xxx.h file not found`：优先检查 replacement target 是否继承了原 target 必要的 `include_dirs`、`public_configs`、`configs`、`deps`、`external_deps` 或 template 语义。
- `missing and no known rule to make it` 且路径在 `.c2rust_replacement_gate/<name>/...` 下：先检查 candidate 是否确实在 `new_text` 中引用了正确 staging 目录和 rendered artifact 相对路径；不要写 shell 复制逻辑。框架会 materialize staging artifacts。
- `undefined reference to ...`、Rust crate 编译错误、Rust lint/doc error、Rust FFI/API/type mismatch：通常是 Rust 翻译产物或 adapter 问题；若 BUILD/GN target、deps、include/config 已被自检证据证明合理，应 finish 为 `blocked_by_rust_translation`，把关键 gate brief 路径写入 message。
- 不要为了让 self-check 过而删除 consumer、跳过真实 target、改成空 target、弱化 replacement 边界或伪造 build_targets。

判定原则：
- 多个候选 target 时，优先选择被测试、上游 target 或 public header 使用证据支持的实现 target。
- 如果只找到内部 helper target，不要把它当成 replacement 边界。
- 如果 helper 的 `linked-consumers` 给出了 test/product link target，只用它辅助选择 `build_targets` 和 exact `new_text`，不要转写成 `link_proofs`。
- 如果上下文 JSON 已包含 `linked_consumer_hints` 或上一轮 replacement validation 中的 ninja 摘要，优先复用这些真实输出，不要重复猜测 target。
- 如果 original target 摘要显示 rule 是 `stamp`，且 normal inputs 是 `.o` 文件，只把这些信息用于选择 exact BUILD/GN edit 和 `build_targets`；不要写 proof 字段。
- 如果没有 consumer/test target，仍可给出最强候选，但该候选会保持 unproven/rejected，不能冒充 validated replacement plan。
- 你的候选会被规则 validator 重新打开 BUILD.gn 检查；不存在的 target、未引用原 target 的 consumer、格式错误都会被拒绝。
"""


def build_probe_behavior_harness_prompt(
    *,
    context_path: str | Path,
    plan_output_path: str | Path | None = None,
    harness_output_path: str | Path,
    ohos_source_root: str | Path,
    ohos_out_dir: str | Path,
    module_root: str | Path,
    rendered_root: str | Path,
    candidate_path: str | Path,
    requirements_path: str | Path | None = None,
    dld_path: str | Path | None = None,
    helper_tool_path: str | Path = "scripts/ohos_probe_harness_tools.py",
    final_gate_path: str | Path = "scripts/run_ohos_replacement_validation_e2e.py",
    agent_done_token: str = "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT",
) -> str:
    """构造 OHOS probe behavior harness 生成任务提示词。"""
    token = str(agent_done_token).strip() or "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT"
    plan_path = plan_output_path or Path(harness_output_path).with_name("probe_case_plan.json")
    return f"""你是本地 OHOS probe harness 生成 agent。你只负责生成可运行 probe，不负责宣布通过。

背景：
- Build Replacement Gate 已负责证明 Rust 产物能替换进 OHOS 并链接真实 consumer。
- 现在需要 Probe Behavior Equivalence Gate：在 baseline slot 上运行原 C++，在 replacement slot 上运行替换后的 Rust，用同一组真实输入得到结构化 observation JSON，再由固定脚本做确定性比较。
- 禁止复用现有 OHOS 测试代码、gtest/xts/dcts/acts/xdevice 测试二进制或测试源码作为 oracle；这些测试后续要独立衡量翻译质量，不能被当前 harness 偷用。
- 你可以读取现有测试了解 API 用法，但必须自己定义新的最小 probe case plan；不要从零编写完整 harness、BUILD.gn、runner，也不要手写或修补派生的 `probe_harness_spec.json`。
- 框架会把 `ohos_probe_case_plan_v1` 物化为 `ohos_probe_harness_v1`，生成临时 OHOS probe executable、BUILD.gn 和固定 runner，确保 observation 是合法 JSON，并由最终 gate 做确定性比较。
- 确定性配套由框架负责：probe target 注入、BUILD.gn 片段、baseline/replacement 双 slot 构建、运行、stdout JSON 提取、volatile path 归一化、树恢复和失败 brief 都由 gate 完成。你只写测试意图和最少 probe 语义代码。
- 最终判断只由固定脚本完成；你的自然语言说明、日志或自述不能作为语义等价证明。

你的任务：
1. 先读取上下文 JSON：{_path_text(context_path)}
2. 使用辅助工具摘要模块证据，重点读取输出里的 `safe_probe_candidates`：
   `python3 {_path_text(helper_tool_path)} summarize --module-root {_path_text(module_root)} --rendered-artifact-root {_path_text(rendered_root)} --candidate {_path_text(candidate_path)} --requirements {_path_text(requirements_path)} --dld {_path_text(dld_path)} --ohos-root {_path_text(ohos_source_root)}`
3. 阅读 module BUILD.gn、公开头文件、consumer 调用点、requirements、瘦身 DLD agent index 和 Rust rendered artifacts。
4. 优先覆盖 semantic audit report / ledger 中列出的明确语义差异、root cause cluster 和 residual risk，尤其是返回值、错误码、out/ref 参数、空输入、失败重试、状态副作用和 callback。
5. 把轻量 case plan 写到：{_path_text(plan_path)}
6. 写完后不要运行 materializer、不要写 harness spec；框架会在你结束后从 case plan 派生 `{_path_text(harness_output_path)}` 并运行最终 gate。
7. 输出完成标记：`echo {token}`

关键路径：
- OHOS source root：{_path_text(ohos_source_root)}
- OHOS out dir：{_path_text(ohos_out_dir)}
- 原 C++ module root：{_path_text(module_root)}
- Rust rendered root：{_path_text(rendered_root)}
- replacement candidate：{_path_text(candidate_path)}
- probe case plan：{_path_text(plan_path)}
- materialized harness spec（框架派生只读输出，不要写）：{_path_text(harness_output_path)}
- requirements：{_path_text(requirements_path)}
- 瘦身 DLD agent index：{_path_text(dld_path)}
- helper tool：{_path_text(helper_tool_path)}
- final gate：{_path_text(final_gate_path)}

硬约束：
- 不要永久修改 OHOS 源码树、BUILD.gn、.gni、requirements、瘦身 DLD agent index 或 Rust rendered_artifacts。
- 不要运行最终 replacement validation gate；它由框架在你结束后统一运行。
- 不要使用现有测试命令、测试源码、gtest/xts/dcts/acts/xdevice 作为 oracle。
- 只写 `ohos_probe_case_plan_v1` 的 declarative `probe.kind=generated_executable`；不要写 `command`、`baseline_command`、`replacement_command`、`./probe_xxx`、`hdc shell` 或未构建二进制命令。
- 必须优先复制上下文或 summarize 输出的 `safe_probe_candidates.recommended_cases`；复制时保留 `source_candidate_id`，不要改写其中的 `probe.program`、`include_dirs` 或 `defines`。这是框架可验证的可信来源。
- 只有 `recommended_cases` 为空时，才从 `safe_probe_candidates.candidates` 里选择 `probe_safety.recommended=true` 的候选，并复制 `suggested_probe` 或 `suggested_program`；不要从整片头文件中自由发明复杂 case。
- 如果上下文或 summarize 输出提供 `default_probe_deps`，generated probe 可以省略 `probe.deps`；框架会把默认 replacement target 依赖补入派生 BUILD.gn。不要为了补 deps 去推断复杂 GN 连接。
- 如果候选带有 `param_set_or_domain_constant_risk`、`callback_or_function_pointer`、`requires_object_construction` 或 `non_primitive_value_param`，默认跳过；只有源码中已明确给出最小初始化值且你能引用具体路径/行号时才可使用。
- 必须使用 `probe.program`，只写 `includes`、少量 `setup_lines`、核心 `body_lines` 和必要 `cleanup_lines`；框架负责生成 `main`、`probe_harness_spec.json`、临时 BUILD.gn、构建、运行和恢复 OHOS 树，并会修正常见 include spelling。
- 不要写 `probe.source_text`；如果 `program` 无法表达复杂控制流，选择更小的可表达 case 或跳过该 API，不要从零写 runner、BUILD.gn、命令包装或部署逻辑。
- 不要自造 enum、tag、宏常量、ParamSet 内容、对象构造、callback wiring 或产品配置；不确定时写更简单的 null/error-path case 或跳过该 API。
- 如果找不到可靠运行入口，仍要写失败说明文件，但不要伪造 case。

优先输出 JSON contract：
```json
{{
  "schema_version": "ohos_probe_case_plan_v1",
  "uses_existing_tests": false,
  "cases": [
    {{
      "name": "public_api_basic_behavior",
      "source_candidate_id": "PublicApi_0123456789ab",
      "target_symbols": ["PublicApi"],
      "scenario": "exercise public return/error behavior with stable input",
      "probe": {{
        "kind": "generated_executable",
        "target_name": "probe_public_api_basic_behavior",
        "program": {{
          "includes": ["public_api.h"],
          "body_lines": [
            "int rc = PublicApi(7);",
            "std::printf(\\\"{{\\\\\\\"rc\\\\\\\":%d}}\\\\n\\\", rc);",
            "return 0;"
          ]
        }},
        "include_dirs": ["//path/to/module/include"],
        "defines": []
      }},
      "volatile_json_paths": ["$.stderr"]
    }}
  ]
}}
```

底层 harness contract 由框架从 case plan 派生；以下只用于理解最终 gate，不要写这个文件：
```json
{{
  "schema_version": "ohos_probe_harness_v1",
  "uses_existing_tests": false,
  "probe_files": [
    "output/.../probe_main.cpp"
  ],
  "cases": [
    {{
      "name": "public_api_basic_behavior",
      "baseline_command": ["..."],
      "replacement_command": ["..."],
      "cwd": ".",
      "timeout_seconds": 600,
      "observation": {{"source": "stdout_json"}},
      "volatile_json_paths": ["$.timestamp_ms"]
    }}
  ]
}}
```

字段要求：
- case plan 的 `schema_version` 必须是 `ohos_probe_case_plan_v1`。
- `uses_existing_tests` 必须是 false。
- 每个 case 必须提供 `probe.kind=generated_executable` + `probe.program`。
- 不要提供 `command` 或成对 `baseline_command`/`replacement_command`；这些是底层派生 harness 字段，不是稳定输入合同。
- generated_executable 的 `program.body_lines` 必须输出合法 JSON 到 stdout，且正常路径返回 0；不要依赖日志文本作为 observation。
- `target_symbols`/`scenario` 用来说明该 case 覆盖的接口和行为，不作为 gate 结论。
- `volatile_json_paths` 只能列出确实不可避免的易变字段；不要用它掩盖业务差异。
- `ohos_probe_harness_v1` 是派生产物，agent 不写、不修、不作为 stable 输入。
- 每个派生 case 会有非空 `baseline_command` 和 `replacement_command`。
- 每个派生命令必须真实运行 probe 并输出 JSON observation；stdout_json 表示 stdout 本身是 JSON，file_json 表示从 `observation.path` 读取 JSON。
"""
