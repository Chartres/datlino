//! Progress and calibration.
//!
//! We finalise a session by aggregating its attempts, updating the user's
//! n-gram stats and baselines, and stamping the session's accuracy next to
//! the student's pre-session forecast (the `calibration` table).
//!
//! Level, XP, the streak and badges were removed on 9 Dec 2026 (SIGNATURE.md
//! proposal 1). Their columns and the `badge` table stay in the database,
//! unread, so old data is left as it was.

use anyhow::Result;
use chrono::Local;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::db::now_unix;
use crate::fsrs;
use crate::lessons;
use crate::pedagogy::{self, Keystroke};

/// One recorded attempt. The frontend sends this verbatim at session end.
#[derive(Debug, Clone, Deserialize)]
pub struct AttemptRecord {
    pub chunk_id: Option<i64>,
    pub target_text: String,
    pub started_at_ms: u64,
    pub finished_at_ms: u64,
    pub keystrokes: Vec<Keystroke>,
    pub completed: bool,
}

/// When a Lesson session meets its target bar, we stamp it here so the
/// next lesson unlocks. `lesson_mastered_this_session` is the id the
/// student just passed (if any) and surfaces on the summary screen.
#[derive(Debug, Clone, Serialize)]
pub struct LessonProgressRow {
    pub lesson_id: String,
    pub first_passed_at: Option<i64>,
    pub best_wpm: f64,
    pub best_accuracy: f64,
    pub attempts: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct SessionSummary {
    pub session_id: i64,
    pub wpm: f64,
    pub accuracy_pct: f64,
    pub words_typed: i64,
    pub characters_typed: i64,
    pub sentences_completed: i64,
    pub sentences_attempted: i64,
    pub weak_preview: Vec<pedagogy::WeakNgram>,
    /// Populated when the session was an IntroLesson and the student just
    /// crossed the lesson's mastery bar this session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lesson_mastered: Option<String>,
    /// Populated whenever IntroLesson progress advanced (even without
    /// full mastery) so the UI can show "nová série na lekci X".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lesson_progress: Option<LessonProgressRow>,
}

pub fn finalize_session(
    conn: &mut Connection,
    user_id: i64,
    session_id: i64,
    attempts: &[AttemptRecord],
) -> Result<SessionSummary> {
    // --- 1. Persist attempts + fold keystrokes into pedagogy stats ---
    let mut characters_typed = 0i64;
    let mut correct_chars = 0i64;
    let mut sentences_completed = 0i64;

    for a in attempts {
        let correct = a.keystrokes.iter().filter(|k| k.correct).count() as i64;
        let total = a.keystrokes.len() as i64;
        characters_typed += total;
        correct_chars += correct;
        if a.completed {
            sentences_completed += 1;
        }
        let wpm = attempt_wpm(a);
        let acc = if total == 0 { 0.0 } else { correct as f64 / total as f64 };
        let blob = serde_json::to_vec(&a.keystrokes)?;

        conn.execute(
            "INSERT INTO attempt(session_id, chunk_id, started_at, finished_at, wpm, accuracy, target_text, keystroke_log)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                session_id,
                a.chunk_id,
                (a.started_at_ms / 1000) as i64,
                (a.finished_at_ms / 1000) as i64,
                wpm,
                acc,
                &a.target_text,
                blob,
            ],
        )?;

        pedagogy::update_stats(conn, user_id, &a.keystrokes)?;

        // FSRS scheduling — only chunks backed by real source material.
        // Generated drills (lessons, diacritic drills) don't need spaced
        // repetition; they live in their own unlock curriculum.
        if let Some(chunk_id) = a.chunk_id {
            let grade = fsrs::grade_from_attempt(acc * 100.0, wpm, 90.0, 40.0);
            update_fsrs(conn, user_id, chunk_id, grade)?;
        }
    }

