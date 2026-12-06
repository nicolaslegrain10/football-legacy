import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { Command, GameView, Response } from '@fl/game-contracts';
import { I18nProvider } from '../i18n';
import { Toasts } from '../ui/components';
import { EngineBanner } from '../ui/EngineBanner';
import { BusyIndicator } from '../ui/BusyIndicator';
import { EngineError, type EngineClient } from './client';
import { GameProvider, INFO_TOAST_MS, SLOW_COMMAND_MS, useGame } from './store';

// FOO-32: errors stay visible, the engine loss is reported, slow commands show.

const VIEW = { phase: 'hub' } as unknown as GameView;

/** Simulated client: each command is answered by the current `next` behaviour. */
class FakeClient implements EngineClient {
  next: (cmd: Command) => Promise<Response> = async () => ({ view: VIEW }) as Response;
  sent: Command[] = [];
  send(cmd: Command) {
    this.sent.push(cmd);
    return this.next(cmd);
  }
}

let store: ReturnType<typeof useGame>;
function Probe() {
  store = useGame();
  return <span data-testid="reachable">{String(store.reachable)}</span>;
}

function setup(client: FakeClient, onTitle = () => {}) {
  render(
    <I18nProvider lang="fr">
      <GameProvider client={client}>
        <Probe />
        <main data-testid="main" />
        <EngineBanner onTitle={onTitle} />
        <Toasts />
        <BusyIndicator />
      </GameProvider>
    </I18nProvider>,
  );
}

beforeEach(() => vi.useFakeTimers());
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe('engine lost (FOO-32)', () => {
  it('shows a persistent alert with Retry and Title screen when the engine is unreachable', async () => {
    const client = new FakeClient();
    client.next = () => Promise.reject(new EngineError('engine_unreachable', 'engine unreachable'));
    const onTitle = vi.fn();
    setup(client, onTitle);
    await act(() => store.send({ type: 'advance_week' }));

    const alert = screen.getByRole('alert');
    expect(alert.textContent).toContain('Le moteur ne répond plus');
    expect(screen.getByRole('button', { name: 'Réessayer' })).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: 'Écran titre' }));
    expect(onTitle).toHaveBeenCalledOnce();

    // RG1: still there after a while, and after a failed retry.
    await act(() => vi.advanceTimersByTimeAsync(30_000));
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Réessayer' })));
    expect(screen.getByTestId('engine-lost')).toBeTruthy();
    expect(client.sent.at(-1)).toEqual({ type: 'get_view' });
  });

  it('disappears and updates the view once Retry succeeds', async () => {
    const client = new FakeClient();
    client.next = () => Promise.reject(new EngineError('engine_unreachable', 'x'));
    setup(client);
    await act(() => store.send({ type: 'advance_week' }));
    expect(screen.getByTestId('engine-lost')).toBeTruthy();

    client.next = async () => ({ view: VIEW }) as Response;
    await act(async () => fireEvent.click(screen.getByTestId('engine-retry')));
    expect(screen.queryByTestId('engine-lost')).toBeNull();
    expect(store.view).toBe(VIEW);
    expect(screen.getByTestId('reachable').textContent).toBe('true');
  });

  it('does not show the banner while the engine answers', () => {
    setup(new FakeClient());
    expect(screen.queryByTestId('engine-lost')).toBeNull();
  });
});

describe('toasts (FOO-32)', () => {
  it('keeps an error toast after 10 s and closes it with a keyboard-operable button', async () => {
    const client = new FakeClient();
    client.next = () => Promise.reject(new EngineError('save_corrupted', 'bad'));
    setup(client);
    await act(() => store.send({ type: 'load', slot: 'a' }));
    await act(() => vi.advanceTimersByTimeAsync(10_000));

    const toast = screen.getByTestId('toast-error');
    expect(toast.getAttribute('role')).toBe('alert');
    expect(toast.textContent).toContain('Sauvegarde endommagée');
    const close = screen.getByRole('button', { name: 'Fermer' });
    // A native <button> is focusable and activated by Enter / Space.
    expect(close.tagName).toBe('BUTTON');
    close.focus();
    expect(document.activeElement).toBe(close);
    fireEvent.click(close);
    expect(screen.queryByTestId('toast-error')).toBeNull();
  });

  it('still lets info toasts expire (RG2)', () => {
    setup(new FakeClient());
    act(() => store.notify({ kind: 'info', key: 'common.none' }));
    expect(screen.getByTestId('toast-info')).toBeTruthy();
    act(() => vi.advanceTimersByTime(INFO_TOAST_MS + 1));
    expect(screen.queryByTestId('toast-info')).toBeNull();
  });
});

describe('waiting indicator (FOO-32)', () => {
  it('appears with aria-busy on main only after SLOW_COMMAND_MS', async () => {
    const client = new FakeClient();
    let resolve: (r: Response) => void = () => {};
    client.next = () => new Promise<Response>((r) => (resolve = r));
    setup(client);
    let pending: Promise<unknown> = Promise.resolve();
    act(() => {
      pending = store.send({ type: 'advance_week' });
    });
    act(() => vi.advanceTimersByTime(SLOW_COMMAND_MS - 50));
    expect(screen.queryByTestId('busy-indicator')).toBeNull();
    expect(screen.getByTestId('main').getAttribute('aria-busy')).toBeNull();

    act(() => vi.advanceTimersByTime(100));
    expect(screen.getByTestId('busy-indicator')).toBeTruthy();
    expect(screen.getByTestId('main').getAttribute('aria-busy')).toBe('true');

    await act(async () => {
      resolve({ view: VIEW } as Response);
      await pending;
    });
    expect(screen.queryByTestId('busy-indicator')).toBeNull();
    expect(screen.getByTestId('main').getAttribute('aria-busy')).toBeNull();
  });

  it('never shows for a fast command', async () => {
    setup(new FakeClient());
    await act(() => store.send({ type: 'get_view' }));
    act(() => vi.advanceTimersByTime(1000));
    expect(screen.queryByTestId('busy-indicator')).toBeNull();
  });
});
