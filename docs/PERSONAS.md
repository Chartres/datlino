# PERSONAS.md — Datlino

Personas with concrete journeys, built by the flywheel recipe
(`flywheel/docs/standards/persona-journeys.md`). Each one is a trigger, a constraint and a
finish line. They are the script for the persona pass and the lens for feature selection: a
change names the journey and the step it improves, or it waits for a new persona with
evidence.

**Where they come from.** The seven students in `research/personas/enriched.md`, regrouped
here by the reason each one opens the app. They are synthesised profiles, not interviewed
people: `research/interviews/*.md` are observation logs written by the Playwright specs, and
`research/forum/` is a debate among the same profiles. The portfolio record
(`flywheel/data/products/datlino.json`) shows 0 downloads of v0.1.0 by 2026-08-28, so no
journey here has been checked against a real student yet. Treat each one as a hypothesis
with a test behind it.

**Automation.** Two layers, both on fixture data:
- `research/playwright/specs/<name>.spec.ts` drives the SvelteKit build in Chromium with a
  mocked Tauri backend (`research/playwright/fixtures/mock-tauri.ts`) and writes the
  committed shots in `research/playwright/screenshots/`. Several specs record an
  observation instead of asserting; those journeys are marked `partial`.
- `src-tauri/tests/personas*.rs` walk the real Rust APIs (ingest, search, session,
  progress) with the deterministic Fake embedder and no network.

Nothing here runs the native app window; a check in `npm run tauri dev` stays manual.

---

## P1 · Pája — maturita in May, revising from her own notes (anchor)

Fourth year at gymnázium; history notes in Markdown plus teacher PDFs. Typing her own
sentences is revision and typing practice at once: the product's one-liner.

- **Trigger:** exam date on the calendar; evenings 19:00–22:00.
- **Constraint:** the sentences must be hers and keep their diacritics; about 45 WPM today.
- **Journey (e2e + partial — `paja.spec.ts`, `personas.rs`, `personas_advanced.rs`):**
  1. Home → door **Učím se obsah** → `/study` lists `habsburkove.md` and
     `chemie-periodicka-soustava.md`.
  2. Click `habsburkove.md` → the whole document opens as a session.
  3. Back on `/study`: **Příprava na zkoušku**, topic "Habsburkové a jejich reformy v 17. a
     18. století" → **Začít**.
  4. Finish the session; Pokrok shows her forecast next to the result and the gap in words
     (`calibration.spec.ts`; baselines over six sessions in `paja_six_sessions_set_a_baseline`).
- **Done:** she has typed the Habsburk chapter in full and can say it back in the oral exam.
- **Watch for:** step 3 only records where the browser lands (no assertion): an exam-prep
  topic that finds too little material leaves her stuck on `/study`; háčky and čárky are
  never stripped from her text.

## P2 · Eliška — can't touch-type, entrance exams in two months

Ninth grade; her mother installed the app. Writes essays slower than her classmates. Needs
"start here", not six choices.

- **Trigger:** a parent's push before the přijímačky.
- **Constraint:** about 20 WPM, three fingers per hand, easily put off on day one; no
  library of her own.
- **Journey (e2e — `eliska.spec.ts`, `eliska-feedback.spec.ts`, `personas.rs`):**
  1. Home shows two doors; she picks **Učím se psát**.
  2. `/learn`: three tiles, the big button starts the first lesson.
  3. Session opens with the on-screen keyboard: finger colours, home-row dots, next key lit.
  4. Settings → Soukromí: the analytics consent is off until she ticks it; she sends
     feedback through **Napiš nám** and sees "Díky".
- **Done:** first lesson finished and the next one unlocked, before her mother checks in.
- **Watch for:** lesson targets read "Cíl: 10 WPM · 92% přesnost", which the spec itself
  flags as not her language; her profile says a Windows family laptop; v0.1.0 ships only an Apple Silicon DMG,
  and the Windows installer (unsigned, so SmartScreen warns) arrives with the next release.

## P3 · Filip — a beginner who wants to see where his fingers go

Seventh grade, no exam. Fifteen minutes after school. Index fingers only, eyes on the
keys.

- **Trigger:** daily habit, no deadline.
- **Constraint:** learns by looking, not by reading numbers.
- **Journey (e2e — `filip.spec.ts`, `personas_beginner.rs`):**
  1. `/learn` → first lesson is the left home row.
  2. The next key glows on the on-screen keyboard (shot `filip-keyboard-hint.png`).
  3. A sloppy run does not unlock the next lesson; a clean run does.
  4. Later he hides the keyboard to type without it.
- **Done:** the home row without looking, lesson by lesson.
- **Watch for:** only the next key is lit, not the next few; the finger-colour legend is
  easy to miss (enriched profile).

## P4 · Tereza — her notes are handwriting

Writes everything in GoodNotes; exports PDFs of handwriting each week.

- **Trigger:** Saturday review of the week's notes.
- **Constraint:** the PDFs are images; OCR needs Tesseract, which is not installed by
  default.
