# TSCG Analysis — OrganicAlchemy

**Pipeline step**: 2 — Analysis (`tscg-instance-pipeline`)
**Date**: 2026-12-08
**Author**: Echopraxium with the collaboration of Claude AI
**Read at HEAD**: `768a799` (2026-12-07). Every M2 formula below was read in
`ontology/M2_GenericConcepts.jsonld` at that commit.
**Ontology type**: `m3:Poclet` — with `m3:artifactKind.Game` once that facet is graved
(see `ontology/docs/_01_Worksite/Application_Type_and_ArtifactKind_Facet_Proposal.md`;
the facet is optional, so this Poclet does not wait for it).
**Sibling (not this instance)**: *MolecularAlchemy*, the full construction kit, typed
`m3:Application` (metabolic pathways, salts and ions, coenzymes, biopolymers).

---

## Verdict: Alignment

The system models with existing M2 GenericConcepts and the five ASFID dimensions. The
holes found are at **M1** (no chemistry concept for bond, valence, functional group,
isomer, chirality; no biomolecule concept) — expected growth of a domain extension, not
a hole in the framework. One point needs Michel's decision before Step 3 (F, see below).

## 1. The system

A **valence-governed assembly system**, presented as an "Alchemy"-style construction game
in 3D.

- **Primitives**: 6 atom types — C, H, O, N, P, S — each with a valence
  (H 1, O 2, S 2, N 3, C 4, P 5).
- **Links**: covalent bonds of order 1, 2 or 3.
- **One rule**: a molecule is valid when every atom's valence is exactly saturated by the
  orders of its bonds.
- **Recognition**: a built molecule is identified by its **graph** (which atoms, bonded to
  which, with which order — up to renumbering), never by its raw formula; then, when two
  catalogue entries share a graph, by its **stereochemistry** (3D configuration).
- **Catalogue**: ~112 target molecules (appendix) — the reachable states the player
  discovers.

**Minimality argument.** A Poclet's minimality is about its *components*, not about the
number of states it generates: here 6 atom types, 3 bond orders, 1 rule. The ~112
molecules are reachable states, as the 64 hexagrams are states of the I Ching's binary
grammar. **Completeness**: see the ASFID lens — F is the dimension to watch.

**Documented exceptions** (kept visible, not hidden in the rule):
- P = 5 is an expanded octet (phosphate P=O); taken as a conventional valence.
- No ions, no charges, no radicals: acids are drawn in their neutral form (citric acid,
  not citrate). Ions and the ionic bond belong to *MolecularAlchemy*.

## 2. ASFID lens

- **A (Attractor)** — the saturated molecule: every valence filled. Unsaturated
  fragments (free valences) are unstable intermediate states that "want" to close. The
  catalogue is a set of attractors in the space of graphs.
- **S (Structure)** — `St`: the molecular graph (atoms = nodes, bonds = links), then its
  3D geometry (tetrahedral C, planar double bond, aromatic ring). `Ss` (symbol): the
  element symbols and the bond-order notation of the player's palette.
- **F (Flow)** — the weakest dimension. Two readings, to be decided (⏸ point 1):
  (a) **electron-pair sharing** — a bond *is* a shared electron pair; the order counts the
  pairs; F is what the valence budget distributes; (b) the **player's assembly flow** —
  atoms drawn from the palette, bonds added, discoveries unlocked. (a) is a property of
  the system; (b) is a property of the game. Recommendation: (a) for the model, (b) only
  in the simulation.
- **I (Information)** — `It`: the valence of each atom (how many links it can take) and
  the graph itself as the identity of a molecule. The recognition rule (graph, then
  stereo) is an information criterion: same formula ≠ same molecule.
- **D (Dynamics)** — assembly step by step: add an atom, raise a bond order, close a ring;
  the trajectory from free atoms to a saturated attractor. Discovery is the game-level
  echo of this dynamics.

## 3. Anticipated M2 GenericConcepts (formulas read at HEAD)

Core:
- **Composition** (`St × It × A | L**_<`, synthesis) — atoms compose a molecule; small
  molecules compose larger ones (glucose + glucose → maltose).
- **Constraint** (`St × A × D | O + V`) — the valence rule: what cannot be built.
- **Emergence** (`It × St × D`) — properties and shape belong to no atom alone; isomers
  are the sharp case: ethanol vs dimethyl ether (same formula, different graph), maltose
  vs cellobiose (same glucose, α vs β link).
