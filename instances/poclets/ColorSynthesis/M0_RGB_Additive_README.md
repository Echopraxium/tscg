# M0_RGB_Additive — RGB Additive Color Synthesis Poclet

**TSCG Framework · M0 Layer · Color Synthesis Domain**  
**Version:** 1.1.0 | **Created:** 2026-01-17 | **Updated:** 2026-02-25  
**Author:** Echopraxium with the collaboration of Claude AI

---

## Overview

`M0_RGB_Additive` is a TSCG M0-layer poclet (Portable Ontological Compact Let) modeling
**additive color synthesis** using Red, Green, and Blue light primaries.

It is the canonical model for all light-emitting displays (LCD, OLED, CRT, projectors)
and is the primary member of the [Color Synthesis Federated Poclet](./M0_ColorSynthesis_Federated.jsonld).

### Key Characteristics

| Attribute | Value |
|---|---|
| Domain | Optics / Color Science |
| Principle | Additive Synthesis (light emission + superposition) |
| Physical basis | Electromagnetic wave superposition (380–740 nm) |
| Components | 3 (R, G, B channels) |
| Poclet type | Composite (Specialized) |
| M2 GenericConcepts | 15 |

---

## TSCG Dual-Space Analysis

### Territory Space — Eagle Eye (ASFID)

| Dimension | In RGB synthesis |
|---|---|
| A (Attractor) | Perceptual attractor (trichromatic vision) |
| S (Structure) | 3-channel architecture |
| F (Flow) | Photon flux (light emission) |
| It (Information) | 3 × 8-bit channels |
| D (Dynamics) | Static model |

### Map Space — Sphinx Eye (REVOI)

| Dimension | In RGB synthesis |
|---|---|
| R (Representability) | RGB triplet, hex notation |
| E (Evolvability) | Spawned HSL, sRGB, HDR standards |
| V (Verifiability) | Measured with spectrophotometers |
| O (Observability) | Visible on any screen |
| Im (Interoperability) | Standard across CSS, OpenGL, web, cameras |

---

## Channels (Components)

| Channel | GenericConcept | Tensor Formula | Wavelength | Biological Target |
|---|---|---|---|---|
| Red (R) | `m2:Signal` | `I⊗F` | ~620–750 nm | L-cones |
| Green (G) | `m2:Signal` | `I⊗F` | ~495–570 nm | M-cones |
| Blue (B) | `m2:Signal` | `I⊗F` | ~450–495 nm | S-cones |

Digital range: `[0, 255]` (8-bit) — Analog range: `[0.0, 1.0]`

---

## GenericConcepts Mobilized (15)

| Category | GenericConcepts |
|---|---|
| Structural | Component · Space · Topology · Symmetry · Invariant |
| Informational | Signal · Code · Representation · Language · Signature |
| Regulatory | Constraint · Threshold |
| Dynamic | Transformation · Fusion |
| Relational | Synergy |

**Core pattern:** `Signal × Fusion → emergent Synergy`

Fusion formula: `R_wave ⊕ G_wave ⊕ B_wave → Perceived Color`

---

## Key Color Mixtures

| Result | RGB | Mechanism |
|---|---|---|
| White | (255, 255, 255) | All cones equally stimulated |
| Yellow | (255, 255, 0) | L+M cones — no yellow wavelength in stimulus! |
| Cyan | (0, 255, 255) | M+S cones |
| Magenta | (255, 0, 255) | L+S cones — non-spectral color |
| Black | (0, 0, 0) | Absence of light |

---

## TSCG Reading

- All 5 ASFID dimensions present  
- Minimality: 3 channels, irreducible for trichromatic vision  
- Emergence: perceived color emerges from signal fusion  
- Signal GenericConcept central to the model  
- Fusion GenericConcept accounts for wave superposition

---

## Applications

- Computer monitors and displays (LCD, OLED, CRT)
- Digital cameras and scanners
- Image processing and computer graphics
- Web design (CSS colors: `rgb()`, `#RRGGBB`)
- Video production and editing
- LED lighting and signage

---

## Related Files

| File | Relationship |
|---|---|
| [M0_ColorSynthesis_Federated.jsonld](./M0_ColorSynthesis_Federated.jsonld) | Parent federation |
| [M0_HSL_Additive.jsonld](./M0_HSL_Additive.jsonld) | Perceptual alternative representation |
| [M0_CMY_Subtractive.jsonld](./M0_CMY_Subtractive.jsonld) | Complementary subtractive model |
| [M0_CMYK_Subtractive.jsonld](./M0_CMYK_Subtractive.jsonld) | Printing equivalent |

---

## Changelog

| Version | Date | Change |
|---|---|---|
| 1.1.0 | 2026-02-25 | Corrected `dcterms:creator`; renamed `oriveAnalysis` → `revoiAnalysis`; added `m2:changelog` |
| 1.0.1 | 2026-01-20 | Minor corrections in `GenericConceptsMobilized`; added `owl:versionInfo` |
| 1.0.0 | 2026-01-17 | Initial creation |

---

## References

- Poynton, C. (2003). *Digital Video and HD: Algorithms and Interfaces*
- Fairchild, M. D. (2013). *Color Appearance Models* (3rd ed.)
- ITU-R BT.709 (HDTV color primaries)
- sRGB IEC 61966-2-1:1999
