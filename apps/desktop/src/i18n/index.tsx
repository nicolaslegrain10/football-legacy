// Minimal i18n: externalised strings from game-data/localization, `{param}`
// interpolation, plural forms via Intl.PluralRules, localised numbers.
import { createContext, useContext, useMemo, type ReactNode } from 'react';
import fr from '../../../../game-data/localization/fr.json';
import en from '../../../../game-data/localization/en.json';

export type Lang = 'fr' | 'en';
const tables: Record<Lang, Record<string, string>> = { fr, en };

export type Params = Record<string, string | number | undefined>;

export function translate(lang: Lang, key: string, params?: Params): string {
  const table = tables[lang];
  let s = table[key];
  if (s === undefined && params && typeof params.count === 'number') {
    const form = new Intl.PluralRules(lang).select(params.count);
    s = table[`${key}.${form}`] ?? table[`${key}.other`];
  }
  if (s === undefined) s = tables.fr[key] ?? key;
  if (params) {
    // Parameters named `*_key` are localisation keys themselves.
    const values: Params = { ...params };
    for (const [k, v] of Object.entries(params)) {
      if (k.endsWith('_key') && typeof v === 'string')
        values[k] = translate(lang, v, { ...params, [k]: undefined });
    }
    s = s.replace(/\{(\w+)\}/g, (m, p: string) => (values[p] !== undefined ? String(values[p]) : m));
  }
  return s;
}

export function hasKey(lang: Lang, key: string): boolean {
  return key in tables[lang];
}

interface I18n {
  lang: Lang;
  t: (key: string, params?: Params) => string;
  num: (n: number, digits?: number) => string;
  pct: (n: number) => string;
}

const Ctx = createContext<I18n | null>(null);

export function I18nProvider({ lang, children }: { lang: Lang; children: ReactNode }) {
  const value = useMemo<I18n>(() => {
    const nf = new Map<number, Intl.NumberFormat>();
    const num = (n: number, digits = 0) => {
      if (!nf.has(digits))
        nf.set(
          digits,
          new Intl.NumberFormat(lang, { minimumFractionDigits: digits, maximumFractionDigits: digits }),
        );
      return nf.get(digits)!.format(n);
    };
    const pf = new Intl.NumberFormat(lang, { style: 'percent', maximumFractionDigits: 0 });
    return { lang, t: (k, p) => translate(lang, k, p), num, pct: (n) => pf.format(n) };
  }, [lang]);
  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

export function useI18n(): I18n {
  const v = useContext(Ctx);
  if (!v) throw new Error('I18nProvider missing');
  return v;
}
