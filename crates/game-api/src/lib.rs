//! Application layer shared by the Tauri shell and the local dev bridge.
//! Routes IPC commands to the engine (gameplay) or the save store (persistence)
//! and handles autosaves. Holds no game rules.

use fl_domain::contracts::{ApiError, Command, Phase, Response, CONTRACT_VERSION};
use fl_persistence::{SaveError, SaveStore, AUTOSAVE_SLOT};
use fl_simulation::Engine;

pub struct GameApi {
    engine: Engine,
    store: SaveStore,
}

fn save_err(e: SaveError) -> ApiError {
    ApiError::new(e.code(), e.to_string())
}

impl GameApi {
    pub fn new(store: SaveStore) -> Self {
        Self {
            engine: Engine::new(),
            store,
        }
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    pub fn handle(&mut self, cmd: Command) -> Result<Response, ApiError> {
        let mut notice = None;
        let mut saves = None;
        let mut export = None;
        let mut hall_of_fame = None;
        match &cmd {
            Command::ListSaves => saves = Some(self.store.list().map_err(save_err)?),
            Command::ListHallOfFame => {
                hall_of_fame = Some(self.store.hall_of_fame().map_err(save_err)?)
            }
            Command::Save { slot, label } => {
                let s = self
                    .engine
                    .state
                    .as_ref()
                    .ok_or_else(|| ApiError::new("no_career", "no career to save"))?;
                if matches!(s.phase, Phase::Match) {
                    return Err(ApiError::new("rejected", "cannot save during a match"));
                }
                self.store.save(slot, label, s).map_err(save_err)?;
                saves = Some(self.store.list().map_err(save_err)?);
                notice = Some("notice.saved".to_string());
            }
            Command::Suspend => {
                // Mid-match states are not saveable (same rule as `Save`): the
                // last autosave stays the restore point. Nothing to do on the
                // title screen either.
                if let Some(s) = &self.engine.state {
                    if !matches!(s.phase, Phase::Match | Phase::Title) {
                        notice = Some(match self.store.save(AUTOSAVE_SLOT, "Autosave", s) {
                            Ok(_) => "notice.autosave_suspend".to_string(),
                            Err(e) => format!("notice.autosave_failed:{}", e.code()),
                        });
                    }
                }
            }
            Command::Load { slot } => {
                let s = self.store.load(slot).map_err(save_err)?;
                if s.data_version != fl_simulation::data::GameData::embedded().version {
                    notice = Some("notice.data_version_changed".to_string());
                }
                self.engine = Engine::from_state(s);
            }
            Command::ExportSave { slot } => {
                export = Some(self.store.export(slot).map_err(save_err)?);
            }
            Command::ImportSave { slot, label, json } => {
                self.store.import(slot, label, json).map_err(save_err)?;
                saves = Some(self.store.list().map_err(save_err)?);
                notice = Some("notice.imported".to_string());
            }
            Command::RestoreBackup { slot } => {
                let s = self.store.latest_backup(slot).map_err(save_err)?;
                self.engine = Engine::from_state(s);
                notice = Some("notice.backup_restored".to_string());
            }
            Command::DeleteSave { slot } => {
                self.store.delete(slot).map_err(save_err)?;
                saves = Some(self.store.list().map_err(save_err)?);
            }
            other => {
                self.engine.apply(other)?;
                if matches!(other, Command::Retire) {
                    if let Some(entry) = self
                        .engine
                        .state
                        .as_ref()
                        .and_then(fl_simulation::legacy::hall_of_fame_entry)
                    {
                        self.store.add_to_hall_of_fame(&entry).map_err(save_err)?;
                    }
                    hall_of_fame = Some(self.store.hall_of_fame().map_err(save_err)?);
                }
                let autosave = matches!(
                    other,
                    Command::NewCareer { .. }
                        | Command::AdvanceWeek
                        | Command::AdvanceUntil { .. }
                        | Command::FinishMatch
                        | Command::StartNextSeason
                        | Command::AnswerOffer { .. }
                        | Command::Retire
                );
                if autosave {
                    if let Some(s) = &self.engine.state {
                        if matches!(s.phase, Phase::Week | Phase::SeasonEnd | Phase::Retired) {
                            if let Err(e) = self.store.save(AUTOSAVE_SLOT, "Autosave", s) {
                                // An autosave failure must not break the game, but is surfaced.
                                notice = Some(format!("notice.autosave_failed:{}", e.code()));
                            }
                        }
                    }
                }
            }
        }
        Ok(Response {
            contract_version: CONTRACT_VERSION,
            view: self.engine.view(),
            saves,
            notice,
            export,
            hall_of_fame,
        })
    }

    /// JSON in, JSON envelope out: `{"ok":true,"response":…}` or `{"ok":false,"error":…}`.
    pub fn handle_json(&mut self, body: &str) -> String {
        let result = serde_json::from_str::<Command>(body)
            .map_err(|e| ApiError::new("bad_request", e.to_string()))
            .and_then(|c| self.handle(c));
        match result {
            Ok(r) => serde_json::json!({ "ok": true, "response": r }).to_string(),
            Err(e) => serde_json::json!({ "ok": false, "error": e }).to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fl_simulation::autoplay::default_input;

    #[test]
    fn full_loop_through_api_with_save_and_restore() {
        let mut api = GameApi::new(SaveStore::open_in_memory().unwrap());
        let r = api
            .handle(Command::NewCareer {
                input: default_input(3, fl_domain::player::Position::St),
            })
            .unwrap();
        assert_eq!(r.view.as_ref().unwrap().phase, Phase::Week);
        // Autosave exists.
        let saves = api.handle(Command::ListSaves).unwrap().saves.unwrap();
        assert!(saves.iter().any(|s| s.slot == AUTOSAVE_SLOT));
        api.handle(Command::Save {
            slot: "manual1".into(),
            label: "Début".into(),
        })
        .unwrap();
        let before = api.engine().state.clone();
        // Play on, then reload.
        if let Some(ev) = api.engine().view().unwrap().pending_event {
            api.handle(Command::ResolveEvent {
                choice: ev.choices[0].id.clone(),
            })
            .unwrap();
        }
        api.handle(Command::AdvanceWeek).unwrap();
        api.handle(Command::Load {
            slot: "manual1".into(),
        })
        .unwrap();
        assert_eq!(api.engine().state, before);
        // Export → import into another slot → identical state.
        let json = api
            .handle(Command::ExportSave {
                slot: "manual1".into(),
            })
            .unwrap()
            .export
            .unwrap();
        api.handle(Command::ImportSave {
            slot: "copy".into(),
            label: "Copie".into(),
            json,
        })
        .unwrap();
        api.handle(Command::Load {
            slot: "copy".into(),
        })
        .unwrap();
        assert_eq!(api.engine().state, before);
        // Delete keeps a backup that can be restored.
        api.handle(Command::DeleteSave {
            slot: "copy".into(),
        })
        .unwrap();
        api.handle(Command::RestoreBackup {
            slot: "copy".into(),
        })
        .unwrap();
        assert_eq!(api.engine().state, before);
        assert!(api
            .handle(Command::ImportSave {
                slot: "bad".into(),
                label: "x".into(),
                json: "{}".into()
            })
            .is_err());
    }

    #[test]
    fn suspend_writes_the_autosave_outside_matches() {
        let mut api = GameApi::new(SaveStore::open_in_memory().unwrap());
        // No career yet: nothing to save, no error.
        assert!(api.handle(Command::Suspend).unwrap().notice.is_none());
        api.handle(Command::NewCareer {
            input: default_input(3, fl_domain::player::Position::St),
        })
        .unwrap();
        // Change the state without an autosaving command, then suspend.
        if let Some(ev) = api.engine().view().unwrap().pending_event {
            api.handle(Command::ResolveEvent {
                choice: ev.choices[0].id.clone(),
            })
            .unwrap();
        }
        let r = api.handle(Command::Suspend).unwrap();
        assert_eq!(r.notice.as_deref(), Some("notice.autosave_suspend"));
        assert_eq!(
            Some(api.store.load(AUTOSAVE_SLOT).unwrap()),
            api.engine().state
        );
        // During a match the autosave is left untouched.
        let before = api.store.load(AUTOSAVE_SLOT).unwrap();
        api.engine.state.as_mut().unwrap().phase = Phase::Match;
        let r = api.handle(Command::Suspend).unwrap();
        assert!(r.notice.is_none());
        assert_eq!(api.store.load(AUTOSAVE_SLOT).unwrap(), before);
    }

    #[test]
    fn json_envelope_reports_errors() {
        let mut api = GameApi::new(SaveStore::open_in_memory().unwrap());
        let out = api.handle_json(r#"{"type":"advance_week"}"#);
        assert!(out.contains(r#""ok":false"#) && out.contains("no_career"));
        let out = api.handle_json("not json");
        assert!(out.contains("bad_request"));
        let out = api.handle_json(r#"{"type":"load","slot":"missing"}"#);
        assert!(out.contains("save_not_found"));
    }

    #[test]
    fn retiring_records_the_career_in_the_hall_of_fame() {
        let mut api = GameApi::new(SaveStore::open_in_memory().unwrap());
        api.handle(Command::NewCareer {
            input: default_input(3, fl_domain::player::Position::St),
        })
        .unwrap();
        let r = api.handle(Command::ListHallOfFame).unwrap();
        assert_eq!(r.hall_of_fame.unwrap().len(), 0);
        // Fast-forward to a season review, then make the character a veteran.
        for _ in 0..40 {
            let v = api.handle(Command::GetView).unwrap().view.unwrap();
            if v.phase == Phase::SeasonEnd {
                break;
            }
            let cmd = match &v.pending_event {
                Some(ev) => Command::ResolveEvent {
                    choice: ev.choices.iter().find(|c| c.available).unwrap().id.clone(),
                },
                None => Command::AdvanceUntil {
                    target: fl_domain::contracts::AdvanceTarget::SeasonEnd,
                },
            };
            api.handle(cmd).unwrap();
        }
        assert!(api.handle(Command::Retire).is_err(), "too young");
        api.engine.state.as_mut().unwrap().protagonist_mut().age = 34;
        let r = api.handle(Command::Retire).unwrap();
        assert_eq!(r.view.unwrap().phase, Phase::Retired);
        let hof = r.hall_of_fame.unwrap();
        assert_eq!(hof.len(), 1);
        assert_eq!(hof[0].retired_age, 34);
        // Autosaved as retired.
        let saved = api.store.load(AUTOSAVE_SLOT).unwrap();
        assert_eq!(saved.phase, Phase::Retired);
    }
}
