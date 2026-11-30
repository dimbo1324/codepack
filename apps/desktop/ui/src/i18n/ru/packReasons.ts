import type { packReasonsEn } from "../en/packReasons";

export const packReasonsRu: Record<keyof typeof packReasonsEn, string> = {
  "preview.explain.verdict.included": "Включён",
  "preview.explain.verdict.excluded": "Исключён",
  "preview.explain.verdict.not_in_diff": "Вне выбранных изменений",
  "preview.explain.verdict.not_planned": "Нет в плане",
  "reason.credentialFilename": "Имя файла, в котором обычно лежат учётные данные",
  "reason.secretFilename": "Имя файла похоже на файл с секретами",
  "reason.sensitiveSuffix": "Чувствительный или двоичный тип файла (.{suffix})",
  "reason.keySuffix": "Тип файла с учётными данными или ключом (.{suffix})",
  "reason.dirRule": "Правило для папки из .exportignore или настроек: {rule}",
  "reason.fileRule": "Правило для файла из .exportignore или настроек: {rule}",
  "reason.extensionRule": "Правило для расширения из настроек: .{suffix}",
  "reason.included": "Включён текущим профилем и режимом безопасности",
  "reason.excluded": "Исключён текущим профилем и режимом безопасности",
  "reason.notInDiff": "Правила его включают, но выбор изменений «{mode}» — нет",
  "reason.dirSkipped": "Не просматривался: папка {dir} пропущена",
  "reason.unclassified": "Нет в плане: файл есть на диске, но эти настройки его не охватывают",
  "reason.noSuchFile": "Нет в плане: такого файла в этом проекте нет",
};
