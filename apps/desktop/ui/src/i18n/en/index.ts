// English strings, one file per area. Every `ru/` file is typed against its English twin,
// so a key missing or extra there fails the type check rather than falling back at runtime.
import { diskEn } from "./disk";
import { inspectEn } from "./inspect";
import { systemActionsEn } from "./systemActions";
import { packExportEn } from "./packExport";
import { packResultEn } from "./packResult";
import { packSetupEn } from "./packSetup";
import { shellEn } from "./shell";
import { singleFileEn } from "./singleFile";
import { systemEn } from "./system";

export const EN_PARTS = [
  shellEn,
  packSetupEn,
  packExportEn,
  singleFileEn,
  packResultEn,
  systemEn,
  systemActionsEn,
  diskEn,
  inspectEn,
] as const;

export const en = {
  ...shellEn,
  ...packSetupEn,
  ...packExportEn,
  ...singleFileEn,
  ...packResultEn,
  ...systemEn,
  ...systemActionsEn,
  ...diskEn,
  ...inspectEn,
} as const;

export type TranslationKey = keyof typeof en;
