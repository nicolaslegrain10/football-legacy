import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/react';
import { I18nProvider } from '../i18n';
import { Meter, signed } from './components';

describe('components', () => {
  it('meter exposes an accessible value', () => {
    render(
      <I18nProvider lang="fr">
        <Meter label="Fatigue" value={72.4} invert />
      </I18nProvider>,
    );
    const m = screen.getByRole('meter', { name: 'Fatigue' });
    expect(m.getAttribute('aria-valuenow')).toBe('72');
    expect(m.className).toContain('warn');
  });
  it('formats signed deltas', () => {
    expect(signed(0.25, 2)).toBe('+0.25');
    expect(signed(-3, 0)).toBe('-3');
    expect(signed(0.7, 1, 'fr')).toBe('+0,7');
  });
});
