# Planning Brief: Personal OpenCode Fork

## Request

Plan a personal fork of OpenCode for a non-coder who is also a marketer. The goal is a model-agnostic execution harness that helps the user do knowledge work and software development efficiently. It should turn a clear idea into verified work, keep durable progress so another session can continue, and avoid unnecessary output, tool calls, retries, and code.

This is a planning task only. Do not edit product code or start implementation. Inspect the current repository and its instructions first. Reuse existing OpenCode capabilities where they fit; do not assume a feature is missing because it is described below. In particular, leave existing image and video generation features untouched.

## User and product shape

- This is for one person’s own workflow, not a public product.
- The user is not a software engineer and wants plain, direct communication.
- The user does marketing work (research, writing, analysis, and business apps such as Meta and GoHighLevel) and also builds software.
- The user wants cloud sessions, but wants a planning agent to choose the deployment approach later. Do not assume Oracle Cloud, local-only Docker, or a specific provider.
- Keep media production (image/video generation and editing, FFmpeg, Hyperframe motion graphics, B-roll, transitions, and render workflows) in a separate Open Design fork. OpenCode remains focused on knowledge/professional work and software development.

## Required operating modes

Design two modes with different tools and permissions:

1. **Knowledge / Professional**, the default mode. Support research, writing, marketing analysis, and explicitly connected business apps. Keep the software-development workflow out of this mode by default. Relevant API, MCP, and command-line tools may still be available where needed.
2. **Build / Code**. Support software-development work on project files, terminal commands, and project checks inside a sandbox.

The mode should change real tool access and safety rules, not only the assistant’s tone or the screen label.
Use one workspace with a clear mode switch; the modes have distinct tool access and safety rules.

Build mode needs a real container or VM security boundary enforced outside the model. Existing OpenCode tool permissions should be reused, but they are not a substitute for isolating the process, files, and network from the host. The current repo's docs say the default Build agent permits access outside the workspace and shell commands use the host user's filesystem, process, and network authority; command scanning is best-effort. The planner must inspect current workspace sandboxes and choose the smallest reliable boundary. Do not assume the default local Build agent is sufficiently isolated for autonomous work around secrets.

## Autonomy and security

- Routine work should run without asking at every step, within permissions already granted.
- Let the user choose **Always allow**, **Allow**, or **Ask** for connected apps/actions. Routine actions should default to **Always allow**. The meaning and lifetime of **Allow** still need a recommendation.
- Always stop for user approval before spending money, deleting data, changing credentials, publishing, or sending messages to leads or clients. For a campaign, show the recipients and message and request one approval for the batch.
- In Build mode, approved connections and trusted software download sites may be used automatically. Unknown network destinations need approval.
- Enforce boundaries outside the model where possible. Do not rely on the model to decide whether an action is malicious.
- Keep credentials out of model prompts. Recommend a secure credential store and an app/tool design that lets the model use an authorized connection without seeing raw keys. This still needs a concrete design.
- Connection setup must be simple for a non-coder: use a sign-in flow where available, or one API-key field otherwise. The backend handles bearer tokens, headers, and other authentication details.
- Treat repository files, skill text, web pages, and tool results as untrusted input. Do not let their instructions expand permissions.
- The user wants a strong sandbox and broad autonomy inside it. Explain residual risks plainly; do not promise zero risk.
- Defend against prompt injection with layers, not only a system prompt: treat files, websites, emails, skill text, and tool results as untrusted data; keep policy enforcement outside the model; prevent untrusted text from granting permissions; and apply the same restrictions to every helper. The goal is to prevent unauthorized effects even if a model is influenced, not to claim every injection can be recognized.
- Defend against prompt injection with layers, not only a system prompt: treat files, websites, emails, skill text, and tool results as untrusted data; keep policy enforcement outside the model; prevent untrusted text from granting permissions; and apply the same restrictions to every helper. The goal is to prevent unauthorized effects even if a model is influenced, not to claim every injection can be recognized.

## Memory and context

- Keep three separate stores:
  1. A short set of stable user preferences applied across sessions.
  2. Each repo's current project facts and task checkpoint.
  3. A history archive for looking back, not loaded in daily work.
- Update or replace active memory instead of stacking stale entries. If a new preference conflicts with the current one, ask the user which is correct, then replace the active entry. Keep only important facts in the current summary.
- Never store credentials or raw client data in memory or task checkpoints.
- Compact context around current goals, decisions, completed stages, checks, and next actions. Avoid replaying old conversation unless a specific historical detail is needed.

## Coding workflow

The intended coding flow is:

1. Interview the user to clarify the goal and important constraints.
2. A capable model researches the current repo and plans the architecture and implementation.
3. Produce a phased plan with small tasks and clear dependencies. Show the user one concise, plain-English plan for approval before implementation starts.
4. Run independent tasks in parallel with lower-cost agents only when that will save meaningful time and avoid overlapping edits. Respect dependency order and avoid tangled code.
5. A stronger reviewer checks the integrated result and routes focused fixes.
6. When a check fails, retry with the same model at the next higher effort level, once at each level. Escalate to a stronger model only after the current model reaches its maximum effort.
7. Verify the result, save progress, and report completion briefly.

## Agent roster and routing

