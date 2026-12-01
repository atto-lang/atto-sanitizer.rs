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
