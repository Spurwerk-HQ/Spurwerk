# CLAUDE.md

@AGENTS.md

## Claude Code specifics

The rules above are the project's agent instructions and bind Claude Code like every other agent.
What only Claude Code has:

- **Subagents.** A subagent gets only its prompt: name the worktree path, the `docs/` sections and
  the hard rules (real hardware, third-party code, privacy, external writes) that cover its task.
  A subagent's report is checked against the files before it is relied on.
- **Memory.** Claude Code's memory files and the summaries of earlier sessions are pointers, never
  sources: a fact from them is checked against the repository or its primary source before it is
  used ("Current data only" above).
- **Browser pane.** Public pages of reference tools and protocol specifications may be read for
  research; nothing is downloaded or installed from them without @greluc's yes.
- **Skills.** None of the repository's own yet; once `.claude/skills/<name>/SKILL.md` exists, a
  stub with the same `name` and `description` goes into `.agents/skills/<name>/SKILL.md`.
