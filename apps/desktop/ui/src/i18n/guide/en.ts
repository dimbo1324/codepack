import type { GuideContent } from "./anchors";

export const guideEn: GuideContent = {
  start: {
    title: "Getting started",
    body: "homedeck does two jobs. It turns a project folder into a clean, safe snapshot you can hand to a colleague or an AI assistant, and it shows what is going on inside your computer: processes, ports, disks, developer tools and startup programs.\n\nThe top bar switches between the modules: Pack, System, Disk, Environment, Autostart, Inventory and this Guide. Each module is a row of slides. Move between them with the arrows on the sides, the dots at the bottom, or the Map button.\n\nA small question mark in a circle sits next to anything that needs an explanation. Hover over it for a short hint; click it for a fuller explanation and a link to the matching part of this Guide.\n\nIf you only want to hand a project to an AI assistant, go to Pack, choose the folder, keep the default safety mode, press Export and open the result. The rest of this Guide explains what each choice does.\n\nClosing the window does not quit homedeck: it keeps running in the tray, the notification area of your system, so a watched project and a running export are not interrupted. Choose “Show homedeck” in the tray menu, or start homedeck again, to bring the window back; choose Quit in the same menu to exit for good.\n\nInstalling a new version replaces the old one and keeps your settings and history. It also removes an older installation under the former name, codepack, so the two never sit side by side.",
  },
  shortcuts: {
    title: "Keyboard shortcuts",
    body: "- Left and right arrows: previous and next slide.\n- 1 to 9: jump to that slide of the current module.\n- Alt and 1 to 9: switch to that module. The Guide is the last one.\n- M: open or close the Map, which lists every module and slide.\n- F: focus mode, which hides the bars around the slide. F or Escape leaves it.\n- Ctrl and plus, Ctrl and minus, Ctrl and 0: zoom in, zoom out, match the monitor.\n- Escape: close the Map, a dialog or a menu.\n\nLetter and digit shortcuts use the physical key, so they work on a Russian keyboard layout too. They are ignored while you type in a text field.",
  },
  pack: {
    title: "Pack",
    body: "Pack turns a project folder into a snapshot you can safely share. The slides go in the order you normally use them: Project, Settings, Security, Preview, Export, Result, Analytics, History and Sterile copy.\n\nThe project is only ever read. Everything homedeck writes goes to a separate place, your Desktop by default. Analysis happens on this computer; nothing is uploaded.",
  },
  "pack-project": {
    title: "Pack: choosing the project",
    body: "Pick a folder with the button, or drop it anywhere in the window. homedeck reads it and shows which settings apply to it.\n\nSettings are layered. A .homedeck.toml file inside the project wins over everything; then comes the preset you picked, then the profile, then your saved defaults. The list on this slide tells you which layers were used.\n\nHomedeck remembers a few choices per project, so coming back to a project you used before restores them.",
  },
  "pack-safety": {
    title: "Pack: safety modes and the secret scan",
    body: "The safety mode is the main protection against leaking a secret. It decides what is left out before anything is copied.\n\n- Safe: leaves out everything that looks sensitive. Use it for anything that leaves your computer.\n- Balanced: the default. Leaves out files known to hold secrets and keeps ordinary configuration.\n- Full: leaves out nothing on safety grounds. Only for a bundle that stays on this computer.\n\nThe secret scan reads the project and lists sensitive files, possible secrets and risky code, each with a severity and a confidence. A finding is a hint to check, not a verdict. The scan never changes the mode; it shows what the mode would let through.\n\nSecrets that remain in text files can also be redacted, meaning replaced by a placeholder, before they are written. That is a setting you can change.",
  },
  "pack-presets": {
    title: "Pack: profiles and presets",
    body: "A profile chooses which reports and files go into a bundle. A preset is a ready-made combination of a profile, a safety mode and a few options for a particular job. Choosing a preset changes this session's settings, and you can still adjust everything afterwards.\n\nProfiles:\n\n- Quick: an overview, the entry points and the key files. Light and fast.\n- Full: every report and the AI context files. The default and the largest.\n- AI review: everything an assistant needs to change code safely, including a review checklist.\n- Security: configuration, dependencies, Git, code quality and a hunt for secrets.\n- Minimal: a compact bundle that is easy to hand over.\n\nPresets:\n\n- Claude Code: full context in safe mode, without the Git patch.\n- ChatGPT: a compact overview in safe mode, text files up to 1 MB, for models with a small context window.\n- Code review: a full snapshot in balanced mode with the Git patch.\n- Security audit: the Security profile in safe mode.\n- Onboarding: the Minimal profile with text files up to 2 MB.\n- PR review: only uncommitted changes, with the Git patch.",
  },
  "pack-preview": {
    title: "Pack: previewing what will be written",
    body: "The preview builds the file tree these settings would produce and writes nothing. For each file you see whether it is included, excluded or marked sensitive, plus the total size and an estimate of tokens.\n\nTokens are what AI models read. The number is an estimate: close enough to plan with, not exact for every model. If you set a token budget in the settings, files are dropped once the estimate would pass it, and the preview says how many.\n\nYou can force one file in or out with the buttons on its row. A forced choice beats the profile and the safety mode, so be careful with sensitive files. The panel “Why this file?” explains any single file: which setting decided it and what to change.\n\nIf you change the settings after building a preview, it is marked out of date until you rebuild it.",
  },
  "pack-export": {
    title: "Pack: exporting",
    body: "Choose what to produce. An archive is the full bundle: the files, the reports and a manifest, packed together. A single file is the whole project source as one Markdown or text file.\n\nFor an archive you choose the format. ZIP is the default and opens anywhere; homedeck can reopen it to show its reports. 7-Zip is smaller but homedeck cannot reopen it. RAR needs WinRAR or the rar tool on your computer and cannot be reopened either.\n\nThe result is written to your Desktop unless you choose another folder. While the export runs you see eight steps, a progress bar and a log, and you can cancel at any time. Nothing is written into the project folder.\n\nIf “open the folder after saving” is on in the settings, the folder with the result opens when the export finishes.",
  },
  "pack-single": {
    title: "Pack: the single file",
    body: "The single file puts the whole project source into one document, which is easy to paste into an AI chat.\n\n- Format: Markdown puts each file in a code block under its path; plain text puts each file after a simple header.\n- Paths: relative paths say nothing about your computer; absolute paths include your user name.\n- Safety: the same idea as the safety modes. In the full setting secrets are written as they are, so keep that file on this computer.\n- Which files: all of them, only uncommitted changes (needs Git), or only what changed since the last export.\n- Split by tokens: cut the result into numbered parts of at most a chosen size, never cutting a file in half.\n- File tree: put the folder list at the top.\n\n“Preview the plan” lists every file with its size and tokens before anything is written, and you can untick files. “Copy to clipboard” prepares the same text for pasting; the clipboard copy is always redacted, whatever the safety setting.",
  },
  "pack-result": {
    title: "Pack: the result and its reports",
    body: "After an archive export this slide shows what was written and where, with counts of files copied, skipped, errors and critical findings. If a run did not finish cleanly it says so, and the bundle describes only what was collected.\n\nThe report buttons open files from the bundle in your default application:\n\n- Report dashboard: every insight report on one page, with search and filters.\n- Plain-language overview: what the project is and how healthy it looks, without jargon.\n- Onboarding guide: where a newcomer should start reading.\n- Review checklist: what changed and what a reviewer should check.\n\nBelow are the two ways to bring an AI assistant in, described in the next section.",
  },
  "pack-ai": {
    title: "Pack: handing over to an AI agent, and asking a model",
    body: "There are two separate ways to use a finished bundle with AI.\n\nHand it to a local agent. If an AI coding agent is already installed on your computer, homedeck writes a briefing file, AI_HANDOFF.md, into the bundle and shows the command that starts the agent on it. You type your task; you copy the command and run it in a terminal yourself. Nothing is sent anywhere and nothing is launched for you.\n\nAsk a model. This is the only feature that uses the network. It is off until you turn it on in the settings and store an API key, which is kept in your system's credential store and never in the settings file. Before sending, “Review what would be sent” shows the provider, the model, how many files and roughly how many tokens. homedeck refuses to send a bundle with critical security findings unless you confirm you checked each one. The answer is shown and also saved in the bundle.",
  },
  "pack-analytics": {
    title: "Pack: analytics",
    body: "Analytics reads the project's passport back from the bundle you produced, so it describes what you actually handed over, not what the folder looks like now.\n\nYou see the number of files and folders, the total size, the detected project type and technologies, and a risk level with the reasons behind it. The technologies are a guess from file names and project files. A risk level of “unknown” means the bundle did not say; it does not mean safe.",
  },
  "pack-history": {
    title: "Pack: history and comparison",
    body: "History lists every recorded export, including failed and cancelled ones, which are often the most useful to revisit. You can look at this project only or at all projects, and the list refreshes each time you return to the slide.\n\nTo see what changed, tick two runs of the same project and press the compare button. You get the files added, removed and modified between them, with a filter by kind of change. A run can be compared only if it recorded a snapshot.",
  },
  "pack-sterile": {
    title: "Pack: sterile copy",
    body: "The sterile copy makes a cleaned duplicate of any folder: comments are removed using real language parsers and, where a formatter is found on your computer, the code is formatted again. It is useful when you want to show code without its notes.\n\nYou choose the source folder, the destination (a new folder on your Desktop by default) and a safety mode, which works as it does for an export. You can also save an archive of the result. The source is only read.\n\nThe run happens in one pass without step-by-step progress. The summary then lists, per file, whether it was cleaned and formatted, only cleaned, skipped because the language is not supported, skipped as sensitive, or failed.",
  },
  system: {
    title: "System",
    body: "System shows what is running on this computer. The Overview slide gives processor and memory use and the five programs using the most of each. Processes lists everything that runs, and Ports lists network sockets.\n\nReading is always free. Changing a process happens only when you ask, after a confirmation.",
  },
  "system-processes": {
    title: "System: processes",
    body: "The list can be searched by name, number or path and sorted by any column: processor share, memory, disk read and write, connections and threads. Disk numbers on Windows count all input and output of the process, not only disks.\n\nHomedeck does not show network traffic per process, because that needs administrator rights; it shows the number of connections instead.\n\nThe menu on a row opens the actions described in the next section.",
  },
  "system-actions": {
    title: "System: actions and protections",
    body: "Each action asks you to confirm and says what will happen.\n\n- Lower priority: other programs get the processor first. It can be undone.\n- Suspend: the process stops responding until you resume it. If homedeck closes, it resumes what it suspended.\n- Ask to close: the usual polite way. The program may ask you to save, or ignore it.\n- Force kill and kill with child processes: end the process immediately, so unsaved data is lost.\n\nThe strip “Changed by homedeck” lists what is currently suspended or lowered, with an Undo button.\n\nSome processes are protected and cannot be touched: system processes, other users' processes, homedeck itself and processes that cannot be identified reliably. If homedeck runs as administrator, process actions are switched off. If a number was reused by another program, homedeck notices and changes nothing.",
  },
  "system-ports": {
    title: "System: ports",
    body: "A list of network sockets: protocol, local and remote address, state and the process that owns each. You can show only listening sockets, only developer ports, or everything.\n\nFor a local port you can open it in your browser. To free a port, homedeck asks the owning process to close, after a confirmation. If the owner is not in the process list it cannot be acted on.",
  },
  disk: {
    title: "Disk",
    body: "Disk shows where the space went. It only reads: it never deletes or moves anything.\n\n- Volumes: every mounted drive with used and free space. You can scan a volume from here.\n- Folder: scan a folder and see its largest entries; open a folder to scan deeper. Links are never followed, and entries that cannot be read are counted separately.\n- Largest files: the biggest single files from the last scan.\n- Reclaimable: dependency and build folders such as node_modules or build output, grouped by kind. They can usually be rebuilt by their tools. homedeck only lists them; check each one and delete it yourself if you want to.\n\nA scan stopped early is marked as incomplete.",
  },
  environment: {
    title: "Environment",
    body: "Environment describes the developer setup of this computer. It only reads.\n\n- Tools: which common developer tools are found, their versions and locations. Each tool is run only to ask for its version.\n- Variables: a searchable list of environment variables. Values that look secret are masked before they reach the window and cannot be revealed here.\n- PATH: the folders where commands are looked up, in search order, where the first match wins. Missing folders and duplicates are marked.",
  },
  autostart: {
    title: "Autostart",
    body: "Autostart lists programs set to start with the computer, grouped by where they are registered: the Windows registry and Startup folder, macOS launch agents and daemons, and desktop autostart entries and systemd user units on Linux.\n\nEach entry has a switch. It turns the program on or off at startup; nothing is deleted, so you can switch it back at any time. Turning an entry off asks you to confirm, and turning it on does not. The change takes effect the next time you sign in: a program that is already running keeps running.\n\nSome switches are unavailable, and the reason is written under them. Entries that apply to every user of the computer need administrator rights, which homedeck never asks for, so they are read-only. While homedeck itself runs as administrator it changes nothing, so restart it as a normal user. A kind of entry that cannot be switched safely is listed but left to your system's own settings. homedeck does not add or delete startup entries.\n\nYou can filter by who the entry starts for, search by name, command or location, and copy an entry's location.",
  },
  inventory: {
    title: "Inventory",
    body: "Inventory makes a record of this computer before you reinstall the system or move to a new machine: installed programs and other things you would otherwise forget. It works on Windows, macOS and Linux and also acts as a backup of that information.\n\nThe Inventory module has four slides. Start: choose the folder to save into (the Desktop unless you pick another) and the groups of information to record; all groups are selected by default. Questions: homedeck asks yes or no, one question at a time. If it is not running as administrator it asks whether to continue, because some sections will be skipped and others may be incomplete; it also asks whether to include secrets. Every question waits one minute and then takes the default answer, which is always yes, so read each one: a silent “yes” is still a yes. Progress: which section is being recorded and how long it has taken, with a Cancel button. Result: how many sections were recorded fully, partly, skipped or unavailable, and the folder, which opens automatically when the run finishes unless you turned that off in the settings.\n\nSecrets, such as saved Wi-Fi passwords, disk-encryption recovery keys and product keys, are written only to a separate SECRETS folder, and only if you answered yes to including them. They are never put in the reports. Store the folder somewhere safe, and keep SECRETS especially private: it contains exactly what you would not want anyone else to read.",
  },
  settings: {
    title: "Settings",
    body: "Settings are in the Pack module. They apply to the current session; “Save as my defaults” makes every new project start from them. They can be exported to a file and imported on another computer; the last-used folder is left out because it names a path on this machine.\n\n- Profile, preset and what to include: everything, only what changed since the last export, between two Git references, or only uncommitted changes.\n- Contents: redact secrets in the text dump (recommended), label each secret separately, include the Git patch, keep the staging folder, a token budget, a note for the developer context and the language of the reports.\n- While you work: watch the project for changes and optionally copy an updated summary automatically; the interface scale; a verbose log.\n- Open the folder after saving: after an export or another save, the folder with the result opens. It is on by default.\n- AI API: off by default; the model, the API key and a default question for the Ask feature.",
  },
  privacy: {
    title: "Privacy and security",
    body: "homedeck is local by design. Everything it analyses stays on this computer. There is no telemetry, no analytics and no account.\n\nThe network is used by exactly one feature, asking an AI provider a question about a finished bundle, and only when you have turned it on, stored a key and pressed Send. Before that you see what would be sent. An API key lives in your system's credential store, not in a file.\n\nThe source is immutable: homedeck never writes into the folder it reads. Links are never followed while scanning. Secrets are redacted before anything reaches a log, a report or the history. The System module changes a process only when you ask and confirm, and it refuses to touch protected ones.",
  },
};
