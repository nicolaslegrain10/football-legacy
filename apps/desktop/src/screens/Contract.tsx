import { useEffect, useState } from 'react';
import type { ContractOffer, ContractTerms, GameView, PlayerContract, SquadRole } from '@fl/game-contracts';
import { useGame } from '../engine/store';
import { useI18n } from '../i18n';

const ROLES: SquadRole[] = ['prospect', 'rotation', 'starter'];

function useMoney() {
  const { t, num } = useI18n();
  return (amount: number) => t('contract.wage_value', { amount: num(amount) });
}

function Terms({ terms, fee }: { terms: ContractTerms; fee?: number }) {
  const { t, num } = useI18n();
  const money = useMoney();
  return (
    <dl className="terms">
      <dt>{t('contract.role')}</dt>
      <dd>{t(`role.${terms.role}`)}</dd>
      <dt>{t('contract.years')}</dt>
      <dd>{t('contract.years_value', { count: terms.years })}</dd>
      <dt>{t('contract.wage')}</dt>
      <dd>
        <span className="num">{money(terms.monthly_wage)}</span>
        {fee ? (
          <div className="dim">
            {t('contract.after_fee', {
              amount: money(Math.round(terms.monthly_wage * (1 - fee / 100))),
              fee: num(fee),
            })}
          </div>
        ) : null}
      </dd>
      <dt>{t('contract.clause')}</dt>
      <dd>{terms.extension_clause ? '✓' : '–'}</dd>
    </dl>
  );
}

function CurrentContract({ c, view }: { c: PlayerContract; view: GameView }) {
  const { t, pct } = useI18n();
  const fee = view.contract.agent?.fee_percent;
  return (
    <section className="panel stack" data-testid="current-contract">
      <h3>{t('contract.current')}</h3>
      <p style={{ fontSize: 'var(--fs-l)' }}>
        <strong>{c.club_name}</strong>
        <span className="dim"> · {t('contract.period', { from: c.start_season, until: c.end_season })}</span>
      </p>
      <Terms terms={c.terms} fee={fee} />
      {view.contract.loan && (
        <p data-testid="loan">
          {t('contract.loan', { club: view.contract.loan.club_name, season: view.contract.loan.season })}
        </p>
      )}
      <p className="dim">
        {t('contract.minutes')} :{' '}
        {t('contract.minutes_value', {
          played: pct(view.contract.season_minutes_share),
          promised: pct(view.contract.promised_minutes_share ?? 0),
        })}
      </p>
    </section>
  );
}

