# M1 chained extensions — decision record

**Version**: 0.1.0
**Date**: 2026-12-08
**Author**: Echopraxium with the collaboration of Claude AI
**Project**: TSCG (Transdisciplinary System Construction Game)
**Status**: DECIDED, *until further notice* (Michel, 2026-12-08) — to be refined
**Read at HEAD**: `30f4720` (2026-12-08)
**Trigger**: the M1 identification of the poclet OrganicAlchemy
(`instances/poclets/OrganicAlchemy/M0_OrganicAlchemy_analysis.md`)

---

## 1. Decision

An M1 domain extension may **specialise a concept of another M1 extension**, which it
imports. The chemistry concept `Chirality` is a subclass of a geometric `Chirality`,
itself declared in an extension that derives from a mathematics extension.

```
M1_Mathematics  ←  M1_Geometry  ←  M1_Chemistry  ←  M1_Biochemistry
(SetTheory,         Chirality   ←   Chirality          Monomer + subclasses
 GraphTheory)                       (+ L/D, R/S, cis/trans, α/β)
```

## 2. Why — rejected alternatives

The filter session of 2026-12-08 (`tscg-m2-candidate-filter`) placed ten candidates in
M1 (no M2 change). Four had non-chemical analogues (Valence, Isomerism, Chirality,
SystematicNomenclature) and were first proposed for `M1_CoreConcepts`. **Not validated
(Michel)**:
- they all came from one single phenomenon (the filter's first warning sign, valid for
  the M1 core as for M2);
- their non-chemical examples are analogies, not existing M0 instances;
- the 13 combos of `M1_CoreConcepts` at HEAD are system *dynamics* (Cascade,
  Oscillator, Propagation, Inertia…); these candidates are structural.

Chained extensions give the generic notion a home at the right level (mathematics,
geometry) **without** promoting a concept to the core on one phenomenon. A later domain
(music, physics…) inherits it when it needs it.

## 3. Grounding at HEAD

- **M2 already names chirality**: the `symmetry_type` ValueSpace of `m2:Symmetry`
  describes chirality (handedness) as the breaking of reflection symmetry.
- **Domains already nest** in `M1_Domains`: `GameTheory` and `DecisionTheory` ⊑
  `Mathematics`; `Geophysics` ⊑ `Geology` and `Physics` (two parents). Hence
  `Geometry` ⊑ `Mathematics`, `SetTheory` ⊑ `Mathematics`, `GraphTheory` ⊑
  `Mathematics`, and `Biochemistry` ⊑ `Chemistry` and `Biology`.
- **What is new**: concept inheritance across extensions (`rdfs:subClassOf` towards a
  class of another extension). No extension does it at HEAD.
- **The M1 gate allows it**: `M1_Schema.shacl.ttl` requires a domain combo to carry
  `rdfs:subClassOf m2:DomainConceptCombo` (`sh:hasValue`, min 1) — a second parent is
  admitted; no shape restricts the target of `rdfs:subClassOf` to M2. Whether
  `check_M1.py` and the reasoner follow an import between extensions is **not assumed**:
  the gate of the first lot (`M1_Geometry`) answers it.

## 4. Content of the chain (first lots)

| Extension | Domain(s) | Concepts | Used by OrganicAlchemy for |
|---|---|---|---|
| `M1_Mathematics` | Mathematics; SetTheory, GraphTheory ⊑ Mathematics | `Multiset`; `LabelledGraph`, `GraphIsomorphism` | the composition (raw formula = multiset of atoms); recognition by graph; isomers = same multiset, non-isomorphic graphs |
| `M1_Geometry` | Geometry ⊑ Mathematics | `Chirality` (geometric, Kelvin's sense; a topological variant — knots — left for later) | stereo recognition |
| `M1_Chemistry` (enriched) | Chemistry | Valence, CovalentBond, MolecularGraph, FunctionalGroup, Isomerism, Chirality, ChemicalNomenclature, Condensation, AromaticRing | the assembly rule and the catalogue |
| `M1_Biochemistry` (new) | Biochemistry ⊑ Chemistry, Biology | `Monomer` + subclasses AminoAcid, Monosaccharide, Nucleobase, Nucleotide; linkage subclasses of Condensation | the biomolecules of the catalogue |

**Deferred**: NumberTheory (no user yet — 4n + 2 is a property of the aromatic ring, not
a number-theory concept). **Not decided**: whether `Valence` and `ChemicalNomenclature`
also get a generic parent later.

## 5. Order of the lots

One lot per extension, in dependency order, each closed by the gate with the reasoner
(`run_all_layers.py --reasoner`), moved counts shown to Michel before any
`--update-golden`; the D1 (bare keys) count must not rise:

1. `M1_Mathematics` (+ its domains in `M1_Domains`)
2. `M1_Geometry`
3. `M1_Chemistry`
4. `M1_Biochemistry`

Then the M0 `M0_OrganicAlchemy.jsonld` (M0 count 44 → 45).
