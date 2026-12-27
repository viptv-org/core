use super::*;
use crate::playback::{PAST_LENGTH_MILLIS, PlaybackRecord, kept_length, reached_completion};

const LONGEST_MILLIS: u64 = 7 * 24 * 3600 * 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Correction {
    Watched,
    Unwatched,
    Position(u64),
}

#[derive(Clone, Copy, Debug)]
pub enum Save {
    Played { position_millis: u64, duration_millis: u64 },
    Corrected { correction: Correction, duration_millis: u64, stays_removed_since: Option<u64> },
}

pub(super) struct Place {
    pub position_millis: u64,
    pub duration_millis: u64,
    pub updated_at_millis: u64,
    pub times_watched: Option<u64>,
    pub completed_at_millis: Option<u64>,
}

impl Save {
    pub(super) fn is_valid(&self) -> bool {
        let (position, duration) = match *self {
            Self::Played { position_millis, duration_millis } => {
                if duration_millis > 0 && position_millis > duration_millis.saturating_add(PAST_LENGTH_MILLIS) {
                    return false;
                }
                (position_millis, duration_millis)
            }
            Self::Corrected { correction: Correction::Position(position), duration_millis, .. } => (position, duration_millis),
            Self::Corrected { duration_millis, .. } => (0, duration_millis),
        };
        position <= LONGEST_MILLIS && duration <= LONGEST_MILLIS
    }

    pub(super) fn is_before_the_start(&self) -> bool {
        matches!(self, Self::Played { position_millis: 0, .. })
    }

    pub(super) fn is_correction(&self) -> bool {
        matches!(self, Self::Corrected { .. })
    }

    pub(super) fn stays_removed_since(&self) -> Option<u64> {
        match self {
            Self::Played { .. } => None,
            Self::Corrected { stays_removed_since, .. } => *stays_removed_since,
        }
    }
}

impl Store {
    pub(super) fn place(
        &self,
        scope: &Scope,
        save: Save,
        old: Option<&PlaybackRecord>,
        stored_at_millis: Option<u64>,
        now_millis: u64,
    ) -> Result<Option<Place>, Error> {
        let stored = old.map_or(0, |old| old.duration_millis);
        let (position_millis, duration_millis, updated_at_millis, completed) = match save {
            Save::Played { position_millis, duration_millis } => {
                if old.is_some_and(|old| old.stays_finished(position_millis, duration_millis, now_millis)) {
                    return Ok(None);
                }
                let duration = kept_length(position_millis, duration_millis, stored);
                let at = playback::monotonic_timestamp(stored_at_millis, now_millis);
                (position_millis, duration, at, reached_completion(position_millis, duration))
            }
            Save::Corrected { correction, duration_millis, .. } => {
                let duration = if stored > 0 { stored } else { duration_millis };
                let position = match correction {
                    Correction::Watched => duration,
                    Correction::Unwatched => 0,
                    Correction::Position(position) if duration > 0 && position > duration => return Err(Error::InvalidQuery),
                    Correction::Position(position) => position,
                };
                let at = now_millis.max(self.last_activity(scope)?.saturating_add(1));
                (position, duration, at, correction == Correction::Watched || reached_completion(position, duration))
            }
        };
        let corrected = save.is_correction();
        let was_completed = old.is_some_and(|old| {
            if corrected {
                old.completed_at_millis.is_some()
            } else {
                reached_completion(old.position_millis, old.duration_millis)
            }
        });
        let completed_before = old.and_then(|old| old.completed_at_millis);
        Ok(Some(Place {
            position_millis,
            duration_millis,
            updated_at_millis,
            times_watched: match old {
                None => Some(u64::from(completed)),
                Some(old) => old.times_watched.map(|count| match (was_completed, completed) {
                    (false, true) => count.saturating_add(1),
                    (true, false) if corrected => count.saturating_sub(1),
                    _ => count,
                }),
            },
            completed_at_millis: match (completed, corrected) {
                (true, true) => completed_before.or(Some(updated_at_millis)),
                (true, false) => Some(updated_at_millis),
                (false, true) => None,
                (false, false) => completed_before,
            },
        }))
    }

    fn last_activity(&self, scope: &Scope) -> Result<u64, Error> {
        self.db
            .query_row(
                "SELECT COALESCE(MAX(updated_at_millis),0) FROM (SELECT updated_at_millis FROM engine_playback WHERE connection=?1 AND account=?2 AND profile=?3 UNION ALL SELECT updated_at_millis FROM engine_scoped_records WHERE connection=?1 AND account=?2 AND profile=?3 AND record_kind='playback')",
                params![scope.connection_id, scope.account_id, scope.profile_id],
                |row| row.get(0),
            )
            .map_err(|_| Error::Storage)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        presentation::Card,
        store::series::tests::{episode, series, setup},
    };

