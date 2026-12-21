mod icons;
use icons::Icon;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::{use_location, use_params_map};
use leptos_router::path;
use wasm_bindgen::JsCast;

#[derive(Clone, Copy)]
struct Category {
    slug: &'static str,
    name: &'static str,
    icon: &'static str,
    color: &'static str,
    bg: &'static str,
    /// Accessible text colour (>= 4.5:1 on white/glass surfaces).
    text_color: &'static str,
    count: u32,
    blurb: &'static str,
}

#[derive(Clone, Copy)]
struct Tool {
    slug: &'static str,
    name: &'static str,
    cat: &'static str,
    icon: &'static str,
    blurb: &'static str,
    /// True for tools whose Rust unit is already complete and registered.
    in_wave: bool,
}

// 12 categories, counts from OpenJellyKit audit inventory (845 tool folders).
// Tile keeps Tabler colourful filled icon palette; text_color guarantees AA contrast on white glass.
const CATEGORIES: &[Category] = &[
    Category { slug: "pdf", name: "PDF", icon: "file-text", color: "#E11D48", bg: "#FFE4E6", text_color: "#BE123C", count: 91, blurb: "Merge, split, compress, convert" },
    Category { slug: "image", name: "Image", icon: "image", color: "#7C3AED", bg: "#EDE9FE", text_color: "#6D28D9", count: 118, blurb: "Convert, resize, compress, crop" },
    Category { slug: "media", name: "Media", icon: "clapperboard", color: "#EA580C", bg: "#FFEDD5", text_color: "#C2410C", count: 80, blurb: "Audio and video, in browser" },
    Category { slug: "code", name: "Code", icon: "code", color: "#2563EB", bg: "#DBEAFE", text_color: "#1D4ED8", count: 83, blurb: "Format, minify, encode, decode" },
    Category { slug: "data", name: "Data", icon: "database", color: "#0891B2", bg: "#CFFAFE", text_color: "#0E7490", count: 64, blurb: "CSV, JSON, XML, spreadsheets" },
    Category { slug: "text", name: "Text", icon: "type", color: "#DB2777", bg: "#FCE7F3", text_color: "#BE185D", count: 75, blurb: "Case, count, clean, compare" },
    Category { slug: "design", name: "Design", icon: "palette", color: "#C026D3", bg: "#FAE8FF", text_color: "#A21CAF", count: 57, blurb: "Color, favicon, thumbnail" },
    Category { slug: "calc", name: "Calculators", icon: "calculator", color: "#D97706", bg: "#FEF3C7", text_color: "#B45309", count: 89, blurb: "Math, date, unit, finance math" },
    Category { slug: "security", name: "Security", icon: "shield-check", color: "#4F46E5", bg: "#E0E7FF", text_color: "#4338CA", count: 43, blurb: "Hash, password, check digits" },
    Category { slug: "business", name: "Business", icon: "briefcase", color: "#92400E", bg: "#FEF3C7", text_color: "#92400E", count: 64, blurb: "Invoice, price, documents" },
    Category { slug: "social", name: "Social", icon: "megaphone", color: "#0284C7", bg: "#E0F2FE", text_color: "#0369A1", count: 48, blurb: "Hashtag, title, creator tools" },
    Category { slug: "files", name: "Files", icon: "folder-archive", color: "#CA8A04", bg: "#FEF9C3", text_color: "#854D0E", count: 33, blurb: "Archive, inspect, rename" },
];

