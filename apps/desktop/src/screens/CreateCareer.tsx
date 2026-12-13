import { useEffect, useRef, useState } from 'react';
import type {
  Ambition,
  Catalog,
  Difficulty,
  FamilyBackground,
  Foot,
  NewCareerInput,
  Position,
} from '@fl/game-contracts';
import { useGame } from '../engine/store';
import { useI18n } from '../i18n';
import { ChoiceGroup } from '../ui/components';
import { useFocusOnMount } from '../ui/focus';

const FAMILIES: FamilyBackground[] = ['supportive', 'football_family', 'academic', 'independent'];
const AMBITIONS: Ambition[] = ['become_legend', 'play_for_boyhood_club', 'play_abroad', 'enjoy_the_game'];
const DIFFICULTIES: Difficulty[] = ['narrative', 'accessible', 'standard', 'simulation', 'expert'];

function randomSeed(): number {
  const a = new Uint32Array(1);
  crypto.getRandomValues(a);
  return a[0]! % 1_000_000;
}

export function CreateCareer({ onCancel, onCreated }: { onCancel: () => void; onCreated: () => void }) {
  const { t, lang } = useI18n();
  const titleRef = useRef<HTMLHeadingElement>(null);
  useFocusOnMount(titleRef, { onlyIfLost: true });
  const { send, busy } = useGame();
  const [f, setF] = useState<NewCareerInput>(() => ({
    first_name: '',
    last_name: '',
    nationality: 'FRA',
    hometown: 'Bellerive',
    position: 'st',
    secondary_position: 'w',
    foot: 'right',
    shirt_number: 9,
    archetype: 'instinctive_scorer',
    family_background: 'supportive',
    favourite_club: 'US Bellerive',
    ambition: 'become_legend',
    seed: randomSeed(),
    settings: {
      difficulty: 'standard',
      involvement: 'normal',
      qte_assist: false,
      untimed_qte: false,
      auto_qte: false,
      language: lang,
      replay_speed: 'normal',
    },
  }));
  const [error, setError] = useState<string | null>(null);
  // Nationalities, positions and archetypes come from the engine's game data (FOO-20).
  const [catalog, setCatalog] = useState<Catalog | null>(null);
  useEffect(() => {
    let live = true;
    void send({ type: 'get_catalog' }).then((r) => {
      if (live && r?.catalog) setCatalog(r.catalog);
    });
    return () => {
      live = false;
    };
  }, [send]);
  const positions = catalog?.archetypes.map((x) => x.position) ?? [];
  const archetypesFor = (p: Position) => catalog?.archetypes.find((x) => x.position === p)?.archetypes ?? [];
  const set = <K extends keyof NewCareerInput>(k: K, v: NewCareerInput[K]) => setF((x) => ({ ...x, [k]: v }));

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!f.first_name.trim() || !f.last_name.trim()) return setError('create.errors.invalid_name');
    if (f.secondary_position === f.position) return setError('create.errors.secondary_equals_primary');
    setError(null);
    if (await send({ type: 'new_career', input: { ...f, settings: { ...f.settings, language: lang } } }))
      onCreated();
  };

  return (
    <main className="content" style={{ maxWidth: 1280, margin: '0 auto' }}>
      <form onSubmit={submit}>
        <div className="page-head">
          <h1 ref={titleRef} tabIndex={-1}>
            {t('create.title')}
          </h1>
          <button type="button" className="btn btn-quiet" onClick={onCancel}>
            {t('common.back')}
          </button>
        </div>
        <div className="form-grid">
          <section aria-labelledby="sec-id">
            <h3 id="sec-id">{t('create.identity')}</h3>
            <label className="field">
              {t('create.first_name')}
              <input
                data-testid="first-name"
                value={f.first_name}
                maxLength={30}
                onChange={(e) => set('first_name', e.target.value)}
                autoFocus
              />
            </label>
            <label className="field">
              {t('create.last_name')}
              <input
                data-testid="last-name"
                value={f.last_name}
                maxLength={30}
                onChange={(e) => set('last_name', e.target.value)}
              />
            </label>
            <label className="field">
              {t('create.nationality')}
              <select
                data-testid="nationality"
                value={f.nationality}
                onChange={(e) => set('nationality', e.target.value)}
              >
                {(catalog?.countries ?? []).map((c) => (
                  <option key={c.code} value={c.code}>
                    {t(c.name_key)}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              {t('create.hometown')}
              <input value={f.hometown} maxLength={40} onChange={(e) => set('hometown', e.target.value)} />
            </label>
            <ChoiceGroup
              name="family"
              label={t('create.family')}
              value={f.family_background}
              onChange={(v) => set('family_background', v)}
              options={FAMILIES.map((v) => ({ value: v, label: t(`family.${v}`) }))}
            />
          </section>

          <section aria-labelledby="sec-foot">
            <h3 id="sec-foot">{t('create.football')}</h3>
            <label className="field">
              {t('create.position')}
              <select
                value={f.position}
                onChange={(e) => {
                  const p = e.target.value as Position;
                  setF((x) => ({
                    ...x,
                    position: p,
                    archetype: archetypesFor(p)[0] ?? x.archetype,
                    secondary_position: x.secondary_position === p ? null : x.secondary_position,
                  }));
                }}
              >
                {positions.map((p) => (
                  <option key={p} value={p}>
                    {t(`position.${p}`)}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              {t('create.secondary')}
              <select
                value={f.secondary_position ?? ''}
                onChange={(e) => set('secondary_position', (e.target.value || null) as Position | null)}
              >
                <option value="">{t('common.none')}</option>
                {positions
                  .filter((p) => p !== f.position)
                  .map((p) => (
                    <option key={p} value={p}>
                      {t(`position.${p}`)}
                    </option>
                  ))}
              </select>
            </label>
            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 12 }}>
              <label className="field">
                {t('create.foot')}
                <select value={f.foot} onChange={(e) => set('foot', e.target.value as Foot)}>
                  {(['right', 'left', 'both'] as Foot[]).map((x) => (
                    <option key={x} value={x}>
                      {t(`foot.${x}`)}
                    </option>
                  ))}
                </select>
              </label>
              <label className="field">
                {t('create.number')}
                <input
                  type="number"
                  min={1}
                  max={99}
                  value={f.shirt_number}
                  onChange={(e) =>
                    set('shirt_number', Math.max(1, Math.min(99, Number(e.target.value) || 1)))
                  }
                />
              </label>
            </div>
            <ChoiceGroup
              name="archetype"
              label={t('create.archetype')}
              value={f.archetype}
              onChange={(v) => set('archetype', v)}
              options={archetypesFor(f.position).map((a) => ({ value: a, label: t(`archetype.${a}`) }))}
            />
            <p className="faint" style={{ fontSize: 'var(--fs-xs)' }}>
              {t('create.archetype_help')}
            </p>
          </section>

          <section aria-labelledby="sec-life">
            <h3 id="sec-life">{t('create.life')}</h3>
            <label className="field">
              {t('create.favourite')}
              <input
                value={f.favourite_club}
                maxLength={40}
                onChange={(e) => set('favourite_club', e.target.value)}
              />
            </label>
            <ChoiceGroup
              name="ambition"
              label={t('create.ambition')}
              value={f.ambition}
              onChange={(v) => set('ambition', v)}
              options={AMBITIONS.map((v) => ({ value: v, label: t(`ambition.${v}`) }))}
            />
            <label className="field">
              {t('create.difficulty')}
              <select
                value={f.settings.difficulty}
                onChange={(e) => set('settings', { ...f.settings, difficulty: e.target.value as Difficulty })}
              >
                {DIFFICULTIES.map((d) => (
                  <option key={d} value={d}>
                    {t(`difficulty.${d}`)}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              {t('create.seed')}
              <div style={{ display: 'flex', gap: 8 }}>
                <input
                  type="number"
                  value={f.seed}
                  min={0}
                  onChange={(e) => set('seed', Math.max(0, Math.floor(Number(e.target.value) || 0)))}
                  style={{ flex: 1 }}
                  data-testid="seed"
                />
                <button type="button" className="btn" onClick={() => set('seed', randomSeed())}>
                  {t('create.random_seed')}
                </button>
              </div>
              <span className="faint" style={{ fontSize: 'var(--fs-xs)' }}>
                {t('create.seed_help')}
              </span>
            </label>
          </section>
        </div>
        <div style={{ display: 'flex', alignItems: 'center', gap: 20, marginTop: 32 }}>
          <button type="submit" className="btn btn-primary" disabled={busy} data-testid="start-career">
            {t('create.start')}
          </button>
          {error && (
            <span role="alert" style={{ color: 'var(--loss)' }}>
              {t(error)}
            </span>
          )}
        </div>
      </form>
    </main>
  );
}
