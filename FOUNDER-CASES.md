# Founder cases

Real situations with known right answers. Every sweep and release candidate checks them. Drafted 2026-12-08 from the repo's history; none is confirmed yet. A row becomes binding when Pavol marks it confirmed, and changes only with a written reason.

Where they come from: no student has used Datlino yet (0 downloads of v0.1.0 by 2026-08-28, docs/PERSONAS.md), and the personas are synthesised. The cases below come from hands-on sessions recorded in commits, the main one "a real typing session on a SK keyboard with real notes" (commit a3eade9). Only eight exist so far.

| # | Situation | Known right answer | Source | Checked by | Confirmed |
|---|---|---|---|---|---|
| 1 | macOS Czech ABC layout, target word "řídí". The dead key arrives as a standalone ˇ before the composed ř. | ř counts as correct and the cursor waits for the composed character. Before the fix, ř showed red although it was typed right. | commit 000c1ad | manual (the typing engine has no unit test) | no |
| 2 | Slovak keyboard: ů and ř need multi-stroke sequences (dead key, AltGr, combining marks). | Each counts as one correct keystroke. Before the fix, these were the last "still counts as wrong" path on Slovak layouts. | commit a3eade9, item 5 | manual | no |
| 3 | The ingested notes contain H₂O, m², en dashes, non-breaking spaces and Czech quotes. | The typing surface shows characters a keyboard can type, and typing "H2O" counts as correct. The database keeps the source text unchanged. | commit a3eade9, item 6 | manual | no |
| 4 | A student signed in with a Claude Pro subscription and no API key opens /study. | The remix toggle is available. The first build checked only for an API key, so it was greyed out. Today the copy-paste tier keeps it on for everyone (`src/routes/study/+page.svelte`, `remixAvailable`). | commit a3eade9, item 2; commit 6f4b759 | manual | no |
| 5 | Local embeddings (Candle) are switched on in Settings of the app launched from Finder, where shell variables are missing. | The model downloads and indexing runs. Before the fix it stopped with "RelativeUrlWithoutBase". | commit a3eade9, item 3 | manual | no |
| 6 | OCR'd notes have bullets glued to the text ("•První bod"). | The bullet is stripped and each item is its own sentence: "První bod", "Druhý bod", "Třetí bod". | commit e1bc951 | `src-tauri/src/segmenter.rs` tests `unicode_bullet_markers_are_stripped`, `unicode_bullet_without_trailing_space_is_stripped` | no |
| 7 | A long passage in the typing view. | Spaces render as a muted middle dot and do not collapse; lines break between words, not inside one. | commit e1bc951 | manual | no |
| 8 | A session just after midnight Prague time, the day after the last one (UTC still shows the previous date). | The streak extends: it counts local days. The persona test failed between 00:00 and 02:00 CEST until it used local time too. | commit 767b66c; `src-tauri/src/progress.rs` | `src-tauri/tests/personas_advanced.rs` `paja_five_day_ritual_streak_and_baseline_climb` | no |
