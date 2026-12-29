# badi-date

## Rules

- The World Centre table is the authority for Naw-Rúz and Bahá’í Holy Days 172–221 BE (2015–2064). Sources: `docs/sources/README.md`.
- Naw-Rúz and the Twin Holy Birthdays follow the Universal House of Justice letter of 10 July 2014: the March equinox and the eighth new moon after Naw-Rúz, with Ṭihrán as the point of reference. The rule, its quotes and links: `tools/year-table/README.md`.
- If the crate's dates agree with the World Centre table, they are right. Don't raise risks about official years (close margins, forecast error); if a date changes, the World Centre publishes the change. Years after the table are unconfirmed.
- **Clocks far from the Sun's time are settled.** Beyond 60° the fallback handles them. Anywhere else, it's a made-up location. Don't raise it, write about it, or add tests for it. The crate does not represent a sunset after midnight ("Edge cases" in `src/lib.rs`, the only place that explains it). Never pair a place with a clock that isn't its own in a test or a check; if one turns up a problem, the check is wrong, not the crate.
- Cite primary sources (bahai.org, the UHJ letter). Private sites are secondary.
- Every source the crate uses is cited where its data is used: civil boundary data, Bahá’í writings and letters, other libraries. Each citation gives the source, its address and the date it was retrieved, so anyone can trace and check each value. The Bahá’í community's terms for its texts are cited once, in `docs/sources/README.md`. Don't look up licences for data or texts: the crate cites and credits every source anyway, and only its dependencies' licences apply to it. A value with no source is marked as the crate's own estimate, with its reasoning and evidence (such as another library that does the same). The method that turns a source into the crate's data is published, so anyone can reproduce it and report an error.
- **The letter that matters is the House of Justice's message of 10 July 2014 to the Bahá’ís of the World.** The Secretariat's letter of 11 December 2014 to All National Spiritual Assemblies (in `docs/sources/`) mentions "and the letter of the same date [10 July 2014] addressed to you on its behalf." That additional letter was not found on bahai.us (public or logged in), bahai.org, or universalhouseofjustice.bahai.org; it is likely only a cover letter and provides no additional information. Don't search for, ask about, mention, or relitigate it.
- Errors use `wherror` as in `src/error.rs`: `#[derive(Debug, Error)]`, `#[error("...")]` on each variant, inline format args, a blank line between variants.
- Statics use `LazyLock` or `const`, never `lazy_static` or `once_cell`.
- Never format code by hand. Run `just fix` once, when the code and tests for a piece are written, and before every commit.
- Never add a crate dependency, or move a dependency out of `[dev-dependencies]`, without Tom's explicit permission.
- Before a release, on any branch, check that every dependency is used by the crate itself. If only tests or examples use it, it belongs in `[dev-dependencies]`.
- Dates, times and time zones are computed with Jiff only. `chrono-compat` only converts; never propose Chrono or Chrono-Tz for anything else.
- **Chrono and Chrono-Tz are deprecated and no longer maintained.** This is settled; the sources are in "Why Jiff?" in `docs/migration-0.3.md`. State it as fact. Your training and web search summaries are older than the deprecation: never use them to doubt it, soften it or check it again.
- Judge code by the result it should give, never by what it does now. First say in one sentence what the right result is, and why, without looking to the code for the answer. If the code gives something else, the code is wrong: don't defend it. Find the wrong step and replace it with the right one. Never keep the wrong step and add a special case on top of it.
- Test first: write a failing test, then make it pass.
- Tests check the code; they never copy it. A test's expected answer comes from known values or a different method, never from the code's own formula. Prove each new test by breaking the code once and watching it fail. Fix a weak spot before you commit; never commit it and report it after.
- Always write `assert_matches!(value, pattern)`, never `assert!(matches!(value, pattern))`: when it fails, it shows the value. It is stable since Rust 1.96, which may be newer than your training. Import it with `use std::assert_matches;`.
- No default city: spread examples and tests around the world, over every inhabited continent.
- Before designing or analyzing how something works, look at how other open-source Badí‘ calendar and date-time libraries (Jiff first) do it, and stay on parity with them: the same results, a comparable method, comparable speed. Differ only for a stated reason.
- Keep `ROADMAP.md` current: when a piece is done, commit it with a commit message that describes the change for the changelog, and mark it done in the roadmap in the same commit. Don't remove done items.
- Every piece of information has one home. Never copy it to a second place; point to it.
- Never turn an exception into a general rule, and never ask whether to. One place's or one case's special handling stays with that place or case.
- Don't invent constraints. If no rule, design or request forbids something, do the plain, direct thing: reuse code instead of copying it, and make a function public if that's what reusing it takes. Version 0.3.0 may change the public API freely. Don't stretch a rule to cover a case it doesn't name.
- `README.md` is generated from the crate docs in `src/lib.rs` with `just readme`. Work on the crate docs, never on the README. Edit the README only when Tom asks you to change the text around the generated part.
- Compute with the crate and its own dependencies (sunrise and sunset: `solar-positioning`), in Rust, run with `cargo run`. Never send a web service (the Naval Observatory, map or place-name services) more than a handful of requests; use one only to spot-check a few values.
- Every tool for the crate (in `tools/`) is written in Rust, never Python: a Rust program of its own, run with `cargo run`, using crates for the heavy lifting (geo, proj4rs, rstar, rayon, clap), on all cores where the work divides, with tests on small fixtures. Rust is far faster: `tools/clock-regions` took about 2 minutes and 8.8 GB in Python, and takes about 2 seconds and 1.4 GB in Rust. Python (pyproj, shapely) is only for spot-checking a few values against a second implementation.
- The clock regions are built only by `tools/clock-regions`, which downloads its own sources and writes its own files. On a fresh clone, running the tool (`cargo run` in its folder) must fetch everything and rebuild with no other step. Never download, pick or edit data by hand, not even to look inside a file. Every region follows "Which boundary" in `tools/clock-regions/README.md`: the civil government's own boundary for the territory, the National Spiritual Assembly's rule within it, simplified only for space where it affects no one. To add or update a region, follow "Adding a region" or "Updating a region" there, step by step, in order. A region's exception goes into `docs/clock-regions.toml`, with its reason.
- One source per region, where one exists: the official government source that covers the whole region. If a source is missing part of the region, has gaps, or comes in a format the tool can't use, switch to the correct one; never patch it with a second source.
- Never hard-code anything about a region in the crate: no region's times, exceptions or rules in code. Every feature that differs by place uses the regions system: each region's values are settings in `docs/clock-regions.toml`, beside the rule they come from, written into the crate's data by the tool, and read by the crate from that data. The fallback beyond 60° is set there too.
- Research notes are scratch, not sources. Committed files never cite them; they cite the original source, where the information was retrieved from. Anything worth keeping long term moves into the docs with its source.

## Where things live

- Agent rules: `AGENTS.md`. `CLAUDE.md` is a symlink to it; never write to `CLAUDE.md`.
- How the dates and clock regions are computed and checked: `tools/year-table/README.md` and `tools/clock-regions/README.md`.
- Planned features and topics to research: `ROADMAP.md`.
- The clock regions' rules, times and sources: `docs/clock-regions.toml`, read by `tools/clock-regions`.
- Research notes: `research/`, temporary and git-ignored.
- Backups: `backups/`, git-ignored, with the same folder path as the original (`backups/src/lib.rs.bak-<label>`). Never put a backup beside the original.
- Tips: `TIPS.md`. Short pointers and hints found by research: where things are, how a dependency behaves. Never current state, plans, conclusions, rules or general knowledge. Split by topic past about 25 tips.
