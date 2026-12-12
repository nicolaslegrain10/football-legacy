# Workflow Linear ↔ Claude Code

Le backlog vivant du projet est dans **Linear**, équipe `FOO` (« Football legacy »). `docs/project/BACKLOG.md` garde l'historique des lots V0.x ; les nouveaux besoins vont dans Linear.

Claude Code traite ce backlog au fil de l'eau avec trois skills **utilisateur**, installées hors du dépôt dans `~/.claude/skills/`. Ce document décrit comment le projet les utilise ; il ne les remplace pas. En cas d'écart, le `SKILL.md` de la skill fait foi pour son déroulé, et le `CLAUDE.md` du dépôt fait foi pour les règles du projet (commandes, tests, interdits).

## Accès

- Linear : connecteur MCP `linear` autorisé dans Claude Code (outils `mcp__linear__*`). La connexion agit au nom du mainteneur.
- GitHub : CLI `gh` authentifiée.
- Association dépôt → équipe → branche de base : `~/.claude/skills/auto-code/config.json` (`FOO`, `main`).

## Rôle des skills

| Skill | Rôle | Écrit dans Linear | Écrit dans le dépôt |
|---|---|---|---|
| `/audit [axes] [--dry-run]` | Audite le dépôt (tech, archi, secu, uiux, discovery) et crée des tickets **Todo** prouvés, format user story + critères Gherkin. | Tickets labellisés `audit` + catégorie. Jamais `auto-code`. | Rien (lecture seule). |
| `/auto-code [FOO-n]` | Traite les tickets **Todo** portant `auto-code` : plan, estimation, code, tests, PR. | Statut, rapport, commentaires, labels de suivi. | Une branche et une PR par ticket. |
| `/cycle [status]` | Orchestre audit → délégation des tickets Urgent/High → `/auto-code` → attente des merges, puis cycle suivant. Coût par cycle. | Ajoute `auto-code` aux tickets d'audit Urgent/High. | Rien directement. |
| `continuous-game-improvement` (dépôt) | Amélioration continue spécifique au jeu (équilibrage, déterminisme, narration). Tout constat retenu devient un ticket Linear. | Tickets sans doublon. | Corrections via le workflow ci-dessous. |

Usage continu : `/loop 15m /auto-code` ou `/loop 30m /cycle`.

## Labels

