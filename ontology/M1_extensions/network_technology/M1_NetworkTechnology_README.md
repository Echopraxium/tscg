# M1_NetworkTechnology.jsonld — README

**Author**: Echopraxium with the collaboration of Claude AI
**Version**: 1.0.0
**Date**: 2026-12-12
**Layer**: M1 — Domain Extension
**Status**: Active

---

## Role

**M1_NetworkTechnology** is the M1-level extension for the **Network Technology** domain: the
design and organisation of technical networks (computer, telecom, data-centre, power and
transport infrastructures). It was created on 2026-12-12 (Michel), during the M2 review, to
receive the `layout` ValueSpace that m2:Network carried and that had first moved to m1:Topology
(Core): the knowledge proper to network shapes and connectivity statistics belongs to a domain,
not to the transdisciplinary core.

---

## Namespace

```
m1:extension:network_technology:  →  M1_extensions/network_technology/M1_NetworkTechnology.jsonld
```

Combo formulas follow the Fm2 notation (`ontology/toolchain/grammars/Fm2_notation.ebnf`, SC-1):
a function signature with named arguments — the domain first, then M2 / M1 concepts — and no
primitive or monoidal operator inside.

---

## Content (read it at HEAD)

| Node | Kind | Notes |
|---|---|---|
| `NetworkTechnology` | domain class, ⊑ `m1:Domain` (SC-5) | |
| `NetworkArchitecture` | `Fm1m2(NetworkTechnology, Network, ValueSpace)`, ⊑ `m2:DomainConceptCombo`, `m2:Network` | a Network taken in the space of its possible configurations; carries the `layout` ValueSpace (8 possible values) |
| `robustness`, `clustering`, `diameter` | `owl:DatatypeProperty`; range `xsd:string` (robustness), `rdfs:Literal` (clustering, diameter: qualitative or numeric) | qualitative metrics of each layout value; comments approved by Michel |

---

## Imports

- `M1_CoreConcepts.jsonld` — M1 umbrella (`m1:` prefix, `m1:Domain`)
- `M2_GenericConcepts.jsonld` — GenericConcepts (`m2:` prefix: Network, ValueSpace, DomainConceptCombo)

---

## Known debt (logged, not fixed at creation)

- The other keys of the `layout` possible values (`formation`, `formula`, `degree`,
  `degree_distribution`, `modularity` and singletons) are bare keys, and `m2:network_metrics` is a
  phantom predicate: they moved here with the ValueSpace (WS-1, VOC-valuespace).
- `layout` mixes shapes (star, ring, lattice…) and connectivity statistics (scale-free,
  small-world, random).
