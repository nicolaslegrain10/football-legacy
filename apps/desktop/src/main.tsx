import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import './ui/styles.css';
import { App } from './App';
import { Gallery } from './ui/Gallery';
import { QteLab } from './ui/QteLab';
import type { QteKind } from '@fl/game-contracts';

const params = new URLSearchParams(location.search);
const gallery = import.meta.env.DEV && params.has('gallery');
const qteLab = import.meta.env.DEV ? (params.get('qte-lab') as QteKind | null) : null;

createRoot(document.getElementById('root')!).render(
  <StrictMode>{qteLab ? <QteLab kind={qteLab} /> : gallery ? <Gallery /> : <App />}</StrictMode>,
);
