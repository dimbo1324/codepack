// English strings, one file per area. Every `ru/` file is typed against its English twin,
// so a key missing or extra there fails the type check rather than falling back at runtime.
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
] as const;

export const en = {
  ...shellEn,
  ...packSetupEn,
  ...packExportEn,
  ...singleFileEn,
  ...packResultEn,
  ...systemEn,
} as const;

export type TranslationKey = keyof typeof en;
