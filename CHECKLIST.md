# fs-format-mf2: checklist

- [ ] Split: only the MessageFormat 2 reader stays here; `NumberSymbols`, the ICU date names and the `Words` implementation go to `fs-object-text` as its ICU implementation behind a feature (ruling of the core scope, K2 of A1's row). Until then this crate holds all of it.
- [ ] Take the tool's repo files (workflows pinned at the accepted release pin) and the first `.fs` data when the repo is landed.
- [ ] Landing head: no `.fs/ci-patch.toml`, the lock from the index.
