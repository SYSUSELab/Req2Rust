# Semantic Audit Report: duplicate_alias_smoke

Status: rejected

## Open Finding SEM::duplicate_alias_smoke::OptionsAdd::duplicate_alias

- API: `Options::add(&mut self, short: char) -> Result<(), String>`
- Trigger: call `Options::add('v')` twice on the same `Options` instance.
- Expected behavior: the first insertion succeeds; the second insertion must return `Err` because the short alias already exists.
- Source evidence: smoke contract derived from the original options-parser duplicate-alias preservation requirement.
- Rust actual: `src/lib.rs` calls `self.seen.insert(short); Ok(())`, so it ignores the `false` return value from `HashSet::insert`.
- Rust evidence: `src/lib.rs`, function `Options::add`.
- Root cause: duplicate detection is computed but discarded.
- Exact repair plan: if `self.seen.insert(short)` returns `false`, return an error such as `Err(format!("duplicate short option: {}", short))`; otherwise return `Ok(())`.
- Validation: run `cargo check --manifest-path Cargo.toml --quiet`, then run a minimal duplicate-add check or add a unit test confirming the second insertion returns `Err`.
