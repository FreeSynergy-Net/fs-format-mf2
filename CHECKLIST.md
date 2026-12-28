# fs-format-mf2: checklist

- [ ] Split: only the MessageFormat 2 reader stays here; `NumberSymbols`, the ICU date names and the `Words` implementation go to `fs-object-text` as its ICU implementation behind a feature (ruling `RULING-core-scope-2026-12-28`, section on text-icu). Until then this crate holds all of it.
- [ ] Take the tool's repo files (workflows pinned at the accepted release pin) and the first `.fs` data when the repo is landed.
- [ ] Landing head: no `.fs/ci-patch.toml`, the lock from the index.
- [ ] When the host copy of this crate is removed in `fs-core-object`, its `tests/levels.rs` row (which lists `fs-format-mf2` and reads its manifest) changes in the same head, and says that the words now come from the Text kind crate's `words` feature only.
