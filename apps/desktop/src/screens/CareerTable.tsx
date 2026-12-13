import { useState } from 'react';
import type { CareerTable, CareerTableRow, MatchRecordEntry } from '@fl/game-contracts';
import { useI18n } from '../i18n';

type SortKey =
  'season' | 'age' | 'club' | 'competition' | 'apps' | 'starts' | 'goals' | 'assists' | 'rating' | 'position';

const COLUMNS: { key: SortKey; numeric: boolean }[] = [
  { key: 'season', numeric: true },
  { key: 'age', numeric: true },
  { key: 'club', numeric: false },
  { key: 'competition', numeric: false },
  { key: 'apps', numeric: true },
  { key: 'starts', numeric: true },
  { key: 'goals', numeric: true },
  { key: 'assists', numeric: true },
  { key: 'rating', numeric: true },
  { key: 'position', numeric: true },
];

/** Display-only sort value: no game rule, the engine provides every figure. */
function sortValue(
  r: CareerTableRow,
  k: SortKey,
  competition: (r: CareerTableRow) => string,
): number | string {
  switch (k) {
    case 'season':
      return r.season;
    case 'age':
      return r.age;
    case 'club':
      return r.club_name;
    case 'competition':
      return competition(r);
    case 'apps':
      return r.appearances;
    case 'starts':
      return r.starts;
    case 'goals':
      return r.goals;
    case 'assists':
      return r.assists;
    case 'rating':
      return r.avg_rating ?? -1;
    case 'position':
      return r.league_position;
  }
}

export function CareerTab({ table }: { table: CareerTable }) {
  const { t, num } = useI18n();
  const [sort, setSort] = useState<{ key: SortKey; dir: 'asc' | 'desc' }>({ key: 'season', dir: 'asc' });
  if (table.rows.length === 0) {
    return (
      <section className="panel" data-testid="career-table-empty">
        <h3>{t('career_table.title')}</h3>
        <p className="empty">{t('career_table.empty')}</p>
      </section>
    );
  }
  const competition = (r: CareerTableRow) => t(r.competition_key, { age: r.competition_age });
  const rating = (v: number | null) => (v == null ? t('career_table.no_rating') : num(v, 2));
  const rows = [...table.rows].sort((a, b) => {
    const x = sortValue(a, sort.key, competition);
    const y = sortValue(b, sort.key, competition);
    const c = typeof x === 'string' ? x.localeCompare(y as string) : x - (y as number);
    return sort.dir === 'asc' ? c : -c;
  });
  const toggle = (key: SortKey) =>
    setSort((s) => ({ key, dir: s.key === key && s.dir === 'asc' ? 'desc' : 'asc' }));
  const entry = (e: MatchRecordEntry | null, digits: number) =>
    e
      ? t('career_table.record_value', {
          value: num(e.value, digits),
          opponent: e.opponent,
          season: e.season,
        })
      : t('career_table.no_record');
  const mr = table.match_records;
  const bestValue = (b: NonNullable<CareerTable['best_season_goals']>) =>
    t('career_table.best_season_value', {
      season: b.season,
      club: b.club_name,
      goals: b.goals,
      rating: rating(b.avg_rating),
    });
  const records: [string, string][] = [
    [
      'career_table.best_season_goals',
      table.best_season_goals ? bestValue(table.best_season_goals) : t('career_table.no_record'),
    ],
    [
      'career_table.best_season_rating',
      table.best_season_rating ? bestValue(table.best_season_rating) : t('career_table.no_record'),
    ],
    ['career_table.record_goals', entry(mr.most_goals, 0)],
    ['career_table.record_assists', entry(mr.most_assists, 0)],
    ['career_table.record_rating', entry(mr.best_rating, 1)],
  ];
  return (
    <div className="stack">
      <section className="panel" aria-labelledby="career-table-title">
        <h3 id="career-table-title">{t('career_table.title')}</h3>
        <div style={{ overflowX: 'auto' }} tabIndex={0} role="region" aria-labelledby="career-table-title">
          <table className="data" data-testid="career-table">
            <caption className="sr-only">{t('career_table.caption')}</caption>
            <thead>
              <tr>
                {COLUMNS.map((c) => {
                  const active = sort.key === c.key;
                  const label = t(`career_table.col.${c.key}`);
                  return (
                    <th
                      key={c.key}
                      scope="col"
                      className={c.numeric ? 'n' : undefined}
                      aria-sort={active ? (sort.dir === 'asc' ? 'ascending' : 'descending') : 'none'}
                    >
                      <button
                        type="button"
                        className="btn-link"
                        onClick={() => toggle(c.key)}
                        aria-label={`${t('career_table.sort_by', { column: label })}${
                          active
                            ? `, ${t(sort.dir === 'asc' ? 'career_table.sorted_asc' : 'career_table.sorted_desc')}`
                            : ''
                        }`}
                      >
                        {label}
                        {active ? (sort.dir === 'asc' ? ' ▲' : ' ▼') : ''}
                      </button>
                    </th>
                  );
                })}
              </tr>
            </thead>
            <tbody>
              {rows.map((r) => (
                <tr key={r.season} data-testid="career-row">
                  <th scope="row" className="n">
                    {r.season}
                  </th>
                  <td className="n">{r.age}</td>
                  <td>{r.club_name}</td>
                  <td>{competition(r)}</td>
                  <td className="n">{r.appearances}</td>
                  <td className="n">{r.starts}</td>
                  <td className="n">{r.goals}</td>
                  <td className="n">{r.assists}</td>
                  <td className="n">{rating(r.avg_rating)}</td>
                  <td className="n">{r.league_position}</td>
                </tr>
              ))}
            </tbody>
            <tfoot>
              {table.club_totals.map((c) => (
                <tr key={c.club_name} data-testid="club-total">
                  <th scope="row" colSpan={4}>
                    {t('career_table.total_club', { club: c.club_name, seasons: c.seasons })}
                  </th>
                  <td className="n">{c.appearances}</td>
                  <td className="n">{c.starts}</td>
                  <td className="n">{c.goals}</td>
                  <td className="n">{c.assists}</td>
                  <td className="n">{rating(c.avg_rating)}</td>
                  <td></td>
                </tr>
              ))}
              {table.total ? (
                <tr data-testid="career-total" className="mine">
                  <th scope="row" colSpan={4}>
                    {t('career_table.total', { seasons: table.total.seasons })}
                  </th>
                  <td className="n">{table.total.appearances}</td>
                  <td className="n">{table.total.starts}</td>
                  <td className="n">{table.total.goals}</td>
                  <td className="n">{table.total.assists}</td>
                  <td className="n">{rating(table.total.avg_rating)}</td>
                  <td></td>
                </tr>
              ) : null}
            </tfoot>
          </table>
        </div>
      </section>
      <section className="panel" aria-labelledby="career-records" data-testid="career-records">
        <h3 id="career-records">{t('career_table.records')}</h3>
        <dl
          style={{
            margin: 0,
            display: 'grid',
            gap: '10px 24px',
            gridTemplateColumns: 'repeat(auto-fit, minmax(240px, 1fr))',
          }}
        >
          {records.map(([k, v]) => (
            <div key={k}>
              <dt className="dim" style={{ fontSize: 'var(--fs-xs)' }}>
                {t(k)}
              </dt>
              <dd style={{ margin: 0, fontWeight: 600 }}>{v}</dd>
            </div>
          ))}
        </dl>
      </section>
    </div>
  );
}
