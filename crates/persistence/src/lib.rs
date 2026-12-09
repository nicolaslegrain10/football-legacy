//! SQLite save games.
//!
//! * Versioned schema with forward-only migrations (`PRAGMA user_version`).
//! * Every write is a single transaction.
//! * Overwriting a slot first copies the previous save into `save_backups`.
//! * Each state blob carries a SHA-256 checksum verified on load.
//! * Incompatible saves are detected and never silently overwritten.
//! * Imported and loaded states must pass `GameState::validate` (FOO-16):
//!   an incoherent save is refused with `save_corrupted`, never handed to
//!   the engine.

use fl_domain::contracts::SaveSlotInfo;
use fl_domain::employment::HallOfFameEntry;
use fl_simulation::{GameState, STATE_FORMAT};
use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};
use std::path::Path;

pub const SCHEMA_VERSION: i64 = 2;
pub const BACKUPS_PER_SLOT: i64 = 3;
pub const AUTOSAVE_SLOT: &str = "autosave";
/// Largest save file accepted by `import` (16 MiB). Real saves weigh about 1 MiB.
pub const MAX_IMPORT_BYTES: usize = 16 * 1024 * 1024;
/// Longest save label, in characters.
pub const MAX_LABEL_CHARS: usize = 80;

#[derive(Debug)]
pub enum SaveError {
    Db(rusqlite::Error),
    NotFound(String),
    Corrupted(String),
    Incompatible(String),
    Invalid(String),
    TooLarge(String),
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveError::Db(e) => write!(f, "database error: {e}"),
            SaveError::NotFound(s) => write!(f, "save '{s}' not found"),
            SaveError::Corrupted(s) => write!(f, "save corrupted: {s}"),
            SaveError::Incompatible(s) => write!(f, "incompatible save: {s}"),
            SaveError::Invalid(s) => write!(f, "invalid: {s}"),
            SaveError::TooLarge(s) => write!(f, "too large: {s}"),
        }
    }
}
impl std::error::Error for SaveError {}
impl From<rusqlite::Error> for SaveError {
    fn from(e: rusqlite::Error) -> Self {
        SaveError::Db(e)
    }
}

impl SaveError {
    pub fn code(&self) -> &'static str {
        match self {
            SaveError::Db(_) => "db_error",
            SaveError::NotFound(_) => "save_not_found",
            SaveError::Corrupted(_) => "save_corrupted",
            SaveError::Incompatible(_) => "save_incompatible",
            SaveError::Invalid(_) => "invalid_slot",
            SaveError::TooLarge(_) => "save_too_large",
        }
    }
}

pub type Result<T> = std::result::Result<T, SaveError>;

const MIGRATIONS: &[&str] = &[
    // v1
    r#"
    CREATE TABLE IF NOT EXISTS saves (
        slot TEXT PRIMARY KEY,
        label TEXT NOT NULL,
        player_name TEXT NOT NULL,
        season INTEGER NOT NULL,
        week INTEGER NOT NULL,
        age INTEGER NOT NULL,
        engine_version TEXT NOT NULL,
        data_version TEXT NOT NULL,
        state_format INTEGER NOT NULL,
        saved_at TEXT NOT NULL,
        checksum TEXT NOT NULL,
        state BLOB NOT NULL
    );
    CREATE TABLE IF NOT EXISTS save_backups (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        slot TEXT NOT NULL,
        label TEXT NOT NULL,
        player_name TEXT NOT NULL,
        season INTEGER NOT NULL,
        week INTEGER NOT NULL,
        age INTEGER NOT NULL,
        engine_version TEXT NOT NULL,
        data_version TEXT NOT NULL,
        state_format INTEGER NOT NULL,
        saved_at TEXT NOT NULL,
        checksum TEXT NOT NULL,
        state BLOB NOT NULL,
        backed_up_at TEXT NOT NULL
    );
    CREATE INDEX IF NOT EXISTS idx_backups_slot ON save_backups(slot, id);
    "#,
    // v2 (lot 14): Hall of Fame, shared by every save.
    r#"
    CREATE TABLE IF NOT EXISTS hall_of_fame (
        career_id TEXT PRIMARY KEY,
        legacy REAL NOT NULL,
        entry TEXT NOT NULL,
        recorded_at TEXT NOT NULL
    );
    "#,
];

