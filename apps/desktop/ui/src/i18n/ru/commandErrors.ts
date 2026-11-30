import type { commandErrorsEn } from "../en/commandErrors";

export const commandErrorsRu: Record<keyof typeof commandErrorsEn, string> = {
  "error.no_project": "Сначала выберите папку проекта.",
  "error.cannot_open_project": "Не удалось открыть папку проекта.",
  "error.not_a_folder": "Этот путь не является папкой.",
  "error.no_folder": "Сначала выберите папку.",
  "error.not_absolute": "Путь должен быть абсолютным.",
  "error.no_destination": "Сначала выберите папку назначения.",
  "error.no_output_file": "Сначала выберите файл для записи.",
  "error.output_not_absolute": "Путь к файлу для записи должен быть абсолютным.",
  "error.output_is_folder": "Это папка; выберите имя файла для записи.",
  "error.output_not_a_file": "Этот путь не указывает на файл.",
  "error.output_parent_not_a_folder": "Папку для файла создать нельзя.",
  "error.inside_source":
    "Место назначения находится внутри экспортируемого проекта. Экспорт никогда не пишет в исходную папку.",
  "error.no_result": "Нет результата экспорта, который можно открыть.",
  "error.result_missing": "Результат экспорта больше не лежит там, где был записан.",
  "error.not_our_export": "Это не экспорт, созданный homedeck, поэтому он не будет открыт.",
  "error.profile_missing":
    "В этом экспорте нет паспорта проекта: прогон мог быть отменён до его записи.",
  "error.report_missing": "Этот отчёт не создавался для данного экспорта.",
  "error.outside_bundle": "Файл лежит вне распакованного бандла и не будет открыт.",
  "error.unknown_agent": "Такой агент неизвестен.",
  "error.no_key": "Ключ не указан.",
  "error.no_models": "У этого провайдера нет списка моделей; выберите модель сами.",
  "error.unknown_preset": "Такого пресета нет.",
  "error.unknown_profile": "Такого профиля нет.",
  "error.invalid_port": "Это не номер порта (от 1 до 65535).",
  "error.no_default_folder": "Не удалось найти папку для сохранения по умолчанию.",
  "error.no_window": "Главное окно не открыто.",
  "error.cancelled": "Операция отменена.",
  "error.not_found": "Файл или папка не найдены.",
  "error.permission_denied": "Операционная система отказала: нет доступа.",
  "error.no_app_directories": "Не удалось определить папку данных приложения в этой системе.",
  "error.invalid_json": "Файл настроек не является корректным JSON.",
  "error.run_not_found": "Этого прогона нет в истории.",
  "error.runs_different_projects":
    "Эти прогоны относятся к разным проектам; сравнивать можно только два экспорта одного проекта.",
  "error.run_without_snapshot":
    "Один из прогонов не записал снимок (он завершился ошибкой или был отменён), сравнивать нечего.",
  "error.single_file_too_large":
    "Единый файл слишком велик; запишите его в файл или сузьте содержимое.",
};