| Label | Posé par | Sens |
|---|---|---|
| `auto-code` | Le mainteneur (ou `/cycle` pour les tickets d'audit Urgent/High) | Le ticket est confié à `/auto-code`. |
| `auto-code:question` | `/auto-code` | Une question attend une réponse en commentaire. Le ticket n'est pas repris tant qu'il n'y a pas de réponse. |
| `auto-code:blocked` | `/auto-code` | Échec non résolu après trois tentatives (tests, conflit, accès). Le dernier commentaire donne l'erreur exacte. |
| `audit` + `tech` · `archi` · `secu` · `uiux` · `fonctionnel` | `/audit` | Origine et catégorie du ticket. |
| `Bug` · `Improvement` · `Feature` | `/audit` ou le mainteneur | Type de ticket. |

## Statuts

```
Todo ──(démarrage)──▶ In Progress ──(PR ouverte)──▶ In Review ──(merge de la PR)──▶ Done
                         │
                         ├─ question → reste In Progress + auto-code:question
                         └─ échec    → reste In Progress + auto-code:blocked
```

- `Done` n'est **jamais** posé par Claude : c'est le merge de la PR (`Fixes FOO-n`) qui clôture le ticket, après revue (`/review-pr`) ou validation du mainteneur.
- Un ticket entièrement couvert sans changement de code reste `In Review` avec la démonstration critère par critère en commentaire ; le mainteneur décide de le fermer.

## Sélection des tickets

1. Tickets `auto-code:question` qui ont reçu une réponse (commentaire non signé `🤖 **auto-code**`, postérieur à la question) : repris en premier.
2. Tickets `Todo` + `auto-code`, sans `auto-code:question` ni `auto-code:blocked`, triés par priorité (Urgent → Low, « Sans priorité » en dernier), puis du plus ancien au plus récent.
3. **Dépendances** : un ticket bloqué par un autre (relation Linear « blocked by ») non terminé n'est pas démarré ; il est sauté jusqu'au merge du bloquant. Pour qu'une dépendance soit respectée, elle doit être saisie comme relation dans Linear, pas seulement dans le texte.
4. Un ticket à la fois, traité jusqu'au bout avant le suivant.

## Branches, commits et PR

- **Un ticket = une branche = une PR.** Branche : le `gitBranchName` proposé par Linear (ex. `nicolaslegrain10/foo-15-process-integrer-linear-au-workflow`), créée depuis `main` à jour.
- Commits en Conventional Commits citant le ticket : `fix(sim): … (FOO-16)`.
- PR vers `main` : titre = titre du ticket ; description = plan, CR des tests, limites, et `Fixes FOO-n` (modèle : `.github/pull_request_template.md`). Linear lie alors la PR et ses commits au ticket.
- Merge par Claude : seulement via `/review-pr` (ou `/cycle`), en squash, pour une PR approuvée par sa revue sur le SHA de tête, CI verte, `mergeStateStatus=CLEAN`, sans label `no-auto-merge`. Le mainteneur peut bloquer une PR avec `no-auto-merge`. Jamais de push forcé, jamais de release publique sans validation.

## Preuves attendues dans Linear

Le bloc repliable **Rapport auto-code**, en fin de description, est tenu par la skill :

- statut, début, fin, durée, estimation (Story Points + jours-homme ; le champ natif `estimate` est aussi renseigné) ;
- branche et lien de la PR ;
- plan et hypothèses, écrits **avant** de coder ;
- CR des tests : commande, passés / échoués / ignorés, durée, recopiés de la sortie réelle. Une suite qui n'a pas pu tourner est écrite « Non lancée : raison » ;
- modèle, tokens et coût (équivalent tarif API) par passage.

Un commentaire signé résume chaque passage (statut, PR, tests, tokens, durée). La CI GitHub de la PR (`rust`, `frontend`, `e2e`…) est visible depuis la PR liée.

## Reprise de session sans doublon

- L'état vit dans Linear, pas dans la session : statut, labels et rapport suffisent à reprendre.
- Un ticket `In Progress`/`In Review` ou portant `auto-code:question`/`auto-code:blocked` n'est pas re-sélectionné comme nouveau ticket.
- À la reprise, la skill relit le rapport (plan, branche, tokens), rebascule sur la branche existante et la rebase sur `main` si besoin ; elle n'ouvre pas de seconde PR.
- `/audit` relit tous les tickets existants (tous statuts) avant d'en créer, et commente un ticket ouvert plutôt que d'en dupliquer le besoin.
- `/cycle` conserve son état dans `~/.claude/skills/cycle/state/` et reprend à sa phase après redémarrage.

## Commentaires et questions

- Tout commentaire écrit par Claude commence par `🤖 **auto-code**` (ou `🔎 **audit**`), ce qui le distingue des réponses du mainteneur.
- Une ambiguïté bloquante donne **un** commentaire avec des questions numérotées et une réponse par défaut proposée pour chacune, plus le label `auto-code:question`.
- Un blocage donne un commentaire avec l'erreur exacte et ce qui a été tenté, plus le label `auto-code:blocked`.

## Pas de besoin artificiel

- `/audit` exige une preuve vérifiée par constat (`fichier:ligne`, sortie de commande, source) et plafonne à 25 tickets ; il ne délègue rien lui-même.
- `continuous-game-improvement` : si rien n'est justifié, le rapport le dit ; aucun ticket n'est créé « pour avoir quelque chose à faire ».
- `/auto-code` ne traite que ce que le mainteneur (ou `/cycle`, pour Urgent/High) lui a confié.

## Démonstration

Le cycle complet a été exécuté sur des tickets réels, par exemple **FOO-16** « [SECU] Valider la cohérence des sauvegardes importées et chargées » : Todo + `auto-code` → In Progress → PR [#21](https://github.com/nicolaslegrain10/football-legacy/pull/21) (`Fixes FOO-16`, CI verte : rust, frontend, coverage, e2e, native-smoke, desktop) → In Review, rapport et CR des tests dans le ticket. Ce document lui-même a été livré par le même cycle (FOO-15).

## Limites connues

- Les skills sont **personnelles** (`~/.claude/skills/`) : un autre contributeur doit les installer pour reproduire le workflow ; le dépôt n'en garde que la description.
- Les tokens et le coût sont mesurés sur la session locale (sous-agents compris) ; `/cycle` agrège toutes les sessions du dépôt sur sa fenêtre, y compris le travail manuel.
- `tests/a11y.spec.ts` (contraste) échoue de façon intermittente sur `main` : un échec isolé de ce test sur une PR n'est pas forcément imputable à la PR, mais il doit être signalé et ne doit jamais être désactivé.
- La prise en compte des relations « blocked by » dépend de la skill `auto-code` installée ; tant qu'elle ne les lit pas, le mainteneur ne pose `auto-code` que sur des tickets débloqués.
