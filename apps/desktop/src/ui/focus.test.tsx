import { afterEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useRef, useState } from 'react';
import type { GameView } from '@fl/game-contracts';
import { I18nProvider } from '../i18n';
import { focusables, focusLost, useFocusOnMount } from './focus';

// The Announcer reads the engine view: the store is replaced by a fixed state.
const store = vi.hoisted(() => ({ view: null as unknown }));
vi.mock('../engine/store', () => ({ useGame: () => ({ view: store.view }) }));
const { Announcer, Modal } = await import('./components');

afterEach(cleanup);

/**
 * jsdom does not move the focus on Tab: this plays the browser's part. The key
 * is sent to the focused element; unless a handler prevented it, the focus
 * goes to the next (or previous) focusable element of the whole document.
 */
function pressTab(shift = false) {
  const active = (document.activeElement as HTMLElement | null) ?? document.body;
  const notPrevented = fireEvent.keyDown(active, { key: 'Tab', shiftKey: shift });
  if (!notPrevented) return;
  const all = focusables(document.body);
  const i = all.indexOf(active);
  const next = shift ? all[i - 1] : all[i + 1];
  if (next) next.focus();
  else active.blur();
}

describe('Modal focus trap (FOO-29)', () => {
  function Page({ open }: { open: boolean }) {
    return (
      <I18nProvider lang="fr">
        <nav>
          <button>Semaine</button>
          <button>Joueur</button>
        </nav>
        {open && (
          <Modal labelledBy="t">
            <h2 id="t">Événement</h2>
            <button>Rester discret</button>
            <button disabled>Indisponible</button>
            <button>Demander au coach</button>
          </Modal>
        )}
      </I18nProvider>
    );
  }

  it('focuses the first choice and keeps Tab and Shift+Tab inside the dialog', () => {
    render(<Page open />);
    const dialog = screen.getByRole('dialog');
    expect(document.activeElement).toBe(screen.getByText('Rester discret'));
    for (let i = 0; i < 10; i++) {
      pressTab();
      expect(dialog.contains(document.activeElement)).toBe(true);
    }
    for (let i = 0; i < 10; i++) {
      pressTab(true);
      expect(dialog.contains(document.activeElement)).toBe(true);
    }
  });

  it('wraps from the last choice to the first and back', () => {
    render(<Page open />);
    pressTab();
    expect(document.activeElement).toBe(screen.getByText('Demander au coach'));
    pressTab();
    expect(document.activeElement).toBe(screen.getByText('Rester discret'));
    pressTab(true);
    expect(document.activeElement).toBe(screen.getByText('Demander au coach'));
  });

  it('ignores Escape: the choice is mandatory', () => {
    render(<Page open />);
    fireEvent.keyDown(document.activeElement!, { key: 'Escape' });
    expect(screen.getByRole('dialog')).toBeTruthy();
    expect(screen.getByRole('dialog').contains(document.activeElement)).toBe(true);
  });

  it('gives the focus back to the opener when it closes', () => {
    const { rerender } = render(<Page open={false} />);
    const opener = screen.getByText('Joueur');
    opener.focus();
    rerender(<Page open />);
    expect(document.activeElement).toBe(screen.getByText('Rester discret'));
    rerender(<Page open={false} />);
    expect(document.activeElement).toBe(opener);
  });
});

describe('useFocusOnMount', () => {
  function Heading({ onlyIfLost }: { onlyIfLost?: boolean }) {
    const ref = useRef<HTMLHeadingElement>(null);
    useFocusOnMount(ref, { onlyIfLost });
    return (
      <h1 ref={ref} tabIndex={-1}>
        Titre
      </h1>
    );
  }
  function Screen({ onlyIfLost }: { onlyIfLost?: boolean }) {
    const [shown, setShown] = useState(false);
    return (
      <>
        <input aria-label="saisie" />
        {shown ? (
          <Heading onlyIfLost={onlyIfLost} />
        ) : (
          <button onClick={() => setShown(true)}>Suivant</button>
        )}
      </>
    );
  }

  it('moves the focus to the new screen when the old control disappears', () => {
    render(<Screen onlyIfLost />);
    const next = screen.getByText('Suivant');
    next.focus();
    fireEvent.click(next);
    expect(focusLost()).toBe(false);
    expect(document.activeElement).toBe(screen.getByText('Titre'));
  });

  it('never steals the focus from a field being edited when onlyIfLost is set', () => {
    const View = ({ show }: { show: boolean }) => (
      <>
        <input aria-label="saisie" />
        {show && <Heading onlyIfLost />}
      </>
    );
    const { rerender } = render(<View show={false} />);
    const field = screen.getByLabelText('saisie');
    field.focus();
    rerender(<View show />);
    expect(document.activeElement).toBe(field);
  });
});

describe('Announcer (status region)', () => {
  const week = (w: number) => ({
    season: 1,
    week: w,
    plan: {},
    deltas: [{ attr: 'finishing', delta: 0.12 }],
    fatigue_delta: 4,
    morale_delta: 0,
    school_delta: -0.5,
    coach_confidence_delta: 1,
    notes: [],
  });
  const view = (w: number | null, outcome?: string) =>
    ({
      phase: 'hub',
      last_training: w == null ? null : week(w),
      last_event_outcome: outcome
        ? { event_id: outcome, choice_id: 'a', outcome_key: 'common.continue', params: {}, effects: [] }
        : null,
    }) as unknown as GameView;

  function App() {
    return (
      <I18nProvider lang="fr">
        <Announcer />
      </I18nProvider>
    );
  }

  it('announces the week summary and the event outcome, not what was already there', () => {
    store.view = view(1);
    const { rerender } = render(<App />);
    const status = screen.getByRole('status');
    expect(status.textContent).toBe('');
    store.view = view(2);
    act(() => rerender(<App />));
    expect(status.textContent).toContain('Semaine 2 terminée');
    expect(status.textContent).toContain('+0,12');
    store.view = view(2, 'ev1');
    act(() => rerender(<App />));
    expect(status.textContent?.trim()).toBe('Continuer');
  });
});
