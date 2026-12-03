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