    // --- 2. Session totals ---
    let accuracy_pct = if characters_typed == 0 {
        0.0
    } else {
        (correct_chars as f64 / characters_typed as f64) * 100.0
    };
    let total_elapsed_ms: u64 = attempts
        .iter()
        .map(|a| a.finished_at_ms.saturating_sub(a.started_at_ms))
        .sum();
    let minutes = (total_elapsed_ms as f64) / 60_000.0;
    let wpm = if minutes > 0.0 {
        (characters_typed as f64 / 5.0) / minutes
    } else {
        0.0
    };
    let words_typed = (characters_typed as f64 / 5.0).round() as i64;

    // --- 3. Update user profile (session count, baselines) ---
    let profile_before = read_profile(conn, user_id)?;
    let today = Local::now().date_naive();
    let total_sessions = profile_before.total_sessions + 1;

    let wpm_baseline = blended_baseline(profile_before.wpm_baseline, wpm);
    let accuracy_baseline = blended_baseline(profile_before.accuracy_baseline, accuracy_pct);

    conn.execute(
        "UPDATE user_profile
         SET last_session_date = ?1,
             total_sessions = ?2,
             wpm_baseline = ?3,
             accuracy_baseline = ?4
         WHERE id = ?5",
        params![
            today.to_string(),
            total_sessions,
            wpm_baseline,
            accuracy_baseline,
            user_id,
        ],
    )?;

    // --- 4. Calibration: put the result next to the forecast, if one was made.
    // The reflection may overwrite it with the same number later.
    conn.execute(
        "UPDATE calibration SET actual_accuracy_pct = ?1 WHERE session_id = ?2",
        params![accuracy_pct, session_id],
    )?;

    // --- 4b. Intro lesson progress (only for IntroLesson sessions) ---
    let (lesson_mastered, lesson_progress) =
        update_intro_lesson_progress(conn, user_id, session_id, attempts, wpm, accuracy_pct)?;

    // --- 5. Write summary + finalise session row ---
    let weak_preview = pedagogy::weak_ngrams(conn, user_id, 5)?;
    let summary = SessionSummary {
        session_id,
        wpm,
        accuracy_pct,
        words_typed,
        characters_typed,
        sentences_completed,
        sentences_attempted: attempts.len() as i64,
        weak_preview,
        lesson_mastered,
        lesson_progress,
    };
    let summary_json = serde_json::to_string(&summary)?;
    conn.execute(
        "UPDATE session SET finished_at = ?1, summary_json = ?2 WHERE id = ?3",
        params![now_unix(), summary_json, session_id],
    )?;

    Ok(summary)
}

fn attempt_wpm(a: &AttemptRecord) -> f64 {
    let ms = a.finished_at_ms.saturating_sub(a.started_at_ms);
    if ms == 0 {
        return 0.0;
    }
    let chars = a.keystrokes.len() as f64;
    (chars / 5.0) / (ms as f64 / 60_000.0)
}

fn blended_baseline(previous: Option<f64>, observed: f64) -> f64 {
    match previous {
        Some(p) => 0.7 * p + 0.3 * observed,
        None => observed,
    }
}

#[derive(Debug, Default)]
struct Profile {
    total_sessions: i64,
    wpm_baseline: Option<f64>,
    accuracy_baseline: Option<f64>,
}

fn read_profile(conn: &Connection, user_id: i64) -> Result<Profile> {
    let p = conn.query_row(
        "SELECT total_sessions, wpm_baseline, accuracy_baseline
         FROM user_profile WHERE id = ?1",
        params![user_id],
        |r| {
            Ok(Profile {
                total_sessions: r.get(0)?,
                wpm_baseline: r.get(1)?,
                accuracy_baseline: r.get(2)?,
            })
        },
    )?;
    Ok(p)
}

