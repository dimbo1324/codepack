import type { systemActionsEn } from "../en/systemActions";

export const systemActionsRu: Record<keyof typeof systemActionsEn, string> = {
  "system.protection.system": "Системный процесс. homedeck никогда его не трогает.",
  "system.protection.own":
    "Часть homedeck или то, что его запустило. homedeck не действует на самого себя.",
  "system.protection.other_user":
    "Принадлежит другому пользователю. homedeck действует только на ваши процессы.",
  "system.protection.unidentified":
    "Его нельзя надёжно опознать, поэтому homedeck не будет с ним ничего делать.",
  "system.menu.open": "Действия с {name} (PID {pid})",
  "system.menu.openProtected": "{name} (PID {pid}) защищён.",
  "system.menu.close": "Закрыть меню",
  "system.action.lower_priority": "Понизить приоритет",
  "system.action.restore_priority": "Вернуть приоритет",
  "system.action.suspend": "Приостановить",
  "system.action.resume": "Возобновить",
  "system.action.request_close": "Попросить закрыться",
  "system.action.kill": "Завершить принудительно",
  "system.action.kill_tree": "Завершить вместе с дочерними",
  "system.action.failed": "Не удалось выполнить действие с {name} (PID {pid})",
  "system.confirm.title.lower_priority": "Понизить приоритет {name}?",
  "system.confirm.title.suspend": "Приостановить {name}?",
  "system.confirm.title.request_close": "Попросить {name} закрыться?",
  "system.confirm.title.kill": "Принудительно завершить {name}?",
  "system.confirm.title.kill_tree": "Завершить {name} и его дочерние процессы?",
  "system.confirm.title.freePort": "Освободить порт {port}?",
  "system.confirm.text.lower_priority":
    "Другие программы будут получать процессор раньше. Отменить можно в полосе «Изменено homedeck». В Linux и macOS система может не дать вернуть приоритет без прав администратора.",
  "system.confirm.text.suspend":
    "Процесс перестанет отвечать, пока вы его не возобновите. При выходе из homedeck он возобновится автоматически.",
  "system.confirm.text.request_close":
    "Программу попросят закрыться обычным способом. Она может предложить сохранить изменения или проигнорировать просьбу.",
  "system.confirm.text.kill": "Процесс завершится немедленно, без возможности сохранить данные.",
  "system.confirm.text.kill_tree":
    "Процесс и всё, что он запустил, завершатся немедленно, без возможности сохранить данные.",
  "system.confirm.text.freePort":
    "Порт {port} занят процессом {name}. homedeck попросит его закрыться, и порт освободится.",
  "system.confirm.unsaved": "Несохранённые данные в этом процессе могут быть потеряны.",
  "system.confirm.noPath": "путь неизвестен",
  "system.confirm.children": "Дочерних процессов в текущем списке: {count}",
  "system.confirm.moreChildren": "и ещё {count}",
  "system.escalate.still_running":
    "{name} всё ещё работает после просьбы закрыться. Его можно завершить принудительно.",
  "system.escalate.no_window":
    "{name} нельзя попросить закрыться: у него нет окна или система этого не поддерживает. Его можно завершить принудительно.",
  "system.done.lower_priority": "Приоритет понижен: {name} (PID {pid})",
  "system.done.restore_priority": "Приоритет возвращён: {name} (PID {pid})",
  "system.done.suspend": "Приостановлен: {name} (PID {pid})",
  "system.done.resume": "Возобновлён: {name} (PID {pid})",
  "system.done.request_close": "Отправлена просьба закрыться: {name} (PID {pid})",
  "system.done.kill": "Завершён: {name} (PID {pid})",
  "system.done.kill_tree": "Завершено процессов: {count} — {name} (PID {pid})",
  "system.done.kill_tree_partial":
    "Завершено процессов: {count} — {name} (PID {pid}); не удалось завершить: {failed}",
  "system.done.closed": "{name} (PID {pid}) закрылся",
  "system.error.protected": "Этот процесс защищён.",
  "system.error.identity_changed":
    "Этот PID теперь принадлежит другому процессу. Ничего не изменено.",
  "system.error.not_found": "Процесс уже не работает.",
  "system.error.access_denied": "Операционная система отказала: нет доступа.",
  "system.error.no_window": "У процесса нет окна, которое можно закрыть.",
  "system.error.unsupported": "Это действие не поддерживается в этой системе.",
  "system.error.os": "Операционная система сообщила об ошибке.",
  "system.error.already_suspended": "homedeck уже приостановил этот процесс.",
  "system.error.not_suspended":
    "Этот процесс приостановил не homedeck, поэтому он не будет его возобновлять.",
  "system.error.elevated":
    "homedeck запущен от имени администратора; действия над процессами отключены.",
  "system.error.unknown": "Действие не выполнено.",
  "system.managed.title": "Изменено homedeck",
  "system.managed.suspended": "Приостановлен",
  "system.managed.lowered": "Приоритет понижен",
  "system.managed.undo": "Отменить",
  "system.managed.undoFor": "Отменить изменения {name} (PID {pid})",
  "system.managed.onExit":
    "Приостановленные процессы возобновляются автоматически при выходе из homedeck.",
  "system.managed.waiting": "Ждём, пока {name} (PID {pid}) закроется…",
  "system.managed.loadFailed": "Не удалось узнать, что изменил homedeck",
};
