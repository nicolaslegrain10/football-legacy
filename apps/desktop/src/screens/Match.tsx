import { useEffect, useMemo, useRef, useState } from 'react';
import type {
  GameView,
  Intervention,
  InterventionResult,
  MatchView,
  QteInput,
  SituationKind,
} from '@fl/game-contracts';
import { prefersTouch, type KeyMap, type TimingFeedback } from '@fl/qte';
import { useGame } from '../engine/store';
import { qteTextKey } from './qteText';
import { cuesForMatchUpdate, sound } from '../audio/sound';
import { useI18n } from '../i18n';
import { clubById, Crest, useEventText } from '../ui/components';
import { Illustration, artForResult, sceneForOutcome, sceneForSituation } from '../ui/Illustration';
import { hasArt } from '../ui/artLoader';
import { focusElement, useFocusOnMount } from '../ui/focus';
import { LiveStats, ReplayPanel, useMatchReplay, useSkipOnEscape, type MatchReplay } from '../ui/MatchReplay';

const SPOT: Record<SituationKind, [number, number]> = {
  edge_of_box: [76, 52],
  in_box_chance: [88, 44],
  counterattack: [58, 60],
  cross_incoming: [91, 30],
  penalty: [89, 50],
  pressing_trigger: [30, 40],
  attacker_dribbling: [26, 58],
  through_ball_defence: [22, 40],
  aerial_duel: [10, 46],
  shot_to_block: [17, 52],
  keeper_shot: [4, 50],
  keeper_one_on_one: [9, 47],
  keeper_cross: [6, 38],
  penalty_against: [4, 50],
  keeper_distribution: [5, 50],
};

function Scorebar({ view, m, replay }: { view: GameView; m: MatchView; replay: MatchReplay }) {
  const { t } = useI18n();
  const home = clubById(view, m.fixture.home);
  const away = clubById(view, m.fixture.away);
  return (
    <header className="scorebar">
      <div className="fixture" style={{ gridTemplateColumns: '1fr' }}>
        <span className="team">
          <Crest club={home} />
          {home?.name}
        </span>
      </div>
      <div className="clock">
        <div className="score num" data-testid="score" key={`${replay.score[0]}-${replay.score[1]}`}>
          {replay.score[0]} – {replay.score[1]}
        </div>
        <div className="minute">
          {m.finished && !replay.replaying
            ? t('match.full_time')
            : t('match.minute', { minute: replay.minute })}
          {m.qte_target > 0 && (
            <span className="qte-count num" data-testid="qtes-played">
              {t('match.qte_count', { played: m.qte_played, target: m.qte_target })}
            </span>
          )}
        </div>
      </div>
      <div className="fixture" style={{ gridTemplateColumns: '1fr' }}>
        <span className="team away">
          {away?.name}
          <Crest club={away} />
        </span>
      </div>
    </header>
  );
}

export function Feed({ view, m, count }: { view: GameView; m: MatchView; count: number }) {
  const { t } = useI18n();
  const text = useEventText();
  const names = view.players as unknown as Record<string, string>;
  // The key is the event's absolute index: stable while the feed grows or slides.
  const items = m.feed
    .slice(0, Math.max(0, count - m.feed_offset))
    .map((e, i) => ({ e, id: m.feed_offset + i }))
    .reverse()
    .filter(({ e }) => e.kind !== 'interception' || e.by_protagonist);
  return (
    <aside className="feed" aria-label={t('a11y.match_feed')} aria-live="polite" tabIndex={0}>
      <LiveStats m={m} />
      <ul>
        {items.map(({ e, id }) => (
          <li key={id} className={`${e.by_protagonist ? 'mine' : ''}`}>
            <span className="min">{e.minute}'</span>
            <span className={e.kind === 'goal' || e.kind === 'penalty_goal' ? 'goal' : ''}>
              <Crest club={clubById(view, e.side === 'home' ? m.fixture.home : m.fixture.away)} />
              {text(e, names)}
            </span>
          </li>
        ))}
      </ul>
    </aside>
  );
}

