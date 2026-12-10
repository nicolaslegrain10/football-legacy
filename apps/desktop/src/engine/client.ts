// Transport to the Rust engine. Two implementations, one contract:
// - Tauri IPC in the desktop app,
// - HTTP to the local dev bridge (`football-legacy-sim serve`) in a browser.
// No game rule is implemented on this side.
import type { ApiError, Command, Envelope, Response } from '@fl/game-contracts';

export class EngineError extends Error {
  constructor(
    public readonly code: string,
    message: string,
  ) {
    super(message);
  }
}

export interface EngineClient {
  send(cmd: Command): Promise<Response>;
}

function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

class TauriClient implements EngineClient {
  async send(cmd: Command): Promise<Response> {
    const { invoke } = await import('@tauri-apps/api/core');
    try {
      return await invoke<Response>('command', { cmd });
    } catch (e) {
      const err = e as ApiError;
      throw new EngineError(err.code ?? 'ipc_error', err.message ?? String(e));
    }
  }
}

class HttpClient implements EngineClient {
  constructor(private readonly url = '/api/command') {}
  async send(cmd: Command): Promise<Response> {
    let res: globalThis.Response;
    try {
      res = await fetch(this.url, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(cmd),
        // Lets a save sent while the page is hidden or closing complete.
        keepalive: cmd.type === 'suspend',
      });
    } catch {
      throw new EngineError('engine_unreachable', 'engine unreachable');
    }
    if (!res.ok && res.status !== 200) throw new EngineError('engine_unreachable', `HTTP ${res.status}`);
    const env = (await res.json()) as Envelope;
    if (!env.ok) throw new EngineError(env.error.code, env.error.message);
    return env.response;
  }
}

/**
 * System "Save as…" for an exported save (Tauri desktop and Android). The
 * player picks the destination. Returns a label to show: the path written on
 * desktop; on Android, the requested file name (the system picker may have
 * renamed it on a clash, which the app cannot read back). Returns null if the
 * player cancelled, or undefined outside the Tauri app (browser).
 */
export async function exportSaveAs(slot: string, fileName: string): Promise<string | null | undefined> {
  if (!isTauri()) return undefined;
  const { invoke } = await import('@tauri-apps/api/core');
  try {
    return await invoke<string | null>('export_save_as', { slot, fileName });
  } catch (e) {
    const err = e as ApiError;
    throw new EngineError(err.code ?? 'ipc_error', err.message ?? String(e));
  }
}

export function createClient(): EngineClient {
  return isTauri() ? new TauriClient() : new HttpClient();
}