function OfferCard({ offer, view }: { offer: ContractOffer; view: GameView }) {
  const { t } = useI18n();
  const money = useMoney();
  const { send, busy } = useGame();
  const [ask, setAsk] = useState<ContractTerms>(offer.terms);
  useEffect(() => setAsk(offer.terms), [offer.terms]);
  const open = offer.status === 'open';
  const fee = view.contract.agent?.fee_percent;
  const left = offer.max_rounds - offer.rounds_used;
  const years = Array.from(
    { length: view.contract.max_years - view.contract.min_years + 1 },
    (_, i) => view.contract.min_years + i,
  );
  const same =
    ask.role === offer.terms.role &&
    ask.years === offer.terms.years &&
    ask.monthly_wage === offer.terms.monthly_wage &&
    ask.extension_clause === offer.terms.extension_clause;
  return (
    <article
      className="panel offer stack"
      style={{ ['--offer' as string]: offer.club_color }}
      data-testid={`offer-${offer.id}`}
      aria-labelledby={`offer-title-${offer.id}`}
    >
      <header className="offer-head">
        <h3 id={`offer-title-${offer.id}`}>{offer.club_name}</h3>
        <span className={`offer-status ${offer.status}`}>{t(`offer_status.${offer.status}`)}</span>
      </header>
      <p className="dim">
        {t(`offer_kind.${offer.kind}`)}
        {offer.division_key ? ` · ${t(offer.division_key)}` : ''}
        {offer.transfer_fee != null ? ` · ${t('contract.fee', { amount: money(offer.transfer_fee) })}` : ''}
      </p>
      <p className="story">{t(offer.message_key)}</p>
      <div>
        <div className="dim" style={{ fontSize: 'var(--fs-s)', marginBottom: 6 }}>
          {t('contract.on_table')}
        </div>
        <Terms terms={offer.terms} fee={fee} />
      </div>
      {open && !offer.final_offer && (
        <form
          className="ask"
          onSubmit={(e) => {
            e.preventDefault();
            void send({ type: 'negotiate_offer', offer: offer.id, terms: ask });
          }}
        >
          <div className="dim" style={{ fontSize: 'var(--fs-s)', gridColumn: '1 / -1' }}>
            {t('contract.your_ask')} · {t('contract.rounds_left', { count: left })}
          </div>
          <label className="field">
            {t('contract.role')}
            <select
              value={ask.role}
              onChange={(e) => setAsk({ ...ask, role: e.target.value as SquadRole })}
              data-testid={`ask-role-${offer.id}`}
            >
              {ROLES.map((r) => (
                <option key={r} value={r}>
                  {t(`role.${r}`)}
                </option>
              ))}
            </select>
          </label>
          <label className="field">
            {t('contract.years')}
            <select
              value={ask.years}
              onChange={(e) => setAsk({ ...ask, years: Number(e.target.value) })}
              data-testid={`ask-years-${offer.id}`}
            >
              {years.map((y) => (
                <option key={y} value={y}>
                  {t('contract.years_value', { count: y })}
                </option>
              ))}
            </select>
          </label>
          <label className="field">
            {t('contract.wage')}
            <input
              type="number"
              min={50}
              step={50}
              value={ask.monthly_wage}
              onChange={(e) =>
                setAsk({ ...ask, monthly_wage: Math.max(0, Math.round(Number(e.target.value) || 0)) })
              }
              data-testid={`ask-wage-${offer.id}`}
            />
          </label>
          <label className="check" title={t('contract.clause_hint')}>
            <input
              type="checkbox"
              checked={ask.extension_clause}
              onChange={(e) => setAsk({ ...ask, extension_clause: e.target.checked })}
            />
            {t('contract.clause')}
          </label>
          <button className="btn" type="submit" disabled={busy || same} data-testid={`ask-${offer.id}`}>
            {t('contract.ask')}
          </button>
        </form>
      )}
      {open && (
        <div style={{ display: 'flex', gap: 12 }}>
          <button
            className="btn btn-primary"
            disabled={busy}
            onClick={() => void send({ type: 'answer_offer', offer: offer.id, accept: true })}
            data-testid={`sign-${offer.id}`}
          >
            {t('contract.accept')}
          </button>
          <button
            className="btn btn-quiet"
            disabled={busy}
            onClick={() => void send({ type: 'answer_offer', offer: offer.id, accept: false })}
            data-testid={`decline-${offer.id}`}
          >
            {t('contract.decline')}
          </button>
        </div>
      )}
      {offer.history.length > 0 && (
        <details>
          <summary className="dim">{t('contract.talks')}</summary>
          <ol className="talks">
            {offer.history.map((r, i) => (
              <li key={i}>
                <span className="dim">{t('contract.your_ask')} : </span>
                {t(`role.${r.asked.role}`)}, {t('contract.years_value', { count: r.asked.years })},{' '}
                <MoneyText v={r.asked.monthly_wage} />
                <div>{t(r.message_key)}</div>
              </li>
            ))}
          </ol>
        </details>
      )}
    </article>
  );
}

function MoneyText({ v }: { v: number }) {
  const money = useMoney();
  return <span className="num">{money(v)}</span>;
}

export function ContractPage({ view }: { view: GameView }) {
  const { t, num } = useI18n();
  const c = view.contract;
  return (
    <>
      <div className="page-head">
        <h1>{t('contract.title')}</h1>
      </div>
      <div className="grid-2">
        <div className="stack">
          {c.current ? (
            <CurrentContract c={c.current} view={view} />
          ) : (
            <section className="panel">
              <p>{t('contract.none', { age: c.min_pro_age })}</p>
            </section>
          )}
          <section className="stack" aria-label={t('contract.offers')}>
            <h2>{t('contract.offers')}</h2>
            {c.offers.length === 0 ? (
              <p className="dim">{t('contract.no_offers')}</p>
            ) : (
              <>
                <p className="dim">{t('contract.offers_season_end')}</p>
                {c.offers.map((o) => (
                  <OfferCard key={o.id} offer={o} view={view} />
                ))}
              </>
            )}
          </section>
        </div>
        <div className="stack">
          <section className="panel stack" data-testid="agent">
            <h3>{t('contract.agent')}</h3>
            {c.agent ? (
              <>
                <p style={{ fontSize: 'var(--fs-l)' }}>
                  <strong>{c.agent.name}</strong>
                </p>
                <dl className="terms">
                  <dt>{t('contract.strategy')}</dt>
                  <dd>{t(`strategy.${c.agent.strategy}`)}</dd>
                  <dt>{t('contract.network')}</dt>
                  <dd className="num">{num(c.agent.network)}</dd>
                  <dt>{t('contract.negotiation')}</dt>
                  <dd className="num">{num(c.agent.negotiation)}</dd>
                </dl>
              </>
            ) : (
              <p className="dim">{t('contract.no_agent')}</p>
            )}
          </section>
          {c.history.length > 0 && (
            <section className="panel">
              <h3>{t('contract.history')}</h3>
              <ul className="talks">
                {c.history.map((h, i) => (
                  <li key={i}>
                    {h.club_name} · {t(`role.${h.terms.role}`)} ·{' '}
                    {t('contract.period', { from: h.start_season, until: h.end_season })}
                  </li>
                ))}
              </ul>
            </section>
          )}
        </div>
      </div>
    </>
  );
}
