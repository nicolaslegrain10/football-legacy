// Procedural sound effects (Web Audio): no audio file, so nothing to license.
// The engine decides nothing: these cues only react to what the view shows.
import type { MatchView } from '@fl/game-contracts';

export type Cue =
  'whistle' | 'whistle_end' | 'goal_for' | 'goal_against' | 'qte_success' | 'qte_fail' | 'event' | 'fanfare';

export interface SoundSettings {
  volume: number;
  muted: boolean;
}

type Ctx = AudioContext;

class SoundEngine {
  private ctx: Ctx | null = null;
  private master: GainNode | null = null;
  private settings: SoundSettings = { volume: 0.6, muted: false };
  /** Cues played, for tests and debugging. */
  readonly log: Cue[] = [];

  configure(s: SoundSettings) {
    this.settings = s;
    if (this.master) this.master.gain.value = s.muted ? 0 : s.volume;
  }

  private context(): Ctx | null {
    if (this.ctx) return this.ctx;
    const AC = typeof window !== 'undefined' ? (window.AudioContext ?? null) : null;
    if (!AC) return null;
    try {
      this.ctx = new AC();
      this.master = this.ctx.createGain();
      this.master.gain.value = this.settings.muted ? 0 : this.settings.volume;
      this.master.connect(this.ctx.destination);
    } catch {
      this.ctx = null;
    }
    return this.ctx;
  }

  play(cue: Cue) {
    this.log.push(cue);
    if (this.log.length > 50) this.log.shift();
    if (this.settings.muted || this.settings.volume <= 0) return;
    const ctx = this.context();
    if (!ctx || !this.master) return;
    if (ctx.state === 'suspended') void ctx.resume();
    const t = ctx.currentTime + 0.01;
    switch (cue) {
      case 'whistle':
        this.whistle(ctx, t, 0.35);
        break;
      case 'whistle_end':
        this.whistle(ctx, t, 0.3);
        this.whistle(ctx, t + 0.4, 0.3);
        this.whistle(ctx, t + 0.8, 0.7);
        break;
      case 'goal_for':
        this.crowd(ctx, t, 2.2, 0.5);
        this.tone(ctx, 523, t, 0.15, 'triangle', 0.25);
        this.tone(ctx, 659, t + 0.15, 0.15, 'triangle', 0.25);
        this.tone(ctx, 784, t + 0.3, 0.4, 'triangle', 0.25);
        break;
      case 'goal_against':
        this.crowd(ctx, t, 1.2, 0.2);
        this.tone(ctx, 330, t, 0.35, 'sine', 0.2);
        this.tone(ctx, 247, t + 0.3, 0.6, 'sine', 0.2);
        break;
      case 'qte_success':
        this.tone(ctx, 880, t, 0.08, 'square', 0.12);
        this.tone(ctx, 1320, t + 0.08, 0.14, 'square', 0.12);
        break;
      case 'qte_fail':
        this.tone(ctx, 220, t, 0.25, 'sawtooth', 0.12);
        break;
      case 'event':
        this.tone(ctx, 660, t, 0.25, 'sine', 0.15);
        this.tone(ctx, 990, t + 0.12, 0.35, 'sine', 0.1);
        break;
      case 'fanfare':
        [523, 659, 784, 1047].forEach((f, i) => this.tone(ctx, f, t + i * 0.18, 0.3, 'triangle', 0.22));
        this.crowd(ctx, t + 0.4, 2.0, 0.35);
        break;
    }
  }

  private tone(ctx: Ctx, freq: number, at: number, dur: number, type: OscillatorType, gain: number) {
    const o = ctx.createOscillator();
    const g = ctx.createGain();
    o.type = type;
    o.frequency.value = freq;
    g.gain.setValueAtTime(0.0001, at);
    g.gain.exponentialRampToValueAtTime(gain, at + 0.02);
    g.gain.exponentialRampToValueAtTime(0.0001, at + dur);
    o.connect(g).connect(this.master!);
    o.start(at);
    o.stop(at + dur + 0.05);
  }

  private whistle(ctx: Ctx, at: number, dur: number) {
    const o = ctx.createOscillator();
    const lfo = ctx.createOscillator();
    const depth = ctx.createGain();
    const g = ctx.createGain();
    o.frequency.value = 2900;
    lfo.frequency.value = 38;
    depth.gain.value = 120;
    lfo.connect(depth).connect(o.frequency);
    g.gain.setValueAtTime(0.0001, at);
    g.gain.exponentialRampToValueAtTime(0.18, at + 0.02);
    g.gain.setValueAtTime(0.18, at + dur - 0.05);
    g.gain.exponentialRampToValueAtTime(0.0001, at + dur);
    o.connect(g).connect(this.master!);
    o.start(at);
    lfo.start(at);
    o.stop(at + dur + 0.05);
    lfo.stop(at + dur + 0.05);
  }

  /** Crowd roar: filtered noise with a swell. */
  private crowd(ctx: Ctx, at: number, dur: number, gain: number) {
    const len = Math.floor(ctx.sampleRate * dur);
    const buf = ctx.createBuffer(1, len, ctx.sampleRate);
    const data = buf.getChannelData(0);
    // Deterministic pseudo-noise (no Math.random needed for a sound texture).
    let x = 12345;
    for (let i = 0; i < len; i++) {
      x = (x * 1103515245 + 12345) & 0x7fffffff;
      data[i] = (x / 0x7fffffff) * 2 - 1;
    }
    const src = ctx.createBufferSource();
    src.buffer = buf;
    const filter = ctx.createBiquadFilter();
    filter.type = 'bandpass';
    filter.frequency.value = 900;
    filter.Q.value = 0.6;
    const g = ctx.createGain();
    g.gain.setValueAtTime(0.0001, at);
    g.gain.exponentialRampToValueAtTime(gain, at + dur * 0.25);
    g.gain.exponentialRampToValueAtTime(0.0001, at + dur);
    src.connect(filter).connect(g).connect(this.master!);
    src.start(at);
  }
}

export const sound = new SoundEngine();

/** Cues for a change of the live match view (pure, unit-tested). */
export function cuesForMatchUpdate(prev: MatchView | null | undefined, next: MatchView): Cue[] {
  const cues: Cue[] = [];
  const mine = next.protagonist_side;
  if (!prev || prev.fixture.id !== next.fixture.id) {
    cues.push('whistle');
    return cues;
  }
  const forBefore = mine === 'home' ? prev.home_goals : prev.away_goals;
  const forNow = mine === 'home' ? next.home_goals : next.away_goals;
  const againstBefore = mine === 'home' ? prev.away_goals : prev.home_goals;
  const againstNow = mine === 'home' ? next.away_goals : next.home_goals;
  const r = next.last_result;
  if (r && r.intervention !== prev.last_result?.intervention) {
    cues.push(
      ['perfect', 'good'].includes(r.execution)
        ? 'qte_success'
        : r.execution === 'missed'
          ? 'qte_fail'
          : 'qte_success',
    );
  }
  if (forNow > forBefore) cues.push('goal_for');
  if (againstNow > againstBefore) cues.push('goal_against');
  if (next.finished && !prev.finished) cues.push('whistle_end');
  return cues;
}
