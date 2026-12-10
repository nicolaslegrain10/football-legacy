import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render } from '@testing-library/react';
import { ArtScene } from './ArtScene';
import { Illustration } from './Illustration';
import { manifest } from './artManifest';
import type { SceneArt } from './artLoader';

const layer = (name: string) => ({ url: `/x/${name}.webp`, width: 10, height: 6, bytes: 240 });
// In-memory description of loaded layers: no image file is involved.
const art: SceneArt = {
  key: 'strike:',
  layers: { bg: layer('bg'), figure: layer('figure'), fx: layer('fx') },
  bytes: 720,
};
const props = {
  art,
  scene: 'strike' as const,
  shirt: '#2563eb',
  rival: '#b91c1c',
  label: 'strike',
  maxWidth: 460,
  banner: false,
  className: '',
};

afterEach(cleanup);

describe('ArtScene', () => {
  it('stacks the layers and enables parallax and particles by default', () => {
    const { getByRole, getByTestId } = render(<ArtScene {...props} reducedMotion={false} />);
    const root = getByRole('img', { name: 'strike' });
    expect(root.getAttribute('data-render')).toBe('art');
    expect(root.getAttribute('data-parallax')).toBe('on');
    expect(root.querySelectorAll('img').length).toBe(3);
    expect(getByTestId('art-particles').children.length).toBeGreaterThan(0);
  });

  it('disables parallax and particles in reduced-motion', () => {
    const { getByRole, queryByTestId, container } = render(<ArtScene {...props} reducedMotion />);
    const root = getByRole('img', { name: 'strike' });
    expect(root.getAttribute('data-parallax')).toBe('off');
    expect(queryByTestId('art-particles')).toBeNull();
    for (const img of container.querySelectorAll('img'))
      expect((img as HTMLElement).style.transform).toBe('');
  });
});

describe('Illustration fallback', () => {
  it('renders the SVG for every scene while the manifest has no asset', () => {
    for (const s of manifest.scenes) {
      const { getByRole, unmount } = render(
        <Illustration scene={s.id} shirt="#2563eb" label={`l-${s.id}`} />,
      );
      const el = getByRole('img', { name: `l-${s.id}` });
      expect(el.tagName.toLowerCase()).toBe('svg');
      expect(el.getAttribute('data-render')).toBe('svg');
      unmount();
    }
  });

  it('accepts a result variant and still falls back to the SVG', () => {
    const { getByRole } = render(<Illustration scene="dive" variant="save" shirt="#000" label="dive" />);
    expect(getByRole('img', { name: 'dive' }).getAttribute('data-render')).toBe('svg');
  });
});
