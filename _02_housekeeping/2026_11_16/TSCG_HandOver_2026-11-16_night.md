# TSCG HandOver — 2026-11-16 (night): stereopsic lot in the ontologies (WS-15 SF-7), gate 1.9.0 (WS-5)

**Date**: 2026-11-16 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt v17 §4). It only loads and points; it holds no authoritative
framework content. It follows `_02_housekeeping/2026_11_16/TSCG_HandOver_2026-11-16.md`, whose
§4 lot is now done.

---

## 1. Load first — by name

- **`head-over-memory`**: every verifiable fact below is a *pointer to check at HEAD*.
- **`tscg-ontology-diagnosis-pipeline`** (1.5.0 in the repo copy): any next lot on ontology
  files.

Then read at HEAD:
1. `ontology/docs/_01_Worksite/WS-15/worksite.yaml` — **SF-7** (stereopsic vocabulary, new)
   and **SF-2** (the score-bearing blocks left for it).
2. `ontology/docs/_01_Worksite/WS-5/worksite.yaml` — item **lot-REASONER-CHANGED** (new).
3. `ontology/toolchain/run_all_layers.py` — docstring §"THE REASONER ON CHANGED FILES (1.9.0)".

---

## 2. Where the work stands — by worksite / sub-item

| WS / sub-item | State | What happened on 2026-11-16 (night) |
|---|---|---|
| **WS-15 SF-7** stereopsic vocabulary | partial | Registered today. Ontologies and M0 done: prose -> stereopsic (Gs for the `\|` formulas line of M2); keys renamed `m2:stereopsicArchitecture`, Tropism `polarityDescription.stereopsic`, `m0:stereopsicArchitectureNote`, `m0.triz:stereopsicNature`; `m2:bicephalousStrategy` deleted; the single `m2:perspective "bicephalous"` -> `"dual"`. Kept: archives, changelog entries, `docs/papers/inputs/`. |
| **WS-15 SF-2** M0 ad hoc score encodings | todo | Now also holds the score-bearing "bicephalous" blocks (list in its note). Still waits for Michel's rule on the qualitative text next to the scores. |
| **WS-5 lot-REASONER-CHANGED** gate 1.9.0 | done | `--reasoner` = M0 sweep + every changed ontology file outside `instances/`; the reminder lists only what this run did not reason. |
| WS-15 SF-3, SF-4, SF-5, SF-6 | unchanged | See WS-15 `worksite.yaml`. |
| WS-16 | unchanged | Registry of sub-projects. |

---

## 3. Session state (perishable — verify, do not trust)

- Three commits on top of `97af1808` (HandOver 2026-11-16): the stereopsic lot, gate 1.9.0,
  then this HandOver with the two worksite items. *Check with `git log --oneline -5`* — the
  SHAs on Michel's machine differ from the VM's (patches re-applied there), the subjects match.
- Michel's machine, 2026-11-16 23:00: `run_all_layers.py --reasoner` -> M0 sweep equal to
  `M0_REASONER`, the 4 changed M1/M2 files PASSED, "Nothing to run by hand", `GATE: PASS`.
- Gate movement frozen with its reason (`golden_values.json`, M2 `_delta_reason`): D1 and G8
  went down with the deleted block, G2 unchanged. *Read the values at HEAD, do not recite.*
- Push: Michel's call (first two commits validated on his machine; this HandOver commit is
  docs only — no reasoner run needed).
- Commit identity (repo rule, `CLAUDE.md` §5): author Echopraxium, no Claude trailer.

---

## 4. What Michel decided (non-verifiable)

- Score-bearing "bicephalous" blocks wait for **SF-2** (not deleted, not renamed now).
- `m2:bicephalousArchitecture` renamed, `m2:bicephalousStrategy` deleted.
- `m2:perspective "bicephalous"` -> **`"dual"`**.
- `docs/papers/inputs/00_M3_Philosophical_Basis_Sketch.jsonld` is an **archive**.
- The stereopsic vocabulary is tracked as **WS-15 SF-7**; the gate change as a **WS-5** item.
- The gate must not only *ask* for the reasoner: `--reasoner` runs it on everything the lot
  changed (gate 1.9.0).

---

## 5. Next — candidates (Michel picks; each names its WS / sub-item)

1. **WS-15 SF-2** — give the rule for the qualitative text next to the scores; then the
   score-bearing blocks go (the "bicephalous" ones included, which closes most of SF-7).
2. **WS-15 SF-7** — `m2:stereopsicArchitecture` is still a phantom predicate (G8): declare it
   (property type + label + a comment written or approved by Michel) or delete it.
3. **WS-15 SF-4** — producers outside the gate; `index.html` (generated gallery) still to
   regenerate (pointer from the morning HandOver).
4. **WS-15 / WS-16 priorities** — still open (`priority: null`).

---

## 6. Small items

- **Account skills**: three update cards were shown on 2026-11-16 (night) —
  `tscg-ontology-diagnosis-pipeline` 1.5.0, `tscg-article-pipeline`,
  `tscg-tensor-to-structural-grammar-migration`. Check they were saved; the repo copies under
  `.claude/skills/` are the reference.
- Possible formal anchor for Odin as "geolocator": the Gs primitive L (Localizability) —
  Michel's call, not written anywhere yet (carried over).

---

## 7. Guardrails

- **Michel decides** wording, modelling and per-key fate; Claude brings inventory, impact,
  patches (`git am`, one mbox when several); Claude never pushes.
- **Patches**: if `git am` fails on every file, first check whether a patch is already applied
  (`git log`); `git am -3` recognises it ("Patch already applied") and goes on.
- **Debt honesty**: a counter falls only when the defect disappears.
- **Archives untouched**: dated records keep the words they recorded.
- **No count recited**: every number comes from a command run in the session.
