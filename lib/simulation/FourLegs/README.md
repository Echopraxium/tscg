# lib/simulation/FourLegs — PyGame generation (obsolete)

**Author:** Echopraxium with the collaboration of Claude AI
**Status:** OBSOLETE. Everything written with PyGame is to be migrated to
[`ThreeLegs`](../ThreeLegs/README.md). Do not extend; do not start a new PyGame simulation.
Formerly `src/tscg/simulation-engine/` (moved 2026-11-14, WS-14).

## What it is

- one `*_sim.py` per poclet, physics hard-coded in each script (the black box that
  ThreeLegs removes: no law is declared, inspectable or checkable). Since 2026-12-04 only
  the poclets that have **no HTML/JS page yet** keep a PyGame script, all of them here:

| Poclet | Script | Launcher | Screenshot |
|---|---|---|---|
| ComplexChemicalSynapse | `complex_chemical_synapse_sim.py` | `_00_Run_ComplexChemicalSynapse.bat` | `screenshots/ComplexChemicalSynapse_Simulation.png` |
| Tpack | `tpack_sim.py` (the hexagon version of 2026-11-15) | `_00_Run_Tpack.bat` | `screenshots/TPACK_Simulation.png` |
| TvTestPattern | `tv_test_pattern_sim.py` | `_00_Run_TvTestPattern.bat` | — |

- `_00_*.txt`: notes from the time (a reasoner / RAG pipeline to generate PyGame
  simulations from an ontology). History, not an authority.

Run (if needed for comparison during a migration): `pip install -r requirements.txt`,
then `python <name>_sim.py` (or the launcher).

## Retired on 2026-12-04 (preprint v7, D5 lot 1)

Michel, 2026-12-04: "Si on a une simulation en js on peut supprimer celle en python".
Every PyGame script whose poclet has an HTML/JS page was deleted, with its copies in the
poclet folders and their launchers, notes and screenshots: ColorSynthesis,
ExposureTriangle, FireTriangle, FourStrokeEngine, PhaseTransition, Transistor,
KindlebergerMinsky, MtgColorWheel, Vco — and `poclet_parser.py`, which only two of them
imported. They remain in the git history (`git log --all -- lib/simulation/FourLegs/`).
The three scripts above were moved here from their poclet folders (no copy left there).

A migration is done when the poclet's simulation runs on ThreeLegs (its physics in
`K.LAWS`, or declared out of scope in `kit/ENGINE_SCOPE.md`); the PyGame script is then
deleted, and the poclet README no longer points to it.
