import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render, screen } from '@testing-library/react';
import type { GameView, MatchReport, Response } from '@fl/game-contracts';
import { I18nProvider, type Lang } from '../i18n';
import { GameProvider } from '../engine/store';
import type { EngineClient } from '../engine/client';
import { PostMatch } from './MatchDay';

// FOO-56: the match summary mentions the career milestones crossed in the match.

const stats = {
  possession: 50,
  shots: 0,
  shots_on_target: 0,
  corners: 0,
  fouls: 0,
  offsides: 0,
  yellow_cards: 0,
  red_cards: 0,
  xg: 0,
  passes: 0,
};

function makeView(milestones: { key: string; params: Record<string, string> }[]): GameView {
  return {
    protagonist: { id: 7 },
    clubs: [
      { id: 1, name: 'US Bellerive', primary_color: '#1b5e20' },
      { id: 2, name: 'FC Rivage', primary_color: '#0d47a1' },
    ],
    players: { 7: 'Inès Garnier' },
    report_milestones: milestones.map((m) => ({
      season: 3,
      week: 5,
      age: 20,
      importance: 3,
      ...m,
    })),
  } as unknown as GameView;
}

const report = {
  fixture: 1,
  week: 5,
  home: 1,
  away: 2,
  home_goals: 1,
  away_goals: 0,
  events: [],
  home_stats: stats,
  away_stats: stats,
  lines: [],
  man_of_the_match: null,
  interventions: [],
} as unknown as MatchReport;

function show(view: GameView, lang: Lang) {
  const client: EngineClient = {
    send: () => Promise.resolve({ contract_version: 1, view, saves: null, notice: null } as Response),
  };
  render(
    <I18nProvider lang={lang}>
      <GameProvider client={client}>
        <PostMatch view={view} report={report} />
      </GameProvider>
    </I18nProvider>,
  );
}

describe('PostMatch: career milestones', () => {
  afterEach(cleanup);

  it('mentions the 50th goal in French', () => {
    show(makeView([{ key: 'journal.milestone.goals', params: { count: '50' } }]), 'fr');
    expect(screen.getByTestId('report-milestones').textContent).toContain(
      'Cap franchi : 50e but en carrière !',
    );
  });

  it('mentions it in English', () => {
    show(makeView([{ key: 'journal.milestone.goals', params: { count: '50' } }]), 'en');
    expect(screen.getByTestId('report-milestones').textContent).toContain(
      'Milestone reached: Career goal number 50!',
    );
  });

  it('shows no line without milestone', () => {
    show(makeView([]), 'fr');
    expect(screen.queryByTestId('report-milestones')).toBeNull();
  });
});
