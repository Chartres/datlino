# Signature of Datlino

The part of Datlino that could only have come from Pavol. Standard: flywheel
`docs/standards/signature.md`. Drafted 8 Dec 2026 from the code on `main`, the commit history,
`research/market/positioning.md` and `docs/PERSONAS.md`. Pavol has not reviewed this file yet.

Datlino has been parked in maintain since 25 Oct 2026 (0 downloads, 0 stars by its kill date).
The learning mechanics below were built on 23–25 Apr 2026, before the signature standard, so
they are listed as `live` and pending his review. Proposal 1 (option B) was chosen on 9 Dec 2026
and built: Pokrok shows calibration, and the level, XP, the 🔥 streak and badges are gone.

## Lineage

| Source | Year | changes: |
|---|---|---|
| Maria Montessori, *The Montessori Method* ([link](https://www.gutenberg.org/ebooks/39863)) | 1912 | The material "controls every error" and one difficulty is met at a time. Each practice mode shows its principle under its name (`src/lib/mode-meta.ts`): Diakritika is isolation of difficulty, Tvá slabá místa is control of error, Moje materiály is the prepared environment. |
| Jan Amos Komenský (Comenius), *Didactica magna* ([link](https://en.wikipedia.org/wiki/Didactica_Magna)) | 1657 | Teach from the easier to the harder, one step resting on the last. The course ladder runs home row, whole keyboard, straight accents, háček, kroužek (`src-tauri/src/lessons.rs`), and a lesson unlocks only after a clean run. |
| Erasmus, *De ratione studii*, and the humanist commonplace book ([link](https://en.wikipedia.org/wiki/Commonplace_book)) | 1511 | The humanists learned a text by copying its passages in their own hand. Datlino's drill text is the student's own notes, typed out sentence by sentence. |
| Hermann Ebbinghaus, *Über das Gedächtnis* ([link](https://en.wikipedia.org/wiki/Forgetting_curve)); Jarrett Ye, FSRS ([link](https://github.com/open-spaced-repetition/fsrs4anki/wiki/The-Algorithm)) | 1885 / 2022 | Forgetting follows a curve that review resets. Every sentence typed from the student's notes gets a stability and a due date (FSRS-4.5, `src-tauri/src/fsrs.rs`), and due sentences come before new ones. |
| Henry L. Roediger and Jeffrey D. Karpicke, "Test-enhanced learning", *Psychological Science* 17 ([link](https://doi.org/10.1111/j.1467-9280.2006.01693.x)) | 2006 | Recalling beats rereading. The cloze drill blanks the longest content word of a sentence from the student's notes and the student types it from memory. |
| Robert A. Bjork, desirable difficulties ([link](https://en.wikipedia.org/wiki/Desirable_difficulty)) | 1994 | Harder practice that slows today's score helps retention. The cloze drill and the dictation mode make typing harder on purpose; the lesson target is written in words that put accuracy before speed ("píšeš v klidu, ne na rychlost", `lessons::human_target`). |
| Glenn W. Brier, "Verification of forecasts expressed in terms of probability", *Monthly Weather Review* 78 ([link](https://doi.org/10.1175/1520-0493(1950)078%3C0001:VOFEIT%3E2.0.CO;2)) | 1950 | A forecast is judged against what happened. Datlino asks the student to predict their accuracy before a session and stores it next to the result; proposal 1 shows that record back. |

## Refused

- Stripped diacritics. Háčky, čárky and the kroužek are typed as they are, with dead keys and
  the four common CZ/SK layouts.
- Someone else's text as the main material. The drill text comes from the student's own notes;
  the exam ramps are paraphrased passages with citations.
- Rewrites that change the facts. The AI rephrase keeps names, dates, numbers and terms, and a
  rewrite below 0.85 similarity to the source is dropped (`src-tauri/src/rephrase.rs`).
- Telemetry by default. Analytics are opt-in and off on first run.
- Speed as the goal. The lesson target puts accuracy before speed.
- The 🔥 streak, levels, XP and badges. Removed on 9 Dec 2026 (proposal 1, option B).

## Signature moves

| Move | What the student sees | From | Metric | Status |
|---|---|---|---|---|
| Your own notes as the drill | Učím se obsah: Markdown, PDF and scanned pages become sentences to type, found by topic across all documents (17118c2, 7a8bc49, 23 Apr 2026) | Montessori, the prepared environment; Erasmus, the commonplace book | none (`kpi_source: none`) | live, pending review |
| Modes named by their principle | Each mode card says which principle it uses (mode-meta.ts) | Montessori | none | live, pending review |
| Diacritics as a lesson of their own | The course runs from the home row to straight accents, then háček, then kroužek (lessons 10–12, `src-tauri/src/lessons.rs`); dead keys handled (000c1ad) | Montessori, isolation of difficulty; Comenius, easier to harder | none | live, pending review |
| Spaced review | Sentences typed before come back when due, ahead of new ones (8e536a2, 24 Apr 2026) | Ebbinghaus, Ye | none | live, pending review |
| Cloze from your notes | A word is blanked; the student types it from memory, and the summary reveals it (8e536a2) | Roediger and Karpicke, Bjork | none | live, pending review |
| Predict, then reflect | Before a session: "Kolik procent znaků napíšeš správně?" After: difficulty 1–5 and a note (8e536a2) | Brier | none | live, pending review |
| Dictation | Datlino reads sentences aloud in Czech and pauses when the student falls 8 characters behind (6f4b759) | Bjork | none | live, pending review |
| Pokrok shows calibration | Each session's forecast next to its result, and the mean gap in words: "Odhaduješ o 6 bodů víc, než napíšeš." (`progress::calibration_report`) | Brier, Montessori | none | live, 9 Dec 2026 |

Metric: Datlino has no event stream and no users yet. A move can only be measured after a
channel attempt; until then the honest check is a persona run on fixture data.

### Proposal 1: Pokrok shows calibration in place of level, streak and badges

Today the header shows the level, the XP total and "🔥" with the streak; the summary awards badges ("✦ 5 sezení") and
the Pokrok page has cards for Úroveň, Série and Odznaky. The calibration the student records
before each session is not shown in the app, although the summary says "Zobrazí se na Pokroku
jako kalibrační bod."

- **Option A:** leave it. Cost: none; the summary keeps a promise the Pokrok page does not keep.
- **Option B:** Pokrok shows the calibration record: predicted against actual accuracy per
  session, and the running gap in words, for example "odhaduješ o 6 bodů víc, než napíšeš". Level, XP, the 🔥 and
  badges go from the header, the summary and Pokrok; WPM, accuracy, weak keys and history stay.
  Cost: one chart from the `calibration` table that exists (migration 0009), three cards and a
  header chip removed, a test for the gap, refreshed persona shots.
- **Option C:** the calibration chart from B, and the streak kept as a plain count of days
  without the 🔥; XP, levels and badges go. Cost: as B, minus one removal.
- **Recommendation:** B. Knowing how well you judge your own work is the part only Datlino
  offers, and it comes from Pavol's own field, analytics and calibration. The streak and badges
  are what the standard refuses. If Datlino stays parked, B still costs under a day.

Considered for a second proposal and dropped, one line each. A commonplace-book page where the
student keeps one sentence per session (Erasmus): a new mechanic for a parked product with no
student yet, so it waits for a named one (Art. VI). Slow typing as *ruminatio*, after *lectio
divina*: religious framing on a secular study tool; Art. III passes faith on through persons and
invitation, not through a tool's wording. A deadpan line from
the woodpecker on the summary (the humour sense of the flywheel's chili kit): it would give the
logo the character role this file says to keep it out of. Dictation framed as the Czech school
*diktát*: the move exists; a new name changes nothing the student sees. Proposal 1 stays the
only one because it keeps a promise the summary already makes.

## Visual signature

A cream page (#f7f3ec), deep red (#b3271f) and charcoal (#292524), from the brand concepts
Pavol supplied on 24 Apr 2026 (870a9fb). The mark is "Scholarly Peck", a woodpecker with a
keyboard grid in its body, beside the wordmark and as the app icon; *datel* is the woodpecker,
and *datlovat* is Czech for pecking at a keyboard with two fingers. The files sit in
`assets/mascot/`, and the standard refuses mascots: the woodpecker is a logo today, with no
character role in the app. Keep it a logo.

## Founder lens

Constitution articles that bind it: II, VI, VIII.

- II: A study tool for students in the evening must not compete for their attention. No
  streak pressure and no notifications.
- VI: Datlino has not reached anyone (0 downloads). The differentiation, if it is reopened: the
  student's own notes, typed with correct diacritics, reviewed on a schedule, and a record of
  how well they predict their own accuracy.
- VIII: The rephrase keeps facts, analytics are opt-in, and proposal 1 removes a promise on the
  summary page that the code does not keep.

## Decision log

| Date | Options shown | Pavol chose | Note |
|---|---|---|---|
| 2026-04-23 | rephrase style | Keystrokes: the rewrite targets the student's learning-zone n-grams, not the most broken ones | "corrected after user feedback", 7025cc7 |
| 2026-04-24 | brand concepts | Concepts 1 and 3: the "Scholarly Peck" logo and the integrated icon | 870a9fb |
| 2026-04-25 | (his own ask) | Persona forum, copy-paste remix, dictation, lesson targets in words | "Four user-requested features", 6f4b759 |
| 2026-10-25 | gate review | Kill to maintain (parked, not archived) | product record |
| 2026-12-09 | proposal 1: A leave it, B calibration in place of level/XP/streak/badges, C as B but keep a plain streak | B | decision card 11, checkpoint-0912 |
| open | review of the seven live moves | not yet reviewed | this draft |
