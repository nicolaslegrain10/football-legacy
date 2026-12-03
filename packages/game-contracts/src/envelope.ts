import type { ApiError } from './generated/ApiError';
import type { Response } from './generated/Response';

/** Envelope returned by the HTTP dev bridge (`football-legacy-sim serve`). */
export type Envelope = { ok: true; response: Response } | { ok: false; error: ApiError };

/** Must match `CONTRACT_VERSION` in crates/domain/src/contracts.rs. */
export const CONTRACT_VERSION = 1;