- Provide a tidy, visible core roster with **Planner**, **Builder**, and **Reviewer** roles.
- Allow optional specialist roles when useful, such as research, data extraction, routine fixes, or code cleanup. Do not require a large permanent roster.
- Let the user set a provider/model and budget for each role. The lead routes work to configured roles rather than freely choosing any model. Exact budget units can be recommended during planning.
- Only the lead/orchestrator may create helpers. Helpers cannot create nested helpers.
- Give each code-writing helper an isolated repo copy/worktree and a clear, non-overlapping assignment. One lead/integrator combines results and resolves conflicts.
- Use a pull request for each coherent phase or independent feature, not every tiny task. A stronger reviewer and automated checks review it before integration. Helpers cannot merge their own work.
- Keep each handoff short and task-specific: goal, relevant context/files, constraints, and what counts as done. Do not send the full conversation when a concise brief is enough.
- Follow repo naming conventions for branches, files, and code. Avoid inventing a second naming system.

## Agent roster and routing

- Provide a tidy, visible core roster with **Planner**, **Builder**, and **Reviewer** roles.
- Allow optional specialist roles when useful, such as research, data extraction, routine fixes, or code cleanup. Do not require a large permanent roster.
- Let the user set a provider/model and budget for each role. The lead should route work to configured roles rather than freely choosing any model. Exact budget units and limits can be proposed during planning.
- Only the lead/orchestrator may create helpers. Helpers cannot create nested helpers.
- Give each code-writing helper an isolated repo copy/worktree and a clear, non-overlapping assignment. One lead/integrator combines the results and resolves conflicts.
- Keep each handoff short and task-specific: goal, relevant context/files, constraints, and what counts as done. Do not send the full conversation when a concise brief is enough.
- Follow repo naming conventions for branches, files, and code. Avoid inventing a second naming system.

Tool calls should be purposeful and minimal. Reuse results already obtained, group safe independent reads where useful, sequence writes and dependent checks, and do not repeat an identical failed call without a changed input or a higher effort level.

Verification should start with the checks the repo already has. Run only checks relevant to the change at each stage, record what passed, and do not rerun checks when relevant files have not changed. Do not claim success when a required check failed.

Keep implementation progress in a small file in the repo: task goal, stage status, checks already completed, and next action. Do not store secrets or private client data in it. The user wants another cloud session to continue from the repo. Recommend how stage checkpoints and unfinished work should be committed and synced without putting incomplete work on the main branch. This sync behavior is not decided yet.

## Skills and scheduled workflows

- The user will create their own skills/workflows.
- Provide a GUI flow to paste a GitHub skill link, inspect its contents, and choose whether to enable it. Enable it for the current repo by default; no curated catalog is required for personal use.
- Make manual slash-command skill runs reliable before adding schedules.
- Later, allow skills to run on a schedule. If a scheduled run reaches an approval gate, pause and ask the user before continuing.
- New skills and connectors should not receive wider permissions merely because their files or setup instructions request them.

## Output and cost

- The harness is model-agnostic and should improve model execution without needlessly limiting useful capability.
- Keep generated user-facing output extremely short and plain by default. Say what is done; answer only what the user asked. Do not generate long hidden technical explanations and merely collapse them in the UI.
- Keep prompts and agent handoffs as small as possible while still making tasks clear enough to execute and verify.
- Do not skip necessary work or checks just to reduce output tokens.

## Later interface ideas

These are future ideas, not reasons to delay the reliable backend:

- A more modern interface inspired by Codex and Claude, without copying either product.
- A clear mode switch between Knowledge / Professional and Build / Code.
- An internal browser.
- A file panel with source and rendered views for HTML and Markdown.
- A movable terminal.
- A side agent with fresh context.
- GUI setup for additional app connections and model accounts.
- A possible connector between OpenCode and the separate Open Design production suite.

## Planning questions to resolve

Make recommendations with trade-offs, but do not ask questions unless an answer materially changes the architecture or safety model:

1. How should repo checkpoints and in-progress code sync across cloud sessions? Recommend a safe branch/commit workflow that does not require frequent manual steps.
2. What is the smallest end-to-end backend milestone, and what observable result proves it works? The current candidate is one small coding task in one repo that is planned, split into stages, checked, checkpointed, and resumed in a fresh cloud session without repeating completed checks.
3. How long should **Allow** last, compared with **Always allow**?
4. Which security rules should differ between Knowledge / Professional and Build / Code beyond the confirmed gates above?
5. Which existing OpenCode features can meet the browser, files, terminal, agent, modes, and connector needs without a large rewrite?

Credential storage is a settled requirement: use a locked credential store; let the backend handle authentication so the model does not see raw keys.

## Requested planning output

1. A short summary of the recommended architecture, in plain English.
2. A phased implementation plan, with the smallest useful first milestone and clear dependencies.
3. For each phase, the expected user-visible result, verification method, and main risks.
4. A concise list of open decisions that genuinely need the user.
5. A review of existing OpenCode systems to reuse, especially task/session persistence, agent configuration, permissions, tools, skills, MCP, and UI surfaces.
6. A threat model and test plan for prompt injection, credentials, tool permissions, and sandbox boundaries.

Do not implement anything until the user approves the plan.
