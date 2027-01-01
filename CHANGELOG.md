# Changelog

Version = tag.

## 0.1.0

- Working version, only lightly tested, may change (written with AI help, Claude Sonnet 5.5). The crate requires `fs-object-text` 0.1.0 (feature `words`) and `fs-object-language-tag` 0.1.0 from the sparse Repository index; the live language view is not part of the texts crate any more, so the clock row test moves to the crate of that view (CHECKLIST card); the release caller pins the accepted signer commit f40a552b; the lock is tracked.
- Changed (breaking, AI help, Claude Sonnet 5.5): the crate lives in its own repo and is named `fs-format-mf2` (it was `fs-core-object-text-icu`). The words traits come from `fs-object-text` (feature `words`) instead of `fs-core-object-text`. Behaviour is unchanged.
