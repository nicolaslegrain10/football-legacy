import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { MatchEvent, MatchView, ReplaySpeed } from '@fl/game-contracts';
import { I18nProvider } from '../i18n';
import { LiveStats, useMatchReplay, useSkipOnEscape } from './MatchReplay';

const ev = (minute: number, kind: MatchEvent['kind'], side: 'home' | 'away' = 'home'): MatchEvent => ({
  minute,
  side,
  kind,
  player: null,
  secondary: null,
  xg: null,
  by_protagonist: false,
});

const stats = (shots: number, onTarget: number, possessions: number) =>
  ({ shots, shots_on_target: onTarget, possessions }) as unknown as MatchView['home_stats'];

function view(minute: number, feed: MatchEvent[], goals: [number, number], feed_offset = 0): MatchView {
  return {
    fixture: { id: 1, home: 1, away: 2 },
    minute,
    home_goals: goals[0],
    away_goals: goals[1],
    feed,
    feed_offset,
    home_stats: stats(5, 2, 60),
    away_stats: stats(3, 1, 40),
    intervention: { minute } as MatchView['intervention'],
    last_result: null,
    finished: false,
  } as unknown as MatchView;
}

const FIRST = view(23, [ev(10, 'corner')], [0, 0]);
const SECOND = view(41, [ev(10, 'corner'), ev(30, 'goal'), ev(35, 'foul'), ev(40, 'shot_wide')], [1, 0]);

function Probe({
  m,
  speed = 'normal',
  enabled = true,
  holdAt = null,
}: {
  m: MatchView;
  speed?: ReplaySpeed;
  enabled?: boolean;
  holdAt?: number | null;
}) {
  const r = useMatchReplay(m, speed, enabled, holdAt);
  useSkipOnEscape(r.replaying, r.skip);
  return (
    <div>
      <span data-testid="minute">{r.minute}</span>
      <span data-testid="count">{r.count}</span>
      <span data-testid="score">{r.score.join('-')}</span>
      <span data-testid="replaying">{String(r.replaying)}</span>
      <button onClick={r.skip}>skip</button>
    </div>
  );
}

const read = (id: string) => screen.getByTestId(id).textContent;
const advance = (ms: number) => act(() => void vi.advanceTimersByTime(ms));

describe('useMatchReplay (FOO-49)', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
  });

  it('starts on the first view without replaying anything', () => {
    render(<Probe m={SECOND} />);
    expect(read('replaying')).toBe('false');
    expect(read('minute')).toBe('41');
    expect(read('count')).toBe('4');
  });

  it('passes through intermediate minutes and changes the score when the goal appears', () => {
    const { rerender } = render(<Probe m={FIRST} />);
    rerender(<Probe m={SECOND} />);
    expect(read('minute')).toBe('23');
    expect(read('replaying')).toBe('true');
    const minutes = new Set<string>();
    const scores: string[] = [];
    for (let i = 0; i < 100 && read('replaying') === 'true'; i++) {
      advance(50);
      minutes.add(read('minute')!);
      scores.push(`${read('minute')}:${read('score')}`);
    }
    expect(minutes.size).toBeGreaterThan(2);
    expect(scores.filter((s) => s.endsWith('1-0')).every((s) => Number(s.split(':')[0]) >= 30)).toBe(true);
    expect(read('minute')).toBe('41');
    expect(read('score')).toBe('1-0');
    expect(read('count')).toBe('4');
  });

  it('shows the final state at once when animations are reduced', () => {
    const { rerender } = render(<Probe m={FIRST} enabled={false} />);
    rerender(<Probe m={SECOND} enabled={false} />);
    expect(read('replaying')).toBe('false');
    expect(read('minute')).toBe('41');
    expect(read('score')).toBe('1-0');
  });

  it('skips on the button and on Escape', () => {
    const { rerender } = render(<Probe m={FIRST} />);
    rerender(<Probe m={SECOND} />);
    expect(read('replaying')).toBe('true');
    fireEvent.click(screen.getByText('skip'));
    expect(read('replaying')).toBe('false');
    expect(read('minute')).toBe('41');

    const THIRD = view(60, [...SECOND.feed, ev(55, 'goal', 'away')], [1, 1]);
    rerender(<Probe m={THIRD} />);
    expect(read('replaying')).toBe('true');
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(read('replaying')).toBe('false');
    expect(read('score')).toBe('1-1');
  });

  it('holds at the result minute until the result is acknowledged', () => {
    const { rerender } = render(<Probe m={FIRST} />);
    rerender(<Probe m={SECOND} holdAt={23} />);
    advance(10_000);
    expect(read('minute')).toBe('23');
    expect(read('count')).toBe('1');
    expect(read('replaying')).toBe('false');
    rerender(<Probe m={SECOND} holdAt={null} />);
    expect(read('replaying')).toBe('true');
    advance(10_000);
    expect(read('minute')).toBe('41');
  });
});

