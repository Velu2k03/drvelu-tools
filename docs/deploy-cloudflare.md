# Deploy tools.drvelu.com on Cloudflare Pages
1. Build: GA_ID=G-XXXX CF_ANALYTICS_TOKEN=xxxx BMC_URL=https://www.buymeacoffee.com/<handle> cargo run --release
2. Deploy dist/ to Cloudflare Pages project drvelu-tools (wrangler pages deploy dist, or dashboard upload).
3. Pages > Custom domains > tools.drvelu.com. Domain DNS must be in Cloudflare first.
4. Verify https, sitemap.xml, one PDF tool, one image tool.
Config placeholders: GA_ID, CF_ANALYTICS_TOKEN, BMC_URL env at build time. No IDs invented.
Support: support@drvelu.com
