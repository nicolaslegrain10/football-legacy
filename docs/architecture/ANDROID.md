# Android (Tauri 2 mobile)

*English summary at the end.*

## État

| Élément | État |
|---|---|
| Code Rust partagé desktop/mobile (`src-tauri/src/lib.rs`, `tauri::mobile_entry_point`) | Fait |
| Sauvegardes SQLite dans `app_data_dir()` (stockage interne privé de l'app, aucune permission) | Fait |
| Export de sauvegarde sur mobile (`#[cfg(mobile)]`) : fichier écrit dans `<app_data_dir>/exports/` | Fait, provisoire |
| Job CI `android` : APK debug (arm64 + x86_64) et AAB release non signé (arm64), artefact `football-legacy-android` | Fait |
| Installation et test sur émulateur ou appareil (carrière, match, sauvegarde, reprise hors ligne) | **Non fait** |
| Signature release, publication Play Store | **Non fait** (hors périmètre sans accord) |
| Icônes Android à la charte (le projet généré utilise les icônes par défaut de Tauri) | Non fait |

## Choix

- **Identifiant** : `dev.footballlegacy.app` (champ `identifier` de `tauri.conf.json`), `minSdkVersion` 24 (Android 7.0).
- **Permissions** : celles du gabarit Tauri uniquement (`INTERNET`, utilisée par le webview en développement). Le jeu fonctionne hors ligne : moteur, données (`game-data` embarquées) et SQLite sont dans la bibliothèque native.
- **SQLite** : `rusqlite` en mode `bundled`, compilé par le NDK pour chaque ABI.
- **Projet Gradle** : `apps/desktop/src-tauri/gen/` est ignoré par Git ; la CI le régénère avec `tauri android init --ci` (version de `@tauri-apps/cli` figée par `pnpm-lock.yaml`). Une personnalisation Gradle durable (signature, icônes) imposera de versionner `gen/android`.
- **Export** : sur Android, le sélecteur de fichier renvoie une URI `content://` que `std::fs` ne sait pas écrire ; l'export va donc dans le dossier de l'app. Le partage vers un dossier utilisateur (Storage Access Framework ou `tauri-plugin-fs`) reste à faire.
- **Secrets** : aucun keystore ni mot de passe dans le dépôt. L'AAB produit en CI n'est pas signé.

## Build reproductible

Versions : JDK 17 (Temurin), Android SDK (plateforme et build-tools installés par Gradle), NDK `27.2.12479018`, Rust stable avec les cibles `aarch64-linux-android` et `x86_64-linux-android`, Node 22, pnpm 10.

```bash
# Prérequis : ANDROID_HOME, NDK_HOME=$ANDROID_HOME/ndk/27.2.12479018, JAVA_HOME (JDK 17)
rustup target add aarch64-linux-android x86_64-linux-android
pnpm install --frozen-lockfile
cd apps/desktop
pnpm tauri android init --ci
pnpm tauri android build --debug --apk --target aarch64 x86_64   # APK debug installable
pnpm tauri android build --aab --target aarch64                   # AAB release non signé
# Sorties : src-tauri/gen/android/app/build/outputs/{apk,bundle}/
adb install -r src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
```

Pour signer l'AAB : créer un keystore **hors du dépôt**, puis fournir le chemin et les mots de passe par variables d'environnement ou secrets CI (jamais commités).

---

## English summary

The Tauri shell is now a library (`fl_desktop_lib`) with a `mobile_entry_point`, so the same code builds for desktop and Android. Saves stay in `app_data_dir()` (private internal storage on Android, no permission). On mobile, "Save as…" writes to `<app_data_dir>/exports/` because the Android picker returns `content://` URIs. The CI job `android` regenerates the Gradle project (`tauri android init --ci`) and builds a debug APK (arm64 + x86_64) and an unsigned release AAB (arm64), uploaded as the `football-legacy-android` artifact. Not done yet: on-device testing, release signing (keystore kept outside Git), Play Store publishing, branded Android icons. Build steps: see the command block above.
