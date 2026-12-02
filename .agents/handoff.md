# Handoff

State of this fork (a custom fork of robertothais/softfpu; its commits beyond upstream are unapproved by upstream) when the x87 audit session closed on 2026-12-02. The ledger is `.agents/tasks.jsonl`, the claims are `doc/claims.md`, the survey records are `doc/survey-results/`.

## Where things stand

- Main holds upstream 0.2.4 plus: the x86 functions `classify`, `constant`, `abs`, `negate`, `relation_codes`; `tools/x87-diff` (checks, kernel, bench, cycles, chain); `tools/x87-kmod`; `doc/hardware-results`; `doc/8087-differences.md`; `doc/survey-results`.
- Upstream (robertothais/softfpu) declined the proposals in issue 2 and closed pull request 3. Pull requests 4 and 5 are withdrawn. Issue 1 (FSCALE) is fixed upstream. Nothing of ours is open upstream. Specific findings are welcome there as issues.
- The fork has no open pull requests and a single branch, `main`.

## Rerun the evidence

```sh
cargo test && cargo clippy --all-targets -- -D warnings          # library
cd tools/x87-diff
cargo run --release -- check 20000     # exits 0 on Intel; AMD reports vendor mismatches without failing
cargo run --release -- kernel          # SIGFPE codes, context switches, signal handler
cargo run --release -- chain fadd      # run under: perf stat -x, -e cycles:u ; subtract: chain nop 1
cd ../x87-kmod && sh run-in-guest.sh   # boots the running kernel in a throwaway KVM guest
```

## Open items

| ID | Item | State | Resume with |
|---|---|---|---|
| O1 | Bare-metal Intel survey run | blocked: no such host on the mesh | run the author's binary on a physical Intel PC, upload `results.jsn` |
| O2 | #NM and XSAVE kernel probe | deferred: needs the owner go-ahead for its arming token | module that writes CR0.TS behind its own token, throwaway guest only |
| O3 | Dependent chains for FSCALE and FSQRT | deferred | extend `chain` in `bench.rs` |
| O4 | More Intel generations from free cloud tiers | blocked: spreadsheet or Kaggle go-ahead | a notebook cell downloads the release binary and runs it |
| O5 | Upstream issues for the vendor split and two test expectations | deferred: owner has not said to file | issue with measured evidence and falsifier |

## Cautions

- Run the survey binary with `nice -n 19`, a memory limit and `timeout -s INT`; it writes `results.jsn` on SIGINT. It has no `--help`: any argument starts a full run.
- The survey asks for physical hardware. Cloud runs are silicon results and were submitted at the owner's choice.
- Build the harness on the host that runs it, or link dynamically: a static build on a distribution whose libc targets x86-64-v3 raises SIGILL on K8.
- `agy` reviews: pass `--model gemini-4-neon-xhigh`; the default model has no xhigh effort. A long run can end with an empty output file; the conversation database under `~/.gemini/antigravity-cli/conversations` keeps the text.
- Delete with `trash-put`. Never `rm -rf`; the classifier refuses it, even inside a script.
- Keep hostnames, addresses and local paths out of commits.
