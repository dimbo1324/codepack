// Help topics for whole slides ("slides"), shown by the question mark in each slide's
// header. The id is `slide.<module>.<slide>`.
export const helpSlidesEn = {
  "help.slide.pack.project.short": "Choose the folder you want to hand over.",
  "help.slide.pack.project.body":
    "Pick a folder with the button or drop it anywhere in the window. Nothing is copied, changed or sent anywhere until you export.\n\nOnce a project is open you see which settings apply to it and where they came from, then you move on to the settings.",

  "help.slide.pack.settings.short": "How this session behaves, and your defaults.",
  "help.slide.pack.settings.body":
    "Choose the profile and preset, what to include, how secrets are handled, watching for changes, the application's own options and the AI integration.\n\nChanges apply to this session. “Save as my defaults” makes every new project start from them.",

  "help.slide.pack.security.short": "What is left out, and what the scan still finds.",
  "help.slide.pack.security.body":
    "Choose a safety mode, which decides what is excluded before anything is copied, then run the secret scan to see what the project still contains.\n\nThe scan only reads; it never changes your files.",

  "help.slide.pack.preview.short": "Exactly what would be written, before anything is.",
  "help.slide.pack.preview.body":
    "Build the preview to see the file tree these settings would produce, with sizes and an estimate of tokens. You can force a single file in or out, or ask why a file is treated the way it is.\n\nThe preview writes nothing.",

  "help.slide.pack.export.short": "Write the archive or the single file.",
  "help.slide.pack.export.body":
    "Choose the kind of output, the format and where to save it, then start. You can cancel at any time; progress and a log appear while it runs.\n\nNothing is ever written into the project folder itself.",

  "help.slide.pack.result.short": "Reports, handing over to an agent, asking a model.",
  "help.slide.pack.result.body":
    "After an archive export this slide shows what was written and where, opens the reports, prepares a briefing for an AI agent on this computer, and, if you enabled it, asks an AI provider a question about the bundle.",

  "help.slide.pack.analytics.short": "The project's passport, read from the bundle.",
  "help.slide.pack.analytics.body":
    "Size, detected technologies and risk level, taken from the bundle you produced, so it describes what you actually handed over rather than what the folder looks like now.",

  "help.slide.pack.history.short": "Every recorded export.",
  "help.slide.pack.history.body":
    "A list of past exports, including failed and cancelled ones. Tick two runs of a project to see what changed between them.",

  "help.slide.pack.sterile.short": "A copy of a folder without comments, neatly formatted.",
  "help.slide.pack.sterile.body":
    "Copies any folder into a separate destination with every comment removed and, where a formatter is available, the code reformatted. Useful for showing code without its notes.\n\nIt runs in one pass without step-by-step progress and never writes into the folder it reads.",

  "help.slide.system.overview.short": "This computer right now.",
  "help.slide.system.overview.body":
    "Processor and memory use, counts of processes and network sockets, and the few programs that are slowing the computer down most.",

  "help.slide.system.processes.short": "Everything that is running.",
  "help.slide.system.processes.body":
    "A searchable, sortable list of processes. A row's menu lets you lower a priority, suspend, ask to close or end a process, after a confirmation. Protected processes cannot be touched.",

  "help.slide.system.ports.short": "Which programs listen, and who is connected.",
  "help.slide.system.ports.body":
    "Network sockets with the process that owns each one. You can open a local port in the browser, or free a port by asking its owner to close.",

  "help.slide.disk.volumes.short": "Drives and their free space.",
  "help.slide.disk.volumes.body":
    "Every mounted drive with its used and free space. Read-only: homedeck never deletes or moves anything here.",

  "help.slide.disk.scan.short": "Where the space in a folder went.",
  "help.slide.disk.scan.body":
    "Scan a folder to see which entries are largest, and open a folder to scan deeper. Links are never followed.",

  "help.slide.disk.largest.short": "The biggest single files.",
  "help.slide.disk.largest.body":
    "The largest files found by the last scan, so you can spot what is worth a closer look.",

  "help.slide.disk.reclaim.short": "Folders that can be rebuilt.",
  "help.slide.disk.reclaim.body":
    "Dependency and build folders, grouped by kind. They can usually be rebuilt by their tools. homedeck only lists them: check each one and delete it yourself if you want to.",

  "help.slide.environment.tools.short": "Developer tools installed here.",
  "help.slide.environment.tools.body":
    "Which common developer tools are found on this computer, their versions and where they live. Each tool is asked for its version only. Read-only.",

  "help.slide.environment.variables.short": "Environment variables.",
  "help.slide.environment.variables.body":
    "A searchable list of environment variables. Values that look secret are masked before they reach the window and cannot be revealed here.",

  "help.slide.environment.path.short": "Where commands are looked up.",
  "help.slide.environment.path.body":
    "The folders on PATH in search order, where the first match wins, with missing and duplicate entries marked.",

  "help.slide.autostart.entries.short": "What starts with the computer.",
  "help.slide.autostart.entries.body":
    "Programs set to start automatically, grouped by where they are registered. Per-user entries can be disabled and enabled again; system-wide ones need administrator rights and are shown read-only.",
} as const;
