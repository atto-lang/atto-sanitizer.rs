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

## CLI contract

Standalone source invocation: `cargo run --locked < examples/input.txt`. Reads saved ownership events, checks declared allocation/loan transitions, reports invalid transitions. Runtime instrumentation and live race detection are separate work; no qualified launcher route is established.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.
