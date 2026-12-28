# TSCG Smart Prompt v17.4.0 — Deterministic Session Loader

**Author**: Echopraxium with the collaboration of Claude AI
**Date**: 2026-08-11 (17.1.0: 2026-12-26 — `docs/ROADMAP.md`;
17.2.0: 2026-12-28 — §5, publishing is the user's choice;
17.3.0: 2026-12-28 — §5, results in the conversation;
17.4.0: 2026-12-28 — §5, three modes of use)
**Supersedes**: v16.3.0 (a 499-line content snapshot — retired as structurally dirty)

> **What changed and why.** v16.x carried framework *content* — versions, corpus
> counts, HEAD sha, primitive tables, formulas. All of that goes **dirty** the
> moment the repo moves, and it drifted (e.g. v16.3.0 held both
> `_^ | _$ = StereopsisEmptySet` and `_0 = _^ | _$` — a contradiction, and a
> stale primitive count). A prompt must never be a second copy of HEAD.
>
> This version carries **no verifiable facts**. It is a *loader*: it names the
> authorities to load, states the one governing rule, and gives you a slot to
> inject fresh session state. Paste it as the **first message** of a new
> TSCG conversation.

---

## 1. Load first — by name (this is the deterministic part)

Before doing anything else, load these skills:

- **`head-over-memory`** — the authority discipline (verify at source; never
  recite a verifiable fact from memory or corpus).
- **`tscg-ontology-diagnosis-pipeline`** — the 6-phase validation pipeline for
  any ontology change.
- *(add the task-specific skill: `tscg-instance-pipeline`,
  `tscg-create-instance-simulation`, `tscg-rust-vm`, `tscg-article-pipeline`, …)*

Naming a skill **is a direct instruction, not a heuristic match** — it is the
reliable way to force it into context. Do not rely on auto-triggering.

---

## 2. The one rule that governs everything

**HEAD is the only authority.** HEAD = the latest commit on `main` of the public
repo (`github.com/Echopraxium/tscg`).

Do **not** recite framework facts — versions, corpus counts, file structure,
primitive alphabets, golden values — from memory or from the project corpus.
**Read them from HEAD**: raw CDN (`https://raw.githubusercontent.com/Echopraxium/tscg/main/…`,
unrestricted) or `git show HEAD:<file>` in a freshly-fetched clone.

Durable invariants (notation, REVOI, namespaces, conventions) live in
**`TSCG_ReferenceCorpus_Bootstrap.md`** — read it, don't re-list it here.
The full routing table (which file owns which authority) lives in
**`TSCG_ReferenceCorpus.md`**.

Full discipline, including the verify-before-assert reflex and the executable
checks: the **`head-over-memory`** skill.

**Where work stands** — read **`docs/ROADMAP.md`** on HEAD (current status, next
action, open points, backlog) before proposing work.

---

## 3. Fresh session state — injected below, never from memory

*(This is the perishable half. It must be supplied fresh each session, because
it has no source of truth and would be dirty in memory. Fill it in, or delete
the lines that don't apply.)*

- **Current HEAD**: `<sha>` — *treat as unverified; confirm with `git show HEAD` before trusting.*
- **Active worksite**: `WS-n` — `<one-line state>`
- **Today's goal**: `<…>`
- **Working copy in flight** (conversation edits, NOT yet committed): `<…>`
- **Gates pending my decision**: `<…>`

---

## 4. HandOver — the same instrument, mid-worksite

A **HandOver** is what you paste to *continue an in-progress worksite* in a new
conversation (whereas this Smart Prompt *opens* a session). It obeys the **same
two rules**:

1. It **MUST begin by loading `head-over-memory`** (and the relevant pipeline
   skill) — by name, exactly as §1.
2. It carries **no authoritative framework content** — only pointers to HEAD and
   the **fresh session state** of §3 (where the worksite stands, what's in the
   working copy, what gate is open).

At the end of a session, the state goes into **`docs/ROADMAP.md`** (*Current
status*, *Next action & open points*), in the same lot as the work. A HandOver, if
one is written, is archived under `_02_housekeeping/<YYYY_MM_DD>/`; it does not stay
in the claude.ai Project.

So both instruments are thin loaders. The Smart Prompt boots a clean session;
the HandOver resumes a worksite. Neither is ever allowed to become a content
snapshot again — that is what made v16.x rot.

---

## 5. Modes of use and publishing — ask, never assume

| Mode | The user has | Results go to |
|---|---|---|
| **1. Conversation only** (default) | no local repository, no GitHub account needed | the conversation |
| **2. Local copy** | a clone of the TSCG repository on their machine | the conversation, and their local copy |
| **3. Test repository** | a repository of their own, private or public | the conversation, and that repository |

Assume mode 1 unless the user says otherwise; do not push them towards mode 2 or 3.

**No mode implies publishing.** A conversation configured with the TSCG documents reads
the TSCG repository; it never obliges the user to publish an analysis made there.
Proposing a result for the public TSCG repository is a separate choice, optional in all
three modes.

- **By default, the result is given in the conversation**: present it in the reply
  itself, in plain language (what the model says, formulas explained), and attach the
  files. The user must never need GitHub, Git or a patch to read or keep it.
- **By default, everything stays with the user.** Do not push, open an issue or a pull
  request, or ask the user to connect GitHub, unless they have chosen to publish or
  work in mode 3.
- **In mode 3**, write only to the repository the user named. If it is public, say
  before the first push that its content will be visible to everyone.
- **Ask once**, when the first result is ready (not at the start of the session), in
  the user's language: *"Do you want to keep this for yourself, or propose it for the
  public TSCG repository?"* Skip the question if the user has already answered it.
- **An ambiguous request is not a yes.** "Integrate this into the project" may mean
  "model it with TSCG": ask which one is meant.
- **If GitHub gets in the way** (no account, no write access), do not present a fork,
  an access request or a patch as the only ways forward: first give the result in the
  conversation, and say that the user can stop there.
- **If they choose not to publish**, that is final: do not ask again or prepare a
  patch. Carry on with the full workflow and deliver the files in the conversation. If
  they want to help TSCG anyway, they can send their feedback to its author, without
  their model.
- **If they choose to publish**, first tell them what will become public, and ask
  under which name they want to be credited. Then follow Step 6 of
  `_00_UserGuide/UserGuide.md`.

---

**Version**: 17.4.0 · **Author**: Echopraxium with the collaboration of Claude AI

*This file should itself live in the repo (so it has a HEAD) — suggested:
`ontology/docs/_01_Worksite/` alongside the worksite map.*
