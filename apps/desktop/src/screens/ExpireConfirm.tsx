import { useState, type ReactNode } from 'react';
import type { GameView } from '@fl/game-contracts';
import { useGame } from '../engine/store';
import { useI18n } from '../i18n';
import { Modal } from '../ui/components';

/**
 * FOO-31: open contract and sponsor offers expire when the next season starts.
 * Moving on asks for a confirmation while any is open, so that one click never
 * throws them away. The statuses come from the engine; no rule is computed here.
 *
 * `request` starts the next season, or opens the confirmation; `dialog` is to be
 * rendered by the screen. The dialog uses the shared `Modal`, which focuses its
 * first button: "See offers" is first, so it is the default choice.
 */
export function useNextSeason(
  view: GameView,
  { onOffers, onSponsors }: { onOffers?: () => void; onSponsors?: () => void },
): { expiring: number; request: () => void; dialog: ReactNode } {
  const { t } = useI18n();
  const { send, busy } = useGame();
  const [open, setOpen] = useState(false);
  const openContracts = view.contract.offers.filter((o) => o.status === 'open').length;
  const openSponsors = view.life.sponsor_offers.filter((o) => o.status === 'open').length;
  const expiring = openContracts + openSponsors;
  const start = () => void send({ type: 'start_next_season' });
  const request = () => (expiring > 0 ? setOpen(true) : start());
  const dialog =
    open && expiring > 0 ? (
      <Modal labelledBy="expire-title">
        <h2 id="expire-title" data-testid="expire-warning">
          {t('season_end.expire_warning', { count: expiring })}
        </h2>
        <div className="choices" data-testid="expire-confirm">
          <button
            className="btn btn-primary"
            onClick={() => {
              setOpen(false);
              (openContracts > 0 ? onOffers : onSponsors)?.();
            }}
            data-testid="expire-see-offers"
          >
            {t('season_end.see_offers')}
          </button>
          <button
            className="btn"
            disabled={busy}
            onClick={() => {
              setOpen(false);
              start();
            }}
            data-testid="expire-continue"
          >
            {t('season_end.continue_anyway')}
          </button>
        </div>
      </Modal>
    ) : null;
  return { expiring, request, dialog };
}
