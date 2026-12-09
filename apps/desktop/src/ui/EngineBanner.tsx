import { useGame } from '../engine/store';
import { useI18n } from '../i18n';

/**
 * Persistent alert shown during a career while the engine does not answer
 * (FOO-32). It stays until a command succeeds again (RG1): "Retry" asks the
 * engine for the current view, "Title screen" leaves the career screens.
 */
export function EngineBanner({ onTitle }: { onTitle: () => void }) {
  const { reachable, busy, retry } = useGame();
  const { t } = useI18n();
  if (reachable !== false) return null;
  return (
    <div className="engine-banner" role="alert" data-testid="engine-lost">
      <p>{t('engine.lost')}</p>
      <div className="engine-banner-actions">
        <button
          type="button"
          className="btn"
          disabled={busy}
          onClick={() => void retry()}
          data-testid="engine-retry"
        >
          {t('engine.retry')}
        </button>
        <button type="button" className="btn btn-quiet" onClick={onTitle} data-testid="engine-to-title">
          {t('engine.to_title')}
        </button>
      </div>
    </div>
  );
}
