# Registre des assets et licences

| Asset | Origine | Licence | Usage |
|---|---|---|---|
| Police Barlow / Barlow Condensed | `@fontsource/barlow`, `@fontsource/barlow-condensed` (Jeremy Tribby) | SIL Open Font License 1.1 | Interface (embarquée) |
| Logo et image d'accueil (`apps/desktop/src/assets/title-hero.webp`) | Fournis par le porteur du projet (écusson, joueur de dos n° 10, titre « Football Legacy ») | Projet | Écran titre |
| Icône de l'application (`apps/desktop/src-tauri/icons/`, `apps/desktop/public/favicon.png`) | Dérivée du logo ci-dessus (recadrage carré, ciel prolongé) | Projet | Desktop, onglet du navigateur |
| Écussons des clubs | Générés en CSS à partir des couleurs des données | Projet | Interface |
| Terrain et QTE | Dessinés par code (CSS, Phaser Graphics) | Projet | Interface |
| Effets sonores (`apps/desktop/src/audio/sound.ts`) | Générés par Web Audio à l'exécution ; aucun fichier audio | Projet | Match, QTE, événements, titres |
| Illustrations animées « manga sportif » (`apps/desktop/src/ui/Illustration.tsx`) | Création originale, SVG procédural ; aucun personnage, logo ni motif repris d'une œuvre existante | Projet | Titre, événements, avant-match, actions de match, résultats, bilan |
| Noms de clubs, joueurs, entraîneurs | Fictifs, combinaisons de prénoms et noms courants | Projet | Données |

## Bibliothèques principales
Phaser (MIT), React (MIT), Tauri (MIT/Apache-2.0), rusqlite (MIT) + SQLite (domaine public), serde (MIT/Apache-2.0), ts-rs (MIT), sha2 (MIT/Apache-2.0), tiny_http (MIT/Apache-2.0), proptest (MIT/Apache-2.0).

Aucune photo, aucun logo réel, aucune musique, aucun visage de joueur professionnel. Tout nouvel asset doit être ajouté ici **avant** son intégration ; en cas de licence incertaine, demander une validation.
