mod icons;
use icons::Icon;
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;
use leptos_router::hooks::use_params_map;

#[derive(Clone, Copy)]
struct Category { slug: &'static str, name: &'static str, icon: &'static str, color: &'static str, bg: &'static str, count: u32, blurb: &'static str }
#[derive(Clone, Copy)]
struct Tool { slug: &'static str, name: &'static str, cat: &'static str, icon: &'static str, blurb: &'static str }

// 12 categories, counts from OpenJellyKit audit inventory (845 tool folders).
const CATEGORIES: &[Category] = &[
    Category { slug: "pdf", name: "PDF", icon: "file-text", color: "#E11D48", bg: "#FFE4E6", count: 91, blurb: "Merge, split, compress, convert" },
    Category { slug: "image", name: "Image", icon: "image", color: "#7C3AED", bg: "#EDE9FE", count: 118, blurb: "Convert, resize, compress, crop" },
    Category { slug: "media", name: "Media", icon: "clapperboard", color: "#EA580C", bg: "#FFEDD5", count: 80, blurb: "Audio and video, in browser" },
    Category { slug: "code", name: "Code", icon: "code", color: "#2563EB", bg: "#DBEAFE", count: 83, blurb: "Format, minify, encode, decode" },
    Category { slug: "data", name: "Data", icon: "database", color: "#0891B2", bg: "#CFFAFE", count: 64, blurb: "CSV, JSON, XML, spreadsheets" },
    Category { slug: "text", name: "Text", icon: "type", color: "#DB2777", bg: "#FCE7F3", count: 75, blurb: "Case, count, clean, compare" },
    Category { slug: "design", name: "Design", icon: "palette", color: "#C026D3", bg: "#FAE8FF", count: 57, blurb: "Color, favicon, thumbnail" },
    Category { slug: "calc", name: "Calculators", icon: "calculator", color: "#D97706", bg: "#FEF3C7", count: 89, blurb: "Math, date, unit, finance math" },
    Category { slug: "security", name: "Security", icon: "shield-check", color: "#4F46E5", bg: "#E0E7FF", count: 43, blurb: "Hash, password, check digits" },
    Category { slug: "business", name: "Business", icon: "briefcase", color: "#92400E", bg: "#FEF3C7", count: 64, blurb: "Invoice, price, documents" },
    Category { slug: "social", name: "Social", icon: "megaphone", color: "#0284C7", bg: "#E0F2FE", count: 48, blurb: "Hashtag, title, creator tools" },
    Category { slug: "files", name: "Files", icon: "folder-archive", color: "#CA8A04", bg: "#FEF9C3", count: 33, blurb: "Archive, inspect, rename" },
];

// Skeleton sample tools. Full registry is generated per wave; each tool WASM loads lazily.
const TOOLS: &[Tool] = &[
    Tool { slug: "merge-pdf", name: "Merge PDF", cat: "pdf", icon: "layers", blurb: "Combine PDFs into one file" },
    Tool { slug: "pdf-to-png", name: "PDF to PNG", cat: "pdf", icon: "image-down", blurb: "Every page as a PNG image" },
    Tool { slug: "image-converter", name: "Image Converter", cat: "image", icon: "image", blurb: "JPG, PNG, WebP and more" },
    Tool { slug: "compress-image", name: "Compress Image", cat: "image", icon: "shrink", blurb: "Smaller file, same look" },
    Tool { slug: "qr-code-generator", name: "QR Code Generator", cat: "design", icon: "qr-code", blurb: "QR for links and text" },
    Tool { slug: "json-formatter", name: "JSON Formatter", cat: "code", icon: "code", blurb: "Pretty print and validate" },
    Tool { slug: "csv-to-json", name: "CSV to JSON", cat: "data", icon: "file-spreadsheet", blurb: "Spreadsheet rows to JSON" },
    Tool { slug: "check-digits", name: "Check Digits", cat: "security", icon: "badge-check", blurb: "Validate card and ID numbers" },
    Tool { slug: "invoice-generator", name: "Invoice Generator", cat: "business", icon: "receipt", blurb: "Clean invoice in minutes" },
];

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    view! {
        <Router>
            <header class="nav">
                <a class="brand" href="/"><img src="/logo.svg" alt="DrVelu logo"/><span>"DrVelu "<b>"TOOLS"</b></span></a>
                <nav>
                    <a href="/category/pdf">"PDF"</a>
                    <a href="/category/image">"Image"</a>
                    <a href="/category/code">"Code"</a>
                    <a href="/category/data">"Data"</a>
                    <a href="/category/text">"Text"</a>
                </nav>
                <a class="coffee" href="https://buymeacoffee.com/velu2k03a" target="_blank" rel="noopener noreferrer"><Icon name="coffee"/>" Buy me a coffee"</a>
            </header>
            <Routes fallback=|| view! { <main><h1>"Not found"</h1><p class="sub"><a href="/">"Back to tools"</a></p></main> }>
                <Route path=path!("/") view=Home/>
                <Route path=path!("/category/:slug") view=CategoryPage/>
                <Route path=path!("/tool/:slug") view=ToolPage/>
            </Routes>
            <footer>
                <img src="/logo.svg" alt=""/>
                <span>"DrVelu Tools. Free forever, files never upload."</span>
                <a href="mailto:support@drvelu.com">"support@drvelu.com"</a>
                <a href="https://buymeacoffee.com/velu2k03a" target="_blank" rel="noopener noreferrer"><Icon name="coffee"/>" Donate a coffee"</a>
            </footer>
        </Router>
    }
}