/// Update `intro_lesson_progress` when this session was an IntroLesson.
/// Bumps attempts, tracks personal best WPM/accuracy, and stamps
/// `first_passed_at` the first time the lesson's target bar is cleared.
fn update_intro_lesson_progress(
    conn: &rusqlite::Connection,
    user_id: i64,
    session_id: i64,
    attempts: &[AttemptRecord],
    wpm: f64,
    accuracy_pct: f64,
) -> Result<(Option<String>, Option<LessonProgressRow>)> {
    let mode: String = conn
        .query_row(
            "SELECT mode FROM session WHERE id = ?1",
            rusqlite::params![session_id],
            |r| r.get(0),
        )
        .unwrap_or_default();
    if mode != "intro_lesson" {
        return Ok((None, None));
    }
    // Each attempt.target_text came out of a lesson generator; the
    // session.pinned_sources / sentences carry the lesson id in
    // source_path (lesson://<id>). Recover it from the first attempt by
    // walking back to the source_path stored on the session's attempts
    // via target_text — actually we only persist target_text. Easier:
    // read the lesson id out of the first attempt whose chunk_id is
    // NULL and source_path-style marker lives in session row. For MVP,
    // scan curriculum drills for an exact match with the first attempt.
    let Some(first) = attempts.first() else {
        return Ok((None, None));
    };
    let lesson_id: Option<String> =
        lessons::curriculum().into_iter().find_map(|lesson| {
            let drills = (lesson.drills)();
            if drills.iter().any(|d| d.text == first.target_text) {
                Some(lesson.meta.id.to_string())
            } else {
                None
            }
        });
    let Some(lesson_id) = lesson_id else {
        return Ok((None, None));
    };
    let Some(lesson) = lessons::lesson_by_id(&lesson_id) else {
        return Ok((None, None));
    };

    // Upsert the row.
    conn.execute(
        "INSERT INTO intro_lesson_progress(user_id, lesson_id, best_wpm, best_accuracy, attempts)
         VALUES (?1, ?2, ?3, ?4, 1)
         ON CONFLICT(user_id, lesson_id) DO UPDATE SET
             best_wpm = MAX(best_wpm, excluded.best_wpm),
             best_accuracy = MAX(best_accuracy, excluded.best_accuracy),
             attempts = attempts + 1",
        rusqlite::params![user_id, &lesson_id, wpm, accuracy_pct],
    )?;

    let passed_before: Option<i64> = conn
        .query_row(
            "SELECT first_passed_at FROM intro_lesson_progress WHERE user_id = ?1 AND lesson_id = ?2",
            rusqlite::params![user_id, &lesson_id],
            |r| r.get(0),
        )
        .ok()
        .flatten();

    let mut mastered_now = None;
    if accuracy_pct >= lesson.meta.target_accuracy
        && wpm >= lesson.meta.target_wpm
        && passed_before.is_none()
    {
        conn.execute(
            "UPDATE intro_lesson_progress
             SET first_passed_at = ?1
             WHERE user_id = ?2 AND lesson_id = ?3",
            rusqlite::params![now_unix(), user_id, &lesson_id],
        )?;
        mastered_now = Some(lesson_id.clone());
    }

    let row: LessonProgressRow = conn.query_row(
        "SELECT lesson_id, first_passed_at, best_wpm, best_accuracy, attempts
         FROM intro_lesson_progress WHERE user_id = ?1 AND lesson_id = ?2",
        rusqlite::params![user_id, &lesson_id],
        |r| {
            Ok(LessonProgressRow {
                lesson_id: r.get(0)?,
                first_passed_at: r.get(1)?,
                best_wpm: r.get(2)?,
                best_accuracy: r.get(3)?,
                attempts: r.get(4)?,
            })
        },
    )?;
    Ok((mastered_now, Some(row)))
}

#[derive(Debug, Serialize)]
pub struct LessonListItem {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub target_accuracy: f64,
    pub target_wpm: f64,
    /// Human-readable Czech rendering of the target — what to show
    /// students who don't yet know what WPM means. The raw numbers
    /// stay above as a fallback for adults / power users.
    pub target_human: String,
    pub unlocked: bool,
    pub passed: bool,
    pub best_wpm: f64,
    pub best_accuracy: f64,
    pub attempts: i64,
}

