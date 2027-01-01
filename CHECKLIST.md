# fs-format-mf2: checklist

- [ ] Split: only the MessageFormat 2 reader stays here; `NumberSymbols`, the ICU date names and the `Words` implementation go to `fs-object-text` as its ICU implementation behind a feature (ruling `RULING-core-scope-2026-12-28`, section on text-icu). Until then this crate holds all of it.
- [ ] Take the tool's repo files (workflows pinned at the accepted release pin) and the first `.fs` data when the repo is landed.
- [ ] When the host copy of this crate is removed in `fs-core-object`, its `tests/levels.rs` row (which lists `fs-format-mf2` and reads its manifest) changes in the same head, and says that the words now come from the Text kind crate's `words` feature only.
- [ ] 01.01. The clock row test (`tests/clock_texts.rs`: one language change from the owner reaches the words and the date names of a window through the live language view) moves to a dev-dependency on the crate of the live language view (fs-module-language-live, owner of the languages module) when that repository exists; the test file waits in the scratch of the session that cut the view. Until then the row is not tested here.
