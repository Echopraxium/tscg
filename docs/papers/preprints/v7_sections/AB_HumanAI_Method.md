## Appendix B — The Human–AI Working Method

This appendix describes *how* the work is organised; §7.3 discusses what it taught.
Everything below is versioned in the repository and can be inspected there.

**Roles.** The author is the pilot: he chooses the direction, judges every proposal and
decides what is kept. The AI assistant is the co-pilot: it researches, drafts ontology
files, scripts and documents, and prepares each change as a set of git patches. The
author applies the patches on his own machine, runs the acceptance gate, and pushes only
on a pass; the assistant never pushes. Commits carry the author's identity, and
repository hooks refuse a commit that breaks the authorship rules.

**Starting a conversation.** A Claude Project holds a short standing instruction: fetch
the session loader (`docs/reboot-kit/TSCG_SmartPrompt.md`) from HEAD and follow it.
The loader names the skills to load and the documents to read. Only four documents are
resident in the project — the repository file tree, two reference corpora (the hard
invariants, and a router saying which file is authoritative on what) and the UserGuide,
which describes the workflow. Everything else — the live ontologies, tools, grammars and
exercises — is read from HEAD when it is needed (`TSCG_ReferenceCorpus_Bootstrap.md`).
Earlier set-ups copied large parts of the repository into the project; the copies drifted
and crowded the context. The small resident core with on-demand reading is the
head-over-memory rule applied to the organisation of the work, and it also delays context
saturation (§7.3).

**Authority.** One rule governs every factual statement: **HEAD is the only authority**.
It answers a recurring failure — a version, a count or a file structure recited from an
earlier session with the confidence of a verified fact. Such facts are read from the
committed state of the repository, or not stated; memory may only supply what cannot be
checked, and must say so; and a check that can fail is preferred to a sentence that
cannot (skill `head-over-memory`).

**Skills.** Recurring procedures are written down as skills, versioned under
`.claude/skills/`, so that a fresh conversation follows the same steps rather than
improvising them. Among them: the instance pipeline (proposition, analysis, modelling,
simulation), the ontology diagnosis pipeline (a gate-based validation before any
ontology change), the M2 candidate filter (§3.4), the generation of the Mn SHACL
grammars, the creation of instance simulations, and the article pipeline used for this
paper (audit, plan, drafting section by section, global review, assembly).

**Continuity.** A conversation ends with a **HandOver**: a short dated document that
states what was done, what was decided (in the author's words), and what comes next. It
holds pointers, not facts: every number in it is to be re-measured at HEAD by the next
session. HandOvers and dated working records are kept under `_02_housekeeping/`.

**Worksites.** Larger repairs are organised in worksites, each with a `worksite.yaml`
(items, status, priority, dependencies) and a README; their state is shown in the
Compendium (§6.5).

**Asking for criticism.** Because assistants tend to agree with their user (§7.3), the
author asks explicitly, at key points, for a critical and uncompromising analysis — and
records the answers (Appendix F).
