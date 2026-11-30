// Help topics for the Pack module's controls, export profiles and AI presets.
export const helpPackEn = {
  "help.pack.resolution.short": "Where the settings for this project came from.",
  "help.pack.resolution.body":
    "homedeck builds the settings for a project in layers. A .homedeck.toml file inside the project wins; then the preset you picked; then the profile; then your saved defaults.\n\nThis list shows which of those layers were used, so a surprising setting is never a mystery.",

  "help.pack.safeMode.short": "How much is left out of the bundle for safety.",
  "help.pack.safeMode.body":
    "The safety mode decides what is excluded before anything is copied. It is the main protection against leaking secrets.\n\n- Safe: leaves out everything that looks sensitive. Use it for anything that leaves this computer.\n- Balanced: the default. Leaves out files known to hold secrets, keeps ordinary configuration.\n- Full: leaves out nothing on safety grounds. Only for a bundle that never leaves this computer.\n\nThe secret scan below shows what is still inside whatever mode you choose.",

  "help.pack.scan.short": "Look through the project for anything that resembles a password or key.",
  "help.pack.scan.body":
    "The scan reads the files of the project on this computer and reports sensitive files, possible secrets and risky code. Nothing is sent anywhere.\n\nA finding is a suggestion, not a verdict: check it before you decide. Critical findings are the ones to look at first. The scan does not change the safety mode; it only shows what the mode would let through.",

  "help.pack.profile.short": "The starting set of rules for what goes into a bundle.",
  "help.pack.profile.body":
    "A profile chooses which reports and files the bundle contains, from a small overview to everything. Pick the one that matches who will read the bundle.\n\nA preset sets a profile and a safety mode in one click; you can still change both afterwards.",

  "help.pack.preset.short": "One click that sets a profile and a safety mode for a purpose.",
  "help.pack.preset.body":
    "A preset is a ready-made combination of profile, safety mode and a few options, tuned for a particular job such as a code review or a security check.\n\nChoosing one changes the settings of this session. You can adjust any of them afterwards. “None” leaves your settings as they are.",

  "help.pack.estimates.short": "Estimated size and token count of what would be written.",
  "help.pack.estimates.body":
    "Size is counted in bytes. Tokens are the units an AI model reads; the number is an estimate, close enough to plan with but not exact for every model.\n\nIf a token budget is set in the settings, files are dropped once the estimate would pass it, and the preview says how many.",

  "help.pack.overrides.short": "Force a single file in or out, whatever the rules say.",
  "help.pack.overrides.body":
    "The tree shows every file and whether it would be included, excluded, or is sensitive.\n\nUse the buttons on a row to force that file in or out. A forced choice beats the profile and the safety mode, so double-check before forcing a sensitive file in. “Clear all” goes back to the rules.",

  "help.pack.explain.short": "Ask why one file is in or out.",
  "help.pack.explain.body":
    "Type a path relative to the project and homedeck tells you the verdict and the reason: which setting decided it and what you would change to get another result.\n\nIt also says when the file does not exist or sits inside a skipped folder.",

  "help.pack.output.short": "Archive with reports, or the whole source in one file.",
  "help.pack.output.body":
    "Archive writes the full bundle: the files, the reports and a manifest, packed into one archive.\n\nSingle file writes the whole project source as one Markdown or text file. It is handy to paste into an AI chat, but it has no reports.",

  "help.pack.archiveFormat.short": "The kind of archive that is written.",
  "help.pack.archiveFormat.body":
    "- ZIP: the default; opens anywhere without extra software, and homedeck can reopen it to show its reports.\n- 7-Zip: smaller and a little slower. homedeck can write it but cannot reopen it.\n- RAR: needs WinRAR or the rar tool on this computer, and homedeck cannot reopen it either.\n\nIf RAR is greyed out, the tool was not found.",

  "help.pack.destination.short": "Where the result is written.",
  "help.pack.destination.body":
    "By default your Desktop. Change it to any folder you like; “Back to the Desktop” undoes that.\n\nhomedeck never writes into the project folder it reads from.",

  "help.single.format.short": "Markdown or plain text.",
  "help.single.format.body":
    "Markdown puts each file in a fenced code block under its path, which chat tools render nicely. Plain text puts each file after a simple header line, with nothing to render.",

  "help.single.paths.short": "Relative or full paths.",
  "help.single.paths.body":
    "Relative paths start at the project root and say nothing about your computer. Absolute paths are complete paths on this machine and include your user name, so use them only for a file that stays here.",

  "help.single.safety.short": "How much is left out and redacted.",
  "help.single.safety.body":
    "- Full: every planned file, as it is. Secrets are written as they are, so keep the file on this computer.\n- Safe: files known to be sensitive are left out and secrets are redacted.\n- Very safe: anything that looks sensitive is left out and secrets are redacted.\n\nRedacted means replaced by a placeholder before it is written.",

  "help.single.scope.short": "All files, or only what changed.",
  "help.single.scope.body":
    "- All: every file the profile and safety mode allow.\n- Uncommitted: only files changed but not yet committed. Needs Git.\n- Since last export: only what changed since this project was last exported.\n\nChanged-only files make a small file that is easy to review.",

  "help.single.split.short": "Cut a long result into numbered parts.",
  "help.single.split.body":
    "Writes parts of at most this many estimated tokens and never cuts a file in half. Choose a size below your model's context window to leave room for your question.\n\nOff writes one file however long it is.",

  "help.single.tree.short": "Put the folder tree at the top of the file.",
  "help.single.tree.body":
    "Adds the list of folders and files before the code, so a reader sees the shape of the project first.",

  "help.single.plan.short": "See which files would be written, before writing.",
  "help.single.plan.body":
    "The plan lists every file with its estimated size and tokens, plus warnings. Untick a file to leave it out. If you change options afterwards, rebuild the plan; the file is always written with the current options.",

  "help.single.clipboard.short": "Copy the text instead of writing a file.",
  "help.single.clipboard.body":
    "Prepares the same text and puts it on the clipboard so you can paste it into an AI chat.\n\nThe clipboard copy is always redacted, whatever the safety mode, because a clipboard can be read by other programs.",

  "help.result.reports.short": "The reports written into this bundle.",
  "help.result.reports.body":
    "Each button opens a report in the program your computer uses for that file type. The reports are in the bundle folder and were produced on this computer.",

  "help.result.dashboard.short": "Every report in one page, with search and filters.",
  "help.result.dashboard.body":
    "An HTML page that gathers all the insight reports. It opens in your default application.",

  "help.result.overview.short": "What this project is and how healthy it looks, in plain words.",
  "help.result.overview.body":
    "A readable summary meant for a person who does not write code: what the project is for, how big it is and where the risks are.",

  "help.result.onboarding.short": "Where a newcomer should start reading.",
  "help.result.onboarding.body":
    "A short guide for a new developer: the main entry points, the important folders and what to read first.",

  "help.result.checklist.short": "What changed and what a reviewer should check.",
  "help.result.checklist.body":
    "A checklist for a code reviewer built from the changes and the findings in this bundle.",

  "help.result.handoff.short": "Give this bundle to an AI agent already installed here.",
  "help.result.handoff.body":
    "Writes a briefing file, AI_HANDOFF.md, into the bundle and shows the command that starts your chosen agent on it.\n\nNothing is sent anywhere and nothing is launched for you: the agent runs on this computer and reads the folder itself. Copy the command and run it in a terminal.",

  "help.result.ask.short": "Ask an AI provider a question about this bundle.",
  "help.result.ask.body":
    "This is the one place where homedeck uses the network, and only when you press Send. It is off until you allow it and add a key in the settings.\n\nBefore sending you can review exactly what would leave: the provider, the model, how many files and roughly how many tokens. homedeck refuses to send a bundle with critical security findings unless you confirm that you checked each one. The answer is saved in the bundle.",

  "help.analytics.risk.short": "A rough risk level read from the bundle.",
  "help.analytics.risk.body":
    "The level summarises the security findings and sensitive files recorded when the bundle was made, with the reasons listed below it. “Unknown” means the bundle did not say, which is not the same as safe.",

  "help.analytics.stack.short": "The technologies homedeck recognised.",
  "help.analytics.stack.body":
    "Detected from file names and project files, for example Rust, Node or Python. It is a guess from what is on disk and can miss a rarely used tool.",

  "help.history.scope.short": "Show this project's runs, or every project's.",
  "help.history.scope.body":
    "Every export is recorded, including the ones that failed or were cancelled. Switch between the open project and all projects. The list refreshes whenever you come back to this slide.",

  "help.history.compare.short": "See what changed between two exports.",
  "help.history.compare.body":
    "Tick two runs of the same project and press Compare. You get the files added, removed and modified between them.\n\nA run can be compared only if it recorded a snapshot, and both runs must belong to the same project.",

  "help.sterile.source.short": "The folder to clean up.",
  "help.sterile.source.body":
    "Choose a folder or drop it into the window. “Use the open project” picks the project from the Project slide. The source is only read, never changed.",

  "help.sterile.destination.short": "Where the cleaned copy is written.",
  "help.sterile.destination.body":
    "A new folder on your Desktop unless you choose another. homedeck never writes into the folder it reads from.",

  "help.sterile.safety.short": "What the copy leaves out for safety.",
  "help.sterile.safety.body":
    "The same three safety modes as for an export: Safe, Balanced and Full. Sensitive files are skipped or redacted according to the mode.\n\nThe sterile copy strips comments using real language parsers and, where a formatter is found on your computer, reformats the code. Languages homedeck does not know are copied unchanged.",

  "help.sterile.archive.short": "Also pack the cleaned copy into an archive.",
  "help.sterile.archive.body":
    "Optional. Writes an archive of the cleaned copy next to the folder, on your Desktop by default. The formats are the same as for an export.",

  "help.profile.quick.short": "A short overview: entry points and key files.",
  "help.profile.quick.body":
    "The lightest profile. Good for a first look or for an AI model with a small context window: an overview, the entry points and the key files.",

  "help.profile.full.short": "Every report and the AI context bundle.",
  "help.profile.full.body":
    "The default. Everything homedeck can produce: all the insight reports and the AI context files. The largest bundle.",

  "help.profile.ai_review.short": "Everything an assistant needs to change code safely.",
  "help.profile.ai_review.body":
    "Built for handing a project to an AI assistant that will edit it or review it: the code, the structure and the review checklist.",

  "help.profile.security.short": "Configuration, dependencies, Git, code quality and secrets.",
  "help.profile.security.body":
    "Focused on risk: configuration, dependencies, Git history, code quality and a hunt for secrets. Use it for audits.",

  "help.profile.minimal.short": "A compact bundle that is easy to hand over.",
  "help.profile.minimal.body":
    "The smallest useful bundle: enough for a person or a model to get oriented, without the heavy reports.",

  "help.preset.claude-code.short": "Full context for Claude Code, in safe mode.",
  "help.preset.claude-code.body":
    "Architecture, Git history and all the AI reports, with the profile “AI review” and safe mode. Secrets are redacted and the Git patch is not included.",

  "help.preset.chatgpt.short": "A compact overview for a small context window.",
  "help.preset.chatgpt.body":
    "The “Quick” profile in safe mode, with text files limited to 1 MB each and no Git patch. Fits models with a limited context window.",

  "help.preset.code-review.short":
    "A full code snapshot with the Git patch, for a detailed review.",
  "help.preset.code-review.body":
    "The “AI review” profile in balanced mode, with secrets redacted and the Git patch included so a reviewer sees the changes themselves.",

  "help.preset.security-audit.short": "A security-focused bundle in safe mode.",
  "help.preset.security-audit.body":
    "The “Security” profile in safe mode: configuration, dependencies and risk analysis, with secrets redacted.",

  "help.preset.onboarding.short": "A short overview to bring a new developer up to speed.",
  "help.preset.onboarding.body":
    "The “Minimal” profile in balanced mode, with text files limited to 2 MB each. Enough to orient a newcomer.",

  "help.preset.pr-review.short": "Only the uncommitted changes, with their Git patch.",
  "help.preset.pr-review.body":
    "The “AI review” profile in balanced mode, narrowed to files changed but not yet committed, with the Git patch. For discussing one pull request rather than the whole project.",
} as const;
