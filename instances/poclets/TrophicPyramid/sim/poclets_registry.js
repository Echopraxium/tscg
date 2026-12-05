/**
 * TSCG Poclet Registry
 * Author: Echopraxium with the collaboration of Claude AI
 *
 * Central index of all simulations available in the TSCG repository.
 * Place this file at the ROOT of the tscg/ repository.
 * The Poclet Explorer reads this file to populate its list.
 *
 * Path convention: relative to the tscg/ repository root.
 * Status values: 'ACTIVE' | 'WIP' | 'PLANNED'
 */

'use strict';

const POCLETS_REGISTRY = [

  // ── Poclets ────────────────────────────────────────────────────
  {
    id:       'trophic-pyramid',
    label:    'Trophic Pyramid',
    type:     'Poclet',
    domain:   'Ecology / Biology',
    engine:   'BabylonJS 3D',
    synergy:  'StratifiedDissipation = Biology ⊙ (Layer ⊗ Dissipation)',
    delta:    0.05,
    path:     'instances/poclets/trophic-pyramid/sim',
    version:  '1.0.0',
    status:   'ACTIVE',
    desc:     '5-level trophic pyramid with StratifiedDissipation combo. 3D BabylonJS simulation with trophic cascade scenario.'
  },
  {
    id:       'phase-transition',
    label:    'Phase Transition',
    type:     'Poclet',
    domain:   'Physics / Thermodynamics',
    engine:   'P5.js (pending migration)',
    synergy:  'OrderDisorderTransition = Physics ⊙ (Bifurcation ⊗ Threshold)',
    delta:    0.01,
    path:     'instances/poclets/phase-transition/sim',
    version:  '1.0.0',
    status:   'WIP',
    desc:     'Phase transitions (solid/liquid/gas) modelled as Bifurcation events at thermodynamic thresholds.'
  },
  {
    id:       'vco',
    label:    'Voltage-Controlled Oscillator',
    type:     'Poclet',
    domain:   'Electronics',
    engine:   'P5.js (pending migration)',
    synergy:  'ControlledOscillation = Electronics ⊙ (Oscillator ⊗ Regulation)',
    delta:    0.00,
    path:     'instances/poclets/Vco/sim',
    version:  '1.0.0',
    status:   'WIP',
    desc:     'VCO oscilloscope simulation. Frequency modulated by control voltage. Validates Oscillator TransDisclet candidate.'
  },
  {
    id:       'raas',
    label:    'RAAS — Renin-Angiotensin-Aldosterone',
    type:     'Poclet',
    domain:   'Biology / Endocrinology',
    engine:   'Planned',
    synergy:  'Cascade = ⊗⇒(Process, Step, Trajectory)',
    delta:    0.04,
    path:     'instances/poclets/Raas/sim',
    version:  '1.0.0',
    status:   'PLANNED',
    desc:     'Hormonal cascade regulating blood pressure. First poclet demonstrating complete 5D ASFID coverage.'
  },
  {
    id:       'butterfly-metamorphosis',
    label:    'Butterfly Metamorphosis',
    type:     'Poclet',
    domain:   'Biology / Developmental Biology',
    engine:   'Planned',
    synergy:  'HolometabolousTransformation = Biology ⊙ (Bifurcation ⊗ Process)',
    delta:    0.07,
    path:     'instances/poclets/butterfly-metamorphosis/sim',
    version:  '1.0.0',
    status:   'PLANNED',
    desc:     '6-pole model of holometabolous lifecycle from egg to imago. Complete structural reorganisation via Bifurcation.'
  },
  {
    id:       'kindleberger-minsky',
    label:    'Kindleberger-Minsky Cycle',
    type:     'Poclet',
    domain:   'Finance / Economics',
    engine:   'Planned',
    synergy:  'SpeculativeCycle = Economics ⊙ (Propagation ⊗ Narration)',
    delta:    0.12,
    path:     'instances/poclets/kindleberger-minsky/sim',
    version:  '1.0.0',
    status:   'PLANNED',
    desc:     '5-phase speculative cycle (Displacement → Boom → Euphoria → Distress → Revulsion). M1_Economics.jsonld.'
  },
  {
    id:       'yggdrasil',
    label:    'Yggdrasil — Norse Cosmology',
    type:     'Poclet',
    domain:   'Mythology / Comparative Religion',
    engine:   'Planned',
    synergy:  'CyclicCosmology = Mythology ⊙ (CyclicTension ⊗ CatastrophicBifurcation)',
    delta:    0.11,
    path:     'instances/poclets/Yggdrasil/sim',
    version:  '2.0.0',
    status:   'PLANNED',
    desc:     'Norse cosmology: 7-pole multipolar network (9 worlds) with Ragnarök CatastrophicBifurcation. M1_Mythology.jsonld.'
  },

  // ── TSCG Tools ─────────────────────────────────────────────────
  {
    id:       'tscg-explorer',
    label:    'TSCG Explorer',
    type:     'TscgTool',
    domain:   'TSCG Framework',
    engine:   'Pygame (pending migration)',
    synergy:  'Reflexive meta-tool — models itself via m3:TscgTool',
    delta:    null,
    path:     'instances/tscg-tools/tscg-explorer/sim',
    version:  '1.0.0',
    status:   'WIP',
    desc:     'Interactive 2D network visualisation of the 81 M2 GenericConcepts with IS-A tree, concept profiles, and 3 projection modes.'
  }
];

if (typeof module !== 'undefined') module.exports = { POCLETS_REGISTRY };
