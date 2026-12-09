import { useEffect, useRef, useState } from 'react';
import type { BioLine, GameView, HallOfFameEntry, Position } from '@fl/game-contracts';
import { useGame } from '../engine/store';
import { useI18n } from '../i18n';
import { Illustration } from '../ui/Illustration';
import { useFocusOnMount } from '../ui/focus';
import { sound } from '../audio/sound';

function Line({ line }: { line: BioLine }) {
  const { t } = useI18n();
  return <>{t(line.key, line.params)}</>;
}

export function BiographyPanel({ view }: { view: GameView }) {
  const { t, num } = useI18n();
  const b = view.biography;
  return (
    <section className="panel stack" data-testid="biography">
      <h3>{t('bio.title')}</h3>
      {b.chapters.length === 0 ? (
        <p className="dim">{t('bio.empty')}</p>
      ) : (
        <>
          <p>
            {t('bio.totals', {
              apps: b.totals.appearances,
              goals: b.totals.goals,
              assists: b.totals.assists,
              caps: b.caps,
              intl_goals: b.international_goals,
            })}
          </p>
          {b.best_season && (
            <p className="dim">
              <Line line={b.best_season} />
            </p>
          )}
          {b.chapters.map((c, i) => (
            <div key={i} className="chapter">
              <h4>
                <Line line={c.title} />
              </h4>
              <ul className="talks">
                {c.lines.map((l, j) => (
                  <li key={j}>
                    <Line line={l} />
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </>
      )}
      <div>
        <h4>{t('bio.honours')}</h4>
        {b.honours.length === 0 ? (
          <p className="dim">{t('bio.no_honours')}</p>
        ) : (
          <ul className="talks" data-testid="honours">
            {b.honours.map((h, i) => (
              <li key={i}>
                <span className="dim num">{t('common.season_short', { season: h.season })}</span>{' '}
                <Line line={h.line} />
              </li>
            ))}
          </ul>
        )}
      </div>
      <p className="dim">{t('bio.legacy', { score: num(b.legacy, 1) })}</p>
    </section>
  );
}

export function HallOfFameTable({ entries, highlight }: { entries: HallOfFameEntry[]; highlight?: string }) {
  const { t, num } = useI18n();
  if (entries.length === 0) return <p className="dim">{t('hof.empty')}</p>;
  return (
    <table className="data" data-testid="hall-of-fame">
      <thead>
        <tr>
          <th className="n">{t('hof.rank')}</th>
          <th>{t('hof.player')}</th>
          <th className="n">{t('hof.seasons')}</th>
          <th className="n">{t('stats.apps')}</th>
          <th className="n">{t('stats.goals')}</th>
          <th className="n">{t('hof.caps')}</th>
          <th className="n">{t('hof.honours')}</th>
          <th className="n">{t('hof.legacy')}</th>
        </tr>
      </thead>
      <tbody>
        {entries.map((e, i) => (
          <tr key={e.career_id} className={e.career_id === highlight ? 'mine' : ''}>
            <td className="n">{i + 1}</td>
            <td>
              {e.name}
              <div className="dim" style={{ fontSize: 'var(--fs-xs)' }}>
                {t(`position_short.${e.position}`)} ·{' '}
                {e.clubs.length > 3
                  ? t('hof.clubs_short', {
                      first: e.clubs[0],
                      last: e.clubs[e.clubs.length - 1],
                      count: e.clubs.length,
                    })
                  : e.clubs.join(' → ')}
              </div>
            </td>
            <td className="n">{e.seasons}</td>
            <td className="n">{e.appearances}</td>
            <td className="n">{e.goals}</td>
            <td className="n">{e.caps}</td>
            <td className="n">{e.honours}</td>
            <td className="n">
              <strong>{num(e.legacy, 1)}</strong>
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/** Loads the Hall of Fame from the save store. */
export function useHallOfFame(): HallOfFameEntry[] | null {
  const { send } = useGame();
  const [entries, setEntries] = useState<HallOfFameEntry[] | null>(null);
  useEffect(() => {
    let live = true;
    void send({ type: 'list_hall_of_fame' }).then((r) => {
      if (live) setEntries(r?.hall_of_fame ?? []);
    });
    return () => {
      live = false;
    };
  }, [send]);
  return entries;
}

export function HallOfFamePage() {
  const { t } = useI18n();
  const entries = useHallOfFame();
  return (
    <section className="panel">
      <h3>{t('hof.title')}</h3>
      {entries && <HallOfFameTable entries={entries} />}
    </section>
  );
}

export function RetiredScreen({ view, onExit }: { view: GameView; onExit: () => void }) {
  const { t } = useI18n();
  const entries = useHallOfFame();
  const me = view.protagonist;
  useEffect(() => sound.play('fanfare'), []);
  const titleRef = useRef<HTMLHeadingElement>(null);
  useFocusOnMount(titleRef, { onlyIfLost: true });
  const mine = entries?.find(
    (e) =>
      e.name === `${me.first_name} ${me.last_name}` && e.retired_season === view.biography.retired_season,
  );
  return (
    <main className="content" style={{ maxWidth: 1180, margin: '0 auto' }} data-testid="retired">
      <div className="page-head">
        <div>
          <h1 ref={titleRef} tabIndex={-1}>
            {t('retired.title')}
          </h1>
          <p className="dim">
            {t('retired.subtitle', { name: `${me.first_name} ${me.last_name}`, age: me.age })}
          </p>
        </div>
        <button className="btn" onClick={onExit} data-testid="retired-exit">
          {t('retired.back')}
        </button>
      </div>
      <Illustration
        scene="celebrate"
        shirt={view.club.primary_color}
        label={t('ill.celebrate')}
        banner
        maxWidth={1180}
      />
      <div className="grid-2" style={{ marginTop: 24 }}>
        <BiographyPanel view={view} />
        <section className="panel">
          <h3>{t('hof.title')}</h3>
          {entries && <HallOfFameTable entries={entries} highlight={mine?.career_id} />}
        </section>
      </div>
    </main>
  );
}

export function PositionChangePanel({ view }: { view: GameView }) {
  const { t, num } = useI18n();
  const { send, busy } = useGame();
  const options = view.position_options.filter((o) => o.allowed);
  const [pick, setPick] = useState<Position | ''>('');
  if (!['week', 'season_end'].includes(view.phase) || options.length === 0) return null;
  return (
    <section className="panel stack" data-testid="position-change">
      <h3>{t('position_change.title')}</h3>
      <p className="dim" style={{ fontSize: 'var(--fs-s)' }}>
        {t('position_change.help')}
      </p>
      <div style={{ display: 'flex', gap: 12, alignItems: 'end', flexWrap: 'wrap' }}>
        <select
          value={pick}
          onChange={(e) => setPick(e.target.value as Position)}
          aria-label={t('position_change.title')}
        >
          <option value="">—</option>
          {options.map((o) => (
            <option key={o.position} value={o.position}>
              {t('position_change.ability', {
                position: t(`position.${o.position}`),
                ability: num(o.ability),
              })}
            </option>
          ))}
        </select>
        <button
          className="btn"
          disabled={busy || pick === ''}
          onClick={() => pick !== '' && void send({ type: 'change_position', position: pick })}
        >
          {t('position_change.button')}
        </button>
      </div>
    </section>
  );
}

export function RetirePanel({ view }: { view: GameView }) {
  const { t } = useI18n();
  const { send, busy } = useGame();
  const [confirm, setConfirm] = useState(false);
  const r = view.retirement;
  if (!r.can_retire) return null;
  return (
    <section className="panel offers-callout" data-testid="retire-panel">
      <p>
        {r.forced
          ? t('retire.forced', { max: r.max_age })
          : t('retire.help', { min: r.min_age, max: r.max_age })}
      </p>
      {confirm || r.forced ? (
        <button
          className="btn btn-primary"
          disabled={busy}
          onClick={() => void send({ type: 'retire' })}
          data-testid="retire-confirm"
        >
          {t('retire.confirm')}
        </button>
      ) : (
        <button className="btn" onClick={() => setConfirm(true)} data-testid="retire">
          {t('retire.button')}
        </button>
      )}
    </section>
  );
}
