import { useEffect, useState } from 'react';
import type { GameView, MatchReport, TeamStats } from '@fl/game-contracts';
import { useGame } from '../engine/store';
import { useI18n } from '../i18n';
import { clubById, Crest, Modal, useEventText } from '../ui/components';
import { Illustration } from '../ui/Illustration';
import { RetirePanel } from './Legacy';
import { sound } from '../audio/sound';

export function PreMatch({ view }: { view: GameView }) {
  const { t } = useI18n();
  const { send, busy } = useGame();
  const l = view.lineup;
  const f = view.next_fixture;
  if (!l || !f) return null;
  const meHome = f.home === (view.match_team ?? view.club.id);
  const mine = meHome ? l.home : l.away;
  const bench = meHome ? l.home_bench : l.away_bench;
  const me = view.protagonist.id;
  const status = l.protagonist_starts ? 'lineup.starter' : bench.includes(me) ? 'lineup.bench' : 'lineup.out';
  const home = clubById(view, f.home);
  const away = clubById(view, f.away);
  return (
    <main className="content" style={{ maxWidth: 1100, margin: '0 auto' }}>
      <div className="fixture" style={{ marginBottom: 32 }}>
        <span className="team">
          <Crest club={home} />
          {home?.name}
        </span>
        <span className="dim num" style={{ fontSize: 'var(--fs-xl)' }}>
          {view.match_team != null && view.match_team !== view.club.id
            ? t('intl.friendly')
            : t('league.week', { week: f.week })}
        </span>
        <span className="team away">
          {away?.name}
          <Crest club={away} />
        </span>
      </div>
      <div className="grid-2">
        <section className="panel" aria-labelledby="lu">
          <h3 id="lu">{t('lineup.title')}</h3>
          <ol style={{ margin: 0, paddingLeft: 22, columns: 2 }}>
            {mine.map((id) => (
              <li
                key={id}
                style={{ fontWeight: id === me ? 700 : 400, color: id === me ? 'var(--flood)' : undefined }}
              >
                {view.players[id]}
              </li>
            ))}
          </ol>
          <div className="dim" style={{ marginTop: 14, fontSize: 'var(--fs-s)' }}>
            {t('lineup.bench_label')}
          </div>
          <p style={{ fontSize: 'var(--fs-s)' }}>{bench.map((id) => view.players[id]).join(', ')}</p>
        </section>
        <section className="panel stack" aria-labelledby="st">
          <Illustration
            scene="faceoff"
            shirt={(meHome ? home : away)?.primary_color ?? view.club.primary_color}
            rival={(meHome ? away : home)?.primary_color}
            label={t('ill.faceoff')}
          />
          <h3 id="st" data-testid="lineup-status">
            {t(status)}
          </h3>
          <p>{t(l.coach_reason_key)}</p>
          <div>
            <button
              className="btn btn-primary"
              disabled={busy}
              onClick={() => void send({ type: 'start_match' })}
              data-testid="kickoff"
              autoFocus
            >
              {t('lineup.kickoff')}
            </button>
          </div>
        </section>
      </div>
    </main>
  );
}

function StatRow({ label, h, a }: { label: string; h: string; a: string }) {
  return (
    <tr>
      <td className="n" style={{ textAlign: 'left' }}>
        {h}
      </td>
      <td style={{ textAlign: 'center' }} className="dim">
        {label}
      </td>
      <td className="n">{a}</td>
    </tr>
  );
}