/// Lesson list + per-student progress for the picker UI. A lesson is
/// "unlocked" when the previous one in the curriculum has been passed,
/// or when it's the first lesson.
pub fn list_intro_lessons(
    conn: &rusqlite::Connection,
    user_id: i64,
) -> Result<Vec<LessonListItem>> {
    let mut passed_set = std::collections::HashSet::new();
    let mut rows_map: std::collections::HashMap<String, LessonProgressRow> =
        std::collections::HashMap::new();
    {
        let mut stmt = conn.prepare(
            "SELECT lesson_id, first_passed_at, best_wpm, best_accuracy, attempts
             FROM intro_lesson_progress WHERE user_id = ?1",
        )?;
        let rows = stmt.query_map(rusqlite::params![user_id], |r| {
            Ok(LessonProgressRow {
                lesson_id: r.get(0)?,
                first_passed_at: r.get::<_, Option<i64>>(1)?,
                best_wpm: r.get(2)?,
                best_accuracy: r.get(3)?,
                attempts: r.get(4)?,
            })
        })?;
        for row in rows {
            let row = row?;
            if row.first_passed_at.is_some() {
                passed_set.insert(row.lesson_id.clone());
            }
            rows_map.insert(row.lesson_id.clone(), row);
        }
    }
    let mut out = Vec::new();
    let mut prev_passed = true; // first lesson always unlocked
    for lesson in lessons::curriculum() {
        let id = lesson.meta.id.to_string();
        let progress = rows_map.remove(&id);
        let passed = passed_set.contains(&id);
        out.push(LessonListItem {
            id: id.clone(),
            title: lesson.meta.title.to_string(),
            subtitle: lesson.meta.subtitle.to_string(),
            target_accuracy: lesson.meta.target_accuracy,
            target_wpm: lesson.meta.target_wpm,
            target_human: lessons::human_target(&lesson.meta),
            unlocked: prev_passed,
            passed,
            best_wpm: progress.as_ref().map(|p| p.best_wpm).unwrap_or(0.0),
            best_accuracy: progress.as_ref().map(|p| p.best_accuracy).unwrap_or(0.0),
            attempts: progress.as_ref().map(|p| p.attempts).unwrap_or(0),
        });
        prev_passed = passed;
    }
    Ok(out)
}

