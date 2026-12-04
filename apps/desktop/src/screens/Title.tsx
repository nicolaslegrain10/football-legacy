import { useEffect } from 'react';
import { useGame } from '../engine/store';
import { useI18n } from '../i18n';
import { Illustration } from '../ui/Illustration';

export function Title({
  onNew,
  onLoad,
  onSettings,
  onEnter,
  onHallOfFame,
}: {
  onNew: () => void;
  onLoad: () => void;
  onSettings: () => void;
  onEnter: () => void;
  onHallOfFame: () => void;
}) {
  const { t } = useI18n();
  const { send, saves, reachable, busy, view } = useGame();
  useEffect(() => {
    void send({ type: 'list_saves' });
  }, [send]);
  const autosave = saves.find((s) => s.slot === 'autosave' && s.compatible);
  const live = view && view.phase !== 'title' ? view : null;
  const resume = async () => {
    if (live || (autosave && (await send({ type: 'load', slot: autosave.slot })))) onEnter();
  };
  return (
    <div className="title-screen">
      <div className="hero">
        <Illustration scene="strike" shirt="#2563eb" rival="#b91c1c" label={t('ill.strike')} maxWidth={620} />
        <h1>{t('app.title')}</h1>
        <p style={{ fontSize: 'var(--fs-xl)', maxWidth: '24ch' }}>{t('app.tagline')}</p>
      </div>
      <div className="menu">
        {reachable === false && (
          <p className="toast error" role="alert">
            {t('title.engine_unreachable')}
          </p>
        )}
        {(live || autosave) && (
          <button
            className="btn btn-primary"
            disabled={busy}
            onClick={() => void resume()}
            data-testid="continue"
          >
            {t('title.continue')}
            <div
              style={{
                fontSize: 'var(--fs-s)',
                fontFamily: 'var(--font-body)',
                fontWeight: 500,
                marginTop: 4,
              }}
            >
              {live
                ? t('saves.slot_label', {
                    player: `${live.protagonist.first_name} ${live.protagonist.last_name}`,
                    season: live.date.season,
                    week: live.date.week,
                  })
                : t('saves.slot_label', {
                    player: autosave!.player_name,
                    season: autosave!.season,
                    week: autosave!.week,
                  })}
            </div>
          </button>
        )}
        <button
          className={`btn ${live || autosave ? '' : 'btn-primary'}`}
          onClick={onNew}
          disabled={reachable === false}
          data-testid="new-career"
        >
          {t('title.new')}
        </button>
        <button className="btn" onClick={onLoad} disabled={reachable === false || saves.length === 0}>
          {t('title.load')}
        </button>
        <button
          className="btn btn-quiet"
          onClick={onHallOfFame}
          disabled={reachable === false}
          data-testid="hall-of-fame-button"
        >
          {t('title.hall_of_fame')}
        </button>
        <button className="btn btn-quiet" onClick={onSettings}>
          {t('title.settings')}
        </button>
        <p className="faint" style={{ fontSize: 'var(--fs-xs)', marginTop: 12 }}>
          {t('title.offline')}
        </p>
      </div>
    </div>
  );
}
