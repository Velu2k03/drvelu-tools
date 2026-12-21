# Rust migration plan: openjellykit-drvelu (TypeScript/JavaScript)

1 package, 4215 source files (443455 lines), 982 test files, 814 UI files, grouped into 1015 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 278 | 43 | 2 | 692 |

## Start here

Check runtime dependencies and side effects before porting. Priority combines readiness, loops, tests and size. Test counts show direct runtime imports.

| # | Unit | Status | Next step | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `src/engines/check-digits/` | ready | record | 69 | 83 | 96 | 1 | napi-rs | String offsets and slicing (4) |
| 2 | `src/engines/hex-dump/` | ready | record | 56 | 80 | 94 | 1 | napi-rs | String offsets and slicing (3); Number semantics (3) |
| 3 | `src/engines/paper-size/` | ready | record | 91 | 77 | 95 | 2 | napi-rs | Number semantics (1) |
| 4 | `src/engines/folder-entries/` | ready | record | 89 | 77 | 86 | 1 | napi-rs | String offsets and slicing (1); Callback-shaped APIs (8); Async and promises (7) |
| 5 | `src/engines/byte-order-mark/` | ready | record | 47 | 75 | 100 | 1 | napi-rs | URL and encoding APIs (1); Exceptions (1) |
| 6 | `src/engines/decimal-numbers/` | ready | record | 68 | 73 | 86 | 1 | napi-rs | Intl and locale-aware strings (2); Regex features the `regex` crate lacks (1); Number semantics (7) |
| 7 | `src/engines/text-case/` | ready | record | 33 | 66 | 94 | 1 | napi-rs | Regex features the `regex` crate lacks (2); Intl and locale-aware strings (2) |
| 8 | `src/engines/text-lines/` | ready | record | 35 | 64 | 89 | 1 | napi-rs | Regexes built at runtime (3); String offsets and slicing (1) |
| 9 | `scripts/eslint/` | ready | record | 471 | 52 | 68 | 0 | napi-rs | Regex features the `regex` crate lacks (5); String offsets and slicing (2); Insertion-ordered maps and object keys (9) |
| 10 | `src/engines/color-vision/` | ready | review | 190 | 79 | 96 | 2 | napi-rs | State outside the arguments (globals, environment) (2); Insertion-ordered maps and object keys (1); Number semantics (2) |

### `src/engines/check-digits/`

69 lines in 1 file, full import wave 0, priority 83, readiness 96, bridge **napi-rs**.

- Leaf: imports no other unit.
- 1 test file imports it directly.
- String offsets and slicing x4: `src/engines/check-digits/index.ts:14`, `src/engines/check-digits/index.ts:47`, `src/engines/check-digits/index.ts:73`

### `src/engines/hex-dump/`

56 lines in 1 file, full import wave 0, priority 80, readiness 94, bridge **napi-rs**.

- Leaf: imports no other unit.
- 1 test file imports it directly.
- String offsets and slicing x3: `src/engines/hex-dump/index.ts:27`, `src/engines/hex-dump/index.ts:44`, `src/engines/hex-dump/index.ts:82`
- Number semantics x3: `src/engines/hex-dump/index.ts:27`, `src/engines/hex-dump/index.ts:44`

### `src/engines/paper-size/`

91 lines in 1 file, full import wave 0, priority 77, readiness 95, bridge **napi-rs**.

- Leaf: imports no other unit.
- 2 test files import it directly.
- Number semantics x1: `src/engines/paper-size/index.ts:133`

### `src/engines/folder-entries/`

89 lines in 1 file, full import wave 0, priority 77, readiness 86, bridge **napi-rs**.

- Leaf: imports no other unit.
- 1 test file imports it directly.
- String offsets and slicing x1: `src/engines/folder-entries/index.ts:117`
- Callback-shaped APIs x8: `src/engines/folder-entries/index.ts:27`, `src/engines/folder-entries/index.ts:34`, `src/engines/folder-entries/index.ts:35`
- Async and promises x7: `src/engines/folder-entries/index.ts:55`, `src/engines/folder-entries/index.ts:58`, `src/engines/folder-entries/index.ts:63`
- Insertion-ordered maps and object keys x1: `src/engines/folder-entries/index.ts:113`
- Exceptions x3: `src/engines/folder-entries/index.ts:83`, `src/engines/folder-entries/index.ts:92`, `src/engines/folder-entries/index.ts:99`

### `src/engines/byte-order-mark/`

47 lines in 1 file, full import wave 0, priority 75, readiness 100, bridge **napi-rs**.

- Leaf: imports no other unit.
- 1 test file imports it directly.
- URL and encoding APIs x1: `src/engines/byte-order-mark/index.ts:70`
- Exceptions x1: `src/engines/byte-order-mark/index.ts:69`

## Why these picks, and what is left to decide

- `src/engines/check-digits/`: Pick 1 of 10: priority 83, readiness 96, 69 lines, status ready. Runtime wave 0. Record representative inputs and expected outputs before porting.
  - Look at `src/engines/check-digits/index.ts:14`, `src/engines/check-digits/index.ts:47`, `src/engines/check-digits/index.ts:73`.
- `src/engines/hex-dump/`: Pick 2 of 10: priority 80, readiness 94, 56 lines, status ready. Runtime wave 0. Record representative inputs and expected outputs before porting.
  - Look at `src/engines/hex-dump/index.ts:27`, `src/engines/hex-dump/index.ts:44`, `src/engines/hex-dump/index.ts:82`.
- `src/engines/paper-size/`: Pick 3 of 10: priority 77, readiness 95, 91 lines, status ready. Runtime wave 0. Record representative inputs and expected outputs before porting.
  - Ties with `src/engines/folder-entries/` on priority; it comes first by its higher readiness. If the user needs `src/engines/folder-entries/` sooner, take that one first.
- `src/engines/folder-entries/`: Pick 4 of 10: priority 77, readiness 86, 89 lines, status ready. Runtime wave 0. Record representative inputs and expected outputs before porting.
  - Within 2 priority points of `src/engines/byte-order-mark/`: the scores do not tell them apart. Ask which the user needs first.
  - 1 of 3 exports cannot cross the bridge as declared: `bridge` keeps it in the original and says why.
  - Look at `src/engines/folder-entries/index.ts:117`.
- `src/engines/byte-order-mark/`: Pick 5 of 10: priority 75, readiness 100, 47 lines, status ready. Runtime wave 0. Record representative inputs and expected outputs before porting.
  - Within 2 priority points of `src/engines/decimal-numbers/`: the scores do not tell them apart. Ask which the user needs first.
- `src/engines/decimal-numbers/`: Pick 6 of 10: priority 73, readiness 86, 68 lines, status ready. Runtime wave 0. Record representative inputs and expected outputs before porting.
  - 1 of 8 exports cannot cross the bridge as declared: `bridge` keeps it in the original and says why.
  - Look at `src/engines/decimal-numbers/index.ts:103`, `src/engines/decimal-numbers/index.ts:113`, `src/engines/decimal-numbers/index.ts:11`.
- `src/engines/text-case/`: Pick 7 of 10: priority 66, readiness 94, 33 lines, status ready. Runtime wave 0. Record representative inputs and expected outputs before porting.
  - Within 2 priority points of `src/engines/text-lines/`: the scores do not tell them apart. Ask which the user needs first.
  - Look at `src/engines/text-case/index.ts:16`, `src/engines/text-case/index.ts:20`, `src/engines/text-case/index.ts:41`, `src/engines/text-case/index.ts:43`.
- `src/engines/text-lines/`: Pick 8 of 10: priority 64, readiness 89, 35 lines, status ready. Runtime wave 0. Record representative inputs and expected outputs before porting.
  - Look at `src/engines/text-lines/index.ts:46`, `src/engines/text-lines/index.ts:47`, `src/engines/text-lines/index.ts:48`, `src/engines/text-lines/index.ts:21`.
- `scripts/eslint/`: Pick 9 of 10: priority 52, readiness 68, 471 lines, status ready. Runtime wave 0. Record representative inputs and expected outputs before porting.
  - Look at `scripts/eslint/no-hardcoded-strings.mjs:330`, `scripts/eslint/no-hardcoded-strings.mjs:331`, `scripts/eslint/no-hardcoded-strings.mjs:336`, `scripts/eslint/no-hardcoded-strings.mjs:457`, `scripts/eslint/no-hardcoded-strings.mjs:516`.
- `src/engines/color-vision/`: Pick 10 of 10: priority 79, readiness 96, 190 lines, status ready. Runtime wave 0. Review the flagged boundaries before recording.
  - Check for shared state on this path. Compare repeated calls and a fresh run.
  - Compare arguments after each call as well as the return value.
  - Look at `src/engines/color-vision/index.ts:205`, `src/engines/color-vision/index.ts:219`.
- `src/app/file-index.json/`: Defer this unit until the checks below are resolved. Runtime wave 5. Check `src/lib/`, `src/site/` first.
  - Runtime dependency `src/site/`. Keep the host code in place and isolate a call with plain inputs and outputs.
  - Runtime dependency `src/site/`. Resolve the missing imports and check the dependency order again.
  - Runtime dependency `src/lib/`. Verify the external package boundary before choosing a Rust replacement.
  - Runtime dependency `src/lib/`. Trace one entry through the cycle and test that boundary before splitting it.
  - Runtime dependency `src/lib/`. Check for shared state on this path. Compare repeated calls and a fresh run.
  - Runtime dependency `src/lib/`. Check for time or randomness on this path. Pin those inputs before recording.
  - Look at `src/site/BootScript.tsx`, `src/lib/file-detect.ts:785`, `src/lib/file-tree.ts:154`.
- `src/app/file-routes.json/`: Defer this unit until the checks below are resolved. Runtime wave 5. Check `src/lib/`, `src/site/` first.
  - Runtime dependency `src/site/`. Keep the host code in place and isolate a call with plain inputs and outputs.
  - Runtime dependency `src/site/`. Resolve the missing imports and check the dependency order again.
  - Runtime dependency `src/lib/`. Verify the external package boundary before choosing a Rust replacement.
  - Runtime dependency `src/lib/`. Trace one entry through the cycle and test that boundary before splitting it.
  - Runtime dependency `src/lib/`. Check for shared state on this path. Compare repeated calls and a fresh run.
  - Runtime dependency `src/lib/`. Check for time or randomness on this path. Pin those inputs before recording.
  - Look at `src/site/BootScript.tsx`, `src/lib/file-detect.ts:785`, `src/lib/file-tree.ts:154`.
- `src/app/search-index.json/`: Defer this unit until the checks below are resolved. Runtime wave 5. Check `src/site/` first.
  - Runtime dependency `src/site/`. Keep the host code in place and isolate a call with plain inputs and outputs.
  - Runtime dependency `src/site/`. Resolve the missing imports and check the dependency order again.
  - Runtime dependency `src/site/`. Verify the external package boundary before choosing a Rust replacement.
  - Runtime dependency `src/lib/`. Trace one entry through the cycle and test that boundary before splitting it.
  - Runtime dependency `src/site/`. Check for shared state on this path. Compare repeated calls and a fresh run.
  - Runtime dependency `src/site/`. Check for time or randomness on this path. Pin those inputs before recording.
  - Look at `src/site/BootScript.tsx`, `src/site/BootScript.tsx:94`, `src/site/StarPrompt.tsx:154`.
- `src/app/tools.json/`: Defer this unit until the checks below are resolved. Runtime wave 5. Check `src/site/` first.
  - Runtime dependency `src/site/`. Keep the host code in place and isolate a call with plain inputs and outputs.
  - Runtime dependency `src/site/`. Resolve the missing imports and check the dependency order again.
  - Runtime dependency `src/site/`. Verify the external package boundary before choosing a Rust replacement.
  - Runtime dependency `src/lib/`. Trace one entry through the cycle and test that boundary before splitting it.
  - Runtime dependency `src/site/`. Check for shared state on this path. Compare repeated calls and a fresh run.
  - Runtime dependency `src/site/`. Check for time or randomness on this path. Pin those inputs before recording.
  - Look at `src/site/BootScript.tsx`, `src/site/BootScript.tsx:94`, `src/site/StarPrompt.tsx:154`.
- `src/engines/image-canvas/`: Defer this unit until the checks below are resolved. Runtime wave 4. Check `src/engines/svg-document/`, `src/lib/`, `src/lib/vendor/` first.
  - Runtime dependency `src/lib/vendor/`. Resolve the blocker or isolate this dependency behind a data-only interface.
  - Runtime dependency `src/lib/`. Verify the external package boundary before choosing a Rust replacement.
  - Runtime dependency `src/lib/`. Trace one entry through the cycle and test that boundary before splitting it.
  - Runtime dependency `src/lib/`. Check for shared state on this path. Compare repeated calls and a fresh run.
  - Runtime dependency `src/lib/`. Check for time or randomness on this path. Pin those inputs before recording.
  - 14 of 25 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `src/lib/file-detect.ts:785`, `src/lib/file-tree.ts:154`, `src/engines/image-canvas/geometry.ts:103`, `src/engines/image-canvas/strings.ts:23`, `src/engines/image-canvas/strings.ts:26`.
- `deferred`: 15 more units deferred due to parse errors, export name collisions or dependencies marked keep or blocked.

## Order by package

The full import wave includes type-only dependencies. Use the runtime plan under Start here for port order.

