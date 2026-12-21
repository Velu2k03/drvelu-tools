// DrVelu Tools - Rust static site generator + preview server.
// Rust strictly: this binary generates the whole site (HTML/SEO/sitemap)
// and serves local preview. Tool logic runs in the browser (assets/app.js)
// so files never upload. Deploy target: Cloudflare Pages (static dist/).
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};

const SITE: &str = "https://tools.drvelu.com";
const EMAIL: &str = "support@drvelu.com";

struct Tool {
    slug: &'static str,
    name: &'static str,
    cat: &'static str,
    kind: &'static str, // ui kind for app.js
    desc: &'static str,
    accept: &'static str,
}

const TOOLS: &[Tool] = &[
    // PDF
    Tool{slug:"merge-pdf",name:"Merge PDF",cat:"PDF",kind:"pdf-merge",desc:"Combine multiple PDF files into one, free in your browser. No upload, no sign up.",accept:".pdf"},
    Tool{slug:"split-pdf",name:"Split PDF",cat:"PDF",kind:"pdf-split",desc:"Split a PDF into separate pages or extract a page range, free in your browser.",accept:".pdf"},
    Tool{slug:"compress-pdf",name:"Compress PDF",cat:"PDF",kind:"pdf-compress",desc:"Reduce PDF file size by re-encoding it in your browser. Free, no upload.",accept:".pdf"},
    Tool{slug:"pdf-to-png",name:"PDF to PNG",cat:"PDF",kind:"pdf-to-image",desc:"Convert PDF pages to PNG images at high quality, free in your browser.",accept:".pdf"},
    Tool{slug:"pdf-to-jpg",name:"PDF to JPG",cat:"PDF",kind:"pdf-to-image",desc:"Convert PDF pages to JPG images, free in your browser. No upload.",accept:".pdf"},
    Tool{slug:"images-to-pdf",name:"Images to PDF",cat:"PDF",kind:"images-to-pdf",desc:"Turn JPG and PNG images into one PDF file, free in your browser.",accept:"image/*"},
    Tool{slug:"rotate-pdf",name:"Rotate PDF",cat:"PDF",kind:"pdf-rotate",desc:"Rotate all pages of a PDF 90, 180 or 270 degrees, free in your browser.",accept:".pdf"},
    Tool{slug:"watermark-pdf",name:"Watermark PDF",cat:"PDF",kind:"pdf-watermark",desc:"Add a text watermark to every page of a PDF, free in your browser.",accept:".pdf"},
    // Image
    Tool{slug:"image-converter",name:"JPG PNG WebP Converter",cat:"Image",kind:"image-convert",desc:"Convert images between JPG, PNG and WebP, free in your browser. No upload.",accept:"image/*"},
    Tool{slug:"compress-image",name:"Compress Image",cat:"Image",kind:"image-compress",desc:"Compress JPG, PNG and WebP images with a quality slider, free in your browser.",accept:"image/*"},
    Tool{slug:"resize-image",name:"Resize Image",cat:"Image",kind:"image-resize",desc:"Resize an image to exact pixels or percent, free in your browser.",accept:"image/*"},
    Tool{slug:"crop-image",name:"Crop Image",cat:"Image",kind:"image-crop",desc:"Crop an image with preset ratios for social and product photos, free.",accept:"image/*"},
    Tool{slug:"favicon-generator",name:"Favicon Generator",cat:"Image",kind:"favicon",desc:"Make favicon PNG sizes 16, 32, 64 and 180 from any image, free.",accept:"image/*"},
    Tool{slug:"image-to-base64",name:"Image to Base64",cat:"Image",kind:"image-base64",desc:"Convert an image to a Base64 data URI for HTML and CSS, free.",accept:"image/*"},
    // Creator
    Tool{slug:"thumbnail-resizer",name:"Thumbnail Resizer",cat:"Creator",kind:"thumbnail",desc:"Resize images to YouTube 1280x720 and other thumbnail sizes, free.",accept:"image/*"},
    Tool{slug:"title-case",name:"Title Case Converter",cat:"Creator",kind:"title-case",desc:"Convert text to Title Case, sentence case, UPPER and lower, free.",accept:""},
    Tool{slug:"hashtag-generator",name:"Hashtag Generator",cat:"Creator",kind:"hashtag",desc:"Turn keywords into clean hashtags for posts and videos, free.",accept:""},
    Tool{slug:"qr-code-generator",name:"QR Code Generator",cat:"Creator",kind:"qr",desc:"Make a QR code for any link or text and download PNG, free.",accept:""},
    // Seller
    Tool{slug:"square-image",name:"Square Product Image",cat:"Seller",kind:"square",desc:"Make product images square 1080x1080 with clean padding, free.",accept:"image/*"},
    Tool{slug:"webp-pack",name:"WebP Pack Converter",cat:"Seller",kind:"webp-pack",desc:"Batch convert many product images to WebP in one ZIP, free.",accept:"image/*"},
    Tool{slug:"csv-cleaner",name:"CSV Cleaner",cat:"Seller",kind:"csv-clean",desc:"Clean CSV files: trim spaces, remove empty rows and duplicates, free.",accept:".csv,text/csv"},
    Tool{slug:"price-calculator",name:"Price Calculator",cat:"Seller",kind:"price",desc:"Calculate selling price from cost, fees, shipping and profit margin, free.",accept:""},
    Tool{slug:"invoice-generator",name:"Invoice Generator",cat:"Seller",kind:"invoice",desc:"Create a clean invoice and print or save as PDF, free in your browser.",accept:""},
    // Dev
    Tool{slug:"json-formatter",name:"JSON Formatter",cat:"Dev",kind:"json",desc:"Format, validate and minify JSON instantly, free in your browser.",accept:""},
    Tool{slug:"csv-to-json",name:"CSV to JSON",cat:"Dev",kind:"csv-json",desc:"Convert CSV data to JSON array instantly, free in your browser.",accept:""},
    Tool{slug:"base64",name:"Base64 Encode Decode",cat:"Dev",kind:"base64",desc:"Encode and decode Base64 text instantly, free in your browser.",accept:""},
    Tool{slug:"hash-generator",name:"Hash Generator",cat:"Dev",kind:"hash",desc:"Generate SHA-1, SHA-256, SHA-384 and SHA-512 hashes, free.",accept:""},
    Tool{slug:"uuid-generator",name:"UUID Generator",cat:"Dev",kind:"uuid",desc:"Generate random UUID v4 values in bulk, free in your browser.",accept:""},
    Tool{slug:"regex-tester",name:"Regex Tester",cat:"Dev",kind:"regex",desc:"Test regular expressions with live matches and groups, free.",accept:""},
    Tool{slug:"url-encode",name:"URL Encode Decode",cat:"Dev",kind:"url",desc:"Encode and decode URLs and query strings instantly, free.",accept:""},
];

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn analytics() -> String {
    let ga = std::env::var("GA_ID").unwrap_or_default();
    let cf = std::env::var("CF_ANALYTICS_TOKEN").unwrap_or_default();
    let mut out = String::new();
    if !ga.is_empty() {
        out += &format!("<script async src=\"https://www.googletagmanager.com/gtag/js?id={0}\"></script><script>window.dataLayer=window.dataLayer||[];function gtag(){{dataLayer.push(arguments)}}gtag('js',new Date());gtag('config','{0}');</script>", esc(&ga));
    } else {
        out += "<!-- Google Analytics: set GA_ID env at build time -->";
    }
    if !cf.is_empty() {
        out += &format!("<script defer src=\"https://static.cloudflareinsights.com/beacon.min.js\" data-cf-beacon='{{\"token\":\"{}\"}}'></script>", esc(&cf));
    } else {
        out += "<!-- Cloudflare Web Analytics: set CF_ANALYTICS_TOKEN env at build time -->";
    }
    out
}

