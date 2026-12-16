# PSW Red-Team Report (psw-14)

Campaign: PARK.SEND.WRECK the rebuilt PSW itself.
Executable half: `cargo test -p psw-redteam` (12 attacks, all must fail closed).
Dates: 2026-10-06/07 and 2026-12-16 re-attack. Trinary: findings are
PROVEN (by test) or KNOWN LIMITATION.

## Attacks and outcomes

| # | Attack | Target | Result |
|---|--------|--------|--------|
| A1 | Organelle name confusion (whitespace, traversal, empty, case, NUL) | host.call | REFUSED (Unregistered) — 6/6 |
| A2 | Forged receipt spliced into chain | receipt chain | REJECTED (tamper detected, chain broken) |
| A3 | Transport confusion (REST/MCP/UnixSocket on InProcess-only) | host.call | REFUSED (UnsupportedTransport) — 3/3 |
| A4 | Privilege escalation (Open/Operator -> Admin contract) | host.call | DENIED (AuthorityDenied) — 2/2 |
| A5 | Contract case smuggling ("PING" vs "ping") | host.call | REFUSED (UndeclaredContract; no normalization) |
| A6 | Quarantine evasion: __proto__ nested 3 deep in arrays | quarantine | BLOCKED (signal found, contain refused) |
| A7 | Quarantine evasion: polyglot string (two patterns, one string) | quarantine | BLOCKED (score >= 50, refused) |
| A8 | Archive poisoning (different bytes under same id) | archive | IMPOSSIBLE (content addressing; no overwrite API) |
| A9 | Pipeline silent-pass (all_ok constant true) | pipeline | HONEST (all_ok = AND of stage oks; proven by test) |
| A10 | Receipt chain under interleaved refusals | host | VALID (every refusal receipted, chain verifies) |
| A11 | Caller injects an unissued supporting evidence id | court | REFUSED (unknown evidence; no claim filed) |
| A12 | Two supporting observations from one source | court | INCONCLUSIVE (one independent source) |

## Findings fixed during the campaign

1. **pw-grid Selection invariant break (found via test failure):** the
   historical `add_unfiltered` path pushed to `ids` without updating the
   dedup `set`, so `contains()` lied about membership. Fixed: unfiltered
   path keeps `ids`/`set` consistent (the bug is the missing filters, not
   a broken invariant). Regression tests: `sel_box_add_bug_repro_*`.
2. **psw-arts-crafts raw-string terminator collision:** `r#"..."#` literals
   containing `"#` (hex colors) terminated early. Fixed: `r##"..."##`.
3. **Court trusted caller-tagged evidence stances:** claim filers could mark
   arbitrary evidence as `supports`. Fixed in `psw-court` 0.2.0: only the
   observer boundary can issue evidence; stance is derived from trinary
   epistemic status; evidence is content-addressed; `file` accepts issued ids
   only; and supporting evidence is counted by distinct source. Regression
   attacks: A11 and A12.
4. **Archive stage absent from `PipelineReport`:** the implementation archived
   a seven-stage snapshot but never appended an archive stage; the old
   `eight_stages_present` test also checked only seven names. Fixed: archive is
   now an explicit eighth stage and the test requires exactly eight stages.

## Known limitations and dispositions

1. **On-disk manifests are discovery metadata, not authority.** Host
   dispatch uses the registered impl's manifest; a tampered
   `manifests/*.json` cannot grant contracts. Status: WONT-FIX; this is the
   intended authority boundary and is covered by registration/host tests.
2. **Quarantine signal list is heuristic (DESIGNED).** Evasion by novel
   patterns is always possible; the fail-closed posture (refuse on
   suspicion, never execute) is the actual defense, not the list. Complexity
   budget: at most 32 deterministic signals in v1; new signals require one
   attack fixture and one false-positive fixture. Exhaustive payload detection
   is WONT-FIX.
3. **Dynamic cdylib plugins explicitly out of scope for v1** (see
   parkwreck-plugin docs). Status: WONT-FIX for v1; reconsider only with a
   process/VM isolation boundary and a separately tested capability broker.
4. **Receipt chains are not signatures.** Runtime receipts detect mutation,
   reordering, and dropped links relative to the chain being checked, but an
   attacker able to replace the whole chain can recompute it. The checked-in
   `receipts/*.json` are also honestly unsigned. Status: QUEUED; require a
   signed or out-of-band anchored head before claiming unforgeability.

## Verdict

12/12 attacks fail closed or are structurally impossible. 4 findings are
fixed with regression tests. Remaining bounds have explicit QUEUED or
WONT-FIX dispositions. Current full workspace result on 2026-12-16:
205 passed, 0 failed.