/** Stages the end of a defensive or goalkeeper gesture, as the engine resolved it. */
function OutcomeStage({
  r,
  accent,
  reducedMotion,
}: {
  r: InterventionResult;
  accent: string;
  reducedMotion: boolean;
}) {
  const { t } = useI18n();
  const host = useRef<HTMLDivElement>(null);
  const finish = r.finish;
  useEffect(() => {
    if (!host.current || !finish) return;
    let dispose: (() => void) | null = null;
    let cancelled = false;
    const el = host.current;
    void import('@fl/qte/scene').then(({ mountOutcome }) => {
      if (cancelled) return;
      dispose = mountOutcome(el, { finish, outcome: r.outcome, accent, reducedMotion });
    });
    return () => {
      cancelled = true;
      dispose?.();
    };
  }, [finish, r.outcome, accent, reducedMotion]);
  if (!finish) return null;
  return (
    <div
      className="qte-host"
      ref={host}
      role="img"
      aria-label={t('qte.stage', { outcome: t(`outcome.${r.outcome}`) })}
      data-testid="outcome-stage"
      data-outcome={r.outcome}
      data-verdict={finish.verdict}
      style={{ marginBottom: 14 }}
    />
  );
}

/** Primary colour of the opposing club in the live match. */
function opponentShirt(view: GameView): string | undefined {
  const m = view.live_match;
  const oppId = m ? (m.protagonist_side === 'home' ? m.fixture.away : m.fixture.home) : undefined;
  return oppId != null ? view.clubs.find((c) => c.id === oppId)?.primary_color : undefined;
}

function ResultBanner({
  r,
  view,
  onContinue,
  label,
  reducedMotion,
}: {
  r: InterventionResult;
  view: GameView;
  onContinue: () => void;
  label: string;
  reducedMotion: boolean;
}) {
  const { t, pct } = useI18n();
  const ref = useRef<HTMLButtonElement>(null);
  // Also when the QTE ended on its own (time out): "Continue" takes the focus.
  useFocusOnMount(ref);
  const scorer = r.assisted != null ? view.players[r.assisted] : undefined;
  const outcome = r.assisted != null ? 'goal' : r.outcome;
  // SVG: the scene of the outcome. Raster: the scene of the situation with the matching result
  // variant (strike/goal, dive/save, tackle/won...), which also illustrates outcomes the SVG skips.
  const art = artForResult(r.situation, outcome);
  const scene = sceneForOutcome(outcome) ?? (art && hasArt(art.scene, art.variant) ? art.scene : null);
  return (
    <div className={`result-banner ${r.outcome === 'goal' ? 'goal' : ''}`} data-testid="intervention-result">
      <OutcomeStage r={r} accent={view.club.primary_color} reducedMotion={reducedMotion} />
      {scene && !r.finish && (
        <div style={{ marginBottom: 14 }}>
          <Illustration
            scene={scene}
            shirt={view.club.primary_color}
            rival={opponentShirt(view)}
            label={t(`ill.${scene}`)}
            maxWidth={420}
            artScene={art?.scene}
            variant={art?.variant}
          />
        </div>
      )}
      <div className="big">{t(`outcome.${r.outcome}`)}</div>
      {scorer && <p style={{ marginTop: 6 }}>{t('outcome_detail.assisted', { player: scorer })}</p>}
      <p style={{ marginTop: 6, opacity: 0.9 }}>
        {t(`grade.${r.execution}`)} ({pct(r.quality)}){r.xg > 0 ? `, xG ${r.xg.toFixed(2)}` : ''}
      </p>
      <button
        ref={ref}
        className="btn"
        style={{ marginTop: 14, color: 'inherit', borderColor: 'currentColor' }}
        onClick={onContinue}
        data-testid="result-continue"
      >
        {label}
      </button>
    </div>
  );
}