- **Node** (`St × It | L`) and **Link** (`St × It × F`) — atom and bond; the molecule is a
  **Network** (`St × It × F`) with a **Topology** (`St | L`) — chain, branch, ring.

Supporting:
- **Capacity** (`St × It | L`) — valence read as the link capacity of a node (M1 combo
  candidate below, not a new M2).
- **Pattern** (`St × It × A | K | _<`) — functional groups (–OH, –COOH, –NH₂, C=O…) as
  recurring sub-graphs that carry a family's behaviour.
- **Modularity** (`St × It`) and **Imbrication** (`St × St`) — a base inside a nucleotide,
  a glucose inside a disaccharide: built bricks reused as wholes.
- **Hierarchy** (`St × A`) — atoms → functional groups → molecules → mini-polymers.
- **Symmetry** (`St`) — chirality is a broken mirror symmetry: L vs D amino acids, cis vs
  trans 2-butene, glucose vs galactose.
- **Identity** (`St × It × A | V + E`) and **Signature** (`It × Ss | V`) — the graph as
  the molecule's identity; its canonical form as the signature the game matches.
- **Invariant** (`St × A`) — conservation of atoms and of each atom's valence across any
  assembly.

New M2 candidates: **none**. Valence, bond, functional group, isomer and chirality
compose from the above (to be confirmed with `tscg-m2-candidate-filter` at Step 3.1).

## 4. Anticipated M1 (Step 3.2 — ⏸ point 2)

At HEAD, `M1_Chemistry` holds Element, ChemicalSpecies, AtomicProperty,
ElectronConfiguration, ChemicalReaction, ChemicalFamily, Catalyst, Combustion,
Oxidation/Reduction… but **no** concept for: `ChemicalBond`, `Valence`,
`FunctionalGroup`, `Isomer`, `Chirality`, `MolecularGraph`. `M1_Biology` has none for
`AminoAcid`, `Nucleobase`, `Nucleotide`, `Monosaccharide`, `Glycosidic/Peptide linkage`.

Candidates (DomainConceptCombos, each to be written as a composition of M2 concepts):
- Chemistry: `Valence` (Node × Capacity), `ChemicalBond` (Link with an order),
  `FunctionalGroup` (Pattern), `Isomer` (same Composition, different Topology/Symmetry),
  `Chirality` (broken Symmetry).
- Biochemistry: `AminoAcid`, `Nucleobase`, `Nucleotide`, `Monosaccharide`,
  `CondensationLink` — enrich `M1_Chemistry` / `M1_Biology`, or open an
  `M1_Biochemistry` extension? Michel decides.

Namespace note for Step 3.3: `M1_Chemistry` ids are colon-named under `m1:`
(`m1:extension:chemistry:Element`) and its `@context` declares no extension prefix. Per
the pipeline's CTX-5 / WS-10 rule, the M0 must map a dot-form prefix to the namespace the
extension actually uses — to be read at HEAD at Step 3.3, duo mode if ambiguous.

## 5. Comparison with existing instances

- **Ptoe** (`m3:Poclet`, Chemistry): the **alphabet** — elements and the periodic
  structure that fixes their properties (valence included). OrganicAlchemy is the
  **grammar** — how those letters assemble. Natural link: OrganicAlchemy's valences come
  from Ptoe's electron configurations.
