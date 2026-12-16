# AUDIT-APPLICATION.md

| Field | Value |
|---|---|
| Repo | ~/workspace/park-send-wreck |
| Date | 2026-12-16 |
| Auditor | brutal-audit continuation + bounded re-attack |
| Language | RUST |

## Disposition table

| ID | Rigor finding | Status | Notes |
|---|---|---|---|
| R-1 | Fix-verification claims instance-only until re-attack sign-off | CONFORMANT | Court boundary re-attacked by A11/A12. Claims remain bounded to exact executable properties. |
| R-2 | Honest bounds on guardrails; freeze hardening past bound | CONFORMANT | Twelve attacks and the covered property classes are enumerated; quarantine coverage remains explicitly bounded. |
| R-3 | Hash-chained log out-of-band head | PARTIAL | Runtime host receipts are hash-chained; checked-in receipts are unsigned; no signed/out-of-band head exists. |
| R-4 | Triage backlogs; budgets or wont-fix decisions | CONFORMANT | Every current limitation has QUEUED or WONT-FIX disposition; quarantine has a fixed v1 complexity budget. |
| R-5 | Signature/denylist/strip games best-effort | N/A | No such control present. |
| R-6 | Detector must have named consumer + enforcement gate | N/A | psw-redteam is a test harness, not a deployed detector. |
| R-7 | Property vs change-detection test separation | CONFORMANT | `docs/TEST-CLASSIFICATION.md` defines both classes; security tests carry PROPERTY labels. |
| R-8 | Unsigned provenance declared honestly | CONFORMANT | receipts/PROVENANCE.md added today. |
| R-9 | Claim log frozen schema / SUPERSEDED-BY-BYPASS | N/A | No claim log present. |
| R-10 | Record-keeping same motion as event | CONFORMANT | Receipts include ts_utc, actor, verify command. |
| R-11 | Explicit UNKNOWN list; no “probably” as PROVEN | CONFORMANT | UNKNOWN list included below. |
| R-12 | No unsourced oral footnotes | CONFORMANT | Receipt verify fields and report campaign references are evidence-based. |

## R-1 — Fix-verification claims are instance-only

**Label:** PROVEN for exact reproducers and the A11/A12 court properties;
UNKNOWN outside the enumerated class scope.

The original two findings remain fixed only against their exact attack inputs.
The court boundary received a dedicated re-attack on 2026-12-16: A11 proves
unissued evidence is refused; A12 proves repeated support from one source does
not satisfy independence. No broader proof-system claim is made.

Claims and defeats remain in one book: `docs/REDTEAM-REPORT.md`. Its
`Known limitations and dispositions` section is the explicit backlog.

## R-2 — Honest bounds; freeze past documented bound

**Label:** PROVEN for the documented bound.

The red-team campaign covers 12 named attacks. `docs/REDTEAM-REPORT.md`
states each attack, target and result; `docs/TEST-CLASSIFICATION.md` identifies
the invariant-bearing suites. Quarantine is bounded to explicit fixtures and a
32-signal v1 budget. No completeness claim exists.

## R-3 — Hash-chained log / tamper-evident limitation

**Label:** PARTIAL.

Runtime `pw-domain::Receipt` values are hash-chained and detect mutation,
reordering and dropped links relative to the supplied chain. They are not
signed; replacement plus recomputation of the entire chain is not prevented.
Checked-in `receipts/*.json` remain plain, honestly unsigned build receipts.
A signed or independently anchored chain head remains QUEUED.

## R-4 — Backlog triage

**Label:** PROVEN for recorded dispositions.

The remaining limitations are triaged in `docs/REDTEAM-REPORT.md`: manifest
metadata authority is WONT-FIX by design; exhaustive quarantine signature
coverage is WONT-FIX with a 32-signal v1 budget; dynamic cdylibs are WONT-FIX
for v1; signed/out-of-band receipt heads are QUEUED.

See “Wont-fix / backlog triage” below.

## R-5 — Signature/denylist/strip games

**Label:** N/A.

