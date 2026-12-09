# TSCG HandOver — 2026-12-09: named constants delivered → WS-3 Processor / Transducer / Memory cluster

**Date**: 2026-12-09 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4). It loads and points; it holds no authoritative
framework content. Every number below is a *pointer to re-measure at HEAD*, not a fact.
Continues the HandOver of 2026-12-01 (CognitiveBiases → WS-3, §3 candidates 1–3), kept in the
claude.ai Project as `claude/TSCG_HandOver_2026-12-01_cognitive-biases-ws3.md`.
A copy of this file lives in the Project as
`claude/TSCG_HandOver_2026-12-09_named-constants_WS3-processor-cluster.md`.

---

## 1. Load first — by name

- **`head-over-memory`** — read at HEAD, never recite.
- **`tscg-ontology-diagnosis-pipeline`** — every formula change in M2.
- **`tscg-m2-candidate-filter`** — if a concept is proposed as "missing".
- **`tscg-instance-pipeline`** — PietStep is at the end of Step 2.

Then read at HEAD:
1. `ontology/docs/_01_Worksite/WS-3/M2_Formulas_Review_with_Gs_README.md` §8
   ("Open front opened 2026-12-01": Memory / Processor / Transducer).
2. `ontology/M3_GrammarFoundation.jsonld` registry `SpecialElements` and
   `ontology/M3_OdinsWisdom.jsonld` (EquilibriumPole) — the new symbols.
3. `instances/poclets/PietStep/M0_PietStep_analysis.md` (Finding 3: Memory).

---

## 2. What was delivered (two mboxes, base HEAD `ccd23b2`)

**Check first** with `git log --oneline origin/main -8` that Michel pushed them.

| mbox | Commits |
|---|---|
| `Named_constants_equilibrium_and_neutrals.mbox` (4 commits) | (1/2) the equilibrium element `_^ \| _$` is written **`_=`** (was `_0`) in every live file; (2/2) symbols of the special elements: **`_1`** EmptyTerritory (neutral of ×), **`_0`** EmptyMap (neutral of +), **`_{}`** StereopsisEmptySet (neutral of \|), **`_*`** StereopsisUniversalSet (pseudo-absorbent of \|); a README fix: `M3_OdinsWisdom_README.md` no longer writes "δ₁ = max" on the neutral element (residue of WS-15 SF-3, M3_OdinsWisdom 1.14.0); this HandOver |
| `PietStep_Step2_analysis.mbox` | PietStep Step 2 analysis v0.1.0 → 0.2.0 (decisions taken) |

Validation of the named-constants lot (Claude's VM, Java 25): gate
`run_all_layers.py --reasoner` PASS after each step, counts unchanged; the 7 ontology files
changed since `origin/main` all PASSED; M0 sweep matches `M0_REASONER`. The README fix and
this HandOver are documentation only (no reasoner needed). **Michel confirms on his machine**
(plain gate run) before the push.

Decisions (non-verifiable — Michel's words):
- 2026-12-05 (conversation "Retrait Scores dans simulations HTML"): `_1` "cf élément neutre
  de la multiplication"; "je veux nommer les 3"; `_=` "pour équilibre"; "ok pour
  StereopsisUniversalSet = _*".
- 2026-12-09: table of 2026-12-05 confirmed; StereopsisUniversalSet keeps its name; fix the
  "δ₁ = max" README residue.

After the push: refresh the Project copies (ReferenceCorpus, FileTree) — they still cite `_0`
as the equilibrium element.

---

## 3. WS-3 — the Processor cluster (next)

Cluster named by Michel (2026-12-09): **Processor, Transducer (subclass of Processor),
Representation, Memory**. State at HEAD `ccd23b2` (re-read):

| Concept | Parent | Formula at HEAD | Status |
|---|---|---|---|
| Processor | GenericConcept | `St × It × F × D` | D and F coupled (2026-12-01); `\| T` open |
| Transducer | **Processor** | `F × St × It` | **violates rule A** (no D; comment says "a-temporal") |
| Representation | GenericConcept | `It × St \| R \| Ss` | graved (GS-7) |
| Memory | GenericConcept | `∫(D−F)dτ` | outside the grammar; provisional `St × It \| T` |

**New reading (Michel, 2026-12-09): "the Transducer is a reversible Processor."**
Proposal on the table, **NOT decided**: `Transducer = St × It × F × D | _=`.
- Rule A satisfied (full Processor core).
- Reversibility of a *process* (works both ways — the dynamic loudspeaker that is also a
  microphone) written with `_=` (R1: fusion of both directions, no privileged direction),
  distinct from R2 (absence of D = reversibility of a *state*, e.g. Stase, Memory).
  If adopted, R2 should be made precise in WS-3.
- Gives the distinguishing factor X (R4 collision with Processor removed).
- Coherence: `Coding = It × St × D | _^ / _$` carries the two oriented directions; the
  Transducer is the processor capable of both; a Memory sits between them (written `_^`,
  read `_$` — the MIDI file).
- Collision check at `ccd23b2` (M2 + M1_Core + all M1 extensions): none exact; `_=` also in
  Balance, TriadicBalance (other cores); same core as Processor with another Gs: Duplication
  (`… | V`).
- Open: losses ("interchangeable, with risks of loss" — the performer's Signature in MIDI):
  instance property, or in the formula?

**Memory — acquired readings (2026-12-01)**: a system, not a function (write / read =
`Coding`); input / output of a Transducer, not a subclass of it; no F, no D, no poles.
Subclass links examined and rejected: Transducer (F, D), Storage (F). Representation was
rejected when its candidate carried K; it now carries `| R | Ss` — R fits a written trace,
Ss (standing for something else) is still the obstacle. To re-examine.

**New residue (PietStep trigger)**: `m2:Storage` (`St × F`) is commented as a *function*
("Function of retaining…"). Per Michel's system / function distinction: Storage = the
function, Memory = the system → relation `Memory m2:implementsProcess m2:Storage`
(precedent GS-5 `Observer implementsProcess Workflow`)? To check with Michel.

Proposed order: Processor (`| T`?) → Transducer → Memory (formula + read relation) → debt
(3 instances copying `∫(D−F)dτ`: ButterflyMetamorphosis, CellSignalingModes,
ExposureTriangle; M1 combos `m1:Hysteresis`, `m1:Inertia`).

---

## 4. PietStep (poclet, Step 2 done)

Decisions (Michel, 2026-12-09): `m1:domain` "Esoteric Programming Languages" (free text);
stack = `Storage` only; `Path` and `Trajectory` both; demo program "Hello World", image
produced by our own generator. Existing Piet IDEs (piet.gulla.net — fork of MasterPiets;
Pietron, MIT; PietPlus) make a TSCG "IDE Piet" Application redundant: Claude proposed to drop
it and keep the poclet's value in the TSCG reading (Path/Trajectory overlay, global-rotation
Invariant, relational Code) — **awaiting Michel's decision**; the analysis's Scope section
still mentions the IDE.

## 5. Guardrails
- Michel decides formulas and wording; Claude brings residues, collision checks, patches.
- Commit identity: author `Echopraxium <echopraxium@gmail.com>`, **no Claude trailer**
  (`CLAUDE.md` §5, `.githooks`).
- `cmd` on Michel's machine: no heredoc — commit messages as a file (`git commit -F`).
