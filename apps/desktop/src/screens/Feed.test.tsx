import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render, screen } from '@testing-library/react';
import type { GameView, MatchEvent, MatchView } from '@fl/game-contracts';
import { I18nProvider } from '../i18n';
import { Feed } from './Match';

// FOO-49: the feed is an aria-live region; each event keeps its own DOM node
// when the feed grows or slides, so a screen reader announces only the new one.

const ev = (minute: number, kind: MatchEvent['kind']): MatchEvent => ({
  minute,
  side: 'home',
  kind,
  player: null,
  secondary: null,
  xg: null,
  by_protagonist: false,
});

const stats = { shots: 0, shots_on_target: 0, possessions: 0 };
const VIEW = { clubs: [], players: {} } as unknown as GameView;

const matchView = (feed: MatchEvent[], feed_offset = 0) =>
  ({
    fixture: { id: 1, home: 1, away: 2 },
    feed,
    feed_offset,
    home_stats: stats,
    away_stats: stats,
  }) as unknown as MatchView;

const ui = (m: MatchView) => (
  <I18nProvider lang="fr">
    <Feed view={VIEW} m={m} count={m.feed_offset + m.feed.length} />
  </I18nProvider>
);

const item = (min: number) => screen.getByText(`${min}'`).closest('li');

describe('Feed keys', () => {
  afterEach(cleanup);

  it('keeps the node of an existing event when a new one is added', () => {
    const { rerender } = render(ui(matchView([ev(10, 'corner'), ev(20, 'foul')])));
    const [n10, n20] = [item(10), item(20)];
    rerender(ui(matchView([ev(10, 'corner'), ev(20, 'foul'), ev(30, 'corner')])));
    expect(item(10)).toBe(n10);
    expect(item(20)).toBe(n20);
    expect(screen.getAllByRole('listitem')[0]).toBe(item(30));
  });

  it('keeps the nodes when the window slides', () => {
    const { rerender } = render(ui(matchView([ev(10, 'corner'), ev(20, 'foul')])));
    const n20 = item(20);
    rerender(ui(matchView([ev(20, 'foul'), ev(30, 'corner')], 1)));
    expect(item(20)).toBe(n20);
  });
});