pub fn checksum(bytes: &[u8]) -> String {
    let d = Sha256::digest(bytes);
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn valid_slot(slot: &str) -> Result<()> {
    let ok = !slot.is_empty()
        && slot.len() <= 40
        && slot
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if ok {
        Ok(())
    } else {
        Err(SaveError::Invalid(format!("slot name '{slot}'")))
    }
}

fn valid_label(label: &str) -> Result<()> {
    let n = label.chars().count();
    if n <= MAX_LABEL_CHARS {
        Ok(())
    } else {
        Err(SaveError::Invalid(format!(
            "label of {n} characters (max {MAX_LABEL_CHARS})"
        )))
    }
}

/// A state the engine can run safely (see `GameState::validate`).
fn coherent(state: GameState) -> Result<GameState> {
    state.validate().map_err(SaveError::Corrupted)?;
    Ok(state)
}

pub struct SaveStore {
    conn: Connection,
}

impl SaveStore {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            if !dir.as_os_str().is_empty() {
                std::fs::create_dir_all(dir).map_err(|e| SaveError::Invalid(e.to_string()))?;
            }
        }
        let conn = Connection::open(path)?;
        Self::init(conn)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.pragma_update(None, "journal_mode", "WAL").ok();
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let mut s = Self { conn };
        s.migrate()?;
        Ok(s)
    }

    pub fn schema_version(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))?)
    }

    fn migrate(&mut self) -> Result<()> {
        let current = self.schema_version()?;
        if current > SCHEMA_VERSION {
            return Err(SaveError::Incompatible(format!(
                "database schema v{current} is newer than supported v{SCHEMA_VERSION}"
            )));
        }
        let tx = self.conn.transaction()?;
        for (i, sql) in MIGRATIONS.iter().enumerate() {
            let v = i as i64 + 1;
            if v > current {
                tx.execute_batch(sql)?;
                tx.pragma_update(None, "user_version", v)?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn integrity_check(&self) -> Result<bool> {
        let r: String = self
            .conn
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
        Ok(r == "ok")
    }

    pub fn save(&mut self, slot: &str, label: &str, state: &GameState) -> Result<SaveSlotInfo> {
        valid_slot(slot)?;
        valid_label(label)?;
        let p = state
            .players
            .get(&state.career.player)
            .ok_or_else(|| SaveError::Corrupted("protagonist missing".into()))?;
        let blob = serde_json::to_vec(state).map_err(|e| SaveError::Invalid(e.to_string()))?;
        let sum = checksum(&blob);
        let tx = self.conn.transaction()?;
        // Backup the previous save of this slot (never lose a save silently).
        tx.execute(
            "INSERT INTO save_backups (slot,label,player_name,season,week,age,engine_version,data_version,state_format,saved_at,checksum,state,backed_up_at)
             SELECT slot,label,player_name,season,week,age,engine_version,data_version,state_format,saved_at,checksum,state,datetime('now') FROM saves WHERE slot=?1",
            params![slot],
        )?;
        tx.execute(
            "DELETE FROM save_backups WHERE slot=?1 AND id NOT IN (SELECT id FROM save_backups WHERE slot=?1 ORDER BY id DESC LIMIT ?2)",
            params![slot, BACKUPS_PER_SLOT],
        )?;
        tx.execute(
            "INSERT INTO saves (slot,label,player_name,season,week,age,engine_version,data_version,state_format,saved_at,checksum,state)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,datetime('now'),?10,?11)
             ON CONFLICT(slot) DO UPDATE SET label=excluded.label, player_name=excluded.player_name, season=excluded.season,
               week=excluded.week, age=excluded.age, engine_version=excluded.engine_version, data_version=excluded.data_version,
               state_format=excluded.state_format, saved_at=excluded.saved_at, checksum=excluded.checksum, state=excluded.state",
            params![
                slot,
                label,
                p.full_name(),
                state.date.season,
                state.date.week,
                p.age,
                state.engine_version,
                state.data_version,
                state.state_format,
                sum,
                blob
            ],
        )?;
        tx.commit()?;
        self.info(slot)?
            .ok_or_else(|| SaveError::NotFound(slot.into()))
    }

    fn row_info(r: &rusqlite::Row<'_>) -> rusqlite::Result<SaveSlotInfo> {
        let state_format: u32 = r.get(8)?;
        Ok(SaveSlotInfo {
            slot: r.get(0)?,
            label: r.get(1)?,
            player_name: r.get(2)?,
            season: r.get(3)?,
            week: r.get(4)?,
            age: r.get(5)?,
            engine_version: r.get(6)?,
            data_version: r.get(7)?,
            saved_at: r.get(9)?,
            compatible: state_format == STATE_FORMAT,
        })
    }

    pub fn info(&self, slot: &str) -> Result<Option<SaveSlotInfo>> {
        Ok(self
            .conn
            .query_row(
                "SELECT slot,label,player_name,season,week,age,engine_version,data_version,state_format,saved_at FROM saves WHERE slot=?1",
                params![slot],
                Self::row_info,
            )
            .optional()?)
    }

    pub fn list(&self) -> Result<Vec<SaveSlotInfo>> {
        let mut st = self.conn.prepare(
            "SELECT slot,label,player_name,season,week,age,engine_version,data_version,state_format,saved_at FROM saves ORDER BY saved_at DESC, slot",
        )?;
        let rows = st.query_map([], Self::row_info)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn load(&self, slot: &str) -> Result<GameState> {
        valid_slot(slot)?;
        let row: Option<(u32, String, Vec<u8>)> = self
            .conn
            .query_row(
                "SELECT state_format, checksum, state FROM saves WHERE slot=?1",
                params![slot],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let (fmt, sum, blob) = row.ok_or_else(|| SaveError::NotFound(slot.into()))?;
        decode(fmt, &sum, &blob)
    }

    /// Number of backup copies kept for a slot (each overwrite adds one, up to the limit).
    pub fn backup_count(&self, slot: &str) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM save_backups WHERE slot=?1",
            [slot],
            |r| r.get(0),
        )?)
    }

    /// Restore the most recent backup of a slot (e.g. after a corrupted save).
    pub fn latest_backup(&self, slot: &str) -> Result<GameState> {
        let row: Option<(u32, String, Vec<u8>)> = self
            .conn
            .query_row(
                "SELECT state_format, checksum, state FROM save_backups WHERE slot=?1 ORDER BY id DESC LIMIT 1",
                params![slot],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let (fmt, sum, blob) =
            row.ok_or_else(|| SaveError::NotFound(format!("backup of {slot}")))?;
        decode(fmt, &sum, &blob)
    }

    /// Deleting keeps a backup: the user can still recover it.
    pub fn delete(&mut self, slot: &str) -> Result<()> {
        valid_slot(slot)?;
        let tx = self.conn.transaction()?;
        let n = tx.execute(
            "INSERT INTO save_backups (slot,label,player_name,season,week,age,engine_version,data_version,state_format,saved_at,checksum,state,backed_up_at)
             SELECT slot,label,player_name,season,week,age,engine_version,data_version,state_format,saved_at,checksum,state,datetime('now') FROM saves WHERE slot=?1",
            params![slot],
        )?;
        if n == 0 {
            return Err(SaveError::NotFound(slot.into()));
        }
        tx.execute("DELETE FROM saves WHERE slot=?1", params![slot])?;
        tx.commit()?;
        Ok(())
    }

    pub fn export(&self, slot: &str) -> Result<String> {
        let s = self.load(slot)?;
        serde_json::to_string(&s).map_err(|e| SaveError::Invalid(e.to_string()))
    }

    /// Imports a save file. Nothing is written unless the file is small
    /// enough, readable, of the current format and coherent.
    pub fn import(&mut self, slot: &str, label: &str, json: &str) -> Result<SaveSlotInfo> {
        valid_slot(slot)?;
        valid_label(label)?;
        if json.len() > MAX_IMPORT_BYTES {
            return Err(SaveError::TooLarge(format!(
                "{} bytes (max {MAX_IMPORT_BYTES})",
                json.len()
            )));
        }
        let s: GameState =
            serde_json::from_str(json).map_err(|e| SaveError::Corrupted(e.to_string()))?;
        if s.state_format != STATE_FORMAT {
            return Err(SaveError::Incompatible(format!(
                "state format {}",
                s.state_format
            )));
        }
        let s = coherent(s)?;
        self.save(slot, label, &s)
    }

    /// Records (or replaces) a retired career in the Hall of Fame.
    pub fn add_to_hall_of_fame(&mut self, entry: &HallOfFameEntry) -> Result<()> {
        let json = serde_json::to_string(entry).map_err(|e| SaveError::Invalid(e.to_string()))?;
        self.conn.execute(
            "INSERT INTO hall_of_fame (career_id, legacy, entry, recorded_at) VALUES (?1, ?2, ?3, datetime('now'))
             ON CONFLICT(career_id) DO UPDATE SET legacy=excluded.legacy, entry=excluded.entry, recorded_at=excluded.recorded_at",
            params![entry.career_id, entry.legacy as f64, json],
        )?;
        Ok(())
    }

    /// Hall of Fame, best legacy first.
    pub fn hall_of_fame(&self) -> Result<Vec<HallOfFameEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT entry, recorded_at FROM hall_of_fame ORDER BY legacy DESC, career_id ASC LIMIT 100",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        let mut out = Vec::new();
        for row in rows {
            let (json, at) = row?;
            let mut e: HallOfFameEntry =
                serde_json::from_str(&json).map_err(|e| SaveError::Corrupted(e.to_string()))?;
            e.recorded_at = at;
            out.push(e);
        }
        Ok(out)
    }

    /// Test helper: stores a state blob as is, with a valid checksum, as an
    /// older version of the game (without validation) could have done.
    #[doc(hidden)]
    pub fn store_unchecked_for_tests(&mut self, slot: &str, json: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO saves (slot,label,player_name,season,week,age,engine_version,data_version,state_format,saved_at,checksum,state)
             VALUES (?1,?1,'?',1,1,13,'0','0',?2,datetime('now'),?3,?4)",
            params![slot, STATE_FORMAT, checksum(json.as_bytes()), json.as_bytes()],
        )?;
        Ok(())
    }

    /// Test helper: tamper with a stored blob.
    #[doc(hidden)]
    pub fn corrupt_for_tests(&mut self, slot: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE saves SET state = X'7B7D' WHERE slot=?1",
            params![slot],
        )?;
        Ok(())
    }
}