fn cat_of(slug:&str)->&'static Category{ CATEGORIES.iter().find(|c|c.slug==slug).unwrap_or(&CATEGORIES[0]) }
#[component]
fn Tile(icon:&'static str, color:&'static str, bg:&'static str, #[prop(optional)] big:bool)->impl IntoView{
 view!{ <span class=if big{"tile big"}else{"tile"} style=format!("color:{};background:{}",color,bg)><Icon name=icon/></span> }
}
#[component]
fn DropZone() -> impl IntoView {
    let (file_name, set_file_name) = signal(String::new());
    let (over, set_over) = signal(false);
    // Security: file name is rendered as Leptos text, always escaped. No innerHTML, no eval.
    let on_drop = move |ev: leptos::ev::DragEvent| {
        ev.prevent_default();
        set_over.set(false);
        if let Some(dt) = ev.data_transfer() {
            if let Some(files) = dt.files() {
                if let Some(f) = files.get(0) {
                    set_file_name.set(f.name());
                }
            }
        }
    };
    view! {
        <section class=move || if over.get() { "drop over" } else { "drop" }
            on:dragover=move |ev| { ev.prevent_default(); set_over.set(true); }
            on:dragleave=move |_| set_over.set(false)
            on:drop=on_drop>
            <span class="drop-ic"><Icon name="cloud-upload"/></span><h2>"Drop a file here"</h2>
            <p>"We detect the type and suggest the right tool. Nothing uploads, ever."</p>
            {move || {
                let n = file_name.get();
                if n.is_empty() {
                    view! { <p><span class="btn"><Icon name="file-up"/>" Choose a file"</span></p> }.into_any()
                } else {
                    view! { <p>"Got it: "<span class="file">{n}</span>" — pick a tool below."</p> }.into_any()
                }
            }}
        </section>
    }
}

