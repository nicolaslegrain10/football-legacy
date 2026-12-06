import { useEffect, useRef } from 'react';
import type {
  AdvanceTarget,
  ExtraActivity,
  GameView,
  Intensity,
  TrainingFocus,
  WeekPlan,
} from '@fl/game-contracts';
import { useGame } from '../engine/store';
import { sound } from '../audio/sound';
import { useI18n } from '../i18n';
import { ChoiceGroup, clubById, Crest, Meter, Modal, signed } from '../ui/components';
import { Illustration } from '../ui/Illustration';
import { focusElement, useFocusOnMount } from '../ui/focus';

const FOCUS: TrainingFocus[] = ['finishing', 'technique', 'playmaking', 'physical', 'mental', 'recovery'];
const INTENSITY: Intensity[] = ['light', 'normal', 'intense'];
const EXTRA: ExtraActivity[] = ['extra_session', 'study', 'friends', 'rest'];

export function EventDialog({ view }: { view: GameView }) {
  const { t } = useI18n();
  const { send, busy } = useGame();
  const ev = view.pending_event;
  const id = ev?.id;
  useEffect(() => {
    if (id) sound.play('event');
  }, [id]);
  if (!ev) return null;
  return (
    <Modal labelledBy="event-title">
      <Illustration scene="eye" shirt={view.club.primary_color} label={t('ill.eye')} maxWidth={660} banner />
      <h2 id="event-title">{t(ev.title_key, ev.params)}</h2>
      <p className="story">{t(ev.text_key, ev.params)}</p>
      <div className="choices" data-testid="event-choices">
        {ev.choices.map((c) => (
          <button
            key={c.id}
            className="btn"
            disabled={!c.available || busy}
            onClick={() => void send({ type: 'resolve_event', choice: c.id })}
          >
            {t(c.text_key, ev.params)}
          </button>
        ))}
      </div>
    </Modal>
  );
}

