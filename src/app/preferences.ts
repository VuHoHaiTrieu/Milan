export type PreferenceLanguage = "vi" | "en";
export type PreferenceTheme = "light" | "dark" | "system";

export interface MilanPreferences {
  language: PreferenceLanguage;
  theme: PreferenceTheme;
}

export const DEFAULT_PREFERENCES: MilanPreferences = { language: "vi", theme: "system" };
const STORAGE_KEY = "milan.preferences.v1";

export function parsePreferences(value: string | null): MilanPreferences {
  if (!value) return DEFAULT_PREFERENCES;
  try {
    const parsed: unknown = JSON.parse(value);
    if (!parsed || typeof parsed !== "object") return DEFAULT_PREFERENCES;
    const candidate = parsed as Partial<MilanPreferences>;
    return {
      language: candidate.language === "en" ? "en" : "vi",
      theme: candidate.theme === "light" || candidate.theme === "dark" ? candidate.theme : "system",
    };
  } catch {
    return DEFAULT_PREFERENCES;
  }
}

export function loadPreferences(): MilanPreferences {
  try {
    return parsePreferences(window.localStorage.getItem(STORAGE_KEY));
  } catch {
    return DEFAULT_PREFERENCES;
  }
}

export function savePreferences(preferences: MilanPreferences): boolean {
  try {
    const serialized = JSON.stringify(preferences);
    window.localStorage.setItem(STORAGE_KEY, serialized);
    return window.localStorage.getItem(STORAGE_KEY) === serialized;
  } catch {
    // Preferences are optional; device diagnostics remain usable when storage is unavailable.
    return false;
  }
}
