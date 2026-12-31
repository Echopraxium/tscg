# TSCG — Preprint v7 §4 (Instances, Kits, Simulations) — line-by-line inventory

**Date**: 2026-12-29 · **Author**: Echopraxium with the collaboration of Claude AI
**Base**: `main` = `4bf190d` (rule of the Choice + §3 pushed). File:
`docs/papers/preprints/v7_sections/04_Instances_Kits_Simulations.md` (+ Appendix A, its
generator). **No patch before Michel validates.**

Codes: **U** update to HEAD · **R** rewrite · **K** keep · **Q** question for Michel.

§4 has drifted far less than §3: it was rewritten in November around the Kit, and the §2 lot
already replaced « proof term » (l. 12–14). Measured at `4bf190d`:
- M0 files per folder: poclets 33 files (29 instances — some instances have several files,
  e.g. ColorSynthesis), systemic-frameworks 4 files (3 instances), symbolic-system-grammars 2,
  tscg-tools 4 (2 « in active use », the generator's `ACTIVE_TOOLS`), **case-studies 1
  (WellsFargo)**, transdisclet 0.
- `gen_appendix_A.py` gives 29 / 3 / 2 / 2 = 36 and **has no case-studies section**.
- `m2:Source` and `m2:Sink` do not exist (l. 95–96 is right); `m2:Storage`, `m2:Threshold` do.
- WS-14 SIM-13 is `scoped` (§4.4 is right). Kit workshops at HEAD: Larsen (`kit/larsen`),
  Sunflower (`kit/tournesol`), Drinking bird (`kit/oiseau`); Thermostat as a poclet
  (`instances/poclets/Thermostat/static`).
- UserGuide (Smart Prompt 17.2–17.4, 2026-12-28/29): three modes of use, results in the
  conversation, no GitHub account needed, none implies publishing.

| # | Line | HEAD text (short) | Problem | Proposal | Code |
|---|---|---|---|---|---|
| D1 | 18 | « Instances with an M0 file (HEAD `a57e17c`) » | old sha; the TscgTool row counts the 2 tools in active use, not the 4 with an M0 file | header « Instances (HEAD, 2026-12-29) »; TscgTool row « 2 in active use (4 with an M0 file) » | U |
| D2 | 16, 25–27 | « Four instance types are populated »; « Three further types are declared but not yet populated (**CaseStudy**, TransDisclet, RealWorldSystem) » | **CaseStudy is populated**: WellsFargo (2026-12-17, first `m3:CaseStudy`, origin Tei Brown / AEGIS) | « Five instance types are populated »; new row **CaseStudy** — « a documented, anecdotal event with stereotype value for a transformation (Wells Fargo sales-quota scandal) » — 1; « Two further types are declared but not yet populated (TransDisclet, RealWorldSystem) » — wording **Q1** | U / Q |
| D3 | 30 | « The full list is in Appendix A, generated from HEAD » | the generator omits case-studies | `gen_appendix_A.py`: add the case-studies folder (section « Case Studies (1) »), total 37; header « M2 formulas are under review (WS-3, WS-17, §3.6) »; regenerate | U |
| D4 | 38–59 | three generations | — | keep | K |
| D5 | 63–104 | the Kit, Thermostat, Larsen, Sunflower, Drinking bird; « Storage and Threshold are M2 GenericConcepts; Sink and Source are, so far, names of the Kit only » | true at HEAD | keep | K |
| D6 | 108–136 | hard-coded laws, electronic-piano syndrome, WS-14 SIM-13 planned engine | true at HEAD (SIM-13 `scoped`) | keep | K |
| D7 | 140–158 | two TscgTools with figures | consistent with D1 | keep | K |
| D8 | 164–169 | UserGuide « still asks the newcomer to model in the abstract, through text » | still true, but the UserGuide now offers three modes (mode 1: nothing to install, results stay in the conversation, no GitHub account) | add one clause: « It now offers three modes of use, the first with nothing to install and results that stay in the conversation; » — **Q2** (or keep as is) | U / Q |

## Questions (one at a time)

1. **D2 — CaseStudy**: add the row and its one-line definition as above, and the sentence on
   the two types still empty?
2. **D8 — UserGuide**: mention the three modes in §4.6, or keep the paragraph as it is?

Expected gate effect: text and one generator script; no ontology file; no reasoner run.
