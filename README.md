# Req2Rust

Req2Rust is a requirements-guided agent harness for project-level C++-to-Rust migration.

## Artifact Scope

The automated Stage 1–2 requirement and design synthesis modules are currently maintained internally under ongoing industry collaborations and intellectual property agreements. This repository releases the Stage 3 refinement agent runner, the translated Rust crates for all 12 benchmark subjects across Req2Rust and Claude Code, evaluation scripts, and complete paper result tables.

The released runner starts with `cargo check`. When repair runs, the agent uses compiler diagnostics and any supplied semantic or unsafe-reduction reports to refine the crate. The runner then verifies compilation with a final `cargo check`.

## Repository Layout

- `framework/agentic_codegen/`: JSON-action repair agent runner, repair prompts, semantic-audit prompts, and unsafe-refactor audit utilities.
- `framework/io/`: OpenAI-compatible JSON client used by the agent runner.
- `scripts/run_post_repair_agent.py`: entry point for running validator-guided refinement on an existing Rust crate.
- `scripts/run_post_repair_smoke.py`: copies the bundled smoke-test crate into `output/` and exercises the refinement loop.
- `scripts/paper_experiments/`: behavioral check runners and quality/ablation metric scripts (`run_rq1_generic_evaluation.py`, `run_rq2_our_ohos_evaluation.py`, `run_rq2_claudecode_ohos_evaluation.py`, `compute_rust_project_quality_metrics.py`, `summarize_generic_gate_ablation_metrics.py`).
- `scripts/check_paper_numbers.py`: verifies that the public result tables match the numbers reported in the paper.
- `examples/initial_crates/` & `examples/semantic_reports/`: minimal crate snapshot and semantic validation report for the smoke workflow.
- `results/paper_results.json`: compact table-level result summary for RQ1, RQ2, and RQ3.
- `results/rq1/`, `results/rq2/`, `results/rq3_ablation/`: CSV metrics for subject scale, quality, traceability, and ablations.
- `results/translated_crates/`: final translated Rust crate sources for all 12 benchmark subjects across Req2Rust and the Claude Code baseline.
- `tests/`: automated regression checks for the public artifact package.

## Setup

```bash
python3 -m venv .venv
. .venv/bin/activate
python3 -m pip install -r requirements.txt
```

For agent execution, configure an OpenAI-compatible DeepSeek endpoint:

```bash
export DEEPSEEK_API_KEY=...
export DEEPSEEK_BASE_URL=https://api.deepseek.com
export DEEPSEEK_MODEL=deepseek-v4-pro
```

## Run the Refinement Agent

Run the refinement agent on a Rust crate:

```bash
python3 scripts/run_post_repair_agent.py \
  --crate-dir results/translated_crates/rq1/ours/uriparser \
  --output-dir output/post_repair_uriparser \
  --profile generic \
  --force
```

Optional inputs:

- `--semantic-report path/to/report.md`: include a semantic validation report as a repair target.
- `--unsafe-report path/to/report.md`: include an unsafe-reduction report as a repair target.
- `--profile ohos`: apply OpenHarmony incremental-migration boundary constraints.

## Smoke Test

```bash
python3 scripts/run_post_repair_smoke.py --reset
```

## Paper Results Summary

- **RQ1 (General Open-Source Projects)** — Across seven projects, Req2Rust compiles 7/7 crates and reaches a behavioral pass rate of 91.9%, compared with 69.5% for Claude Code.
- **RQ2 (OpenHarmony System Modules):** Across five system modules, Req2Rust compiles 5/5 crates and reaches an equal-weighted module-average test pass rate of 87.9%, compared with 45.4% for Claude Code.
- **RQ3 (Specifications & Refinement Validators):** Across the seven general projects, MRS/RDS artifacts achieve 100.0% (543/543) forward obligation allocation and 95.9% (419/437) unit-level backward traceability. Validator ablation results:

| Variant | Compilable | Test Pass Rate | Unsafe Rate |
| --- | ---: | ---: | ---: |
| Full Req2Rust | 7/7 | 91.9% | 1.78% |
| No semantic validator | 7/7 | 28.1% | 1.32% |
| Before unsafe reduction | 7/7 | 91.9% | 4.99% |
| Initial Rust only | 0/7 | 0.0% | 3.34% |

Verify all reported numbers locally:

```bash
python3 scripts/check_paper_numbers.py
python3 -m pytest -q
```