describe('useMatchReplay with a sliding feed window', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
  });

  it('replays new events and holds the new goal back once the window has slid', () => {
    const old = Array.from({ length: 50 }, () => ev(10, 'corner'));
    const first = view(23, old.slice(-40), [0, 0], 10);
    const added = [ev(30, 'foul'), ev(31, 'goal'), ev(32, 'foul')];
    const second = view(41, [...old, ...added].slice(-40), [1, 0], 13);
    const { rerender } = render(<Probe m={first} />);
    expect(read('count')).toBe('50');
    rerender(<Probe m={second} />);
    expect(read('replaying')).toBe('true');
    expect(read('count')).toBe('50');
    expect(read('score')).toBe('0-0');
    const scores: string[] = [];
    for (let i = 0; i < 100 && read('replaying') === 'true'; i++) {
      advance(50);
      scores.push(`${read('minute')}:${read('score')}`);
    }
    expect(scores.filter((s) => s.endsWith('1-0')).every((s) => Number(s.split(':')[0]) >= 31)).toBe(true);
    expect(read('count')).toBe('53');
    expect(read('score')).toBe('1-0');
  });

  it('never shows a goal before its minute when more events arrived than the window holds', () => {
    // Window of 40 events, 45 new ones: the goal at minute 20 slid out of the view.
    const stale = view(10, [ev(5, 'corner')], [0, 0]);
    const all = [ev(20, 'goal'), ...Array.from({ length: 44 }, (_, i) => ev(21 + i, 'foul'))];
    const fresh = view(60, all.slice(-40), [1, 0], 5);
    const { rerender } = render(<Probe m={stale} />);
    rerender(<Probe m={fresh} />);
    expect(read('replaying')).toBe('true');
    expect(read('count')).toBe('5');
    const seen: string[] = [`${read('minute')}:${read('score')}`];
    for (let i = 0; i < 400 && read('replaying') === 'true'; i++) {
      advance(50);
      seen.push(`${read('minute')}:${read('score')}`);
    }
    // The goal (minute 20) is revealed no earlier than the clock reaches the window's start.
    expect(seen.filter((s) => s.endsWith(':1-0')).every((s) => Number(s.split(':')[0]) >= 20)).toBe(true);
    expect(seen[0]).toBe('25:1-0');
    expect(read('score')).toBe('1-0');
    expect(read('count')).toBe('45');
  });
});

describe('LiveStats', () => {
  it('shows the engine statistics of both teams as received', () => {
    render(
      <I18nProvider lang="fr">
        <LiveStats m={SECOND} />
      </I18nProvider>,
    );
    expect(screen.getByTestId('stat-shots-home').textContent).toBe('5 (2)');
    expect(screen.getByTestId('stat-shots-away').textContent).toBe('3 (1)');
    expect(screen.getByTestId('stat-possession-home').textContent).toBe('60 %');
    expect(screen.getByTestId('stat-possession-away').textContent).toBe('40 %');
  });
});
