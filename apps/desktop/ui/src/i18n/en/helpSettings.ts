// Help topics for the settings controls. The id is `settings.<name>`.
export const helpSettingsEn = {
  "help.settings.save.short": "New projects will start from these settings.",
  "help.settings.save.body":
    "The settings on this screen apply to the current session only. “Save as my defaults” stores them, so every project you open later starts from them.\n\nSaving does not change a project that has its own .homedeck.toml file: that file still wins.",

  "help.settings.diffMode.short":
    "Which files go into the bundle: all of them or only the changed ones.",
  "help.settings.diffMode.body":
    "- Everything: every file the profile and the safety mode allow.\n- Since the last export: only what changed since this project's last export.\n- Between two Git refs: only what differs between two Git references.\n- Uncommitted changes: only what is changed but not yet committed.\n\nThe last three give a small bundle that is ideal for a review.",

  "help.settings.diffRefs.short": "Leave a field empty to use the repository's default.",
  "help.settings.diffRefs.body":
    "A Git reference is a branch name, a tag or a commit. The base is where the comparison starts and the target is where it ends; the bundle holds what differs between them.\n\nLeave a field empty and homedeck uses the repository's own default for it.",

  "help.settings.redactSecrets.short":
    "Anything that looks like a key or token is replaced before it is written.",
  "help.settings.redactSecrets.body":
    "While this is on, a password, key or token found in a text file is replaced with a placeholder in the text dump. The original file is never changed.\n\nTurning it off is rarely what you want: a bundle with real secrets must never leave this computer.",

  "help.settings.redactionLabels.short":
    "Number the placeholders, so a reader can tell whether two values are the same secret.",
  "help.settings.redactionLabels.body":
    "Normally every secret becomes <REDACTED>. With this on it becomes <REDACTED:s1>, <REDACTED:s2> and so on, and the same secret always gets the same number.\n\nThat lets an assistant follow where one credential is used without ever seeing it.",

  "help.settings.strictChecksums.short":
    "Treat a token whose built-in checksum fails as less likely to be real.",
  "help.settings.strictChecksums.body":
    "Some providers build a checksum into their token format, so a random string that looks like a token can be told apart from a real one.\n\nThis is off by default: the recipes are reconstructed, and a mistake would quietly lower the rank of a real credential.",

  "help.settings.includeGitPatch.short":
    "Adds the changes themselves, not only the list of changed files.",
  "help.settings.includeGitPatch.body":
    "With this on, the bundle contains the diff, line by line, as well as the names of the changed files. It is useful for a code review and makes the bundle larger.",

  "help.settings.keepStaging.short": "Keep the intermediate copy for inspection.",
  "help.settings.keepStaging.body":
    "Before archiving, homedeck assembles the bundle in a temporary folder. Normally it deletes that folder when the archive is done.\n\nKeep it if you want to look at exactly what went into the archive.",

  "help.settings.tokenBudget.short":
    "Stop adding files once the estimate reaches this many tokens.",
  "help.settings.tokenBudget.body":
    "Tokens are the units an AI model reads. When the estimate reaches the budget, no more files are added, and the preview tells you how many were left out.\n\n0 means no limit. Use a budget when the assistant you hand the bundle to has a small context window.",

  "help.settings.developerContext.short": "A note placed at the top of the text dump.",
  "help.settings.developerContext.body":
    "Write what the assistant should know before reading the code: what the project is for, what to focus on, what to avoid.\n\nThe note is written at the very top of the text dump.",

  "help.settings.watch.short": "Tells you when files change while homedeck is open.",
  "help.settings.watch.body":
    "While watching is on, homedeck notices when a file of the open project changes and tells you, so a bundle you made earlier is not quietly out of date.\n\nIt needs a project to be open. Nothing is sent anywhere.",

  "help.settings.watchClipboard.short": "While watching, copy a fresh summary on every change.",
  "help.settings.watchClipboard.body":
    "When this is on and watching is on too, homedeck puts an updated summary of the project on the clipboard each time something changes, ready to paste into a chat.\n\nIt replaces whatever you had copied, so leave it off if that would be a surprise.",

  "help.settings.uiZoom.short": "Applies immediately to the whole window.",
  "help.settings.uiZoom.body":
    "Makes everything in the window larger or smaller. “Match the monitor” picks a scale to suit this screen and recalculates it on each launch.\n\nMoving the slider, or pressing Ctrl and plus or minus, makes the scale your own choice instead.",

  "help.settings.artifactLanguage.short": "The language the bundle is written in.",
  "help.settings.artifactLanguage.body":
    "This is the language of the reports and prompts inside the bundle. It is separate from the language of the interface, because the person reading the bundle is often somebody else.",

  "help.settings.logVerbose.short": "Keep detailed lines in the log files, not only problems.",
  "help.settings.logVerbose.body":
    "The log files in homedeck's log folder normally keep warnings and errors. With this on they also keep the detailed lines, which helps when you report a problem.\n\nNo file content or secret is ever written to a log.",

  "help.settings.openFolder.short": "Show each saved file in your file manager.",
  "help.settings.openFolder.body":
    "After homedeck saves an export, a sterile copy or another file, the folder with the result opens in your file manager.\n\nThe command-line version never does this.",

  "help.settings.aiPanel.short": "Off by default. The only part of homedeck that uses the network.",
  "help.settings.aiPanel.body":
    "Here you can let homedeck send a finished bundle to an AI provider and show you the answer. Nothing is sent unless you turn this on, store a key and press Send.\n\nA bundle sent to a provider leaves this computer and falls under the provider's terms. homedeck refuses to send one that carries critical security findings unless you explicitly override that after checking each one.",

  "help.settings.aiEnabled.short": "While this is off, the application cannot reach the network.",
  "help.settings.aiEnabled.body":
    "With this off, no part of homedeck can use the network: the refusal happens before a bundle is read or a key is touched.\n\nTurn it on only if you want to ask a model a question about a bundle.",

  "help.settings.aiModel.short": "Left unset, the most capable known model is used.",
  "help.settings.aiModel.body":
    "Pick a model from the list, or leave it unset and homedeck uses the most capable model this version knows about.\n\nA model released later still works if you enter its name in the saved settings.",

  "help.settings.aiKey.short": "Stored in your system's credential store, never in a file.",
  "help.settings.aiKey.body":
    "The key is handed to the operating system's credential store and is never written to the settings file, so sharing your settings does not share the key.\n\nOnce stored it is not shown again. Type a new one to replace it, or remove it.",

  "help.settings.aiQuestion.short": "Used when you do not type one on the result screen.",
  "help.settings.aiQuestion.body":
    "The question asked about the bundle when you press Send without writing your own. You can always type a different one on the Result screen.",

  "help.settings.transfer.short": "Write your saved defaults to a file, or load them from one.",
  "help.settings.transfer.body":
    "Export writes your saved defaults to a file a colleague can import. Import loads such a file and replaces your defaults.\n\nThe last-used folder is left out, because it names a path on this computer.",
} as const;
