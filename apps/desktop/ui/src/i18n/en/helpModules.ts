// Help topics for the System, Disk, Environment and Autostart modules' controls.
export const helpModulesEn = {
  "help.system.safety.short":
    "homedeck changes a process only when you ask, and asks before anything risky.",
  "help.system.safety.body":
    "Looking at processes and ports never changes anything. A change happens only when you choose an action on a row, and every risky one asks you to confirm first.\n\nSome processes are protected and cannot be touched at all: system processes, other users' processes and homedeck itself.",

  "help.system.autoRefresh.short": "Reads the system again every few seconds.",
  "help.system.autoRefresh.body":
    "With this on the lists and the charts update by themselves. With it off they change only when you press Refresh.\n\nEach reading costs a little processor time, so switch it off if you want the computer completely quiet.",

  "help.system.slow.short": "The five busiest by processor, then the five largest by memory.",
  "help.system.slow.body":
    "Two short lists that answer “what is slowing this computer?”. Click a row to see it in the full list, or use the menu to act on it.\n\nA value marked heavy is high enough to be worth a look; a busy program is not necessarily a problem.",

  "help.system.network.short": "The number of connections is shown instead of network traffic.",
  "help.system.network.body":
    "Measuring network traffic per process needs administrator rights, which homedeck never asks for. So the list shows how many connections each process has open instead.\n\nOn Windows the Read and Write columns count all input and output of a process, not only disks.",

  "help.system.managed.short": "What homedeck has changed and can put back.",
  "help.system.managed.body":
    "This strip lists the processes that are currently suspended or running with a lowered priority because of an action you chose, each with an Undo button.\n\nIf homedeck closes, it resumes the processes it suspended.",

  "help.system.devPorts.short": "Show only the ports developers usually use.",
  "help.system.devPorts.body":
    "Limits the list to the range of port numbers that development servers normally use, so your own programs are easy to find among system services.",

  "help.disk.readOnly.short": "homedeck never deletes or moves anything here.",
  "help.disk.readOnly.body":
    "Disk only reads. It measures and lists, and it never deletes, moves or changes a file. Links are never followed, so a scan cannot wander out of the folder you chose.",

  "help.disk.unreadable.short": "Entries that could not be read are not counted.",
  "help.disk.unreadable.body":
    "A file or folder can refuse to be read, for example because of its permissions. homedeck skips it and counts it here, so the total is honest about what it could not see.",

  "help.disk.links.short": "Links are never followed.",
  "help.disk.links.body":
    "A link points to another place. Following it could count the same data twice or leave the folder you chose, so homedeck skips links and only counts them.",

  "help.disk.breakdown.short": "The largest entries of this folder. Open one to look inside.",
  "help.disk.breakdown.body":
    "Each row is a file or a folder with its size and its share of the folder. Click a folder to scan into it; the path above the list takes you back.",

  "help.disk.reclaim.short": "Folders their tools can rebuild. homedeck only lists them.",
  "help.disk.reclaim.body":
    "Dependency and build folders such as node_modules or build output can usually be created again by the tools that made them.\n\nhomedeck never deletes anything. Check each folder and delete it yourself if you want the space back.",

  "help.env.readOnly.short": "homedeck changes no tool, variable or setting.",
  "help.env.readOnly.body":
    "This module only looks. It asks each tool for its version and reads the environment, and it changes nothing on the computer.",

  "help.env.masked.short": "Values that look secret are hidden.",
  "help.env.masked.body":
    "A value that looks like a password, key or token is masked before it reaches this window, and it cannot be revealed here. Only its name can be searched.",

  "help.env.pathOrder.short": "Listed in search order: the first match wins.",
  "help.env.pathOrder.body":
    "When you type a command, the system looks through these folders from the top and uses the first program with that name.\n\nA folder that does not exist, or that appears twice, is marked.",

  "help.autostart.toggle.short":
    "Turns this program on or off at startup. Nothing is deleted: switch it back at any time.",
  "help.autostart.toggle.body":
    "Switching off asks you to confirm, and the entry stays where it is: only a mark that says “do not start” is set, so you can switch it on again later.\n\nA program that is already running keeps running until it is closed.",

  "help.autostart.machineWide.short":
    "This entry applies to every user of the computer. Changing it needs administrator rights, which homedeck never asks for.",
  "help.autostart.machineWide.body":
    "Entries registered for the whole machine start for every user. Changing them needs administrator rights, and homedeck does not ask for those, so it shows them read-only.\n\nUse your system's own settings to change such an entry.",

  "help.autostart.elevated.short":
    "homedeck is running as administrator, so it does not change startup entries. Restart it as a normal user.",
  "help.autostart.elevated.body":
    "To avoid changing the wrong user's startup, homedeck refuses to change entries while it runs with administrator rights.\n\nClose it and start it again the normal way to use the switches.",

  "help.autostart.nextLogin.short":
    "The change takes effect the next time you sign in; a program that is already running keeps running.",
  "help.autostart.nextLogin.body":
    "Startup entries are read when you sign in. Turning an entry off or on here changes what happens at your next sign-in.\n\nIt does not stop a program that is already running, and it does not start one that is not.",

  "help.autostart.unsupported.short":
    "This kind of entry cannot be switched safely from homedeck. Use your system's own settings.",
  "help.autostart.unsupported.body":
    "homedeck can switch only the kinds of entry it can change and undo without risk. This entry is of another kind, or its state could not be read reliably.\n\nIt is still listed so you know it exists; change it in your system's own settings.",
} as const;