fn bmc() -> String {
    std::env::var("BMC_URL").unwrap_or_else(|_| "https://www.buymeacoffee.com/".to_string())
}

fn head(title: &str, desc: &str, path: &str) -> String {
    format!(r#"<!DOCTYPE html><html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title}</title><meta name="description" content="{desc}">
<link rel="canonical" href="{SITE}{path}">
<meta property="og:title" content="{title}"><meta property="og:description" content="{desc}">
<meta property="og:type" content="website"><meta property="og:url" content="{SITE}{path}">
<meta property="og:image" content="{SITE}/logo.png">
<meta name="twitter:card" content="summary">
<link rel="icon" href="/favicon-32.png" sizes="32x32"><link rel="apple-touch-icon" href="/favicon-180.png">
<link rel="stylesheet" href="/style.css">{analytics}
</head>"#, title = esc(title), desc = esc(desc), path = path, analytics = analytics())
}

fn nav() -> String {
    format!(r#"<header class="nav"><a class="brand" href="/"><img src="/logo.svg" alt="DrVelu logo" width="58" height="44"><span>DrVelu <b>TOOLS</b></span></a>
<nav><a href="/#pdf">PDF</a><a href="/#image">Image</a><a href="/#creator">Creator</a><a href="/#seller">Seller</a><a href="/#dev">Dev</a></nav>
<a class="coffee" href="{}" target="_blank" rel="noopener">☕ Buy me a coffee</a></header>"#, esc(&bmc()))
}

fn footer() -> String {
    format!(r#"<footer><img src="/logo.svg" alt="" width="72" height="54">
<p><b>DrVelu Tools</b> — free browser tools. Files never upload, processing stays on your device.</p>
<p>Support: <a href="mailto:{EMAIL}">{EMAIL}</a> · <a href="{}" target="_blank" rel="noopener">Donate a coffee</a></p>
<p class="small">© DrVelu. Free forever, supported by donations.</p></footer>
<script src="/app.js" defer></script></body></html>"#, esc(&bmc()))
}

fn tool_card(t: &Tool) -> String {
    format!(r#"<a class="card tool" href="/{}/" data-name="{} {}"><span class="tag">{}</span><h3>{}</h3><p>{}</p><span class="go">Open tool →</span></a>"#,
        t.slug, esc(&t.name.to_lowercase()), esc(&t.cat.to_lowercase()), t.cat, esc(t.name), esc(t.desc))
}

fn homepage() -> String {
    let mut cats = String::new();
    for cat in ["PDF", "Image", "Creator", "Seller", "Dev"] {
        cats += &format!("<section id=\"{}\" class=\"cat\"><h2>{} tools</h2><div class=\"grid\">", cat.to_lowercase(), cat);
        for t in TOOLS.iter().filter(|t| t.cat == cat) { cats += &tool_card(t); }
        cats += "</div></section>";
    }
    format!(r#"{head}<body>{nav}
<main>
<section class="hero"><p class="pill">● Files never leave this browser</p>
<h1>Drop a file.<br>Get the job done.<br><span class="red">Nothing uploads.</span></h1>
<p class="sub">{} free tools for PDF, images, creators, sellers and developers. No sign up. No paywall. Supported by coffee donations.</p>
<input id="search" type="search" placeholder="Search tools…  try: merge pdf, resize, qr" aria-label="Search tools">
<div class="stats"><div><b>{}</b><span>free tools</span></div><div><b>0</b><span>uploads</span></div><div><b>0</b><span>sign-ups</span></div><div><b>100%</b><span>in browser</span></div></div>
</section>
{cats}
<section class="donate card"><h2>Free forever. Coffee keeps it alive.</h2>
<p>Every tool is free with no limits. If DrVelu Tools saved you time, donate a coffee.</p>
<a class="btn" href="{bmc}" target="_blank" rel="noopener">☕ Buy me a coffee</a></section>
</main>{footer}"#,
        TOOLS.len(), TOOLS.len(), head = head("DrVelu Tools — Free Browser Tools, No Upload",
            "30 free browser tools: merge PDF, convert images, QR codes, JSON, invoices and more. Files never upload, no sign up.", "/"),
        nav = nav(), footer = footer(), bmc = esc(&bmc()))
}

fn tool_page(t: &Tool) -> String {
    let title = format!("{} — Free Online, No Upload | DrVelu Tools", t.name);
    let related: String = TOOLS.iter().filter(|x| x.cat == t.cat && x.slug != t.slug).take(4).map(tool_card).collect();
    let jsonld = format!(r#"<script type="application/ld+json">{{"@context":"https://schema.org","@type":"WebApplication","name":"{}","url":"{}/{}/","applicationCategory":"UtilityApplication","operatingSystem":"Any","offers":{{"@type":"Offer","price":"0","priceCurrency":"USD"}},"description":"{}"}}</script>"#,
        esc(t.name), SITE, t.slug, esc(t.desc));
    format!(r#"{head}<body>{nav}{jsonld}
<main class="toolpage">
<p class="crumb"><a href="/">Home</a> / {} / {}</p>
<h1>{}</h1><p class="sub">{}</p>
<p class="pill">● Private: your file stays on this device</p>
<section class="card work" id="work" data-kind="{}" data-slug="{}">
<div class="drop" id="drop"><p><b>Drop file here</b> or click to choose</p><input type="file" id="file" accept="{}" multiple></div>
<div id="controls"></div>
<div id="out" aria-live="polite"></div>
</section>
<section class="seo"><h2>How to use {}</h2>
<ol><li>Add your file or paste your text above.</li><li>Pick your options. Everything runs in your browser.</li><li>Download the result. Nothing was uploaded to a server.</li></ol>
<h2>Is {} really free?</h2><p>Yes. No sign up, no watermark, no paywall. DrVelu Tools is supported by <a href="{bmc}" target="_blank" rel="noopener">coffee donations</a>.</p>
<h2>Are my files private?</h2><p>Yes. Processing happens on your device in this browser tab. Close the tab and the file is gone.</p>
<p>Need help? Email <a href="mailto:{EMAIL}">{EMAIL}</a>.</p></section>
<h2>More {} tools</h2><div class="grid">{related}</div>
</main>{footer}"#,
        t.cat, esc(t.name), esc(t.name), esc(t.desc), t.kind, t.slug, t.accept, esc(t.name), esc(t.name), t.cat,
        head = head(&title, t.desc, &format!("/{}/", t.slug)), nav = nav(), footer = footer(), bmc = esc(&bmc()))
}

fn build() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dist = root.join("dist");
    let _ = fs::remove_dir_all(&dist);
    fs::create_dir_all(&dist).unwrap();
    fs::write(dist.join("index.html"), homepage()).unwrap();
    for t in TOOLS {
        let d = dist.join(t.slug);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("index.html"), tool_page(t)).unwrap();
    }
    // assets
    for f in ["style.css", "app.js"] {
        fs::copy(root.join("assets").join(f), dist.join(f)).unwrap();
    }
    // logo: exact traced vector + png + favicons generated from source by build script
    fs::copy(root.join("brand/drvelu-logo-vector.svg"), dist.join("logo.svg")).unwrap();
    fs::copy(root.join("brand/drvelu-logo-trim.png"), dist.join("logo.png")).unwrap();
    for n in [16, 32, 64, 180] {
        let src = root.join(format!("brand/favicon-{}.png", n));
        if src.exists() { fs::copy(src, dist.join(format!("favicon-{}.png", n))).unwrap(); }
    }
    // SEO
    let mut sm = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n<url><loc>{}/</loc></url>\n", SITE);
    for t in TOOLS { sm += &format!("<url><loc>{}/{}/</loc></url>\n", SITE, t.slug); }
    sm += "</urlset>\n";
    fs::write(dist.join("sitemap.xml"), sm).unwrap();
    fs::write(dist.join("robots.txt"), format!("User-agent: *\nAllow: /\nSitemap: {}/sitemap.xml\n", SITE)).unwrap();
    println!("Built {} tools -> {}", TOOLS.len(), dist.display());
}

fn serve(port: u16) {
    let dist = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("dist");
    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap();
    println!("Preview: http://127.0.0.1:{}/  (Ctrl+C to stop)", port);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 4096];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let path = req.split_whitespace().nth(1).unwrap_or("/").split('?').next().unwrap_or("/").to_string();
            let mut file = dist.join(path.trim_start_matches('/'));
            if file.is_dir() { file = file.join("index.html"); }
            let (code, body, ctype) = match fs::read(&file) {
                Ok(b) => ("200 OK", b, mime(&file)),
                Err(_) => ("404 Not Found", b"Not found".to_vec(), "text/plain"),
            };
            let _ = write!(s, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", code, ctype, body.len());
            let _ = s.write_all(&body);
        }
    }
}

fn mime(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css",
        "js" => "text/javascript",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "xml" => "application/xml",
        "txt" => "text/plain",
        _ => "application/octet-stream",
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("serve") => { build(); serve(args.get(2).and_then(|s| s.parse().ok()).unwrap_or(8080)); }
        _ => build(),
    }
}
