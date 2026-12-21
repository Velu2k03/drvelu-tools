# DrVelu Tools — Full Rust WASM Skeleton

Preview only. Not deployed. Live site untouched.

## Stack choice
Leptos CSR (chosen) vs Yew vs Dioxus:
- Leptos: fine-grained reactivity, no virtual DOM, smallest typical WASM bundle floor of the three, SSR/hydration path later if needed.
- Yew: virtual DOM, larger bundle floor, older momentum.
- Dioxus: cross-platform weight, mid bundle, React-like.
Static Cloudflare Pages: Leptos CSR + Trunk fits, no server.

Lazy per tool: skeleton is one shell bundle. Production plan: shell + tool registry JSON small, each tool is its own WASM module loaded only on its page (dynamic import), homepage never downloads 845 tools.

## Run
```
export PATH=$HOME/.cargo/bin:$PATH
trunk serve --port 18081
trunk build --release
```
Dist is static, Cloudflare Pages ready.

## SEO static shell note
CSR alone is weak for SEO. Production: prerender one static HTML shell per tool/category at build time (Rust generator) with title, description, canonical, OG, JSON-LD, sitemap, then hydrate/load WASM. Skeleton index.html carries homepage meta + CSP as the pattern.

## Security
- CSP in index.html: default-src self, script self + wasm-unsafe-eval only, object-src none, no eval, no inline script.
- File names rendered as Leptos text, escaped by default. No innerHTML.
- Files never upload. No analytics, no third-party scripts in skeleton.
- Add _headers on deploy: CSP, X-Content-Type-Options, Referrer-Policy, cache immutable hashed assets.

## Skeleton scope
Homepage, nav, search filter, 12 categories (counts from audit), drop zone UI with file-name detection, category page, tool page template, coffee/support footer, routing / /category/:slug /tool/:slug.
Tool logic waves come after preview approval, one unit at a time with rust-anything gate.

## Icons
Tabler Icons, MIT licence, filled variants where available, see LICENSES.md. Only used icons inlined as SVG paths in src/icons.rs, no icon font. Each category own colour tile, original DrVelu design.