export function TeamStatsTable({ h, a }: { h: TeamStats; a: TeamStats }) {
  const { t, pct, num } = useI18n();
  const poss = h.possessions + a.possessions || 1;
  const rows: [string, string, string][] = [
    [t('stats.possession'), pct(h.possessions / poss), pct(a.possessions / poss)],
    [t('stats.shots'), `${h.shots}`, `${a.shots}`],
    [t('stats.sot'), `${h.shots_on_target}`, `${a.shots_on_target}`],
    [t('stats.xg'), num(h.xg, 2), num(a.xg, 2)],
    [t('stats.passes'), `${h.passes_completed}`, `${a.passes_completed}`],
    [
      t('stats.pass_acc'),
      pct(h.passes_completed / (h.passes || 1)),
      pct(a.passes_completed / (a.passes || 1)),
    ],
    [t('stats.duels'), `${h.duels_won}`, `${a.duels_won}`],
    [t('stats.corners'), `${h.corners}`, `${a.corners}`],
    [t('stats.fouls'), `${h.fouls}`, `${a.fouls}`],
    [t('stats.cards'), `${h.yellow_cards}`, `${a.yellow_cards}`],
    [t('stats.saves'), `${h.saves}`, `${a.saves}`],
  ];
  return (
    <table className="data">
      <tbody>
        {rows.map(([l, x, y]) => (
          <StatRow key={l} label={l} h={x} a={y} />
        ))}
      </tbody>
    </table>
  );
}

export function PostMatch({ view, report }: { view: GameView; report: MatchReport }) {
  const { t, num } = useI18n();
  const { send, busy } = useGame();
  const text = useEventText();
  const names = view.players as unknown as Record<string, string>;
  const me = report.lines.find((l) => l.player === view.protagonist.id);
  const home = clubById(view, report.home);
  const away = clubById(view, report.away);
  const key = report.events.filter(
    (e) =>
      ['goal', 'penalty_goal', 'red_card', 'penalty_missed', 'big_chance'].includes(e.kind) ||
      (e.by_protagonist && e.kind !== 'interception'),
  );
  return (
    <main className="content" style={{ maxWidth: 1200, margin: '0 auto' }}>
      <div className="page-head">
        <h1>{t('report.title')}</h1>
        <button
          className="btn btn-primary"
          disabled={busy}
          onClick={() => void send({ type: 'finish_match' })}
          data-testid="finish-match"
          autoFocus
        >
          {t('report.continue')}
        </button>
      </div>
      <div className="fixture" style={{ marginBottom: 28 }}>
        <span className="team">
          <Crest club={home} />
          {home?.name}
        </span>
        <span className="score">
          {report.home_goals} – {report.away_goals}
        </span>
        <span className="team away">
          {away?.name}
          <Crest club={away} />
        </span>
      </div>
      <div className="grid-2">
        <div className="stack">
          <section className="panel" aria-labelledby="ym">
            <h3 id="ym">{t('report.your_match')}</h3>
            {!me ? (
              <p className="dim">{t('report.did_not_play')}</p>
            ) : (
              <div
                style={{
                  display: 'grid',
                  gridTemplateColumns: 'auto 1fr',
                  gap: '6px 28px',
                  alignItems: 'center',
                }}
              >
                <div style={{ gridRow: 'span 4' }}>
                  <div className="dim" style={{ fontSize: 'var(--fs-s)' }}>
                    {t('report.rating')}
                  </div>
                  <div
                    className="num"
                    style={{ fontSize: '4.5rem', lineHeight: 1, fontWeight: 700 }}
                    data-testid="my-rating"
                  >
                    {num(me.rating, 1)}
                  </div>
                </div>
                <span>
                  {t('common.minutes', { n: me.minutes })}, {me.goals} {t('stats.goals').toLowerCase()},{' '}
                  {me.assists} {t('stats.assists').toLowerCase()}
                </span>
                <span className="dim">
                  {t('stats.shots')} {me.shots} ({me.shots_on_target}), xG {num(me.xg, 2)}, xA {num(me.xa, 2)}
                </span>
                <span className="dim">
                  {t('stats.passes')} {me.passes_completed}/{me.passes}, {t('stats.duels')} {me.duels_won}/
                  {me.duels}
                </span>
              </div>
            )}
            {report.man_of_the_match != null && (
              <p style={{ marginTop: 14 }}>
                {t('report.motm', { player: view.players[report.man_of_the_match] })}
              </p>
            )}
          </section>
          {report.interventions.length > 0 && (
            <section className="panel" aria-labelledby="ia">
              <h3 id="ia">{t('report.interventions')}</h3>
              {report.interventions.map((r) => (
                <div className="attr" key={r.intervention}>
                  <span>
                    <span className="num faint">{r.minute}'</span> {t(`action.${r.action}`)}
                  </span>
                  <span>{t(`outcome.${r.outcome}`)}</span>
                </div>
              ))}
            </section>
          )}
          <section className="panel" aria-labelledby="tl">
            <h3 id="tl">{t('report.timeline')}</h3>
            {key.map((e, i) => (
              <div className="attr" key={i}>
                <span>
                  <span className="num faint">{e.minute}'</span>{' '}
                  <Crest club={e.side === 'home' ? home : away} />
                  {text(e, names)}
                </span>
              </div>
            ))}
          </section>
        </div>
        <section className="panel" aria-labelledby="ts">
          <h3 id="ts">{t('report.stats')}</h3>
          <TeamStatsTable h={report.home_stats} a={report.away_stats} />
        </section>
      </div>
    </main>
  );
}

