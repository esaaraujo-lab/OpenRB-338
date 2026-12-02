# SENDNOW — the persistent-prompt flow

When the owner sends `sendnow` (with or without extra text), this is the whole procedure. The
memory system makes it cheap: read only what the list says, never everything.

1. **Read** `MEMORY.md` (master) and `memory/state.md` (last entries). Nothing else by
   default.
2. **Pick** the top open item from `ROADMAP.md` (or the owner's extra text, which wins). If
   the task's topic has a sub-file (`memory/t8-sampler.md`, `memory/t9-rack.md`,
   `memory/deploy.md`), read that one file.
3. **Work** one change at a time, per `memory/qc.md`: gates → commit → push → next. Golden
   rule: the sandbox tree at `src/OpenRB-338` and GitHub stay in sync after every change.
4. **Update memory before finishing**: append to `memory/state.md` (what was delivered, the
   commit, the next agent's takeaway), touch the topic sub-file, and, if the task list moved,
   edit `ROADMAP.md`. If the owner asked something new, capture the request verbatim into
   `SENDNOW.md`'s needs list below (it is the full prompt, persisted).
5. **Report** briefly: what was delivered, the commits, the CI status, what is next.

## The owner's needs list (captured 2026-12-02, the full prompt)

1. Golden rule: the project saved in the sandbox (`src/OpenRB-338`) together with the local
   files; every successful change saved and updated so a context loss or sandbox reset needs
   no restart; always commit to GitHub to compare the sandbox's tree with the session's and
   avoid rework. ("Regra número 1 inegociável…")
2. The 3-M4T1C (the ACID RECALL sampler) as an instrument below the TR-909, in the 909's
   look, with the wave screen to cut/edit and slices 8/16/32/64, working LOAD — on the web
   like on the desktop. (delivered in stages 2026-12-01/02; the LOAD was the gap, now filled)
3. The sampler row the ReBirth screen's width, not centered. (delivered 4702f43)
4. A development QC skill that costs few tokens (memory/qc.md + scripts/qc.sh + the skill).
5. Memory divided as master + linked sub-files, read intelligently (MEMORY.md + memory/*),
   saved locally in the persistent folders and in the repo (GitHub), expansive: each change
   enters the memory, already-done work enters the memory.
6. A `sendnow` prompt: save the complete prompt of what we need; the prompt reads the ROADMAP
   of what was done and what is missing (this file).
7. A dashboard to follow the project and request corrections when needed; its web version
   must be functional like the desktop's. (docs/dashboard.html in the repo)
8. Professional DAW features; Reason 1.0 (Propellerhead) as inspiration; the sampler (and
   every new instrument) must have a note editor; a modular rack where the owner places any
   number of instruments (e.g. 3× 303, 2× 808, 1× 909, 1× sampler), fully integrated.
   (planned: memory/t9-rack.md, ROADMAP T9)

Older needs (T1–T8) live in `ROADMAP.md` section 3 with their quotes.
