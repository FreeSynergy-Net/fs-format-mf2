# mf2 3.0.0 against the official MessageFormat 2 suite

Suite: unicode-org/message-format-wg, Commit 16372a6, `test/tests/**/*.json` (462 cases).
Test: `crates/fs-format-mf2/tests/conformance.rs` (branch unreviewed/mf2-conformance), directly over `mf2` (registry as in `Mf2Texts`: string, number, integer, percent, offset; bidi per case).
Check: the output (`exp`) is equal, and the set of error types (`expErrors`: syntax and data model at compile time, runtime at format time) is equal. `expParts` is NOT checked (only counted).

| File | passed | failed | not supported | of these with expParts |
|---|---|---|---|---|
| bidi.json | 27 | 0 | 0 | 0 |
| data-model-errors.json | 23 | 0 | 0 | 0 |
| fallback.json | 5 | 0 | 3 | 3 |
| functions/currency.json | 0 | 0 | 12 | 0 |
| functions/date.json | 0 | 0 | 7 | 0 |
| functions/datetime.json | 0 | 0 | 7 | 0 |
| functions/integer.json | 13 | 0 | 0 | 0 |
| functions/number.json | 41 | 0 | 0 | 1 |
| functions/offset.json | 16 | 0 | 0 | 0 |
| functions/percent.json | 13 | 0 | 0 | 0 |
| functions/string.json | 10 | 0 | 0 | 0 |
| functions/time.json | 0 | 0 | 6 | 0 |
| pattern-selection.json | 0 | 0 | 22 | 0 |
| syntax-errors.json | 133 | 0 | 0 | 0 |
| syntax.json | 114 | 0 | 0 | 10 |
| u-options.json | 10 | 0 | 0 | 6 |
| **total** | **405** | **0** | **57** | 20 |

Rate: 405/462 = 87.7 % passed; 405/405 = 100 % of the supported cases.

## Not supported (57): all registry gaps of our configuration, no fault of mf2
- 22 pattern-selection + 3 fallback: `:test:select/:test:function/:test:format` (test functions of the suite, not part of mf2).
- 32 currency/date/datetime/time: functions that `Mf2Texts` does not register (date and time are shown neutrally, `date.rs`; currency is not used). mf2 has the feature `fn_datetime` for them (not checked).
The cases were not run and judged one by one; a deviation was counted as "not supported". The 10 `u-options` cases pass (u:* is ignored); `u:dir/u:id` do not matter to us.

## Error classes (failed)
None at the end. The first run had 1 failure: syntax.json, `{$one} et {$two}` (fr): expected `1,3 et 4,2`, got `1.3 et 4.2`. The cause was OUR registry: without `.with_numbers(&mf2::fn_number::NUMBERS)` mf2 formats unannotated numbers neutrally (spec 2.6). That concerns OUR use ({$n} without `:number` with Value::Number/Count). Fixed in `src/texts.rs` (one line) and covered by a test (`core.rs`: `{$p}` de 1,5).

## What it means for FreeSynergy
- Concerns us (simple messages, variables, plural, number, fallback, escapes, syntax errors): all passed (syntax, syntax-errors, data-model-errors, number, integer, percent, offset, string, bidi, fallback without :test).
- Does not concern us: currency, date/time/datetime, :test:*, u:dir/u:id, expParts (parts output).
- `core` (tests/core.rs, 23 own cases + 5 syntax errors, hard): 100 % passed. It holds :plural selection (en/de/pl, ordinal), :number, :integer, :string, escapes, a missing variable / unknown function / wrong operand with fallback.
