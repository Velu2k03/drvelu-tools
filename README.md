# DrVelu Tools

Live: https://tools.drvelu.com
Free browser tools. Files never upload. 30 tools.
Donate: Buy Me a Coffee. Support: support@drvelu.com

## Edit in VS Code / Antigravity
Clone, open folder, edit:
- src/main.rs - Rust static generator + preview server, tool pages, SEO
- assets/app.js - tool logic in browser
- assets/style.css - graphite/vermilion/white glass theme
- brand/drvelu-logo-vector.svg - exact traced logo, 32KB

## Build / preview
cargo run --release
cargo run --release -- serve 18080
Open http://127.0.0.1:18080/

Config env at build: GA_ID, CF_ANALYTICS_TOKEN, BMC_URL

## Deploy Cloudflare Pages
Build dist/, upload dist zip to Pages project drvelu-tools, custom domain tools.drvelu.com.
See docs/deploy-cloudflare.md