// Registry includes finished Rust wave units (marked in_wave: true) alongside skeleton samples.
// Full registry is generated per wave; each tool WASM loads lazily on its route.
const TOOLS: &[Tool] = &[
    Tool { slug: "merge-pdf", name: "Merge PDF", cat: "pdf", icon: "layers", blurb: "Combine PDFs into one file", in_wave: false },
    Tool { slug: "pdf-to-png", name: "PDF to PNG", cat: "pdf", icon: "image-down", blurb: "Export every page as a PNG image", in_wave: false },
    Tool { slug: "image-converter", name: "Image Converter", cat: "image", icon: "image", blurb: "Convert JPG, PNG, WebP and more", in_wave: false },
    Tool { slug: "compress-image", name: "Compress Image", cat: "image", icon: "shrink", blurb: "Reduce image file size locally", in_wave: false },
    Tool { slug: "qr-code-generator", name: "QR Code Generator", cat: "design", icon: "qr-code", blurb: "Generate QR codes for links and text", in_wave: false },
    Tool { slug: "json-formatter", name: "JSON Formatter", cat: "code", icon: "code", blurb: "Pretty print and validate JSON", in_wave: false },
    Tool { slug: "csv-to-json", name: "CSV to JSON", cat: "data", icon: "file-spreadsheet", blurb: "Convert spreadsheet rows to JSON", in_wave: false },
    Tool { slug: "check-digits", name: "Check Digits", cat: "security", icon: "badge-check", blurb: "Validate card and ID check digits", in_wave: true },
    Tool { slug: "hex-dump", name: "Hex Dump", cat: "files", icon: "code", blurb: "Inspect raw file bytes in hex and ASCII", in_wave: true },
    Tool { slug: "byte-order-mark", name: "Byte Order Mark", cat: "files", icon: "file-text", blurb: "Detect and strip UTF BOM markers", in_wave: true },
    Tool { slug: "paper-size", name: "Paper Size", cat: "calc", icon: "calculator", blurb: "Compare ISO A, B, C and US sheet sizes", in_wave: true },
    Tool { slug: "text-case", name: "Text Case", cat: "text", icon: "type", blurb: "Convert text between common letter cases", in_wave: true },
    Tool { slug: "invoice-generator", name: "Invoice Generator", cat: "business", icon: "receipt", blurb: "Build a printable invoice in browser", in_wave: false },
];

fn cat_of(slug: &str) -> &'static Category {
    CATEGORIES.iter().find(|c| c.slug == slug).unwrap_or(&CATEGORIES[0])
}

