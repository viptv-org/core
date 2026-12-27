use super::*;
use std::time::{SystemTime, UNIX_EPOCH};
use viptv_engine::{
    continuation::is_new_episodes_badge,
    playback::{HistoryEntry, PlaybackRecord},
    presentation::Card,
    profile::Scope,
    store::{Correction, Save},
};

#[derive(serde::Serialize)]
struct HistoryRow {
    #[serde(flatten)]
    entry: HistoryEntry,
    position: f64,
    duration: f64,
    watched: bool,
}

impl From<&PlaybackRecord> for HistoryRow {
    fn from(record: &PlaybackRecord) -> Self {
        Self {
            entry: record.into(),
            position: record.position_millis as f64 / 1000.0,
            duration: record.duration_millis as f64 / 1000.0,
            watched: record.completed_at_millis.is_some(),
        }
    }
}

pub(super) fn now_millis() -> Result<u64, CoreError> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| CoreError::Bridge)?
        .as_millis() as u64)
}

#[uniffi::export]
impl LocalEngine {
    pub fn record_progress(
        &self,
        profile: String,
        revision: u64,
        card_json: String,
        position_millis: u64,
        duration_millis: u64,
    ) -> Result<(), CoreError> {
        let card = played_card(&card_json)?;
        let scope = Scope {
            connection_id: "local".into(),
            account_id: "local".into(),
            profile_id: profile,
            revision,
        };
        let now = now_millis()?;
        let mut store = self.store.lock().map_err(|_| CoreError::Bridge)?;
        if !store
            .profile(&scope)
            .map_err(|_| CoreError::Bridge)?
            .is_some_and(|profile| profile.scope == scope)
        {
            return Err(CoreError::InvalidInput);
        }
        self.save_place(&mut store, &scope, card, Save::Played { position_millis, duration_millis }, now)
    }

    pub fn correct_progress(
        &self,
        profile: String,
        card_json: String,
        action: String,
        position_millis: u64,
        duration_millis: u64,
    ) -> Result<String, CoreError> {
        let correction = match action.as_str() {
            "watched" => Correction::Watched,
            "unwatched" => Correction::Unwatched,
            "position" => Correction::Position(position_millis),
            _ => return Err(CoreError::InvalidInput),
        };
        let mut card = played_card(&card_json)?;
        card.badges.retain(|badge| badge != "Watched" && !is_new_episodes_badge(badge));
        let now = now_millis()?;
        let mut store = self.store.lock().map_err(|_| CoreError::Bridge)?;
        let scope = store
            .profile(&local_scope(&profile))
            .map_err(|_| CoreError::Bridge)?
            .ok_or(CoreError::InvalidInput)?
            .scope;
        let stays_removed_since = continuation::stays_removed_since(&store, &scope, &card, now)?;
        let save = Save::Corrected { correction, duration_millis, stays_removed_since };
        self.save_place(&mut store, &scope, card, save, now)?;
        let newest = store.history(&scope, 1).map_err(|_| CoreError::Bridge)?;
        let corrected = newest.first().ok_or(CoreError::Bridge)?;
        serde_json::to_string(&HistoryRow::from(corrected)).map_err(|_| CoreError::Bridge)
    }

    pub fn history(&self, profile: String) -> Result<String, CoreError> {
        let scope = local_scope(&profile);
        let store = self.store.lock().map_err(|_| CoreError::Bridge)?;
        if store
            .profile(&scope)
            .map_err(|_| CoreError::Bridge)?
            .is_none()
        {
            return Err(CoreError::InvalidInput);
        }
        let records = store.history(&scope, 100).map_err(|_| CoreError::Bridge)?;
        serde_json::to_string(&records.iter().map(HistoryRow::from).collect::<Vec<_>>())
            .map_err(|_| CoreError::Bridge)
    }

    pub fn clear_history(&self, profile: String) -> Result<(), CoreError> {
        let scope = local_scope(&profile);
        self.store
            .lock()
            .map_err(|_| CoreError::Bridge)?
            .clear_history(&scope)
            .map_err(|_| CoreError::Bridge)
    }
}

fn played_card(card_json: &str) -> Result<Card, CoreError> {
    if card_json.len() > 32 * 1024 {
        return Err(CoreError::InvalidInput);
    }
    let mut card: Card = serde_json::from_str(card_json).map_err(|_| CoreError::InvalidInput)?;
    if !origins::stremio_card_allowed(&card) {
        return Err(CoreError::InvalidInput);
    }
    origins::strip_reserved_claims(&mut card);
    Ok(card)
}

impl LocalEngine {
    fn save_place(&self, store: &mut Store, scope: &Scope, mut card: Card, save: Save, now: u64) -> Result<(), CoreError> {
        if let Some(origin) = card.metadata_origin.as_ref() {
            if origin.connection_id.as_deref() != Some(card.provider_id.as_str()) {
                return Err(CoreError::InvalidInput);
            }
            match self.fresh_metadata_card(store, scope, &card) {
                Ok(Some(proof)) => {
                    let series = self.verified_series_title(scope, &proof)?;
                    return store
                        .save_verified_place(scope, &proof, series.as_deref(), save, now)
                        .map_err(|_| CoreError::Bridge);
                }
                Ok(None) => {}
                Err(error) => {
                    // A player already issued the old title may continue updating
                    // its exact owned stored record after a provider remaps lookup.
                    let record = store
                        .playback_for_origin(scope, &card)
                        .map_err(|_| CoreError::InvalidInput)?
                        .ok_or(error)?;
                    let trusted = record.card();
                    origins::consistent_card(&card, &trusted)?;
                    return store
                        .save_place(scope, &trusted, None, save, now)
                        .map_err(|_| CoreError::Bridge);
                }
            }
        }
        let mut series_title = None;
        if let Some(series) = continuation::known_series(store, scope, &card)? {
            if let Some(episode) = series.episodes.iter().find(|episode| {
                episode.card.identity.id == card.identity.id
                    && episode.card.identity.episode == card.identity.episode
            }) {
                card.title = episode.card.title.clone();
                series_title = Some(series.item.title);
            }
        }
        store
            .save_place(scope, &card, series_title.as_deref(), save, now)
            .map_err(|_| CoreError::Bridge)
    }
}