- **Journey (partial — `tereza.spec.ts`, `personas_advanced.rs`):**
  1. `/study` with an empty library shows an invitation that names .md, PDF and GoodNotes
     export.
  2. Settings → OCR says what to install (`brew install`) and offers a re-check.
  3. She adds the exported PDF; the scanned-document heuristic routes it to OCR.
  4. She drills the recognised sentences.
- **Done:** a page of her own handwriting typed back as clean Czech text.
- **Watch for:** the specs record the OCR hint rather than assert it; nobody has run a real
  GoodNotes handwriting export through OCR here, and the fixtures hold one printed PDF
  (`fixtures/cz/maturita-velka-hospodarska-krize.pdf`).

## P5 · Jonáš — studying on a train with no signal

Forty minutes each way between home and school; the network drops in tunnels.

- **Trigger:** the commute.
- **Constraint:** offline; anything that needs the network must fail quietly and fall back.
- **Journey (e2e — `jonas.spec.ts`, `personas_advanced.rs`):**
  1. Library ingested at home (`dejepis.md`).
  2. On the train: `/study` → click the document → session opens with no network call.
  3. A misconfigured cloud embedder falls back to the local one
     (`jonas_falls_back_to_fake_provider_when_cloud_misconfigured`).
- **Done:** a full session typed between two stations, saved on arrival.
- **Watch for:** a network failure in the rephrase flow is only logged, not shown
  (enriched profile, from a code read in April); the
  browser spec cannot cut the network, so "offline" is proven in Rust, not in the UI.

## P6 · Lucie — a thesis with hundreds of sources

First-year history student, a 30-page term paper on Habsburg succession, a large PDF
library.

- **Trigger:** a deadline; all-nighters.
- **Constraint:** the library is large; search must return whole chapters on a topic.
- **Journey (e2e + partial — `lucie.spec.ts`, `personas_advanced.rs`):**
  1. `/study` shows 15 document tiles without collapsing (shot `lucie-library.png`).
  2. **Příprava na zkoušku**, topic "Habsburkové Marie Terezie reformy" → **Začít**.
  3. She types the passages that come back.
- **Done:** the stavovské povstání passages from her sources typed and remembered.
- **Watch for:** the fixtures stop at 15 documents and the chapter-listing test at about 120
  chapters; her profile says about 200 PDFs and 2000 chapters, untested; the first
  embedding pass on a large library blocks the UI (enriched profile). Her profile also says Windows: v0.1.0 has no build; the next release carries one.

## P7 · Martin — a technical user who wants control

Gymnázium, English and French exams ahead, codes on the side; reads every setting.

- **Trigger:** chapter-by-chapter grammar study, two-hour blocks.
- **Constraint:** wants to choose the embedding provider and the hybrid weight; does not
  want a mascot.
- **Journey (e2e — `martin.spec.ts`, `personas.rs`):**
  1. Settings: four collapsed sections (Profil, Kvalita, Remix, OCR); he opens the
     provider section (shot `martin-settings.png`).
  2. `/study` → **Pokročilé** → the α slider.
  3. Chapter mode on `grammar.md`, one chapter end to end
     (`martin_studies_one_chapter_end_to_end`).
- **Done:** one grammar chapter typed with the provider he chose.
- **Watch for:** switching provider must reset stale vectors
  (`switching_embedding_provider_resets_stale_vectors`); he runs Arch Linux; v0.1.0 has no
  Linux build, the next release carries an AppImage and a .deb.

---

## Journey ↔ automation map

| Persona | Journey | Where it runs |
|---------|---------|---------------|
| P1 Pája | own notes → document drill → exam prep | `paja.spec.ts` (exam prep partial), `personas.rs`, `personas_advanced.rs` |
| P2 Eliška | two doors → first lesson → consent → feedback | `eliska.spec.ts`, `eliska-feedback.spec.ts`, `personas.rs` |
| P3 Filip | keyboard hint → unlock by clean run | `filip.spec.ts`, `personas_beginner.rs` |
| P4 Tereza | handwriting PDF → OCR → drill | `tereza.spec.ts` (partial), `personas_advanced.rs` |
| P5 Jonáš | offline drill | `jonas.spec.ts`, `personas_advanced.rs` |
| P6 Lucie | large library → exam prep | `lucie.spec.ts` (exam prep partial), `personas_advanced.rs` |
| P7 Martin | settings → α slider → chapter | `martin.spec.ts`, `personas.rs` |

Manual: any journey in the native window (`npm run tauri dev`), and P4 with a real
GoodNotes export.

## Gaps

- No real student has walked any journey; the record shows 0 downloads.
- P2, P6 and P7 describe Windows or Linux machines; the only release asset is an Apple
  Silicon DMG. The release workflow now builds Windows and Linux too (CI fails if the
  matrix drops one); they reach users with the next tagged release.
- P1 and P6 exam-prep steps record where the browser lands instead of asserting it.
