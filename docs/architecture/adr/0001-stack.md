# ADR-0001 — Stack technique

**Statut** : Accepté (2026-12)

## Décision
Rust (moteur), React + TypeScript strict (UI), Tauri 2 (desktop), Phaser (QTE), SQLite (sauvegardes), JSON (données), Vite/Vitest/Playwright, GitHub Actions — conforme au cahier des charges.

## Conséquences
Pas de backend distant, pas de microservices. Phaser est limité aux QTE pour garder l'UI accessible et testable en React.