### 1. openjellykit (`.`, node, 982 test files)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `src/engines/byte-order-mark/` | ready | 47 | 100 | napi-rs | URL and encoding APIs (1); Exceptions (1) |
| 0 | `src/engines/check-digits/` | ready | 69 | 96 | napi-rs | String offsets and slicing (4) |
| 0 | `src/engines/color-vision/` | ready | 190 | 96 | napi-rs | State outside the arguments (globals, environment) (2); Insertion-ordered maps and object keys (1) |
| 0 | `src/engines/paper-size/` | ready | 91 | 95 | napi-rs | Number semantics (1) |
| 0 | `src/engines/hex-dump/` | ready | 56 | 94 | napi-rs | String offsets and slicing (3); Number semantics (3) |
| 0 | `src/engines/text-case/` | ready | 33 | 94 | napi-rs | Regex features the `regex` crate lacks (2); Intl and locale-aware strings (2) |
| 0 | `src/engines/text-lines/` | ready | 35 | 89 | napi-rs | Regexes built at runtime (3); String offsets and slicing (1) |
| 0 | `src/engines/random-draw/` | ready | 64 | 88 | napi-rs | String offsets and slicing (2); Callback-shaped APIs (1) |
| 0 | `src/engines/decimal-numbers/` | ready | 68 | 86 | napi-rs | Intl and locale-aware strings (2); Regex features the `regex` crate lacks (1) |
| 0 | `src/engines/folder-entries/` | ready | 89 | 86 | napi-rs | String offsets and slicing (1); Callback-shaped APIs (8) |
| 0 | `src/engines/audio-analysis/` | ready | 574 | 72 | napi-rs | Insertion-ordered maps and object keys (2); Callback-shaped APIs (2) |
| 0 | `src/engines/post-length/` | ready | 147 | 72 | napi-rs | String offsets and slicing (6); Intl and locale-aware strings (2) |
| 0 | `scripts/eslint/` | ready | 471 | 68 | napi-rs | Regex features the `regex` crate lacks (5); String offsets and slicing (2) |
| 0 | `src/engines/text-extract/` | caution | 191 | 58 | napi-rs | String offsets and slicing (32); Intl and locale-aware strings (4) |
| 0 | `src/content/` | caution | 1442 | 53 | napi-rs | Insertion-ordered maps and object keys (4); Exceptions (1) |
| 0 | `src/engines/unicode-text-styles/` | ready | 403 | 52 | napi-rs | String offsets and slicing (8); Intl and locale-aware strings (6) |
| 0 | `src/sw/` | caution | 398 | 46 | napi-rs | String offsets and slicing (3); Regex features the `regex` crate lacks (2) |
| 0 | `src/engines/json-source/` | caution | 738 | 41 | napi-rs | String offsets and slicing (55); Regex features the `regex` crate lacks (1) |
| 0 | `scripts/lib/` | caution | 860 | 22 | napi-rs | String offsets and slicing (16); Regex features the `regex` crate lacks (10) |
| 1 | `scripts/` | blocked | 4950 | 0 | napi-rs | String offsets and slicing (80); Regex features the `regex` crate lacks (62) |
| 1 | `src/lib/` | caution | 7752 | 0 | napi-rs | String offsets and slicing (143); Regex features the `regex` crate lacks (129) |
| 2 | `src/engines/ico-file/` | ready | 96 | 100 | napi-rs | Insertion-ordered maps and object keys (1); Exceptions (9) |
| 2 | `src/engines/image-diff/` | caution | 109 | 100 | napi-rs | Callback-shaped APIs (1); Exceptions (3) |
| 2 | `src/engines/svg-shape/` | ready | 54 | 100 | napi-rs | Number semantics (1) |
| 2 | `src/strings/vendor/` | ready | 96 | 100 | napi-rs | - |
| 2 | `src/tools/business/credit-note-generator/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/business/ean-13-barcode/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/business/emi-calculator/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/business/markup-calculator/` | ready | 34 | 100 | napi-rs | - |
| 2 | `src/tools/business/proforma-invoice/` | ready | 39 | 100 | napi-rs | - |
| 2 | `src/tools/business/purchase-order-generator/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/business/quote-generator/` | ready | 39 | 100 | napi-rs | - |
| 2 | `src/tools/business/receipt-generator/` | ready | 39 | 100 | napi-rs | - |
| 2 | `src/tools/business/simple-bill-generator/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/business/sip-calculator/` | ready | 56 | 100 | napi-rs | - |
| 2 | `src/tools/business/swot-analysis/` | ready | 53 | 100 | napi-rs | - |
| 2 | `src/tools/business/upc-a-barcode/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/calc/area-converter/` | ready | 36 | 100 | napi-rs | - |
| 2 | `src/tools/calc/data-size-converter/` | ready | 41 | 100 | napi-rs | - |
| 2 | `src/tools/calc/length-converter/` | ready | 37 | 100 | napi-rs | - |
| 2 | `src/tools/calc/percentage-change-calculator/` | ready | 34 | 100 | napi-rs | - |
| 2 | `src/tools/calc/speed-converter/` | ready | 37 | 100 | napi-rs | - |
| 2 | `src/tools/calc/temperature-converter/` | ready | 36 | 100 | napi-rs | - |
| 2 | `src/tools/calc/unix-timestamp-converter/` | ready | 42 | 100 | napi-rs | - |
| 2 | `src/tools/calc/volume-converter/` | ready | 39 | 100 | napi-rs | - |
| 2 | `src/tools/calc/weight-converter/` | ready | 38 | 100 | napi-rs | - |
| 2 | `src/tools/code/css-minifier/` | ready | 44 | 100 | napi-rs | - |
| 2 | `src/tools/code/html-minifier/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/code/sql-minifier/` | ready | 42 | 100 | napi-rs | - |
| 2 | `src/tools/code/text-to-ascii-codes/` | ready | 44 | 100 | napi-rs | - |
| 2 | `src/tools/code/text-to-binary/` | ready | 44 | 100 | napi-rs | - |
| 2 | `src/tools/code/text-to-octal/` | ready | 42 | 100 | napi-rs | - |
| 2 | `src/tools/data/json-unflatten/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/data/mock-json-generator/` | ready | 39 | 100 | napi-rs | - |
| 2 | `src/tools/data/tsv-to-csv/` | ready | 42 | 100 | napi-rs | - |
| 2 | `src/tools/data/yaml-formatter/` | ready | 47 | 100 | napi-rs | - |
| 2 | `src/tools/design/svg-to-jpg/` | ready | 46 | 100 | napi-rs | - |
| 2 | `src/tools/design/svg-to-webp/` | ready | 41 | 100 | napi-rs | - |
| 2 | `src/tools/files/file-type-detector/` | ready | 44 | 100 | napi-rs | - |
| 2 | `src/tools/files/folder-overview/` | ready | 44 | 100 | napi-rs | - |
| 2 | `src/tools/image/add-caption-to-image/` | ready | 47 | 100 | napi-rs | - |
| 2 | `src/tools/image/avif-to-jpg/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/image/avif-to-png/` | ready | 31 | 100 | napi-rs | - |
| 2 | `src/tools/image/batch-image-converter/` | ready | 54 | 100 | napi-rs | - |
| 2 | `src/tools/image/batch-image-resizer/` | ready | 50 | 100 | napi-rs | - |
| 2 | `src/tools/image/blur-image/` | ready | 45 | 100 | napi-rs | - |
| 2 | `src/tools/image/bmp-to-png/` | ready | 38 | 100 | napi-rs | - |
| 2 | `src/tools/image/colorize-image/` | ready | 31 | 100 | napi-rs | - |
| 2 | `src/tools/image/duotone-effect/` | ready | 39 | 100 | napi-rs | - |
| 2 | `src/tools/image/edge-detection/` | ready | 44 | 100 | napi-rs | - |
| 2 | `src/tools/image/emboss-effect/` | ready | 31 | 100 | napi-rs | - |
| 2 | `src/tools/image/film-grain/` | ready | 40 | 100 | napi-rs | - |
| 2 | `src/tools/image/gamma-correction/` | ready | 40 | 100 | napi-rs | - |
| 2 | `src/tools/image/gif-to-png/` | ready | 32 | 100 | napi-rs | - |
| 2 | `src/tools/image/grayscale-image/` | ready | 44 | 100 | napi-rs | - |
| 2 | `src/tools/image/hue-shift/` | ready | 60 | 100 | napi-rs | - |
| 2 | `src/tools/image/image-filters/` | ready | 46 | 100 | napi-rs | - |
| 2 | `src/tools/image/invert-colors/` | ready | 60 | 100 | napi-rs | - |
| 2 | `src/tools/image/jpg-to-png/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/image/jpg-to-webp/` | ready | 38 | 100 | napi-rs | - |
| 2 | `src/tools/image/laptop-mockup/` | ready | 45 | 100 | napi-rs | - |
| 2 | `src/tools/image/mac-window-frame/` | ready | 45 | 100 | napi-rs | - |
| 2 | `src/tools/image/phone-mockup/` | ready | 45 | 100 | napi-rs | - |
| 2 | `src/tools/image/photo-to-sketch/` | ready | 60 | 100 | napi-rs | - |
| 2 | `src/tools/image/pixel-art-effect/` | ready | 63 | 100 | napi-rs | - |
| 2 | `src/tools/image/png-to-webp/` | ready | 42 | 100 | napi-rs | - |
| 2 | `src/tools/image/posterize-image/` | ready | 60 | 100 | napi-rs | - |
| 2 | `src/tools/image/remove-white-background/` | ready | 45 | 100 | napi-rs | - |
| 2 | `src/tools/image/sepia-filter/` | ready | 61 | 100 | napi-rs | - |
| 2 | `src/tools/image/sharpen-image/` | ready | 60 | 100 | napi-rs | - |
| 2 | `src/tools/image/solarize-image/` | ready | 60 | 100 | napi-rs | - |
| 2 | `src/tools/image/stitch-images-horizontal/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/image/strip-image-metadata/` | ready | 51 | 100 | napi-rs | - |
| 2 | `src/tools/image/text-favicon/` | ready | 49 | 100 | napi-rs | - |
| 2 | `src/tools/image/threshold-image/` | ready | 64 | 100 | napi-rs | - |
| 2 | `src/tools/image/web-image-optimizer/` | ready | 53 | 100 | napi-rs | - |
| 2 | `src/tools/image/webp-to-jpg/` | ready | 38 | 100 | napi-rs | - |
| 2 | `src/tools/image/webp-to-png/` | ready | 31 | 100 | napi-rs | - |
| 2 | `src/tools/image/windows-window-frame/` | ready | 45 | 100 | napi-rs | - |
| 2 | `src/tools/media/binaural-beats/` | ready | 42 | 100 | napi-rs | - |
| 2 | `src/tools/media/flac-to-mp3/` | ready | 46 | 100 | napi-rs | - |
| 2 | `src/tools/media/frequency-sweep/` | ready | 40 | 100 | napi-rs | - |
| 2 | `src/tools/media/images-to-gif/` | ready | 48 | 100 | napi-rs | - |
| 2 | `src/tools/media/mov-to-mp4/` | ready | 52 | 100 | napi-rs | - |
| 2 | `src/tools/media/mp4-to-webm/` | ready | 42 | 100 | napi-rs | - |
| 2 | `src/tools/media/ogg-to-mp3/` | ready | 42 | 100 | napi-rs | - |
| 2 | `src/tools/media/volume-booster/` | ready | 46 | 100 | napi-rs | - |
| 2 | `src/tools/media/webm-to-mp4/` | ready | 47 | 100 | napi-rs | - |
| 2 | `src/tools/pdf/extract-odd-even-pages/` | ready | 42 | 100 | napi-rs | - |
| 2 | `src/tools/pdf/html-to-pdf/` | ready | 48 | 100 | napi-rs | - |
| 2 | `src/tools/pdf/pdf-to-jpg/` | ready | 46 | 100 | napi-rs | - |
| 2 | `src/tools/pdf/pdf-to-png/` | ready | 41 | 100 | napi-rs | - |
| 2 | `src/tools/pdf/remove-pdf-page-ranges/` | ready | 42 | 100 | napi-rs | - |
| 2 | `src/tools/pdf/unlock-pdf/` | ready | 48 | 100 | napi-rs | - |
| 2 | `src/tools/security/decrypt-text/` | ready | 45 | 100 | napi-rs | - |
| 2 | `src/tools/security/file-checksum/` | ready | 46 | 100 | napi-rs | - |
| 2 | `src/tools/security/jwt-expiry-inspector/` | ready | 44 | 100 | napi-rs | - |
| 2 | `src/tools/security/random-hex-generator/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/security/rsa-key-generator/` | ready | 36 | 100 | napi-rs | - |
| 2 | `src/tools/security/secret-key-generator/` | ready | 36 | 100 | napi-rs | - |
| 2 | `src/tools/security/ssh-key-generator/` | ready | 47 | 100 | napi-rs | - |
| 2 | `src/tools/social/bold-text-generator/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/social/bubble-text-generator/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/social/cursive-text-generator/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/social/instagram-post-image/` | ready | 49 | 100 | napi-rs | - |
| 2 | `src/tools/social/instagram-story-image/` | ready | 49 | 100 | napi-rs | - |
| 2 | `src/tools/social/italic-text-generator/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/social/line-break-formatter/` | ready | 50 | 100 | napi-rs | - |
| 2 | `src/tools/social/linkedin-banner-image/` | ready | 48 | 100 | napi-rs | - |
| 2 | `src/tools/social/linkedin-post-image/` | ready | 48 | 100 | napi-rs | - |
| 2 | `src/tools/social/open-graph-image-maker/` | ready | 54 | 100 | napi-rs | - |
| 2 | `src/tools/social/pinterest-pin-image/` | ready | 50 | 100 | napi-rs | - |
| 2 | `src/tools/social/small-caps-generator/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/social/strikethrough-text/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/social/upside-down-text/` | ready | 35 | 100 | napi-rs | - |
| 2 | `src/tools/social/x-header-image/` | ready | 48 | 100 | napi-rs | - |
| 2 | `src/tools/social/x-post-image/` | ready | 48 | 100 | napi-rs | - |
| 2 | `src/tools/social/youtube-banner-image/` | ready | 48 | 100 | napi-rs | - |
| 2 | `src/tools/social/youtube-thumbnail-image/` | ready | 48 | 100 | napi-rs | - |
| 2 | `src/tools/text/camel-case/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/text/character-counter/` | ready | 45 | 100 | napi-rs | - |
| 2 | `src/tools/text/constant-case/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/text/dot-case/` | ready | 55 | 100 | napi-rs | - |
| 2 | `src/tools/text/extract-mentions/` | ready | 55 | 100 | napi-rs | - |
| 2 | `src/tools/text/extract-numbers/` | ready | 59 | 100 | napi-rs | - |
| 2 | `src/tools/text/kebab-case/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/text/line-counter/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/text/lowercase/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/text/markdown-preview/` | ready | 42 | 100 | napi-rs | - |
| 2 | `src/tools/text/paragraph-counter/` | ready | 40 | 100 | napi-rs | - |
| 2 | `src/tools/text/pascal-case/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/text/path-case/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/text/reading-time-calculator/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/text/remove-duplicate-lines/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/text/remove-empty-lines/` | ready | 40 | 100 | napi-rs | - |
| 2 | `src/tools/text/remove-extra-spaces/` | ready | 40 | 100 | napi-rs | - |
| 2 | `src/tools/text/reverse-lines/` | ready | 46 | 100 | napi-rs | - |
| 2 | `src/tools/text/sentence-case/` | ready | 42 | 100 | napi-rs | - |
| 2 | `src/tools/text/sentence-counter/` | ready | 41 | 100 | napi-rs | - |
| 2 | `src/tools/text/shuffle-lines/` | ready | 46 | 100 | napi-rs | - |
| 2 | `src/tools/text/snake-case/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/text/sort-lines/` | ready | 51 | 100 | napi-rs | - |
| 2 | `src/tools/text/title-case/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/tools/text/trim-whitespace/` | ready | 41 | 100 | napi-rs | - |
| 2 | `src/tools/text/uppercase/` | ready | 43 | 100 | napi-rs | - |
| 2 | `src/engines/ad-metrics/` | ready | 44 | 99 | napi-rs | Exceptions (6) |
| 2 | `src/engines/audio-filters/` | ready | 176 | 99 | napi-rs | Number semantics (7); Exceptions (4) |
| 2 | `src/engines/tile-pattern/` | ready | 271 | 98 | napi-rs | Exceptions (4); Number semantics (1) |
| 2 | `src/strings/shells/` | ready | 175 | 98 | napi-rs | - |
| 2 | `src/tools/code/hex-to-text/` | ready | 52 | 98 | napi-rs | Async and promises (4) |
| 2 | `src/tools/data/json-string-unescape/` | ready | 50 | 98 | napi-rs | Async and promises (4) |
| 2 | `src/tools/social/facebook-cover-image/` | ready | 61 | 98 | napi-rs | Async and promises (4) |
| 2 | `src/tools/business/packing-slip-generator/` | ready | 47 | 97 | napi-rs | Async and promises (7) |
| 2 | `src/tools/calc/est-to-utc/` | ready | 48 | 97 | napi-rs | Async and promises (6) |
| 2 | `src/tools/calc/pst-to-cst/` | ready | 49 | 97 | napi-rs | Async and promises (6) |
| 2 | `src/tools/code/semver-parser/` | ready | 50 | 97 | napi-rs | Async and promises (5) |
| 2 | `src/tools/data/csv-to-tsv/` | ready | 55 | 97 | napi-rs | Async and promises (5) |
| 2 | `src/tools/data/mock-csv-generator/` | ready | 53 | 97 | napi-rs | Async and promises (6) |
| 2 | `src/tools/image/png-to-jpg/` | ready | 55 | 97 | napi-rs | Async and promises (6) |
| 2 | `src/tools/image/stitch-screenshots-vertical/` | ready | 61 | 97 | napi-rs | Async and promises (6) |
| 2 | `src/tools/text/extract-urls/` | ready | 58 | 97 | napi-rs | Async and promises (6) |
| 2 | `src/engines/compound-growth/` | ready | 155 | 96 | napi-rs | Exceptions (13); Number semantics (13) |
| 2 | `src/tools/code/axios-code-generator/` | ready | 92 | 96 | napi-rs | Async and promises (6) |
| 2 | `src/tools/code/html-entity-decoder/` | ready | 65 | 96 | napi-rs | Async and promises (8) |
| 2 | `src/tools/code/url-decoder/` | ready | 59 | 96 | napi-rs | Async and promises (9) |
| 2 | `src/tools/code/utm-remover/` | ready | 60 | 96 | napi-rs | Async and promises (8) |
| 2 | `src/tools/design/responsive-font-calculator/` | ready | 51 | 96 | napi-rs | Async and promises (7) |
| 2 | `src/tools/image/heic-to-png/` | ready | 69 | 96 | napi-rs | Async and promises (7) |
| 2 | `src/tools/image/palette-from-image/` | ready | 67 | 96 | napi-rs | Async and promises (6) |
| 2 | `src/tools/pdf/pdf-version-checker/` | ready | 74 | 96 | napi-rs | Async and promises (6) |
| 2 | `src/tools/pdf/reverse-pdf-pages/` | ready | 57 | 96 | napi-rs | Async and promises (9) |
| 2 | `src/tools/text/extract-hashtags/` | ready | 69 | 96 | napi-rs | Async and promises (8) |
| 2 | `src/tools/calc/circle-calculator/` | ready | 71 | 95 | napi-rs | Async and promises (10) |
| 2 | `src/tools/code/httpie-command-generator/` | ready | 85 | 95 | napi-rs | Async and promises (8) |
| 2 | `src/tools/text/extract-phone-numbers/` | ready | 77 | 95 | napi-rs | Async and promises (10) |
| 2 | `src/engines/image-layout/` | ready | 235 | 93 | napi-rs | Exceptions (7); Number semantics (3) |
| 2 | `src/tools/code/base64-decoder/` | ready | 81 | 93 | napi-rs | Async and promises (20) |
| 2 | `src/tools/data/json-to-csv/` | ready | 85 | 93 | napi-rs | Async and promises (16) |
| 2 | `src/tools/image/heic-to-webp/` | ready | 97 | 93 | napi-rs | Async and promises (14) |
| 2 | `src/tools/media/mp3-to-wav/` | ready | 107 | 93 | napi-rs | Async and promises (11); Exceptions (1) |
| 2 | `src/tools/media/nightcore-maker/` | ready | 84 | 92 | napi-rs | String offsets and slicing (1); Async and promises (6) |
| 2 | `src/tools/pdf/heic-to-pdf/` | ready | 79 | 92 | napi-rs | Async and promises (7) |
| 2 | `src/tools/pdf/markdown-to-pdf/` | ready | 71 | 92 | napi-rs | Async and promises (8) |
| 2 | `src/tools/pdf/pdf-color-space-inspector/` | ready | 90 | 92 | napi-rs | Async and promises (7) |
| 2 | `src/tools/pdf/restrict-pdf-permissions/` | ready | 87 | 92 | napi-rs | Async and promises (22) |
| 2 | `src/tools/security/decrypt-file/` | ready | 121 | 92 | napi-rs | Async and promises (13); JSON round-trips (1) |
| 2 | `src/tools/pdf/pdf-font-inspector/` | ready | 81 | 91 | napi-rs | Async and promises (8) |
| 2 | `src/engines/color-quantize/` | ready | 373 | 90 | napi-rs | Insertion-ordered maps and object keys (1); Number semantics (15) |
| 2 | `src/engines/pixel-geometry/` | ready | 123 | 90 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 2 | `src/tools/calc/cst-time-now/` | ready | 60 | 90 | napi-rs | Regex features the `regex` crate lacks (2); Async and promises (6) |
| 2 | `src/tools/calc/est-time-now/` | ready | 60 | 90 | napi-rs | Regex features the `regex` crate lacks (2); Async and promises (6) |
| 2 | `src/tools/calc/pst-time-now/` | ready | 56 | 90 | napi-rs | Regex features the `regex` crate lacks (2); Async and promises (6) |
| 2 | `src/tools/calc/weeks-in-a-year/` | ready | 71 | 90 | napi-rs | Date parsing (1); Async and promises (12) |
| 2 | `src/tools/image/png-to-gif/` | ready | 100 | 90 | napi-rs | String offsets and slicing (1); Async and promises (8) |
| 2 | `src/tools/pdf/change-pdf-password/` | ready | 107 | 90 | napi-rs | Async and promises (39) |
| 2 | `src/tools/pdf/png-to-pdf/` | ready | 94 | 90 | napi-rs | Async and promises (13) |
| 2 | `src/tools/pdf/resize-pdf-to-a4/` | ready | 90 | 90 | napi-rs | Async and promises (11) |
| 2 | `src/tools/pdf/resize-pdf-to-letter/` | ready | 90 | 90 | napi-rs | Async and promises (11) |
| 2 | `src/tools/image/vignette-effect/` | ready | 87 | 89 | napi-rs | String offsets and slicing (1); Async and promises (17) |
| 2 | `src/tools/social/instagram-carousel-splitter/` | ready | 79 | 88 | napi-rs | Async and promises (8); Insertion-ordered maps and object keys (2) |
| 2 | `src/tools/image/heic-to-jpg/` | ready | 113 | 86 | napi-rs | Async and promises (15); Insertion-ordered maps and object keys (2) |
| 2 | `src/tools/image/make-image-square/` | ready | 103 | 86 | napi-rs | String offsets and slicing (1); Async and promises (16) |
| 2 | `src/tools/pdf/csv-to-pdf/` | ready | 85 | 86 | napi-rs | String offsets and slicing (1); Async and promises (13) |
| 2 | `src/tools/pdf/jpg-to-pdf/` | ready | 118 | 86 | napi-rs | Async and promises (21); Exceptions (3) |
| 2 | `src/engines/descriptive-stats/` | ready | 216 | 85 | napi-rs | Regex features the `regex` crate lacks (2); Insertion-ordered maps and object keys (1) |
| 2 | `src/engines/number-words/` | ready | 137 | 85 | napi-rs | String offsets and slicing (3); Regex features the `regex` crate lacks (2) |
| 2 | `src/tools/image/jpg-to-gif/` | ready | 130 | 85 | napi-rs | Regex features the `regex` crate lacks (1); Async and promises (29) |
| 2 | `src/tools/image/png-to-ico/` | ready | 175 | 84 | napi-rs | String offsets and slicing (1); Async and promises (22) |
| 2 | `src/engines/css-length/` | ready | 163 | 83 | napi-rs | String offsets and slicing (1); Intl and locale-aware strings (1) |
| 2 | `src/engines/pdf-geometry/` | ready | 213 | 83 | napi-rs | Async and promises (6); Insertion-ordered maps and object keys (3) |
| 2 | `src/engines/number-display/` | ready | 73 | 82 | napi-rs | String offsets and slicing (4); Number semantics (6) |
| 2 | `src/tools/image/gif-to-jpg/` | ready | 147 | 82 | napi-rs | String offsets and slicing (2); Async and promises (20) |
| 2 | `src/engines/secure-random/` | ready | 71 | 81 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 2 | `src/engines/qr-matrix/` | ready | 158 | 80 | napi-rs | Async and promises (2); Callback-shaped APIs (2) |
| 2 | `src/strings/ui/` | ready | 407 | 80 | napi-rs | Intl and locale-aware strings (2) |
| 2 | `src/tools/image/add-logo-to-image/` | ready | 153 | 80 | napi-rs | String offsets and slicing (3); Async and promises (26) |
| 2 | `src/tools/pdf/pdf-to-csv/` | ready | 187 | 80 | napi-rs | Async and promises (26); Insertion-ordered maps and object keys (2) |
| 2 | `src/engines/prettier-format/` | caution | 147 | 79 | napi-rs | Regex features the `regex` crate lacks (3); Async and promises (19) |
| 2 | `src/engines/image-filters/` | ready | 633 | 78 | napi-rs | String offsets and slicing (1); Callback-shaped APIs (2) |
| 2 | `src/engines/base64/` | ready | 47 | 77 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 2 | `src/engines/image-text-layer/` | ready | 370 | 77 | napi-rs | Intl and locale-aware strings (1); Callback-shaped APIs (2) |
| 2 | `src/tools/image/split-image-in-half/` | ready | 122 | 75 | napi-rs | String offsets and slicing (2); Async and promises (26) |
| 2 | `src/engines/sql-emit/` | ready | 306 | 74 | napi-rs | String offsets and slicing (5); Regex features the `regex` crate lacks (5) |
| 2 | `src/engines/css-effects/` | ready | 118 | 73 | napi-rs | String offsets and slicing (4); Insertion-ordered maps and object keys (2) |
| 2 | `src/engines/timer-clock/` | ready | 189 | 72 | napi-rs | String offsets and slicing (5); Regex features the `regex` crate lacks (1) |
| 2 | `src/engines/byte-codec/` | ready | 154 | 71 | napi-rs | String offsets and slicing (4); Regex features the `regex` crate lacks (4) |
| 2 | `src/engines/gif-decode/` | ready | 475 | 70 | napi-rs | Intl and locale-aware strings (2); String offsets and slicing (1) |
| 2 | `src/engines/http-request/` | ready | 247 | 69 | napi-rs | String offsets and slicing (12); Regex features the `regex` crate lacks (3) |
| 2 | `src/engines/integer-math/` | ready | 237 | 69 | napi-rs | Regex features the `regex` crate lacks (4); String offsets and slicing (1) |
| 2 | `src/engines/regex-run/` | ready | 107 | 64 | napi-rs | String offsets and slicing (16); Regexes built at runtime (4) |
| 2 | `src/engines/csv-table/` | ready | 280 | 63 | napi-rs | String offsets and slicing (18); Regex features the `regex` crate lacks (1) |
| 2 | `src/engines/pdf-form/` | ready | 431 | 63 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 2 | `src/engines/markdown/` | ready | 130 | 62 | napi-rs | String offsets and slicing (5); Regex features the `regex` crate lacks (2) |
| 2 | `src/engines/screenshot-frame/` | ready | 808 | 62 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 2 | `src/engines/business-docs/` | ready | 605 | 61 | napi-rs | String offsets and slicing (4); Intl and locale-aware strings (4) |
| 2 | `src/strings/site/` | ready | 835 | 60 | napi-rs | String offsets and slicing (3); Regex features the `regex` crate lacks (3) |
| 2 | `src/engines/spreadsheet-workbook/` | ready | 535 | 59 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (2) |
| 2 | `src/engines/time-span/` | ready | 189 | 59 | napi-rs | String offsets and slicing (12); Regex features the `regex` crate lacks (5) |
| 2 | `src/engines/ip-address/` | ready | 371 | 58 | napi-rs | String offsets and slicing (13); Regex features the `regex` crate lacks (3) |
| 2 | `src/engines/json-tree/` | ready | 312 | 58 | napi-rs | String offsets and slicing (17); Regex features the `regex` crate lacks (7) |
| 2 | `src/engines/svg-document/` | ready | 212 | 58 | napi-rs | String offsets and slicing (14); Regex features the `regex` crate lacks (8) |
| 2 | `src/engines/password-encryption/` | ready | 380 | 52 | napi-rs | String offsets and slicing (5); Intl and locale-aware strings (1) |
| 2 | `src/engines/gif-encode/` | ready | 700 | 51 | napi-rs | String offsets and slicing (4); Async and promises (6) |
| 2 | `src/engines/line-diff/` | caution | 603 | 46 | napi-rs | String offsets and slicing (37); Regex features the `regex` crate lacks (2) |
| 2 | `src/engines/time-zones/` | caution | 330 | 45 | napi-rs | String offsets and slicing (8); Date parsing (5) |
| 2 | `src/engines/csv/` | caution | 401 | 44 | napi-rs | String offsets and slicing (36); Regex features the `regex` crate lacks (2) |
| 2 | `src/engines/video-frames/` | caution | 516 | 38 | napi-rs | Intl and locale-aware strings (7); String offsets and slicing (6) |
| 2 | `src/engines/image-metadata/` | caution | 797 | 37 | napi-rs | String offsets and slicing (14); Async and promises (9) |
| 2 | `src/engines/css-color/` | caution | 466 | 36 | napi-rs | String offsets and slicing (17); Regex features the `regex` crate lacks (11) |
| 2 | `src/engines/subtitles/` | caution | 574 | 36 | napi-rs | String offsets and slicing (22); Regex features the `regex` crate lacks (13) |
| 2 | `src/engines/xml-markup/` | caution | 656 | 34 | napi-rs | String offsets and slicing (50); Regex features the `regex` crate lacks (2) |
| 2 | `src/engines/calendar-date/` | caution | 350 | 32 | napi-rs | String offsets and slicing (9); Date parsing (7) |
| 2 | `src/engines/text-stats/` | caution | 1020 | 24 | napi-rs | String offsets and slicing (37); Regex features the `regex` crate lacks (6) |
| 2 | `src/engines/audio-buffer/` | caution | 1569 | 1 | napi-rs | String offsets and slicing (17); Regex features the `regex` crate lacks (1) |
| 2 | `src/engines/pdf-recompress/` | caution | 2072 | 1 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 2 | `src/engines/media-container/` | caution | 2391 | 0 | napi-rs | String offsets and slicing (13); Regex features the `regex` crate lacks (3) |
| 3 | `src/engines/xml-json/` | ready | 320 | 76 | napi-rs | Regex features the `regex` crate lacks (3); String offsets and slicing (2) |
| 3 | `src/engines/ink-strokes/` | ready | 442 | 72 | napi-rs | String offsets and slicing (4); Reflection and prototypes (16) |
| 3 | `src/engines/csv-grid/` | ready | 127 | 71 | napi-rs | String offsets and slicing (4); Regex features the `regex` crate lacks (1) |
| 3 | `src/engines/decimal-notation/` | ready | 223 | 68 | napi-rs | String offsets and slicing (12); Regex features the `regex` crate lacks (7) |
| 3 | `src/engines/csv-profile/` | ready | 432 | 65 | napi-rs | String offsets and slicing (12); Regex features the `regex` crate lacks (2) |
| 3 | `src/engines/rational/` | ready | 150 | 64 | napi-rs | String offsets and slicing (11); Regex features the `regex` crate lacks (3) |
| 3 | `src/engines/tone-synth/` | ready | 517 | 57 | napi-rs | Callback-shaped APIs (13); Async and promises (6) |
| 3 | `src/engines/html-markdown/` | ready | 377 | 55 | napi-rs | Regex features the `regex` crate lacks (16); String offsets and slicing (3) |
| 3 | `src/engines/audio-effects/` | caution | 1446 | 33 | napi-rs | String offsets and slicing (3); Async and promises (14) |
| 3 | `src/engines/table-formats/` | caution | 831 | 32 | napi-rs | String offsets and slicing (14); Regex features the `regex` crate lacks (12) |
| 3 | `src/engines/ledger-document/` | caution | 484 | 24 | napi-rs | String offsets and slicing (21); Regex features the `regex` crate lacks (9) |
| 3 | `src/engines/curl-command/` | caution | 1303 | 20 | napi-rs | String offsets and slicing (56); Regex features the `regex` crate lacks (4) |
| 3 | `src/engines/media-capture/` | caution | 1191 | 8 | napi-rs | Date parsing (6); String offsets and slicing (4) |
| 3 | `src/engines/x509-fields/` | caution | 834 | 8 | napi-rs | String offsets and slicing (21); Regex features the `regex` crate lacks (8) |
| 3 | `src/engines/byte-recipe/` | caution | 1616 | 0 | napi-rs | String offsets and slicing (9); Regex features the `regex` crate lacks (3) |
| 3 | `src/engines/email-message/` | caution | 1546 | 0 | napi-rs | String offsets and slicing (33); Regex features the `regex` crate lacks (17) |
| 3 | `src/engines/pdf-inspect/` | caution | 2242 | 0 | napi-rs | String offsets and slicing (23); Regex features the `regex` crate lacks (12) |
| 3 | `src/engines/video-transcode/` | caution | 6914 | 0 | napi-rs | String offsets and slicing (20); Intl and locale-aware strings (3) |
| 3 | `src/lib/vendor/` | blocked | 2002 | 0 | napi-rs | String offsets and slicing (12); Regex features the `regex` crate lacks (7) |
| 3 | `src/ui/` | keep | 3971 | 0 | keep | String offsets and slicing (9); Intl and locale-aware strings (1) |
| 4 | `src/engines/csv-key/` | ready | 68 | 99 | napi-rs | Insertion-ordered maps and object keys (1); Exceptions (1) |
| 4 | `src/tools/media/wav-to-mp3/` | ready | 79 | 96 | napi-rs | Async and promises (7) |
| 4 | `src/tools/design/css-filter-from-color/` | keep | 480 | 91 | keep | Callback-shaped APIs (1); URL and encoding APIs (1) |
| 4 | `src/tools/text/rich-text-to-markdown/` | keep | 332 | 89 | keep | Async and promises (15) |
| 4 | `src/ui/image-formats/` | keep | 85 | 87 | keep | - |
| 4 | `src/tools/calc/countdown-timer/` | keep | 342 | 85 | keep | Async and promises (9); Callback-shaped APIs (1) |
| 4 | `src/tools/calc/stopwatch/` | keep | 328 | 84 | keep | Async and promises (15); Insertion-ordered maps and object keys (1) |
| 4 | `src/tools/media/video-to-mp3/` | ready | 150 | 84 | napi-rs | String offsets and slicing (1); Async and promises (16) |
| 4 | `src/tools/social/fancy-text-generator/` | keep | 312 | 84 | keep | String offsets and slicing (1); Async and promises (10) |
| 4 | `src/tools/calc/pomodoro-timer/` | keep | 486 | 82 | keep | Async and promises (2); Dynamic typing (1) |
| 4 | `src/tools/files/outlook-msg-viewer/` | ready | 184 | 82 | napi-rs | Date parsing (1); Async and promises (41) |
| 4 | `src/tools/code/ascii-table/` | keep | 270 | 81 | keep | String offsets and slicing (7); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/media/m4a-to-mp3/` | ready | 138 | 81 | napi-rs | String offsets and slicing (1); Async and promises (11) |
| 4 | `src/tools/pdf/pdf-form-fields-inspector/` | keep | 419 | 81 | keep | Async and promises (14); Insertion-ordered maps and object keys (1) |
| 4 | `src/tools/calc/world-clock/` | keep | 379 | 79 | keep | String offsets and slicing (1); Async and promises (9) |
| 4 | `src/tools/media/dtmf-tone-generator/` | keep | 405 | 79 | keep | String offsets and slicing (1); Async and promises (10) |
| 4 | `src/tools/media/tone-generator/` | keep | 588 | 78 | keep | Async and promises (28); Exceptions (4) |
| 4 | `src/tools/media/video-converter/` | keep | 624 | 78 | keep | Async and promises (34); Exceptions (3) |
| 4 | `src/tools/media/audio-waveform-image/` | keep | 603 | 77 | keep | Async and promises (22); URL and encoding APIs (1) |
| 4 | `src/tools/text/lorem-ipsum-generator/` | keep | 344 | 77 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/media/video-speed-changer/` | keep | 536 | 74 | keep | Intl and locale-aware strings (2); Async and promises (25) |
| 4 | `src/tools/pdf/pdf-page-counter/` | keep | 432 | 74 | keep | String offsets and slicing (2); Async and promises (17) |
| 4 | `src/tools/text/typing-speed-test/` | keep | 547 | 73 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/pdf/fill-pdf-form/` | keep | 588 | 72 | keep | Async and promises (21); Insertion-ordered maps and object keys (4) |
| 4 | `src/tools/security/encrypted-share-link/` | keep | 515 | 72 | keep | Regex features the `regex` crate lacks (1); Async and promises (39) |
| 4 | `src/tools/media/slowed-reverb-maker/` | keep | 539 | 71 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/social/open-graph-preview/` | keep | 501 | 71 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 4 | `src/tools/calc/todays-date/` | keep | 312 | 70 | keep | Date parsing (6); Intl and locale-aware strings (2) |
| 4 | `src/tools/files/folder-tree-generator/` | keep | 532 | 70 | keep | String offsets and slicing (2); Intl and locale-aware strings (1) |
| 4 | `src/tools/media/8d-audio-converter/` | keep | 549 | 70 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/security/csr-generator/` | keep | 617 | 70 | keep | String offsets and slicing (2); Async and promises (53) |
| 4 | `src/tools/media/audio-spectrogram/` | keep | 723 | 69 | keep | Async and promises (20); Insertion-ordered maps and object keys (1) |
| 4 | `src/tools/media/compress-video/` | keep | 741 | 69 | keep | Intl and locale-aware strings (1); Async and promises (39) |
| 4 | `src/tools/design/cubic-bezier-editor/` | keep | 532 | 68 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/media/crop-video/` | keep | 796 | 68 | keep | Intl and locale-aware strings (1); Async and promises (33) |
| 4 | `src/tools/media/webcam-photo/` | keep | 683 | 68 | keep | Regex features the `regex` crate lacks (1); Async and promises (29) |
| 4 | `src/tools/code/git-command-reference/` | keep | 564 | 67 | keep | Regex features the `regex` crate lacks (2); Intl and locale-aware strings (1) |
| 4 | `src/tools/data/excel-viewer/` | keep | 526 | 67 | keep | String offsets and slicing (2); Async and promises (29) |
| 4 | `src/tools/media/guitar-tuner/` | keep | 794 | 67 | keep | Regex features the `regex` crate lacks (1); Async and promises (54) |
| 4 | `src/tools/media/hearing-test/` | keep | 555 | 67 | keep | String offsets and slicing (1); Async and promises (50) |
| 4 | `src/tools/media/speaker-test/` | keep | 519 | 67 | keep | Regex features the `regex` crate lacks (3); Async and promises (56) |
| 4 | `src/tools/media/video-looper/` | keep | 633 | 67 | keep | Intl and locale-aware strings (4); Async and promises (43) |
| 4 | `src/engines/pdf-page-raster/` | ready | 319 | 66 | napi-rs | String offsets and slicing (1); Async and promises (18) |
| 4 | `src/tools/design/flexbox-playground/` | keep | 544 | 66 | keep | Regex features the `regex` crate lacks (4); String offsets and slicing (2) |
| 4 | `src/tools/media/loudness-meter/` | keep | 864 | 66 | keep | String offsets and slicing (1); Async and promises (17) |
| 4 | `src/tools/media/video-to-gif/` | keep | 725 | 66 | keep | Async and promises (24); URL and encoding APIs (2) |
| 4 | `src/tools/social/robots-txt-generator/` | keep | 507 | 65 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 4 | `src/tools/code/css-playground/` | keep | 650 | 64 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/code/gitignore-generator/` | keep | 944 | 64 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/media/virtual-piano/` | keep | 795 | 63 | keep | String offsets and slicing (1); Async and promises (26) |
| 4 | `src/tools/code/diff-checker/` | keep | 665 | 62 | keep | String offsets and slicing (2); Async and promises (24) |
| 4 | `src/tools/files/file-compare/` | keep | 453 | 62 | keep | String offsets and slicing (4); Intl and locale-aware strings (1) |
| 4 | `src/tools/media/sound-level-meter/` | keep | 773 | 62 | keep | Regex features the `regex` crate lacks (2); Intl and locale-aware strings (1) |
| 4 | `src/tools/files/dummy-file-generator/` | keep | 490 | 61 | keep | String offsets and slicing (2); Async and promises (28) |
| 4 | `src/tools/media/bpm-detector/` | keep | 862 | 61 | keep | String offsets and slicing (1); Async and promises (23) |
| 4 | `src/engines/rational-matrix/` | caution | 723 | 60 | napi-rs | String offsets and slicing (16); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/design/svg-viewer/` | keep | 521 | 60 | keep | Regex features the `regex` crate lacks (7); String offsets and slicing (2) |
| 4 | `src/tools/media/video-volume-booster/` | keep | 708 | 60 | keep | Intl and locale-aware strings (3); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/security/key-pair-generator/` | keep | 589 | 60 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/data/json-diff/` | keep | 685 | 59 | keep | String offsets and slicing (3); Async and promises (15) |
| 4 | `src/tools/media/metronome/` | keep | 731 | 59 | keep | Regex features the `regex` crate lacks (3); String offsets and slicing (2) |
| 4 | `src/tools/text/markdown-diff/` | keep | 554 | 59 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (1) |
| 4 | `src/engines/pdf-security/` | ready | 556 | 57 | napi-rs | String offsets and slicing (1); Intl and locale-aware strings (1) |
| 4 | `src/tools/code/keyboard-event-inspector/` | keep | 564 | 57 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/media/webcam-recorder/` | keep | 762 | 57 | keep | Regex features the `regex` crate lacks (4); Regexes built at runtime (1) |
| 4 | `src/tools/business/invoice-generator/` | keep | 978 | 56 | keep | Date parsing (3); String offsets and slicing (1) |
| 4 | `src/tools/design/css-grid-generator/` | keep | 765 | 56 | keep | Regex features the `regex` crate lacks (4); String offsets and slicing (2) |
| 4 | `src/tools/security/browser-fingerprint-viewer/` | keep | 587 | 56 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/media/screen-recorder/` | keep | 645 | 55 | keep | Regex features the `regex` crate lacks (3); String offsets and slicing (1) |
| 4 | `src/tools/calc/printable-calendar/` | keep | 589 | 54 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/design/svg-sprite-builder/` | keep | 553 | 54 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/files/notebook-viewer/` | keep | 828 | 54 | keep | Regex features the `regex` crate lacks (3); String offsets and slicing (2) |
| 4 | `src/tools/text/mail-merge/` | keep | 485 | 54 | keep | String offsets and slicing (10); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/media/mic-camera-test/` | keep | 1106 | 53 | keep | Async and promises (60); Callback-shaped APIs (2) |
| 4 | `src/tools/design/css-keyframes-generator/` | keep | 694 | 52 | keep | String offsets and slicing (11); Regex features the `regex` crate lacks (3) |
| 4 | `src/tools/files/hex-viewer/` | keep | 643 | 52 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/media/voice-changer/` | keep | 807 | 52 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 4 | `src/tools/security/totp-generator/` | keep | 521 | 52 | keep | String offsets and slicing (11); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/text/text-diff/` | keep | 523 | 52 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (3) |
| 4 | `src/tools/media/trim-video/` | keep | 974 | 51 | keep | Intl and locale-aware strings (2); String offsets and slicing (1) |
| 4 | `src/tools/files/folder-size-analyzer/` | keep | 685 | 50 | keep | String offsets and slicing (4); Intl and locale-aware strings (1) |
| 4 | `src/tools/business/cash-flow-forecast/` | keep | 1223 | 49 | keep | Regex features the `regex` crate lacks (1); Intl and locale-aware strings (1) |
| 4 | `src/tools/image/gif-speed-changer/` | keep | 888 | 49 | keep | String offsets and slicing (4); Async and promises (26) |
| 4 | `src/tools/media/drum-machine/` | keep | 1116 | 48 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/media/text-to-speech/` | keep | 569 | 48 | keep | String offsets and slicing (11); Regex features the `regex` crate lacks (4) |
| 4 | `src/tools/calc/basic-calculator/` | keep | 738 | 47 | keep | String offsets and slicing (9); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/design/font-preview/` | keep | 856 | 47 | keep | String offsets and slicing (3); Async and promises (19) |
| 4 | `src/engines/pdf-text/` | caution | 675 | 46 | napi-rs | Regex features the `regex` crate lacks (3); String offsets and slicing (2) |
| 4 | `src/tools/media/audio-mixer/` | keep | 1280 | 46 | keep | Regex features the `regex` crate lacks (1); Async and promises (41) |
| 4 | `src/tools/files/duplicate-file-finder/` | keep | 689 | 45 | keep | Intl and locale-aware strings (3); String offsets and slicing (2) |
| 4 | `src/tools/code/cron-expression-helper/` | keep | 510 | 44 | keep | Regex features the `regex` crate lacks (5); Intl and locale-aware strings (3) |
| 4 | `src/tools/business/timesheet-to-invoice/` | keep | 760 | 43 | keep | String offsets and slicing (7); Regex features the `regex` crate lacks (5) |
| 4 | `src/tools/code/browser-info/` | keep | 719 | 43 | keep | Intl and locale-aware strings (3); String offsets and slicing (1) |
| 4 | `src/tools/text/ascii-art-banner/` | keep | 621 | 43 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (3) |
| 4 | `src/tools/data/geojson-viewer/` | keep | 1301 | 42 | keep | String offsets and slicing (3); Async and promises (17) |
| 4 | `src/tools/text/markdown-editor/` | keep | 659 | 42 | keep | String offsets and slicing (25); Regex features the `regex` crate lacks (4) |
| 4 | `src/tools/pdf/pdf-bookmarks-editor/` | keep | 939 | 41 | keep | String offsets and slicing (13); Async and promises (31) |
| 4 | `src/tools/calc/scientific-calculator/` | keep | 819 | 40 | keep | String offsets and slicing (5); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/security/pem-der-converter/` | keep | 911 | 40 | keep | String offsets and slicing (11); Regex features the `regex` crate lacks (4) |
| 4 | `src/tools/media/add-text-to-video/` | keep | 1151 | 38 | keep | String offsets and slicing (3); Intl and locale-aware strings (2) |
| 4 | `src/tools/media/noise-generator/` | keep | 754 | 38 | keep | Regex features the `regex` crate lacks (4); String offsets and slicing (2) |
| 4 | `src/tools/security/crypto-recipe-workbench/` | keep | 1331 | 37 | keep | Regex features the `regex` crate lacks (2); Async and promises (86) |
| 4 | `src/tools/image/signature-generator/` | keep | 922 | 36 | keep | String offsets and slicing (8); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/media/voice-recorder/` | keep | 960 | 33 | keep | Regex features the `regex` crate lacks (10); String offsets and slicing (3) |
| 4 | `src/tools/image/add-text-to-gif/` | keep | 1385 | 31 | keep | String offsets and slicing (5); Async and promises (47) |
| 4 | `src/tools/files/eml-viewer/` | keep | 1266 | 29 | keep | Intl and locale-aware strings (3); String offsets and slicing (2) |
| 4 | `src/engines/video-render/` | caution | 1509 | 22 | napi-rs | String offsets and slicing (2); Intl and locale-aware strings (1) |
| 4 | `src/tools/pdf/compress-pdf/` | keep | 1120 | 22 | keep | Intl and locale-aware strings (4); String offsets and slicing (2) |
| 4 | `src/tools/files/odt-viewer/` | keep | 1160 | 20 | keep | String offsets and slicing (8); Regex features the `regex` crate lacks (6) |
| 4 | `src/tools/text/word-cloud-generator/` | keep | 1237 | 20 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/files/text-encoding-converter/` | keep | 1673 | 17 | keep | String offsets and slicing (24); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/files/checksum-file-tool/` | keep | 1118 | 16 | keep | String offsets and slicing (25); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/media/video-merger/` | keep | 1445 | 16 | keep | Intl and locale-aware strings (3); String offsets and slicing (2) |
| 4 | `src/tools/social/emoji-picker/` | keep | 1136 | 16 | keep | String offsets and slicing (17); Intl and locale-aware strings (2) |
| 4 | `src/engines/image-canvas/` | caution | 899 | 15 | napi-rs | Intl and locale-aware strings (11); String offsets and slicing (2) |
| 4 | `src/tools/code/regex-explainer/` | keep | 1540 | 15 | keep | String offsets and slicing (22); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/media/audio-inspector/` | keep | 1561 | 15 | keep | String offsets and slicing (8); Regex features the `regex` crate lacks (2) |
| 4 | `src/tools/files/batch-file-rename/` | keep | 927 | 12 | keep | String offsets and slicing (9); Date parsing (7) |
| 4 | `src/tools/media/ringtone-maker/` | keep | 2050 | 12 | keep | String offsets and slicing (5); Async and promises (188) |
| 4 | `src/tools/data/gpx-kml-geojson-converter/` | keep | 1884 | 11 | keep | Regex features the `regex` crate lacks (5); String offsets and slicing (3) |
| 4 | `src/tools/files/zip-browser/` | keep | 1277 | 11 | keep | String offsets and slicing (13); Date parsing (2) |
| 4 | `src/tools/code/ai-token-counter/` | keep | 1827 | 7 | keep | String offsets and slicing (55); Intl and locale-aware strings (2) |
| 4 | `src/tools/image/gif-resizer-optimizer/` | keep | 1594 | 6 | keep | String offsets and slicing (5); Intl and locale-aware strings (2) |
| 4 | `src/tools/design/svg-path-editor/` | keep | 2368 | 4 | keep | String offsets and slicing (9); Regex features the `regex` crate lacks (4) |
| 4 | `src/engines/pdf-pages/` | caution | 1003 | 3 | napi-rs | String offsets and slicing (14); Regex features the `regex` crate lacks (2) |
| 4 | `src/site/` | keep | 8418 | 0 | keep | String offsets and slicing (25); Intl and locale-aware strings (3) |
| 4 | `src/tools/data/parquet-viewer/` | keep | 2092 | 0 | keep | String offsets and slicing (14); Regex features the `regex` crate lacks (1) |
| 4 | `src/tools/files/docx-viewer/` | keep | 1608 | 0 | keep | Regex features the `regex` crate lacks (15); String offsets and slicing (12) |
| 4 | `src/tools/files/ics-calendar-tool/` | keep | 1967 | 0 | keep | String offsets and slicing (20); Regex features the `regex` crate lacks (7) |
| 4 | `src/tools/pdf/compress-pdf-to-size/` | keep | 1452 | 0 | keep | Intl and locale-aware strings (14); String offsets and slicing (3) |
| 5 | `src/app/apple-touch-icon.png/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/business/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/business/[slug]/` | keep | 12 | 100 | keep | - |
| 5 | `src/app/calc/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/calc/[slug]/` | keep | 12 | 100 | keep | - |
| 5 | `src/app/code/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/code/[slug]/` | keep | 12 | 100 | keep | - |
| 5 | `src/app/contact/` | keep | 57 | 100 | keep | - |
| 5 | `src/app/data/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/data/[slug]/` | keep | 12 | 100 | keep | - |
| 5 | `src/app/design/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/design/[slug]/` | keep | 12 | 100 | keep | - |
| 5 | `src/app/favorites/` | keep | 19 | 100 | keep | - |
| 5 | `src/app/file-index.json/` | ready | 10 | 100 | napi-rs | - |
| 5 | `src/app/file-routes.json/` | ready | 6 | 100 | napi-rs | - |
| 5 | `src/app/files/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/files/[slug]/` | keep | 12 | 100 | keep | - |
| 5 | `src/app/icon-192.png/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/icon-512.png/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/icon-maskable.png/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/image/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/image/[slug]/` | keep | 12 | 100 | keep | - |
| 5 | `src/app/llms.txt/` | caution | 69 | 100 | napi-rs | String offsets and slicing (1); State outside the arguments (globals, environment) (1) |
| 5 | `src/app/media/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/media/[slug]/` | keep | 12 | 100 | keep | - |
| 5 | `src/app/methodology/` | keep | 147 | 100 | keep | - |
| 5 | `src/app/offline/` | keep | 18 | 100 | keep | - |
| 5 | `src/app/og.png/` | keep | 7 | 100 | keep | - |
| 5 | `src/app/pdf/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/pdf/[slug]/` | keep | 12 | 100 | keep | - |
| 5 | `src/app/recent/` | keep | 19 | 100 | keep | - |
| 5 | `src/app/search-index.json/` | ready | 5 | 100 | napi-rs | - |
| 5 | `src/app/security/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/security/[slug]/` | keep | 12 | 100 | keep | - |
| 5 | `src/app/settings/` | keep | 16 | 100 | keep | - |
| 5 | `src/app/social/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/social/[slug]/` | keep | 12 | 100 | keep | - |
| 5 | `src/app/terms/` | keep | 98 | 100 | keep | - |
| 5 | `src/app/text/` | keep | 5 | 100 | keep | - |
| 5 | `src/app/text/[slug]/` | keep | 12 | 100 | keep | - |
| 5 | `src/app/tools.json/` | ready | 5 | 100 | napi-rs | - |
| 5 | `src/app/tools/` | keep | 167 | 100 | keep | - |
| 5 | `src/app/about/` | keep | 161 | 97 | keep | State outside the arguments (globals, environment) (2) |
| 5 | `src/app/privacy/` | keep | 283 | 95 | keep | State outside the arguments (globals, environment) (1) |
| 5 | `src/app/licenses/` | keep | 383 | 94 | keep | - |
| 5 | `src/app/verify/` | keep | 226 | 88 | keep | Regex features the `regex` crate lacks (1); Dynamic typing (1) |
| 5 | `src/engines/pdf-imposition/` | ready | 197 | 86 | napi-rs | Async and promises (4); Insertion-ordered maps and object keys (3) |
| 5 | `src/engines/image-output/` | caution | 114 | 85 | napi-rs | Async and promises (5); Insertion-ordered maps and object keys (1) |
| 5 | `src/tools/image/image-dimensions/` | keep | 323 | 81 | keep | String offsets and slicing (1); Intl and locale-aware strings (1) |
| 5 | `src/engines/pdf-page-geometry/` | ready | 183 | 80 | napi-rs | Intl and locale-aware strings (1); Async and promises (4) |
| 5 | `src/tools/image/image-viewer/` | keep | 699 | 74 | keep | Intl and locale-aware strings (1); Async and promises (10) |
| 5 | `src/engines/image-keying/` | ready | 346 | 73 | napi-rs | String offsets and slicing (2); Async and promises (4) |
| 5 | `src/tools/image/dominant-color-extractor/` | keep | 501 | 72 | keep | String offsets and slicing (1); Intl and locale-aware strings (1) |
| 5 | `src/app/` | keep | 734 | 70 | keep | String offsets and slicing (1); Date parsing (1) |
| 5 | `src/tools/image/image-compare/` | keep | 610 | 70 | keep | String offsets and slicing (3); Async and promises (18) |
| 5 | `src/tools/security/image-steganography/` | keep | 571 | 64 | keep | String offsets and slicing (1); Async and promises (41) |
| 5 | `src/tools/data/csv-join/` | keep | 611 | 63 | keep | String offsets and slicing (2); Async and promises (23) |
| 5 | `src/tools/media/video-frame-extractor/` | keep | 750 | 63 | keep | String offsets and slicing (1); Async and promises (36) |
| 5 | `src/tools/business/expense-report/` | keep | 883 | 62 | keep | Async and promises (30); URL and encoding APIs (2) |
| 5 | `src/tools/data/csv-diff/` | keep | 653 | 61 | keep | String offsets and slicing (2); Async and promises (19) |
| 5 | `src/tools/pdf/protect-pdf/` | keep | 935 | 58 | keep | Async and promises (66); Insertion-ordered maps and object keys (3) |
| 5 | `src/tools/social/short-video-safe-zones/` | keep | 905 | 54 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 5 | `src/engines/pdf-stamp/` | caution | 366 | 49 | napi-rs | String offsets and slicing (3); Intl and locale-aware strings (2) |
| 5 | `src/tools/pdf/search-multiple-pdfs/` | keep | 618 | 49 | keep | String offsets and slicing (13); Regex features the `regex` crate lacks (3) |
| 5 | `src/tools/image/base64-to-image/` | keep | 507 | 47 | keep | String offsets and slicing (9); Regex features the `regex` crate lacks (4) |
| 5 | `src/tools/pdf/pdf-metadata-editor/` | keep | 591 | 47 | keep | Date parsing (7); String offsets and slicing (4) |
| 5 | `src/tools/pdf/pdf-to-long-image/` | keep | 878 | 44 | keep | String offsets and slicing (2); Async and promises (47) |
| 5 | `src/tools/media/images-to-video/` | keep | 1137 | 34 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 5 | `src/tools/design/pixel-art-editor/` | keep | 1431 | 31 | keep | String offsets and slicing (11); Async and promises (14) |
| 5 | `src/engines/pixel-effects/` | caution | 1567 | 27 | napi-rs | String offsets and slicing (1); Async and promises (20) |
| 5 | `src/tools/pdf/pdf-to-pptx/` | keep | 1063 | 26 | keep | String offsets and slicing (3); Date parsing (2) |
| 5 | `src/tools/pdf/pdf-link-extractor/` | keep | 790 | 21 | keep | String offsets and slicing (10); Intl and locale-aware strings (8) |
| 5 | `src/tools/media/audiogram-video-maker/` | keep | 1381 | 14 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (6) |
| 5 | `src/tools/pdf/read-pdf-aloud/` | keep | 1305 | 10 | keep | String offsets and slicing (5); Regex features the `regex` crate lacks (2) |
| 5 | `src/engines/pdf-text-overlay/` | caution | 755 | 6 | napi-rs | Intl and locale-aware strings (7); String offsets and slicing (6) |
| 5 | `src/tools/pdf/pdf-to-epub/` | keep | 1370 | 5 | keep | String offsets and slicing (22); Regex features the `regex` crate lacks (5) |
| 5 | `src/tools/image/exif-editor/` | keep | 1312 | 3 | keep | String offsets and slicing (10); Regex features the `regex` crate lacks (4) |
| 5 | `src/engines/pdf-compose/` | caution | 2668 | 0 | napi-rs | String offsets and slicing (12); Regex features the `regex` crate lacks (7) |
| 5 | `src/shells/` | keep | 2686 | 0 | keep | String offsets and slicing (1); Callback-shaped APIs (46) |
| 5 | `src/tools/business/receipt-scanner/` | keep | 1691 | 0 | keep | Regex features the `regex` crate lacks (44); String offsets and slicing (28) |
| 5 | `src/tools/image/image-to-svg-tracer/` | keep | 3188 | 0 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (5) |
| 5 | `src/tools/media/audio-tag-editor/` | keep | 2066 | 0 | keep | String offsets and slicing (21); Regex features the `regex` crate lacks (5) |
| 5 | `src/tools/pdf/pdf-table-extractor/` | keep | 2340 | 0 | keep | String offsets and slicing (16); Regex features the `regex` crate lacks (9) |
| 5 | `src/ui/pdf-pages/` | keep | 2705 | 0 | keep | String offsets and slicing (5); Callback-shaped APIs (53) |
| 6 | `src/tools/business/break-even-calculator/` | keep | 222 | 100 | keep | Exceptions (7); Number semantics (2) |
| 6 | `src/tools/business/cagr-calculator/` | keep | 185 | 100 | keep | Exceptions (5); Number semantics (3) |
| 6 | `src/tools/business/compound-interest-calculator/` | keep | 270 | 100 | keep | Exceptions (5) |
| 6 | `src/tools/business/conversion-rate-calculator/` | keep | 214 | 100 | keep | Exceptions (5); Number semantics (1) |
| 6 | `src/tools/business/cpc-calculator/` | keep | 186 | 100 | keep | Exceptions (4) |
| 6 | `src/tools/business/cpm-calculator/` | keep | 196 | 100 | keep | Exceptions (4) |
| 6 | `src/tools/business/ctr-calculator/` | keep | 224 | 100 | keep | Exceptions (3); Number semantics (1) |
| 6 | `src/tools/business/depreciation-calculator/` | keep | 314 | 100 | keep | Exceptions (6); Number semantics (1) |
| 6 | `src/tools/business/freelance-rate-calculator/` | keep | 211 | 100 | keep | Exceptions (9) |
| 6 | `src/tools/business/inflation-calculator/` | keep | 187 | 100 | keep | Exceptions (8) |
| 6 | `src/tools/business/net-worth-calculator/` | keep | 305 | 100 | keep | Exceptions (2) |
| 6 | `src/tools/business/profit-margin-calculator/` | keep | 230 | 100 | keep | Exceptions (10) |
| 6 | `src/tools/business/revenue-calculator/` | keep | 178 | 100 | keep | Exceptions (6) |
| 6 | `src/tools/business/roas-calculator/` | keep | 191 | 100 | keep | Exceptions (3); Number semantics (1) |
| 6 | `src/tools/business/roi-calculator/` | keep | 174 | 100 | keep | Exceptions (6) |
| 6 | `src/tools/business/rule-of-72/` | keep | 203 | 100 | keep | Exceptions (3); Number semantics (1) |
| 6 | `src/tools/business/salary-converter/` | keep | 172 | 100 | keep | Exceptions (5) |
| 6 | `src/tools/business/savings-goal-calculator/` | keep | 258 | 100 | keep | Exceptions (9); Number semantics (1) |
| 6 | `src/tools/business/simple-interest-calculator/` | keep | 221 | 100 | keep | Exceptions (6); Number semantics (2) |
| 6 | `src/tools/business/tip-calculator/` | keep | 200 | 100 | keep | Exceptions (4); Number semantics (3) |
| 6 | `src/tools/business/vat-sales-tax-calculator/` | keep | 166 | 100 | keep | Exceptions (3); Number semantics (3) |
| 6 | `src/tools/calc/add-subtract-days/` | keep | 253 | 100 | keep | Callback-shaped APIs (1); Exceptions (1) |
| 6 | `src/tools/calc/aspect-ratio-calculator/` | keep | 219 | 100 | keep | Exceptions (2); Number semantics (2) |
| 6 | `src/tools/calc/bmi-calculator/` | keep | 256 | 100 | keep | Exceptions (7); Number semantics (1) |
| 6 | `src/tools/calc/day-of-week-finder/` | keep | 234 | 100 | keep | Clock and random numbers (1) |
| 6 | `src/tools/calc/due-date-calculator/` | keep | 301 | 100 | keep | Exceptions (2); Clock and random numbers (2) |
| 6 | `src/tools/calc/duration-calculator/` | keep | 220 | 100 | keep | Exceptions (6) |
| 6 | `src/tools/calc/electricity-cost-calculator/` | keep | 177 | 100 | keep | Exceptions (7) |
| 6 | `src/tools/calc/final-grade-calculator/` | keep | 199 | 100 | keep | Exceptions (3) |
| 6 | `src/tools/calc/fraction-calculator/` | keep | 267 | 100 | keep | Callback-shaped APIs (1); Exceptions (3) |
| 6 | `src/tools/calc/fuel-cost-calculator/` | keep | 256 | 100 | keep | Exceptions (4) |
| 6 | `src/tools/calc/modulo-calculator/` | keep | 189 | 100 | keep | Callback-shaped APIs (1); Exceptions (4) |
| 6 | `src/tools/calc/number-to-words/` | keep | 136 | 100 | keep | String offsets and slicing (2) |
| 6 | `src/tools/calc/prime-checker/` | keep | 222 | 100 | keep | - |
| 6 | `src/tools/calc/proportion-calculator/` | keep | 221 | 100 | keep | Insertion-ordered maps and object keys (1); Exceptions (5) |
| 6 | `src/tools/calc/quadratic-equation-solver/` | keep | 327 | 100 | keep | Exceptions (3) |
| 6 | `src/tools/calc/resolution-calculator/` | keep | 217 | 100 | keep | Exceptions (4); Number semantics (2) |
| 6 | `src/tools/calc/running-pace-calculator/` | keep | 280 | 100 | keep | Exceptions (5); Number semantics (2) |
| 6 | `src/tools/calc/scientific-notation/` | keep | 198 | 100 | keep | Exceptions (1) |
| 6 | `src/tools/calc/shoe-size-converter/` | keep | 292 | 100 | keep | Exceptions (2); Number semantics (2) |
| 6 | `src/tools/calc/significant-figures/` | keep | 202 | 100 | keep | Exceptions (1) |
| 6 | `src/tools/code/ip-range-to-cidr/` | keep | 152 | 100 | keep | Exceptions (1) |
| 6 | `src/tools/code/subnet-calculator/` | keep | 195 | 100 | keep | - |
| 6 | `src/tools/code/text-to-hex/` | keep | 200 | 100 | keep | - |
| 6 | `src/tools/code/unicode-code-points/` | keep | 128 | 100 | keep | - |
| 6 | `src/tools/data/csv-delimiter-converter/` | keep | 163 | 100 | keep | Exceptions (2) |
| 6 | `src/tools/data/csv-to-sql/` | keep | 172 | 100 | keep | Async and promises (4) |
| 6 | `src/tools/data/json-minifier/` | keep | 133 | 100 | keep | - |
| 6 | `src/tools/data/json-to-xml/` | keep | 191 | 100 | keep | Exceptions (3) |
| 6 | `src/tools/data/percentile-calculator/` | keep | 246 | 100 | keep | - |
| 6 | `src/tools/data/standard-deviation-calculator/` | keep | 218 | 100 | keep | String offsets and slicing (1) |
| 6 | `src/tools/data/statistics-calculator/` | keep | 239 | 100 | keep | String offsets and slicing (1) |
| 6 | `src/tools/data/xml-formatter/` | keep | 135 | 100 | keep | - |
| 6 | `src/tools/data/xml-to-json/` | keep | 184 | 100 | keep | Exceptions (1); JSON round-trips (1) |
| 6 | `src/tools/design/border-radius-generator/` | keep | 169 | 100 | keep | - |
| 6 | `src/tools/design/box-shadow-generator/` | keep | 189 | 100 | keep | - |
| 6 | `src/tools/design/css-button-generator/` | keep | 279 | 100 | keep | Number semantics (1) |
| 6 | `src/tools/design/css-gradient-generator/` | keep | 178 | 100 | keep | String offsets and slicing (1); Number semantics (2) |
| 6 | `src/tools/design/css-noise-generator/` | keep | 197 | 100 | keep | URL and encoding APIs (1); Number semantics (6) |
| 6 | `src/tools/design/css-pattern-generator/` | keep | 188 | 100 | keep | - |
| 6 | `src/tools/design/css-triangle-generator/` | keep | 361 | 100 | keep | - |
| 6 | `src/tools/design/dashed-border-generator/` | keep | 254 | 100 | keep | Number semantics (2) |
| 6 | `src/tools/design/glassmorphism-generator/` | keep | 199 | 100 | keep | Number semantics (3) |
| 6 | `src/tools/design/golden-ratio-calculator/` | keep | 181 | 100 | keep | Exceptions (1) |
| 6 | `src/tools/design/gradient-text-generator/` | keep | 219 | 100 | keep | String offsets and slicing (1); Number semantics (1) |
| 6 | `src/tools/design/neumorphism-generator/` | keep | 205 | 100 | keep | Number semantics (3) |
| 6 | `src/tools/design/pattern-generator/` | keep | 275 | 100 | keep | Number semantics (4) |
| 6 | `src/tools/design/svg-blob-generator/` | keep | 227 | 100 | keep | Number semantics (5) |
| 6 | `src/tools/design/text-shadow-generator/` | keep | 238 | 100 | keep | Number semantics (5) |
| 6 | `src/tools/design/type-scale-generator/` | keep | 223 | 100 | keep | Dynamic typing (2); Exceptions (1) |
| 6 | `src/tools/media/audio-fade/` | keep | 141 | 100 | keep | Async and promises (4); Exceptions (1) |
| 6 | `src/tools/media/audio-speed-changer/` | keep | 121 | 100 | keep | Async and promises (4); Exceptions (1) |
| 6 | `src/tools/media/normalize-audio/` | keep | 125 | 100 | keep | Async and promises (4); Exceptions (1) |
| 6 | `src/tools/media/reverse-audio/` | keep | 109 | 100 | keep | Async and promises (4) |
| 6 | `src/tools/media/stereo-mono-converter/` | keep | 136 | 100 | keep | Async and promises (4) |
| 6 | `src/tools/security/exif-remover/` | keep | 149 | 100 | keep | Async and promises (4) |
| 6 | `src/tools/social/fancy-to-plain-text/` | keep | 113 | 100 | keep | - |
| 6 | `src/tools/social/profile-picture-maker/` | keep | 237 | 100 | keep | Insertion-ordered maps and object keys (1); Number semantics (1) |
| 6 | `src/tools/text/add-prefix-suffix/` | keep | 128 | 100 | keep | Exceptions (1) |
| 6 | `src/tools/text/join-split-lines/` | keep | 153 | 100 | keep | Exceptions (1) |
| 6 | `src/tools/text/markdown-to-html/` | keep | 141 | 100 | keep | Async and promises (8) |
| 6 | `src/tools/text/text-repeater/` | keep | 142 | 100 | keep | Exceptions (2) |
| 6 | `src/tools/business/eoq-calculator/` | keep | 326 | 99 | keep | Exceptions (8); Number semantics (2) |
| 6 | `src/tools/calc/matrix-calculator/` | keep | 382 | 99 | keep | Exceptions (4) |
| 6 | `src/tools/code/base64/` | keep | 134 | 99 | keep | String offsets and slicing (2); Number semantics (1) |
| 6 | `src/tools/data/csv-json-converter/` | keep | 203 | 99 | keep | Async and promises (6) |
| 6 | `src/tools/data/csv-transpose/` | keep | 146 | 99 | keep | Async and promises (5); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/data/sql-insert-generator/` | keep | 196 | 99 | keep | Async and promises (4); Exceptions (2) |
| 6 | `src/tools/design/css-clamp-generator/` | keep | 288 | 99 | keep | Insertion-ordered maps and object keys (1); Exceptions (1) |
| 6 | `src/tools/design/svg-wave-generator/` | keep | 279 | 99 | keep | Callback-shaped APIs (1); Number semantics (4) |
| 6 | `src/tools/image/batch-image-rotate/` | keep | 185 | 99 | keep | Async and promises (6); Exceptions (1) |
| 6 | `src/engines/page-marks/` | ready | 197 | 98 | napi-rs | Exceptions (1) |
| 6 | `src/tools/business/loan-calculator/` | keep | 304 | 98 | keep | Number semantics (9); Exceptions (7) |
| 6 | `src/tools/calc/age-calculator/` | keep | 245 | 98 | keep | String offsets and slicing (1); Clock and random numbers (2) |
| 6 | `src/tools/calc/date-difference-calculator/` | keep | 277 | 98 | keep | String offsets and slicing (1); Clock and random numbers (1) |
| 6 | `src/tools/design/mesh-gradient-generator/` | keep | 224 | 98 | keep | String offsets and slicing (1); Number semantics (5) |
| 6 | `src/tools/files/line-ending-converter/` | keep | 217 | 98 | keep | Async and promises (4); Exceptions (4) |
| 6 | `src/tools/image/image-flipper/` | keep | 171 | 98 | keep | Async and promises (12) |
| 6 | `src/tools/text/repeated-phrase-finder/` | keep | 170 | 98 | keep | String offsets and slicing (1); Async and promises (2) |
| 6 | `src/tools/business/saas-metrics-calculator/` | keep | 323 | 97 | keep | Callback-shaped APIs (1); Exceptions (7) |
| 6 | `src/tools/calc/calorie-calculator/` | keep | 274 | 97 | keep | Insertion-ordered maps and object keys (1); Exceptions (10) |
| 6 | `src/tools/code/subnet-splitter/` | keep | 262 | 97 | keep | String offsets and slicing (1); Exceptions (6) |
| 6 | `src/tools/data/csv-formatter/` | keep | 202 | 97 | keep | String offsets and slicing (2); Exceptions (2) |
| 6 | `src/tools/design/viewport-unit-calculator/` | keep | 245 | 97 | keep | Async and promises (6); Exceptions (1) |
| 6 | `src/tools/image/image-rotator/` | keep | 202 | 97 | keep | Async and promises (10); Number semantics (1) |
| 6 | `src/tools/media/audio-pitch-shifter/` | keep | 162 | 97 | keep | Async and promises (10); Exceptions (3) |
| 6 | `src/tools/media/audio-tempo-changer/` | keep | 154 | 97 | keep | Async and promises (10); Exceptions (2) |
| 6 | `src/tools/media/audio-to-wav/` | keep | 181 | 97 | keep | Async and promises (16) |
| 6 | `src/tools/business/mortgage-calculator/` | keep | 371 | 96 | keep | Exceptions (10); Number semantics (6) |
| 6 | `src/tools/calc/event-countdown/` | keep | 255 | 96 | keep | String offsets and slicing (1); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/calc/sleep-calculator/` | keep | 237 | 96 | keep | String offsets and slicing (2); Number semantics (2) |
| 6 | `src/tools/calc/unit-price-comparison/` | keep | 323 | 96 | keep | String offsets and slicing (1); Exceptions (4) |
| 6 | `src/tools/data/csv-merge-columns/` | keep | 198 | 96 | keep | Async and promises (5); Insertion-ordered maps and object keys (2) |
| 6 | `src/tools/data/ndjson-converter/` | keep | 260 | 96 | keep | String offsets and slicing (1); Exceptions (8) |
| 6 | `src/tools/data/table-format-converter/` | keep | 328 | 96 | keep | String offsets and slicing (1); Callback-shaped APIs (1) |
| 6 | `src/tools/design/color-temperature-converter/` | keep | 298 | 96 | keep | Exceptions (3); Number semantics (1) |
| 6 | `src/tools/design/neo-brutalism-generator/` | keep | 258 | 96 | keep | String offsets and slicing (2); Number semantics (1) |
| 6 | `src/tools/files/bom-remover/` | keep | 138 | 96 | keep | String offsets and slicing (1); Async and promises (4) |
| 6 | `src/tools/image/image-to-base64/` | keep | 230 | 96 | keep | Async and promises (9); Exceptions (2) |
| 6 | `src/tools/media/audio-joiner/` | keep | 184 | 96 | keep | Async and promises (15); Exceptions (1) |
| 6 | `src/tools/pdf/rotate-pdf/` | keep | 158 | 96 | keep | Async and promises (12); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/calc/factorial-calculator/` | keep | 156 | 95 | keep | Intl and locale-aware strings (4); Exceptions (4) |
| 6 | `src/tools/calc/logarithm-calculator/` | keep | 190 | 95 | keep | Regex features the `regex` crate lacks (2); Number semantics (11) |
| 6 | `src/tools/calc/percentage-calculator/` | keep | 307 | 95 | keep | Intl and locale-aware strings (1); Number semantics (5) |
| 6 | `src/tools/calc/random-name-generator/` | keep | 281 | 95 | keep | String offsets and slicing (3) |
| 6 | `src/tools/calc/random-picker/` | keep | 186 | 95 | keep | Intl and locale-aware strings (2); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/code/curl-converter/` | keep | 199 | 95 | keep | Async and promises (12); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/code/regex-splitter/` | keep | 204 | 95 | keep | Async and promises (6); URL and encoding APIs (1) |
| 6 | `src/tools/design/css-blob-generator/` | keep | 211 | 95 | keep | String offsets and slicing (2); Number semantics (5) |
| 6 | `src/tools/design/css-loader-generator/` | keep | 321 | 95 | keep | String offsets and slicing (1); Number semantics (7) |
| 6 | `src/tools/design/grid-snap-calculator/` | keep | 218 | 95 | keep | Regex features the `regex` crate lacks (2); Exceptions (3) |
| 6 | `src/tools/design/noise-texture-generator/` | keep | 207 | 95 | keep | String offsets and slicing (1); Callback-shaped APIs (1) |
| 6 | `src/tools/image/browser-mockup/` | keep | 280 | 95 | keep | Async and promises (11); Exceptions (1) |
| 6 | `src/tools/image/circle-crop/` | keep | 229 | 95 | keep | Async and promises (12); Exceptions (3) |
| 6 | `src/tools/image/halftone-effect/` | keep | 170 | 95 | keep | Async and promises (20); URL and encoding APIs (1) |
| 6 | `src/tools/image/placeholder-image-generator/` | keep | 226 | 95 | keep | Intl and locale-aware strings (1); Dynamic typing (1) |
| 6 | `src/tools/media/audio-volume/` | keep | 189 | 95 | keep | Async and promises (14); Exceptions (2) |
| 6 | `src/tools/media/remove-silence/` | keep | 230 | 95 | keep | Async and promises (9); Exceptions (4) |
| 6 | `src/tools/pdf/extract-pdf-pages/` | keep | 195 | 95 | keep | Async and promises (12); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/security/random-bytes-generator/` | keep | 173 | 95 | keep | Async and promises (12); Callback-shaped APIs (1) |
| 6 | `src/tools/calc/body-fat-calculator/` | keep | 340 | 94 | keep | String offsets and slicing (1); Exceptions (6) |
| 6 | `src/tools/code/javascript-formatter/` | keep | 201 | 94 | keep | Async and promises (10); URL and encoding APIs (1) |
| 6 | `src/tools/design/px-rem-em-converter/` | keep | 183 | 94 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 6 | `src/tools/pdf/add-pdf-margins/` | keep | 214 | 94 | keep | Async and promises (25); Exceptions (2) |
| 6 | `src/tools/pdf/resize-pdf-pages/` | keep | 244 | 94 | keep | Async and promises (22) |
| 6 | `src/tools/security/backup-codes-generator/` | keep | 181 | 94 | keep | String offsets and slicing (1); Insertion-ordered maps and object keys (3) |
| 6 | `src/tools/security/password-generator/` | keep | 276 | 94 | keep | Insertion-ordered maps and object keys (1); Callback-shaped APIs (1) |
| 6 | `src/tools/text/smart-quotes-to-straight/` | keep | 203 | 94 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 6 | `src/tools/business/commission-calculator/` | keep | 265 | 93 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/calc/cooking-converter/` | keep | 409 | 93 | keep | Insertion-ordered maps and object keys (1); Callback-shaped APIs (1) |
| 6 | `src/tools/calc/exponent-root-calculator/` | keep | 352 | 93 | keep | Intl and locale-aware strings (1); Exceptions (7) |
| 6 | `src/tools/calc/permutation-combination/` | keep | 236 | 93 | keep | Intl and locale-aware strings (4); Exceptions (4) |
| 6 | `src/tools/calc/week-number/` | keep | 262 | 93 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/code/ipv6-calculator/` | keep | 243 | 93 | keep | Regex features the `regex` crate lacks (1); Intl and locale-aware strings (1) |
| 6 | `src/tools/image/meme-generator/` | keep | 259 | 93 | keep | Intl and locale-aware strings (1); Async and promises (8) |
| 6 | `src/tools/media/subtitle-sync-shifter/` | keep | 259 | 93 | keep | Async and promises (8); Callback-shaped APIs (1) |
| 6 | `src/tools/pdf/interleave-pdf-scans/` | keep | 177 | 93 | keep | Async and promises (24); Callback-shaped APIs (1) |
| 6 | `src/tools/pdf/pdf-booklet/` | keep | 221 | 93 | keep | Async and promises (20); Callback-shaped APIs (1) |
| 6 | `src/tools/pdf/pdf-to-text/` | keep | 176 | 93 | keep | Async and promises (14); Exceptions (1) |
| 6 | `src/tools/security/exif-viewer/` | keep | 271 | 93 | keep | String offsets and slicing (1); Async and promises (4) |
| 6 | `src/tools/social/qr-code-generator/` | keep | 271 | 93 | keep | String offsets and slicing (2); Exceptions (6) |
| 6 | `src/tools/text/line-numbers/` | keep | 212 | 93 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/text/rot13/` | keep | 182 | 93 | keep | String offsets and slicing (2); Async and promises (4) |
| 6 | `src/tools/data/csv-duplicate-rows/` | keep | 208 | 92 | keep | String offsets and slicing (1); Intl and locale-aware strings (1) |
| 6 | `src/tools/media/mute-video/` | keep | 222 | 92 | keep | Async and promises (24); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/media/vocal-remover/` | keep | 257 | 92 | keep | Async and promises (11); URL and encoding APIs (1) |
| 6 | `src/tools/pdf/pdf-to-html/` | keep | 227 | 92 | keep | Async and promises (12); Exceptions (1) |
| 6 | `src/tools/pdf/pdf-to-images/` | keep | 211 | 92 | keep | String offsets and slicing (1); Async and promises (7) |
| 6 | `src/tools/business/wifi-qr-code/` | keep | 336 | 91 | keep | Intl and locale-aware strings (1); Callback-shaped APIs (1) |
| 6 | `src/tools/calc/roman-numeral-converter/` | keep | 215 | 91 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 6 | `src/tools/code/http-headers-reference/` | keep | 413 | 91 | keep | Regex features the `regex` crate lacks (1); Intl and locale-aware strings (1) |
| 6 | `src/tools/data/json5-to-json/` | keep | 213 | 91 | keep | Async and promises (6); Insertion-ordered maps and object keys (2) |
| 6 | `src/tools/design/palette-generator/` | keep | 298 | 91 | keep | String offsets and slicing (1); Intl and locale-aware strings (1) |
| 6 | `src/tools/design/scrollbar-styler/` | keep | 260 | 91 | keep | String offsets and slicing (2); Dynamic typing (2) |
| 6 | `src/tools/design/spacing-scale-generator/` | keep | 229 | 91 | keep | String offsets and slicing (1); Dynamic typing (2) |
| 6 | `src/tools/image/image-combiner/` | keep | 293 | 91 | keep | Async and promises (16); State outside the arguments (globals, environment) (1) |
| 6 | `src/tools/image/polaroid-frame-maker/` | keep | 369 | 91 | keep | Async and promises (16); Number semantics (2) |
| 6 | `src/tools/image/rounded-corners/` | keep | 240 | 91 | keep | Async and promises (11); Callback-shaped APIs (4) |
| 6 | `src/tools/media/subtitle-converter/` | keep | 210 | 91 | keep | Regex features the `regex` crate lacks (2); Async and promises (9) |
| 6 | `src/tools/pdf/pdf-date-stamp/` | keep | 264 | 91 | keep | Async and promises (12); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/pdf/pdf-n-up/` | keep | 264 | 91 | keep | Async and promises (20); Callback-shaped APIs (1) |
| 6 | `src/tools/pdf/rasterize-pdf/` | keep | 199 | 91 | keep | Async and promises (21); Number semantics (1) |
| 6 | `src/tools/security/pin-generator/` | keep | 161 | 91 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/business/payback-period-calculator/` | keep | 410 | 90 | keep | Regex features the `regex` crate lacks (2); Exceptions (10) |
| 6 | `src/tools/business/vcard-qr-code/` | keep | 278 | 90 | keep | Regex features the `regex` crate lacks (1); Async and promises (6) |
| 6 | `src/tools/calc/dpi-print-size-calculator/` | keep | 464 | 90 | keep | Async and promises (8); Exceptions (7) |
| 6 | `src/tools/calc/gpa-calculator/` | keep | 364 | 90 | keep | Regex features the `regex` crate lacks (2); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/calc/rounding-calculator/` | keep | 387 | 90 | keep | String offsets and slicing (3); Exceptions (5) |
| 6 | `src/tools/code/base32-codec/` | keep | 213 | 90 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/code/git-branch-name-generator/` | keep | 261 | 90 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/data/csv-random-sample/` | keep | 271 | 90 | keep | String offsets and slicing (1); Async and promises (5) |
| 6 | `src/tools/data/json-sort-keys/` | keep | 192 | 90 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/design/background-generator/` | keep | 488 | 90 | keep | String offsets and slicing (1); Number semantics (10) |
| 6 | `src/tools/image/image-border-frame/` | keep | 278 | 90 | keep | Async and promises (7); Callback-shaped APIs (5) |
| 6 | `src/tools/pdf/split-pdf-spreads/` | keep | 221 | 90 | keep | Async and promises (22); Exceptions (3) |
| 6 | `src/tools/security/encrypt-text/` | keep | 216 | 90 | keep | Async and promises (18); URL and encoding APIs (2) |
| 6 | `src/tools/social/blank-character-copier/` | keep | 351 | 90 | keep | String offsets and slicing (2); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/social/hashtag-formatter/` | keep | 191 | 90 | keep | String offsets and slicing (3); Intl and locale-aware strings (1) |
| 6 | `src/tools/text/remove-diacritics/` | keep | 189 | 90 | keep | String offsets and slicing (3); Intl and locale-aware strings (2) |
| 6 | `src/tools/calc/random-team-generator/` | keep | 248 | 89 | keep | Intl and locale-aware strings (2); String offsets and slicing (1) |
| 6 | `src/tools/data/xml-validator/` | keep | 244 | 89 | keep | String offsets and slicing (3); Async and promises (8) |
| 6 | `src/tools/image/add-text-to-image/` | keep | 349 | 89 | keep | String offsets and slicing (1); Async and promises (9) |
| 6 | `src/tools/image/chroma-key-remover/` | keep | 244 | 89 | keep | Async and promises (18); State outside the arguments (globals, environment) (2) |
| 6 | `src/tools/image/remove-solid-background/` | keep | 247 | 89 | keep | Async and promises (18); State outside the arguments (globals, environment) (2) |
| 6 | `src/tools/media/audio-trimmer/` | keep | 191 | 89 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/pdf/delete-pdf-pages/` | keep | 257 | 89 | keep | Async and promises (94); Exceptions (3) |
| 6 | `src/tools/security/random-string-generator/` | keep | 190 | 89 | keep | Intl and locale-aware strings (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/calc/number-base-converter/` | keep | 206 | 88 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/calc/speed-distance-time/` | keep | 393 | 88 | keep | Regex features the `regex` crate lacks (1); Async and promises (3) |
| 6 | `src/tools/calc/time-calculator/` | keep | 252 | 88 | keep | String offsets and slicing (3); Date parsing (2) |
| 6 | `src/tools/calc/time-zone-converter/` | keep | 317 | 88 | keep | String offsets and slicing (1); Date parsing (1) |
| 6 | `src/tools/calc/triangle-calculator/` | keep | 540 | 88 | keep | String offsets and slicing (1); Exceptions (12) |
| 6 | `src/tools/code/css-formatter/` | keep | 228 | 88 | keep | Async and promises (16); URL and encoding APIs (1) |
| 6 | `src/tools/code/ip-address-converter/` | keep | 201 | 88 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/data/json-string-escape/` | keep | 187 | 88 | keep | String offsets and slicing (10); JSON round-trips (2) |
| 6 | `src/tools/design/color-mixer/` | keep | 382 | 88 | keep | String offsets and slicing (2); Exceptions (2) |
| 6 | `src/tools/image/batch-crop-to-ratio/` | keep | 301 | 88 | keep | Async and promises (18); State outside the arguments (globals, environment) (1) |
| 6 | `src/tools/pdf/duplicate-pdf-pages/` | keep | 163 | 88 | keep | Intl and locale-aware strings (2); Async and promises (12) |
| 6 | `src/tools/pdf/invert-pdf-colors/` | keep | 220 | 88 | keep | Async and promises (21); Callback-shaped APIs (1) |
| 6 | `src/tools/pdf/pdf-header-footer/` | keep | 284 | 88 | keep | Async and promises (12); Insertion-ordered maps and object keys (2) |
| 6 | `src/tools/calc/dice-roller/` | keep | 286 | 87 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/calc/ohms-law/` | keep | 343 | 87 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/code/utm-link-builder/` | keep | 242 | 87 | keep | Regex features the `regex` crate lacks (3); String offsets and slicing (1) |
| 6 | `src/tools/data/csv-missing-values/` | keep | 316 | 87 | keep | String offsets and slicing (1); Async and promises (12) |
| 6 | `src/tools/image/image-to-ascii/` | keep | 347 | 87 | keep | Async and promises (13); State outside the arguments (globals, environment) (2) |
| 6 | `src/tools/pdf/remove-pdf-metadata/` | keep | 223 | 87 | keep | Async and promises (14); Generators (2) |
| 6 | `src/tools/social/meta-tag-generator/` | keep | 331 | 87 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 6 | `src/tools/calc/ratio-calculator/` | keep | 305 | 86 | keep | Regex features the `regex` crate lacks (3); String offsets and slicing (2) |
| 6 | `src/tools/code/javascript-minifier/` | keep | 290 | 86 | keep | Async and promises (12); URL and encoding APIs (1) |
| 6 | `src/tools/code/query-string-builder/` | keep | 200 | 86 | keep | String offsets and slicing (6); Insertion-ordered maps and object keys (2) |
| 6 | `src/tools/code/regex-escape/` | keep | 167 | 86 | keep | String offsets and slicing (3); Insertion-ordered maps and object keys (4) |
| 6 | `src/tools/code/url-encoder/` | keep | 267 | 86 | keep | String offsets and slicing (9); URL and encoding APIs (1) |
| 6 | `src/tools/data/html-table-to-csv/` | keep | 254 | 86 | keep | String offsets and slicing (3); Async and promises (4) |
| 6 | `src/tools/design/svg-to-png/` | keep | 416 | 86 | keep | Async and promises (32); Exceptions (7) |
| 6 | `src/tools/image/compress-image-to-size/` | keep | 345 | 86 | keep | Async and promises (25); Callback-shaped APIs (1) |
| 6 | `src/tools/image/image-to-ico/` | keep | 353 | 86 | keep | Async and promises (18); Callback-shaped APIs (2) |
| 6 | `src/tools/media/audio-equalizer/` | keep | 376 | 86 | keep | Async and promises (20); URL and encoding APIs (1) |
| 6 | `src/tools/pdf/pdf-to-webp/` | keep | 272 | 86 | keep | String offsets and slicing (1); Async and promises (28) |
| 6 | `src/tools/business/discount-calculator/` | keep | 226 | 85 | keep | Regex features the `regex` crate lacks (3); String offsets and slicing (2) |
| 6 | `src/tools/code/unicode-escape-converter/` | keep | 265 | 85 | keep | String offsets and slicing (7); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/data/json-to-sql/` | keep | 320 | 85 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/design/color-converter/` | keep | 348 | 85 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/image/image-denoise/` | keep | 394 | 85 | keep | Async and promises (19); URL and encoding APIs (1) |
| 6 | `src/tools/text/unicode-normalizer/` | keep | 232 | 85 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/business/meeting-cost-calculator/` | keep | 373 | 84 | keep | Async and promises (10); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/code/query-string-parser/` | keep | 237 | 84 | keep | String offsets and slicing (10); Insertion-ordered maps and object keys (3) |
| 6 | `src/tools/code/uuid-generator/` | keep | 157 | 84 | keep | String offsets and slicing (9); Callback-shaped APIs (3) |
| 6 | `src/tools/data/normal-distribution-calculator/` | keep | 613 | 84 | keep | Async and promises (8); Exceptions (8) |
| 6 | `src/tools/data/sql-in-clause-generator/` | keep | 225 | 84 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/data/yaml-json-converter/` | keep | 350 | 84 | keep | Async and promises (10); Insertion-ordered maps and object keys (4) |
| 6 | `src/tools/design/svg-optimizer/` | keep | 357 | 84 | keep | Async and promises (12); URL and encoding APIs (1) |
| 6 | `src/tools/pdf/reorder-pdf-pages/` | keep | 277 | 84 | keep | String offsets and slicing (1); Async and promises (102) |
| 6 | `src/tools/pdf/watermark-pdf/` | keep | 296 | 84 | keep | Async and promises (23); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/text/slug-generator/` | keep | 182 | 84 | keep | String offsets and slicing (3); Intl and locale-aware strings (2) |
| 6 | `src/tools/calc/gcd-lcm-calculator/` | keep | 240 | 83 | keep | Intl and locale-aware strings (3); String offsets and slicing (2) |
| 6 | `src/tools/calc/relative-time-calculator/` | keep | 303 | 83 | keep | Date parsing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/calc/shape-area-volume/` | keep | 727 | 83 | keep | Intl and locale-aware strings (1); Exceptions (9) |
| 6 | `src/tools/data/toml-json-converter/` | keep | 294 | 83 | keep | Regex features the `regex` crate lacks (2); Async and promises (6) |
| 6 | `src/tools/image/batch-image-compressor/` | keep | 372 | 83 | keep | Async and promises (39); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/media/resize-video/` | keep | 298 | 83 | keep | Regex features the `regex` crate lacks (1); Intl and locale-aware strings (1) |
| 6 | `src/tools/pdf/grayscale-pdf/` | keep | 267 | 83 | keep | Async and promises (26); Callback-shaped APIs (2) |
| 6 | `src/tools/pdf/pdf-bates-numbering/` | keep | 278 | 83 | keep | String offsets and slicing (1); Async and promises (22) |
| 6 | `src/tools/security/passphrase-generator/` | keep | 337 | 83 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/social/social-image-resizer/` | keep | 274 | 83 | keep | Async and promises (33); Insertion-ordered maps and object keys (2) |
| 6 | `src/tools/text/markdown-table-generator/` | keep | 283 | 83 | keep | String offsets and slicing (1); Intl and locale-aware strings (1) |
| 6 | `src/tools/calc/unit-converter/` | keep | 406 | 82 | keep | Regex features the `regex` crate lacks (1); Intl and locale-aware strings (1) |
| 6 | `src/tools/code/common-ports-reference/` | keep | 580 | 82 | keep | Regex features the `regex` crate lacks (4); String offsets and slicing (1) |
| 6 | `src/tools/code/http-status-codes/` | keep | 516 | 82 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 6 | `src/tools/code/jwt-decoder/` | keep | 351 | 82 | keep | Regex features the `regex` crate lacks (2); Date parsing (1) |
| 6 | `src/tools/code/url-parser/` | keep | 244 | 82 | keep | String offsets and slicing (5); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/media/video-thumbnail-grid/` | keep | 344 | 82 | keep | Async and promises (27); Dynamic typing (1) |
| 6 | `src/tools/pdf/add-pdf-page-numbers/` | keep | 330 | 82 | keep | Async and promises (24); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/calc/probability-calculator/` | keep | 427 | 81 | keep | Intl and locale-aware strings (4); String offsets and slicing (1) |
| 6 | `src/tools/calc/random-number-generator/` | keep | 230 | 81 | keep | Intl and locale-aware strings (4); String offsets and slicing (3) |
| 6 | `src/tools/code/nanoid-generator/` | keep | 285 | 81 | keep | Intl and locale-aware strings (1); Async and promises (5) |
| 6 | `src/tools/code/readme-generator/` | keep | 474 | 81 | keep | Regex features the `regex` crate lacks (4); Async and promises (6) |
| 6 | `src/tools/code/tracking-link-cleaner/` | keep | 262 | 81 | keep | String offsets and slicing (10); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/design/random-color-generator/` | keep | 229 | 81 | keep | String offsets and slicing (5); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/image/replace-color/` | keep | 437 | 81 | keep | Async and promises (25); URL and encoding APIs (1) |
| 6 | `src/tools/image/signature-extractor/` | keep | 429 | 81 | keep | String offsets and slicing (1); Async and promises (13) |
| 6 | `src/tools/security/encrypt-file/` | keep | 277 | 81 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/social/quote-card-maker/` | keep | 516 | 81 | keep | Regex features the `regex` crate lacks (1); Async and promises (5) |
| 6 | `src/tools/text/reverse-text/` | keep | 176 | 81 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/code/user-agent-parser/` | keep | 213 | 80 | keep | Regex features the `regex` crate lacks (4); String offsets and slicing (1) |
| 6 | `src/tools/data/average-calculator/` | keep | 313 | 80 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/data/csv-analyzer/` | keep | 471 | 80 | keep | String offsets and slicing (3); Async and promises (11) |
| 6 | `src/tools/data/csv-to-xlsx/` | keep | 257 | 80 | keep | Regex features the `regex` crate lacks (1); Async and promises (14) |
| 6 | `src/tools/image/image-color-blindness-preview/` | keep | 297 | 80 | keep | String offsets and slicing (2); Async and promises (7) |
| 6 | `src/tools/pdf/insert-blank-pdf-pages/` | keep | 249 | 80 | keep | Intl and locale-aware strings (2); Async and promises (20) |
| 6 | `src/tools/pdf/pdf-word-counter/` | keep | 264 | 80 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/security/bcrypt-generator/` | keep | 252 | 80 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/social/caption-formatter/` | keep | 275 | 80 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/social/hashtag-suggester/` | keep | 233 | 80 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/social/thread-splitter/` | keep | 319 | 80 | keep | Regex features the `regex` crate lacks (4); String offsets and slicing (1) |
| 6 | `src/tools/code/conventional-commit-builder/` | keep | 332 | 79 | keep | Regex features the `regex` crate lacks (7); String offsets and slicing (3) |
| 6 | `src/tools/code/random-ip-mac-generator/` | keep | 364 | 79 | keep | String offsets and slicing (5); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/data/weighted-average-calculator/` | keep | 309 | 79 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/image/add-background-to-image/` | keep | 607 | 79 | keep | Async and promises (70); Number semantics (7) |
| 6 | `src/tools/image/image-watermark/` | keep | 542 | 79 | keep | Async and promises (24); Callback-shaped APIs (2) |
| 6 | `src/tools/security/luhn-card-validator/` | keep | 416 | 79 | keep | String offsets and slicing (5); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/social/headline-analyzer/` | keep | 386 | 79 | keep | Regex features the `regex` crate lacks (3); String offsets and slicing (1) |
| 6 | `src/tools/social/social-character-counter/` | keep | 374 | 79 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/text/text-cleaner/` | keep | 297 | 79 | keep | Intl and locale-aware strings (2); Regexes built at runtime (1) |
| 6 | `src/tools/calc/working-days-calculator/` | keep | 514 | 78 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/code/regex-match-extractor/` | keep | 283 | 78 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/data/frequency-counter/` | keep | 304 | 78 | keep | String offsets and slicing (3); Intl and locale-aware strings (1) |
| 6 | `src/tools/design/clip-path-maker/` | keep | 534 | 78 | keep | Regex features the `regex` crate lacks (4); String offsets and slicing (1) |
| 6 | `src/tools/social/social-image-size-guide/` | keep | 741 | 78 | keep | Async and promises (10); Number semantics (4) |
| 6 | `src/tools/text/html-to-markdown/` | keep | 229 | 78 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/business/barcode-generator/` | keep | 457 | 77 | keep | String offsets and slicing (6); Insertion-ordered maps and object keys (1) |
| 6 | `src/tools/business/npv-irr-calculator/` | keep | 417 | 77 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/calc/time-card-calculator/` | keep | 371 | 77 | keep | Regex features the `regex` crate lacks (4); String offsets and slicing (3) |
| 6 | `src/tools/code/curl-generator/` | keep | 325 | 77 | keep | String offsets and slicing (6); Async and promises (11) |
| 6 | `src/tools/code/html-table-generator/` | keep | 398 | 77 | keep | String offsets and slicing (5); Async and promises (6) |
| 6 | `src/tools/data/csv-splitter/` | keep | 372 | 77 | keep | String offsets and slicing (4); Async and promises (13) |
| 6 | `src/tools/files/mime-type-lookup/` | keep | 435 | 77 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/image/image-overlay/` | keep | 624 | 77 | keep | Async and promises (72); Callback-shaped APIs (1) |
| 6 | `src/tools/pdf/crop-pdf/` | keep | 399 | 77 | keep | String offsets and slicing (1); Async and promises (30) |
| 6 | `src/tools/pdf/pdf-page-dimensions/` | keep | 342 | 77 | keep | String offsets and slicing (1); Async and promises (18) |
| 6 | `src/tools/pdf/split-pdf-by-size/` | keep | 303 | 77 | keep | Async and promises (33); Callback-shaped APIs (3) |
| 6 | `src/tools/code/html-entity-encoder/` | keep | 383 | 76 | keep | String offsets and slicing (3); Async and promises (9) |
| 6 | `src/tools/image/image-effects/` | keep | 700 | 76 | keep | Async and promises (52); URL and encoding APIs (1) |
| 6 | `src/tools/media/extract-audio-from-video/` | keep | 391 | 76 | keep | String offsets and slicing (1); Async and promises (39) |
| 6 | `src/tools/media/rotate-flip-video/` | keep | 382 | 76 | keep | Regex features the `regex` crate lacks (1); Async and promises (42) |
| 6 | `src/tools/text/markdown-formatter/` | keep | 227 | 76 | keep | String offsets and slicing (6); Async and promises (11) |
| 6 | `src/tools/code/chmod-calculator/` | keep | 378 | 75 | keep | String offsets and slicing (7); Async and promises (10) |
| 6 | `src/tools/code/fetch-code-generator/` | keep | 556 | 75 | keep | Async and promises (23); Insertion-ordered maps and object keys (6) |
| 6 | `src/tools/design/color-blindness-simulator/` | keep | 520 | 75 | keep | Regex features the `regex` crate lacks (1); Async and promises (10) |
| 6 | `src/tools/files/zip-maker/` | keep | 314 | 75 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/text/letter-frequency/` | keep | 297 | 75 | keep | String offsets and slicing (3); Intl and locale-aware strings (3) |
| 6 | `src/tools/text/markdown-toc-generator/` | keep | 273 | 75 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/text/strip-html-tags/` | keep | 320 | 75 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/text/text-analyzer/` | keep | 698 | 75 | keep | String offsets and slicing (3); Async and promises (12) |
| 6 | `src/tools/text/whitespace-visualizer/` | keep | 568 | 75 | keep | String offsets and slicing (2); Async and promises (9) |
| 6 | `src/engines/image-tone/` | ready | 478 | 74 | napi-rs | String offsets and slicing (1); Async and promises (8) |
| 6 | `src/tools/business/privacy-policy-generator/` | keep | 531 | 74 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 6 | `src/tools/data/json-validator/` | keep | 557 | 74 | keep | String offsets and slicing (7); Async and promises (9) |
| 6 | `src/tools/image/gif-maker/` | keep | 327 | 74 | keep | Regex features the `regex` crate lacks (2); Async and promises (22) |
| 6 | `src/tools/image/image-color-picker/` | keep | 573 | 74 | keep | String offsets and slicing (1); Async and promises (20) |
| 6 | `src/tools/image/passport-photo-maker/` | keep | 620 | 74 | keep | String offsets and slicing (1); Async and promises (18) |
| 6 | `src/tools/pdf/add-image-to-pdf/` | keep | 379 | 74 | keep | String offsets and slicing (2); Async and promises (42) |
| 6 | `src/tools/text/duplicate-word-finder/` | keep | 248 | 74 | keep | String offsets and slicing (12); Regex features the `regex` crate lacks (5) |
| 6 | `src/tools/text/word-wrap/` | keep | 281 | 74 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/code/regex-pattern-library/` | keep | 429 | 73 | keep | String offsets and slicing (4); Regexes built at runtime (2) |
| 6 | `src/tools/image/image-splitter/` | keep | 490 | 73 | keep | String offsets and slicing (1); Async and promises (25) |
| 6 | `src/tools/text/docx-to-markdown/` | keep | 285 | 73 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/text/word-counter/` | keep | 312 | 73 | keep | Regex features the `regex` crate lacks (4); Intl and locale-aware strings (3) |
| 6 | `src/tools/calc/bitwise-calculator/` | keep | 317 | 72 | keep | String offsets and slicing (8); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/calc/date-format-converter/` | keep | 354 | 72 | keep | Date parsing (3); Intl and locale-aware strings (2) |
| 6 | `src/tools/data/csv-split-column/` | keep | 252 | 72 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/data/json-flatten/` | keep | 382 | 72 | keep | String offsets and slicing (5); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/design/contrast-checker/` | keep | 549 | 72 | keep | Async and promises (9); Callback-shaped APIs (5) |
| 6 | `src/tools/image/image-dpi-changer/` | keep | 483 | 72 | keep | String offsets and slicing (5); Async and promises (10) |
| 6 | `src/tools/image/photo-collage-maker/` | keep | 726 | 72 | keep | Async and promises (19); Callback-shaped APIs (2) |
| 6 | `src/tools/media/gif-frame-extractor/` | keep | 371 | 72 | keep | String offsets and slicing (3); Async and promises (18) |
| 6 | `src/tools/social/serp-snippet-preview/` | keep | 300 | 72 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/data/xlsx-to-csv/` | keep | 327 | 71 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/image/sprite-sheet-generator/` | keep | 499 | 71 | keep | Intl and locale-aware strings (1); Async and promises (20) |
| 6 | `src/tools/pdf/images-to-pdf/` | keep | 407 | 71 | keep | String offsets and slicing (1); Async and promises (30) |
| 6 | `src/tools/pdf/pdf-attachment-extractor/` | keep | 321 | 71 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/code/github-url-parser/` | keep | 435 | 70 | keep | String offsets and slicing (9); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/code/regex-tester/` | keep | 266 | 70 | keep | String offsets and slicing (10); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/data/json-schema-generator/` | keep | 317 | 70 | keep | Regex features the `regex` crate lacks (5); String offsets and slicing (3) |
| 6 | `src/tools/design/color-gamut-checker/` | keep | 370 | 70 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/files/gzip-tool/` | keep | 443 | 70 | keep | String offsets and slicing (1); Async and promises (17) |
| 6 | `src/tools/image/image-to-text/` | keep | 381 | 70 | keep | String offsets and slicing (3); Async and promises (13) |
| 6 | `src/tools/media/audio-to-mp3/` | keep | 394 | 70 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/pdf/extract-pdf-images/` | keep | 438 | 70 | keep | String offsets and slicing (2); Async and promises (27) |
| 6 | `src/tools/text/classical-ciphers/` | keep | 350 | 70 | keep | String offsets and slicing (7); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/text/transliterator/` | keep | 499 | 70 | keep | String offsets and slicing (5); Intl and locale-aware strings (4) |
| 6 | `src/tools/image/batch-image-transform/` | keep | 481 | 69 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/media/tap-tempo/` | keep | 443 | 69 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/pdf/pdf-letterhead-overlay/` | keep | 362 | 69 | keep | String offsets and slicing (2); Intl and locale-aware strings (1) |
| 6 | `src/tools/pdf/pdf-size-analyzer/` | keep | 502 | 69 | keep | String offsets and slicing (3); Async and promises (16) |
| 6 | `src/tools/security/csp-generator/` | keep | 622 | 69 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (4) |
| 6 | `src/tools/security/jwt-generator/` | keep | 425 | 69 | keep | Regex features the `regex` crate lacks (1); Async and promises (15) |
| 6 | `src/tools/code/graphql-formatter/` | keep | 347 | 68 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 6 | `src/tools/code/json-to-typescript/` | keep | 380 | 68 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/data/csv-cleaner/` | keep | 411 | 68 | keep | String offsets and slicing (8); Regex features the `regex` crate lacks (4) |
| 6 | `src/tools/data/csv-pivot-table/` | keep | 425 | 68 | keep | Regex features the `regex` crate lacks (3); String offsets and slicing (1) |
| 6 | `src/tools/security/password-strength-checker/` | keep | 376 | 68 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/text/palindrome-checker/` | keep | 369 | 68 | keep | String offsets and slicing (6); Intl and locale-aware strings (3) |
| 6 | `src/tools/design/font-pairing/` | keep | 465 | 67 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 6 | `src/tools/design/svg-to-react-component/` | keep | 400 | 67 | keep | String offsets and slicing (11); Regex features the `regex` crate lacks (8) |
| 6 | `src/tools/image/contact-sheet/` | keep | 307 | 67 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/image/image-compressor/` | keep | 580 | 67 | keep | String offsets and slicing (1); Async and promises (70) |
| 6 | `src/tools/social/email-subject-tester/` | keep | 418 | 67 | keep | String offsets and slicing (12); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/text/email-list-cleaner/` | keep | 285 | 67 | keep | String offsets and slicing (6); Intl and locale-aware strings (2) |
| 6 | `src/tools/text/find-and-replace/` | keep | 281 | 67 | keep | String offsets and slicing (10); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/code/punycode-converter/` | keep | 333 | 66 | keep | String offsets and slicing (12); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/data/csv-validator/` | keep | 460 | 66 | keep | String offsets and slicing (6); Regexes built at runtime (1) |
| 6 | `src/tools/files/torrent-file-inspector/` | keep | 554 | 66 | keep | String offsets and slicing (3); Date parsing (1) |
| 6 | `src/tools/pdf/pdf-to-markdown/` | keep | 319 | 66 | keep | Regex features the `regex` crate lacks (6); String offsets and slicing (4) |
| 6 | `src/tools/social/youtube-chapters-formatter/` | keep | 317 | 66 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (5) |
| 6 | `src/tools/business/amount-in-words/` | keep | 368 | 65 | keep | String offsets and slicing (10); Regex features the `regex` crate lacks (8) |
| 6 | `src/tools/pdf/pdf-scan-effect/` | keep | 449 | 65 | keep | Intl and locale-aware strings (2); String offsets and slicing (1) |
| 6 | `src/tools/data/xpath-tester/` | keep | 597 | 64 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/design/dark-mode-palette-generator/` | keep | 607 | 64 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/files/file-splitter-joiner/` | keep | 273 | 64 | keep | String offsets and slicing (8); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/image/image-dithering/` | keep | 588 | 64 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/security/argon2-hash/` | keep | 533 | 64 | keep | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/social/keyword-density-checker/` | keep | 410 | 64 | keep | String offsets and slicing (15); Regex features the `regex` crate lacks (4) |
| 6 | `src/tools/text/markdown-link-extractor/` | keep | 338 | 64 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/business/split-bill-calculator/` | keep | 403 | 63 | keep | String offsets and slicing (3); Intl and locale-aware strings (3) |
| 6 | `src/tools/calc/linear-equation-solver/` | keep | 433 | 63 | keep | Regex features the `regex` crate lacks (5); String offsets and slicing (4) |
| 6 | `src/tools/media/video-metadata/` | keep | 957 | 63 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/business/currency-formatter/` | keep | 304 | 62 | keep | String offsets and slicing (10); Regex features the `regex` crate lacks (5) |
| 6 | `src/tools/code/css-specificity-calculator/` | keep | 527 | 62 | keep | String offsets and slicing (9); Regex features the `regex` crate lacks (4) |
| 6 | `src/tools/security/security-headers-analyzer/` | keep | 563 | 62 | keep | String offsets and slicing (7); Regex features the `regex` crate lacks (7) |
| 6 | `src/tools/text/nato-phonetic-alphabet/` | keep | 304 | 62 | keep | String offsets and slicing (5); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/calc/resistor-color-code/` | keep | 555 | 61 | keep | String offsets and slicing (8); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/calc/timestamp-converter/` | keep | 323 | 61 | keep | Date parsing (8); Regex features the `regex` crate lacks (5) |
| 6 | `src/tools/files/batch-image-processor/` | keep | 528 | 61 | keep | String offsets and slicing (1); Async and promises (32) |
| 6 | `src/tools/files/encrypted-zip-creator/` | keep | 388 | 61 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 6 | `src/tools/files/zip-extractor/` | keep | 363 | 61 | keep | String offsets and slicing (5); Intl and locale-aware strings (1) |
| 6 | `src/tools/image/favicon-generator/` | keep | 643 | 61 | keep | String offsets and slicing (1); Intl and locale-aware strings (1) |
| 6 | `src/tools/pdf/split-pdf/` | keep | 496 | 61 | keep | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/security/hash-generator/` | keep | 380 | 61 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/business/business-card-maker/` | keep | 746 | 60 | keep | String offsets and slicing (2); Async and promises (21) |
| 6 | `src/tools/code/redirect-rule-generator/` | keep | 405 | 60 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (6) |
| 6 | `src/tools/data/jsonpath-tester/` | keep | 496 | 60 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/image/app-icon-generator/` | keep | 551 | 60 | keep | String offsets and slicing (4); Async and promises (18) |
| 6 | `src/tools/image/image-resizer/` | keep | 596 | 60 | keep | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 6 | `src/tools/text/braille-translator/` | keep | 442 | 60 | keep | String offsets and slicing (9); Intl and locale-aware strings (2) |
| 6 | `src/tools/code/json-formatter/` | keep | 503 | 59 | keep | String offsets and slicing (12); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/social/sitemap-xml-generator/` | keep | 363 | 59 | keep | Regex features the `regex` crate lacks (4); Date parsing (4) |
| 6 | `src/tools/business/iban-validator/` | keep | 525 | 58 | keep | String offsets and slicing (9); Regex features the `regex` crate lacks (4) |
| 6 | `src/tools/business/nda-generator/` | keep | 734 | 58 | keep | Regex features the `regex` crate lacks (2); Intl and locale-aware strings (1) |
| 6 | `src/tools/data/csv-sort-filter/` | keep | 398 | 58 | keep | String offsets and slicing (10); Regex features the `regex` crate lacks (6) |
| 6 | `src/tools/data/linear-regression-calculator/` | keep | 799 | 58 | keep | Regex features the `regex` crate lacks (3); String offsets and slicing (2) |
| 6 | `src/tools/security/hash-identifier/` | keep | 732 | 57 | keep | String offsets and slicing (16); Regex features the `regex` crate lacks (9) |
| 6 | `src/tools/business/email-signature-generator/` | keep | 655 | 56 | keep | Regex features the `regex` crate lacks (5); String offsets and slicing (1) |
| 6 | `src/tools/calc/big-number-calculator/` | keep | 772 | 56 | keep | String offsets and slicing (15); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/calc/scientific-calculator-pro/` | keep | 679 | 56 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/text/case-converter/` | keep | 270 | 56 | keep | Intl and locale-aware strings (11); String offsets and slicing (7) |
| 6 | `src/tools/business/gantt-chart-maker/` | keep | 726 | 55 | keep | String offsets and slicing (5); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/code/semver-calculator/` | keep | 855 | 55 | keep | String offsets and slicing (16); Regex features the `regex` crate lacks (8) |
| 6 | `src/tools/image/image-metadata-viewer/` | keep | 609 | 55 | keep | Regex features the `regex` crate lacks (5); String offsets and slicing (4) |
| 6 | `src/tools/pdf/docx-to-pdf/` | keep | 350 | 55 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/pdf/remove-blank-pdf-pages/` | keep | 589 | 55 | keep | String offsets and slicing (4); Async and promises (26) |
| 6 | `src/tools/pdf/split-pdf-by-bookmarks/` | keep | 390 | 55 | keep | Regex features the `regex` crate lacks (3); String offsets and slicing (2) |
| 6 | `src/tools/image/poster-splitter/` | keep | 1042 | 54 | keep | Regex features the `regex` crate lacks (1); Async and promises (32) |
| 6 | `src/tools/code/base58-base85-codec/` | keep | 562 | 53 | keep | String offsets and slicing (19); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/code/sql-formatter/` | keep | 539 | 53 | keep | String offsets and slicing (18); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/text/morse-code-translator/` | keep | 513 | 52 | keep | Regex features the `regex` crate lacks (5); String offsets and slicing (2) |
| 6 | `src/tools/pdf/pdf-annotations-exporter/` | keep | 499 | 51 | keep | Regex features the `regex` crate lacks (6); String offsets and slicing (3) |
| 6 | `src/tools/pdf/merge-pdf/` | keep | 615 | 50 | keep | Regex features the `regex` crate lacks (3); String offsets and slicing (1) |
| 6 | `src/tools/pdf/text-to-pdf/` | keep | 805 | 50 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/social/link-in-bio-builder/` | keep | 558 | 50 | keep | Regex features the `regex` crate lacks (10); String offsets and slicing (7) |
| 6 | `src/tools/code/string-escaper/` | keep | 799 | 48 | keep | String offsets and slicing (80); Async and promises (8) |
| 6 | `src/tools/design/svg-inspector/` | keep | 693 | 47 | keep | String offsets and slicing (12); Regex features the `regex` crate lacks (5) |
| 6 | `src/tools/security/text-redactor/` | keep | 471 | 47 | keep | String offsets and slicing (35); Regex features the `regex` crate lacks (9) |
| 6 | `src/tools/code/code-to-image/` | keep | 907 | 46 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/code/html-validator/` | keep | 579 | 46 | keep | String offsets and slicing (16); Regex features the `regex` crate lacks (8) |
| 6 | `src/tools/code/typescript-to-javascript/` | keep | 453 | 46 | keep | Regex features the `regex` crate lacks (7); String offsets and slicing (6) |
| 6 | `src/tools/files/pe-elf-inspector/` | keep | 1208 | 44 | keep | String offsets and slicing (6); Date parsing (1) |
| 6 | `src/tools/image/lut-color-grading/` | keep | 731 | 44 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/security/email-header-analyzer/` | keep | 534 | 44 | keep | String offsets and slicing (26); Regex features the `regex` crate lacks (15) |
| 6 | `src/tools/pdf/pdf-accessibility-checker/` | keep | 1123 | 43 | keep | String offsets and slicing (2); Intl and locale-aware strings (2) |
| 6 | `src/tools/security/homoglyph-detector/` | keep | 883 | 43 | keep | String offsets and slicing (16); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/social/schema-markup-generator/` | keep | 718 | 43 | keep | Regex features the `regex` crate lacks (10); String offsets and slicing (7) |
| 6 | `src/tools/business/qr-code-scanner/` | keep | 533 | 42 | keep | String offsets and slicing (17); Regex features the `regex` crate lacks (4) |
| 6 | `src/tools/code/html-to-jsx/` | keep | 679 | 42 | keep | String offsets and slicing (37); Regex features the `regex` crate lacks (14) |
| 6 | `src/tools/data/dotenv-ini-converter/` | keep | 573 | 42 | keep | String offsets and slicing (14); Regex features the `regex` crate lacks (10) |
| 6 | `src/tools/pdf/combine-pdf-and-images/` | keep | 652 | 42 | keep | Intl and locale-aware strings (4); String offsets and slicing (1) |
| 6 | `src/tools/security/jwk-pem-converter/` | keep | 799 | 42 | keep | String offsets and slicing (17); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/security/ssh-key-fingerprint/` | keep | 684 | 42 | keep | String offsets and slicing (22); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/code/html-formatter/` | keep | 695 | 41 | keep | String offsets and slicing (35); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/files/plist-viewer/` | keep | 803 | 41 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (5) |
| 6 | `src/tools/image/image-converter/` | keep | 804 | 41 | keep | String offsets and slicing (5); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/media/audio-to-opus/` | keep | 997 | 40 | keep | String offsets and slicing (9); Async and promises (81) |
| 6 | `src/tools/security/certificate-decoder/` | keep | 856 | 40 | keep | Regex features the `regex` crate lacks (5); String offsets and slicing (4) |
| 6 | `src/tools/business/vat-number-validator/` | keep | 567 | 39 | keep | Regex features the `regex` crate lacks (37); String offsets and slicing (25) |
| 6 | `src/tools/files/vcf-contacts-converter/` | keep | 1002 | 39 | keep | String offsets and slicing (14); Regex features the `regex` crate lacks (4) |
| 6 | `src/tools/code/docker-run-to-compose/` | keep | 828 | 38 | keep | Regex features the `regex` crate lacks (10); String offsets and slicing (9) |
| 6 | `src/tools/social/social-image-maker/` | keep | 1116 | 35 | keep | String offsets and slicing (3); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/text/extract-emails/` | keep | 709 | 35 | keep | String offsets and slicing (20); Regex features the `regex` crate lacks (12) |
| 6 | `src/tools/pdf/pdf-page-organizer/` | keep | 896 | 33 | keep | String offsets and slicing (9); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/image/image-cropper/` | keep | 1758 | 29 | keep | String offsets and slicing (1); Async and promises (97) |
| 6 | `src/tools/business/label-sheet-printer/` | keep | 908 | 25 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (4) |
| 6 | `src/tools/code/unicode-character-inspector/` | keep | 931 | 25 | keep | String offsets and slicing (17); Intl and locale-aware strings (3) |
| 6 | `src/tools/pdf/pdf-structure-inspector/` | keep | 1304 | 25 | keep | String offsets and slicing (5); Intl and locale-aware strings (4) |
| 6 | `src/tools/social/rss-feed-viewer/` | keep | 985 | 25 | keep | String offsets and slicing (23); Regex features the `regex` crate lacks (13) |
| 6 | `src/tools/files/apk-inspector/` | keep | 1137 | 24 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/data/mock-data-generator/` | keep | 705 | 23 | keep | String offsets and slicing (19); Regex features the `regex` crate lacks (3) |
| 6 | `src/tools/image/tiff-to-png/` | keep | 1289 | 23 | keep | String offsets and slicing (2); Async and promises (54) |
| 6 | `src/tools/files/file-inspector/` | keep | 1517 | 21 | keep | String offsets and slicing (8); Regex features the `regex` crate lacks (2) |
| 6 | `src/tools/security/suspicious-url-analyzer/` | keep | 1011 | 18 | keep | String offsets and slicing (38); Regex features the `regex` crate lacks (5) |
| 6 | `src/tools/security/office-metadata-remover/` | keep | 847 | 14 | keep | Regex features the `regex` crate lacks (13); Regexes built at runtime (6) |
| 6 | `src/tools/text/epub-to-text/` | keep | 902 | 13 | keep | String offsets and slicing (25); Regex features the `regex` crate lacks (15) |
| 6 | `src/tools/pdf/ocr-pdf/` | keep | 1181 | 10 | keep | String offsets and slicing (4); Regex features the `regex` crate lacks (4) |
| 6 | `src/tools/business/business-model-canvas/` | keep | 1239 | 5 | keep | Regex features the `regex` crate lacks (10); String offsets and slicing (8) |
| 6 | `src/engines/pptx-slides/` | caution | 3941 | 0 | napi-rs | String offsets and slicing (11); Regex features the `regex` crate lacks (9) |
| 6 | `src/tools/image/screenshot-studio/` | keep | 3110 | 0 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (1) |
| 6 | `src/tools/pdf/excel-to-pdf/` | keep | 2334 | 0 | keep | String offsets and slicing (25); Regex features the `regex` crate lacks (13) |
| 6 | `src/tools/pdf/pdf-to-docx/` | keep | 1737 | 0 | keep | String offsets and slicing (25); Regex features the `regex` crate lacks (9) |
| 7 | `src/tools/image/auto-white-balance/` | keep | 149 | 100 | keep | Async and promises (7) |
| 7 | `src/tools/image/levels-curves-editor/` | keep | 361 | 91 | keep | Async and promises (12); State outside the arguments (globals, environment) (1) |
| 7 | `src/tools/image/image-histogram/` | keep | 534 | 75 | keep | Async and promises (11); State outside the arguments (globals, environment) (2) |
| 7 | `src/ui/pdf-stage/` | keep | 690 | 60 | keep | String offsets and slicing (1); Callback-shaped APIs (12) |
| 7 | `src/tools/pdf/pptx-to-pdf/` | keep | 847 | 53 | keep | String offsets and slicing (1); Async and promises (38) |
| 8 | `src/tools/pdf/compare-pdfs/` | keep | 2752 | 0 | keep | String offsets and slicing (6); Regex features the `regex` crate lacks (4) |
| 8 | `src/tools/pdf/pdf-editor/` | keep | 3756 | 0 | keep | String offsets and slicing (8); Intl and locale-aware strings (3) |
| 8 | `src/tools/pdf/redact-pdf/` | keep | 1973 | 0 | keep | String offsets and slicing (8); Regex features the `regex` crate lacks (3) |
| 8 | `src/tools/pdf/sign-pdf/` | keep | 2168 | 0 | keep | Regex features the `regex` crate lacks (4); String offsets and slicing (3) |

## npm dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `vite` | 1 | - | none | Dev server or UI framework: keep in JS. |
| `pdf-lib` | 23 | ? | unknown |  |
| `fflate` | 7 | ? | unknown |  |
| `@noble/hashes` | 2 | ? | unknown |  |
| `@pdf-lib/fontkit` | 2 | ? | unknown |  |
| `dompurify` | 2 | ? | unknown |  |
| `mp4-muxer` | 2 | ? | unknown |  |
| `prettier` | 2 | ? | unknown |  |
| `@kenjiuno/msgreader` | 1 | ? | unknown |  |
| `@neslinesli93/qpdf-wasm` | 1 | ? | unknown |  |
| `@noble/ciphers` | 1 | ? | unknown |  |
| `asn1js` | 1 | ? | unknown |  |
| `comlink` | 1 | ? | unknown |  |
| `culori` | 1 | ? | unknown |  |
| `exifr` | 1 | ? | unknown |  |
| `gifenc` | 1 | ? | unknown |  |
| `hash-wasm` | 1 | ? | unknown |  |
| `jsqr` | 1 | ? | unknown |  |
| `mp4box` | 1 | ? | unknown |  |
| `pdfjs-dist` | 1 | ? | unknown |  |
| `pkijs` | 1 | ? | unknown |  |
| `postal-mime` | 1 | ? | unknown |  |
| `qrcode` | 1 | ? | unknown |  |
| `tesseract.js` | 1 | ? | unknown |  |
| `turndown` | 1 | ? | unknown |  |
| `webm-muxer` | 1 | ? | unknown |  |
| `xlsx` | 1 | ? | unknown |  |
| `fast-xml-parser` | 1 | quick-xml | partial | The first two return JS objects; quick-xml is a pull parser, so the result shape is yours to build. |
| `marked` | 1 | pulldown-cmark, comrak | partial | The HTML differs by flavour and plugins: compare on your own documents. |
| `papaparse` | 3 | csv | good |  |
| `diff` | 1 | similar | good |  |

## Blocked

- `scripts/`: `vite` has no Rust equivalent.
- `src/lib/vendor/`: Uses dynamic code (eval, code built at runtime or computed imports).

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Regex features the `regex` crate lacks** (High): Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII text: `\w`, `\b` and case-insensitive matching differ between engines even where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): write `(?i-u)` or compare with `eq_ignore_ascii_case`.
- **Regexes built at runtime** (High): Patterns come from data or config, in the original language's regex syntax. Rust regex syntax differs, so user-visible behavior can change. Pin it with tests on real patterns.
- **Dynamic code (eval, code built at runtime, computed import)** (High): eval, code built and run at runtime, and computed imports have no Rust equivalent. Keep this part in the original language or replace it with an explicit registry.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Insertion-ordered maps and object keys** (Medium): JS Map, Set and object keys keep insertion order. `HashMap` does not: use `indexmap` wherever order reaches output. With serde_json's `preserve_order`, `Map::remove` swaps the last key into the hole: use `shift_remove` for JS `delete`. Sort with `js::sort` when a comparator can return NaN: the order then depends on V8's algorithm.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Async and promises** (Medium): Promises become futures. Bridge with napi-rs `async fn` or `wasm-bindgen-futures`, or keep the async shell in JS and port the sync core.
- **Generators** (Medium): Lazy generators become iterators, or return a collected Vec across the bridge.
- **Class inheritance** (Medium): Class hierarchies become traits plus composition; `instanceof` checks become enums.
- **Reflection and prototypes** (Medium): Proxy, Reflect, Symbol and prototype tricks need a redesign, not a translation.
- **Callback-shaped APIs** (Medium): Function-typed parameters and methods cross the bridge on every call. Keep boundaries coarse: pass data in, get data out.
- **Number semantics** (Low): JS numbers are f64; bitwise ops truncate to i32; parseInt is lenient. Pick Rust integer types deliberately. Printing differs: `${n}` gives `1e+21`, `1e-7` and `0` for -0 where Rust's `{}` does not, so use `js::number_to_string`. `Math.round` rounds halves up (-2.5 gives -2), Rust's `round` away from zero: use `js::math_round`. `toFixed` rounds exact halves up ((2.5).toFixed(0) is "3"), Rust's `{:.0}` to even.
- **JSON round-trips** (Low): JSON.stringify key order and number formatting must match `serde_json` output if the result is user-visible.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, `datetime.now` and `random`) then return fixed values during record, diff and gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, `random()`, a documented mulberry32). Or pass the time and the seed in as parameters.
- **Intl and locale-aware strings** (High): `Intl.Segmenter`, `Intl.Collator`, `normalize` and the `toLocale*` methods run on the engine's ICU data. ICU4X (`icu_segmenter`, `icu_collator`, `icu_normalizer`) covers them, but engines still differ at the edges: V8 splits a katakana compound such as "ドラゴンクエスト" with its CJK dictionary where ICU4X keeps it whole. Record CJK, Thai and accented inputs, and list a difference you accept in `known-diffs.jsonl`.
- **Date parsing** (High): `Date.parse` and `new Date(string)` accept implementation-defined formats: V8 takes `Wed, 25 Nov 2026 10:00:00 GMT`, `May 1, 21` and `Wed Sep 1 2021 08:43:51 (Coordinated Universal Time)`, rolls `2026-02-30` over to 2 March, and reads a date-time without a zone in local time. No crate parses the same set. Port the formats the data really holds, and test them with a generator of date strings, not only the recorded cases: dates inside other encodings rarely come out of `record` or `fuzz`.
- **URL and encoding APIs** (Medium): `new URL` and `URLSearchParams` follow the WHATWG URL standard: the `url` crate does too (`host` with a default port dropped, IDNA to Punycode, `query_pairs` for `searchParams`). `atob` validates its input before decoding, `TextDecoder` replaces bad UTF-8 and drops a leading BOM, `btoa` takes Latin-1: port each exactly, and record malformed inputs.
- **State outside the arguments (globals, environment)** (Medium): A function that reads or changes a module, package or global variable, or reads the environment, does not depend on its arguments alone: a port owns a second copy of the variable (other code of the source module no longer sees its changes) and a recording holds this machine's value. `bridge` keeps such an export in the source language; port it together with the state, or pass the state in as a parameter.

## Whole app

Shape: **server**.

| Entry point | Kind | Found from |
| --- | --- | --- |
| `scripts/build-offline.mjs` | cli | `#!/usr/bin/env node` at scripts/build-offline.mjs:1 |
| `scripts/build-reporter.mjs` | cli | `#!/usr/bin/env node` at scripts/build-reporter.mjs:1 |
| `scripts/ci-shards.mjs` | cli | `#!/usr/bin/env node` at scripts/ci-shards.mjs:1 |
| `scripts/copy-vendor.mjs` | cli | `#!/usr/bin/env node` at scripts/copy-vendor.mjs:1 |
| `scripts/dev.mjs` | cli | `#!/usr/bin/env node` at scripts/dev.mjs:1 |
| `scripts/e2e-affected.mjs` | cli | `#!/usr/bin/env node` at scripts/e2e-affected.mjs:1 |
| `scripts/generate-licenses.mjs` | cli | `#!/usr/bin/env node` at scripts/generate-licenses.mjs:1 |
| `scripts/generate-registry.mjs` | cli | `#!/usr/bin/env node` at scripts/generate-registry.mjs:1 |
| `scripts/guard-tool-branch.mjs` | cli | `#!/usr/bin/env node` at scripts/guard-tool-branch.mjs:1 |
| `scripts/licenses/check-links.mjs` | cli | `#!/usr/bin/env node` at scripts/licenses/check-links.mjs:1 |
| `scripts/licenses/fetch-upstream-texts.mjs` | cli | `#!/usr/bin/env node` at scripts/licenses/fetch-upstream-texts.mjs:1 |
| `scripts/licenses/separate-files.mjs` | cli | `#!/usr/bin/env node` at scripts/licenses/separate-files.mjs:1 |
| `scripts/new-tool.mjs` | cli | `#!/usr/bin/env node` at scripts/new-tool.mjs:1 |
| `scripts/page-weight.mjs` | cli | `#!/usr/bin/env node` at scripts/page-weight.mjs:1 |
| `scripts/serve.mjs` | server | `createServer(` at scripts/serve.mjs:249 |
| `scripts/sitemap-lastmod.mjs` | cli | `#!/usr/bin/env node` at scripts/sitemap-lastmod.mjs:1 |
| `scripts/tool-check.mjs` | cli | `#!/usr/bin/env node` at scripts/tool-check.mjs:1 |
| `scripts/upload-sourcemaps.mjs` | cli | `#!/usr/bin/env node` at scripts/upload-sourcemaps.mjs:1 |

### Every dependency

| Dependency | Declared | Used by | Rust | Fit | Note |
| --- | --- | --- | --- | --- | --- |
| `vite` | no | 1 | - | none | Dev server or UI framework: keep in JS. |
| `lucide-react` | yes | 153 | ? | unknown |  |
| `pdf-lib` | yes | 84 | ? | unknown |  |
| `fflate` | yes | 31 | ? | unknown |  |
| `@noble/hashes` | yes | 10 | ? | unknown |  |
| `xlsx` | yes | 6 | ? | unknown |  |
| `@pdf-lib/fontkit` | yes | 5 | ? | unknown |  |
| `culori` | yes | 5 | ? | unknown |  |
| `docx` | yes | 5 | ? | unknown |  |
| `pdfjs-dist` | yes | 5 | ? | unknown |  |
| `prettier` | yes | 5 | ? | unknown |  |
| `gifenc` | yes | 4 | ? | unknown |  |
| `@playwright/test` | no | 3 | ? | unknown |  |
| `hash-wasm` | yes | 3 | ? | unknown |  |
| `mp4-muxer` | yes | 3 | ? | unknown |  |
| `bowser` | yes | 2 | ? | unknown |  |
| `csso` | yes | 2 | ? | unknown |  |
| `dompurify` | yes | 2 | ? | unknown |  |
| `exifr` | yes | 2 | ? | unknown |  |
| `mammoth` | yes | 2 | ? | unknown |  |
| `qrcode` | yes | 2 | ? | unknown |  |
| `svgo` | yes | 2 | ? | unknown |  |
| `terser` | yes | 2 | ? | unknown |  |
| `turndown` | yes | 2 | ? | unknown |  |
| `@kenjiuno/msgreader` | yes | 1 | ? | unknown |  |
| `@neslinesli93/qpdf-wasm` | yes | 1 | ? | unknown |  |
| `@noble/ciphers` | yes | 1 | ? | unknown |  |
| `@sentry/browser` | yes | 1 | ? | unknown |  |
| `@vercel/analytics` | yes | 1 | ? | unknown |  |
| `@zip.js/zip.js` | yes | 1 | ? | unknown |  |
| `@zxcvbn-ts/core` | yes | 1 | ? | unknown |  |
| `@zxcvbn-ts/language-common` | yes | 1 | ? | unknown |  |
| `@zxcvbn-ts/language-en` | yes | 1 | ? | unknown |  |
| `asn1js` | yes | 1 | ? | unknown |  |
| `browser-id3-writer` | yes | 1 | ? | unknown |  |
| `comlink` | yes | 1 | ? | unknown |  |
| `cron-parser` | yes | 1 | ? | unknown |  |
| `cronstrue` | yes | 1 | ? | unknown |  |
| `d3-cloud` | yes | 1 | ? | unknown |  |
| `decimal.js` | yes | 1 | ? | unknown |  |
| `docx-preview` | yes | 1 | ? | unknown |  |
| `fast-png` | yes | 1 | ? | unknown |  |
| `figlet` | yes | 1 | ? | unknown |  |
| `geist` | yes | 1 | ? | unknown |  |
| `highlight.js` | yes | 1 | ? | unknown |  |
| `htmlhint` | yes | 1 | ? | unknown |  |
| `hyparquet` | yes | 1 | ? | unknown |  |
| `jsbarcode` | yes | 1 | ? | unknown |  |
| `jsonpath-plus` | yes | 1 | ? | unknown |  |
| `jsqr` | yes | 1 | ? | unknown |  |
| `mathjs` | yes | 1 | ? | unknown |  |
| `mp4box` | yes | 1 | ? | unknown |  |
| `music-metadata` | yes | 1 | ? | unknown |  |
| `next` | yes | 1 | ? | unknown |  |
| `piexifjs` | yes | 1 | ? | unknown |  |
| `pkijs` | yes | 1 | ? | unknown |  |
| `postal-mime` | yes | 1 | ? | unknown |  |
| `regexp-tree` | yes | 1 | ? | unknown |  |
| `sql-formatter` | yes | 1 | ? | unknown |  |
| `sucrase` | yes | 1 | ? | unknown |  |
| `tesseract.js` | yes | 1 | ? | unknown |  |
| `unicode-character-name` | yes | 1 | ? | unknown |  |
| `unicode-character-properties` | yes | 1 | ? | unknown |  |
| `unicode-emoji-json` | yes | 1 | ? | unknown |  |
| `utif` | yes | 1 | ? | unknown |  |
| `webm-muxer` | yes | 1 | ? | unknown |  |
| `@codemirror/autocomplete` | yes | 0 | ? | unknown |  |
| `@codemirror/commands` | yes | 0 | ? | unknown |  |
| `@codemirror/lang-css` | yes | 0 | ? | unknown |  |
| `@codemirror/lang-html` | yes | 0 | ? | unknown |  |
| `@codemirror/lang-javascript` | yes | 0 | ? | unknown |  |
| `@codemirror/lang-json` | yes | 0 | ? | unknown |  |
| `@codemirror/lang-markdown` | yes | 0 | ? | unknown |  |
| `@codemirror/lang-sql` | yes | 0 | ? | unknown |  |
| `@codemirror/lang-xml` | yes | 0 | ? | unknown |  |
| `@codemirror/lang-yaml` | yes | 0 | ? | unknown |  |
| `@codemirror/language` | yes | 0 | ? | unknown |  |
| `@codemirror/lint` | yes | 0 | ? | unknown |  |
| `@codemirror/search` | yes | 0 | ? | unknown |  |
| `@codemirror/state` | yes | 0 | ? | unknown |  |
| `@codemirror/view` | yes | 0 | ? | unknown |  |
| `@tesseract.js-data/eng` | yes | 0 | ? | unknown |  |
| `@tmcw/togeojson` | yes | 0 | ? | unknown |  |
| `codemirror` | yes | 0 | ? | unknown |  |
| `libheif-js` | yes | 0 | ? | unknown |  |
| `otpauth` | yes | 0 | ? | unknown |  |
| `punycode` | yes | 0 | ? | unknown |  |
| `react` | yes | 0 | ? | unknown |  |
| `react-dom` | yes | 0 | ? | unknown |  |
| `simple-statistics` | yes | 0 | ? | unknown |  |
| `tesseract.js-core` | yes | 0 | ? | unknown |  |
| `wasm-media-encoders` | yes | 0 | ? | unknown |  |
| `marked` | yes | 4 | pulldown-cmark, comrak | partial | The HTML differs by flavour and plugins: compare on your own documents. |
| `fast-xml-parser` | yes | 3 | quick-xml | partial | The first two return JS objects; quick-xml is a pull parser, so the result shape is yours to build. |
| `js-yaml` | yes | 3 | saphyr, serde_yaml_ng | partial | Parsing is covered. No crate rewrites YAML while keeping comments and layout. |
| `graphql` | yes | 1 | async-graphql | partial | the schema carries; the resolvers are rewritten |
| `date-fns` | yes | 0 | jiff | partial | Format tokens, lenient non-ISO parsing, locales and (moment, dayjs) mutability differ from jiff: port the calls you use and test them. |
| `papaparse` | yes | 4 | csv | good |  |
| `diff` | yes | 3 | similar | good |  |
| `bcryptjs` | yes | 1 | argon2, bcrypt | good |  |
| `jose` | yes | 1 | jsonwebtoken | good |  |
| `json5` | yes | 1 | json5 | good |  |
| `smol-toml` | yes | 1 | toml | good |  |
| `uuid` | yes | 0 | uuid, nanoid | good |  |

### Pieces, in port order

- wave 0: `scripts/eslint/` (471 lines)
- wave 0: `scripts/lib/` (860 lines)
- wave 0: `src/content/` (1442 lines)
- wave 0: `src/engines/audio-analysis/` (574 lines)
- wave 0: `src/engines/byte-order-mark/` (47 lines)
- wave 0: `src/engines/check-digits/` (69 lines)
- wave 0: `src/engines/color-vision/` (190 lines)
- wave 0: `src/engines/decimal-numbers/` (68 lines)
- wave 0: `src/engines/folder-entries/` (89 lines)
- wave 0: `src/engines/hex-dump/` (56 lines)
- wave 0: `src/engines/json-source/` (738 lines)
- wave 0: `src/engines/paper-size/` (91 lines)
- wave 0: `src/engines/post-length/` (147 lines)
- wave 0: `src/engines/random-draw/` (64 lines)
- wave 0: `src/engines/text-case/` (33 lines)
- wave 0: `src/engines/text-extract/` (191 lines)
- wave 0: `src/engines/text-lines/` (35 lines)
- wave 0: `src/engines/unicode-text-styles/` (403 lines)
- wave 0: `src/sw/` (398 lines)
- wave 1: `scripts/`, `scripts/licenses/`, tangled: one piece (4950 lines)
- wave 1: `src/lib/`, `src/strings/`, tangled: one piece (7752 lines)
- wave 2: `src/engines/ad-metrics/` (44 lines)
- wave 2: `src/engines/audio-buffer/` (1569 lines)
- wave 2: `src/engines/audio-filters/` (176 lines)
- wave 2: `src/engines/base64/` (47 lines)
- wave 2: `src/engines/business-docs/` (605 lines)
- wave 2: `src/engines/byte-codec/` (154 lines)
- wave 2: `src/engines/calendar-date/` (350 lines)
- wave 2: `src/engines/color-quantize/` (373 lines)
- wave 2: `src/engines/compound-growth/` (155 lines)
- wave 2: `src/engines/css-color/` (466 lines)
- wave 2: `src/engines/css-effects/` (118 lines)
- wave 2: `src/engines/css-length/` (163 lines)
- wave 2: `src/engines/csv-table/` (280 lines)
- wave 2: `src/engines/csv/` (401 lines)
- wave 2: `src/engines/descriptive-stats/` (216 lines)
- wave 2: `src/engines/gif-decode/` (475 lines)
- wave 2: `src/engines/gif-encode/` (700 lines)
- wave 2: `src/engines/http-request/` (247 lines)
- wave 2: `src/engines/ico-file/` (96 lines)
- wave 2: `src/engines/image-diff/` (109 lines)
- wave 2: `src/engines/image-filters/` (633 lines)
- wave 2: `src/engines/image-layout/` (235 lines)
- wave 2: `src/engines/image-metadata/` (797 lines)
- wave 2: `src/engines/image-text-layer/` (370 lines)
- wave 2: `src/engines/integer-math/` (237 lines)
- wave 2: `src/engines/ip-address/` (371 lines)
- wave 2: `src/engines/json-tree/` (312 lines)
- wave 2: `src/engines/line-diff/` (603 lines)
- wave 2: `src/engines/markdown/` (130 lines)
- wave 2: `src/engines/media-container/` (2391 lines)
- wave 2: `src/engines/number-display/` (73 lines)
- wave 2: `src/engines/number-words/` (137 lines)
- wave 2: `src/engines/password-encryption/` (380 lines)
- wave 2: `src/engines/pdf-form/` (431 lines)
- wave 2: `src/engines/pdf-geometry/` (213 lines)
- wave 2: `src/engines/pdf-recompress/` (2072 lines)
- wave 2: `src/engines/pixel-geometry/` (123 lines)
- wave 2: `src/engines/prettier-format/` (147 lines)
- wave 2: `src/engines/qr-matrix/` (158 lines)
- wave 2: `src/engines/regex-run/` (107 lines)
- wave 2: `src/engines/screenshot-frame/` (808 lines)
- wave 2: `src/engines/secure-random/` (71 lines)
- wave 2: `src/engines/spreadsheet-workbook/` (535 lines)
- wave 2: `src/engines/sql-emit/` (306 lines)
- wave 2: `src/engines/subtitles/` (574 lines)
- wave 2: `src/engines/svg-document/` (212 lines)
- wave 2: `src/engines/svg-shape/` (54 lines)
- wave 2: `src/engines/text-stats/` (1020 lines)
- wave 2: `src/engines/tile-pattern/` (271 lines)
- wave 2: `src/engines/time-span/` (189 lines)
- wave 2: `src/engines/time-zones/` (330 lines)
- wave 2: `src/engines/timer-clock/` (189 lines)
- wave 2: `src/engines/video-frames/` (516 lines)
- wave 2: `src/engines/xml-markup/` (656 lines)
- wave 2: `src/strings/shells/` (175 lines)
- wave 2: `src/strings/site/` (835 lines)
- wave 2: `src/strings/ui/` (407 lines)
- wave 2: `src/strings/vendor/` (96 lines)
- wave 2: `src/tools/business/credit-note-generator/` (35 lines)
- wave 2: `src/tools/business/ean-13-barcode/` (35 lines)
- wave 2: `src/tools/business/emi-calculator/` (43 lines)
- wave 2: `src/tools/business/markup-calculator/` (34 lines)
- wave 2: `src/tools/business/packing-slip-generator/` (47 lines)
- wave 2: `src/tools/business/proforma-invoice/` (39 lines)
- wave 2: `src/tools/business/purchase-order-generator/` (35 lines)
- wave 2: `src/tools/business/quote-generator/` (39 lines)
- wave 2: `src/tools/business/receipt-generator/` (39 lines)
- wave 2: `src/tools/business/simple-bill-generator/` (35 lines)
- wave 2: `src/tools/business/sip-calculator/` (56 lines)
- wave 2: `src/tools/business/swot-analysis/` (53 lines)
- wave 2: `src/tools/business/upc-a-barcode/` (35 lines)
- wave 2: `src/tools/calc/area-converter/` (36 lines)
- wave 2: `src/tools/calc/circle-calculator/` (71 lines)
- wave 2: `src/tools/calc/cst-time-now/` (60 lines)
- wave 2: `src/tools/calc/data-size-converter/` (41 lines)
- wave 2: `src/tools/calc/est-time-now/` (60 lines)
- wave 2: `src/tools/calc/est-to-utc/` (48 lines)
- wave 2: `src/tools/calc/length-converter/` (37 lines)
- wave 2: `src/tools/calc/percentage-change-calculator/` (34 lines)
- wave 2: `src/tools/calc/pst-time-now/` (56 lines)
- wave 2: `src/tools/calc/pst-to-cst/` (49 lines)
- wave 2: `src/tools/calc/speed-converter/` (37 lines)
- wave 2: `src/tools/calc/temperature-converter/` (36 lines)
- wave 2: `src/tools/calc/unix-timestamp-converter/` (42 lines)
- wave 2: `src/tools/calc/volume-converter/` (39 lines)
- wave 2: `src/tools/calc/weeks-in-a-year/` (71 lines)
- wave 2: `src/tools/calc/weight-converter/` (38 lines)
- wave 2: `src/tools/code/axios-code-generator/` (92 lines)
- wave 2: `src/tools/code/base64-decoder/` (81 lines)
- wave 2: `src/tools/code/css-minifier/` (44 lines)
- wave 2: `src/tools/code/hex-to-text/` (52 lines)
- wave 2: `src/tools/code/html-entity-decoder/` (65 lines)
- wave 2: `src/tools/code/html-minifier/` (43 lines)
- wave 2: `src/tools/code/httpie-command-generator/` (85 lines)
- wave 2: `src/tools/code/semver-parser/` (50 lines)
- wave 2: `src/tools/code/sql-minifier/` (42 lines)
- wave 2: `src/tools/code/text-to-ascii-codes/` (44 lines)
- wave 2: `src/tools/code/text-to-binary/` (44 lines)
- wave 2: `src/tools/code/text-to-octal/` (42 lines)
- wave 2: `src/tools/code/url-decoder/` (59 lines)
- wave 2: `src/tools/code/utm-remover/` (60 lines)
- wave 2: `src/tools/data/csv-to-tsv/` (55 lines)
- wave 2: `src/tools/data/json-string-unescape/` (50 lines)
- wave 2: `src/tools/data/json-to-csv/` (85 lines)
- wave 2: `src/tools/data/json-unflatten/` (43 lines)
- wave 2: `src/tools/data/mock-csv-generator/` (53 lines)
- wave 2: `src/tools/data/mock-json-generator/` (39 lines)
- wave 2: `src/tools/data/tsv-to-csv/` (42 lines)
- wave 2: `src/tools/data/yaml-formatter/` (47 lines)
- wave 2: `src/tools/design/responsive-font-calculator/` (51 lines)
- wave 2: `src/tools/design/svg-to-jpg/` (46 lines)
- wave 2: `src/tools/design/svg-to-webp/` (41 lines)
- wave 2: `src/tools/files/file-type-detector/` (44 lines)
- wave 2: `src/tools/files/folder-overview/` (44 lines)
- wave 2: `src/tools/image/add-caption-to-image/` (47 lines)
- wave 2: `src/tools/image/add-logo-to-image/` (153 lines)
- wave 2: `src/tools/image/avif-to-jpg/` (35 lines)
- wave 2: `src/tools/image/avif-to-png/` (31 lines)
- wave 2: `src/tools/image/batch-image-converter/` (54 lines)
- wave 2: `src/tools/image/batch-image-resizer/` (50 lines)
- wave 2: `src/tools/image/blur-image/` (45 lines)
- wave 2: `src/tools/image/bmp-to-png/` (38 lines)
- wave 2: `src/tools/image/colorize-image/` (31 lines)
- wave 2: `src/tools/image/duotone-effect/` (39 lines)
- wave 2: `src/tools/image/edge-detection/` (44 lines)
- wave 2: `src/tools/image/emboss-effect/` (31 lines)
- wave 2: `src/tools/image/film-grain/` (40 lines)
- wave 2: `src/tools/image/gamma-correction/` (40 lines)
- wave 2: `src/tools/image/gif-to-jpg/` (147 lines)
- wave 2: `src/tools/image/gif-to-png/` (32 lines)
- wave 2: `src/tools/image/grayscale-image/` (44 lines)
- wave 2: `src/tools/image/heic-to-jpg/` (113 lines)
- wave 2: `src/tools/image/heic-to-png/` (69 lines)
- wave 2: `src/tools/image/heic-to-webp/` (97 lines)
- wave 2: `src/tools/image/hue-shift/` (60 lines)
- wave 2: `src/tools/image/image-filters/` (46 lines)
- wave 2: `src/tools/image/invert-colors/` (60 lines)
- wave 2: `src/tools/image/jpg-to-gif/` (130 lines)
- wave 2: `src/tools/image/jpg-to-png/` (35 lines)
- wave 2: `src/tools/image/jpg-to-webp/` (38 lines)
- wave 2: `src/tools/image/laptop-mockup/` (45 lines)
- wave 2: `src/tools/image/mac-window-frame/` (45 lines)
- wave 2: `src/tools/image/make-image-square/` (103 lines)
- wave 2: `src/tools/image/palette-from-image/` (67 lines)
- wave 2: `src/tools/image/phone-mockup/` (45 lines)
- wave 2: `src/tools/image/photo-to-sketch/` (60 lines)
- wave 2: `src/tools/image/pixel-art-effect/` (63 lines)
- wave 2: `src/tools/image/png-to-gif/` (100 lines)
- wave 2: `src/tools/image/png-to-ico/` (175 lines)
- wave 2: `src/tools/image/png-to-jpg/` (55 lines)
- wave 2: `src/tools/image/png-to-webp/` (42 lines)
- wave 2: `src/tools/image/posterize-image/` (60 lines)
- wave 2: `src/tools/image/remove-white-background/` (45 lines)
- wave 2: `src/tools/image/sepia-filter/` (61 lines)
- wave 2: `src/tools/image/sharpen-image/` (60 lines)
- wave 2: `src/tools/image/solarize-image/` (60 lines)
- wave 2: `src/tools/image/split-image-in-half/` (122 lines)
- wave 2: `src/tools/image/stitch-images-horizontal/` (43 lines)
- wave 2: `src/tools/image/stitch-screenshots-vertical/` (61 lines)
- wave 2: `src/tools/image/strip-image-metadata/` (51 lines)
- wave 2: `src/tools/image/text-favicon/` (49 lines)
- wave 2: `src/tools/image/threshold-image/` (64 lines)
- wave 2: `src/tools/image/vignette-effect/` (87 lines)
- wave 2: `src/tools/image/web-image-optimizer/` (53 lines)
- wave 2: `src/tools/image/webp-to-jpg/` (38 lines)
- wave 2: `src/tools/image/webp-to-png/` (31 lines)
- wave 2: `src/tools/image/windows-window-frame/` (45 lines)
- wave 2: `src/tools/media/binaural-beats/` (42 lines)
- wave 2: `src/tools/media/flac-to-mp3/` (46 lines)
- wave 2: `src/tools/media/frequency-sweep/` (40 lines)
- wave 2: `src/tools/media/images-to-gif/` (48 lines)
- wave 2: `src/tools/media/mov-to-mp4/` (52 lines)
- wave 2: `src/tools/media/mp3-to-wav/` (107 lines)
- wave 2: `src/tools/media/mp4-to-webm/` (42 lines)
- wave 2: `src/tools/media/nightcore-maker/` (84 lines)
- wave 2: `src/tools/media/ogg-to-mp3/` (42 lines)
- wave 2: `src/tools/media/volume-booster/` (46 lines)
- wave 2: `src/tools/media/webm-to-mp4/` (47 lines)
- wave 2: `src/tools/pdf/change-pdf-password/` (107 lines)
- wave 2: `src/tools/pdf/csv-to-pdf/` (85 lines)
- wave 2: `src/tools/pdf/extract-odd-even-pages/` (42 lines)
- wave 2: `src/tools/pdf/heic-to-pdf/` (79 lines)
- wave 2: `src/tools/pdf/html-to-pdf/` (48 lines)
- wave 2: `src/tools/pdf/jpg-to-pdf/` (118 lines)
- wave 2: `src/tools/pdf/markdown-to-pdf/` (71 lines)
- wave 2: `src/tools/pdf/pdf-color-space-inspector/` (90 lines)
- wave 2: `src/tools/pdf/pdf-font-inspector/` (81 lines)
- wave 2: `src/tools/pdf/pdf-to-csv/` (187 lines)
- wave 2: `src/tools/pdf/pdf-to-jpg/` (46 lines)
- wave 2: `src/tools/pdf/pdf-to-png/` (41 lines)
- wave 2: `src/tools/pdf/pdf-version-checker/` (74 lines)
- wave 2: `src/tools/pdf/png-to-pdf/` (94 lines)
- wave 2: `src/tools/pdf/remove-pdf-page-ranges/` (42 lines)
- wave 2: `src/tools/pdf/resize-pdf-to-a4/` (90 lines)
- wave 2: `src/tools/pdf/resize-pdf-to-letter/` (90 lines)
- wave 2: `src/tools/pdf/restrict-pdf-permissions/` (87 lines)
- wave 2: `src/tools/pdf/reverse-pdf-pages/` (57 lines)
- wave 2: `src/tools/pdf/unlock-pdf/` (48 lines)
- wave 2: `src/tools/security/decrypt-file/` (121 lines)
- wave 2: `src/tools/security/decrypt-text/` (45 lines)
- wave 2: `src/tools/security/file-checksum/` (46 lines)
- wave 2: `src/tools/security/jwt-expiry-inspector/` (44 lines)
- wave 2: `src/tools/security/random-hex-generator/` (35 lines)
- wave 2: `src/tools/security/rsa-key-generator/` (36 lines)
- wave 2: `src/tools/security/secret-key-generator/` (36 lines)
- wave 2: `src/tools/security/ssh-key-generator/` (47 lines)
- wave 2: `src/tools/social/bold-text-generator/` (35 lines)
- wave 2: `src/tools/social/bubble-text-generator/` (35 lines)
- wave 2: `src/tools/social/cursive-text-generator/` (35 lines)
- wave 2: `src/tools/social/facebook-cover-image/` (61 lines)
- wave 2: `src/tools/social/instagram-carousel-splitter/` (79 lines)
- wave 2: `src/tools/social/instagram-post-image/` (49 lines)
- wave 2: `src/tools/social/instagram-story-image/` (49 lines)
- wave 2: `src/tools/social/italic-text-generator/` (35 lines)
- wave 2: `src/tools/social/line-break-formatter/` (50 lines)
- wave 2: `src/tools/social/linkedin-banner-image/` (48 lines)
- wave 2: `src/tools/social/linkedin-post-image/` (48 lines)
- wave 2: `src/tools/social/open-graph-image-maker/` (54 lines)
- wave 2: `src/tools/social/pinterest-pin-image/` (50 lines)
- wave 2: `src/tools/social/small-caps-generator/` (35 lines)
- wave 2: `src/tools/social/strikethrough-text/` (35 lines)
- wave 2: `src/tools/social/upside-down-text/` (35 lines)
- wave 2: `src/tools/social/x-header-image/` (48 lines)
- wave 2: `src/tools/social/x-post-image/` (48 lines)
- wave 2: `src/tools/social/youtube-banner-image/` (48 lines)
- wave 2: `src/tools/social/youtube-thumbnail-image/` (48 lines)
- wave 2: `src/tools/text/camel-case/` (43 lines)
- wave 2: `src/tools/text/character-counter/` (45 lines)
- wave 2: `src/tools/text/constant-case/` (43 lines)
- wave 2: `src/tools/text/dot-case/` (55 lines)
- wave 2: `src/tools/text/extract-hashtags/` (69 lines)
- wave 2: `src/tools/text/extract-mentions/` (55 lines)
- wave 2: `src/tools/text/extract-numbers/` (59 lines)
- wave 2: `src/tools/text/extract-phone-numbers/` (77 lines)
- wave 2: `src/tools/text/extract-urls/` (58 lines)
- wave 2: `src/tools/text/kebab-case/` (43 lines)
- wave 2: `src/tools/text/line-counter/` (43 lines)
- wave 2: `src/tools/text/lowercase/` (43 lines)
- wave 2: `src/tools/text/markdown-preview/` (42 lines)
- wave 2: `src/tools/text/paragraph-counter/` (40 lines)
- wave 2: `src/tools/text/pascal-case/` (43 lines)
- wave 2: `src/tools/text/path-case/` (43 lines)
- wave 2: `src/tools/text/reading-time-calculator/` (43 lines)
- wave 2: `src/tools/text/remove-duplicate-lines/` (43 lines)
- wave 2: `src/tools/text/remove-empty-lines/` (40 lines)
- wave 2: `src/tools/text/remove-extra-spaces/` (40 lines)
- wave 2: `src/tools/text/reverse-lines/` (46 lines)
- wave 2: `src/tools/text/sentence-case/` (42 lines)
- wave 2: `src/tools/text/sentence-counter/` (41 lines)
- wave 2: `src/tools/text/shuffle-lines/` (46 lines)
- wave 2: `src/tools/text/snake-case/` (43 lines)
- wave 2: `src/tools/text/sort-lines/` (51 lines)
- wave 2: `src/tools/text/title-case/` (43 lines)
- wave 2: `src/tools/text/trim-whitespace/` (41 lines)
- wave 2: `src/tools/text/uppercase/` (43 lines)
- wave 3: `src/engines/audio-effects/` (1446 lines)
- wave 3: `src/engines/byte-recipe/` (1616 lines)
- wave 3: `src/engines/csv-grid/` (127 lines)
- wave 3: `src/engines/csv-profile/` (432 lines)
- wave 3: `src/engines/curl-command/` (1303 lines)
- wave 3: `src/engines/decimal-notation/` (223 lines)
- wave 3: `src/engines/email-message/` (1546 lines)
- wave 3: `src/engines/html-markdown/` (377 lines)
- wave 3: `src/engines/ink-strokes/` (442 lines)
- wave 3: `src/engines/ledger-document/` (484 lines)
- wave 3: `src/engines/media-capture/` (1191 lines)
- wave 3: `src/engines/pdf-inspect/` (2242 lines)
- wave 3: `src/engines/rational/` (150 lines)
- wave 3: `src/engines/table-formats/` (831 lines)
- wave 3: `src/engines/tone-synth/` (517 lines)
- wave 3: `src/engines/video-transcode/` (6914 lines)
- wave 3: `src/engines/x509-fields/` (834 lines)
- wave 3: `src/engines/xml-json/` (320 lines)
- wave 3: `src/lib/vendor/` (2002 lines)
- wave 4: `src/engines/csv-key/` (68 lines)
- wave 4: `src/engines/image-canvas/` (899 lines)
- wave 4: `src/engines/pdf-page-raster/` (319 lines)
- wave 4: `src/engines/pdf-pages/` (1003 lines)
- wave 4: `src/engines/pdf-security/` (556 lines)
- wave 4: `src/engines/pdf-text/` (675 lines)
- wave 4: `src/engines/rational-matrix/` (723 lines)
- wave 4: `src/engines/video-render/` (1509 lines)
- wave 4: `src/tools/files/outlook-msg-viewer/` (184 lines)
- wave 4: `src/tools/media/m4a-to-mp3/` (138 lines)
- wave 4: `src/tools/media/video-to-mp3/` (150 lines)
- wave 4: `src/tools/media/wav-to-mp3/` (79 lines)
- wave 5: `src/app/file-index.json/` (10 lines)
- wave 5: `src/app/file-routes.json/` (6 lines)
- wave 5: `src/app/llms.txt/` (69 lines)
- wave 5: `src/app/search-index.json/` (5 lines)
- wave 5: `src/app/tools.json/` (5 lines)
- wave 5: `src/engines/image-keying/` (346 lines)
- wave 5: `src/engines/image-output/` (114 lines)
- wave 5: `src/engines/pdf-compose/` (2668 lines)
- wave 5: `src/engines/pdf-imposition/` (197 lines)
- wave 5: `src/engines/pdf-page-geometry/` (183 lines)
- wave 5: `src/engines/pdf-stamp/` (366 lines)
- wave 5: `src/engines/pdf-text-overlay/` (755 lines)
- wave 5: `src/engines/pixel-effects/` (1567 lines)
- wave 6: `src/engines/image-tone/` (478 lines)
- wave 6: `src/engines/page-marks/` (197 lines)
- wave 6: `src/engines/pptx-slides/` (3941 lines)

### Decisions for the user

**D1** (shape): The app is a server, entered through scripts/build-offline.mjs, scripts/build-reporter.mjs, scripts/ci-shards.mjs, scripts/copy-vendor.mjs, scripts/dev.mjs, scripts/e2e-affected.mjs, scripts/generate-licenses.mjs, scripts/generate-registry.mjs, scripts/guard-tool-branch.mjs, scripts/licenses/check-links.mjs, scripts/licenses/fetch-upstream-texts.mjs, scripts/licenses/separate-files.mjs, scripts/new-tool.mjs, scripts/page-weight.mjs, scripts/serve.mjs, scripts/sitemap-lastmod.mjs, scripts/tool-check.mjs, scripts/upload-sourcemaps.mjs. Port every entry point, in that shape?

> Yes: an axum front door (`app front-door`) takes the server over first

**D2** (error text): `app replay` compares the original's error messages (error bodies) byte for byte. Is their exact wording part of the contract (scripts or users match on it)?

> Keep it exact (the default) when anything reads the messages; otherwise record with `--error-bodies status-only`, so a case that fails with the original's exit code or status passes on other wording

**D3** (keep src/app/): src/app/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D4** (keep src/app/about/): src/app/about/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D5** (keep src/app/apple-touch-icon.png/): src/app/apple-touch-icon.png/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D6** (keep src/app/business/): src/app/business/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D7** (keep src/app/business/[slug]/): src/app/business/[slug]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D8** (keep src/app/calc/): src/app/calc/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D9** (keep src/app/calc/[slug]/): src/app/calc/[slug]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D10** (keep src/app/code/): src/app/code/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D11** (keep src/app/code/[slug]/): src/app/code/[slug]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D12** (keep src/app/contact/): src/app/contact/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D13** (keep src/app/data/): src/app/data/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D14** (keep src/app/data/[slug]/): src/app/data/[slug]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D15** (keep src/app/design/): src/app/design/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D16** (keep src/app/design/[slug]/): src/app/design/[slug]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D17** (keep src/app/favorites/): src/app/favorites/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D18** (keep src/app/files/): src/app/files/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D19** (keep src/app/files/[slug]/): src/app/files/[slug]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D20** (keep src/app/icon-192.png/): src/app/icon-192.png/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D21** (keep src/app/icon-512.png/): src/app/icon-512.png/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D22** (keep src/app/icon-maskable.png/): src/app/icon-maskable.png/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D23** (keep src/app/image/): src/app/image/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D24** (keep src/app/image/[slug]/): src/app/image/[slug]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D25** (keep src/app/licenses/): src/app/licenses/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D26** (keep src/app/media/): src/app/media/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D27** (keep src/app/media/[slug]/): src/app/media/[slug]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D28** (keep src/app/methodology/): src/app/methodology/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D29** (keep src/app/offline/): src/app/offline/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D30** (keep src/app/og.png/): src/app/og.png/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D31** (keep src/app/pdf/): src/app/pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D32** (keep src/app/pdf/[slug]/): src/app/pdf/[slug]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D33** (keep src/app/privacy/): src/app/privacy/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D34** (keep src/app/recent/): src/app/recent/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D35** (keep src/app/security/): src/app/security/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D36** (keep src/app/security/[slug]/): src/app/security/[slug]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D37** (keep src/app/settings/): src/app/settings/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D38** (keep src/app/social/): src/app/social/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D39** (keep src/app/social/[slug]/): src/app/social/[slug]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D40** (keep src/app/terms/): src/app/terms/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D41** (keep src/app/text/): src/app/text/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D42** (keep src/app/text/[slug]/): src/app/text/[slug]/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D43** (keep src/app/tools/): src/app/tools/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D44** (keep src/app/verify/): src/app/verify/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D45** (keep src/shells/): src/shells/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D46** (keep src/site/): src/site/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D47** (keep src/tools/business/amount-in-words/): src/tools/business/amount-in-words/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D48** (keep src/tools/business/barcode-generator/): src/tools/business/barcode-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D49** (keep src/tools/business/break-even-calculator/): src/tools/business/break-even-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D50** (keep src/tools/business/business-card-maker/): src/tools/business/business-card-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D51** (keep src/tools/business/business-model-canvas/): src/tools/business/business-model-canvas/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D52** (keep src/tools/business/cagr-calculator/): src/tools/business/cagr-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D53** (keep src/tools/business/cash-flow-forecast/): src/tools/business/cash-flow-forecast/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D54** (keep src/tools/business/commission-calculator/): src/tools/business/commission-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D55** (keep src/tools/business/compound-interest-calculator/): src/tools/business/compound-interest-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D56** (keep src/tools/business/conversion-rate-calculator/): src/tools/business/conversion-rate-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D57** (keep src/tools/business/cpc-calculator/): src/tools/business/cpc-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D58** (keep src/tools/business/cpm-calculator/): src/tools/business/cpm-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D59** (keep src/tools/business/ctr-calculator/): src/tools/business/ctr-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D60** (keep src/tools/business/currency-formatter/): src/tools/business/currency-formatter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D61** (keep src/tools/business/depreciation-calculator/): src/tools/business/depreciation-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D62** (keep src/tools/business/discount-calculator/): src/tools/business/discount-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D63** (keep src/tools/business/email-signature-generator/): src/tools/business/email-signature-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D64** (keep src/tools/business/eoq-calculator/): src/tools/business/eoq-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D65** (keep src/tools/business/expense-report/): src/tools/business/expense-report/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D66** (keep src/tools/business/freelance-rate-calculator/): src/tools/business/freelance-rate-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D67** (keep src/tools/business/gantt-chart-maker/): src/tools/business/gantt-chart-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D68** (keep src/tools/business/iban-validator/): src/tools/business/iban-validator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D69** (keep src/tools/business/inflation-calculator/): src/tools/business/inflation-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D70** (keep src/tools/business/invoice-generator/): src/tools/business/invoice-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D71** (keep src/tools/business/label-sheet-printer/): src/tools/business/label-sheet-printer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D72** (keep src/tools/business/loan-calculator/): src/tools/business/loan-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D73** (keep src/tools/business/meeting-cost-calculator/): src/tools/business/meeting-cost-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D74** (keep src/tools/business/mortgage-calculator/): src/tools/business/mortgage-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D75** (keep src/tools/business/nda-generator/): src/tools/business/nda-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D76** (keep src/tools/business/net-worth-calculator/): src/tools/business/net-worth-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D77** (keep src/tools/business/npv-irr-calculator/): src/tools/business/npv-irr-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D78** (keep src/tools/business/payback-period-calculator/): src/tools/business/payback-period-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D79** (keep src/tools/business/privacy-policy-generator/): src/tools/business/privacy-policy-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D80** (keep src/tools/business/profit-margin-calculator/): src/tools/business/profit-margin-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D81** (keep src/tools/business/qr-code-scanner/): src/tools/business/qr-code-scanner/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D82** (keep src/tools/business/receipt-scanner/): src/tools/business/receipt-scanner/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D83** (keep src/tools/business/revenue-calculator/): src/tools/business/revenue-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D84** (keep src/tools/business/roas-calculator/): src/tools/business/roas-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D85** (keep src/tools/business/roi-calculator/): src/tools/business/roi-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D86** (keep src/tools/business/rule-of-72/): src/tools/business/rule-of-72/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D87** (keep src/tools/business/saas-metrics-calculator/): src/tools/business/saas-metrics-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D88** (keep src/tools/business/salary-converter/): src/tools/business/salary-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D89** (keep src/tools/business/savings-goal-calculator/): src/tools/business/savings-goal-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D90** (keep src/tools/business/simple-interest-calculator/): src/tools/business/simple-interest-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D91** (keep src/tools/business/split-bill-calculator/): src/tools/business/split-bill-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D92** (keep src/tools/business/timesheet-to-invoice/): src/tools/business/timesheet-to-invoice/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D93** (keep src/tools/business/tip-calculator/): src/tools/business/tip-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D94** (keep src/tools/business/vat-number-validator/): src/tools/business/vat-number-validator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D95** (keep src/tools/business/vat-sales-tax-calculator/): src/tools/business/vat-sales-tax-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D96** (keep src/tools/business/vcard-qr-code/): src/tools/business/vcard-qr-code/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D97** (keep src/tools/business/wifi-qr-code/): src/tools/business/wifi-qr-code/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D98** (keep src/tools/calc/add-subtract-days/): src/tools/calc/add-subtract-days/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D99** (keep src/tools/calc/age-calculator/): src/tools/calc/age-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D100** (keep src/tools/calc/aspect-ratio-calculator/): src/tools/calc/aspect-ratio-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D101** (keep src/tools/calc/basic-calculator/): src/tools/calc/basic-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D102** (keep src/tools/calc/big-number-calculator/): src/tools/calc/big-number-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D103** (keep src/tools/calc/bitwise-calculator/): src/tools/calc/bitwise-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D104** (keep src/tools/calc/bmi-calculator/): src/tools/calc/bmi-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D105** (keep src/tools/calc/body-fat-calculator/): src/tools/calc/body-fat-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D106** (keep src/tools/calc/calorie-calculator/): src/tools/calc/calorie-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D107** (keep src/tools/calc/cooking-converter/): src/tools/calc/cooking-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D108** (keep src/tools/calc/countdown-timer/): src/tools/calc/countdown-timer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D109** (keep src/tools/calc/date-difference-calculator/): src/tools/calc/date-difference-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D110** (keep src/tools/calc/date-format-converter/): src/tools/calc/date-format-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D111** (keep src/tools/calc/day-of-week-finder/): src/tools/calc/day-of-week-finder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D112** (keep src/tools/calc/dice-roller/): src/tools/calc/dice-roller/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D113** (keep src/tools/calc/dpi-print-size-calculator/): src/tools/calc/dpi-print-size-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D114** (keep src/tools/calc/due-date-calculator/): src/tools/calc/due-date-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D115** (keep src/tools/calc/duration-calculator/): src/tools/calc/duration-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D116** (keep src/tools/calc/electricity-cost-calculator/): src/tools/calc/electricity-cost-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D117** (keep src/tools/calc/event-countdown/): src/tools/calc/event-countdown/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D118** (keep src/tools/calc/exponent-root-calculator/): src/tools/calc/exponent-root-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D119** (keep src/tools/calc/factorial-calculator/): src/tools/calc/factorial-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D120** (keep src/tools/calc/final-grade-calculator/): src/tools/calc/final-grade-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D121** (keep src/tools/calc/fraction-calculator/): src/tools/calc/fraction-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D122** (keep src/tools/calc/fuel-cost-calculator/): src/tools/calc/fuel-cost-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D123** (keep src/tools/calc/gcd-lcm-calculator/): src/tools/calc/gcd-lcm-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D124** (keep src/tools/calc/gpa-calculator/): src/tools/calc/gpa-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D125** (keep src/tools/calc/linear-equation-solver/): src/tools/calc/linear-equation-solver/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D126** (keep src/tools/calc/logarithm-calculator/): src/tools/calc/logarithm-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D127** (keep src/tools/calc/matrix-calculator/): src/tools/calc/matrix-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D128** (keep src/tools/calc/modulo-calculator/): src/tools/calc/modulo-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D129** (keep src/tools/calc/number-base-converter/): src/tools/calc/number-base-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D130** (keep src/tools/calc/number-to-words/): src/tools/calc/number-to-words/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D131** (keep src/tools/calc/ohms-law/): src/tools/calc/ohms-law/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D132** (keep src/tools/calc/percentage-calculator/): src/tools/calc/percentage-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D133** (keep src/tools/calc/permutation-combination/): src/tools/calc/permutation-combination/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D134** (keep src/tools/calc/pomodoro-timer/): src/tools/calc/pomodoro-timer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D135** (keep src/tools/calc/prime-checker/): src/tools/calc/prime-checker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D136** (keep src/tools/calc/printable-calendar/): src/tools/calc/printable-calendar/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D137** (keep src/tools/calc/probability-calculator/): src/tools/calc/probability-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D138** (keep src/tools/calc/proportion-calculator/): src/tools/calc/proportion-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D139** (keep src/tools/calc/quadratic-equation-solver/): src/tools/calc/quadratic-equation-solver/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D140** (keep src/tools/calc/random-name-generator/): src/tools/calc/random-name-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D141** (keep src/tools/calc/random-number-generator/): src/tools/calc/random-number-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D142** (keep src/tools/calc/random-picker/): src/tools/calc/random-picker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D143** (keep src/tools/calc/random-team-generator/): src/tools/calc/random-team-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D144** (keep src/tools/calc/ratio-calculator/): src/tools/calc/ratio-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D145** (keep src/tools/calc/relative-time-calculator/): src/tools/calc/relative-time-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D146** (keep src/tools/calc/resistor-color-code/): src/tools/calc/resistor-color-code/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D147** (keep src/tools/calc/resolution-calculator/): src/tools/calc/resolution-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D148** (keep src/tools/calc/roman-numeral-converter/): src/tools/calc/roman-numeral-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D149** (keep src/tools/calc/rounding-calculator/): src/tools/calc/rounding-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D150** (keep src/tools/calc/running-pace-calculator/): src/tools/calc/running-pace-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D151** (keep src/tools/calc/scientific-calculator-pro/): src/tools/calc/scientific-calculator-pro/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D152** (keep src/tools/calc/scientific-calculator/): src/tools/calc/scientific-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D153** (keep src/tools/calc/scientific-notation/): src/tools/calc/scientific-notation/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D154** (keep src/tools/calc/shape-area-volume/): src/tools/calc/shape-area-volume/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D155** (keep src/tools/calc/shoe-size-converter/): src/tools/calc/shoe-size-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D156** (keep src/tools/calc/significant-figures/): src/tools/calc/significant-figures/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D157** (keep src/tools/calc/sleep-calculator/): src/tools/calc/sleep-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D158** (keep src/tools/calc/speed-distance-time/): src/tools/calc/speed-distance-time/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D159** (keep src/tools/calc/stopwatch/): src/tools/calc/stopwatch/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D160** (keep src/tools/calc/time-calculator/): src/tools/calc/time-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D161** (keep src/tools/calc/time-card-calculator/): src/tools/calc/time-card-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D162** (keep src/tools/calc/time-zone-converter/): src/tools/calc/time-zone-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D163** (keep src/tools/calc/timestamp-converter/): src/tools/calc/timestamp-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D164** (keep src/tools/calc/todays-date/): src/tools/calc/todays-date/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D165** (keep src/tools/calc/triangle-calculator/): src/tools/calc/triangle-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D166** (keep src/tools/calc/unit-converter/): src/tools/calc/unit-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D167** (keep src/tools/calc/unit-price-comparison/): src/tools/calc/unit-price-comparison/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D168** (keep src/tools/calc/week-number/): src/tools/calc/week-number/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D169** (keep src/tools/calc/working-days-calculator/): src/tools/calc/working-days-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D170** (keep src/tools/calc/world-clock/): src/tools/calc/world-clock/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D171** (keep src/tools/code/ai-token-counter/): src/tools/code/ai-token-counter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D172** (keep src/tools/code/ascii-table/): src/tools/code/ascii-table/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D173** (keep src/tools/code/base32-codec/): src/tools/code/base32-codec/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D174** (keep src/tools/code/base58-base85-codec/): src/tools/code/base58-base85-codec/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D175** (keep src/tools/code/base64/): src/tools/code/base64/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D176** (keep src/tools/code/browser-info/): src/tools/code/browser-info/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D177** (keep src/tools/code/chmod-calculator/): src/tools/code/chmod-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D178** (keep src/tools/code/code-to-image/): src/tools/code/code-to-image/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D179** (keep src/tools/code/common-ports-reference/): src/tools/code/common-ports-reference/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D180** (keep src/tools/code/conventional-commit-builder/): src/tools/code/conventional-commit-builder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D181** (keep src/tools/code/cron-expression-helper/): src/tools/code/cron-expression-helper/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D182** (keep src/tools/code/css-formatter/): src/tools/code/css-formatter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D183** (keep src/tools/code/css-playground/): src/tools/code/css-playground/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D184** (keep src/tools/code/css-specificity-calculator/): src/tools/code/css-specificity-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D185** (keep src/tools/code/curl-converter/): src/tools/code/curl-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D186** (keep src/tools/code/curl-generator/): src/tools/code/curl-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D187** (keep src/tools/code/diff-checker/): src/tools/code/diff-checker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D188** (keep src/tools/code/docker-run-to-compose/): src/tools/code/docker-run-to-compose/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D189** (keep src/tools/code/fetch-code-generator/): src/tools/code/fetch-code-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D190** (keep src/tools/code/git-branch-name-generator/): src/tools/code/git-branch-name-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D191** (keep src/tools/code/git-command-reference/): src/tools/code/git-command-reference/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D192** (keep src/tools/code/github-url-parser/): src/tools/code/github-url-parser/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D193** (keep src/tools/code/gitignore-generator/): src/tools/code/gitignore-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D194** (keep src/tools/code/graphql-formatter/): src/tools/code/graphql-formatter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D195** (keep src/tools/code/html-entity-encoder/): src/tools/code/html-entity-encoder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D196** (keep src/tools/code/html-formatter/): src/tools/code/html-formatter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D197** (keep src/tools/code/html-table-generator/): src/tools/code/html-table-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D198** (keep src/tools/code/html-to-jsx/): src/tools/code/html-to-jsx/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D199** (keep src/tools/code/html-validator/): src/tools/code/html-validator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D200** (keep src/tools/code/http-headers-reference/): src/tools/code/http-headers-reference/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D201** (keep src/tools/code/http-status-codes/): src/tools/code/http-status-codes/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D202** (keep src/tools/code/ip-address-converter/): src/tools/code/ip-address-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D203** (keep src/tools/code/ip-range-to-cidr/): src/tools/code/ip-range-to-cidr/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D204** (keep src/tools/code/ipv6-calculator/): src/tools/code/ipv6-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D205** (keep src/tools/code/javascript-formatter/): src/tools/code/javascript-formatter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D206** (keep src/tools/code/javascript-minifier/): src/tools/code/javascript-minifier/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D207** (keep src/tools/code/json-formatter/): src/tools/code/json-formatter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D208** (keep src/tools/code/json-to-typescript/): src/tools/code/json-to-typescript/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D209** (keep src/tools/code/jwt-decoder/): src/tools/code/jwt-decoder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D210** (keep src/tools/code/keyboard-event-inspector/): src/tools/code/keyboard-event-inspector/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D211** (keep src/tools/code/nanoid-generator/): src/tools/code/nanoid-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D212** (keep src/tools/code/punycode-converter/): src/tools/code/punycode-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D213** (keep src/tools/code/query-string-builder/): src/tools/code/query-string-builder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D214** (keep src/tools/code/query-string-parser/): src/tools/code/query-string-parser/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D215** (keep src/tools/code/random-ip-mac-generator/): src/tools/code/random-ip-mac-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D216** (keep src/tools/code/readme-generator/): src/tools/code/readme-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D217** (keep src/tools/code/redirect-rule-generator/): src/tools/code/redirect-rule-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D218** (keep src/tools/code/regex-escape/): src/tools/code/regex-escape/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D219** (keep src/tools/code/regex-explainer/): src/tools/code/regex-explainer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D220** (keep src/tools/code/regex-match-extractor/): src/tools/code/regex-match-extractor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D221** (keep src/tools/code/regex-pattern-library/): src/tools/code/regex-pattern-library/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D222** (keep src/tools/code/regex-splitter/): src/tools/code/regex-splitter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D223** (keep src/tools/code/regex-tester/): src/tools/code/regex-tester/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D224** (keep src/tools/code/semver-calculator/): src/tools/code/semver-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D225** (keep src/tools/code/sql-formatter/): src/tools/code/sql-formatter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D226** (keep src/tools/code/string-escaper/): src/tools/code/string-escaper/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D227** (keep src/tools/code/subnet-calculator/): src/tools/code/subnet-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D228** (keep src/tools/code/subnet-splitter/): src/tools/code/subnet-splitter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D229** (keep src/tools/code/text-to-hex/): src/tools/code/text-to-hex/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D230** (keep src/tools/code/tracking-link-cleaner/): src/tools/code/tracking-link-cleaner/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D231** (keep src/tools/code/typescript-to-javascript/): src/tools/code/typescript-to-javascript/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D232** (keep src/tools/code/unicode-character-inspector/): src/tools/code/unicode-character-inspector/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D233** (keep src/tools/code/unicode-code-points/): src/tools/code/unicode-code-points/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D234** (keep src/tools/code/unicode-escape-converter/): src/tools/code/unicode-escape-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D235** (keep src/tools/code/url-encoder/): src/tools/code/url-encoder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D236** (keep src/tools/code/url-parser/): src/tools/code/url-parser/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D237** (keep src/tools/code/user-agent-parser/): src/tools/code/user-agent-parser/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D238** (keep src/tools/code/utm-link-builder/): src/tools/code/utm-link-builder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D239** (keep src/tools/code/uuid-generator/): src/tools/code/uuid-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D240** (keep src/tools/data/average-calculator/): src/tools/data/average-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D241** (keep src/tools/data/csv-analyzer/): src/tools/data/csv-analyzer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D242** (keep src/tools/data/csv-cleaner/): src/tools/data/csv-cleaner/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D243** (keep src/tools/data/csv-delimiter-converter/): src/tools/data/csv-delimiter-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D244** (keep src/tools/data/csv-diff/): src/tools/data/csv-diff/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D245** (keep src/tools/data/csv-duplicate-rows/): src/tools/data/csv-duplicate-rows/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D246** (keep src/tools/data/csv-formatter/): src/tools/data/csv-formatter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D247** (keep src/tools/data/csv-join/): src/tools/data/csv-join/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D248** (keep src/tools/data/csv-json-converter/): src/tools/data/csv-json-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D249** (keep src/tools/data/csv-merge-columns/): src/tools/data/csv-merge-columns/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D250** (keep src/tools/data/csv-missing-values/): src/tools/data/csv-missing-values/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D251** (keep src/tools/data/csv-pivot-table/): src/tools/data/csv-pivot-table/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D252** (keep src/tools/data/csv-random-sample/): src/tools/data/csv-random-sample/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D253** (keep src/tools/data/csv-sort-filter/): src/tools/data/csv-sort-filter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D254** (keep src/tools/data/csv-split-column/): src/tools/data/csv-split-column/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D255** (keep src/tools/data/csv-splitter/): src/tools/data/csv-splitter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D256** (keep src/tools/data/csv-to-sql/): src/tools/data/csv-to-sql/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D257** (keep src/tools/data/csv-to-xlsx/): src/tools/data/csv-to-xlsx/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D258** (keep src/tools/data/csv-transpose/): src/tools/data/csv-transpose/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D259** (keep src/tools/data/csv-validator/): src/tools/data/csv-validator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D260** (keep src/tools/data/dotenv-ini-converter/): src/tools/data/dotenv-ini-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D261** (keep src/tools/data/excel-viewer/): src/tools/data/excel-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D262** (keep src/tools/data/frequency-counter/): src/tools/data/frequency-counter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D263** (keep src/tools/data/geojson-viewer/): src/tools/data/geojson-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D264** (keep src/tools/data/gpx-kml-geojson-converter/): src/tools/data/gpx-kml-geojson-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D265** (keep src/tools/data/html-table-to-csv/): src/tools/data/html-table-to-csv/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D266** (keep src/tools/data/json-diff/): src/tools/data/json-diff/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D267** (keep src/tools/data/json-flatten/): src/tools/data/json-flatten/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D268** (keep src/tools/data/json-minifier/): src/tools/data/json-minifier/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D269** (keep src/tools/data/json-schema-generator/): src/tools/data/json-schema-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D270** (keep src/tools/data/json-sort-keys/): src/tools/data/json-sort-keys/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D271** (keep src/tools/data/json-string-escape/): src/tools/data/json-string-escape/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D272** (keep src/tools/data/json-to-sql/): src/tools/data/json-to-sql/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D273** (keep src/tools/data/json-to-xml/): src/tools/data/json-to-xml/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D274** (keep src/tools/data/json-validator/): src/tools/data/json-validator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D275** (keep src/tools/data/json5-to-json/): src/tools/data/json5-to-json/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D276** (keep src/tools/data/jsonpath-tester/): src/tools/data/jsonpath-tester/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D277** (keep src/tools/data/linear-regression-calculator/): src/tools/data/linear-regression-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D278** (keep src/tools/data/mock-data-generator/): src/tools/data/mock-data-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D279** (keep src/tools/data/ndjson-converter/): src/tools/data/ndjson-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D280** (keep src/tools/data/normal-distribution-calculator/): src/tools/data/normal-distribution-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D281** (keep src/tools/data/parquet-viewer/): src/tools/data/parquet-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D282** (keep src/tools/data/percentile-calculator/): src/tools/data/percentile-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D283** (keep src/tools/data/sql-in-clause-generator/): src/tools/data/sql-in-clause-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D284** (keep src/tools/data/sql-insert-generator/): src/tools/data/sql-insert-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D285** (keep src/tools/data/standard-deviation-calculator/): src/tools/data/standard-deviation-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D286** (keep src/tools/data/statistics-calculator/): src/tools/data/statistics-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D287** (keep src/tools/data/table-format-converter/): src/tools/data/table-format-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D288** (keep src/tools/data/toml-json-converter/): src/tools/data/toml-json-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D289** (keep src/tools/data/weighted-average-calculator/): src/tools/data/weighted-average-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D290** (keep src/tools/data/xlsx-to-csv/): src/tools/data/xlsx-to-csv/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D291** (keep src/tools/data/xml-formatter/): src/tools/data/xml-formatter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D292** (keep src/tools/data/xml-to-json/): src/tools/data/xml-to-json/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D293** (keep src/tools/data/xml-validator/): src/tools/data/xml-validator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D294** (keep src/tools/data/xpath-tester/): src/tools/data/xpath-tester/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D295** (keep src/tools/data/yaml-json-converter/): src/tools/data/yaml-json-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D296** (keep src/tools/design/background-generator/): src/tools/design/background-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D297** (keep src/tools/design/border-radius-generator/): src/tools/design/border-radius-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D298** (keep src/tools/design/box-shadow-generator/): src/tools/design/box-shadow-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D299** (keep src/tools/design/clip-path-maker/): src/tools/design/clip-path-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D300** (keep src/tools/design/color-blindness-simulator/): src/tools/design/color-blindness-simulator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D301** (keep src/tools/design/color-converter/): src/tools/design/color-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D302** (keep src/tools/design/color-gamut-checker/): src/tools/design/color-gamut-checker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D303** (keep src/tools/design/color-mixer/): src/tools/design/color-mixer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D304** (keep src/tools/design/color-temperature-converter/): src/tools/design/color-temperature-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D305** (keep src/tools/design/contrast-checker/): src/tools/design/contrast-checker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D306** (keep src/tools/design/css-blob-generator/): src/tools/design/css-blob-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D307** (keep src/tools/design/css-button-generator/): src/tools/design/css-button-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D308** (keep src/tools/design/css-clamp-generator/): src/tools/design/css-clamp-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D309** (keep src/tools/design/css-filter-from-color/): src/tools/design/css-filter-from-color/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D310** (keep src/tools/design/css-gradient-generator/): src/tools/design/css-gradient-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D311** (keep src/tools/design/css-grid-generator/): src/tools/design/css-grid-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D312** (keep src/tools/design/css-keyframes-generator/): src/tools/design/css-keyframes-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D313** (keep src/tools/design/css-loader-generator/): src/tools/design/css-loader-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D314** (keep src/tools/design/css-noise-generator/): src/tools/design/css-noise-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D315** (keep src/tools/design/css-pattern-generator/): src/tools/design/css-pattern-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D316** (keep src/tools/design/css-triangle-generator/): src/tools/design/css-triangle-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D317** (keep src/tools/design/cubic-bezier-editor/): src/tools/design/cubic-bezier-editor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D318** (keep src/tools/design/dark-mode-palette-generator/): src/tools/design/dark-mode-palette-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D319** (keep src/tools/design/dashed-border-generator/): src/tools/design/dashed-border-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D320** (keep src/tools/design/flexbox-playground/): src/tools/design/flexbox-playground/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D321** (keep src/tools/design/font-pairing/): src/tools/design/font-pairing/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D322** (keep src/tools/design/font-preview/): src/tools/design/font-preview/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D323** (keep src/tools/design/glassmorphism-generator/): src/tools/design/glassmorphism-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D324** (keep src/tools/design/golden-ratio-calculator/): src/tools/design/golden-ratio-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D325** (keep src/tools/design/gradient-text-generator/): src/tools/design/gradient-text-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D326** (keep src/tools/design/grid-snap-calculator/): src/tools/design/grid-snap-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D327** (keep src/tools/design/mesh-gradient-generator/): src/tools/design/mesh-gradient-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D328** (keep src/tools/design/neo-brutalism-generator/): src/tools/design/neo-brutalism-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D329** (keep src/tools/design/neumorphism-generator/): src/tools/design/neumorphism-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D330** (keep src/tools/design/noise-texture-generator/): src/tools/design/noise-texture-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D331** (keep src/tools/design/palette-generator/): src/tools/design/palette-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D332** (keep src/tools/design/pattern-generator/): src/tools/design/pattern-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D333** (keep src/tools/design/pixel-art-editor/): src/tools/design/pixel-art-editor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D334** (keep src/tools/design/px-rem-em-converter/): src/tools/design/px-rem-em-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D335** (keep src/tools/design/random-color-generator/): src/tools/design/random-color-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D336** (keep src/tools/design/scrollbar-styler/): src/tools/design/scrollbar-styler/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D337** (keep src/tools/design/spacing-scale-generator/): src/tools/design/spacing-scale-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D338** (keep src/tools/design/svg-blob-generator/): src/tools/design/svg-blob-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D339** (keep src/tools/design/svg-inspector/): src/tools/design/svg-inspector/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D340** (keep src/tools/design/svg-optimizer/): src/tools/design/svg-optimizer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D341** (keep src/tools/design/svg-path-editor/): src/tools/design/svg-path-editor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D342** (keep src/tools/design/svg-sprite-builder/): src/tools/design/svg-sprite-builder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D343** (keep src/tools/design/svg-to-png/): src/tools/design/svg-to-png/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D344** (keep src/tools/design/svg-to-react-component/): src/tools/design/svg-to-react-component/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D345** (keep src/tools/design/svg-viewer/): src/tools/design/svg-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D346** (keep src/tools/design/svg-wave-generator/): src/tools/design/svg-wave-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D347** (keep src/tools/design/text-shadow-generator/): src/tools/design/text-shadow-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D348** (keep src/tools/design/type-scale-generator/): src/tools/design/type-scale-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D349** (keep src/tools/design/viewport-unit-calculator/): src/tools/design/viewport-unit-calculator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D350** (keep src/tools/files/apk-inspector/): src/tools/files/apk-inspector/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D351** (keep src/tools/files/batch-file-rename/): src/tools/files/batch-file-rename/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D352** (keep src/tools/files/batch-image-processor/): src/tools/files/batch-image-processor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D353** (keep src/tools/files/bom-remover/): src/tools/files/bom-remover/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D354** (keep src/tools/files/checksum-file-tool/): src/tools/files/checksum-file-tool/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D355** (keep src/tools/files/docx-viewer/): src/tools/files/docx-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D356** (keep src/tools/files/dummy-file-generator/): src/tools/files/dummy-file-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D357** (keep src/tools/files/duplicate-file-finder/): src/tools/files/duplicate-file-finder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D358** (keep src/tools/files/eml-viewer/): src/tools/files/eml-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D359** (keep src/tools/files/encrypted-zip-creator/): src/tools/files/encrypted-zip-creator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D360** (keep src/tools/files/file-compare/): src/tools/files/file-compare/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D361** (keep src/tools/files/file-inspector/): src/tools/files/file-inspector/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D362** (keep src/tools/files/file-splitter-joiner/): src/tools/files/file-splitter-joiner/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D363** (keep src/tools/files/folder-size-analyzer/): src/tools/files/folder-size-analyzer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D364** (keep src/tools/files/folder-tree-generator/): src/tools/files/folder-tree-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D365** (keep src/tools/files/gzip-tool/): src/tools/files/gzip-tool/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D366** (keep src/tools/files/hex-viewer/): src/tools/files/hex-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D367** (keep src/tools/files/ics-calendar-tool/): src/tools/files/ics-calendar-tool/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D368** (keep src/tools/files/line-ending-converter/): src/tools/files/line-ending-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D369** (keep src/tools/files/mime-type-lookup/): src/tools/files/mime-type-lookup/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D370** (keep src/tools/files/notebook-viewer/): src/tools/files/notebook-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D371** (keep src/tools/files/odt-viewer/): src/tools/files/odt-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D372** (keep src/tools/files/pe-elf-inspector/): src/tools/files/pe-elf-inspector/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D373** (keep src/tools/files/plist-viewer/): src/tools/files/plist-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D374** (keep src/tools/files/text-encoding-converter/): src/tools/files/text-encoding-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D375** (keep src/tools/files/torrent-file-inspector/): src/tools/files/torrent-file-inspector/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D376** (keep src/tools/files/vcf-contacts-converter/): src/tools/files/vcf-contacts-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D377** (keep src/tools/files/zip-browser/): src/tools/files/zip-browser/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D378** (keep src/tools/files/zip-extractor/): src/tools/files/zip-extractor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D379** (keep src/tools/files/zip-maker/): src/tools/files/zip-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D380** (keep src/tools/image/add-background-to-image/): src/tools/image/add-background-to-image/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D381** (keep src/tools/image/add-text-to-gif/): src/tools/image/add-text-to-gif/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D382** (keep src/tools/image/add-text-to-image/): src/tools/image/add-text-to-image/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D383** (keep src/tools/image/app-icon-generator/): src/tools/image/app-icon-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D384** (keep src/tools/image/auto-white-balance/): src/tools/image/auto-white-balance/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D385** (keep src/tools/image/base64-to-image/): src/tools/image/base64-to-image/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D386** (keep src/tools/image/batch-crop-to-ratio/): src/tools/image/batch-crop-to-ratio/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D387** (keep src/tools/image/batch-image-compressor/): src/tools/image/batch-image-compressor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D388** (keep src/tools/image/batch-image-rotate/): src/tools/image/batch-image-rotate/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D389** (keep src/tools/image/batch-image-transform/): src/tools/image/batch-image-transform/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D390** (keep src/tools/image/browser-mockup/): src/tools/image/browser-mockup/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D391** (keep src/tools/image/chroma-key-remover/): src/tools/image/chroma-key-remover/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D392** (keep src/tools/image/circle-crop/): src/tools/image/circle-crop/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D393** (keep src/tools/image/compress-image-to-size/): src/tools/image/compress-image-to-size/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D394** (keep src/tools/image/contact-sheet/): src/tools/image/contact-sheet/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D395** (keep src/tools/image/dominant-color-extractor/): src/tools/image/dominant-color-extractor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D396** (keep src/tools/image/exif-editor/): src/tools/image/exif-editor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D397** (keep src/tools/image/favicon-generator/): src/tools/image/favicon-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D398** (keep src/tools/image/gif-maker/): src/tools/image/gif-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D399** (keep src/tools/image/gif-resizer-optimizer/): src/tools/image/gif-resizer-optimizer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D400** (keep src/tools/image/gif-speed-changer/): src/tools/image/gif-speed-changer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D401** (keep src/tools/image/halftone-effect/): src/tools/image/halftone-effect/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D402** (keep src/tools/image/image-border-frame/): src/tools/image/image-border-frame/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D403** (keep src/tools/image/image-color-blindness-preview/): src/tools/image/image-color-blindness-preview/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D404** (keep src/tools/image/image-color-picker/): src/tools/image/image-color-picker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D405** (keep src/tools/image/image-combiner/): src/tools/image/image-combiner/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D406** (keep src/tools/image/image-compare/): src/tools/image/image-compare/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D407** (keep src/tools/image/image-compressor/): src/tools/image/image-compressor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D408** (keep src/tools/image/image-converter/): src/tools/image/image-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D409** (keep src/tools/image/image-cropper/): src/tools/image/image-cropper/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D410** (keep src/tools/image/image-denoise/): src/tools/image/image-denoise/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D411** (keep src/tools/image/image-dimensions/): src/tools/image/image-dimensions/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D412** (keep src/tools/image/image-dithering/): src/tools/image/image-dithering/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D413** (keep src/tools/image/image-dpi-changer/): src/tools/image/image-dpi-changer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D414** (keep src/tools/image/image-effects/): src/tools/image/image-effects/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D415** (keep src/tools/image/image-flipper/): src/tools/image/image-flipper/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D416** (keep src/tools/image/image-histogram/): src/tools/image/image-histogram/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D417** (keep src/tools/image/image-metadata-viewer/): src/tools/image/image-metadata-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D418** (keep src/tools/image/image-overlay/): src/tools/image/image-overlay/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D419** (keep src/tools/image/image-resizer/): src/tools/image/image-resizer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D420** (keep src/tools/image/image-rotator/): src/tools/image/image-rotator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D421** (keep src/tools/image/image-splitter/): src/tools/image/image-splitter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D422** (keep src/tools/image/image-to-ascii/): src/tools/image/image-to-ascii/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D423** (keep src/tools/image/image-to-base64/): src/tools/image/image-to-base64/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D424** (keep src/tools/image/image-to-ico/): src/tools/image/image-to-ico/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D425** (keep src/tools/image/image-to-svg-tracer/): src/tools/image/image-to-svg-tracer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D426** (keep src/tools/image/image-to-text/): src/tools/image/image-to-text/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D427** (keep src/tools/image/image-viewer/): src/tools/image/image-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D428** (keep src/tools/image/image-watermark/): src/tools/image/image-watermark/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D429** (keep src/tools/image/levels-curves-editor/): src/tools/image/levels-curves-editor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D430** (keep src/tools/image/lut-color-grading/): src/tools/image/lut-color-grading/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D431** (keep src/tools/image/meme-generator/): src/tools/image/meme-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D432** (keep src/tools/image/passport-photo-maker/): src/tools/image/passport-photo-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D433** (keep src/tools/image/photo-collage-maker/): src/tools/image/photo-collage-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D434** (keep src/tools/image/placeholder-image-generator/): src/tools/image/placeholder-image-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D435** (keep src/tools/image/polaroid-frame-maker/): src/tools/image/polaroid-frame-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D436** (keep src/tools/image/poster-splitter/): src/tools/image/poster-splitter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D437** (keep src/tools/image/remove-solid-background/): src/tools/image/remove-solid-background/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D438** (keep src/tools/image/replace-color/): src/tools/image/replace-color/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D439** (keep src/tools/image/rounded-corners/): src/tools/image/rounded-corners/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D440** (keep src/tools/image/screenshot-studio/): src/tools/image/screenshot-studio/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D441** (keep src/tools/image/signature-extractor/): src/tools/image/signature-extractor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D442** (keep src/tools/image/signature-generator/): src/tools/image/signature-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D443** (keep src/tools/image/sprite-sheet-generator/): src/tools/image/sprite-sheet-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D444** (keep src/tools/image/tiff-to-png/): src/tools/image/tiff-to-png/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D445** (keep src/tools/media/8d-audio-converter/): src/tools/media/8d-audio-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D446** (keep src/tools/media/add-text-to-video/): src/tools/media/add-text-to-video/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D447** (keep src/tools/media/audio-equalizer/): src/tools/media/audio-equalizer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D448** (keep src/tools/media/audio-fade/): src/tools/media/audio-fade/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D449** (keep src/tools/media/audio-inspector/): src/tools/media/audio-inspector/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D450** (keep src/tools/media/audio-joiner/): src/tools/media/audio-joiner/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D451** (keep src/tools/media/audio-mixer/): src/tools/media/audio-mixer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D452** (keep src/tools/media/audio-pitch-shifter/): src/tools/media/audio-pitch-shifter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D453** (keep src/tools/media/audio-spectrogram/): src/tools/media/audio-spectrogram/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D454** (keep src/tools/media/audio-speed-changer/): src/tools/media/audio-speed-changer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D455** (keep src/tools/media/audio-tag-editor/): src/tools/media/audio-tag-editor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D456** (keep src/tools/media/audio-tempo-changer/): src/tools/media/audio-tempo-changer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D457** (keep src/tools/media/audio-to-mp3/): src/tools/media/audio-to-mp3/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D458** (keep src/tools/media/audio-to-opus/): src/tools/media/audio-to-opus/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D459** (keep src/tools/media/audio-to-wav/): src/tools/media/audio-to-wav/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D460** (keep src/tools/media/audio-trimmer/): src/tools/media/audio-trimmer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D461** (keep src/tools/media/audio-volume/): src/tools/media/audio-volume/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D462** (keep src/tools/media/audio-waveform-image/): src/tools/media/audio-waveform-image/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D463** (keep src/tools/media/audiogram-video-maker/): src/tools/media/audiogram-video-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D464** (keep src/tools/media/bpm-detector/): src/tools/media/bpm-detector/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D465** (keep src/tools/media/compress-video/): src/tools/media/compress-video/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D466** (keep src/tools/media/crop-video/): src/tools/media/crop-video/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D467** (keep src/tools/media/drum-machine/): src/tools/media/drum-machine/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D468** (keep src/tools/media/dtmf-tone-generator/): src/tools/media/dtmf-tone-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D469** (keep src/tools/media/extract-audio-from-video/): src/tools/media/extract-audio-from-video/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D470** (keep src/tools/media/gif-frame-extractor/): src/tools/media/gif-frame-extractor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D471** (keep src/tools/media/guitar-tuner/): src/tools/media/guitar-tuner/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D472** (keep src/tools/media/hearing-test/): src/tools/media/hearing-test/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D473** (keep src/tools/media/images-to-video/): src/tools/media/images-to-video/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D474** (keep src/tools/media/loudness-meter/): src/tools/media/loudness-meter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D475** (keep src/tools/media/metronome/): src/tools/media/metronome/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D476** (keep src/tools/media/mic-camera-test/): src/tools/media/mic-camera-test/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D477** (keep src/tools/media/mute-video/): src/tools/media/mute-video/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D478** (keep src/tools/media/noise-generator/): src/tools/media/noise-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D479** (keep src/tools/media/normalize-audio/): src/tools/media/normalize-audio/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D480** (keep src/tools/media/remove-silence/): src/tools/media/remove-silence/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D481** (keep src/tools/media/resize-video/): src/tools/media/resize-video/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D482** (keep src/tools/media/reverse-audio/): src/tools/media/reverse-audio/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D483** (keep src/tools/media/ringtone-maker/): src/tools/media/ringtone-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D484** (keep src/tools/media/rotate-flip-video/): src/tools/media/rotate-flip-video/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D485** (keep src/tools/media/screen-recorder/): src/tools/media/screen-recorder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D486** (keep src/tools/media/slowed-reverb-maker/): src/tools/media/slowed-reverb-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D487** (keep src/tools/media/sound-level-meter/): src/tools/media/sound-level-meter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D488** (keep src/tools/media/speaker-test/): src/tools/media/speaker-test/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D489** (keep src/tools/media/stereo-mono-converter/): src/tools/media/stereo-mono-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D490** (keep src/tools/media/subtitle-converter/): src/tools/media/subtitle-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D491** (keep src/tools/media/subtitle-sync-shifter/): src/tools/media/subtitle-sync-shifter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D492** (keep src/tools/media/tap-tempo/): src/tools/media/tap-tempo/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D493** (keep src/tools/media/text-to-speech/): src/tools/media/text-to-speech/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D494** (keep src/tools/media/tone-generator/): src/tools/media/tone-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D495** (keep src/tools/media/trim-video/): src/tools/media/trim-video/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D496** (keep src/tools/media/video-converter/): src/tools/media/video-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D497** (keep src/tools/media/video-frame-extractor/): src/tools/media/video-frame-extractor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D498** (keep src/tools/media/video-looper/): src/tools/media/video-looper/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D499** (keep src/tools/media/video-merger/): src/tools/media/video-merger/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D500** (keep src/tools/media/video-metadata/): src/tools/media/video-metadata/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D501** (keep src/tools/media/video-speed-changer/): src/tools/media/video-speed-changer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D502** (keep src/tools/media/video-thumbnail-grid/): src/tools/media/video-thumbnail-grid/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D503** (keep src/tools/media/video-to-gif/): src/tools/media/video-to-gif/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D504** (keep src/tools/media/video-volume-booster/): src/tools/media/video-volume-booster/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D505** (keep src/tools/media/virtual-piano/): src/tools/media/virtual-piano/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D506** (keep src/tools/media/vocal-remover/): src/tools/media/vocal-remover/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D507** (keep src/tools/media/voice-changer/): src/tools/media/voice-changer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D508** (keep src/tools/media/voice-recorder/): src/tools/media/voice-recorder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D509** (keep src/tools/media/webcam-photo/): src/tools/media/webcam-photo/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D510** (keep src/tools/media/webcam-recorder/): src/tools/media/webcam-recorder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D511** (keep src/tools/pdf/add-image-to-pdf/): src/tools/pdf/add-image-to-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D512** (keep src/tools/pdf/add-pdf-margins/): src/tools/pdf/add-pdf-margins/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D513** (keep src/tools/pdf/add-pdf-page-numbers/): src/tools/pdf/add-pdf-page-numbers/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D514** (keep src/tools/pdf/combine-pdf-and-images/): src/tools/pdf/combine-pdf-and-images/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D515** (keep src/tools/pdf/compare-pdfs/): src/tools/pdf/compare-pdfs/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D516** (keep src/tools/pdf/compress-pdf-to-size/): src/tools/pdf/compress-pdf-to-size/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D517** (keep src/tools/pdf/compress-pdf/): src/tools/pdf/compress-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D518** (keep src/tools/pdf/crop-pdf/): src/tools/pdf/crop-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D519** (keep src/tools/pdf/delete-pdf-pages/): src/tools/pdf/delete-pdf-pages/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D520** (keep src/tools/pdf/docx-to-pdf/): src/tools/pdf/docx-to-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D521** (keep src/tools/pdf/duplicate-pdf-pages/): src/tools/pdf/duplicate-pdf-pages/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D522** (keep src/tools/pdf/excel-to-pdf/): src/tools/pdf/excel-to-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D523** (keep src/tools/pdf/extract-pdf-images/): src/tools/pdf/extract-pdf-images/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D524** (keep src/tools/pdf/extract-pdf-pages/): src/tools/pdf/extract-pdf-pages/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D525** (keep src/tools/pdf/fill-pdf-form/): src/tools/pdf/fill-pdf-form/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D526** (keep src/tools/pdf/grayscale-pdf/): src/tools/pdf/grayscale-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D527** (keep src/tools/pdf/images-to-pdf/): src/tools/pdf/images-to-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D528** (keep src/tools/pdf/insert-blank-pdf-pages/): src/tools/pdf/insert-blank-pdf-pages/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D529** (keep src/tools/pdf/interleave-pdf-scans/): src/tools/pdf/interleave-pdf-scans/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D530** (keep src/tools/pdf/invert-pdf-colors/): src/tools/pdf/invert-pdf-colors/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D531** (keep src/tools/pdf/merge-pdf/): src/tools/pdf/merge-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D532** (keep src/tools/pdf/ocr-pdf/): src/tools/pdf/ocr-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D533** (keep src/tools/pdf/pdf-accessibility-checker/): src/tools/pdf/pdf-accessibility-checker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D534** (keep src/tools/pdf/pdf-annotations-exporter/): src/tools/pdf/pdf-annotations-exporter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D535** (keep src/tools/pdf/pdf-attachment-extractor/): src/tools/pdf/pdf-attachment-extractor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D536** (keep src/tools/pdf/pdf-bates-numbering/): src/tools/pdf/pdf-bates-numbering/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D537** (keep src/tools/pdf/pdf-booklet/): src/tools/pdf/pdf-booklet/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D538** (keep src/tools/pdf/pdf-bookmarks-editor/): src/tools/pdf/pdf-bookmarks-editor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D539** (keep src/tools/pdf/pdf-date-stamp/): src/tools/pdf/pdf-date-stamp/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D540** (keep src/tools/pdf/pdf-editor/): src/tools/pdf/pdf-editor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D541** (keep src/tools/pdf/pdf-form-fields-inspector/): src/tools/pdf/pdf-form-fields-inspector/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D542** (keep src/tools/pdf/pdf-header-footer/): src/tools/pdf/pdf-header-footer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D543** (keep src/tools/pdf/pdf-letterhead-overlay/): src/tools/pdf/pdf-letterhead-overlay/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D544** (keep src/tools/pdf/pdf-link-extractor/): src/tools/pdf/pdf-link-extractor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D545** (keep src/tools/pdf/pdf-metadata-editor/): src/tools/pdf/pdf-metadata-editor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D546** (keep src/tools/pdf/pdf-n-up/): src/tools/pdf/pdf-n-up/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D547** (keep src/tools/pdf/pdf-page-counter/): src/tools/pdf/pdf-page-counter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D548** (keep src/tools/pdf/pdf-page-dimensions/): src/tools/pdf/pdf-page-dimensions/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D549** (keep src/tools/pdf/pdf-page-organizer/): src/tools/pdf/pdf-page-organizer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D550** (keep src/tools/pdf/pdf-scan-effect/): src/tools/pdf/pdf-scan-effect/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D551** (keep src/tools/pdf/pdf-size-analyzer/): src/tools/pdf/pdf-size-analyzer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D552** (keep src/tools/pdf/pdf-structure-inspector/): src/tools/pdf/pdf-structure-inspector/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D553** (keep src/tools/pdf/pdf-table-extractor/): src/tools/pdf/pdf-table-extractor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D554** (keep src/tools/pdf/pdf-to-docx/): src/tools/pdf/pdf-to-docx/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D555** (keep src/tools/pdf/pdf-to-epub/): src/tools/pdf/pdf-to-epub/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D556** (keep src/tools/pdf/pdf-to-html/): src/tools/pdf/pdf-to-html/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D557** (keep src/tools/pdf/pdf-to-images/): src/tools/pdf/pdf-to-images/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D558** (keep src/tools/pdf/pdf-to-long-image/): src/tools/pdf/pdf-to-long-image/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D559** (keep src/tools/pdf/pdf-to-markdown/): src/tools/pdf/pdf-to-markdown/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D560** (keep src/tools/pdf/pdf-to-pptx/): src/tools/pdf/pdf-to-pptx/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D561** (keep src/tools/pdf/pdf-to-text/): src/tools/pdf/pdf-to-text/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D562** (keep src/tools/pdf/pdf-to-webp/): src/tools/pdf/pdf-to-webp/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D563** (keep src/tools/pdf/pdf-word-counter/): src/tools/pdf/pdf-word-counter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D564** (keep src/tools/pdf/pptx-to-pdf/): src/tools/pdf/pptx-to-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D565** (keep src/tools/pdf/protect-pdf/): src/tools/pdf/protect-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D566** (keep src/tools/pdf/rasterize-pdf/): src/tools/pdf/rasterize-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D567** (keep src/tools/pdf/read-pdf-aloud/): src/tools/pdf/read-pdf-aloud/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D568** (keep src/tools/pdf/redact-pdf/): src/tools/pdf/redact-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D569** (keep src/tools/pdf/remove-blank-pdf-pages/): src/tools/pdf/remove-blank-pdf-pages/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D570** (keep src/tools/pdf/remove-pdf-metadata/): src/tools/pdf/remove-pdf-metadata/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D571** (keep src/tools/pdf/reorder-pdf-pages/): src/tools/pdf/reorder-pdf-pages/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D572** (keep src/tools/pdf/resize-pdf-pages/): src/tools/pdf/resize-pdf-pages/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D573** (keep src/tools/pdf/rotate-pdf/): src/tools/pdf/rotate-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D574** (keep src/tools/pdf/search-multiple-pdfs/): src/tools/pdf/search-multiple-pdfs/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D575** (keep src/tools/pdf/sign-pdf/): src/tools/pdf/sign-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D576** (keep src/tools/pdf/split-pdf-by-bookmarks/): src/tools/pdf/split-pdf-by-bookmarks/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D577** (keep src/tools/pdf/split-pdf-by-size/): src/tools/pdf/split-pdf-by-size/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D578** (keep src/tools/pdf/split-pdf-spreads/): src/tools/pdf/split-pdf-spreads/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D579** (keep src/tools/pdf/split-pdf/): src/tools/pdf/split-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D580** (keep src/tools/pdf/text-to-pdf/): src/tools/pdf/text-to-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D581** (keep src/tools/pdf/watermark-pdf/): src/tools/pdf/watermark-pdf/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D582** (keep src/tools/security/argon2-hash/): src/tools/security/argon2-hash/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D583** (keep src/tools/security/backup-codes-generator/): src/tools/security/backup-codes-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D584** (keep src/tools/security/bcrypt-generator/): src/tools/security/bcrypt-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D585** (keep src/tools/security/browser-fingerprint-viewer/): src/tools/security/browser-fingerprint-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D586** (keep src/tools/security/certificate-decoder/): src/tools/security/certificate-decoder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D587** (keep src/tools/security/crypto-recipe-workbench/): src/tools/security/crypto-recipe-workbench/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D588** (keep src/tools/security/csp-generator/): src/tools/security/csp-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D589** (keep src/tools/security/csr-generator/): src/tools/security/csr-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D590** (keep src/tools/security/email-header-analyzer/): src/tools/security/email-header-analyzer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D591** (keep src/tools/security/encrypt-file/): src/tools/security/encrypt-file/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D592** (keep src/tools/security/encrypt-text/): src/tools/security/encrypt-text/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D593** (keep src/tools/security/encrypted-share-link/): src/tools/security/encrypted-share-link/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D594** (keep src/tools/security/exif-remover/): src/tools/security/exif-remover/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D595** (keep src/tools/security/exif-viewer/): src/tools/security/exif-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D596** (keep src/tools/security/hash-generator/): src/tools/security/hash-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D597** (keep src/tools/security/hash-identifier/): src/tools/security/hash-identifier/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D598** (keep src/tools/security/homoglyph-detector/): src/tools/security/homoglyph-detector/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D599** (keep src/tools/security/image-steganography/): src/tools/security/image-steganography/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D600** (keep src/tools/security/jwk-pem-converter/): src/tools/security/jwk-pem-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D601** (keep src/tools/security/jwt-generator/): src/tools/security/jwt-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D602** (keep src/tools/security/key-pair-generator/): src/tools/security/key-pair-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D603** (keep src/tools/security/luhn-card-validator/): src/tools/security/luhn-card-validator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D604** (keep src/tools/security/office-metadata-remover/): src/tools/security/office-metadata-remover/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D605** (keep src/tools/security/passphrase-generator/): src/tools/security/passphrase-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D606** (keep src/tools/security/password-generator/): src/tools/security/password-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D607** (keep src/tools/security/password-strength-checker/): src/tools/security/password-strength-checker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D608** (keep src/tools/security/pem-der-converter/): src/tools/security/pem-der-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D609** (keep src/tools/security/pin-generator/): src/tools/security/pin-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D610** (keep src/tools/security/random-bytes-generator/): src/tools/security/random-bytes-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D611** (keep src/tools/security/random-string-generator/): src/tools/security/random-string-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D612** (keep src/tools/security/security-headers-analyzer/): src/tools/security/security-headers-analyzer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D613** (keep src/tools/security/ssh-key-fingerprint/): src/tools/security/ssh-key-fingerprint/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D614** (keep src/tools/security/suspicious-url-analyzer/): src/tools/security/suspicious-url-analyzer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D615** (keep src/tools/security/text-redactor/): src/tools/security/text-redactor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D616** (keep src/tools/security/totp-generator/): src/tools/security/totp-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D617** (keep src/tools/social/blank-character-copier/): src/tools/social/blank-character-copier/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D618** (keep src/tools/social/caption-formatter/): src/tools/social/caption-formatter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D619** (keep src/tools/social/email-subject-tester/): src/tools/social/email-subject-tester/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D620** (keep src/tools/social/emoji-picker/): src/tools/social/emoji-picker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D621** (keep src/tools/social/fancy-text-generator/): src/tools/social/fancy-text-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D622** (keep src/tools/social/fancy-to-plain-text/): src/tools/social/fancy-to-plain-text/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D623** (keep src/tools/social/hashtag-formatter/): src/tools/social/hashtag-formatter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D624** (keep src/tools/social/hashtag-suggester/): src/tools/social/hashtag-suggester/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D625** (keep src/tools/social/headline-analyzer/): src/tools/social/headline-analyzer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D626** (keep src/tools/social/keyword-density-checker/): src/tools/social/keyword-density-checker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D627** (keep src/tools/social/link-in-bio-builder/): src/tools/social/link-in-bio-builder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D628** (keep src/tools/social/meta-tag-generator/): src/tools/social/meta-tag-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D629** (keep src/tools/social/open-graph-preview/): src/tools/social/open-graph-preview/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D630** (keep src/tools/social/profile-picture-maker/): src/tools/social/profile-picture-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D631** (keep src/tools/social/qr-code-generator/): src/tools/social/qr-code-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D632** (keep src/tools/social/quote-card-maker/): src/tools/social/quote-card-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D633** (keep src/tools/social/robots-txt-generator/): src/tools/social/robots-txt-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D634** (keep src/tools/social/rss-feed-viewer/): src/tools/social/rss-feed-viewer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D635** (keep src/tools/social/schema-markup-generator/): src/tools/social/schema-markup-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D636** (keep src/tools/social/serp-snippet-preview/): src/tools/social/serp-snippet-preview/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D637** (keep src/tools/social/short-video-safe-zones/): src/tools/social/short-video-safe-zones/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D638** (keep src/tools/social/sitemap-xml-generator/): src/tools/social/sitemap-xml-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D639** (keep src/tools/social/social-character-counter/): src/tools/social/social-character-counter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D640** (keep src/tools/social/social-image-maker/): src/tools/social/social-image-maker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D641** (keep src/tools/social/social-image-resizer/): src/tools/social/social-image-resizer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D642** (keep src/tools/social/social-image-size-guide/): src/tools/social/social-image-size-guide/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D643** (keep src/tools/social/thread-splitter/): src/tools/social/thread-splitter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D644** (keep src/tools/social/youtube-chapters-formatter/): src/tools/social/youtube-chapters-formatter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D645** (keep src/tools/text/add-prefix-suffix/): src/tools/text/add-prefix-suffix/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D646** (keep src/tools/text/ascii-art-banner/): src/tools/text/ascii-art-banner/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D647** (keep src/tools/text/braille-translator/): src/tools/text/braille-translator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D648** (keep src/tools/text/case-converter/): src/tools/text/case-converter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D649** (keep src/tools/text/classical-ciphers/): src/tools/text/classical-ciphers/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D650** (keep src/tools/text/docx-to-markdown/): src/tools/text/docx-to-markdown/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D651** (keep src/tools/text/duplicate-word-finder/): src/tools/text/duplicate-word-finder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D652** (keep src/tools/text/email-list-cleaner/): src/tools/text/email-list-cleaner/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D653** (keep src/tools/text/epub-to-text/): src/tools/text/epub-to-text/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D654** (keep src/tools/text/extract-emails/): src/tools/text/extract-emails/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D655** (keep src/tools/text/find-and-replace/): src/tools/text/find-and-replace/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D656** (keep src/tools/text/html-to-markdown/): src/tools/text/html-to-markdown/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D657** (keep src/tools/text/join-split-lines/): src/tools/text/join-split-lines/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D658** (keep src/tools/text/letter-frequency/): src/tools/text/letter-frequency/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D659** (keep src/tools/text/line-numbers/): src/tools/text/line-numbers/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D660** (keep src/tools/text/lorem-ipsum-generator/): src/tools/text/lorem-ipsum-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D661** (keep src/tools/text/mail-merge/): src/tools/text/mail-merge/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D662** (keep src/tools/text/markdown-diff/): src/tools/text/markdown-diff/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D663** (keep src/tools/text/markdown-editor/): src/tools/text/markdown-editor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D664** (keep src/tools/text/markdown-formatter/): src/tools/text/markdown-formatter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D665** (keep src/tools/text/markdown-link-extractor/): src/tools/text/markdown-link-extractor/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D666** (keep src/tools/text/markdown-table-generator/): src/tools/text/markdown-table-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D667** (keep src/tools/text/markdown-to-html/): src/tools/text/markdown-to-html/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D668** (keep src/tools/text/markdown-toc-generator/): src/tools/text/markdown-toc-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D669** (keep src/tools/text/morse-code-translator/): src/tools/text/morse-code-translator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D670** (keep src/tools/text/nato-phonetic-alphabet/): src/tools/text/nato-phonetic-alphabet/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D671** (keep src/tools/text/palindrome-checker/): src/tools/text/palindrome-checker/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D672** (keep src/tools/text/remove-diacritics/): src/tools/text/remove-diacritics/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D673** (keep src/tools/text/repeated-phrase-finder/): src/tools/text/repeated-phrase-finder/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D674** (keep src/tools/text/reverse-text/): src/tools/text/reverse-text/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D675** (keep src/tools/text/rich-text-to-markdown/): src/tools/text/rich-text-to-markdown/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D676** (keep src/tools/text/rot13/): src/tools/text/rot13/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D677** (keep src/tools/text/slug-generator/): src/tools/text/slug-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D678** (keep src/tools/text/smart-quotes-to-straight/): src/tools/text/smart-quotes-to-straight/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D679** (keep src/tools/text/strip-html-tags/): src/tools/text/strip-html-tags/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D680** (keep src/tools/text/text-analyzer/): src/tools/text/text-analyzer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D681** (keep src/tools/text/text-cleaner/): src/tools/text/text-cleaner/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D682** (keep src/tools/text/text-diff/): src/tools/text/text-diff/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D683** (keep src/tools/text/text-repeater/): src/tools/text/text-repeater/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D684** (keep src/tools/text/transliterator/): src/tools/text/transliterator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D685** (keep src/tools/text/typing-speed-test/): src/tools/text/typing-speed-test/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D686** (keep src/tools/text/unicode-normalizer/): src/tools/text/unicode-normalizer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D687** (keep src/tools/text/whitespace-visualizer/): src/tools/text/whitespace-visualizer/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D688** (keep src/tools/text/word-cloud-generator/): src/tools/text/word-cloud-generator/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D689** (keep src/tools/text/word-counter/): src/tools/text/word-counter/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D690** (keep src/tools/text/word-wrap/): src/tools/text/word-wrap/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D691** (keep src/ui/): src/ui/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D692** (keep src/ui/image-formats/): src/ui/image-formats/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D693** (keep src/ui/pdf-pages/): src/ui/pdf-pages/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D694** (keep src/ui/pdf-stage/): src/ui/pdf-stage/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D695** (blocked scripts/): scripts/ is blocked: `vite` has no Rust equivalent. Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D696** (blocked src/lib/vendor/): src/lib/vendor/ is blocked: Uses dynamic code (eval, code built at runtime or computed imports). Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D697** (dependency vite): No crate does what vite does (used by 1 unit; Dev server or UI framework: keep in JS). Reimplement what the app uses, or drop the feature?

> Reimplement only the part the app uses, proved by its recorded cases

**D698** (dependency lucide-react): Which crate replaces lucide-react (used by 153 units)?

> Research it against primary sources into rust/research/lucide-react.md before porting what uses it

**D699** (dependency pdf-lib): Which crate replaces pdf-lib (used by 84 units)?

> Research it against primary sources into rust/research/pdf-lib.md before porting what uses it

**D700** (dependency fflate): Which crate replaces fflate (used by 31 units)?

> Research it against primary sources into rust/research/fflate.md before porting what uses it

**D701** (dependency @noble/hashes): Which crate replaces @noble/hashes (used by 10 units)?

> Research it against primary sources into rust/research/@noble-hashes.md before porting what uses it

**D702** (dependency xlsx): Which crate replaces xlsx (used by 6 units)?

> Research it against primary sources into rust/research/xlsx.md before porting what uses it

**D703** (dependency @pdf-lib/fontkit): Which crate replaces @pdf-lib/fontkit (used by 5 units)?

> Research it against primary sources into rust/research/@pdf-lib-fontkit.md before porting what uses it

**D704** (dependency culori): Which crate replaces culori (used by 5 units)?

> Research it against primary sources into rust/research/culori.md before porting what uses it

**D705** (dependency docx): Which crate replaces docx (used by 5 units)?

> Research it against primary sources into rust/research/docx.md before porting what uses it

**D706** (dependency pdfjs-dist): Which crate replaces pdfjs-dist (used by 5 units)?

> Research it against primary sources into rust/research/pdfjs-dist.md before porting what uses it

**D707** (dependency prettier): Which crate replaces prettier (used by 5 units)?

> Research it against primary sources into rust/research/prettier.md before porting what uses it

**D708** (dependency gifenc): Which crate replaces gifenc (used by 4 units)?

> Research it against primary sources into rust/research/gifenc.md before porting what uses it

**D709** (dependency @playwright/test): Which crate replaces @playwright/test (used by 3 units)?

> Research it against primary sources into rust/research/@playwright-test.md before porting what uses it

**D710** (dependency hash-wasm): Which crate replaces hash-wasm (used by 3 units)?

> Research it against primary sources into rust/research/hash-wasm.md before porting what uses it

**D711** (dependency mp4-muxer): Which crate replaces mp4-muxer (used by 3 units)?

> Research it against primary sources into rust/research/mp4-muxer.md before porting what uses it

**D712** (dependency bowser): Which crate replaces bowser (used by 2 units)?

> Research it against primary sources into rust/research/bowser.md before porting what uses it

**D713** (dependency csso): Which crate replaces csso (used by 2 units)?

> Research it against primary sources into rust/research/csso.md before porting what uses it

**D714** (dependency dompurify): Which crate replaces dompurify (used by 2 units)?

> Research it against primary sources into rust/research/dompurify.md before porting what uses it

**D715** (dependency exifr): Which crate replaces exifr (used by 2 units)?

> Research it against primary sources into rust/research/exifr.md before porting what uses it

**D716** (dependency mammoth): Which crate replaces mammoth (used by 2 units)?

> Research it against primary sources into rust/research/mammoth.md before porting what uses it

**D717** (dependency qrcode): Which crate replaces qrcode (used by 2 units)?

> Research it against primary sources into rust/research/qrcode.md before porting what uses it

**D718** (dependency svgo): Which crate replaces svgo (used by 2 units)?

> Research it against primary sources into rust/research/svgo.md before porting what uses it

**D719** (dependency terser): Which crate replaces terser (used by 2 units)?

> Research it against primary sources into rust/research/terser.md before porting what uses it

**D720** (dependency turndown): Which crate replaces turndown (used by 2 units)?

> Research it against primary sources into rust/research/turndown.md before porting what uses it

**D721** (dependency @kenjiuno/msgreader): Which crate replaces @kenjiuno/msgreader (used by 1 unit)?

> Research it against primary sources into rust/research/@kenjiuno-msgreader.md before porting what uses it

**D722** (dependency @neslinesli93/qpdf-wasm): Which crate replaces @neslinesli93/qpdf-wasm (used by 1 unit)?

> Research it against primary sources into rust/research/@neslinesli93-qpdf-wasm.md before porting what uses it

**D723** (dependency @noble/ciphers): Which crate replaces @noble/ciphers (used by 1 unit)?

> Research it against primary sources into rust/research/@noble-ciphers.md before porting what uses it

**D724** (dependency @sentry/browser): Which crate replaces @sentry/browser (used by 1 unit)?

> Research it against primary sources into rust/research/@sentry-browser.md before porting what uses it

**D725** (dependency @vercel/analytics): Which crate replaces @vercel/analytics (used by 1 unit)?

> Research it against primary sources into rust/research/@vercel-analytics.md before porting what uses it

**D726** (dependency @zip.js/zip.js): Which crate replaces @zip.js/zip.js (used by 1 unit)?

> Research it against primary sources into rust/research/@zip.js-zip.js.md before porting what uses it

**D727** (dependency @zxcvbn-ts/core): Which crate replaces @zxcvbn-ts/core (used by 1 unit)?

> Research it against primary sources into rust/research/@zxcvbn-ts-core.md before porting what uses it

**D728** (dependency @zxcvbn-ts/language-common): Which crate replaces @zxcvbn-ts/language-common (used by 1 unit)?

> Research it against primary sources into rust/research/@zxcvbn-ts-language-common.md before porting what uses it

**D729** (dependency @zxcvbn-ts/language-en): Which crate replaces @zxcvbn-ts/language-en (used by 1 unit)?

> Research it against primary sources into rust/research/@zxcvbn-ts-language-en.md before porting what uses it

**D730** (dependency asn1js): Which crate replaces asn1js (used by 1 unit)?

> Research it against primary sources into rust/research/asn1js.md before porting what uses it

**D731** (dependency browser-id3-writer): Which crate replaces browser-id3-writer (used by 1 unit)?

> Research it against primary sources into rust/research/browser-id3-writer.md before porting what uses it

**D732** (dependency comlink): Which crate replaces comlink (used by 1 unit)?

> Research it against primary sources into rust/research/comlink.md before porting what uses it

**D733** (dependency cron-parser): Which crate replaces cron-parser (used by 1 unit)?

> Research it against primary sources into rust/research/cron-parser.md before porting what uses it

**D734** (dependency cronstrue): Which crate replaces cronstrue (used by 1 unit)?

> Research it against primary sources into rust/research/cronstrue.md before porting what uses it

**D735** (dependency d3-cloud): Which crate replaces d3-cloud (used by 1 unit)?

> Research it against primary sources into rust/research/d3-cloud.md before porting what uses it

**D736** (dependency decimal.js): Which crate replaces decimal.js (used by 1 unit)?

> Research it against primary sources into rust/research/decimal.js.md before porting what uses it

**D737** (dependency docx-preview): Which crate replaces docx-preview (used by 1 unit)?

> Research it against primary sources into rust/research/docx-preview.md before porting what uses it

**D738** (dependency fast-png): Which crate replaces fast-png (used by 1 unit)?

> Research it against primary sources into rust/research/fast-png.md before porting what uses it

**D739** (dependency figlet): Which crate replaces figlet (used by 1 unit)?

> Research it against primary sources into rust/research/figlet.md before porting what uses it

**D740** (dependency geist): Which crate replaces geist (used by 1 unit)?

> Research it against primary sources into rust/research/geist.md before porting what uses it

**D741** (dependency highlight.js): Which crate replaces highlight.js (used by 1 unit)?

> Research it against primary sources into rust/research/highlight.js.md before porting what uses it

**D742** (dependency htmlhint): Which crate replaces htmlhint (used by 1 unit)?

> Research it against primary sources into rust/research/htmlhint.md before porting what uses it

**D743** (dependency hyparquet): Which crate replaces hyparquet (used by 1 unit)?

> Research it against primary sources into rust/research/hyparquet.md before porting what uses it

**D744** (dependency jsbarcode): Which crate replaces jsbarcode (used by 1 unit)?

> Research it against primary sources into rust/research/jsbarcode.md before porting what uses it

**D745** (dependency jsonpath-plus): Which crate replaces jsonpath-plus (used by 1 unit)?

> Research it against primary sources into rust/research/jsonpath-plus.md before porting what uses it

**D746** (dependency jsqr): Which crate replaces jsqr (used by 1 unit)?

> Research it against primary sources into rust/research/jsqr.md before porting what uses it

**D747** (dependency mathjs): Which crate replaces mathjs (used by 1 unit)?

> Research it against primary sources into rust/research/mathjs.md before porting what uses it

**D748** (dependency mp4box): Which crate replaces mp4box (used by 1 unit)?

> Research it against primary sources into rust/research/mp4box.md before porting what uses it

**D749** (dependency music-metadata): Which crate replaces music-metadata (used by 1 unit)?

> Research it against primary sources into rust/research/music-metadata.md before porting what uses it

**D750** (dependency next): Which crate replaces next (used by 1 unit)?

> Research it against primary sources into rust/research/next.md before porting what uses it

**D751** (dependency piexifjs): Which crate replaces piexifjs (used by 1 unit)?

> Research it against primary sources into rust/research/piexifjs.md before porting what uses it

**D752** (dependency pkijs): Which crate replaces pkijs (used by 1 unit)?

> Research it against primary sources into rust/research/pkijs.md before porting what uses it

**D753** (dependency postal-mime): Which crate replaces postal-mime (used by 1 unit)?

> Research it against primary sources into rust/research/postal-mime.md before porting what uses it

**D754** (dependency regexp-tree): Which crate replaces regexp-tree (used by 1 unit)?

> Research it against primary sources into rust/research/regexp-tree.md before porting what uses it

**D755** (dependency sql-formatter): Which crate replaces sql-formatter (used by 1 unit)?

> Research it against primary sources into rust/research/sql-formatter.md before porting what uses it

**D756** (dependency sucrase): Which crate replaces sucrase (used by 1 unit)?

> Research it against primary sources into rust/research/sucrase.md before porting what uses it

**D757** (dependency tesseract.js): Which crate replaces tesseract.js (used by 1 unit)?

> Research it against primary sources into rust/research/tesseract.js.md before porting what uses it

**D758** (dependency unicode-character-name): Which crate replaces unicode-character-name (used by 1 unit)?

> Research it against primary sources into rust/research/unicode-character-name.md before porting what uses it

**D759** (dependency unicode-character-properties): Which crate replaces unicode-character-properties (used by 1 unit)?

> Research it against primary sources into rust/research/unicode-character-properties.md before porting what uses it

**D760** (dependency unicode-emoji-json): Which crate replaces unicode-emoji-json (used by 1 unit)?

> Research it against primary sources into rust/research/unicode-emoji-json.md before porting what uses it

**D761** (dependency utif): Which crate replaces utif (used by 1 unit)?

> Research it against primary sources into rust/research/utif.md before porting what uses it

**D762** (dependency webm-muxer): Which crate replaces webm-muxer (used by 1 unit)?

> Research it against primary sources into rust/research/webm-muxer.md before porting what uses it

**D763** (dependency @codemirror/autocomplete): Which crate replaces @codemirror/autocomplete (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-autocomplete.md before porting what uses it

**D764** (dependency @codemirror/commands): Which crate replaces @codemirror/commands (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-commands.md before porting what uses it

**D765** (dependency @codemirror/lang-css): Which crate replaces @codemirror/lang-css (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-lang-css.md before porting what uses it

**D766** (dependency @codemirror/lang-html): Which crate replaces @codemirror/lang-html (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-lang-html.md before porting what uses it

**D767** (dependency @codemirror/lang-javascript): Which crate replaces @codemirror/lang-javascript (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-lang-javascript.md before porting what uses it

**D768** (dependency @codemirror/lang-json): Which crate replaces @codemirror/lang-json (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-lang-json.md before porting what uses it

**D769** (dependency @codemirror/lang-markdown): Which crate replaces @codemirror/lang-markdown (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-lang-markdown.md before porting what uses it

**D770** (dependency @codemirror/lang-sql): Which crate replaces @codemirror/lang-sql (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-lang-sql.md before porting what uses it

**D771** (dependency @codemirror/lang-xml): Which crate replaces @codemirror/lang-xml (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-lang-xml.md before porting what uses it

**D772** (dependency @codemirror/lang-yaml): Which crate replaces @codemirror/lang-yaml (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-lang-yaml.md before porting what uses it

**D773** (dependency @codemirror/language): Which crate replaces @codemirror/language (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-language.md before porting what uses it

**D774** (dependency @codemirror/lint): Which crate replaces @codemirror/lint (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-lint.md before porting what uses it

**D775** (dependency @codemirror/search): Which crate replaces @codemirror/search (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-search.md before porting what uses it

**D776** (dependency @codemirror/state): Which crate replaces @codemirror/state (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-state.md before porting what uses it

**D777** (dependency @codemirror/view): Which crate replaces @codemirror/view (declared, no unit imports it)?

> Research it against primary sources into rust/research/@codemirror-view.md before porting what uses it

**D778** (dependency @tesseract.js-data/eng): Which crate replaces @tesseract.js-data/eng (declared, no unit imports it)?

> Research it against primary sources into rust/research/@tesseract.js-data-eng.md before porting what uses it

**D779** (dependency @tmcw/togeojson): Which crate replaces @tmcw/togeojson (declared, no unit imports it)?

> Research it against primary sources into rust/research/@tmcw-togeojson.md before porting what uses it

**D780** (dependency codemirror): Which crate replaces codemirror (declared, no unit imports it)?

> Research it against primary sources into rust/research/codemirror.md before porting what uses it

**D781** (dependency libheif-js): Which crate replaces libheif-js (declared, no unit imports it)?

> Research it against primary sources into rust/research/libheif-js.md before porting what uses it

**D782** (dependency otpauth): Which crate replaces otpauth (declared, no unit imports it)?

> Research it against primary sources into rust/research/otpauth.md before porting what uses it

**D783** (dependency punycode): Which crate replaces punycode (declared, no unit imports it)?

> Research it against primary sources into rust/research/punycode.md before porting what uses it

**D784** (dependency react): Which crate replaces react (declared, no unit imports it)?

> Research it against primary sources into rust/research/react.md before porting what uses it

**D785** (dependency react-dom): Which crate replaces react-dom (declared, no unit imports it)?

> Research it against primary sources into rust/research/react-dom.md before porting what uses it

**D786** (dependency simple-statistics): Which crate replaces simple-statistics (declared, no unit imports it)?

> Research it against primary sources into rust/research/simple-statistics.md before porting what uses it

**D787** (dependency tesseract.js-core): Which crate replaces tesseract.js-core (declared, no unit imports it)?

> Research it against primary sources into rust/research/tesseract.js-core.md before porting what uses it

**D788** (dependency wasm-media-encoders): Which crate replaces wasm-media-encoders (declared, no unit imports it)?

> Research it against primary sources into rust/research/wasm-media-encoders.md before porting what uses it

**D789** (dependency marked): marked maps to pulldown-cmark, comrak only in part (used by 4 units; The HTML differs by flavour and plugins: compare on your own documents). Use it?

> Use pulldown-cmark, comrak, and record cases for the behavior it does not cover

**D790** (dependency fast-xml-parser): fast-xml-parser maps to quick-xml only in part (used by 3 units; The first two return JS objects; quick-xml is a pull parser, so the result shape is yours to build). Use it?

> Use quick-xml, and record cases for the behavior it does not cover

**D791** (dependency js-yaml): js-yaml maps to saphyr, serde_yaml_ng only in part (used by 3 units; Parsing is covered. No crate rewrites YAML while keeping comments and layout). Use it?

> Use saphyr, serde_yaml_ng, and record cases for the behavior it does not cover

**D792** (dependency graphql): graphql maps to async-graphql only in part (used by 1 unit; the schema carries; the resolvers are rewritten). Use it?

> Use async-graphql, and record cases for the behavior it does not cover

**D793** (dependency date-fns): date-fns maps to jiff only in part (declared, no unit imports it; Format tokens, lenient non-ISO parsing, locales and (moment, dayjs) mutability differ from jiff: port the calls you use and test them). Use it?

> Use jiff, and record cases for the behavior it does not cover

**D794** (tangled units): scripts/, scripts/licenses/ import each other (4950 lines). Port them as one piece?

> Yes: one piece in wave 1, no glue between its parts

**D795** (tangled units): src/lib/, src/strings/ import each other (7752 lines). Port them as one piece?

> Yes: one piece in wave 1, no glue between its parts


## DrVelu summary (2026-12-21, stop after plan)
Installed rust-anything 6.3.0. Analyze: 4215 files, 443455 lines, 982 test files, 814 UI files, 1015 units. Ready 278, caution 43, blocked 2, keep 692.
Waves: 0:19, 1:2 tangled, 2:255, 3:20, 4:130, 5:84, 6:496, 7:5, 8:4.
Blocked: scripts/ (vite no Rust equivalent), src/lib/vendor/ (dynamic eval/computed imports).
Keep: 692 UI units, mostly src/app tool pages. Full Rust needs UI replacement decision (Rust WASM framework vs static generator + minimal shell), not automatic.
Dependencies: vite fit none; 91 unknown incl pdf-lib (84 uses), lucide-react 153, fflate 31. Research crates before porting units that need them; do not hand-roll silently.
Security risks: 71 eval/innerHTML/fetch hits, file parsers pdf/docx/xlsx/heif/msg/parquet/zip, vendor WASM provenance, Sentry/Vercel analytics strip, supply chain 126 packages, third-party licences check.
First unit recommendation: src/engines/check-digits/ (priority 83, readiness 96, 69 lines, leaf, 1 test). Wait Velu approval plan + first unit. No port yet.

## Decision 2026-12-21 Velu
Full Rust WASM UI approved. Start unit src/engines/check-digits/ only, stop after gate, wait go-ahead.