export function SeasonEnd({
  view,
  onOffers,
  onSponsors,
}: {
  view: GameView;
  onOffers?: () => void;
  onSponsors?: () => void;
}) {
  const { t, num } = useI18n();
  const { send, busy } = useGame();
  const s = view.season_summary;
  const won = s?.champion === view.club.id;
  const [confirmExpire, setConfirmExpire] = useState(false);
  useEffect(() => {
    if (won) sound.play('fanfare');
  }, [won]);
  if (!s) return null;
  const champion = clubById(view, s.champion);
  const openOffers = view.contract.offers.filter((o) => o.status === 'open').length;
  const openSponsors = view.life.sponsor_offers.filter((o) => o.status === 'open').length;
  // FOO-31: open offers expire when the next season starts; never let one
  // click throw them away. The count is the engine's, no rule is computed here.
  const expiring = openOffers + openSponsors;
  const nextSeason = () => void send({ type: 'start_next_season' });
  return (
    <>
      <div className="page-head">
        <h1>{t('season.title', { season: s.season })}</h1>
        <button
          className={expiring > 0 ? 'btn' : 'btn btn-primary'}
          disabled={busy || view.retirement.forced}
          onClick={() => (expiring > 0 ? setConfirmExpire(true) : nextSeason())}
          data-testid="next-season"
        >
          {t('season.next')}
        </button>
      </div>
      {confirmExpire && expiring > 0 && (
        <Modal labelledBy="expire-title">
          <h2 id="expire-title" data-testid="expire-warning">
            {t('season_end.expire_warning', { count: expiring })}
          </h2>
          {/* "See offers" comes first: the dialog focuses its first button. */}
          <div className="choices" data-testid="expire-confirm">
            <button
              className="btn btn-primary"
              onClick={() => {
                setConfirmExpire(false);
                (openOffers > 0 ? onOffers : onSponsors)?.();
              }}
              data-testid="expire-see-offers"
            >
              {t('season_end.see_offers')}
            </button>
            <button
              className="btn"
              disabled={busy}
              onClick={() => {
                setConfirmExpire(false);
                nextSeason();
              }}
              data-testid="expire-continue"
            >
              {t('season_end.continue_anyway')}
            </button>
          </div>
        </Modal>
      )}
      {openOffers > 0 && (
        <section className="panel offers-callout" data-testid="offers-callout">
          <p style={{ fontSize: 'var(--fs-l)' }}>{t('season_end.offers', { count: openOffers })}</p>
          <button className="btn btn-primary" onClick={onOffers} data-testid="see-offers">
            {t('season_end.see_offers')}
          </button>
        </section>
      )}
      <RetirePanel view={view} />
      {openSponsors > 0 && (
        <section className="panel offers-callout" data-testid="sponsors-callout">
          <p style={{ fontSize: 'var(--fs-l)' }}>{t('season_end.sponsors', { count: openSponsors })}</p>
          <button className="btn" onClick={onSponsors} data-testid="see-sponsors">
            {t('season_end.see_life')}
          </button>
        </section>
      )}
      <div className="grid-2">
        <div className="stack">
          <section className="panel stack">
            <Illustration
              scene={
                s.champion === view.club.id || s.coach_review_key === 'review.excellent' ? 'celebrate' : 'eye'
              }
              shirt={view.club.primary_color}
              label={t(
                s.champion === view.club.id || s.coach_review_key === 'review.excellent'
                  ? 'ill.celebrate'
                  : 'ill.eye',
              )}
            />
            <h3>{t('season.your_season')}</h3>
            <p className="story" style={{ fontSize: 'var(--fs-l)' }}>
              {t(s.coach_review_key)}
            </p>
            <div style={{ display: 'flex', gap: 32 }}>
              {[
                ['stats.apps', s.protagonist.appearances],
                ['stats.goals', s.protagonist.goals],
                ['stats.assists', s.protagonist.assists],
              ].map(([k, v]) => (
                <div key={k as string}>
                  <div className="num" style={{ fontSize: 'var(--fs-3xl)', fontWeight: 700, lineHeight: 1 }}>
                    {v}
                  </div>
                  <div className="dim">{t(k as string)}</div>
                </div>
              ))}
              <div>
                <div className="num" style={{ fontSize: 'var(--fs-3xl)', fontWeight: 700, lineHeight: 1 }}>
                  {s.protagonist.appearances
                    ? num(s.protagonist.rating_sum / s.protagonist.appearances, 2)
                    : '–'}
                </div>
                <div className="dim">{t('stats.rating')}</div>
              </div>
            </div>
            <p>{s.scout_interest ? t('season.scout_yes') : t('season.scout_no')}</p>
          </section>
          <section className="panel">
            <h3>{t('season.awards')}</h3>
            {s.awards.map((a) => (
              <div className="attr" key={a.key}>
                <span>
                  {t(a.key)}: <strong>{a.player_name}</strong> <span className="dim">({a.club_name})</span>
                </span>
                <span className="num">{num(a.amount, a.decimals)}</span>
              </div>
            ))}
          </section>
        </div>
        <section className="panel">
          <h3>{t('season.champion', { club: champion?.name ?? '' })}</h3>
          <p className="dim" style={{ marginBottom: 10 }}>
            {t('season.position', { position: s.league_position })}
          </p>
          <LeagueTable view={view} rows={s.table} />
        </section>
      </div>
    </>
  );
}

