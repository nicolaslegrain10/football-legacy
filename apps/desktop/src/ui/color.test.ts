import { describe, expect, it } from 'vitest';
import { contrast, readableInk } from './color';

describe('readable ink on club colours', () => {
  it('keeps the secondary colour when it is readable', () => {
    expect(readableInk('#111827', '#f59e0b')).toBe('#f59e0b');
  });
  it('falls back to black or white otherwise', () => {
    expect(readableInk('#facc15', '#fde68a')).toBe('#0b1a14');
    expect(readableInk('#2563eb', '#3b82f6')).toBe('#ffffff');
  });
  it('always reaches 4.5:1 for the data set colours', () => {
    const pairs: [string, string][] = [
      ['#2563eb', '#f8fafc'],
      ['#7c3aed', '#fde047'],
      ['#059669', '#f8fafc'],
      ['#b91c1c', '#111827'],
      ['#0ea5e9', '#0f172a'],
      ['#16a34a', '#fafafa'],
    ];
    for (const [bg, fg] of pairs) {
      expect(contrast(readableInk(bg, fg), bg)).toBeGreaterThanOrEqual(4.5);
    }
  });
});
