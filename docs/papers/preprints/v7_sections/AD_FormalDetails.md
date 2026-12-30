## Appendix D — Formal Details

This appendix collects the formal details of §2 that the main text only summarises.

### D.1 Limit configurations of Gs

Two limit configurations keep an optical name: the neutral element of `|`,
StereopsisEmptySet `_{}` — a primitive constant, not derived from `_1` and `_0` — is
**Divergent Strabismus**: nothing is fused (`x | _{} = x`); its opposite, the `StereopsisUniversalSet`, is **Convergent Strabismus** — a
degenerate limit where everything is said and nothing means. They are two extremes of
the algebra, not the ends of a scale.

### D.2 Hybrid notation

In hybrid formulas the operators separate the grammars, and Territory types that could
collide with Gs names carry their index: `A × St × It × D | K`.

### D.3 Type system and producing functions

| Level | Content | Layer |
|---|---|---|
| **𝕋₀** ∪ **𝕂** | the 16 generators and the 6 constants: the alphabet Σ, 22 symbols | M3 |
| **𝕋₁** | named type expressions over 𝕋₀ — e.g. Coherence = `A × St × It \| R + O` | M2 |
| **𝕋₂** | compound concepts built from named concepts (combos) | M1 |
| **𝕄₀** | terms: instances inhabiting a type of 𝕋₁ ∪ 𝕋₂ | M0 |

**A poclet illustrates a conceptual type**: it shows, *inside the kit*, that a maquette
can be built with its pieces. It proves nothing about the real system the maquette
imitates.

TSCG separates the **Φ/Ψ coupling** (projection and grounding between Territory and
Map, §2.5 — directed passages, not morphisms in the category-theoretic sense) from
**producing functions**, which name an emergence and are **not** morphisms either:
emergence is non-compositional, whereas a morphism must preserve composition. They are
**Fm2** : `GenericConcept²⁺ → GenericConceptCombo` (e.g. `Fm2(Cascade, Amplification) =
CascadeAmplification`) and **Fm1m2** : `Domain⁺, GenericConcept⁺ → DomainConceptCombo` (e.g.
`Fm1m2(Physics, Coherence) = LaserCoherence`).

### D.4 Encoding

**Encoding.** Every layer must be readable by a plain RDF parser, with no implicit
term. TSCG reuses standard vocabularies (RDF, RDFS, OWL 2 — Hitzler et al., 2012; XSD; SKOS — Miles & Bechhofer, 2009; SHACL — Knublauch & Kontokostas, 2017; DCMI
Terms, ADMS, schema.org) under one policy declared in the apex: each external term is
**declared once**, in `M3_GrammarFoundation`, with its OWL type and source; external
vocabularies are **never** `owl:imports`-ed, so that their axioms cannot push the
corpus out of OWL 2 DL and make reasoner results unreliable. The SemWeb Vocabularies
mini Atlas supports this "reuse before inventing" rule (§6.5, Figure 9).

### D.5 The marks table of `**`

The 24 readings of the law of external composition (§2.4b), copied from the marks table
of `M3_GrammarFoundation.jsonld` (`ExternalCompositionLaw`), which is the authority. The
18 other pairs of {A, D, St, F, T, L} × Ω are invalid (ill-formed); a pair marked invalid
is reopened only if at least three M2 texts need it. Formation rules: `**` applies to these
six types only, marks do not stack, a marked token is one factor distinct from the bare
type, and a mark whose reading equals the bare reading is written bare (`A**_<` is written
`A`).

| Marked token | Reading |
|---|---|
| `A**_<` | written bare, A (canonical form) |
| `A**_>` | repulsive (unstable) |
| `A**_<>` | saddle — attractive along one direction and repulsive along another, at once |
| `A**_><` | neutral — no restoring force, every position is an equilibrium (neutral equilibrium; an indifference curve) |
| `D**_<` | forward / up |
| `D**_>` | backward / down |
| `D**_<>` | stalemate — forward and backward at once, the drives cancel and nothing moves (tug of war, deadlock) |
| `D**_(.)` | oscillation, rotation — cyclic motion without progression, bounded around a centre (pendulum, spinning top) |
| `St**_<` | internal view (components, white box) |
| `St**_>` | external / global view (black box) |
| `St**_(.)` | intrinsic vibration — the natural modes of the structure, set by its arrangement, present even when not excited (a bell, a crystal lattice, the vibration modes of a molecule, the natural frequency of a bridge); distinct from D**_(.), a motion that actually oscillates |
| `F**_<` | outgoing |
| `F**_>` | incoming |
| `F**_<>` | latent — drive and restraint both present, nothing passes (jack-in-the-box, charged capacitor left unconnected, gag, HIV latent in lymphocytes, seed, spore) |
| `F**_{}` | zero flow (a path exists, nothing passes: jam, clot, choking) |
| `F**_*` | leak / diffusion (not confined) |
| `T**_<` | the motion intensifies (\|v\| grows, whatever its orientation) |
| `T**_>` | the motion slows down |
| `T**_<>` | constant rate — intensifying and slowing compensate (steady regime) |
| `T**_><` | time frozen — a duration in which nothing changes (rate zero: seed, spore, cryogenic freeze) |
| `T**_(.)` | pulsed — the motion intensifies and slows in turn (stop-and-go, bursts) |
| `L**_<` | inside |
| `L**_>` | outside |
| `L**_<>` | on the boundary (inside and outside at once) |
