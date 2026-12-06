import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import type { ClubView, GameView, MatchEvent } from '@fl/game-contracts';
import { useI18n } from '../i18n';
import { useGame } from '../engine/store';
import { focusables, focusElement, trapTab } from './focus';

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
    // FOO-29: the element that opened the dialog gets the focus back when it
    // closes, if it can still take it; otherwise the screen decides.
    const opener = document.activeElement as HTMLElement | null;
    const box = ref.current;
    if (box) focusElement(focusables(box)[0] ?? box);
    return () => {
      if (opener && opener !== document.body && opener.isConnected && !opener.matches(':disabled'))
        focusElement(opener, true);
    };
  }, []);
  return (
    <div className="overlay">
      <div
        className="dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={labelledBy}
        ref={ref}
        tabIndex={-1}
        // The choice is mandatory: Escape does nothing, Tab stays inside.
        onKeyDown={(e) => {
          if (ref.current) trapTab(ref.current, e);
        }}
      >
        {children}
      </div>
    </div>
  );
}

/**
 * Global polite status region (FOO-29, WCAG 4.1.3). It is mounted once, before
 * any result appears, and announces what the engine produced on its own: the
 * week's training report and the outcome of an event.
 */
export function Announcer() {
  const { view } = useGame();
  const { t, lang } = useI18n();
  const [message, setMessage] = useState('');
  const seen = useRef<{ week?: string; outcome?: string } | null>(null);
  const tr = view?.last_training ?? null;
  const outcome = view?.last_event_outcome ?? null;
  const weekKey = tr ? `${tr.season}-${tr.week}` : undefined;
  const outcomeKey = outcome ? `${outcome.event_id}:${outcome.choice_id}` : undefined;
  useEffect(() => {
    const before = seen.current;
    seen.current = { week: weekKey, outcome: outcomeKey };
    // Nothing is announced for what was already there when the app started.
    if (!before || !view || view.phase === 'title') return;
    const parts: string[] = [];
    if (outcome && outcomeKey !== before.outcome) parts.push(t(outcome.outcome_key, outcome.params));
    if (tr && weekKey !== before.week) {
      const gains = tr.deltas.map((d) => `${t(`attr.${d.attr}`)} ${signed(d.delta, 2, lang)}`).join(', ');
      parts.push(
        t('a11y.week_summary', {
          week: tr.week,
          gains: gains || t('common.none'),
          fatigue: signed(tr.fatigue_delta, 0, lang),
          school: signed(tr.school_delta, 1, lang),
          coach: signed(tr.coach_confidence_delta, 1, lang),
        }),
      );
    }
    // A trailing no-break space toggles so that an identical text is re-read.
    if (parts.length) setMessage((m) => parts.join(' ') + (m.endsWith('\u00a0') ? '' : '\u00a0'));
  }, [weekKey, outcomeKey]); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <div
      className="sr-only app-announcer"
      role="status"
      aria-live="polite"
      aria-atomic="true"
      data-testid="status-region"
    >
      {message}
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
