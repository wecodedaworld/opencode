# Personal OpenCode Fork: Discovery Notes

**Status:** Discovery is paused. Resume the interview from the open decisions below; do not begin product implementation until the first milestone and security policy are clear.

## Goal

Build a personal, model-agnostic OpenCode fork that helps a non-coder work more efficiently. The harness should carry out routine work with minimal interruptions, keep context and generated output small, avoid unnecessary tool calls and code, verify work, and resume reliably after a context reset or in another cloud session.

The backend and work reliability matter more than a visual redesign. User-facing replies should be short, plain, and limited to what the user asked. Do not generate a long technical explanation and hide it; generate less output in the first place. The work and checks still need to be thorough.

## Agreed direction

- Keep this project as a personal OpenCode fork, rather than building a separate coding harness from scratch.
- Support two real modes with different tools and permissions:
  - **Knowledge / Professional:** research, writing, marketing analysis, and approved business connections such as Meta or GoHighLevel. Retain relevant API, MCP, and command-line tools, while excluding the software-development workflow by default.
  - **Build / Code:** software-development tools, project-file access, terminal commands, and relevant checks inside a sandbox.
- Open in Knowledge / Professional mode by default, because most of the user's work is marketing and research.
- Make the reliable backend the first priority: staged tasks, verification, compact durable progress, and resume without repeating completed work. Add broader integrations and UI changes later.
- The coding workflow should be:
  1. Interview the user to clarify the goal.
  2. Have a capable model decide on an approach and write a phased implementation plan.
  3. Show one plain-English plan for user approval before implementation starts.
  4. Send small, clear, independent tasks to lower-cost agents in parallel where dependencies allow. Avoid overlapping work that would create conflicts or tangled code.
  5. Have a stronger model review the integrated result and route targeted fixes.
  6. If a check fails, retry with the same model at the next higher effort level, once per level. Escalate to a stronger model only when the current model reaches its highest effort.
- Let routine work proceed automatically within the permissions already granted. Do not ask for approval on every tool call. Enforce safety limits in the backend rather than relying on the model to identify malicious actions.
- Provide adjustable permission choices such as **Always allow**, **Allow**, and **Ask**, scoped to connected apps/actions. Routine actions should default to **Always allow**. The exact meaning/duration of **Allow** still needs definition.
- Always require approval before spending money, deleting data, changing credentials, publishing, or sending messages to leads or clients. For a campaign, show the recipients and message and ask once for approval for the batch.
- In Build mode, approved connections and trusted software download sites can be used automatically. Unknown network destinations need approval.
- Keep task progress in a small repo file so another cloud session can resume. Store the goal, stage status, checks already run, and next action; do not store credentials or private client data.
- The user wants cloud sessions. Leave provider and hosting details (local Docker, Oracle Cloud, or another provider) to a later planning mode.
- Let the user run their own skills with slash commands. Make manual runs reliable before adding scheduled runs. A scheduled skill pauses at an approval gate and asks the user before continuing.
- Add skills through a GUI flow: paste a GitHub link, review what the skill contains, then choose to enable it. Install per repo by default. Personal use does not require a curated catalog.
- Keep image and video production in a separate Open Design fork. Leave OpenCode's existing image/video generation features untouched. OpenCode stays focused on knowledge work and software development.

## Later ideas, not first-stage requirements

- A more modern interface inspired by Codex and Claude.
- A browser inside the app.
- A usable file panel with code and rendered views for HTML and Markdown.
- A movable terminal and a side agent with fresh context.
- A GUI for additional app connections and model accounts, after the skill flow.
- Potentially connect OpenCode and Open Design later so work can pass between them.
- Scheduled skill runs, after manual slash-command execution is reliable.

## Open decisions for the next interview

1. **Credential storage:** Decide how connected-app credentials are stored and kept from being exposed to model prompts. An encrypted vault with the model using tools without seeing raw keys is the current recommendation.
2. **Checkpoint sync:** Progress belongs in the repo. Decide whether the harness should automatically commit and sync work at stage boundaries, and how to keep unfinished work separate from the main branch.
3. **First milestone and success check:** The current recommendation is one small coding task in one repo, split into stages, verified, checkpointed, and resumed in a fresh cloud session without repeating completed checks.
4. **Permission behavior:** Define how long **Allow** lasts, versus **Always allow**. The high-impact approval gates are already agreed.
5. **Cloud setup:** The user asked to defer choosing a host/provider to a planning mode.

## Current repo state

- Matt Pocock's skills are installed under `.opencode/skills/`: `grill-me`, `grilling`, `improve-codebase-architecture`, `codebase-design`, and `domain-modeling`.
- The skill folders match source commit `688f28b1` from `mattpocock/skills`; the source MIT license notice is included beside them.
- No product-code changes for the personal fork have been started.

## Resume instruction

Continue the Grill Me interview from **Credential storage**. Keep questions short and in plain English. Do not start product implementation until the user has reviewed the first milestone and the remaining high-impact decisions are clear.