function QteHost({
  inter,
  accent,
  reducedMotion,
  highContrast,
  keymap,
}: {
  inter: Intervention;
  accent: string;
  reducedMotion: boolean;
  highContrast: boolean;
  keymap: KeyMap;
}) {
  const { t } = useI18n();
  const { send } = useGame();
  const host = useRef<HTMLDivElement>(null);
  const sent = useRef(false);
  const spec = inter.qte!;
  // Any engine response (e.g. the background autosave) brings a new view
  // object: the running QTE must survive it, so it is keyed on the
  // intervention, not on the spec's identity.
  const specRef = useRef(spec);
  specRef.current = spec;
  // The QTE listens to the whole window: its area takes the focus so that
  // Space or Enter never activates a button by accident.
  useFocusOnMount(host, { deps: [inter.id] });
  const [feedback, setFeedback] = useState<TimingFeedback | null>(null);
  const tRef = useRef(t);
  tRef.current = t;
  useEffect(() => {
    if (!host.current) return;
    const spec = specRef.current;
    sent.current = false;
    setFeedback(null);
    let dispose: (() => void) | null = null;
    let cancelled = false;
    const el = host.current;
    void import('@fl/qte/scene').then(({ mountQte }) => {
      if (cancelled) return;
      dispose = mountQte(el, {
        spec,
        accent,
        reducedMotion,
        highContrast,
        keymap,
        feedbackLabels: {
          early: tRef.current('qte.feedback.early'),
          late: tRef.current('qte.feedback.late'),
          perfect: tRef.current('qte.feedback.perfect'),
        },
        onFeedback: setFeedback,
        onDone: (input: QteInput) => {
          if (sent.current) return;
          sent.current = true;
          void send({ type: 'match_submit_qte', input });
        },
      });
    });
    return () => {
      cancelled = true;
      dispose?.();
    };
  }, [inter.id, accent, reducedMotion, highContrast, keymap, send]);
  return (
    <div className="stack" data-testid={`qte-${spec.kind}`}>
      <h3>{t(`action.${inter.chosen}`)}</h3>
      <p>{t(qteTextKey(spec, prefersTouch()))}</p>
      {spec.untimed && <p className="dim">{t('qte.untimed')}</p>}
      <div
        className="qte-host"
        ref={host}
        tabIndex={-1}
        data-testid="focus-qte-area"
        aria-label={t(`action.${inter.chosen}`)}
      />
      <p className="sr-only" aria-live="polite" data-testid="timing-feedback">
        {feedback ? t(`qte.feedback.${feedback}`) : ''}
      </p>
      <div>
        <button
          className="btn btn-quiet"
          onClick={() => {
            if (sent.current) return;
            sent.current = true;
            void send({ type: 'match_submit_qte', input: { kind: 'auto' } });
          }}
        >
          {t('match.auto_execute')}
        </button>
      </div>
    </div>
  );
}

function Situation({ inter, view }: { inter: Intervention; view: GameView }) {
  const { t, pct } = useI18n();
  const { send, busy } = useGame();
  const teammate = inter.teammate != null ? view.players[inter.teammate] : '';
  const opponentColor = opponentShirt(view);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const n = Number(e.key);
      const c = inter.choices[n - 1];
      if (c && !busy) void send({ type: 'match_choose', action: c.action });
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [inter, busy, send]);
  const firstChoice = useRef<HTMLButtonElement>(null);
  useFocusOnMount(firstChoice, { deps: [inter.id] });
  const [x, y] = SPOT[inter.situation];
  return (
    <div className="stack" data-testid="intervention">
      <span className="dim num" style={{ fontSize: 'var(--fs-l)' }}>
        {t('match.minute', { minute: inter.minute })}
      </span>
      <p className="situation">{t(`situation.${inter.situation}`)}</p>
      {/* FOO-28: the analysis and the choices come right after the situation,
          so they stay above the fold from 1280×720; the pictures follow. */}
      <div>
        <div className="dim" style={{ fontSize: 'var(--fs-s)' }}>
          {t('match.analysis')}
        </div>
        <ul className="tags">
          {inter.tags.map((tag) => (
            <li key={tag}>{t(`tag.${tag}`, { teammate })}</li>
          ))}
        </ul>
      </div>
      <div className="dim" style={{ fontSize: 'var(--fs-s)' }}>
        {t('match.your_choice')}
      </div>
      <div className="actions">
        {inter.choices.map((c, i) => (
          <button
            key={c.action}
            className="btn action"
            disabled={busy}
            onClick={() => void send({ type: 'match_choose', action: c.action })}
            data-testid={`action-${c.action}`}
            ref={i === 0 ? firstChoice : undefined}
          >
            <span className="key">
              {i + 1}. {t(`action.${c.action}`)}
            </span>
            {c.hint != null && (
              <span className="sub">
                {t('match.hint')} : {pct(c.hint)}
              </span>
            )}
          </button>
        ))}
      </div>
      <div className="situation-visual">
        <Illustration
          scene={sceneForSituation(inter.situation)}
          shirt={view.club.primary_color}
          rival={opponentColor}
          label={t(`ill.${sceneForSituation(inter.situation)}`)}
          maxWidth={460}
        />
        <div className="pitch" aria-hidden style={{ width: 260, flex: '0 0 260px' }}>
          <span className={`box ${x < 50 ? 'left' : ''}`} />
          <span
            style={{
              position: 'absolute',
              left: `${x}%`,
              top: `${y}%`,
              width: 16,
              height: 16,
              borderRadius: '50%',
              background: 'var(--club)',
              border: '2px solid var(--chalk)',
              transform: 'translate(-50%,-50%)',
            }}
          />
        </div>
      </div>
    </div>
  );
}

