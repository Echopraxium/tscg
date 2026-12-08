# TSCG Analysis — PietStep

**Version**: 0.2.0
**Date**: 2026-12-09
**Author**: Echopraxium with the collaboration of Claude AI
**Pipeline step**: 2 — Analysis (`tscg-instance-pipeline`)
**Status**: DECIDED — all Step 2 decisions taken by Michel (2026-12-09); ready for Step 3 (Modeling)
**Read at HEAD**: `ccd23b2` (2026-12-08) — `M2_GenericConcepts.jsonld`, `M1_CoreConcepts.jsonld`,
`instances/`, `ontology/M1_extensions/`

## Scope (decided in Step 1)

PietStep is a **poclet** of the *execution rule* of Piet, the esoteric programming language
by David Morgan-Mar in which a program is a bitmap of coloured blocks. It is not the
language as a whole (a later Symbolic System Grammar candidate) nor the IDE (a later
`m3:Application` candidate, once that type is graved — see
`ontology/docs/_01_Worksite/Application_Type_and_ArtifactKind_Facet_Proposal.md`).

Five essential parts (minimal + complete):

1. **Codel grid** — the image, partitioned into colour blocks (plus black and white).
2. **Transition table** — (Δhue mod 6) × (Δlightness mod 3) → one of 17 instructions.
3. **Navigation head** — the Direction Pointer (DP) and Codel Chooser (CC).
4. **Stack** — the only data store.
5. **Halt rule** — after 8 blocked attempts (CC toggled, then DP rotated, alternately), the program stops.

## Verdict: Alignment (with two non-blocking findings)

The system is fully expressed by existing M2 GenericConcepts. Two findings are recorded
below (M1 domain absent; one M1 CorePattern candidate); neither blocks Step 3.

## ASFID Lens

- **A (Attractor)**: the halt — once 8 attempts fail, execution reaches a terminal state it
  never leaves. The program's purpose (its output) is reached there.
- **S (Structure)**: the codel grid and its partition into blocks; black blocks and image
  edges as walls; white blocks as instruction-free passages.
- **F (Flow)**: two flows — control flow from block to block across the image, and data
  flow through the stack (push / pop / arithmetic / output).
- **I (Information)**: the instruction is **not in any colour** — it is in the *difference*
  between two adjacent colours (hue step, lightness step). The value pushed is the *size*
  of the block just left. Information is relational and geometric.
- **D (Dynamics)**: deterministic step-by-step execution; DP/CC rotations when blocked
  (`pointer` and `switch` also rotate them from stack values) — the only branching mechanism.

## Anticipated M2 GenericConcepts

Formulas read on `M2_GenericConcepts.jsonld` at HEAD `ccd23b2`.