fn decode(fmt: u32, sum: &str, blob: &[u8]) -> Result<GameState> {
    if checksum(blob) != sum {
        return Err(SaveError::Corrupted("checksum mismatch".into()));
    }
    if fmt != STATE_FORMAT {
        return Err(SaveError::Incompatible(format!(
            "state format {fmt}, engine expects {STATE_FORMAT}"
        )));
    }
    let state: GameState =
        serde_json::from_slice(blob).map_err(|e| SaveError::Corrupted(e.to_string()))?;
    coherent(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fl_domain::contracts::Command;
    use fl_simulation::autoplay::{default_input, play_season};
    use fl_simulation::Engine;

    fn sample_state() -> GameState {
        let mut e = Engine::new();
        e.apply(&Command::NewCareer {
            input: default_input(7, fl_domain::player::Position::St),
        })
        .unwrap();
        e.apply(&Command::AdvanceWeek).ok();
        e.state.unwrap()
    }

    #[test]
    fn roundtrip_is_lossless() {
        let mut store = SaveStore::open_in_memory().unwrap();
        let s = sample_state();
        store.save("slot1", "Test", &s).unwrap();
        let back = store.load("slot1").unwrap();
        assert_eq!(s, back);
        assert!(store.integrity_check().unwrap());
        assert_eq!(store.schema_version().unwrap(), SCHEMA_VERSION);
    }

    #[test]
    fn overwrite_keeps_backup_and_limits_them() {
        let mut store = SaveStore::open_in_memory().unwrap();
        let s = sample_state();
        for i in 0..5 {
            store.save("slot1", &format!("v{i}"), &s).unwrap();
        }
        let n: i64 = store
            .conn
            .query_row(
                "SELECT COUNT(*) FROM save_backups WHERE slot='slot1'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, BACKUPS_PER_SLOT);
        assert!(store.latest_backup("slot1").is_ok());
    }

    #[test]
    fn corrupted_save_is_detected_and_backup_recovers() {
        let mut store = SaveStore::open_in_memory().unwrap();
        let s = sample_state();
        store.save("a", "one", &s).unwrap();
        store.save("a", "two", &s).unwrap();
        store.corrupt_for_tests("a").unwrap();
        assert!(matches!(store.load("a"), Err(SaveError::Corrupted(_))));
        assert_eq!(store.latest_backup("a").unwrap(), s);
    }

    #[test]
    fn delete_keeps_a_backup() {
        let mut store = SaveStore::open_in_memory().unwrap();
        let s = sample_state();
        store.save("x", "x", &s).unwrap();
        store.delete("x").unwrap();
        assert!(store.list().unwrap().is_empty());
        assert!(store.latest_backup("x").is_ok());
        assert!(matches!(store.delete("x"), Err(SaveError::NotFound(_))));
    }

    #[test]
    fn rejects_bad_slot_names_and_incompatible_imports() {
        let mut store = SaveStore::open_in_memory().unwrap();
        let s = sample_state();
        assert!(store.save("../evil", "x", &s).is_err());
        let mut v: serde_json::Value = serde_json::to_value(&s).unwrap();
        v["state_format"] = serde_json::json!(999);
        assert!(matches!(
            store.import("imp", "x", &v.to_string()),
            Err(SaveError::Incompatible(_))
        ));
    }

    fn exported_with(f: impl FnOnce(&mut serde_json::Value)) -> String {
        let mut v = serde_json::to_value(sample_state()).unwrap();
        f(&mut v);
        v.to_string()
    }

    fn slot_count(store: &SaveStore) -> usize {
        store.list().unwrap().len()
    }

    #[test]
    fn import_refuses_an_unknown_club_without_writing() {
        // FOO-16: `club = 65000` used to be accepted, then panicked on load.
        let mut store = SaveStore::open_in_memory().unwrap();
        let json = exported_with(|v| v["club"] = serde_json::json!(65000));
        let err = store.import("imp", "x", &json).unwrap_err();
        assert!(matches!(err, SaveError::Corrupted(_)), "{err}");
        assert_eq!(err.code(), "save_corrupted");
        assert!(err.to_string().contains("65000"));
        assert_eq!(slot_count(&store), 0);
    }

    #[test]
    fn import_refuses_a_missing_protagonist_without_panicking() {
        let mut store = SaveStore::open_in_memory().unwrap();
        let s = sample_state();
        let json = exported_with(|v| {
            v["players"]
                .as_object_mut()
                .unwrap()
                .remove(&s.career.player.to_string());
        });
        let err = store.import("imp", "x", &json).unwrap_err();
        assert_eq!(err.code(), "save_corrupted");
        assert_eq!(slot_count(&store), 0);
    }

    #[test]
    fn import_refuses_an_oversized_file_before_parsing() {
        let mut store = SaveStore::open_in_memory().unwrap();
        // Not even JSON: the size is checked first.
        let json = " ".repeat(MAX_IMPORT_BYTES + 1);
        let err = store.import("imp", "x", &json).unwrap_err();
        assert!(matches!(err, SaveError::TooLarge(_)), "{err}");
        assert_eq!(err.code(), "save_too_large");
        assert_eq!(slot_count(&store), 0);
    }

    #[test]
    fn labels_are_limited_to_80_characters() {
        let mut store = SaveStore::open_in_memory().unwrap();
        let s = sample_state();
        let json = serde_json::to_string(&s).unwrap();
        let long = "é".repeat(MAX_LABEL_CHARS + 1);
        assert!(matches!(
            store.import("imp", &long, &json),
            Err(SaveError::Invalid(_))
        ));
        assert!(matches!(
            store.save("s", &long, &s),
            Err(SaveError::Invalid(_))
        ));
        assert_eq!(slot_count(&store), 0);
        // 80 multi-byte characters are fine.
        let max = "é".repeat(MAX_LABEL_CHARS);
        assert_eq!(store.import("imp", &max, &json).unwrap().label, max);
    }

    #[test]
    fn a_valid_export_imports_and_loads_identically() {
        let mut store = SaveStore::open_in_memory().unwrap();
        let s = sample_state();
        store.save("a", "a", &s).unwrap();
        let json = store.export("a").unwrap();
        store.import("b", "b", &json).unwrap();
        assert_eq!(slot_count(&store), 2);
        assert_eq!(store.load("b").unwrap(), s);
    }

    #[test]
    fn loading_an_incoherent_stored_save_is_refused() {
        // A save written by an older version, before validation existed.
        let mut store = SaveStore::open_in_memory().unwrap();
        let s = sample_state();
        let mut v = serde_json::to_value(&s).unwrap();
        v["players"]
            .as_object_mut()
            .unwrap()
            .remove(&s.career.player.to_string());
        store
            .store_unchecked_for_tests("old", &v.to_string())
            .unwrap();
        let err = store.load("old").unwrap_err();
        assert_eq!(err.code(), "save_corrupted");
        assert!(err.to_string().contains("protagonist"));
        assert!(matches!(store.export("old"), Err(SaveError::Corrupted(_))));
    }

    #[test]
    fn corrupted_imports_never_panic() {
        // Optional fuzz from the ticket: mutate identifiers, never panic.
        let base = serde_json::to_value(sample_state()).unwrap();
        type Mutation = Box<dyn Fn(&mut serde_json::Value)>;
        let mutations: Vec<Mutation> = vec![
            Box::new(|v| v["career"]["player"] = serde_json::json!(4_000_000)),
            Box::new(|v| v["next_player_id"] = serde_json::json!(0)),
            Box::new(|v| v["clubs"][0]["squad"][0] = serde_json::json!(4_000_000)),
            Box::new(|v| v["competition"]["clubs"][0] = serde_json::json!(65000)),
            Box::new(|v| v["competition"]["fixtures"][0]["home"] = serde_json::json!(65000)),
            Box::new(|v| v["clubs"] = serde_json::json!([])),
            Box::new(|v| v["players"] = serde_json::json!({})),
            Box::new(|v| {
                let c = v["clubs"][0].clone();
                v["clubs"].as_array_mut().unwrap().push(c);
            }),
        ];
        for (i, m) in mutations.iter().enumerate() {
            let mut v = base.clone();
            m(&mut v);
            let mut store = SaveStore::open_in_memory().unwrap();
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                store.import("imp", "x", &v.to_string())
            }));
            let r = r.unwrap_or_else(|_| panic!("mutation {i} panicked"));
            assert_eq!(r.unwrap_err().code(), "save_corrupted", "mutation {i}");
            assert_eq!(slot_count(&store), 0, "mutation {i}");
        }
    }

    #[test]
    fn mid_season_save_resumes_identically() {
        let mut store = SaveStore::open_in_memory().unwrap();
        let mut e = Engine::new();
        e.apply(&Command::NewCareer {
            input: default_input(11, fl_domain::player::Position::St),
        })
        .unwrap();
        play_season(&mut e, 1, 25);
        store.save("mid", "mid", e.state.as_ref().unwrap()).unwrap();
        let mut resumed = Engine::from_state(store.load("mid").unwrap());
        play_season(&mut e, 2, 5000);
        play_season(&mut resumed, 2, 5000);
        assert_eq!(e.state, resumed.state);
    }

    #[test]
    fn file_database_persists_across_reopen() {
        let dir = std::env::temp_dir().join(format!("fl-test-{}", std::process::id()));
        let path = dir.join("saves.sqlite");
        let s = sample_state();
        {
            let mut store = SaveStore::open(&path).unwrap();
            store.save("p", "p", &s).unwrap();
        }
        let store = SaveStore::open(&path).unwrap();
        assert_eq!(store.load("p").unwrap(), s);
        std::fs::remove_dir_all(dir).ok();
    }

    fn entry(id: &str, legacy: f32) -> HallOfFameEntry {
        HallOfFameEntry {
            career_id: id.into(),
            name: format!("Player {id}"),
            nationality: "FRA".into(),
            position: fl_domain::player::Position::St,
            retired_season: 20,
            retired_age: 33,
            seasons: 20,
            clubs: vec!["US Bellerive".into()],
            appearances: 300,
            goals: 120,
            assists: 40,
            caps: 10,
            honours: 3,
            legacy,
            recorded_at: String::new(),
        }
    }

    #[test]
    fn hall_of_fame_is_sorted_by_legacy_and_upserted_by_career() {
        let mut store = SaveStore::open_in_memory().unwrap();
        assert!(store.hall_of_fame().unwrap().is_empty());
        store.add_to_hall_of_fame(&entry("a", 100.0)).unwrap();
        store.add_to_hall_of_fame(&entry("b", 250.0)).unwrap();
        store.add_to_hall_of_fame(&entry("a", 300.0)).unwrap();
        let hof = store.hall_of_fame().unwrap();
        assert_eq!(hof.len(), 2);
        assert_eq!(hof[0].career_id, "a");
        assert_eq!(hof[0].legacy, 300.0);
        assert!(!hof[0].recorded_at.is_empty());
    }

    #[test]
    fn a_version_1_database_is_migrated_to_the_hall_of_fame_schema() {
        let dir = std::env::temp_dir().join(format!("fl-hof-{}", std::process::id()));
        let path = dir.join("v1.sqlite");
        let _ = std::fs::remove_file(&path);
        std::fs::create_dir_all(&dir).unwrap();
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(MIGRATIONS[0]).unwrap();
            conn.pragma_update(None, "user_version", 1).unwrap();
        }
        let mut store = SaveStore::open(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), 2);
        store.add_to_hall_of_fame(&entry("x", 1.0)).unwrap();
        assert_eq!(store.hall_of_fame().unwrap().len(), 1);
    }
}
