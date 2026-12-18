# Check lifetime events for ownership violations

Validate allocation and loan transitions in a saved event stream. The first invalid transition is reported with its line and object.

## Input

Each row contains `OP OBJECT`. Operations are `alloc`, `free`, `read`, `write`, `borrow-shared`, `borrow-unique`, `release-shared`, and `release-unique`. Reads and writes identify the owner, not a borrower.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
checked 8 events
```

Run the tests with `cargo test --locked`.

## Current scope

This is an offline owner-event checker. Runtime instrumentation and race detection are future work.

## Input limits

Standard input is limited to 1 MiB.

## Offline happens-before checking (experimental)

`cargo run --locked -- --race < trace.txt`

Rows are `read ACTOR LOCATION`, `write ACTOR LOCATION`,
`release ACTOR HANDOFF`, or `acquire ACTOR HANDOFF`. The latter
pair models an explicit synchronization edge (one outstanding release
per handoff name, consumed by acquisition). A location must represent
the same exact allocation generation and overlapping access region;
the checker does not resolve aliases or byte-range overlap itself.
Actors must represent independent execution contexts in program order.

A vector clock per actor tracks program order and transitive handoffs.
A conflicting non-atomic access not ordered by those clocks produces
a line-number witness; actor indices are assigned in encounter order.
Read/read is not a conflict. The checker validates the remainder of
the trace after finding a race. It rejects unsupported events,
unmatched acquisition, overlapping handoff names and excess budgets.

Exit 1 indicates a finding, 0 indicates none observed, 2 invalid input.
The input cap is 1 MiB, with 64 actors and 65,536 events maximum.
This is not a live sanitizer, a completeness certificate, or a model of
atomics, locks, memory ordering, actor incarnations, or logical races.
A missing synchronization event or alias mapping can invalidate results.
## CLI contract

Standalone source invocation: `cargo run --locked < examples/input.txt`. Reads saved ownership events, checks declared allocation/loan transitions, reports invalid transitions. Runtime instrumentation and live race detection are separate work; no qualified launcher route is established.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.

<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang runtime safety analysis CLI.

### Responsibilities

Validate memory, ownership, lifetime and concurrency invariants.

### Command-line interface

Target launcher interface:

```bash
atto sanitize --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-sanitizer.rs |
| Language | Rust |
| Category | runtime-analysis |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, runtime-analysis |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->
