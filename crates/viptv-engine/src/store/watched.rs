use super::scoped_library::{Key, raw_key, verified_key};
use super::*;
use crate::{playback::PlaybackRecord, presentation::Card};
use std::collections::{BTreeMap, BTreeSet};

pub const WATCHED: &str = "Watched";
const MOST_BADGES: usize = 32;

pub fn strip_watched(card: &mut Card) {
    card.badges.retain(|badge| !badge.eq_ignore_ascii_case(WATCHED));
}

impl Store {
    pub fn mark_watched<'a>(
        &self,
        scope: &Scope,
        cards: impl IntoIterator<Item = &'a mut Card>,
    ) -> Result<(), Error> {
        let mut shown = Vec::new();
        for card in cards {
            strip_watched(card);
            let episode = card.identity.episode.is_some();
            if episode {
                card.progress = None;
            } else if card.identity.kind != "movie" {
                continue;
            }
            if let (Ok(verified), Ok(raw)) = (verified_key(card), raw_key(card)) {
                shown.push((card, verified, raw));
            }
        }
        if shown.is_empty() {
            return Ok(());
        }
        let ids = shown.iter().flat_map(|(_, verified, raw)| [&verified.2, &raw.2]).collect();
        let places = self.places_with(scope, &ids)?;
        let mut by_key = BTreeMap::new();
        let mut by_lookup = BTreeMap::new();
        for (key, place) in &places {
            keep_newest(&mut by_key, key.clone(), place);
            keep_newest(&mut by_lookup, raw_key(&place.card())?, place);
        }
        for (card, verified, raw) in shown {
            let looked_up = if verified == raw { by_lookup.get(&raw) } else { None };
            let place = [by_key.get(&verified), by_key.get(&raw), looked_up]
                .into_iter()
                .flatten()
                .max_by_key(|place| place.updated_at_millis);
            let Some(place) = place else { continue };
            if place.finished() {
                if card.badges.len() < MOST_BADGES {
                    card.badges.push(WATCHED.into());
                }
            } else if card.identity.episode.is_some() && place.can_resume() {
                card.progress = place.progress();
            }
        }
        Ok(())
    }

    fn places_with(&self, scope: &Scope, ids: &BTreeSet<&String>) -> Result<Vec<(Key, PlaybackRecord)>, Error> {
        self.library_scope(scope, false)?;
        let mut query = self
            .db
            .prepare_cached("SELECT identity_scope,kind,identity_id,value FROM engine_scoped_records WHERE connection=?1 AND account=?2 AND profile=?3 AND record_kind='playback' AND (identity_id IN (SELECT value FROM json_each(?4)) OR lookup_id IN (SELECT value FROM json_each(?4))) UNION ALL SELECT NULL,kind,id,value FROM engine_playback WHERE connection=?1 AND account=?2 AND profile=?3 AND id IN (SELECT value FROM json_each(?4))")
            .map_err(|_| Error::Storage)?;
        let ids = serde_json::to_string(ids).map_err(|_| Error::Storage)?;
        let rows = query
            .query_map(params![scope.connection_id, scope.account_id, scope.profile_id, ids], |row| {
                Ok((
                    row.get::<_, Option<String>>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })
            .map_err(|_| Error::Storage)?;
        let mut places = Vec::new();
        for row in rows {
            let (identity_scope, kind, id, value) = row.map_err(|_| Error::Storage)?;
            let Ok(mut place) = serde_json::from_str::<PlaybackRecord>(&value) else { continue };
            let key = if let Some(identity_scope) = identity_scope {
                Key(identity_scope, kind, id)
            } else {
                place.metadata_origin = None;
                if let Some(card) = &mut place.presentation {
                    card.metadata_origin = None;
                }
                raw_key(&place.card())?
            };
            places.push((key, place));
        }
        Ok(places)
    }
}

fn keep_newest<'a>(places: &mut BTreeMap<Key, &'a PlaybackRecord>, key: Key, place: &'a PlaybackRecord) {
    let held = places.entry(key).or_insert(place);
    if held.updated_at_millis < place.updated_at_millis {
        *held = place;
    }
}
