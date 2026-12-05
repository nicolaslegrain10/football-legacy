import { afterEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { Command, GameView, OfferStatus, Response } from '@fl/game-contracts';
import { I18nProvider } from '../i18n';
import { GameProvider } from '../engine/store';
import type { EngineClient } from '../engine/client';
import { SeasonEnd } from './MatchDay';

// FOO-31: the season review asks for a confirmation before open offers expire.

function makeView(contract: OfferStatus[], sponsors: OfferStatus[] = []): GameView {
  return {
    club: { id: 1, name: 'US Bellerive', primary_color: '#1b5e20' },
    clubs: [{ id: 2, name: 'FC Rivage', primary_color: '#0d47a1' }],
    season_summary: {
      season: 5,
      champion: 2,
      table: [],
      protagonist: { appearances: 0, goals: 0, assists: 0, minutes: 0, rating_sum: 0 },
      league_position: 3,
      awards: [],
      coach_review_key: 'review.excellent',
      scout_interest: false,
    },
    contract: { offers: contract.map((status, id) => ({ id, status })) },
    life: { sponsor_offers: sponsors.map((status, id) => ({ id, status })) },
    retirement: { can_retire: false, forced: false, min_age: 30, max_age: 40 },
  } as unknown as GameView;
}

function setup(view: GameView) {
  const sent: Command[] = [];
  const client: EngineClient = {
    send: (cmd) => {
      sent.push(cmd);
      return Promise.resolve({ contract_version: 1, view, saves: null, notice: null } as Response);
    },
  };
  const onOffers = vi.fn();
  const onSponsors = vi.fn();
  render(
    <I18nProvider lang="fr">
      <GameProvider client={client}>
        <SeasonEnd view={view} onOffers={onOffers} onSponsors={onSponsors} />
      </GameProvider>
    </I18nProvider>,
  );
  return { sent, onOffers, onSponsors };
}

const next = () => screen.getByTestId('next-season');

afterEach(cleanup);

describe('SeasonEnd: expiring offers', () => {
  it('asks for a confirmation when a contract offer is open, sending nothing', () => {
    const { sent } = setup(makeView(['open', 'rejected']));
    expect(next().className).not.toContain('btn-primary');
    fireEvent.click(next());
    const dialog = screen.getByRole('dialog');
    expect(dialog.textContent).toContain('1 offre expirera si tu continues.');
    expect(sent).toEqual([]);
    expect(document.activeElement).toBe(screen.getByTestId('expire-see-offers'));
    expect(screen.getByTestId('expire-see-offers').textContent).toBe('Voir les offres');
  });

  it('counts contract and sponsor offers together, with the plural form', () => {
    setup(makeView(['open'], ['open', 'expired']));
    fireEvent.click(next());
    expect(screen.getByTestId('expire-warning').textContent).toBe('2 offres expireront si tu continues.');
  });

  it('"Continue anyway" starts the next season', async () => {
    const { sent } = setup(makeView(['open']));
    fireEvent.click(next());
    await act(async () => {
      fireEvent.click(screen.getByTestId('expire-continue'));
    });
    expect(sent).toEqual([{ type: 'start_next_season' }]);
    expect(screen.queryByRole('dialog')).toBeNull();
  });

  it('"See offers" opens the contract page without starting the season', () => {
    const { sent, onOffers, onSponsors } = setup(makeView(['open'], ['open']));
    fireEvent.click(next());
    fireEvent.click(screen.getByTestId('expire-see-offers'));
    expect(onOffers).toHaveBeenCalledOnce();
    expect(onSponsors).not.toHaveBeenCalled();
    expect(sent).toEqual([]);
    expect(screen.queryByRole('dialog')).toBeNull();
  });

  it('"See offers" opens the sponsors when only sponsor offers are open', () => {
    const { onOffers, onSponsors } = setup(makeView([], ['open']));
    fireEvent.click(next());
    fireEvent.click(screen.getByTestId('expire-see-offers'));
    expect(onSponsors).toHaveBeenCalledOnce();
    expect(onOffers).not.toHaveBeenCalled();
  });

  it('starts the next season directly when no offer is open', async () => {
    const { sent } = setup(makeView([]));
    expect(next().className).toContain('btn-primary');
    await act(async () => {
      fireEvent.click(next());
    });
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(sent).toEqual([{ type: 'start_next_season' }]);
  });

  it('shows no confirmation when every offer is already rejected or expired', async () => {
    const { sent } = setup(makeView(['rejected', 'expired', 'signed'], ['expired', 'withdrawn']));
    await act(async () => {
      fireEvent.click(next());
    });
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(sent).toEqual([{ type: 'start_next_season' }]);
  });
});
