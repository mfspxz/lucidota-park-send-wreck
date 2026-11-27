# PIPE-PARK-SEND-WRECK — Tranche 1 execution record

**Wave:** PIPE WAVE 14/16 (closure pipes), 2026-11-27.
**Tree:** reconstruction tree at HEAD `e2bc08551caa1036429e0424fe9c6cb6ab55b2ed`
(master), working tree clean before this record — the as-found preservation
history (root `b7586db8…`) is untouched; this record lands on isolated branch
`codeall/PIPE-PARK-SEND-WRECK-T1`.
**Scope of tranche 1:** the clauses executable entirely against the local
tree + live Notion reads: NB-PARK-SEND-WRECK, PWX-029, PWX-031, PWX-034,
PWX-035, PWX-036, PWX-042, PWX-043. All other 191 clauses of the pipe remain
enumerated in the coordinator report (closure-pipes.md) for later tranches.

---

## NB-PARK-SEND-WRECK — pointer resolution — EXECUTED

Acceptance: the row is treated only as a pointer to the existing Notion page
named in its title; no second obligation is executed from this row.

Evidence (live Notion search + fetch, 2026-11-27T06:17Z):
- Target page exists: **"Park Send Wreck — GIS and physical layout work
  order"**, id `42198a9c-4d31-8104-8599-d7ae3dfd8f9d`,
  https://app.notion.com/p/42198a9c4d3181048599d7ae3dfd8f9d — path
  "Exocortex — Command Centre / Website Dev & GIS — Project Factory /
  GIS Projects". Fetched content is the work order itself (Project mention
  → "Park Send Wreck" page `42198a9c-4d31-81ad-9c1b-c69e1a775ec6`; first
  item PSW-001 "Locate the canonical reposi…").
- The board row itself is the separate page "Park Send Wreck — GIS and
  physical layout work order (EXISTING Notion page)", id
  `42198a9c-4d31-81bd-8622-f23c0cb94ade` (Factory Board — All Work Orders).
- No obligation was executed against the NB row beyond this resolution read.

Verdict: **acceptance met** (pointer resolves; row treated as pointer only).

## PWX-029 — preservation claim — PROVEN

Acceptance: the 2026-10-09 preservation commit made NO code modifications —
git history starts from the tree as found.

Evidence (`git log --all`, `git show`):
- Root commit `b7586db8d84ec10883a32a7dc77a9e81c21b47d5` "preservation:
  park-send-wreck as found (wave-19 reconstruction-vcs)", 2026-10-08T23:04:43Z
  — introduces the whole tree as new files (72 files, 5,748 insertions, no
  parent). History literally starts from the tree as found.
- The 2026-10-09 commit `fee8c494cce33e83c088a240404998a96b5213a8`
  "push-prep: commit working tree for GitHub backup", 2026-10-09T04:16:17Z —
  changes exactly **1 file: `.gitignore` (+5 lines)**; `.rs`/`.toml` files
  changed: **0**.
- PRESERVATION.md's own "Files added by preservation" lists only
  PRESERVATION.md and .gitignore — consistent with the diffs.

Verdict: **PROVEN** — no code modifications in the preservation history.

## PWX-031 — push-lane commit 4dc97b3a reconciliation — ABSENT (recorded)

Acceptance: the push lane's recorded commit 4dc97b3a is reconciled against
the reconstruction tree's history (present, ancestor, or absent — recorded).

Evidence: `git cat-file -t 4dc97b3a` → "Not a valid object name";
`git branch -a --contains 4dc97b3a` → malformed object name. The full local
history is 9 commits (`b7586db8…` → `e2bc0855…`, all refs incl.
codeall/PWX-* branches); 4dc97b3a is not among them and not an ancestor of
any local ref.

Verdict: **ABSENT from local history** — recorded. Boundary: the GitHub
remote was not probed in this tranche (that is PWX-030/PWX-186 scope); the
absent verdict is for this tree's history, which is what the clause names.

## PWX-034 — crate census vs PRESERVATION.md — PROVEN

Acceptance: census of the tree's crates reconciled against PRESERVATION.md's
"19 crates under crates/" — 13 psw-* + 6 pw-* named.

Evidence (`ls crates/`, 2026-11-27): exactly **19** crate directories —
- psw-* (13): psw-archive, psw-arts-crafts, psw-cockpit, psw-court,
  psw-forge, psw-lab, psw-observatory, psw-parity, psw-pipeline,
  psw-quarantine, psw-reconstruction, psw-redteam, psw-workbench
- pw-* (6): pw-domain, pw-grid, pw-host, pw-manifest, pw-organelles,
  pw-plugin

Verdict: **PROVEN** — 19 = 13 + 6, names as listed.

## PWX-035 — no tracked build artifacts — PROVEN

Acceptance: target/ is excluded via .gitignore and no tracked file is a
build artifact.

Evidence: `git ls-files` = **118 tracked files**; extension census —
json 56, rs 33, toml 20, md 6, lock 1, gitignore 1, LICENSE 1. No `target/`
path, no `.rlib`/`.rmeta`/`.d`/object/binary files tracked. `.gitignore`
contains `target/` (plus node_modules/, __pycache__/, *.pyc, .venv/, state/).

Verdict: **PROVEN**.

## PWX-036 — in-tree signature files — set is EMPTY (recorded)

Acceptance: every signature file inside the reconstruction tree is verified,
with a per-file valid/invalid record.

Evidence: `find . -name "*.sig" -not -path "./target/*"` → **0 files**.
Additionally, no receipt JSON in receipts/ carries a `signature` field
(`grep -l '"signature"' receipts/*.json` → 0 files), matching
receipts/PROVENANCE.md's honestly-unsigned statement (see PWX-043).

Verdict: the in-tree signature-file set is **empty** — verification is
vacuously complete; per-file record: none exist. Any future .sig file
landing in-tree reopens this clause.

## PWX-042 — receipts/ numbering inventory — RECORDED

Acceptance: inventory receipts/ against its own numbering: org-001, org-002,
psw-001..psw-18.

Evidence (`ls receipts/`): PROVENANCE.md + 18 JSON receipts —
- org-001.json, org-002.json — **2/2 present**
- psw-001.json … psw-010.json — present (zero-padded)
- psw-11.json, psw-12.json, psw-13.json, psw-14.json, psw-15.json,
  psw-18.json — present (unpadded)
- **psw-16 and psw-17 — MISSING** from the psw-001..psw-18 run
- Numbering-convention break at psw-11 (zero-padding dropped)

Verdict: inventory recorded — 16 of 18 psw slots filled; gaps psw-16,
psw-17 named; org pair complete.

## PWX-043 — PROVENANCE.md honestly-unsigned status — STILL ACCURATE (PROVEN)

Acceptance: verify receipts/PROVENANCE.md's honestly-unsigned status is
still accurate.

Evidence: PROVENANCE.md (R-8, 2026-10-10) states all receipts/*.json are
unsigned build receipts with no `signature` field. Re-checked 2026-11-27:
0 of 18 receipt JSONs contain a `"signature"` field; no .sig files exist in
receipts/ (or anywhere in-tree, per PWX-036). The one `signature` string in
PROVENANCE.md is the word in its own disclosure text.

Verdict: **PROVEN** — the honestly-unsigned status remains accurate.
