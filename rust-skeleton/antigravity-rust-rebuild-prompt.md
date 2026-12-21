# Antigravity Prompt: DrVelu Tools Full Rust Rebuild

Copy paste into Antigravity (agy) in repo root. Model: highest available. One unit at a time, gate must pass.

## Mission
Rebuild DrVelu Tools fully in Rust, faster like a rocket.
Reference behaviour: OpenJellyKit MIT clone at ~/workspace/openjellykit-drvelu and jellykit.site drop-file UX.
Final brand only: DrVelu Tools, tools.drvelu.com, tight stethoscope D red V pulse logo, graphite #18181B vermilion #D93829 white glass, coffee https://buymeacoffee.com/velu2k03a, support@drvelu.com.
No Jellykit name/logo/assets in UI. Keep MIT notices for reused code.

## Method: rust-anything
Repo: https://github.com/erkamyaman/rust-anything MIT. Skill: rust-anything.
1. rust-anything analyze <clone> -o plan.md, present start_here, keep, blocked, dependency fit none/unknown. Stop, wait Velu approval plan + first unit.
2. Profile first for speed. Measure, do not guess.
3. Port ONE unit at a time: bridge, record original behaviour cases.jsonl, write src/port.rs only, build, diff N/N, bench original vs Rust, shadow, gate.
4. Done means gate passes: fmt, clippy -D warnings, tests, no unsafe without SAFETY, no unwrap/panic where original errors, diff all match.
5. Report each unit: files, gate, diff, bench numbers, risks. Wait go-ahead next unit.
6. Whole app: Rust front door, then lift standalone. Browser target: Rust WASM tool cores + Rust static generator, Cloudflare Pages CDN. UI shell minimal, tool logic Rust WASM.
7. Batch hot loops, all cores where browser allows. No slower port ships without saying so.

## Security audit gate, every unit
Skill: security-audit. Files never upload, zero server file handling.
Check: XSS in file names/text tools, zip slip, PDF parser DoS, image decompression bomb, regex ReDoS, CSV formula injection, SVG script injection, prototype pollution in JSON, path traversal in archives, memory exhaustion limits, CSP headers, no eval, no unsafe, dependency audit cargo audit, licences MIT/Apache/BSD only.
Candidate needs trust boundary + concrete result. Fix smallest source change + regression test.
Never send user files/data to random servers. CDN libraries pinned + SRI or self-hosted.

## Speed rocket rules
Static pages per tool SEO, precompressed brotli, WASM lazy load per tool only, no 800-tool bundle on homepage, search index small, images optimized, cache immutable assets, measure Lighthouse + bench before/after, publish numbers.
Target: homepage JS+WASM under 200KB gz, tool page loads only its WASM.

## Order
Wave 1: shell, search, drop detection, routing, theme.
Wave 2: text/data/dev tools pure Rust.
Wave 3: image tools WASM.
Wave 4: PDF tools WASM.
Wave 5: audio/video, calculators, rest. Each wave gate + security audit + bench.

## Hard rules
Ask Velu before limited credits/quota/reset, pay, deploy, push, external send.
Short report: doing, done, next, numbers.
