# ADR-0004 — Pont HTTP de développement

**Statut** : Accepté (2026-12)

## Décision
`football-legacy-sim serve` expose la même `GameApi` en HTTP sur 127.0.0.1 pour faire tourner l'UI dans un navigateur (développement, E2E Playwright). Le binaire desktop utilise Tauri IPC.

## Conséquences
Les E2E testent le vrai moteur Rust, sans mock, mais ne couvrent pas le runtime Tauri : il faut des smoke tests natifs séparés (US-020).