- **IChing** (`m3:SymbolicSystemGrammar`): same shape "finite primitives + combination
  rule → a state space", but the I Ching's interpretation is symbolic and multiple,
  whereas chemistry's is empirically arbitrated → Poclet, not SSG. The original Alchemy
  game (arbitrary recipes) is the SSG case already planned at HEAD
  (`M0_AlchemyGame.jsonld (planned)` in `m3:SymbolicSystemGrammar`'s examples).
- **ColorSynthesis**: composition of primaries into derived entities; but there the
  composition is a continuous mix, here a discrete graph.
- **PhaseTransition**: shares the attractor reading (stable states) but not the
  combinatorial structure.

## 6. Anticipated difficulties

1. **F is thin** (above). If neither reading convinces, the Poclet risks failing
   completeness — the honest fallback would be to state it in `…:completeness`.
2. **Recognition engine** — graph isomorphism + stereochemistry is the core of the game
   and must be specified before the simulation (canonical form of a graph; CIP-like
   L/D, cis/trans, α/β descriptors for the cases in the catalogue only).
3. **3D geometry** — VSEPR shapes from a small rule set (tetrahedral / trigonal / linear,
   planar aromatic rings) is enough; no force field.
4. **Catalogue size vs pedagogy** — ~112 entries need a progression (families unlocked in
   order), or the player drowns.

## Detailed verdict

Alignment. No M2 hole, no Popperian tension. Two M1 holes (chemistry structure concepts;
biomolecules), which Step 3.2 will fill as DomainConceptCombos.

## Recommended decision

**Continue to Step 3**, after Michel settles:
1. **F** — reading (a) electron-pair sharing (recommended) or (b) assembly flow.
2. **M1 home** for the biomolecule concepts — enrich `M1_Chemistry` / `M1_Biology`, or a
   new `M1_Biochemistry` extension.
3. **Catalogue** — validate or adjust the appendix.

---

## Appendix — target catalogue (~112, C H O N P S)

| Family | Molecules | n |
|---|---|---|
| Small inorganic | H₂, O₂, N₂, H₂O, H₂O₂, CO₂, NH₃, HCN, H₂S, H₃PO₄ | 10 |
| Alkanes | methane, ethane, propane, butane, isobutane, pentane, hexane, cyclohexane | 8 |
| Alkenes / alkynes | ethene, propene, 1-butene, cis-2-butene, trans-2-butene; ethyne, propyne | 7 |
| Alcohols | methanol, ethanol, 1-propanol, 2-propanol, ethylene glycol, glycerol | 6 |
| Aldehydes / ketones | formaldehyde, acetaldehyde, acetone, butanone | 4 |
| Carboxylic acids | formic, acetic, propionic, butyric, oxalic | 5 |
| Ethers / esters | dimethyl ether, diethyl ether, methyl acetate, ethyl acetate | 4 |
| Amines / amides / nitriles | methylamine, ethylamine, dimethylamine, formamide, acetamide, urea, acetonitrile | 7 |
| Aromatics | benzene, toluene, phenol, aniline, benzoic acid, pyridine, pyrrole, naphthalene | 8 |
| Monosaccharides | glucose, galactose, fructose, ribose, deoxyribose, glyceraldehyde, dihydroxyacetone | 7 |
| Metabolic acids | pyruvic, lactic; Krebs: citric, cis-aconitic, isocitric, α-ketoglutaric, succinic, fumaric, malic, oxaloacetic; + maleic (cis partner of fumaric) | 12 |
| Amino acids | the 20 proteinogenic (L forms) | 20 |
| Nucleobases | adenine, guanine, cytosine, thymine, uracil | 5 |
| Nucleotides | AMP, GMP, CMP, UMP (ribose), dTMP (deoxyribose) | 5 |
| Mini-polymers | glycylglycine, maltose (α-1,4), cellobiose (β-1,4), sucrose | 4 |
| **Total** | | **112** |

Stereo pairs the recognition engine must separate: cis/trans-2-butene, fumaric/maleic,
glucose/galactose, maltose/cellobiose, L amino acids (vs their D mirror, if the player
builds it).

---

## Decisions and open refinement (Michel, 2026-12-08)

- **M1 home**: a new extension **`M1_Biochemistry`** (amino acid, nucleobase,
  nucleotide, monosaccharide, condensation link). Chemistry-structure concepts (bond,
  valence, functional group, isomer, chirality) stay candidates for `M1_Chemistry`.
- **Catalogue**: accepted as a starting point; Michel will test it.
- **No per-molecule M3 profile** (Michel): the model does not carry ASFID / REVOI atoms for
  each molecule; a per-molecule card (names, notations, 2D/3D, reactions) belongs to the
  simulation. The work goes to the M2 / M1 identification below.

## Step 3.1 / 3.2 — draft identification (to validate)

> **Update 2026-12-08 — placement decided**, see
> `ontology/docs/_01_Worksite/M1_ChainedExtensions_Decision.md`: filter session run (ten
> candidates, all M1, no M2 change); no promotion to `M1_CoreConcepts` (Michel); chained
> extensions `M1_Mathematics` ← `M1_Geometry` ← `M1_Chemistry` ← `M1_Biochemistry`;
> `Chirality` inherits from a geometric `Chirality`; `MolecularGraph` and `Isomerism`
> rest on `LabelledGraph`, `GraphIsomorphism` and `Multiset` (mathematics).

Every M2 formula and definition below was read in `M2_GenericConcepts.jsonld` at
`768a799`. Combos are written in the `m1:comboOf` form (`Fm2(…)`) used by
`M1_CoreConcepts` and `M1_SystemicModeling` — not the older
`Fm1m2(Chemistry, A × S × F × It × D)` form of `M1_Chemistry`, which still uses the bare
`S` (pre-reform).

### M2 GenericConcepts mobilised (no new M2)

| M2 | Formula | Role in OrganicAlchemy |
|---|---|---|
| Composition | `St × It × A \| L**_<` | atoms → molecule; small molecules → larger ones |
| Constraint | `St × A × D \| O + V` | the saturation rule: what cannot be built |
| Capacity | `St × It \| L` | upper structural limit → the valence of an atom |
| Node / Link / Network | `St × It \| L` / `St × It × F` / `St × It × F` | atom / bond / molecule as a graph |
| Topology | `St \| L` | chain, branch, ring |
| Invariant | `St × A` | atoms and valences conserved across assembly |
| Emergence | `It × St × D` | properties and shape of no atom alone; isomers |
| Pattern | `St × It × A \| K \| _<` | functional group (–OH, –COOH, –NH₂, C=O…) as a reusable motif |
| Modularity / Hierarchy | `St × It` / `St × A` | bricks reused as wholes; atoms → groups → molecules → mini-polymers |
| Symmetry | `St` | invariance under transformation — its mirror breaking gives chirality |
| Polarity | `St × It × A` | N mutually exclusive poles: L/D, cis/trans, α/β (N = 2) |
| Signature | `It × Ss \| V` | unique identification → the canonical graph the game matches |
| Code | `It × Ss` | rules of transformation between domains → nomenclature (graph ↔ name) |
| Representation | `It × St \| R \| Ss` | IUPAC name, SMILES, 2D / 3D depictions |
| Fusion | `St × D \| _<` / `St × D \| _>` | union / separation → condensation / hydrolysis |
| Transformation | `D × St × It` | change of structure and identity in a reaction |

Considered and **rejected** after reading the definitions: `Imbrication` (`St × St`) is
self-similarity (a subsystem reproducing the parent's structure) — a base inside a
nucleotide is not that; `Identity` (persistence and self-restoration across
transformations) — `Signature` is the exact fit for recognition; `Cluster` (active
processing role) — not a chemical family.

### M1 candidates — `M1_Chemistry` (enrich)

| Candidate | Combo | Note |
|---|---|---|
| Valence | `Fm2(Node, Capacity)` | the link capacity of an atom |
| CovalentBond | `Fm2(Link, Capacity)` | **decided (Michel)**: a bond *consumes* part of the atoms' capacity — 1, 2 or 3 units — which is what makes double / triple bonds natural |
| MolecularGraph | `Fm2(Network, Topology, Signature)` | the molecule *is* its graph; recognition by graph, not formula |
| FunctionalGroup | `Fm2(Pattern, Modularity)` | defines the families of the catalogue |
| Isomerism | `Fm2(Composition, Emergence, Signature)` | same composition, different graph or configuration → different molecule |
| Chirality | `Fm2(Symmetry, Polarity)` | broken mirror symmetry, two exclusive poles |
| ChemicalNomenclature | `Fm2(Code, Representation, Signature)` | IUPAC / SMILES: reversible encoding of the graph |
| Condensation | `Fm2(Fusion, Transformation)` | pole `_<` = condensation (releases H₂O), pole `_>` = hydrolysis; general (esters, amides), hence Chemistry, not Biochemistry |

### M1 candidates — new extension `M1_Biochemistry`

Anti-overfitting stance (`tscg-m2-candidate-filter`, decomposability test): one combo
for the general notion, the biomolecule families as **subclasses**, not as new combos.

| Candidate | Kind | Note |
|---|---|---|
| Monomer | combo `Fm2(Modularity, Hierarchy, Composition)` — **decided (Michel)**, with subclasses below | a brick that keeps its identity inside a larger molecule |
| AminoAcid, Monosaccharide, Nucleobase, Nucleotide | `rdfs:subClassOf` Monomer | told apart by their functional groups (M1_Chemistry), not by new M2 compositions |
| BiomolecularLinkage | subclass of Condensation | Peptide / Glycosidic (α, β) / Phosphoester — the linkage types of the catalogue |

Out of the Poclet (for *MolecularAlchemy*): Polymer (glycogen, cellulose, DNA…),
metabolic pathway, coenzyme.

### ValueSpace attributes (decided: valence as a ValueSpace — Michel)

Form read at HEAD: `m2:hasAttribute` is a **list** of attribute nodes named by
`rdfs:label` and typed `m2:ValueSpace` (never a map keyed by attribute name — bare keys).
Clean model at HEAD: `m1:extension:electronics:WaveformMode`.

```json
"m2:hasAttribute": [
  { "rdfs:label": "valence", "@type": "m2:ValueSpace",
    "m2:description": "Bond units an atom can engage (conventional valence of the neutral atom: H 1, O 2, S 2, N 3, C 4, P 5). Saturation rule: the sum of the bond orders of an atom equals its valence.",
    "m2:possibleValues": ["1", "2", "3", "4", "5"] }
]
```
on **Valence**; and on **CovalentBond**:
```json
"m2:hasAttribute": [
  { "rdfs:label": "bondOrder", "@type": "m2:ValueSpace",
    "m2:description": "Capacity units the bond consumes on each of its two atoms; 'aromatic' is governed by the aromaticity rule (AromaticRing), not by a fixed number of units.",
    "m2:possibleValues": ["1", "2", "3", "aromatic"] }
]
```
and on **Chirality** (`Polarity`, N = 2 per descriptor):
```json
"m2:hasAttribute": [
  { "rdfs:label": "configuration", "@type": "m2:ValueSpace",
    "m2:description": "Stereo descriptor distinguishing two molecules with the same graph.",
    "m2:possibleValues": ["L", "D", "R", "S", "cis", "trans", "alpha", "beta"] }
]
```
The element → valence table is instance data (M0 catalogue), not M1.

### Open for Step 3

1. **Aromatic rings — decided (Michel): an `aromatic` bond order + 3D representation.**
   The separate rule, because a flat "aromatic = 1.5" fails:
   - benzene C: 2 × 1.5 + 1 (H) = 4 ✅; pyridine N: 2 × 1.5 = 3 ✅;
     **pyrrole N–H: 2 × 1.5 + 1 = 4 ≠ 3 ❌** — same for the N–H of the purines and
     pyrimidines (adenine, guanine, histidine, tryptophan).
   - Rule adopted: (i) in the σ skeleton an aromatic bond counts **1**; (ii) each ring
     atom contributes π electrons — C 1, pyridine-type N 1, pyrrole-type N–H (or O, S)
     2 — and the saturation check is σ + π contribution = valence, the lone pair of an
     N–H type atom counting as its contribution; (iii) the ring is aromatic if it is a
     planar cycle whose π count is **4n + 2** (Hückel: 6 for benzene / pyridine / pyrrole,
     10 for naphthalene and the fused purine rings).
   - Hence aromaticity is a property of the **ring**, not of a bond: new M1 candidate
     **AromaticRing** = `Fm2(Topology, Emergence, Symmetry)` (cycle + emergent property
     + planar symmetry), to pass `tscg-m2-candidate-filter`.
   - Side benefit: with an aromatic order, the two Kekulé drawings of benzene collapse to
     one graph — recognition needs no special case.
   - 3D: planar ring, sp² angles 120°, all ring bonds equal (≈ 1.39 Å vs 1.54 single /
     1.34 double), π cloud drawn as two tori above and below the plane. Pedagogical
     contrast to show side by side: benzene (flat) vs cyclohexane (chair).
   - Game: the player may build a Kekulé ring; the engine detects aromaticity (Hückel)
     and converts it — a discovery moment ("this ring is aromatic").
2. `M1_Biochemistry` namespace: read the convention used by the most recent extension at
   HEAD before creating it (CTX-5 / WS-10), and register the domain in `M1_Domains`.
3. Each candidate goes through `tscg-m2-candidate-filter` (placement decision) before
   being written.
