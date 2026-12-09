import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import type { Command, GameView, Response, SaveSlotInfo } from '@fl/game-contracts';
import { createClient, EngineError, type EngineClient } from './client';

export interface Toast {
  id: number;
  kind: 'info' | 'error';
  key: string;
  params?: Record<string, string>;
}

interface GameStore {
  view: GameView | null;
  saves: SaveSlotInfo[];
  busy: boolean;
  /** True while a command has been running for more than SLOW_COMMAND_MS. */
  slow: boolean;
  toasts: Toast[];
  reachable: boolean | null;
  /** Resolves to the engine response, or null when the command failed. */
  send: (cmd: Command) => Promise<Response | null>;
  /** Asks the engine for the current view again (engine lost banner). */
  retry: () => Promise<Response | null>;
  dismiss: (id: number) => void;
  notify: (t: Omit<Toast, 'id'>) => void;
}

/** Info toasts disappear on their own; error toasts stay until dismissed (FOO-32). */
export const INFO_TOAST_MS = 5000;
/** A command running longer than this shows the waiting indicator (FOO-32). */
export const SLOW_COMMAND_MS = 400;

const Ctx = createContext<GameStore | null>(null);

export function GameProvider({ children, client }: { children: ReactNode; client?: EngineClient }) {
  const clientRef = useRef<EngineClient>(client ?? createClient());
  const [view, setView] = useState<GameView | null>(null);
  const [saves, setSaves] = useState<SaveSlotInfo[]>([]);
  const [busy, setBusy] = useState(false);
  const [slow, setSlow] = useState(false);
  const inFlight = useRef(0);
  const slowTimer = useRef<number | undefined>(undefined);
  const timers = useRef(new Set<number>());
  const [toasts, setToasts] = useState<Toast[]>([]);
  const [reachable, setReachable] = useState<boolean | null>(null);
  const seq = useRef(0);

  const push = useCallback((t: Omit<Toast, 'id'>) => {
    const id = ++seq.current;
    setToasts((ts) => [...ts.slice(-2), { ...t, id }]);
    // WCAG 2.2.1: an error stays until the player closes it.
    if (t.kind === 'info') {
      const timer = window.setTimeout(() => {
        timers.current.delete(timer);
        setToasts((ts) => ts.filter((x) => x.id !== id));
      }, INFO_TOAST_MS);
      timers.current.add(timer);
    }
  }, []);

  useEffect(() => {
    const pending = timers.current;
    return () => {
      pending.forEach((x) => window.clearTimeout(x));
      window.clearTimeout(slowTimer.current);
    };
  }, []);

  const send = useCallback(
    async (cmd: Command) => {
      setBusy(true);
      document.body.dataset.busy = 'true';
      if (inFlight.current++ === 0)
        slowTimer.current = window.setTimeout(() => setSlow(true), SLOW_COMMAND_MS);
      try {
        const r = await clientRef.current.send(cmd);
        setReachable(true);
        setView(r.view ?? null);
        if (r.saves) setSaves(r.saves);
        if (r.notice && !r.notice.startsWith('notice.autosave')) push({ kind: 'info', key: r.notice });
        return r;
      } catch (e) {
        if (e instanceof EngineError) {
          if (e.code === 'engine_unreachable') setReachable(false);
          else {
            setReachable(true);
            const known = ['no_career', 'save_not_found', 'save_corrupted', 'save_incompatible'];
            const key =
              e.code === 'invalid_input'
                ? `create.errors.${e.message}`
                : e.code === 'save_too_large'
                  ? 'saves.import_too_large'
                  : known.includes(e.code)
                    ? `error.${e.code}`
                    : 'error.generic';
            push({ kind: 'error', key, params: { message: e.message } });
          }
        } else {
          push({ kind: 'error', key: 'error.generic', params: { message: String(e) } });
        }
        return null;
      } finally {
        if (--inFlight.current === 0) {
          window.clearTimeout(slowTimer.current);
          setSlow(false);
        }
        setBusy(false);
        document.body.dataset.busy = 'false';
      }
    },
    [push],
  );

  const retry = useCallback(() => send({ type: 'get_view' }), [send]);

  const value = useMemo(
    () => ({
      view,
      saves,
      busy,
      slow,
      toasts,
      reachable,
      send,
      retry,
      dismiss: (id: number) => setToasts((t) => t.filter((x) => x.id !== id)),
      notify: push,
    }),
    [view, saves, busy, slow, toasts, reachable, send, retry, push],
  );
  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

export function useGame(): GameStore {
  const v = useContext(Ctx);
  if (!v) throw new Error('GameProvider missing');
  return v;
}
