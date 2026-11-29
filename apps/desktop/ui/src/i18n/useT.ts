import { useCallback } from "react";

import type { Language } from "@/api/types";
import { usePreferences } from "@/store/preferences";

import { translate, type Translate } from "./translate";

export function useT(): Translate {
  const language = usePreferences((state) => state.language);
  return useCallback<Translate>((key, params) => translate(language, key, params), [language]);
}

export function useLanguage(): Language {
  return usePreferences((state) => state.language);
}

/** For code outside React (stores reacting to events) that needs the current language. */
export function currentTranslate(): Translate {
  const language = usePreferences.getState().language;
  return (key, params) => translate(language, key, params);
}