export function LeagueTable({
  view,
  rows,
  promoted = 0,
  relegated = 0,
}: {
  view: GameView;
  rows: GameView['league']['table'];
  promoted?: number;
  relegated?: number;
}) {
  const { t } = useI18n();
  const zone = (i: number) => (i < promoted ? 'zone-up' : i >= rows.length - relegated ? 'zone-down' : '');
  return (
    <table className="data">
      <thead>
        <tr>
          <th>#</th>
          <th></th>
          <th className="n">{t('league.played')}</th>
          <th className="n">{t('league.won')}</th>
          <th className="n">{t('league.drawn')}</th>
          <th className="n">{t('league.lost')}</th>
          <th className="n">{t('league.gd')}</th>
          <th className="n">{t('league.points')}</th>
        </tr>
      </thead>
      <tbody>
        {rows.map((r, i) => {
          const c = clubById(view, r.club);
          const gd = r.goals_for - r.goals_against;
          return (
            <tr key={r.club} className={`${r.club === view.club.id ? 'mine' : ''} ${zone(i)}`.trim()}>
              <td className="num" title={zone(i) ? t(`league.${zone(i)}`) : undefined}>
                {i + 1}
                {/* Shape as well as colour, for colour-blind players and screen readers. */}
                {zone(i) === 'zone-up' && (
                  <span className="zone-mark">
                    {' '}
                    ▲<span className="sr-only">{t('league.zone-up')}</span>
                  </span>
                )}
                {zone(i) === 'zone-down' && (
                  <span className="zone-mark">
                    {' '}
                    ▼<span className="sr-only">{t('league.zone-down')}</span>
                  </span>
                )}
              </td>
              <td>
                <Crest club={c} />
                {c?.name}
              </td>
              <td className="n">{r.played}</td>
              <td className="n">{r.won}</td>
              <td className="n">{r.drawn}</td>
              <td className="n">{r.lost}</td>
              <td className="n">{gd > 0 ? `+${gd}` : gd}</td>
              <td className="n">
                <strong>{r.points}</strong>
              </td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}
