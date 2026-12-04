import type { GameView, Lifestyle } from '@fl/game-contracts';
import { useGame } from '../engine/store';
import { useI18n } from '../i18n';
import { ChoiceGroup, Meter } from '../ui/components';

const LIFESTYLES: Lifestyle[] = ['modest', 'comfortable', 'flashy'];

export function LifePage({ view }: { view: GameView }) {
  const { t, num } = useI18n();
  const { send, busy } = useGame();
  const life = view.life;
  const money = (n: number) => t('contract.wage_value', { amount: num(n) });
  const r = life.rival;
  const adult = life.lifestyle_allowed.length > 1 || life.finances.lifestyle !== 'modest';
  return (
    <>
      <div className="page-head">
        <h1>{t('life.title')}</h1>
      </div>
      <div className="grid-2">
        <div className="stack">
          <section className="panel stack" data-testid="rival">
            <h3>{t('life.rival')}</h3>
            {r ? (
              <>
                <p style={{ fontSize: 'var(--fs-l)' }}>
                  <span
                    className="crest"
                    aria-hidden
                    style={{ background: r.club_color || 'var(--line-strong)' }}
                  />
                  <strong>{r.name}</strong>
                  <span className="dim">
                    {' '}
                    · {r.club_name} · {t('common.age', { age: r.age })}
                  </span>
                </p>
                <p data-testid="head-to-head">
                  {t('life.head_to_head', {
                    w: r.rivalry.wins,
                    d: r.rivalry.draws,
                    l: r.rivalry.losses,
                  })}
                </p>
                <p className="dim">
                  {t('life.goals_duel', { mine: r.rivalry.my_goals, his: r.rivalry.rival_goals })}
                </p>
                <p className="dim">
                  {t('life.rival_season', { apps: r.season_appearances, goals: r.season_goals })}
                </p>
                <Meter label={t('life.relation')} value={(r.affinity + 100) / 2} />
              </>
            ) : (
              <p className="dim">{t('life.no_rival')}</p>
            )}
          </section>
          <section className="panel stack" data-testid="media">
            <h3>{t('life.media')}</h3>
            <Meter label={t('life.attention')} value={life.media_attention} />
            {life.headlines.length === 0 ? (
              <p className="dim">{t('life.no_headlines')}</p>
            ) : (
              <ul className="headlines">
                {life.headlines.slice(0, 12).map((h, i) => (
                  <li key={i} className={`tone-${h.tone}`}>
                    <span className="dim num">
                      {t('common.season_week', { season: h.season, week: h.week })}
                    </span>
                    <span>{t(h.key, h.params)}</span>
                  </li>
                ))}
              </ul>
            )}
          </section>
        </div>
        <div className="stack">
          <section className="panel stack" data-testid="sponsors">
            <h3>{t('life.sponsors')}</h3>
            {life.sponsors.length === 0 && <p className="dim">{t('life.no_sponsors')}</p>}
            {life.sponsors.map((d) => (
              <div key={d.brand}>
                <strong>{d.brand_name}</strong>
                <div>
                  {t('life.sponsor_amount', {
                    amount: money(d.yearly_amount),
                    from: d.start_season,
                    until: d.end_season,
                  })}
                </div>
                <div className="dim" style={{ fontSize: 'var(--fs-s)' }}>
                  {t(`life.clause.${d.clause}`)}
                </div>
              </div>
            ))}
            {life.sponsor_offers.length > 0 && (
              <>
                <h3 style={{ marginTop: 8 }}>{t('life.sponsor_offers')}</h3>
                {life.sponsor_offers.map((o) => (
                  <div key={o.id} className="panel-flat" data-testid={`sponsor-offer-${o.id}`}>
                    <strong>{o.deal.brand_name}</strong>{' '}
                    <span className={`offer-status ${o.status}`}>{t(`offer_status.${o.status}`)}</span>
                    <div>
                      {t('life.sponsor_amount', {
                        amount: money(o.deal.yearly_amount),
                        from: o.deal.start_season,
                        until: o.deal.end_season,
                      })}
                    </div>
                    <div className="dim" style={{ fontSize: 'var(--fs-s)' }}>
                      {t(`life.clause.${o.deal.clause}`)}
                    </div>
                    {o.status === 'open' && (
                      <div style={{ display: 'flex', gap: 12, marginTop: 8 }}>
                        <button
                          className="btn btn-primary"
                          disabled={busy}
                          onClick={() => void send({ type: 'answer_sponsor', offer: o.id, accept: true })}
                          data-testid={`sponsor-sign-${o.id}`}
                        >
                          {t('contract.accept')}
                        </button>
                        <button
                          className="btn btn-quiet"
                          disabled={busy}
                          onClick={() => void send({ type: 'answer_sponsor', offer: o.id, accept: false })}
                        >
                          {t('contract.decline')}
                        </button>
                      </div>
                    )}
                  </div>
                ))}
              </>
            )}
          </section>
          <section className="panel stack" data-testid="finances">
            <h3>{t('life.finances')}</h3>
            <p>
              {t('life.savings')} :{' '}
              <strong
                className="num"
                style={{ color: life.finances.savings < 0 ? 'var(--loss)' : undefined }}
              >
                {money(life.finances.savings)}
              </strong>
            </p>
            {(life.finances.last_income !== 0 || life.finances.last_expenses !== 0) && (
              <p className="dim">
                {t('life.last_season', {
                  income: money(life.finances.last_income),
                  expenses: money(life.finances.last_expenses),
                })}
              </p>
            )}
            {adult ? (
              <ChoiceGroup<Lifestyle>
                name="lifestyle"
                label={t('life.lifestyle')}
                value={life.finances.lifestyle}
                options={LIFESTYLES.filter((l) => life.lifestyle_allowed.includes(l)).map((l) => ({
                  value: l,
                  label: t(`lifestyle.${l}`),
                  help: t(`lifestyle.help.${l}`, {
                    cost: money(life.lifestyle_costs[LIFESTYLES.indexOf(l)] ?? 0),
                  }),
                }))}
                onChange={(l) => {
                  if (view.phase === 'week') void send({ type: 'set_lifestyle', lifestyle: l });
                }}
              />
            ) : (
              <p className="dim">{t('life.lifestyle_locked')}</p>
            )}
          </section>
        </div>
      </div>
    </>
  );
}