#[component]
fn Home() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let results = move || {
        let q = query.get().to_lowercase();
        TOOLS.iter().filter(move |t| q.is_empty() || t.name.to_lowercase().contains(&q) || t.blurb.to_lowercase().contains(&q))
            .map(|t| view! {
                <a class="card" href=format!("/tool/{}", t.slug)>
                    <Tile icon=t.icon color=cat_of(t.cat).color bg=cat_of(t.cat).bg/>
                    <span class="n" style=format!("color:{}",cat_of(t.cat).color)>{t.cat.to_uppercase()}</span>
                    <h3>{t.name}</h3><p>{t.blurb}</p>
                </a>
            }).collect_view()
    };
    view! {
        <main>
            <span class="pill"><Icon name="shield-check"/>" Files never leave this browser · Rust WASM"</span>
            <h1>"Drop a file. Get the job done. "<em>"Nothing uploads."</em></h1>
            <p class="sub">"845 small tools for PDF, image, media, code, data and text. Free forever, no sign up, running locally on your device."</p>
            <div class="search">
                <span class="search-ic"><Icon name="search"/></span>
                <input type="search" placeholder="Search tools, try PDF to PNG"
                    on:input=move |ev| set_query.set(event_target_value(&ev))/>
                <kbd>"⌘ K"</kbd>
            </div>
            <div class="chips">
                <a class="chip" style="color:#E11D48" href="/tool/pdf-to-png"><Icon name="image-down"/><span style="color:var(--ink)">"PDF to PNG"</span></a>
                <a class="chip" style="color:#E11D48" href="/tool/merge-pdf"><Icon name="layers"/><span style="color:var(--ink)">"Merge PDF"</span></a>
                <a class="chip" style="color:#7C3AED" href="/tool/image-converter"><Icon name="image"/><span style="color:var(--ink)">"JPG to WebP"</span></a>
                <a class="chip" style="color:#C026D3" href="/tool/qr-code-generator"><Icon name="qr-code"/><span style="color:var(--ink)">"QR code"</span></a>
                <a class="chip" style="color:#2563EB" href="/tool/json-formatter"><Icon name="code"/><span style="color:var(--ink)">"JSON formatter"</span></a>
            </div>
            <div class="stats">
                <div class="stat"><strong>"845"</strong><span>"tools planned"</span></div>
                <div class="stat"><strong>"0"</strong><span>"uploads"</span></div>
                <div class="stat"><strong>"0"</strong><span>"sign ups"</span></div>
                <div class="stat"><strong>"100%"</strong><span>"in browser"</span></div>
            </div>
            <DropZone/>
            <h2 class="sec">"Categories"</h2>
            <div class="grid">
                {CATEGORIES.iter().map(|c| view! {
                    <a class="card" href=format!("/category/{}", c.slug)>
                        <Tile icon=c.icon color=c.color bg=c.bg/>
                        <h3>{c.name}</h3><p>{c.blurb}</p>
                        <p class="n" style=format!("color:{}",c.color)>{c.count}" tools"</p>
                    </a>
                }).collect_view()}
            </div>
            <h2 class="sec">"Popular tools"</h2>
            <div class="tools">{results}</div>
        </main>
    }
}

#[component]
fn CategoryPage() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.read().get("slug").unwrap_or_default();
    let cat = move || CATEGORIES.iter().find(|c| c.slug == slug());
    view! {
        <main>
            <p class="crumb"><a href="/">"Home"</a>" / Category"</p>
            {move || match cat() {
                Some(c) => view! {
                    <div>
                        <Tile icon=c.icon color=c.color bg=c.bg big=true/><h1>{c.name}</h1>
                        <p class="sub">{c.blurb}". "{c.count}" tools in this category, each loading only its own Rust WASM."</p>
                        <DropZone/>
                        <h2 class="sec">"Tools"</h2>
                        <div class="tools">
                            {TOOLS.iter().filter(|t| t.cat == c.slug).map(|t| view! {
                                <a class="card" href=format!("/tool/{}", t.slug)><Tile icon=t.icon color=c.color bg=c.bg/><h3>{t.name}</h3><p>{t.blurb}</p></a>
                            }).collect_view()}
                        </div>
                    </div>
                }.into_any(),
                None => view! { <h1>"Category not found"</h1> }.into_any(),
            }}
        </main>
    }
}

#[component]
fn ToolPage() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.read().get("slug").unwrap_or_default();
    let tool = move || TOOLS.iter().find(|t| t.slug == slug());
    view! {
        <main>
            <p class="crumb"><a href="/">"Home"</a>" / Tool"</p>
            {move || match tool() {
                Some(t) => view! {
                    <div>
                        <span class="pill"><Icon name="shield-check"/>" Runs locally · no upload"</span>
                        <Tile icon=t.icon color=cat_of(t.cat).color bg=cat_of(t.cat).bg big=true/><h1>{t.name}</h1>
                        <p class="sub">{t.blurb}". Free, private, in your browser."</p>
                        <DropZone/>
                        <section class="panel">
                            <h2>"How it works"</h2>
                            <p>"1. Drop your file. 2. Adjust options. 3. Download the result. The file never leaves this device, this tool loads only its own small Rust WASM module."</p>
                            <p><a class="btn" href="https://buymeacoffee.com/velu2k03a" target="_blank" rel="noopener noreferrer"><Icon name="coffee"/>" Support with a coffee"</a></p>
                        </section>
                    </div>
                }.into_any(),
                None => view! {
                    <div>
                        <h1>"Tool template"</h1>
                        <p class="sub">"This slug is not in the skeleton registry yet. Every real tool gets this same template, its own SEO page, and lazy WASM."</p>
                        <DropZone/>
                    </div>
                }.into_any(),
            }}
        </main>
    }
}
