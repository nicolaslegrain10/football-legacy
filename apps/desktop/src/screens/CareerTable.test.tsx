import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import type { CareerTable } from '@fl/game-contracts';
import { I18nProvider, type Lang } from '../i18n';
import { CareerTab } from './CareerTable';

// FOO-56: season-by-season table, totals, records and empty state (fr and en).

const row = (
  season: number,
  club: string,
  goals: number,
  avg: number | null,
  comp = 'competition.regional_u14',
) => ({
  season,
  age: 15 + season,
  club_name: club,
  competition_key: comp,
  competition_age: 15 + season + 1,
  appearances: avg == null ? 0 : 20,
  starts: avg == null ? 0 : 12,
  goals,
  assists: 2,
  avg_rating: avg,
  league_position: 4,
});

const total = (club: string, seasons: number, goals: number) => ({
  club_name: club,
  seasons,
  appearances: 100,
  starts: 60,
  goals,
  assists: 12,
  avg_rating: 6.5,
});

function table(rows: ReturnType<typeof row>[]): CareerTable {
  return {
    rows,
    club_totals: rows.length ? [total('US Bellerive', rows.length, 30), total('FC Rivage', 1, 5)] : [],
    total: rows.length ? total('', rows.length, 35) : null,
    best_season_goals: rows.length
      ? { season: 2, club_name: 'US Bellerive', goals: 12, avg_rating: 7.1 }
      : null,
    best_season_rating: null,
    match_records: {
      most_goals: { value: 3, season: 2, opponent: 'FC Rivage' },
      most_assists: null,
      best_rating: { value: 9.1, season: 3, opponent: 'AS Port' },
    },
  } as unknown as CareerTable;
}

function show(t: CareerTable, lang: Lang = 'fr') {
  render(
    <I18nProvider lang={lang}>
      <CareerTab table={t} />
    </I18nProvider>,
  );
}

describe('CareerTab', () => {
  afterEach(cleanup);

  it('shows one row per season, a total per club and a grand total', () => {
    show(table([1, 2, 3, 4, 5, 6].map((n) => row(n, n < 6 ? 'US Bellerive' : 'FC Rivage', n, 6.5))));
    expect(screen.getAllByTestId('career-row')).toHaveLength(6);
    expect(screen.getAllByTestId('club-total')).toHaveLength(2);
    expect(screen.getByTestId('career-total').textContent).toContain('Total carrière (6)');
    expect(screen.getAllByRole('columnheader')).toHaveLength(10);
    expect(screen.getByTestId('career-table').querySelector('th[scope="col"]')).not.toBeNull();
  });

  it('shows a dash for a season without match', () => {
    show(table([row(1, 'US Bellerive', 0, null)]));
    expect(within(screen.getByTestId('career-row')).getAllByRole('cell').at(-2)?.textContent).toBe('—');
  });

  it('shows personal records', () => {
    show(table([row(1, 'US Bellerive', 3, 6.5)]));
    const rec = screen.getByTestId('career-records').textContent ?? '';
    expect(rec).toContain('FC Rivage');
    expect(rec).toContain('Pas encore de record');
  });

  it('sorts by a column and announces the sort', () => {
    show(table([row(1, 'US Bellerive', 3, 6.5), row(2, 'US Bellerive', 9, 7), row(3, 'US Bellerive', 5, 6)]));
    const goals = screen.getByRole('button', { name: /Trier par Buts/ });
    fireEvent.click(goals);
    expect(goals.closest('th')?.getAttribute('aria-sort')).toBe('ascending');
    fireEvent.click(screen.getByRole('button', { name: /Trier par Buts.*croissant/ }));
    expect(
      screen
        .getByRole('button', { name: /Buts.*décroissant/ })
        .closest('th')
        ?.getAttribute('aria-sort'),
    ).toBe('descending');
    const seasons = screen.getAllByTestId('career-row').map((r) => r.querySelector('th')?.textContent);
    expect(seasons).toEqual(['2', '3', '1']);
  });

  it('explains the empty state before the first season ends', () => {
    show(table([]));
    expect(screen.getByTestId('career-table-empty').textContent).toContain(
      "L'historique apparaît à la fin de ta première saison.",
    );
    expect(screen.queryByTestId('career-table')).toBeNull();
  });

  it('is translated in English', () => {
    show(table([row(1, 'US Bellerive', 3, 6.5)]), 'en');
    expect(screen.getByTestId('career-total').textContent).toContain('Career total');
    expect(screen.getByRole('button', { name: /Sort by Goals/ })).toBeTruthy();
  });

  it('renders the competition label with its age class, never a raw placeholder', () => {
    show(table([row(1, 'US Bellerive', 3, 6.5)]));
    const cell = screen.getByTestId('career-row').textContent ?? '';
    expect(cell).toContain('Ligue régionale U17');
    expect(cell).not.toContain('{');
  });

  it('sorts the competition column on the displayed label', () => {
    // fr: "Ligue régionale U.." < "National amateur" although the keys sort the other way.
    show(
      table([
        row(1, 'US Bellerive', 1, 6, 'competition.national'),
        row(2, 'US Bellerive', 2, 6, 'competition.regional_u14'),
      ]),
    );
    fireEvent.click(screen.getByRole('button', { name: /Trier par Compétition/ }));
    const seasons = screen.getAllByTestId('career-row').map((r) => r.querySelector('th')?.textContent);
    expect(seasons).toEqual(['2', '1']);
  });
});
