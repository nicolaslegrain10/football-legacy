import { useEffect, useState } from 'react';
import { DEFAULT_KEYMAP, type Control, type KeyMap } from '@fl/qte';
import type {
  Attr,
  AttrGroup,
  Difficulty,
  GameView,
  Involvement,
  ProgressPoint,
  SeasonStats,
  Settings,
} from '@fl/game-contracts';
import { useGame } from '../engine/store';
import { exportSaveAs } from '../engine/client';
import { sound } from '../audio/sound';
import { BiographyPanel, PositionChangePanel } from './Legacy';
import { useI18n, type Lang } from '../i18n';
import { clubById, Crest, Meter, signed } from '../ui/components';
import { LeagueTable } from './MatchDay';
import { CareerTab } from './CareerTable';

const GROUPS: Record<AttrGroup, Attr[]> = {
  technical: [
    'ball_control',
    'dribbling',
    'short_passing',
    'long_passing',
    'crossing',
    'finishing',
    'long_shots',
    'heading',
    'tackling',
    'interceptions',
    'free_kicks',
    'penalties',
    'technique',
  ],
  physical: [
    'acceleration',
    'speed',
    'stamina',
    'agility',
    'balance',
    'coordination',
    'reactions',
    'strength',
  ],
  mental: [
    'vision',
    'anticipation',
    'positioning',
    'concentration',
    'composure',
    'determination',
    'leadership',
    'teamwork',
    'creativity',
    'consistency',
    'adaptability',
    'professionalism',
    'pressure_handling',
  ],
  goalkeeping: [
    'gk_reflexes',
    'gk_handling',
    'gk_positioning',
    'gk_rushing_out',
    'gk_distribution',
    'gk_one_on_one',
    'gk_reading',
  ],
};

function Stars({ low, high }: { low: number; high: number }) {
  const { num } = useI18n();
  const f = (v: number) => num(v, Number.isInteger(v) ? 0 : 1);
  return (
    <span className="num" style={{ fontSize: 'var(--fs-xl)' }} aria-label={`${low}–${high} / 5`}>
      {low === high ? f(low) : `${f(low)}–${f(high)}`} / 5
    </span>
  );
}

function StatsLine({ s }: { s: SeasonStats }) {
  const { t, num } = useI18n();
  const items: [string, string][] = [
    ['stats.apps', `${s.appearances}`],
    ['stats.starts', `${s.starts}`],
    ['stats.minutes', `${s.minutes}`],
    ['stats.goals', `${s.goals}`],
    ['stats.assists', `${s.assists}`],
    ['stats.xg', num(s.xg, 1)],
    ['stats.rating', s.appearances ? num(s.rating_sum / s.appearances, 2) : '–'],
  ];
  return (
    <div style={{ display: 'flex', flexWrap: 'wrap', gap: '8px 28px' }}>
      {items.map(([k, v]) => (
        <div key={k}>
          <div className="num" style={{ fontSize: 'var(--fs-xl)', fontWeight: 700 }}>
            {v}
          </div>
          <div className="dim" style={{ fontSize: 'var(--fs-xs)' }}>
            {t(k)}
          </div>
        </div>
      ))}
    </div>
  );
}

