# badi-date

## Rules
- The World Centre table is the authority for Naw-Rúz and Bahá’í Holy Days 172–221 BE (2015–2064). Sources: `docs/README.md`.
- Cite primary sources (bahai.org, the UHJ letter). Private sites are secondary.
- The library never panics: no `unwrap`, `expect` or `panic!` outside tests. Anything that can fail returns `Result`.
- Errors use `wherror` as in `src/error.rs`: `#[derive(Debug, Error)]`, `#[error("...")]` on each variant, inline format args, a blank line between variants.
- Statics use `LazyLock` or `const`, never `lazy_static` or `once_cell`.
- Test first: write a failing test, then make it pass.
- Every piece of information has one home. Never copy it to a second place; point to it.

## Where things live
- Agent rules: `AGENTS.md`. `CLAUDE.md` is a symlink to it; never write to `CLAUDE.md`.
- Design spec: `docs/design.md`.
- Tips: `TIPS.md`. Short pointers and hints found by research: where things are, how a dependency behaves. Never current state, plans, conclusions, rules or general knowledge. Split by topic past about 25 tips.
