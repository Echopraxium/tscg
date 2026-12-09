## Appendix D — Formal Details

This appendix collects the formal details of §2 that the main text only summarises.

### D.1 Limit configurations of Gs

Two limit configurations keep an optical name: the neutral element
(`EmptyTerritory | EmptyMap`) is **Divergent Strabismus** — Territory and Map share
nothing; its opposite, the `StereopsisUniversalSet`, is **Convergent Strabismus** — a
degenerate limit where everything is said and nothing means. They are two extremes of
the algebra, not the ends of a scale.

### D.2 Hybrid notation

In hybrid formulas the operators separate the grammars, and Territory types that could
collide with Gs names carry their index: `A × St × It × D | K`.

### D.3 Type system and producing functions

| Level | Content | Layer |
|---|---|---|
| **𝕋₀** | the 16 primitive types (Base16) | M3 |
| **𝕋₁** | named type expressions over 𝕋₀ — e.g. Coherence = `A × St × It \| R + O` | M2 |
| **𝕋₂** | compound concepts built from named concepts (combos) | M1 |
| **𝕄₀** | terms: instances inhabiting a type of 𝕋₁ ∪ 𝕋₂ | M0 |

Under the Curry–Howard reading, **a poclet is a proof term**: it shows, *inside the
system*, that a maquette can be built that inhabits a conceptual type. Like a theorem
of §2.2, it proves nothing about the real system the maquette imitates.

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
