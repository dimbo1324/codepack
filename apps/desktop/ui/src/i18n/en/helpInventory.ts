// Help topics of the Inventory module: one per slide (`slide.inventory.<slide>`) and one
// for each choice that needs an explanation.
export const helpInventoryEn = {
  "help.slide.inventory.start.short": "Record this computer before you reinstall or move.",
  "help.slide.inventory.start.body":
    "Inventory writes down what is on this computer (programs, settings, network and developer tools) and saves it as a folder, so you can set up a fresh system or a new computer from it. It only reads: nothing on this computer is changed.",

  "help.slide.inventory.questions.short": "Answer yes or no; silence means yes.",
  "help.slide.inventory.questions.body":
    "Every question waits one minute. If you do not answer in that time, the default answer is taken, and the default is always yes. Answer early to move on at once.",

  "help.slide.inventory.progress.short": "Which section is being recorded.",
  "help.slide.inventory.progress.body":
    "Sections are recorded one after another. Cancelling stops after the section in progress and keeps what has been saved so far.",

  "help.slide.inventory.result.short": "What was saved, and where.",
  "help.slide.inventory.result.body":
    "The folder holds a report for each section. The counts show how many sections were recorded fully, partly, skipped or not available on this system.",

  "help.inventory.destination.short": "The folder that will hold the result.",
  "help.inventory.destination.body":
    "A new folder with the computer name and the date is created inside the folder you choose. The Desktop is used unless you pick another place. When the run finishes, that folder is opened for you, unless you turned that off in the settings.",

  "help.inventory.groups.short": "Which kinds of information to record.",
  "help.inventory.groups.body":
    "Each group is a set of sections about one topic. All groups are selected by default, which is the safest choice if you are about to reinstall. The number shows how many sections the group has on this system.",

  "help.inventory.admin.short": "Some sections need administrator rights.",
  "help.inventory.admin.body":
    "homedeck is not running as administrator and never asks for it. Sections that need those rights are skipped, and some others may be incomplete. To record everything, close homedeck and start it again as administrator.",

  "help.inventory.secrets.short": "Sensitive files are kept apart.",
  "help.inventory.secrets.body":
    "Things like saved Wi-Fi passwords, disk-encryption recovery keys and product keys are written only to the SECRETS folder, never into the reports. Keep that folder private, and do not share or upload it.",

  "help.inventory.countdown.short": "Time left before the default is taken.",
  "help.inventory.countdown.body":
    "When the countdown reaches zero the default answer, yes, is taken for you. Pressing Yes or No before that ends the wait.",

  "help.inventory.statuses.short": "What each count means.",
  "help.inventory.statuses.body":
    "Done: recorded fully. Partial: recorded, but something was missing. Failed: could not be recorded. Skipped: needs administrator rights. Unavailable: this system has no such thing.",
} as const;