fn format_bytes(bytes: f64) -> String {
    if bytes < 1024.0 {
        format!("{:.0} B", bytes)
    } else if bytes < 1024.0 * 1024.0 {
        format!("{:.1} KB", bytes / 1024.0)
    } else {
        format!("{:.2} MB", bytes / (1024.0 * 1024.0))
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

#[component]
fn NavLinks() -> impl IntoView {
    let location = use_location();
    let is_cat = move |slug: &str| location.pathname.get() == format!("/category/{slug}");
    let items: &[(&str, &str)] = &[
        ("pdf", "PDF"),
        ("image", "Image"),
        ("code", "Code"),
        ("data", "Data"),
        ("text", "Text"),
    ];
    view! {
        <nav aria-label="Categories">
            {items
                .iter()
                .map(|(slug, label)| {
                    let s = *slug;
                    view! {
                        <a
                            href=format!("/category/{s}")
                            aria-current=move || if is_cat(s) { Some("page") } else { None }
                        >
                            {*label}
                        </a>
                    }
                })
                .collect_view()}
        </nav>
    }
}

#[component]
fn App() -> impl IntoView {
    view! {
        <Router>
            <a class="skip-link" href="#main">"Skip to main content"</a>
            <header class="nav">
                <div class="nav-inner">
                    <a class="brand" href="/">
                        <img src="/logo.svg" alt="DrVelu logo" width="34" height="36"/>
                        <span>"DrVelu "<b>"TOOLS"</b></span>
                    </a>
                    <NavLinks/>
                    <a
                        class="coffee"
                        href="https://buymeacoffee.com/velu2k03a"
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        <Icon name="coffee"/>
                        "Buy me a coffee"
                    </a>
                </div>
            </header>
            <Routes fallback=|| view! {
                <main id="main">
                    <h1>"Page not found"</h1>
                    <p class="sub">"That route is not in this preview shell."</p>
                    <p style="margin-top:20px"><a class="btn-secondary" href="/">"Back to all tools"</a></p>
                </main>
            }>
                <Route path=path!("/") view=Home/>
                <Route path=path!("/category/:slug") view=CategoryPage/>
                <Route path=path!("/tool/:slug") view=ToolPage/>
            </Routes>
            <footer class="site-footer">
                <div class="footer-inner">
                    <span class="footer-brand">
                        <img src="/logo.svg" alt="" width="28" height="30"/>
                        "DrVelu Tools. Free forever, files never upload."
                    </span>
                    <div class="footer-links">
                        <a href="mailto:support@drvelu.com">"support@drvelu.com"</a>
                        <a
                            href="https://buymeacoffee.com/velu2k03a"
                            target="_blank"
                            rel="noopener noreferrer"
                        >
                            <Icon name="coffee"/>
                            "Donate a coffee"
                        </a>
                    </div>
                </div>
            </footer>
        </Router>
    }
}

#[component]
fn Tile(
    icon: &'static str,
    color: &'static str,
    bg: &'static str,
    #[prop(optional)] big: bool,
) -> impl IntoView {
    view! {
        <span
            class=if big { "tile big" } else { "tile" }
            style=format!("color:{color};background:{bg}")
            aria-hidden="true"
        >
            <Icon name=icon/>
        </span>
    }
}

#[component]
fn ToolCard(tool: &'static Tool) -> impl IntoView {
    let cat = cat_of(tool.cat);
    view! {
        <a class="card" href=format!("/tool/{}", tool.slug)>
            <div class="card-top">
                <Tile icon=tool.icon color=cat.color bg=cat.bg/>
                {tool.in_wave.then(|| view! { <span class="badge-status">"Rust unit"</span> })}
            </div>
            <span class="n" style=format!("color:{}", cat.text_color)>{tool.cat.to_uppercase()}</span>
            <h3>{tool.name}</h3>
            <p>{tool.blurb}</p>
        </a>
    }
}

#[component]
fn DropZone(#[prop(default = "file-input")] input_id: &'static str) -> impl IntoView {
    let (file_info, set_file_info) = signal(Option::<(String, String)>::None);
    let (over, set_over) = signal(false);

    // Security: file name is rendered as Leptos text, always escaped. No innerHTML, no eval.
    let set_from_files = move |files: web_sys::FileList| {
        if let Some(f) = files.get(0) {
            set_file_info.set(Some((f.name(), format_bytes(f.size()))));
        }
    };

    let on_drop = move |ev: ev::DragEvent| {
        ev.prevent_default();
        set_over.set(false);
        if let Some(dt) = ev.data_transfer() {
            if let Some(files) = dt.files() {
                set_from_files(files);
            }
        }
    };

    let on_pick = move |ev: ev::Event| {
        if let Some(target) = ev.target() {
            if let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() {
                if let Some(files) = input.files() {
                    set_from_files(files);
                }
                input.set_value("");
            }
        }
    };

    view! {
        <section
            class=move || {
                if over.get() {
                    "drop over"
                } else if file_info.get().is_some() {
                    "drop has-file"
                } else {
                    "drop"
                }
            }
            aria-label="Local file selector"
            on:dragover=move |ev| { ev.prevent_default(); set_over.set(true); }
            on:dragleave=move |_| set_over.set(false)
            on:drop=on_drop
        >
            <span class="drop-ic" aria-hidden="true"><Icon name="cloud-upload"/></span>
            <h2>
                {move || if over.get() { "Release to inspect locally" } else { "Drop a file here" }}
            </h2>
            <p>"Nothing uploads, ever. This preview reads only the file name and size in memory."</p>
            {move || {
                if let Some((name, size)) = file_info.get() {
                    view! {
                        <div class="file-meta" aria-live="polite">
                            <span>"Selected:"</span>
                            <span class="file">{name}</span>
                            <span class="file-size">{size}</span>
                        </div>
                        <div class="drop-actions">
                            <input
                                id=input_id
                                class="sr-only file-input"
                                type="file"
                                on:change=on_pick
                            />
                            <label class="btn" for=input_id>
                                <Icon name="file-up"/>
                                "Choose another file"
                            </label>
                            <button
                                type="button"
                                class="btn-secondary"
                                on:click=move |_| set_file_info.set(None)
                            >
                                "Clear"
                            </button>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="drop-actions">
                            <input
                                id=input_id
                                class="sr-only file-input"
                                type="file"
                                on:change=on_pick
                            />
                            <label class="btn" for=input_id>
                                <Icon name="file-up"/>
                                "Choose a file"
                            </label>
                        </div>
                    }.into_any()
                }
            }}
        </section>
    }
}

#[component]
fn Home() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let search_ref = NodeRef::<html::Input>::new();

    // Real Cmd+K / Ctrl+K shortcut to focus search; Escape clears/blurs.
    let key_handle = window_event_listener(ev::keydown, move |ev: web_sys::KeyboardEvent| {
        if (ev.meta_key() || ev.ctrl_key()) && ev.key().eq_ignore_ascii_case("k") {
            ev.prevent_default();
            if let Some(el) = search_ref.get() {
                let _ = el.focus();
            }
        } else if ev.key() == "Escape" {
            if let Some(el) = search_ref.get() {
                if !query.get_untracked().is_empty() {
                    set_query.set(String::new());
                }
                let _ = el.blur();
            }
        }
    });
    on_cleanup(move || key_handle.remove());

    let matched_tools = move || {
        let q = query.get().trim().to_lowercase();
        TOOLS
            .iter()
            .filter(|t| {
                q.is_empty()
                    || t.name.to_lowercase().contains(&q)
                    || t.blurb.to_lowercase().contains(&q)
                    || t.cat.to_lowercase().contains(&q)
                    || t.slug.to_lowercase().contains(&q)
            })
            .collect::<Vec<_>>()
    };

    view! {
        <main id="main">
            <section class="hero">
                <h1>"Drop a file. Get the job done. "<em>"Nothing uploads."</em></h1>
                <p class="sub">"845 local browser tools planned across PDF, image, media, code, data and text. Free forever, no sign up, running on your device."</p>
                <p class="trust">
                    <Icon name="shield-check"/>
                    "Files never leave this browser · Rust WASM"
                </p>
            </section>

            <div class="search" role="search">
                <label class="sr-only" for="tool-search">"Search tools"</label>
                <span class="search-ic" aria-hidden="true"><Icon name="search"/></span>
                <input
                    id="tool-search"
                    node_ref=search_ref
                    type="search"
                    placeholder="Search tools, try Hex Dump or PDF to PNG"
                    autocomplete="off"
                    prop:value=move || query.get()
                    on:input=move |ev| set_query.set(event_target_value(&ev))
                />
                {move || {
                    if !query.get().is_empty() {
                        view! {
                            <button
                                type="button"
                                class="search-clear"
                                aria-label="Clear search"
                                on:click=move |_| {
                                    set_query.set(String::new());
                                    if let Some(el) = search_ref.get() {
                                        let _ = el.focus();
                                    }
                                }
                            >
                                "Clear"
                            </button>
                        }.into_any()
                    } else {
                        view! { <kbd aria-hidden="true">"⌘ K"</kbd> }.into_any()
                    }
                }}
            </div>

            <div class="chips" aria-label="Quick tool links">
                <a class="chip" style="color:#BE123C" href="/tool/pdf-to-png"><Icon name="image-down"/><span>"PDF to PNG"</span></a>
                <a class="chip" style="color:#BE123C" href="/tool/merge-pdf"><Icon name="layers"/><span>"Merge PDF"</span></a>
                <a class="chip" style="color:#6D28D9" href="/tool/image-converter"><Icon name="image"/><span>"JPG to WebP"</span></a>
                <a class="chip" style="color:#A21CAF" href="/tool/qr-code-generator"><Icon name="qr-code"/><span>"QR code"</span></a>
                <a class="chip" style="color:#1D4ED8" href="/tool/json-formatter"><Icon name="code"/><span>"JSON formatter"</span></a>
                <a class="chip" style="color:#854D0E" href="/tool/hex-dump"><Icon name="code"/><span>"Hex dump"</span></a>
            </div>

            <dl class="stats" aria-label="Project overview">
                <div class="stat"><dt>"tools planned"</dt><dd>"845"</dd></div>
                <div class="stat"><dt>"uploads"</dt><dd>"0"</dd></div>
                <div class="stat"><dt>"sign ups"</dt><dd>"0"</dd></div>
                <div class="stat"><dt>"in browser"</dt><dd>"100%"</dd></div>
            </dl>

            <DropZone input_id="home-file-input"/>

            <div class="sec-head">
                <h2>"Categories"</h2>
                <p class="sec-meta">"12 categories · 845 planned"</p>
            </div>
            <div class="grid">
                {CATEGORIES
                    .iter()
                    .map(|c| view! {
                        <a class="card" href=format!("/category/{}", c.slug)>
                            <div class="card-top">
                                <Tile icon=c.icon color=c.color bg=c.bg/>
                            </div>
                            <h3>{c.name}</h3>
                            <p>{c.blurb}</p>
                            <span class="n" style=format!("color:{}", c.text_color)>{c.count}" tools"</span>
                        </a>
                    })
                    .collect_view()}
            </div>

            <div class="sec-head">
                <h2>"Tools"</h2>
                <p class="sec-meta" aria-live="polite">
                    {move || {
                        let count = matched_tools().len();
                        let total = TOOLS.len();
                        let q = query.get();
                        if q.trim().is_empty() {
                            format!("{total} in preview registry · 5 Rust units")
                        } else {
                            format!("{count} of {total} matching")
                        }
                    }}
                </p>
            </div>
            <div class="tools">
                {move || {
                    let list = matched_tools();
                    if list.is_empty() {
                        let q = query.get();
                        view! {
                            <div class="empty">
                                <p>{format!("No tools match “{}”.", q.trim())}</p>
                                <button
                                    type="button"
                                    class="btn-secondary"
                                    on:click=move |_| set_query.set(String::new())
                                >
                                    "Clear search"
                                </button>
                            </div>
                        }.into_any()
                    } else {
                        list.into_iter()
                            .map(|t| view! { <ToolCard tool=t/> })
                            .collect_view()
                            .into_any()
                    }
                }}
            </div>
        </main>
    }
}

#[component]
fn CategoryPage() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.read().get("slug").unwrap_or_default();
    let cat = move || CATEGORIES.iter().find(|c| c.slug == slug());
    view! {
        <main id="main">
            {move || match cat() {
                Some(c) => {
                    let cat_tools: Vec<_> = TOOLS.iter().filter(|t| t.cat == c.slug).collect();
                    let has_tools = !cat_tools.is_empty();
                    view! {
                        <nav class="crumb" aria-label="Breadcrumb">
                            <a href="/">"Home"</a>
                            <span class="crumb-sep" aria-hidden="true">"/"</span>
                            <span aria-current="page">{c.name}</span>
                        </nav>
                        <div class="page-head">
                            <Tile icon=c.icon color=c.color bg=c.bg big=true/>
                            <div class="page-head-body">
                                <h1>{c.name}</h1>
                                <p class="sub">{c.blurb}". "{c.count}" tools planned in this category, each loading only its own Rust WASM module."</p>
                            </div>
                        </div>
                        <DropZone input_id="cat-file-input"/>
                        <div class="sec-head">
                            <h2>"Tools"</h2>
                            <p class="sec-meta">{format!("{} in preview", cat_tools.len())}</p>
                        </div>
                        <div class="tools">
                            {if has_tools {
                                cat_tools
                                    .into_iter()
                                    .map(|t| view! { <ToolCard tool=t/> })
                                    .collect_view()
                                    .into_any()
                            } else {
                                view! {
                                    <div class="empty">
                                        <p>{format!("No {} tools are wired into this preview registry yet.", c.name)}</p>
                                        <a class="btn-secondary" href="/">"Back to all tools"</a>
                                    </div>
                                }.into_any()
                            }}
                        </div>
                    }.into_any()
                }
                None => view! {
                    <nav class="crumb" aria-label="Breadcrumb">
                        <a href="/">"Home"</a>
                        <span class="crumb-sep" aria-hidden="true">"/"</span>
                        <span aria-current="page">"Not found"</span>
                    </nav>
                    <h1>"Category not found"</h1>
                    <p class="sub">"Check the category link or return to the main index."</p>
                    <p style="margin-top:20px"><a class="btn-secondary" href="/">"Back to all tools"</a></p>
                }.into_any(),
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
        <main id="main">
            {move || match tool() {
                Some(t) => {
                    let c = cat_of(t.cat);
                    view! {
                        <nav class="crumb" aria-label="Breadcrumb">
                            <a href="/">"Home"</a>
                            <span class="crumb-sep" aria-hidden="true">"/"</span>
                            <a href=format!("/category/{}", c.slug)>{c.name}</a>
                            <span class="crumb-sep" aria-hidden="true">"/"</span>
                            <span aria-current="page">{t.name}</span>
                        </nav>
                        <div class="page-head">
                            <Tile icon=t.icon color=c.color bg=c.bg big=true/>
                            <div class="page-head-body">
                                <h1>{t.name}</h1>
                                <p class="sub">{t.blurb}". Free, private, in your browser."</p>
                                <div class="page-head-meta">
                                    <span class="trust" style="margin:0">
                                        <Icon name="shield-check"/>
                                        "Runs locally · no upload"
                                    </span>
                                    {t.in_wave.then(|| view! {
                                        <span class="badge-status">"Rust unit finished · WASM wiring next"</span>
                                    })}
                                </div>
                            </div>
                        </div>
                        <DropZone input_id="tool-file-input"/>
                        <section class="panel">
                            <h2>"How it works"</h2>
                            <ol class="steps">
                                <li><strong>"Drop or choose a file. "</strong>"It stays inside this browser tab."</li>
                                <li><strong>"Adjust options. "</strong>"Only this tool's small Rust WASM module loads on demand."</li>
                                <li><strong>"Download the result. "</strong>"No server round-trip, no account, no watermark."</li>
                            </ol>
                            <p>
                                {if t.in_wave {
                                    "Preview note: this Rust logic unit is complete. The drop zone reads file name and size only until its lazy WASM module is attached."
                                } else {
                                    "Preview note: shared tool template. The drop zone reads file name and size only until this tool's Rust WASM module is built."
                                }}
                            </p>
                            <div class="panel-actions">
                                <a
                                    class="btn-secondary"
                                    href="https://buymeacoffee.com/velu2k03a"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                >
                                    <Icon name="coffee"/>
                                    "Support with a coffee"
                                </a>
                                <a class="btn-secondary" href=format!("/category/{}", c.slug)>
                                    {format!("More {} tools", c.name)}
                                </a>
                            </div>
                        </section>
                    }.into_any()
                }
                None => view! {
                    <nav class="crumb" aria-label="Breadcrumb">
                        <a href="/">"Home"</a>
                        <span class="crumb-sep" aria-hidden="true">"/"</span>
                        <span aria-current="page">"Tool template"</span>
                    </nav>
                    <h1>"Tool template"</h1>
                    <p class="sub">"This slug is not in the preview registry yet. Every tool uses this same template, its own static SEO shell, and lazy WASM."</p>
                    <div style="margin-top:28px"><DropZone input_id="tpl-file-input"/></div>
                }.into_any(),
            }}
        </main>
    }
}