fn update_fsrs(
    conn: &rusqlite::Connection,
    user_id: i64,
    chunk_id: i64,
    grade: fsrs::Grade,
) -> Result<()> {
    let now = now_unix();
    let existing: Option<fsrs::State> = conn
        .query_row(
            "SELECT stability, difficulty, due_at, last_review, reps
             FROM chunk_fsrs WHERE user_id = ?1 AND chunk_id = ?2",
            rusqlite::params![user_id, chunk_id],
            |r| {
                Ok(fsrs::State {
                    stability: r.get(0)?,
                    difficulty: r.get(1)?,
                    due_at: r.get(2)?,
                    last_review: r.get(3)?,
                    reps: r.get::<_, i64>(4)? as u32,
                })
            },
        )
        .ok();
    let prev = existing.unwrap_or_default();
    let next = fsrs::update(&prev, grade, now);
    conn.execute(
        "INSERT INTO chunk_fsrs(user_id, chunk_id, stability, difficulty, due_at, last_review, reps)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(user_id, chunk_id) DO UPDATE SET
             stability = excluded.stability,
             difficulty = excluded.difficulty,
             due_at = excluded.due_at,
             last_review = excluded.last_review,
             reps = excluded.reps",
        rusqlite::params![
            user_id,
            chunk_id,
            next.stability,
            next.difficulty,
            next.due_at,
            next.last_review,
            next.reps as i64,
        ],
    )?;
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct UserProfileView {
    pub total_sessions: i64,
    pub wpm_baseline: Option<f64>,
    pub accuracy_baseline: Option<f64>,
}

pub fn user_profile_view(conn: &Connection, user_id: i64) -> Result<UserProfileView> {
    let p = read_profile(conn, user_id)?;
    Ok(UserProfileView {
        total_sessions: p.total_sessions,
        wpm_baseline: p.wpm_baseline,
        accuracy_baseline: p.accuracy_baseline,
    })
}

#[derive(Debug, Serialize)]
pub struct SessionHistoryRow {
    pub session_id: i64,
    pub created_at: i64,
    pub mode: String,
    pub alpha: f64,
    pub summary: Option<serde_json::Value>,
}

/// Record the student's pre-session accuracy prediction. One row per
/// session; calling twice overwrites.
pub fn record_calibration_prediction(
    conn: &rusqlite::Connection,
    session_id: i64,
    predicted_accuracy_pct: f64,
) -> Result<()> {
    conn.execute(
        "INSERT INTO calibration(session_id, predicted_accuracy_pct, created_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(session_id) DO UPDATE SET
             predicted_accuracy_pct = excluded.predicted_accuracy_pct",
        rusqlite::params![session_id, predicted_accuracy_pct, now_unix()],
    )?;
    Ok(())
}

/// After the session, the student rates difficulty 1–5 and optionally
/// drops a free-text note. We also stamp the actual accuracy so the
/// calibration plot can compare prediction vs reality.
pub fn record_calibration_reflection(
    conn: &rusqlite::Connection,
    session_id: i64,
    actual_accuracy_pct: f64,
    difficulty: Option<i32>,
    note: Option<String>,
) -> Result<()> {
    conn.execute(
        "UPDATE calibration SET
            actual_accuracy_pct = ?1,
            reflection_difficulty = ?2,
            reflection_note = ?3
         WHERE session_id = ?4",
        rusqlite::params![actual_accuracy_pct, difficulty, note, session_id],
    )?;
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct CalibrationPoint {
    pub session_id: i64,
    pub predicted: f64,
    pub actual: Option<f64>,
    pub difficulty: Option<i32>,
    pub created_at: i64,
}

pub fn calibration_history(
    conn: &rusqlite::Connection,
    limit: usize,
) -> Result<Vec<CalibrationPoint>> {
    let mut stmt = conn.prepare(
        "SELECT session_id, predicted_accuracy_pct, actual_accuracy_pct,
                reflection_difficulty, created_at
         FROM calibration
         ORDER BY created_at DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(rusqlite::params![limit as i64], |r| {
        Ok(CalibrationPoint {
            session_id: r.get(0)?,
            predicted: r.get(1)?,
            actual: r.get(2)?,
            difficulty: r.get(3)?,
            created_at: r.get(4)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// The forecast record shown on Pokrok: each session's forecast and result,
/// and the mean gap over the sessions that have both.
#[derive(Debug, Serialize)]
pub struct CalibrationReport {
    pub points: Vec<CalibrationPoint>,
    /// Mean of predicted − actual, in percentage points. Positive = the
    /// student expects more than they type.
    pub mean_gap: Option<f64>,
    pub gap_words: Option<String>,
}

pub fn calibration_report(points: Vec<CalibrationPoint>) -> CalibrationReport {
    let gaps: Vec<f64> = points
        .iter()
        .filter_map(|p| p.actual.map(|a| p.predicted - a))
        .collect();
    let mean_gap = (!gaps.is_empty()).then(|| gaps.iter().sum::<f64>() / gaps.len() as f64);
    CalibrationReport {
        gap_words: mean_gap.map(gap_words),
        mean_gap,
        points,
    }
}

/// The gap in Czech, rounded to whole points: "odhaduješ o 6 bodů víc, než napíšeš".
pub fn gap_words(gap: f64) -> String {
    let n = gap.round() as i64;
    if n == 0 {
        return "odhaduješ přesně tolik, kolik napíšeš".to_string();
    }
    let k = n.abs();
    let unit = match k {
        1 => "bod",
        2..=4 => "body",
        _ => "bodů",
    };
    let side = if n > 0 { "víc" } else { "míň" };
    format!("odhaduješ o {k} {unit} {side}, než napíšeš")
}

pub fn session_history(
    conn: &Connection,
    user_id: i64,
    limit: usize,
) -> Result<Vec<SessionHistoryRow>> {
    let mut stmt = conn.prepare(
        "SELECT id, created_at, mode, alpha, summary_json
         FROM session WHERE user_id = ?1 AND finished_at IS NOT NULL
         ORDER BY created_at DESC LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![user_id, limit as i64], |r| {
        let summary_raw: Option<String> = r.get(4)?;
        let summary: Option<serde_json::Value> = summary_raw
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok());
        Ok(SessionHistoryRow {
            session_id: r.get(0)?,
            created_at: r.get(1)?,
            mode: r.get(2)?,
            alpha: r.get(3)?,
            summary,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn ks(expected: &str, correct: bool, t_ms: u64) -> Keystroke {
        Keystroke {
            t_ms,
            actual: if correct {
                expected.to_string()
            } else {
                "x".to_string()
            },
            expected: expected.to_string(),
            correct,
        }
    }

    fn attempt(target: &str, wrong: &[usize]) -> AttemptRecord {
        let keystrokes: Vec<_> = target
            .chars()
            .enumerate()
            .map(|(i, c)| ks(&c.to_string(), !wrong.contains(&i), (i as u64) * 100))
            .collect();
        let end = (target.chars().count() as u64) * 100;
        AttemptRecord {
            chunk_id: None,
            target_text: target.to_string(),
            started_at_ms: 0,
            finished_at_ms: end,
            keystrokes,
            completed: true,
        }
    }

    fn point(predicted: f64, actual: Option<f64>) -> CalibrationPoint {
        CalibrationPoint { session_id: 0, predicted, actual, difficulty: None, created_at: 0 }
    }

    #[test]
    fn calibration_gap_is_mean_of_predicted_minus_actual() {
        let r = calibration_report(vec![
            point(80.0, Some(74.0)),
            point(90.0, Some(84.0)),
            point(99.0, None), // skipped result: not counted
        ]);
        assert_eq!(r.mean_gap, Some(6.0));
        assert_eq!(r.gap_words.as_deref(), Some("odhaduješ o 6 bodů víc, než napíšeš"));
        assert_eq!(r.points.len(), 3);
    }

    #[test]
    fn calibration_gap_words_cover_under_and_exact() {
        assert_eq!(gap_words(-3.4), "odhaduješ o 3 body míň, než napíšeš");
        assert_eq!(gap_words(1.0), "odhaduješ o 1 bod víc, než napíšeš");
        assert_eq!(gap_words(0.4), "odhaduješ přesně tolik, kolik napíšeš");
        assert_eq!(gap_words(-0.4), "odhaduješ přesně tolik, kolik napíšeš");
    }

    #[test]
    fn calibration_report_without_results_has_no_gap() {
        let r = calibration_report(vec![point(80.0, None)]);
        assert_eq!(r.mean_gap, None);
        assert_eq!(r.gap_words, None);
    }

    #[test]
    fn finalize_stamps_actual_accuracy_on_the_forecast() {
        let mut conn = db::open_in_memory().unwrap();
        conn.execute(
            "INSERT INTO session(user_id, created_at, mode, alpha) VALUES (1, 0, 'warmup', 0.5)",
            [],
        )
        .unwrap();
        let session_id: i64 = conn.last_insert_rowid();
        record_calibration_prediction(&conn, session_id, 90.0).unwrap();

        // 1 wrong of 10 → 90 %; the student skips the reflection.
        let summary =
            finalize_session(&mut conn, 1, session_id, &[attempt("ahoj svete", &[2])]).unwrap();
        assert!((summary.accuracy_pct - 90.0).abs() < 1e-9);

        let points = calibration_history(&conn, 10).unwrap();
        assert_eq!(points.len(), 1);
        assert_eq!(points[0].actual, Some(summary.accuracy_pct));
        assert_eq!(calibration_report(points).mean_gap, Some(0.0));
    }

    #[test]
    fn finalize_records_attempt_row_and_updates_ngram_stats() {
        let mut conn = db::open_in_memory().unwrap();
        conn.execute(
            "INSERT INTO session(user_id, created_at, mode, alpha) VALUES (1, 0, 'diacritics', 0.0)",
            [],
        )
        .unwrap();
        let session_id: i64 = conn.last_insert_rowid();

        finalize_session(&mut conn, 1, session_id, &[attempt("čř", &[1])]).unwrap();
        let n: i64 = conn
            .query_row("SELECT count(*) FROM attempt", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 1);
        let m: i64 = conn
            .query_row("SELECT count(*) FROM ngram_stat", [], |r| r.get(0))
            .unwrap();
        assert!(m > 0, "ngram_stat should have rows");
    }
}
