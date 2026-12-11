# Android (Tauri 2 mobile)

*English summary at the end.*

## État

| Élément | État |
|---|---|
| Code Rust partagé desktop/mobile (`src-tauri/src/lib.rs`, `tauri::mobile_entry_point`) | Fait |
| Sauvegardes SQLite dans `app_data_dir()` (stockage interne privé de l'app, aucune permission) | Fait |
| Export de sauvegarde : sélecteur système (`ACTION_CREATE_DOCUMENT`, URI `content://`) écrit par `tauri-plugin-fs` ; le joueur choisit le dossier, Android renomme un homonyme au lieu d'écraser | Fait (non vérifié sur appareil) |
| Permission `INTERNET` retirée de la variante release (`tools/android-release-no-internet.sh`), vérifiée en CI par `tools/android-check-permissions.sh` sur le manifeste fusionné | Fait (vérifié par la CI seulement) |
| Tests et clippy de `fl-desktop` en CI (job `native-smoke`), clippy cible `aarch64-linux-android` (job `android`) | Fait |
| Job CI `android-smoke` : émulateur x86_64, installation de l'APK, hors ligne, lancement, processus vivant, texte de l'accueil présent dans l'arbre UI (repli : contenu de la zone applicative de la capture), logcat sans crash, base `saves.sqlite` créée, capture en artefact | Fait (contrôle de lancement seulement) |
| Job CI `android` : APK debug (arm64 + x86_64) et AAB release non signé (arm64), artefact `football-legacy-android` | Fait |
| `android-smoke` : Retour depuis un sous-écran (Paramètres) puis `visibilitychange` sur Accueil et reprise, lus dans logcat via les lignes `[fl-lifecycle] …` de `engine/lifecycle.ts` | Ajouté (FOO-13), vérifié par la CI seulement |
| Parcours complet sur émulateur ou appareil (carrière, match, sauvegarde, relance hors ligne) | **Non fait** : à tester à la main sur appareil (voir ci-dessous) |
| Signature release, publication Play Store | **Non fait** (hors périmètre sans accord) |
| Icônes Android à la charte (le projet généré utilise les icônes par défaut de Tauri) | Non fait |

## Choix

- **Identifiant** : `dev.footballlegacy.app` (champ `identifier` de `tauri.conf.json`), `minSdkVersion` 24 (Android 7.0).
- **Permissions** : aucune en release. Le gabarit Tauri déclare `INTERNET` pour `tauri android dev` (webview sur le serveur Vite) ; la variante release la retire par un manifeste `src/release/AndroidManifest.xml` (`tools:node="remove"`), régénéré après `tauri android init`. Le jeu fonctionne hors ligne : moteur, données (`game-data` embarquées) et SQLite sont dans la bibliothèque native. La variante debug garde `INTERNET`. Risque à confirmer sur appareil : un APK release doit charger l'UI sans réseau (Tauri sert les ressources embarquées).
- **SQLite** : `rusqlite` en mode `bundled`, compilé par le NDK pour chaque ABI.
- **Projet Gradle** : `apps/desktop/src-tauri/gen/` est ignoré par Git ; la CI le régénère avec `tauri android init --ci` (version de `@tauri-apps/cli` figée par `pnpm-lock.yaml`). Une personnalisation Gradle durable (signature, icônes) imposera de versionner `gen/android`.
- **Export** : même code sur desktop et Android. `tauri-plugin-dialog` ouvre le sélecteur système (sur Android, `ACTION_CREATE_DOCUMENT`) ; le fichier est écrit depuis Rust (troncature à l'ouverture) par `tauri-plugin-fs`, qui sait ouvrir les URI `content://`. Le webview n'a aucune permission fichier (`capabilities/default.json` inchangé). Écrasement : le dialogue desktop demande confirmation ; le sélecteur Android ne remplace jamais un fichier existant, il renomme l'homonyme (`nom (1).json`).
- **Secrets** : aucun keystore ni mot de passe dans le dépôt. L'AAB produit en CI n'est pas signé.

## Reste à tester sur appareil

La CI prouve la compilation, le lancement hors ligne sur émulateur et l'absence de `INTERNET` en release. Elle ne prouve pas le parcours joueur. À faire à la main sur un appareil ou un émulateur, avec l'APK debug de l'artefact `football-legacy-android` : installer, passer en mode avion, créer une carrière, jouer un match, quitter, relancer et reprendre la carrière, exporter une sauvegarde vers Téléchargements. Joindre captures et `adb logcat` au ticket FOO-12.

## Build reproductible

Versions : JDK 17 (Temurin), Android SDK (plateforme et build-tools installés par Gradle), NDK `27.2.12479018`, Rust stable avec les cibles `aarch64-linux-android` et `x86_64-linux-android`, Node 22, pnpm 10.

```bash
# Prérequis : ANDROID_HOME, NDK_HOME=$ANDROID_HOME/ndk/27.2.12479018, JAVA_HOME (JDK 17)
rustup target add aarch64-linux-android x86_64-linux-android
pnpm install --frozen-lockfile
cd apps/desktop
pnpm tauri android init --ci
(cd ../.. && tools/android-release-no-internet.sh)     # retire INTERNET de la variante release
pnpm tauri android build --debug --apk --target aarch64 x86_64   # APK debug installable
pnpm tauri android build --aab --target aarch64                   # AAB release non signé
# Sorties : src-tauri/gen/android/app/build/outputs/{apk,bundle}/
adb install -r src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
```

Pour signer l'AAB : créer un keystore **hors du dépôt**, puis fournir le chemin et les mots de passe par variables d'environnement ou secrets CI (jamais commités).

---

## English summary

The Tauri shell is now a library (`fl_desktop_lib`) with a `mobile_entry_point`, so the same code builds for desktop and Android. Saves stay in `app_data_dir()` (private internal storage on Android, no permission). "Save as…" uses the system save dialog on both platforms and writes through `tauri-plugin-fs`, which handles Android `content://` URIs; Android renames a clashing file instead of overwriting. The release variant drops the `INTERNET` permission (checked in CI). CI also runs the `fl-desktop` tests and clippy (desktop and Android target) and an emulator launch check (offline start, process alive, no crash in logcat, save database created). The CI job `android` regenerates the Gradle project (`tauri android init --ci`) and builds a debug APK (arm64 + x86_64) and an unsigned release AAB (arm64), uploaded as the `football-legacy-android` artifact. Not done yet: the full on-device player path (career, match, save, offline relaunch: manual test needed), release signing (keystore kept outside Git), Play Store publishing, branded Android icons. Build steps: see the command block above.
