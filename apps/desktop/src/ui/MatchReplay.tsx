import { useCallback, useEffect, useRef, useState } from 'react';
import type { GameView, MatchView, ReplaySpeed, TeamStats } from '@fl/game-contracts';
import { useI18n } from '../i18n';
import { Crest, clubById, useEventText } from './components';
import { countUpTo, isGoal, planReplay, scoreAt, type Shown } from './replay';

// FOO-49: the match unfolds between two interventions. Everything shown comes
// from events the engine already simulated; this only paces their reveal.

export interface MatchReplay {
  /** The replay is running: clock and feed are catching up with the view. */
  replaying: boolean;
  /** Clock minute shown. */
  minute: number;
  /** Events revealed, as an absolute index (see `MatchView.feed_offset`). */
  count: number;
  /** Score as revealed so far. */
  score: [number, number];
  skip: () => void;
}

/** Where the replay is heading: all new events, or only those up to `holdAt`. */
function targetOf(m: MatchView, holdAt: number | null): Shown {
  if (holdAt !== null) return { count: countUpTo(m, holdAt), minute: holdAt };
  return { count: m.feed_offset + m.feed.length, minute: m.intervention?.minute ?? m.minute };
}

/**
 * Where the replay starts from: events that slid out of the window are
 * considered seen, and the clock is then no earlier than the first event still
 * in the window, so the score (the view's score minus the unrevealed goals)
 * never runs ahead of the clock.
 */
function startOf(m: MatchView, cur: Shown, target: Shown): Shown {
  const slid = cur.count < m.feed_offset;
  return {
    count: Math.max(m.feed_offset, Math.min(cur.count, target.count)),
    minute: Math.min(Math.max(cur.minute, slid ? (m.feed[0]?.minute ?? 0) : 0), target.minute),
  };
}

/**
 * Follows the match view and reveals its new events progressively.
 * - `enabled` false (reduced motion): the view is shown as is, immediately.
 * - `holdAt`: an unacknowledged result is on screen; stop at its minute.
 */
export function useMatchReplay(
  m: MatchView | null,
  speed: ReplaySpeed,
  enabled: boolean,
  holdAt: number | null,
): MatchReplay {
  const key = m ? `${m.fixture.id}` : '';
  const [shown, setShown] = useState<{ key: string } & Shown>(() =>
    m ? { key, ...targetOf(m, holdAt) } : { key, count: 0, minute: 0 },
  );
  const [skipped, setSkipped] = useState<MatchView | null>(null);
  const shownRef = useRef(shown);
  shownRef.current = shown;

  useEffect(() => {
    if (!m) return;
    const target = targetOf(m, holdAt);
    const cur = shownRef.current;
    if (cur.key !== key) {
      // A new match: nothing to replay.
      setShown({ key, ...target });
      return;
    }
    const from = startOf(m, cur, target);
    if (!enabled || skipped === m) {
      if (cur.count !== target.count || cur.minute !== target.minute) setShown({ key, ...target });
      return;
    }
    const steps = planReplay(from, target, m.feed, speed, m.feed_offset);
    if (steps.length === 0) {
      if (cur.count !== target.count || cur.minute !== target.minute) setShown({ key, ...target });
      return;
    }
    let i = 0;
    let timer: ReturnType<typeof setTimeout>;
    const run = () => {
      const step = steps[i];
      if (!step) return;
      timer = setTimeout(() => {
        setShown({ key, ...step.shown });
        i += 1;
        if (i < steps.length) run();
      }, step.delay);
    };
    run();
    return () => clearTimeout(timer);
  }, [m, key, speed, enabled, holdAt, skipped]);

  const skip = useCallback(() => setSkipped(m), [m]);

  if (!m) return { replaying: false, minute: 0, count: 0, score: [0, 0], skip };
  const target = targetOf(m, holdAt);
  const cur = shown.key === key && enabled && skipped !== m ? shown : { key, ...target };
  // Never ahead of the target (e.g. a hold that ends earlier than the clock), nor behind the window.
  const { count, minute } = startOf(m, cur, target);
  const replaying = holdAt === null && (count < target.count || minute < target.minute);
  return { replaying, minute, count, score: scoreAt(m, count), skip };
}

/** Escape skips the replay while it runs. */
export function useSkipOnEscape(active: boolean, skip: () => void) {
  useEffect(() => {
    if (!active) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        skip();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [active, skip]);
}

/** Main area while the match unfolds: clock, latest event, skip button. */
export function ReplayPanel({ view, m, replay }: { view: GameView; m: MatchView; replay: MatchReplay }) {
  const { t } = useI18n();
  const text = useEventText();
  const names = view.players as unknown as Record<string, string>;
  const last = replay.count > m.feed_offset ? m.feed[replay.count - m.feed_offset - 1] : null;
  const shownLast = last && (last.kind !== 'interception' || last.by_protagonist) ? last : null;
  return (
    <div className="stack replay" data-testid="replay">
      <p className="replay-clock num" data-testid="replay-clock" data-minute={replay.minute}>
        {t('match.minute', { minute: replay.minute })}
      </p>
      <p className={`replay-last ${shownLast && isGoal(shownLast) ? 'goal' : ''}`} data-testid="replay-last">
        {shownLast ? (
          <>
            <Crest club={clubById(view, shownLast.side === 'home' ? m.fixture.home : m.fixture.away)} />
            {text(shownLast, names)}
          </>
        ) : (
          t('match.involvement_wait')
        )}
      </p>
      <div>
        <button className="btn" onClick={replay.skip} data-focus-default data-testid="skip-replay">
          {t('match.skip_replay')}
        </button>
      </div>
    </div>
  );
}

function possessionShare(own: TeamStats, other: TeamStats): number {
  const total = own.possessions + other.possessions;
  return total === 0 ? 50 : Math.round((100 * own.possessions) / total);
}

/** Compact live team statistics, read as is from the engine's `home_stats` / `away_stats`. */
export function LiveStats({ m }: { m: MatchView }) {
  const { t } = useI18n();
  const h = m.home_stats;
  const a = m.away_stats;
  return (
    <section
      className="live-stats"
      aria-label={t('match.live_stats')}
      aria-live="off"
      data-testid="live-stats"
    >
      <span className="stat">
        <span className="num" data-testid="stat-shots-home">
          {h.shots} ({h.shots_on_target})
        </span>
        <span>
          {t('match.stat.shots')} ({t('match.stat.on_target')})
        </span>
        <span className="num" data-testid="stat-shots-away">
          {a.shots} ({a.shots_on_target})
        </span>
      </span>
      <span className="stat">
        <span className="num" data-testid="stat-possession-home">
          {possessionShare(h, a)} %
        </span>
        <span>{t('match.stat.possession')}</span>
        <span className="num" data-testid="stat-possession-away">
          {possessionShare(a, h)} %
        </span>
      </span>
    </section>
  );
}