No signature, denylist, or strip game control is currently in use. If introduced, best-effort games get a fixed complexity budget and structural answers are preferred.

## R-6 — Detector / enforcement gate

**Label:** N/A as a deployed control.

`psw-redteam` is a test harness. Its consumer is the report and the resulting fixes. If it is ever promoted to an enforcement control, it must have a named consumer and an enforcement gate, or it must be deleted.

## R-7 — Property tests vs change-detection tests

**Label:** PROVEN for classification.

Test count: `205/205` on 2026-12-16. The class policy and mapping are in
`docs/TEST-CLASSIFICATION.md`. Red-team and new court-boundary tests are
explicitly labeled `PROPERTY` in source.

Policy:
- Security-invariant property tests must be explicitly labeled.
- Property test expectations must never be rewritten to match a behavior change unless an adversarial sign-off is recorded.
- Change-detection tests may be updated in the ordinary flow.

## R-8 — Unsigned provenance

**Label:** PROVEN for conformance.

`receipts/PROVENANCE.md` was added today. It declares all receipts honestly-unsigned, states that reproduction via the named verify command is the verification, and records the gap that there is no commit-hash binding. If unforgeability is ever required, the existing `lucidota-receipt/1` envelope is the path, not a new format.

## R-9 — Claim log schema

**Label:** N/A.

No claim log exists. If introduced, the schema must be frozen to enum verdicts only and must support `SUPERSEDED-BY-BYPASS`.

## R-10 — Record-keeping same motion

**Label:** PROVEN for conformance.

Receipts contain `ts_utc`, actor/device, and verify command, and were written in the same motion as the builds.

## R-11 — UNKNOWN list

**Label:** PROVEN for explicit listing; UNKNOWN for the listed items.

No `probably` is treated as `PROVEN`.

Explicit UNKNOWN items:

1. Full class scope of the original two fixes beyond their exact reproducers.
2. Whether quarantine detects novel payload families beyond its bounded signal set.
3. Whether a whole recomputed receipt chain is authentic without a signed or out-of-band head.
4. Whether untrusted native dynamic plugins can ever be safely enabled without process/VM isolation.

## R-12 — Unsourced oral footnotes

**Label:** PROVEN for conformance.

Receipt `verify` fields name the reproduction command. Report attack claims reference the campaign. Anything without evidence is `UNVERIFIED`.

## Changes made today

| File | Change | Conformance |
|---|---|---|
| `receipts/PROVENANCE.md` | R-8 application. Declares receipts honestly-unsigned; no crypto proof; verification power is reproduction via named verify command; receipt is the pointer; no commit-hash binding recorded gap; unforgeability path is `lucidota-receipt/1`, not a new format. | CONFORMANT |
| `psw-court` 0.2.0 | Replaces caller-tagged stances with observer-issued, content-addressed evidence ids and distinct-source counting. | PROVEN within A11/A12 bound |
| `psw-pipeline` | Records archive as the actual eighth stage and feeds court-issued evidence ids into audit. | PROVEN by workspace tests |
| `docs/TEST-CLASSIFICATION.md` | Separates security properties from change-detection coverage. | CONFORMANT |

## Commits

| Scope | Status |
|---|---|
| Recorded 2026-10-07 close-shit commit used for test count | `2fc5654` (pre-existing, recorded-not-rerun) |
| `receipts/PROVENANCE.md` addition 2026-10-10 | `fa07a25` |
| 2026-12-16 continuation | working tree; commit not yet assigned |

## Test counts

| Source | Count | Status |
|---|---|---|
| 2026-12-16 full workspace | 205/205 | rerun; 0 failed |
| 2026-12-16 bounded red-team | 12/12 | rerun separately; 0 failed |

## Wont-fix / backlog triage

All items in `docs/REDTEAM-REPORT.md` under `Known limitations` have an explicit
disposition. New limitations may not enter that section without one of:
`QUEUED` with an owner/trigger, `WONT-FIX` with rationale, or `FIXED` with an
executable reproducer.