/** Single-series line chart (one series: no legend, the heading names it). */
function LineChart({
  values,
  labels,
  height = 200,
  digits = 1,
}: {
  values: number[];
  labels: string[];
  height?: number;
  digits?: number;
}) {
  const { num } = useI18n();
  const [hover, setHover] = useState<number | null>(null);
  if (values.length < 2) return null;
  const w = 600;
  const pad = { l: 40, r: 12, t: 24, b: 18 };
  const lo = Math.floor(Math.min(...values) - 1);
  const hi = Math.ceil(Math.max(...values) + 1);
  const x = (i: number) => pad.l + (i / (values.length - 1)) * (w - pad.l - pad.r);
  const y = (v: number) => pad.t + (1 - (v - lo) / (hi - lo || 1)) * (height - pad.t - pad.b);
  const d = values.map((v, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)},${y(v).toFixed(1)}`).join(' ');
  const ticks = [lo, Math.round((lo + hi) / 2), hi];
  return (
    <svg
      viewBox={`0 0 ${w} ${height}`}
      width="100%"
      role="img"
      aria-label={labels.join(', ')}
      onMouseLeave={() => setHover(null)}
    >
      {ticks.map((t) => (
        <g key={t}>
          <line x1={pad.l} x2={w - pad.r} y1={y(t)} y2={y(t)} stroke="var(--line)" />
          <text x={pad.l - 6} y={y(t) + 4} textAnchor="end" fontSize="14" fill="var(--chalk-faint)">
            {t}
          </text>
        </g>
      ))}
      <path
        d={d}
        fill="none"
        stroke="var(--flood)"
        strokeWidth="2"
        strokeLinejoin="round"
        strokeLinecap="round"
      />
      {values.map((v, i) => (
        <rect
          key={i}
          x={x(i) - w / values.length / 2}
          y={0}
          width={w / values.length}
          height={height}
          fill="transparent"
          onMouseEnter={() => setHover(i)}
        />
      ))}
      {hover != null && (
        <g pointerEvents="none">
          <line x1={x(hover)} x2={x(hover)} y1={pad.t} y2={height - pad.b} stroke="var(--line-strong)" />
          <circle
            cx={x(hover)}
            cy={y(values[hover]!)}
            r="4"
            fill="var(--flood)"
            stroke="var(--turf)"
            strokeWidth="2"
          />
          <text x={Math.min(x(hover) + 8, w - 230)} y={pad.t - 6} fontSize="12" fill="var(--chalk)">
            {labels[hover]} : {num(values[hover]!, digits)}
          </text>
        </g>
      )}
      <text
        x={x(values.length - 1)}
        y={y(values[values.length - 1]!) - 8}
        textAnchor="end"
        fontSize="12"
        fill="var(--chalk)"
      >
        {num(values[values.length - 1]!, digits)}
      </text>
    </svg>
  );
}

function ProgressPanel({ points }: { points: ProgressPoint[] }) {
  const { t, num, lang } = useI18n();
  if (points.length < 2) return <p className="dim">{t('progress.empty')}</p>;
  const labels = points.map((p) => t('common.season_week', { season: p.season, week: p.week }));
  const attrs = Object.keys(points[points.length - 1]!.attributes) as Attr[];
  const first = points[0]!;
  const last = points[points.length - 1]!;
  return (
    <div className="stack">
      <LineChart values={points.map((p) => p.overall)} labels={labels} />
      <div className="attr-list">
        {attrs.map((a) => {
          const from = first.attributes[a] ?? 0;
          const to = last.attributes[a] ?? 0;
          return (
            <div className="attr" key={a}>
              <span>{t(`attr.${a}`)}</span>
              <span className="num">
                {num(from, 1)} → {num(to, 1)}{' '}
                <span className={to >= from ? 'delta-up' : 'delta-down'}>({signed(to - from, 1, lang)})</span>
              </span>
            </div>
          );
        })}
      </div>
      <details>
        <summary className="dim" style={{ cursor: 'pointer' }}>
          {t('progress.table')}
        </summary>
        <table className="data" style={{ marginTop: 8 }}>
          <thead>
            <tr>
              <th></th>
              <th className="n">{t('player.overall')}</th>
              <th className="n">{t('state.form')}</th>
            </tr>
          </thead>
          <tbody>
            {[...points].reverse().map((p, i) => (
              <tr key={i}>
                <td>{t('common.season_week', { season: p.season, week: p.week })}</td>
                <td className="n">{num(p.overall, 1)}</td>
                <td className="n">{num(p.form)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </details>
    </div>
  );
}

export function PlayerPage({ view }: { view: GameView }) {
  const { t, num } = useI18n();
  const me = view.protagonist;
  const [tab, setTab] = useState<'profile' | 'career'>('profile');
  const last = new Map((view.last_training?.deltas ?? []).map((d) => [d.attr, d.delta]));
  const groups: AttrGroup[] =
    me.position === 'gk'
      ? ['goalkeeping', 'technical', 'physical', 'mental']
      : ['technical', 'physical', 'mental'];
  return (
    <>
      <div className="page-head">
        <div>
          <h1>
            {me.first_name} {me.last_name}
          </h1>
          <p className="dim">
            {t(`position.${me.position}`)}
            {me.secondary_position ? ` / ${t(`position.${me.secondary_position}`)}` : ''},{' '}
            {t(`archetype.${me.archetype}`)}, {t('common.age', { age: me.age })},{' '}
            {t(`country.${me.nationality}`)}
          </p>
        </div>
        <div style={{ textAlign: 'right' }}>
          <div className="dim" style={{ fontSize: 'var(--fs-s)' }}>
            {t('player.overall')}
          </div>
          <div
            className="num"
            style={{ fontSize: 'var(--fs-3xl)', fontWeight: 700, lineHeight: 1 }}
            data-testid="overall"
          >
            {num(me.overall, 1)}
          </div>
        </div>
      </div>
      <div className="tabs" role="tablist" aria-label={t('career_table.tabs')}>
        {(['profile', 'career'] as const).map((k) => (
          <button
            key={k}
            type="button"
            role="tab"
            id={`player-tab-${k}`}
            aria-selected={tab === k}
            aria-controls="player-tabpanel"
            className={tab === k ? 'tab active' : 'tab'}
            data-testid={`player-tab-${k}`}
            onClick={() => setTab(k)}
          >
            {t(`career_table.tab_${k}`)}
          </button>
        ))}
      </div>
      <div id="player-tabpanel" role="tabpanel" aria-labelledby={`player-tab-${tab}`}>
        {tab === 'career' ? (
          <CareerTab table={view.career_table} />
        ) : (
          <div className="grid-2">
            <section className="panel" aria-labelledby="attrs">
              <h3 id="attrs">{t('player.attributes')}</h3>
              <div className="stack">
                {groups.map((g) => (
                  <div key={g}>
                    <div className="dim" style={{ marginBottom: 4 }}>
                      {t(`attr_group.${g}`)}
                    </div>
                    <div className="attr-list">
                      {GROUPS[g].map((a) => {
                        const v = me.attributes[a] ?? 0;
                        const d = last.get(a);
                        return (
                          <div className="attr" key={a}>
                            <span>{t(`attr.${a}`)}</span>
                            <span>
                              {d ? (
                                <span
                                  className="delta-up num"
                                  style={{ marginRight: 8, fontSize: 'var(--fs-s)' }}
                                >
                                  ▲
                                </span>
                              ) : null}
                              <span className="val">{Math.floor(v)}</span>
                            </span>
                          </div>
                        );
                      })}
                    </div>
                  </div>
                ))}
              </div>
            </section>
            <div className="stack">
              <section className="panel" data-testid="progress">
                <h3>{t('progress.title')}</h3>
                <ProgressPanel points={view.progress} />
              </section>
              <section className="panel">
                <h3>{t('player.potential')}</h3>
                <Stars low={me.potential.low} high={me.potential.high} />
                <p className="dim" style={{ fontSize: 'var(--fs-s)', marginTop: 8 }}>
                  {t('player.potential_help')}
                </p>
              </section>
              <section className="panel">
                <h3>{t('player.season')}</h3>
                <StatsLine s={me.season} />
                <h3 style={{ marginTop: 20 }}>{t('player.career')}</h3>
                <StatsLine s={me.career} />
              </section>
              <NationalTeamPanel view={view} />
              <PositionChangePanel view={view} />
              <section className="panel">
                <h3>{t('player.personal')}</h3>
                <div className="meters">
                  <Meter label={t('state.confidence')} value={me.state.confidence} />
                  <Meter label={t('state.motivation')} value={me.state.motivation} />
                  <Meter label={t('state.cohesion')} value={me.state.cohesion} />
                  <Meter label={t('state.reputation_local')} value={me.state.reputation_local} />
                </div>
              </section>
            </div>
          </div>
        )}
      </div>
    </>
  );
}

function NationalTeamPanel({ view }: { view: GameView }) {
  const { t } = useI18n();
  const intl = view.international;
  return (
    <section className="panel stack" data-testid="national-team">
      <h3>{t('intl.title')}</h3>
      {intl.nation_name == null ? (
        <p className="dim">{t('intl.no_nation')}</p>
      ) : (
        <>
          <p>
            <strong>{intl.nation_name}</strong>
            <span className="dim">
              {' '}
              ·{' '}
              {intl.in_contention
                ? t('intl.in_contention', { week: intl.window_week })
                : t('intl.not_in_contention', { week: intl.window_week })}
            </span>
          </p>
          {intl.youth_totals.appearances > 0 && (
            <div>
              <div className="dim">{t('intl.youth')}</div>
              <StatsLine s={intl.youth_totals} />
            </div>
          )}
          {intl.totals.appearances > 0 && (
            <div>
              <div className="dim">{t('intl.senior')}</div>
              <StatsLine s={intl.totals} />
            </div>
          )}
          {intl.history.some((h) => h.nation_played) && (
            <div>
              <div className="dim">{t('intl.history')}</div>
              <ul className="talks" data-testid="tournaments">
                {intl.history
                  .filter((h) => h.nation_played)
                  .slice()
                  .reverse()
                  .map((h) => (
                    <li key={`${h.season}-${h.tournament}`}>
                      {t('common.season_short', { season: h.season })} · {t(h.name_key)} :{' '}
                      {h.stage ? t(`intl.stage.${h.stage}`) : t('intl.stage.none')}
                      {h.called_up
                        ? ` · ${t('intl.played', { apps: h.appearances, goals: h.goals })}`
                        : ` · ${t('intl.not_called')}`}
                      {h.stage !== 'winner' && (
                        <span className="dim"> · {t('intl.winner', { name: h.winner_name })}</span>
                      )}
                    </li>
                  ))}
              </ul>
            </div>
          )}
        </>
      )}
    </section>
  );
}

export function ClubPage({ view }: { view: GameView }) {
  const { t, num } = useI18n();
  return (
    <>
      <div className="page-head">
        <div>
          <h1>
            <Crest club={view.club} />
            {view.club.name}
          </h1>
          <p className="dim">
            {t('club.coach', { name: view.club.coach.name })}, {t(`philosophy.${view.club.coach.philosophy}`)}
          </p>
        </div>
      </div>
      <section className="panel">
        <h3>{t('club.title')}</h3>
        <table className="data">
          <thead>
            <tr>
              <th className="n">#</th>
              <th></th>
              <th>{t('create.position')}</th>
              <th className="n">{t('player.overall')}</th>
              <th className="n">{t('state.form')}</th>
              <th className="n">{t('stats.apps')}</th>
              <th className="n">{t('stats.goals')}</th>
              <th className="n">{t('club.affinity')}</th>
            </tr>
          </thead>
          <tbody>
            {view.squad.map((p) => (
              <tr key={p.id} className={p.is_protagonist ? 'mine' : ''}>
                <td className="n">{p.shirt_number}</td>
                <td>
                  {p.name} {p.is_protagonist && <span className="dim">({t('club.you')})</span>}
                  {!p.available && <span style={{ color: 'var(--loss)' }}> +</span>}
                </td>
                <td>{t(`position_short.${p.position}`)}</td>
                <td className="n">{num(p.overall)}</td>
                <td className="n">{num(p.form)}</td>
                <td className="n">{p.season.appearances}</td>
                <td className="n">{p.season.goals}</td>
                <td className="n">
                  {p.affinity == null ? '' : p.affinity > 0 ? `+${p.affinity}` : p.affinity}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
    </>
  );
}

export function LeaguePage({ view }: { view: GameView }) {
  const { t } = useI18n();
  const weeks = [...new Set(view.league.fixtures.map((f) => f.week))].sort((a, b) => a - b);
  return (
    <>
      <div className="page-head">
        <h1>{t(view.league.name_key, { age: view.protagonist.age + 1 })}</h1>
      </div>
      <div className="grid-2">
        <div className="stack">
          <section className="panel">
            <h3>{t('league.title')}</h3>
            <LeagueTable
              view={view}
              rows={view.league.table}
              promoted={view.league.promoted}
              relegated={view.league.relegated}
            />
            {view.league.tier > 0 && (view.league.promoted > 0 || view.league.relegated > 0) && (
              <p className="dim zones-legend">
                {view.league.promoted > 0 && <span className="zone-up-key">{t('league.zone-up')}</span>}
                {view.league.relegated > 0 && <span className="zone-down-key">{t('league.zone-down')}</span>}
              </p>
            )}
          </section>
          {view.other_leagues.map((l) => (
            <details
              className="panel"
              key={l.name_key}
              data-testid={l.country === view.league.country ? `division-${l.tier}` : `abroad-${l.country}`}
            >
              <summary>
                <h3 style={{ display: 'inline' }}>{t(l.name_key)}</h3>
                {l.country !== view.league.country && (
                  <span className="dim"> · {t(`country.${l.country}`)}</span>
                )}
              </summary>
              <LeagueTable view={view} rows={l.table} promoted={l.promoted} relegated={l.relegated} />
            </details>
          ))}
        </div>
        <section className="panel">
          <h3>{t('league.fixtures')}</h3>
          {weeks.map((w) => (
            <div key={w} style={{ marginBottom: 12 }}>
              <div className="dim" style={{ fontSize: 'var(--fs-s)' }}>
                {t('league.week', { week: w })}
              </div>
              {view.league.fixtures
                .filter((f) => f.week === w)
                .map((f) => {
                  const mine = f.home === view.club.id || f.away === view.club.id;
                  return (
                    <div className="attr" key={f.id} style={{ fontWeight: mine ? 600 : 400 }}>
                      <span>
                        {clubById(view, f.home)?.short_name} – {clubById(view, f.away)?.short_name}
                      </span>
                      <span className="num">
                        {f.result ? `${f.result.home_goals} – ${f.result.away_goals}` : ''}
                      </span>
                    </div>
                  );
                })}
            </div>
          ))}
        </section>
      </div>
    </>
  );
}

export function JournalPage({ view }: { view: GameView }) {
  const { t } = useI18n();
  return (
    <>
      <div className="page-head">
        <h1>{t('journal.title')}</h1>
      </div>
      <div style={{ maxWidth: 760, marginBottom: 24 }}>
        <BiographyPanel view={view} />
      </div>
      {view.journal.length === 0 ? (
        <p className="empty">{t('journal.empty')}</p>
      ) : (
        <ol style={{ listStyle: 'none', padding: 0, margin: 0, maxWidth: 760 }} data-testid="journal">
          {view.journal.map((j, i) => (
            <li
              key={i}
              style={{
                display: 'grid',
                gridTemplateColumns: '150px 1fr',
                gap: 16,
                padding: '12px 0',
                borderBottom: '1px solid var(--line)',
              }}
            >
              <span className="dim num">{t('common.season_week', { season: j.season, week: j.week })}</span>
              <span
                style={{
                  fontWeight: j.importance >= 3 ? 600 : 400,
                  fontSize: j.importance >= 3 ? 'var(--fs-l)' : undefined,
                }}
              >
                {t(j.key, j.params)}
              </span>
            </li>
          ))}
        </ol>
      )}
    </>
  );
}

/** Same limits as `crates/persistence` (16 MiB per file, 80-character labels). */
const MAX_IMPORT_BYTES = 16 * 1024 * 1024;
const MAX_LABEL_CHARS = 80;

function fileName(name: string): string {
  return name.replace(/[^\p{L}\p{N} ._-]/gu, '_');
}

function downloadJson(name: string, json: string) {
  const url = URL.createObjectURL(new Blob([json], { type: 'application/json' }));
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  document.body.appendChild(a);
  a.click();
  a.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export function SavesPage({ view, onLoaded }: { view: GameView | null; onLoaded?: () => void }) {
  const { t } = useI18n();
  const { saves, send, busy, notify } = useGame();
  const [label, setLabel] = useState('');
  const canSave = view && view.phase !== 'match';
  return (
    <>
      <div className="page-head">
        <h1>{t('saves.title')}</h1>
      </div>
      {view && (
        <form
          className="panel"
          style={{ display: 'flex', gap: 12, alignItems: 'end', marginBottom: 24 }}
          onSubmit={(e) => {
            e.preventDefault();
            const slot = `slot-${Date.now().toString(36)}`;
            void send({
              type: 'save',
              slot,
              label: Array.from(
                label.trim() ||
                  t('saves.slot_label', {
                    player: `${view.protagonist.first_name} ${view.protagonist.last_name}`,
                    season: view.date.season,
                    week: view.date.week,
                  }),
              )
                .slice(0, MAX_LABEL_CHARS)
                .join(''),
            });
            setLabel('');
          }}
        >
          <label className="field" style={{ flex: 1 }}>
            {t('saves.new_label')}
            <input
              value={label}
              onChange={(e) => setLabel(e.target.value)}
              maxLength={60}
              data-testid="save-label"
            />
          </label>
          <button
            className="btn btn-primary"
            type="submit"
            disabled={!canSave || busy}
            data-testid="save-button"
          >
            {t('saves.save')}
          </button>
          {!canSave && <span className="dim">{t('saves.during_match')}</span>}
        </form>
      )}
      <div style={{ marginBottom: 16 }}>
        <label className="btn" style={{ display: 'inline-block' }}>
          {t('saves.import')}
          <input
            type="file"
            accept="application/json,.json"
            data-testid="import-file"
            style={{ display: 'none' }}
            onChange={async (e) => {
              const file = e.target.files?.[0];
              if (!file) return;
              e.target.value = '';
              // Checked before reading: a huge file is never loaded in memory.
              if (file.size > MAX_IMPORT_BYTES) {
                notify({ kind: 'error', key: 'saves.import_too_large' });
                return;
              }
              const json = await file.text();
              const slot = `import-${Date.now().toString(36)}`;
              const label = Array.from(file.name.replace(/\.json$/i, ''))
                .slice(0, MAX_LABEL_CHARS)
                .join('');
              await send({ type: 'import_save', slot, label, json });
            }}
          />
        </label>
      </div>
      {saves.length === 0 ? (
        <p className="empty">{t('saves.empty')}</p>
      ) : (
        <table className="data" data-testid="saves-table">
          <tbody>
            {saves.map((s) => (
              <tr key={s.slot}>
                <td>
                  <strong>{s.label}</strong>
                  <div className="dim" style={{ fontSize: 'var(--fs-xs)' }}>
                    {t('saves.slot_label', { player: s.player_name, season: s.season, week: s.week })},{' '}
                    {s.saved_at}
                  </div>
                </td>
                <td>
                  {!s.compatible && <span style={{ color: 'var(--loss)' }}>{t('saves.incompatible')}</span>}
                </td>
                <td style={{ textAlign: 'right', whiteSpace: 'nowrap' }}>
                  <button
                    className="btn"
                    disabled={busy || !s.compatible}
                    onClick={async () => {
                      if (await send({ type: 'load', slot: s.slot })) onLoaded?.();
                    }}
                    data-testid={`load-${s.slot}`}
                  >
                    {t('saves.load')}
                  </button>{' '}
                  <button
                    className="btn btn-quiet"
                    disabled={busy}
                    onClick={async () => {
                      const name = fileName(`${s.label || s.slot}.json`);
                      try {
                        const path = await exportSaveAs(s.slot, name);
                        if (path) notify({ kind: 'info', key: 'notice.exported_to', params: { path } });
                        if (path !== undefined) return;
                      } catch (e) {
                        notify({ kind: 'error', key: 'error.generic', params: { message: String(e) } });
                        return;
                      }
                      const r = await send({ type: 'export_save', slot: s.slot });
                      if (r?.export) downloadJson(name, r.export);
                    }}
                    data-testid={`export-${s.slot}`}
                  >
                    {t('saves.export')}
                  </button>{' '}
                  <button
                    className="btn btn-quiet"
                    disabled={busy}
                    onClick={async () => {
                      if (await send({ type: 'restore_backup', slot: s.slot })) onLoaded?.();
                    }}
                  >
                    {t('saves.restore_backup')}
                  </button>{' '}
                  <button
                    className="btn btn-quiet"
                    disabled={busy}
                    onClick={() => {
                      if (window.confirm(t('saves.delete_confirm', { label: s.label })))
                        void send({ type: 'delete_save', slot: s.slot });
                    }}
                  >
                    {t('saves.delete')}
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </>
  );
}

export interface UiPrefs {
  lang: Lang;
  reducedMotion: boolean;
  keymap: KeyMap;
  /** Lot 15: sound, text size and contrast (display preferences only). */
  volume: number;
  muted: boolean;
  textScale: number;
  highContrast: boolean;
}

function KeyRemap({ prefs, setPrefs }: { prefs: UiPrefs; setPrefs: (p: UiPrefs) => void }) {
  const { t } = useI18n();
  const [waiting, setWaiting] = useState<Control | null>(null);
  useEffect(() => {
    if (!waiting) return;
    const onKey = (e: KeyboardEvent) => {
      e.preventDefault();
      if (e.code !== 'Escape') {
        // Primary key replaced; the default alternatives are kept, minus duplicates.
        const keymap = { ...prefs.keymap } as KeyMap;
        for (const c of Object.keys(keymap) as Control[]) keymap[c] = keymap[c].filter((k) => k !== e.code);
        keymap[waiting] = [e.code, ...DEFAULT_KEYMAP[waiting].filter((k) => k !== e.code)];
        setPrefs({ ...prefs, keymap });
      }
      setWaiting(null);
    };
    window.addEventListener('keydown', onKey, { once: true });
    return () => window.removeEventListener('keydown', onKey);
  }, [waiting, prefs, setPrefs]);
  return (
    <div className="stack" style={{ gap: 4 }}>
      {(Object.keys(prefs.keymap) as Control[]).map((c) => (
        <div className="attr" key={c}>
          <span>{t(`control.${c}`)}</span>
          <span>
            <span className="num" style={{ marginRight: 12 }}>
              {prefs.keymap[c].slice(0, 3).join(', ')}
            </span>
            <button className="btn btn-quiet" onClick={() => setWaiting(c)} data-testid={`remap-${c}`}>
              {waiting === c ? t('settings.remap_press') : t('settings.remap')}
            </button>
          </span>
        </div>
      ))}
      <div>
        <button className="btn btn-quiet" onClick={() => setPrefs({ ...prefs, keymap: DEFAULT_KEYMAP })}>
          {t('settings.remap_reset')}
        </button>
      </div>
    </div>
  );
}

export function SettingsPage({
  view,
  prefs,
  setPrefs,
}: {
  view: GameView | null;
  prefs: UiPrefs;
  setPrefs: (p: UiPrefs) => void;
}) {
  const { t } = useI18n();
  const { send } = useGame();
  const s = view?.settings;
  const update = (patch: Partial<Settings>) =>
    s && void send({ type: 'update_settings', settings: { ...s, ...patch } });
  return (
    <>
      <div className="page-head">
        <h1>{t('settings.title')}</h1>
      </div>
      <div className="grid-2">
        <section className="panel stack">
          <label className="field">
            {t('settings.language')}
            <select
              value={prefs.lang}
              onChange={(e) => setPrefs({ ...prefs, lang: e.target.value as Lang })}
              data-testid="language"
            >
              <option value="fr">Français</option>
              <option value="en">English</option>
            </select>
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={prefs.reducedMotion}
              onChange={(e) => setPrefs({ ...prefs, reducedMotion: e.target.checked })}
            />
            {t('settings.reduced_motion')}
          </label>
          {s && (
            <label className="field">
              {t('settings.replay_speed')}
              <select
                value={s.replay_speed}
                onChange={(e) => update({ replay_speed: e.target.value as Settings['replay_speed'] })}
                data-testid="replay-speed"
              >
                {(['slow', 'normal', 'fast'] as const).map((v) => (
                  <option key={v} value={v}>
                    {t(`settings.replay_speed.${v}`)}
                  </option>
                ))}
              </select>
            </label>
          )}
          <label className="field">
            {t('settings.text_size')}
            <select
              value={prefs.textScale}
              onChange={(e) => setPrefs({ ...prefs, textScale: Number(e.target.value) })}
              data-testid="text-size"
            >
              {[1, 1.15, 1.3].map((v) => (
                <option key={v} value={v}>
                  {t(`settings.text_size.${Math.round(v * 100)}`)}
                </option>
              ))}
            </select>
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={prefs.highContrast}
              onChange={(e) => setPrefs({ ...prefs, highContrast: e.target.checked })}
              data-testid="high-contrast"
            />
            {t('settings.high_contrast')}
          </label>
          <div className="stack" style={{ gap: 8 }}>
            <label className="field">
              {t('settings.volume', { value: Math.round(prefs.volume * 100) })}
              <input
                type="range"
                min={0}
                max={100}
                step={5}
                value={Math.round(prefs.volume * 100)}
                onChange={(e) => setPrefs({ ...prefs, volume: Number(e.target.value) / 100 })}
                data-testid="volume"
              />
            </label>
            <label className="check">
              <input
                type="checkbox"
                checked={prefs.muted}
                onChange={(e) => setPrefs({ ...prefs, muted: e.target.checked })}
                data-testid="mute"
              />
              {t('settings.mute')}
            </label>
            <div>
              <button className="btn btn-quiet" onClick={() => sound.play('goal_for')}>
                {t('settings.test_sound')}
              </button>
            </div>
          </div>
          <div>
            <h3>{t('settings.controls')}</h3>
            <p className="dim" style={{ marginBottom: 8 }}>
              {t('settings.controls_help')}
            </p>
            <KeyRemap prefs={prefs} setPrefs={setPrefs} />
          </div>
        </section>
        {s && (
          <section className="panel stack">
            <label className="field">
              {t('settings.difficulty')}
              <select
                value={s.difficulty}
                onChange={(e) => update({ difficulty: e.target.value as Difficulty })}
              >
                {(['narrative', 'accessible', 'standard', 'simulation', 'expert'] as Difficulty[]).map(
                  (d) => (
                    <option key={d} value={d}>
                      {t(`difficulty.${d}`)}
                    </option>
                  ),
                )}
              </select>
            </label>
            <label className="field">
              {t('settings.involvement')}
              <select
                value={s.involvement}
                onChange={(e) => update({ involvement: e.target.value as Involvement })}
              >
                {(['low', 'normal', 'high'] as Involvement[]).map((d) => (
                  <option key={d} value={d}>
                    {t(`involvement.${d}`)}
                  </option>
                ))}
              </select>
              <span className="faint" style={{ fontSize: 'var(--fs-xs)' }}>
                {t('settings.involvement_help')}
              </span>
            </label>
            <label className="check">
              <input
                type="checkbox"
                checked={s.qte_assist}
                onChange={(e) => update({ qte_assist: e.target.checked })}
              />
              {t('settings.qte_assist')}
            </label>
            <label className="check">
              <input
                type="checkbox"
                checked={s.untimed_qte}
                onChange={(e) => update({ untimed_qte: e.target.checked })}
              />
              {t('settings.untimed')}
            </label>
            <label className="check">
              <input
                type="checkbox"
                checked={s.auto_qte}
                onChange={(e) => update({ auto_qte: e.target.checked })}
                data-testid="auto-qte"
              />
              {t('settings.auto_qte')}
            </label>
          </section>
        )}
      </div>
    </>
  );
}