| GenericConcept | Formula | Anticipated role |
|---|---|---|
| Language | `Ss × F \| K` | Piet itself: a structured system of symbols producing meaning by flow |
| Code | `It × Ss` | The transition table (colour difference → instruction) |
| Coding | `It × St × D \| _^` / `_$` | Writing a program as an image / reading an image as a program (the IDE's compiler and interpreter) |
| Representation | `It × St \| R \| Ss` | The image *is* the program — Map and executable at once |
| Relation | `St × Ss` | Adjacency of two blocks: the carrier of each instruction |
| Processor | `St × It × F × D` | The interpreter that transforms the image into an output |
| State | `St × It \| L` | Current block + DP + CC + stack content |
| Step | `St × It × D` | One block-to-block transition |
| Action | `D × It` | The instruction executed by a Step (push, add, out…) |
| Storage | `St × F` | The stack (LIFO accumulation of values) |
| Constraint | `St × A × D \| O + V` | Black blocks and image edges, which restrict the route |
| Trajectory | `A × D × F` | The execution trace actually followed over the image |
| Path | `St × It × D` | The route *as designed* by the programmer (the intended reading order) |
| Threshold | `A × It × D \| L` | The count of 8 failed attempts that switches the program to halt |
| Invariant | `St × A` | Program semantics unchanged by codel size and by a global hue or lightness rotation |

M1 Core combo also relevant: `m1:AbsorbingState` (the halt is a state that is never left).

### Modeling choices (decided by Michel, 2026-12-09)

- **Stack = `Storage` only, not `Memory`.** A LIFO stack is a discrete accumulator through
  which values are exchanged (`Storage` = `St × F`). `Memory` is not mobilized; its current
  formula is itself under review (Finding 3).
- **Path and Trajectory, both.** Their contrast is the poclet's Map/Territory lesson: the
  Path is the route the programmer *drew*; the Trajectory is the one the interpreter
  *followed*. A bug is the gap between them. The simulation overlays the two.
- **Transducer not used.** At HEAD it converts a flow of one *physical* type into another;
  Piet stays in the informational register. `Processor` is sufficient.

## Key insight — the global-rotation Invariant

Because every instruction depends only on differences taken modulo 6 (hue) and modulo 3
(lightness), adding the same hue step (or lightness step) to every colour of the image
leaves the program **exactly** unchanged. The same holds for the codel size. Visually:
a red Mondrian and a blue Mondrian can be the same program. This is the hook for the
public demonstration (LinkedIn) and a clean, testable `Invariant` for the simulation.

## Comparison with existing instances

- **QRCodeToPocketCity** (poclet): an image that carries a payload under a dual-reading
  constraint. PietStep pushes it further — the image is not data but *instructions*.
- **MtgColorWheel** (poclet): another cyclic colour wheel, but its colours carry identity
  and polarity (allied/enemy). In Piet, colours carry nothing alone; only the *step* between
  them counts. Good contrast for a "same wheel, two semantics" note.
- **ColorSynthesis** (poclet): colour as physics (additive/subtractive mixing) vs colour
  as symbol here.
- **TriskeleToolchain** (symbolic system grammar): a full VM and toolchain. PietStep is a
  minimal stack machine — a candidate pedagogical stepping stone towards it.
- **Exercises cluster** (`_00_UserGuide/exercises/`): LogicGates, BubbleSort, GameOfLife,
  MazeGenerator — the same "computation without an M1 domain" situation (finding 1).

## Detailed findings

### Finding 1 — No M1 domain for computing (non-blocking)

`ontology/M1_extensions/` at HEAD has no computing / programming-languages extension.
Existing computation-oriented instances use a free-text `m1:domain` (QRCodeToPocketCity:
"Coding Theory"; TriskeleToolchain: "Virtual machine design, compiler theory…").
Proposal: `m1:domain` = "Esoteric Programming Languages" (free text), **no new extension**
for one poclet. The cluster (PietStep + the exercises above + TriskeleToolchain) is
evidence to keep for a future `computing` extension decision.

### Finding 2 — M1 CorePattern candidate: Differential Coding (non-blocking)

Meaning carried by the *difference between adjacent symbols*, not by the symbols, appears
in unrelated domains: Piet (colour steps), telecommunications (differential phase-shift
keying, NRZI), signal compression (delta / DPCM coding), music (a melody is defined by its
intervals, hence invariant under transposition — `music` extension exists).
It decomposes into existing M2 concepts (`Code` + `Relation` + `Invariant`), so by the
`tscg-m2-candidate-filter` Decomposability test it is **not** an M2 candidate; at most an
M1 CorePattern (combo). Not needed to model PietStep — to be filtered separately if Michel
wants to pursue it.

### Finding 3 — `m2:Memory` formula outside the grammar (non-blocking, routed to WS-3)

`m2:Memory` = `∫(D−F)dτ` at HEAD: neither `∫` nor `−` belongs to a monoid. This is already an
open front in `ontology/docs/_01_Worksite/WS-3/M2_Formulas_Review_with_Gs_README.md` (§8,
opened 2026-12-01, trigger CognitiveBiases; provisional candidate `St × It | T`, not decided).
PietStep adds one piece of evidence: a stack is `Storage` (`St × F`, values are exchanged),
whereas a memory is inert until read — supporting a Memory formula without `F`.
Michel (2026-12-09): the formula is unorthodox and must be revised. To be handled in WS-3,
through `tscg-ontology-diagnosis-pipeline`, not inside this poclet.

## Step 3 decisions (all taken by Michel, 2026-12-09)

1. **`m1:domain` = "Esoteric Programming Languages"** (free text, no new M1 extension).
2. **Stack = `Storage` only**; **Path and Trajectory** both mobilized.
3. Instruction subset: the full 17-entry table is displayed; which instructions the demo
   uses follows from the generated Hello World image.
4. **Decided (Michel, 2026-12-09): "Hello World"**, the reference program of the genre.
   Consequences for Step 4:
   - the image is produced by our own Piet generator (text → image, the `Coding _^` side),
     not copied from a third-party Hello World image — no licence question, and it
     demonstrates Coding;
   - the run is long (hundreds of steps): the simulation needs a speed control and a
     "run to next output" button, so the viewer sees each letter appear;
   - the global-rotation Invariant is shown on this same image (recoloured, same output).

## Recommended Decision

**Continue** to Step 3 (Modeling).

## References

- David Morgan-Mar, *Piet* — language specification: https://www.dangermouse.net/esoteric/piet.html
