// SPDX-License-Identifier: AGPL-3.0-or-later

/** The office setting with the language that the person picked (0099). */
export const AGENT_LANGUAGE_KEY = "agent_language";
/** The office setting with the system language that a window reported. */
export const SYSTEM_LANGUAGE_KEY = "system_language";
/** The choice "System language", and a language that is not in the list. */
export const NO_LANGUAGE = "";

export interface AgentLanguage {
  tag: string;
  ownName: string;
  englishName: string;
}

/** The same tags and English names as `agent_language.rs` in the server,
 *  which refuses every other one. */
export const AGENT_LANGUAGES: readonly AgentLanguage[] = [
  { tag: "ar", ownName: "العربية", englishName: "Arabic" },
  { tag: "cs", ownName: "Čeština", englishName: "Czech" },
  { tag: "da", ownName: "Dansk", englishName: "Danish" },
  { tag: "de", ownName: "Deutsch", englishName: "German" },
  { tag: "el", ownName: "Ελληνικά", englishName: "Greek" },
  { tag: "en", ownName: "English", englishName: "English" },
  { tag: "es", ownName: "Español", englishName: "Spanish" },
  { tag: "fa", ownName: "فارسی", englishName: "Persian" },
  { tag: "fi", ownName: "Suomi", englishName: "Finnish" },
  { tag: "fr", ownName: "Français", englishName: "French" },
  { tag: "he", ownName: "עברית", englishName: "Hebrew" },
  { tag: "hi", ownName: "हिन्दी", englishName: "Hindi" },
  { tag: "hu", ownName: "Magyar", englishName: "Hungarian" },
  { tag: "id", ownName: "Bahasa Indonesia", englishName: "Indonesian" },
  { tag: "it", ownName: "Italiano", englishName: "Italian" },
  { tag: "ja", ownName: "日本語", englishName: "Japanese" },
  { tag: "ko", ownName: "한국어", englishName: "Korean" },
  { tag: "nb", ownName: "Norsk", englishName: "Norwegian" },
  { tag: "nl", ownName: "Nederlands", englishName: "Dutch" },
  { tag: "pl", ownName: "Polski", englishName: "Polish" },
  {
    tag: "pt-BR",
    ownName: "Português (Brasil)",
    englishName: "Portuguese (Brazil)",
  },
  {
    tag: "pt-PT",
    ownName: "Português (Portugal)",
    englishName: "Portuguese (Portugal)",
  },
  { tag: "ro", ownName: "Română", englishName: "Romanian" },
  { tag: "ru", ownName: "Русский", englishName: "Russian" },
  { tag: "sv", ownName: "Svenska", englishName: "Swedish" },
  { tag: "tr", ownName: "Türkçe", englishName: "Turkish" },
  { tag: "uk", ownName: "Українська", englishName: "Ukrainian" },
  { tag: "vi", ownName: "Tiếng Việt", englishName: "Vietnamese" },
  { tag: "zh-Hans", ownName: "简体中文", englishName: "Chinese (Simplified)" },
  { tag: "zh-Hant", ownName: "繁體中文", englishName: "Chinese (Traditional)" },
];

export const LANGUAGE_CHOICES: readonly { value: string; label: string }[] = [
  { value: NO_LANGUAGE, label: "System language" },
  ...AGENT_LANGUAGES.map(({ tag, ownName, englishName }) => ({
    value: tag,
    label: ownName === englishName ? ownName : `${ownName} · ${englishName}`,
  })),
];

/** Other tags of a listed language: Norwegian in general and Nynorsk, and the
 *  old tags of Hebrew and Indonesian. */
const OTHER_TAGS: Readonly<Record<string, string>> = {
  no: "nb",
  nn: "nb",
  iw: "he",
  in: "id",
};
const TRADITIONAL_CHINESE_REGIONS = ["TW", "HK", "MO"];

/**
 * The tag of the list for the language that the web view reports, such as
 * "tr-TR": `NO_LANGUAGE` for a language that is not in the list, and null when
 * the report names no language.
 */
export function listedTagOf(reported: string | undefined): string | null {
  const locale = localeOf(reported);
  if (locale === null) return null;
  const { language, script, region } = locale;
  if (language === "zh") {
    const isTraditional =
      script === undefined
        ? TRADITIONAL_CHINESE_REGIONS.includes(region ?? "")
        : script === "Hant";
    return isTraditional ? "zh-Hant" : "zh-Hans";
  }
  if (language === "pt") {
    return region === undefined || region === "BR" ? "pt-BR" : "pt-PT";
  }
  const tag = OTHER_TAGS[language] ?? language;
  return languageOf(tag)?.tag ?? NO_LANGUAGE;
}

function localeOf(reported: string | undefined): Intl.Locale | null {
  if (!reported) return null;
  try {
    return new Intl.Locale(reported);
  } catch {
    // Not a language tag, such as "C".
    return null;
  }
}

export function languageOf(tag: string): AgentLanguage | undefined {
  return AGENT_LANGUAGES.find((language) => language.tag === tag);
}