export function Hub({ view }: { view: GameView }) {
  const { t, num, lang } = useI18n();
  const { send, busy } = useGame();
  const me = view.protagonist;
  const plan = view.plan;
  const setPlan = (p: Partial<WeekPlan>) => void send({ type: 'set_week_plan', plan: { ...plan, ...p } });
  const nf = view.next_fixture;
  const thisWeek = nf && nf.week === view.date.week;
  const opp = nf ? clubById(view, nf.home === view.club.id ? nf.away : nf.home) : undefined;
  const home = nf?.home === view.club.id;
  const outcome = view.last_event_outcome;
  const tr = view.last_training;

  // FOO-29 focus: the page title on arrival (if the focus was lost on the way),
  // the training report after a week is played, the outcome after an event.
  const titleRef = useRef<HTMLHeadingElement>(null);
  const reportRef = useRef<HTMLHeadingElement>(null);
  const outcomeRef = useRef<HTMLDivElement>(null);
  useFocusOnMount(titleRef, { onlyIfLost: true });
  const weekKey = tr ? `${tr.season}-${tr.week}` : '';
  const outcomeKey = outcome ? `${outcome.event_id}:${outcome.choice_id}` : '';
  const seen = useRef({ weekKey, outcomeKey });
  const pending = !!view.pending_event;
  useEffect(() => {
    const before = seen.current;
    seen.current = { weekKey, outcomeKey };
    // An event dialog opened by the same step keeps the focus.
    if (pending) return;
    if (outcomeKey && outcomeKey !== before.outcomeKey) focusElement(outcomeRef.current);
    else if (weekKey && weekKey !== before.weekKey) focusElement(reportRef.current);
  }, [weekKey, outcomeKey, pending]);
  // Fallback: a button disabled while the engine works drops the focus.
  useEffect(() => {
    if (!busy && !pending) focusElement(titleRef.current, true);
  }, [busy, pending]);

  return (
    <>
      {/* FOO-28: the week's main action sits in the page head, visible from 1280×720. */}
      <div className="page-head page-head-action">
        <div>
          <h1 ref={titleRef} tabIndex={-1}>
            {t('hub.this_week')}
          </h1>
          <span className="dim">
            {t('common.season_week', { season: view.date.season, week: view.date.week })}
          </span>
        </div>
        <div className="head-action">
          {view.pending_event && <span className="dim">{t('hub.event_pending')}</span>}
          <button
            className="btn btn-primary"
            disabled={busy || !!view.pending_event}
            onClick={() => void send({ type: 'advance_week' })}
            data-testid="advance-week"
          >
            {thisWeek ? t('hub.advance_match') : t('hub.advance')}
          </button>
        </div>
      </div>
      {outcome && (
        <div
          className="panel"
          style={{ marginBottom: 24, borderColor: 'var(--line-strong)' }}
          data-testid="event-outcome"
          ref={outcomeRef}
          tabIndex={-1}
        >
          <p>{t(outcome.outcome_key, outcome.params)}</p>
        </div>
      )}
      <div className="grid-2">
        <div className="stack">
          <section className="panel" aria-labelledby="next-match">
            <h3 id="next-match">{thisWeek ? t('hub.next_match') : t('hub.no_match')}</h3>
            {nf && opp && (
              <p style={{ fontSize: 'var(--fs-xl)', fontFamily: 'var(--font-display)', fontWeight: 700 }}>
                <Crest club={opp} />
                {t('hub.vs', { club: opp.name })}{' '}
                <span
                  className="dim"
                  style={{ fontSize: 'var(--fs-m)', fontFamily: 'var(--font-body)', fontWeight: 400 }}
                >
                  {home ? t('hub.home') : t('hub.away')}, {t('league.week', { week: nf.week })}
                </span>
              </p>
            )}
          </section>
          <section className="panel stack" aria-labelledby="plan">
            <h3 id="plan">{t('hub.plan')}</h3>
            <ChoiceGroup
              name="focus"
              label={t('hub.focus')}
              columns={3}
              value={plan.focus}
              onChange={(v) => setPlan({ focus: v })}
              options={FOCUS.map((f) => ({ value: f, label: t(`focus.${f}`), help: t(`focus_help.${f}`) }))}
            />
            <ChoiceGroup
              name="intensity"
              label={t('hub.intensity')}
              columns={3}
              value={plan.intensity}
              onChange={(v) => setPlan({ intensity: v })}
              options={INTENSITY.map((f) => ({
                value: f,
                label: t(`intensity.${f}`),
                help: t(`intensity_help.${f}`),
              }))}
            />
            <ChoiceGroup
              name="extra"
              label={t('hub.extra')}
              columns={2}
              value={plan.extra}
              onChange={(v) => setPlan({ extra: v })}
              options={EXTRA.map((f) => ({ value: f, label: t(`extra.${f}`), help: t(`extra_help.${f}`) }))}
            />
            <div className="panel-flat">
              <div className="dim" style={{ fontSize: 'var(--fs-s)', marginBottom: 8 }}>
                {t('hub.fast_forward')}
              </div>
              <div style={{ display: 'flex', flexWrap: 'wrap', gap: 8 }}>
                {(['next_match', 'next_event', 'season_end'] as AdvanceTarget[]).map((target) => (
                  <button
                    key={target}
                    className="btn"
                    disabled={busy || !!view.pending_event}
                    onClick={() => void send({ type: 'advance_until', target })}
                    data-testid={`until-${target}`}
                  >
                    {t(`hub.until_${target}`)}
                  </button>
                ))}
              </div>
              <p className="faint" style={{ fontSize: 'var(--fs-xs)', marginTop: 8 }}>
                {t('hub.fast_forward_help')}
              </p>
            </div>
          </section>
        </div>
        <div className="stack">
          {view.squad_status && (
            <section className="panel" aria-labelledby="status" data-testid="squad-status">
              <h3 id="status">{t('status.title')}</h3>
              <p style={{ fontSize: 'var(--fs-l)' }}>{t(view.squad_status.key)}</p>
              <p className="dim" style={{ marginTop: 8, fontSize: 'var(--fs-s)' }}>
                {t('status.rank', {
                  rank: view.squad_status.rank,
                  total: view.squad_status.competitors + 1,
                  slots: view.squad_status.slots,
                })}
              </p>
              {view.squad_status.main_rival != null && (
                <p className="dim" style={{ fontSize: 'var(--fs-s)' }}>
                  {t('status.rival', { name: view.players[view.squad_status.main_rival] })}
                </p>
              )}
            </section>
          )}
          <section className="panel" aria-labelledby="state">
            <h3 id="state">{t('hub.state')}</h3>
            <div className="meters">
              <Meter label={t('state.fatigue')} value={me.state.fatigue} invert />
              <Meter label={t('state.form')} value={me.state.form} />
              <Meter label={t('state.morale')} value={me.state.morale} />
              <Meter label={t('state.coach_confidence')} value={me.state.coach_confidence} />
              <Meter label={t('state.school')} value={me.school} />
              <Meter label={t('state.family')} value={me.family} />
            </div>
            {me.state.injury_weeks > 0 && (
              <p style={{ color: 'var(--loss)', marginTop: 12 }}>
                {t('state.injured', { weeks: me.state.injury_weeks })}
              </p>
            )}
            <p className="dim" style={{ marginTop: 12, fontSize: 'var(--fs-s)' }}>
              {t(me.momentum_hint)}
            </p>
          </section>
          <section className="panel" aria-labelledby="training">
            <h3 id="training" ref={reportRef} tabIndex={-1} data-testid="training-title">
              {t('hub.last_training')}
            </h3>
            {!tr ? (
              <p className="dim">{t('hub.no_training_yet')}</p>
            ) : (
              <div className="stack" data-testid="training-report">
                <div>
                  <div className="dim" style={{ fontSize: 'var(--fs-s)', marginBottom: 4 }}>
                    {t('training.deltas')}
                  </div>
                  {tr.deltas.length === 0 && <p className="dim">—</p>}
                  {tr.deltas.map((d) => (
                    <div className="attr" key={d.attr}>
                      <span>{t(`attr.${d.attr}`)}</span>
                      <span className="num delta-up">{signed(d.delta, 2, lang)}</span>
                    </div>
                  ))}
                </div>
                <p className="dim" style={{ fontSize: 'var(--fs-s)' }}>
                  {t('training.fatigue', { delta: signed(tr.fatigue_delta, 0, lang) })},{' '}
                  {t('training.school', { delta: signed(tr.school_delta, 1, lang) })},{' '}
                  {t('training.coach', { delta: signed(tr.coach_confidence_delta, 1, lang) })}
                </p>
                {tr.notes.map((n) => (
                  <p key={n} style={{ fontSize: 'var(--fs-s)' }}>
                    {t(n)}
                  </p>
                ))}
              </div>
            )}
          </section>
          <section className="panel" aria-labelledby="objectives">
            <h3 id="objectives">{t('hub.objectives')}</h3>
            {view.objectives.map((o) => (
              <div className="attr" key={o.key}>
                <span>{t(o.key, { target: num(o.target, o.key.endsWith('rating') ? 1 : 0) })}</span>
                <span className={`num ${o.done ? 'delta-up' : ''}`}>
                  {num(o.progress, o.key.endsWith('rating') ? 2 : 0)} /{' '}
                  {num(o.target, o.key.endsWith('rating') ? 1 : 0)}
                </span>
              </div>
            ))}
          </section>
        </div>
      </div>
      <EventDialog view={view} />
    </>
  );
}