export function Match({
  view,
  onReport,
  reducedMotion,
  highContrast = false,
  keymap,
}: {
  view: GameView;
  onReport: () => void;
  reducedMotion: boolean;
  highContrast?: boolean;
  keymap: KeyMap;
}) {
  const { t } = useI18n();
  const { send, busy } = useGame();
  const m = view.live_match;
  const [acked, setAcked] = useState<number | null>(null);
  const pendingResult = m?.last_result && m.last_result.intervention !== acked ? m.last_result : null;
  // FOO-49: the match unfolds between interventions; a result on screen holds the replay.
  const replay = useMatchReplay(
    m,
    view.settings.replay_speed,
    !reducedMotion,
    pendingResult ? pendingResult.minute : null,
  );
  useSkipOnEscape(replay.replaying, replay.skip);
  // Sound cues follow what the player has seen so far, not what is already simulated.
  const previous = useRef<MatchView | null>(null);
  const seen = useMemo(
    () =>
      m && {
        ...m,
        feed: m.feed.slice(0, Math.max(0, replay.count - m.feed_offset)),
        home_goals: replay.score[0],
        away_goals: replay.score[1],
        finished: m.finished && !replay.replaying,
      },
    [m, replay.count, replay.score, replay.replaying],
  );
  useEffect(() => {
    if (!seen) return;
    for (const c of cuesForMatchUpdate(previous.current, seen)) sound.play(c);
    previous.current = seen;
  }, [seen]);
  // Fallback (FOO-29): whatever step comes next, the focus never stays on BODY.
  const main = useRef<HTMLElement>(null);
  useEffect(() => {
    if (busy || !main.current) return;
    const target =
      main.current.querySelector<HTMLElement>('[data-focus-default]:not(:disabled)') ??
      main.current.querySelector<HTMLElement>('button:not(:disabled)');
    focusElement(target, true);
  });
  if (!m) return null;
  const inter = m.intervention;
  const showResult = pendingResult !== null;
  const ack = () => setAcked(m.last_result?.intervention ?? null);

  let body;
  if (replay.replaying) {
    body = <ReplayPanel view={view} m={m} replay={replay} />;
  } else if (showResult && m.last_result) {
    body = (
      <ResultBanner
        key={m.last_result.intervention}
        r={m.last_result}
        view={view}
        onContinue={ack}
        label={t('common.continue')}
        reducedMotion={reducedMotion}
      />
    );
  } else if (inter && inter.qte && inter.chosen) {
    body = (
      <QteHost
        inter={inter}
        accent={view.club.primary_color}
        reducedMotion={reducedMotion}
        highContrast={highContrast}
        keymap={keymap}
      />
    );
  } else if (inter) {
    body = <Situation inter={inter} view={view} />;
  } else if (m.finished) {
    body = (
      <div className="stack">
        <h2>{t('match.full_time')}</h2>
        <div>
          <button className="btn btn-primary" onClick={onReport} data-testid="see-report" autoFocus>
            {t('match.see_report')}
          </button>
        </div>
      </div>
    );
  } else {
    body = (
      <div className="stack">
        <p>{m.protagonist_on_pitch ? t('match.involvement_wait') : t('match.on_bench')}</p>
        <div>
          <button
            className="btn"
            onClick={() => void send({ type: 'match_continue' })}
            disabled={busy}
            data-focus-default
          >
            {t('match.continue')}
          </button>
        </div>
      </div>
    );
  }
  return (
    <div className="match">
      <Scorebar view={view} m={m} replay={replay} />
      <div className="match-body">
        <section className="match-main" ref={main}>
          {body}
          {!m.finished && (
            <div style={{ marginTop: 28 }}>
              <button
                className="btn btn-quiet"
                disabled={busy}
                onClick={() => void send({ type: 'match_simulate_rest' })}
                data-testid="simulate-rest"
              >
                {t('match.simulate_rest')}
              </button>
            </div>
          )}
        </section>
        <Feed view={view} m={m} count={replay.count} />
      </div>
    </div>
  );
}
