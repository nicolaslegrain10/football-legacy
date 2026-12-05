import { useEffect, useId, useRef, type ReactNode } from 'react';
import type { ClubView, GameView, MatchEvent } from '@fl/game-contracts';
import { useI18n } from '../i18n';
import { useGame } from '../engine/store';

export function Meter({ label, value, invert = false }: { label: string; value: number; invert?: boolean }) {
  const v = Math.max(0, Math.min(100, value));
  const bad = invert ? v >= 65 : v <= 30;
  const good = invert ? v <= 25 : v >= 70;
  return (
    <div
      className={`meter ${bad ? 'warn' : good ? 'good' : ''}`}
      role="meter"
      aria-label={label}
      aria-valuenow={Math.round(v)}
      aria-valuemin={0}
      aria-valuemax={100}
    >
      <span>{label}</span>
      <span className="num">{Math.round(v)}</span>
      <div className="bar">
        <span style={{ width: `${v}%` }} />
      </div>
    </div>
  );
}

export function Crest({ club }: { club?: ClubView }) {
  if (!club) return null;
  return (
    <span
      className="crest"
      aria-hidden
      style={{ background: `linear-gradient(90deg, ${club.primary_color} 50%, ${club.secondary_color} 50%)` }}
    />
  );
}

export function ChoiceGroup<T extends string>({
  name,
  value,
  options,
  onChange,
  columns = 1,
  label,
}: {
  name: string;
  value: T;
  options: { value: T; label: string; help?: string }[];
  onChange: (v: T) => void;
  columns?: number;
  label: string;
}) {
  const id = useId();
  return (
    <fieldset style={{ border: 0, padding: 0, margin: 0 }}>
      <legend className="dim" style={{ fontSize: 'var(--fs-s)', marginBottom: 6 }} id={id}>
        {label}
      </legend>
      <div
        className="choices"
        style={{ gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))` }}
        role="radiogroup"
        aria-labelledby={id}
      >
        {options.map((o) => (
          <label className="choice" key={o.value} data-testid={`${name}-${o.value}`}>
            <input
              type="radio"
              name={name}
              value={o.value}
              checked={value === o.value}
              onChange={() => onChange(o.value)}
            />
            <strong>{o.label}</strong>
            {o.help && <small>{o.help}</small>}
          </label>
        ))}
      </div>
    </fieldset>
  );
}

export function Modal({ children, labelledBy }: { children: ReactNode; labelledBy: string }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const first = ref.current?.querySelector<HTMLElement>('button:not(:disabled), input, select');
    first?.focus();
  }, []);
  return (
    <div className="overlay">
      <div className="dialog" role="dialog" aria-modal="true" aria-labelledby={labelledBy} ref={ref}>
        {children}
      </div>
    </div>
  );
}

export function Toasts() {
  const { toasts, dismiss } = useGame();
  const { t } = useI18n();
  return (
    <div className="toasts" aria-live="polite">
      {toasts.map((x) => (
        <div
          key={x.id}
          className={`toast ${x.kind}`}
          role={x.kind === 'error' ? 'alert' : 'status'}
          data-testid={`toast-${x.kind}`}
        >
          <span className="toast-text">{t(x.key, x.params)}</span>
          {/* FOO-32: a real button, reachable and operable with the keyboard. */}
          <button
            type="button"
            className="toast-close"
            onClick={() => dismiss(x.id)}
            aria-label={t('common.close')}
            title={t('common.close')}
            data-testid="toast-close"
          >
            <span aria-hidden>×</span>
          </button>
        </div>
      ))}
    </div>
  );
}

export function clubById(view: GameView, id: number): ClubView | undefined {
  return view.clubs.find((c) => c.id === id);
}

export function useEventText() {
  const { t } = useI18n();
  return (e: MatchEvent, names: Record<string, string>) => {
    const player = e.player != null ? names[e.player] : undefined;
    const secondary = e.secondary != null ? names[e.secondary] : undefined;
    if (e.kind === 'goal' && secondary) return t('event.goal_assist', { player, assist: secondary });
    return t(`event.${e.kind}`, { player, secondary });
  };
}

export function signed(n: number, digits = 1, lang = 'en'): string {
  const s = new Intl.NumberFormat(lang, {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
    signDisplay: 'exceptZero',
  }).format(n);
  // Use a plain hyphen-minus for consistency with the rest of the UI.
  return s.replace('\u2212', '-');
}
