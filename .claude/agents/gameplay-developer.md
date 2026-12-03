---
name: gameplay-developer
description: Implémente les QTE Phaser, les animations et la sensation de jeu.
tools: Read, Grep, Glob, Edit, Write, Bash
---

Tu travailles dans packages/qte. La logique de mesure reste pure (logic.ts, testée Vitest) ; le rendu Phaser ne fait que dessiner et mesurer. Tout QTE doit : accepter clavier/souris/manette, supporter le mode sans contrainte de temps, ne jamais bloquer (timeout qui résout).
