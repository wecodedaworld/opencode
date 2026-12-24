# Personal OpenCode Fork: Discovery Notes

**Status:** Discovery is paused. Do not start product implementation from this note alone; resume the interview and settle the open decisions first.

## Goal

Build a personal OpenCode fork that helps a non-coder work more efficiently. The agent should carry out routine work with minimal interruptions, keep context lean, avoid unnecessary tool calls and code, verify its work, and reliably resume tasks after a context reset or in another cloud session.

The backend and work reliability matter more than a visual redesign. The interface should later make common work easier without forcing manual JSON configuration.

## Agreed direction

- Keep this project as a personal OpenCode fork, rather than building a separate coding harness from scratch.
- Support two real modes with different tools and permissions:
  - **Knowledge / Professional:** research, writing, marketing analysis, and approved business connections such as Meta or GoHighLevel. Retain relevant API, MCP, and command-line tools, while excluding the software-development workflow by default.
  - **Build / Code:** software-development tools, project-file access, terminal commands, and relevant checks inside a sandbox.
- Open in Knowledge / Professional mode by default, because most of the user's work is marketing and research.
- Make the reliable backend the first priority: staged tasks, verification, compact durable progress, and resume without repeating completed work. Add broader integrations and UI changes later.
- Let routine work proceed automatically within the permissions already granted. The goal is not a confirmation prompt for every tool call. Enforce the safety boundaries in the backend rather than asking the agent to judge what is malicious.
- Require approval before spending money, deleting data, changing credentials, publishing, or sending messages to leads or clients. For a campaign, show the recipients and message and ask once for approval for the batch.
- Keep task progress in a small repo file so another cloud session can resume. Store the task goal, stage status, checks already run, and next action; do not store credentials or private client data.
- Add skills through a GUI flow: paste a GitHub link, review what the skill contains, then choose to enable it. Install per repo by default. Personal use does not require a curated catalog.
- Keep image and video production in a separate Open Design fork. Leave OpenCode's existing image/video generation features untouched. OpenCode stays focused on knowledge work and software development.

## Later ideas, not first-stage requirements

- A more modern interface inspired by Codex and Claude.
- A browser inside the app.
- A usable file panel with code and rendered views for HTML and Markdown.
- A movable terminal and a side agent with fresh context.
- A GUI for additional app connections and model accounts, after the skill flow.
- Potentially connect OpenCode and Open Design later so work can pass between them.

## Open decisions for the next interview

1. How repo checkpoints get to a different cloud session. The user wants them in the repo; decide whether normal Git sync is enough or whether any automatic commit/push behavior is wanted. Avoid storing secrets or client data in checkpoints.
2. The exact sandbox and network policy for each mode. Research and approved business connections need network access, so a single global network block will not work. Decide what is allowed by default and what must be approved.
3. The precise first end-to-end backend milestone and how to measure success. The current recommendation is one small coding task in one repo, split into stages, verified, checkpointed, and resumed in a fresh session without repeating completed checks.
4. The first business workflow to support in Knowledge / Professional mode.
5. The preferred order for the later interface and integrations work.

## Current repo state

- Matt Pocock's skills were copied into `.opencode/skills/`: `grill-me`, `grilling`, `improve-codebase-architecture`, `codebase-design`, and `domain-modeling`.
- Those skill folders were verified to match source commit `688f28b1` from `mattpocock/skills`.
- No product-code changes for the personal fork have been started.
- The skill additions are currently untracked. Keep them unless the user asks otherwise.

## Resume instruction

Continue the Grill Me interview from the open decisions above. First confirm the checkpoint sync approach and mode-specific security policy. Do not begin implementing the product until the user has reviewed the first milestone and the remaining high-impact decisions are clear.