    fn correct(store: &mut Store, scope: &Scope, card: &Card, correction: Correction, at: u64) -> Result<PlaybackRecord, Error> {
        let save = Save::Corrected { correction, duration_millis: 0, stays_removed_since: None };
        store.save_place(scope, card, None, save, at)?;
        Ok(store.playback_for_origin(scope, card)?.unwrap())
    }

    #[test]
    fn the_times_watched_follow_a_correction() {
        let (mut store, scope, origin) = setup();
        let film = series("film", &origin);
        let mut times = vec![];
        for (at, correction) in [
            Correction::Watched,
            Correction::Watched,
            Correction::Unwatched,
            Correction::Unwatched,
            Correction::Position(40),
            Correction::Watched,
        ]
        .into_iter()
        .enumerate()
        {
            let record = correct(&mut store, &scope, &film, correction, 10 + at as u64).unwrap();
            times.push((record.times_watched, record.completed_at_millis));
        }
        assert_eq!(
            times,
            [(Some(1), Some(10)), (Some(1), Some(10)), (Some(0), None), (Some(0), None), (Some(0), None), (Some(1), Some(15))]
        );
    }

    #[test]
    fn a_correction_is_newer_than_everything_played() {
        let (mut store, scope, origin) = setup();
        let show = series("show", &origin);
        store.record_playback(&scope, &episode(&show, 1, 1), 50, 100, 10).unwrap();
        store.record_playback(&scope, &episode(&series("ahead", &origin), 1, 1), 50, 100, 900).unwrap();
        let record = correct(&mut store, &scope, &episode(&show, 1, 1), Correction::Watched, 20).unwrap();
        assert_eq!(record.updated_at_millis, 901);
        assert_eq!(store.history(&scope, 1).unwrap()[0].identity, record.identity);
    }

    #[test]
    fn a_refused_correction_changes_nothing() {
        let (mut store, scope, origin) = setup();
        let watched = episode(&series("show", &origin), 1, 1);
        store.record_playback(&scope, &watched, 50, 100, 10).unwrap();
        store.remove_played_title(&scope, &watched, 20).unwrap();
        let before = store.playback_for_origin(&scope, &watched).unwrap().unwrap();
        let unchanged = |store: &Store, context: &str| {
            let after = store.playback_for_origin(&scope, &watched).unwrap().unwrap();
            assert_eq!(serde_json::to_value(&after).unwrap(), serde_json::to_value(&before).unwrap(), "{context}");
            assert_eq!(store.played_titles(&scope).unwrap()[0].stays_removed_since(), Some(20), "{context}");
        };
        assert!(correct(&mut store, &scope, &watched, Correction::Position(101), 30).is_err());
        unchanged(&store, "past the end");

        store.db.execute_batch("CREATE TRIGGER full BEFORE INSERT ON engine_removed_plays BEGIN SELECT RAISE(ABORT,'full'); END").unwrap();
        let save = Save::Corrected { correction: Correction::Watched, duration_millis: 0, stays_removed_since: Some(20) };
        assert!(store.save_place(&scope, &watched, None, save, 30).is_err());
        unchanged(&store, "the removal could not be kept");
    }

    #[test]
    fn a_store_from_before_corrections_keeps_its_removals() {
        let (mut store, scope, origin) = setup();
        let watched = episode(&series("show", &origin), 1, 1);
        store.record_playback(&scope, &watched, 50, 100, 10).unwrap();
        store.db.execute_batch("ALTER TABLE engine_removed_plays DROP COLUMN marked_at_millis").unwrap();
        store.db.execute(
            "INSERT INTO engine_removed_plays SELECT connection,account,profile,identity_scope,kind,identity_id,20 FROM engine_scoped_records WHERE record_kind='playback'",
            [],
        ).unwrap();
        let mut store = Store::from_connection(store.db).unwrap();
        assert_eq!(store.played_titles(&scope).unwrap()[0].stays_removed_since(), Some(20));
        let save = Save::Corrected { correction: Correction::Watched, duration_millis: 0, stays_removed_since: Some(20) };
        store.save_place(&scope, &watched, None, save, 30).unwrap();
        assert_eq!(store.played_titles(&scope).unwrap()[0].stays_removed_since(), Some(20), "marked");
        store.record_playback(&scope, &watched, 50, 100, 40).unwrap();
        assert_eq!(store.played_titles(&scope).unwrap()[0].stays_removed_since(), None, "played again");
    }
}
