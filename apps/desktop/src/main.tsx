import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import './ui/styles.css';
import { App } from './App';
import { Gallery } from './ui/Gallery';

const gallery = import.meta.env.DEV && new URLSearchParams(location.search).has('gallery');

createRoot(document.getElementById('root')!).render(
  <StrictMode>{gallery ? <Gallery /> : <App />}</StrictMode>,
);
