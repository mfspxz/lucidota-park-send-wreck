# PSW test classification

Status: PROVEN for the 2026-12-16 run at the working tree; 205 passed, 0 failed.

## Property tests

These encode invariants. Their expectations may not be rewritten merely to
make a behavior change pass; a changed invariant needs an adversarial sign-off
in `docs/REDTEAM-REPORT.md`.

- Every test in `psw-redteam` (A1-A12).
- `pw-domain`: receipt verification, chain linkage/order/drop detection,
  authority ordering, deterministic hashing, and UNKNOWN preservation.
- `pw-host`: refusal before execution, authority/transport/contract gates,
  receipt emission on every outcome, and end-to-end receipt-chain validity.
- `pw-manifest`: schema, naming, version, transport, contract uniqueness, and
  entrypoint validation.
- `psw-court`: unissued evidence refusal, content-address verification,
  independent-source counting, refutation dominance, and append-only rulings.
- `psw-archive`: content identity, read-time integrity, no overwrite surface,
  and empty-payload refusal.
- `pw-grid`: quarantine exclusion, authority enforcement, and selection
  deduplication.

## Change-detection tests

These pin the intended current API or output shape and may change with a
versioned contract update:

- Rust-manifest/static-JSON equality tests.
- Organelle registration and happy-path contract examples.
- Exact subsystem counts, stage names, SVG presentation, report fields, and
  deterministic fixture outputs not listed as security properties above.

## Command

```sh
cargo test --workspace
cargo test -p psw-redteam
```

The second command is intentionally redundant: it produces the bounded
adversarial receipt separately from the full workspace run.
