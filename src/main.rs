//! Builds `index.html` from `data/dynasties.toml` and `templates/index.html`.
//!
//! Usage:
//!   cargo run --release            # rebuild index.html
//!   cargo run --release -- --check # fail if index.html is out of date (for CI)

use serde::Deserialize;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::{fs, process};

const DATA: &str = "data/dynasties.toml";
const TEMPLATE: &str = "templates/index.html";
const OUTPUT: &str = "index.html";
/// Assets whose URLs get a content hash, so browsers never run a stale copy.
const JS_ASSET: &str = "assets/main.js";
const FLAG_ASSET: &str = "assets/nepal-flag.svg";

/// Overview bar: drawn to scale between these years.
const SCALE_START: f64 = 400.0;
const SCALE_END: f64 = 2026.0;
/// (section id, label, start year, end year)
const SEGMENTS: &[(&str, &str, f64, f64)] = &[
    ("licchavi", "Licchavi", 400.0, 879.0),
    ("thakuri", "Thakuri", 879.0, 1200.0),
    ("malla", "Malla", 1200.0, 1769.0),
    ("shah", "Shah", 1769.0, 2008.0),
    ("republic", "Rep.", 2008.0, 2026.0),
];
const RANA: (f64, f64) = (1846.0, 1951.0);

#[derive(Deserialize)]
struct Data {
    dynasty: Vec<Dynasty>,
}

#[derive(Deserialize)]
struct Dynasty {
    id: String,
    name: String,
    name_ne: String,
    period_ad: String,
    period_bs: String,
    summary: String,
    #[serde(default)]
    recent_note: Option<String>,
    #[serde(default)]
    ruler: Vec<Ruler>,
}

#[derive(Deserialize)]
struct Ruler {
    reign_ad: String,
    reign_bs: String,
    name: String,
    name_ne: String,
    note: String,
    tag: Tag,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Tag {
    Founder,
    Key,
    Last,
    Legend,
}

impl Tag {
    fn class(self) -> &'static str {
        match self {
            Tag::Founder => "t-founder",
            Tag::Key => "t-key",
            Tag::Last => "t-last",
            Tag::Legend => "t-legend",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Tag::Founder => "Founder",
            Tag::Key => "Key ruler",
            Tag::Last => "Last ruler",
            Tag::Legend => "Legend",
        }
    }
}

/// Escape text for HTML content and attribute values.
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(c),
        }
    }
    out
}

/// Short, stable content hash (FNV-1a, 32-bit) for cache-busting asset URLs.
fn version_of(path: &str) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("reading {path}: {e} (run `npm run build` first?)"))?;
    let mut h: u32 = 0x811c_9dc5;
    for b in bytes {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    Ok(format!("{h:08x}"))
}

fn pct(a: f64, b: f64) -> String {
    format!("{:.2}%", (b - a) / (SCALE_END - SCALE_START) * 100.0)
}

/// Short label for the nav pills: "Mahishpal (Abhir) dynasty" -> "Mahishpal".
fn short_name(name: &str) -> String {
    let base = name.split(" (").next().unwrap_or(name);
    base.replace(" dynasty", "")
}

fn validate(data: &Data) -> Result<(), String> {
    let mut ids = HashSet::new();
    for d in &data.dynasty {
        if d.id.is_empty() || !d.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            return Err(format!("dynasty id {:?} must be lowercase letters, digits or '-'", d.id));
        }
        if !ids.insert(d.id.as_str()) {
            return Err(format!("duplicate dynasty id {:?}", d.id));
        }
        if d.ruler.is_empty() {
            return Err(format!("dynasty {:?} has no rulers", d.id));
        }
    }
    for (id, ..) in SEGMENTS {
        if !ids.contains(id) {
            return Err(format!("overview bar links to #{id}, but no dynasty has that id"));
        }
    }
    if !ids.contains("rana") {
        return Err("overview bar links to #rana, but no dynasty has that id".into());
    }
    Ok(())
}

fn render(data: &Data, template: &str, js_ver: &str, flag_ver: &str) -> String {
    let total: usize = data.dynasty.iter().map(|d| d.ruler.len()).sum();

    let mut toc = String::new();
    for (i, d) in data.dynasty.iter().enumerate() {
        let _ = writeln!(
            toc,
            r##"<tr><td>{}</td><td><a href="#{}">{}</a></td><td lang="ne">{}</td><td>{}</td><td>{}</td><td>{}</td></tr>"##,
            i + 1,
            esc(&d.id),
            esc(&d.name),
            esc(&d.name_ne),
            esc(&d.period_ad),
            esc(&d.period_bs),
            d.ruler.len()
        );
    }

    let mut nav = String::new();
    for d in &data.dynasty {
        let _ = writeln!(nav, r##"<li><a href="#{}">{}</a></li>"##, esc(&d.id), esc(&short_name(&d.name)));
    }

    let mut segs = String::new();
    for (id, label, a, b) in SEGMENTS {
        let _ = writeln!(
            segs,
            r##"<a class="seg seg-{id}" href="#{id}" style="width:{w}" title="{label} {a}–{b} AD"><span>{label}</span></a>"##,
            w = pct(*a, *b)
        );
    }

    let mut sections = Vec::new();
    for (i, d) in data.dynasty.iter().enumerate() {
        let mut cards = String::new();
        for (j, r) in d.ruler.iter().enumerate() {
            let cid = format!("{}-{}", d.id, j);
            let (cls, label) = (r.tag.class(), r.tag.label());
            let _ = write!(
                cards,
                r#"        <li>
          <article class="card {cls}">
            <input type="checkbox" class="learn" id="{cid}">
            <p class="year"><span class="ad">{ad}</span><span class="bs">BS {bs}</span></p>
            <h3>{name}</h3>
            <p class="np" lang="ne">{ne}</p>
            <p class="why">{note}</p>
            <div class="card-foot">
              <span class="tag {cls}">{label}</span>
              <label class="learn-btn" for="{cid}"><span class="todo">I've learned this</span><span class="done">Learned</span></label>
            </div>
          </article>
        </li>
"#,
                ad = esc(&r.reign_ad),
                bs = esc(&r.reign_bs),
                name = esc(&r.name),
                ne = esc(&r.name_ne),
                note = esc(&r.note),
            );
        }
        let recent = d
            .recent_note
            .as_deref()
            .map(|n| format!(r#" <span class="recent">{}</span>"#, esc(n)))
            .unwrap_or_default();
        sections.push(format!(
            r##"    <section class="dynasty" id="{id}">
      <header class="dyn-head">
        <span class="num">{num:02}</span>
        <div>
          <h2>{name}</h2>
          <p class="np" lang="ne">{ne}</p>
          <p class="range">{ad} · BS {bs}</p>
          <p class="summary">{summary}{recent}</p>
        </div>
      </header>
      <ol class="rulers">
{cards}      </ol>
      <p class="dyn-foot"><span class="dyn-count"></span> <a href="#contents">↑ Contents</a></p>
    </section>"##,
            id = esc(&d.id),
            num = i + 1,
            name = esc(&d.name),
            ne = esc(&d.name_ne),
            ad = esc(&d.period_ad),
            bs = esc(&d.period_bs),
            summary = esc(&d.summary),
        ));
    }

    template
        .replace("{{TOC}}", toc.trim_end())
        .replace("{{NAV}}", nav.trim_end())
        .replace("{{SEGS}}", segs.trim_end())
        .replace("{{RANA_LEFT}}", &pct(SCALE_START, RANA.0))
        .replace("{{RANA_W}}", &pct(RANA.0, RANA.1))
        .replace("{{SECTIONS}}", &sections.join("\n\n"))
        .replace("{{NDYN}}", &data.dynasty.len().to_string())
        .replace("{{NRULERS}}", &total.to_string())
        .replace("{{JS_VER}}", js_ver)
        .replace("{{FLAG_VER}}", flag_ver)
}

fn run() -> Result<(), String> {
    let check = std::env::args().any(|a| a == "--check");

    let raw = fs::read_to_string(DATA).map_err(|e| format!("reading {DATA}: {e}"))?;
    let data: Data = toml::from_str(&raw).map_err(|e| format!("{DATA}: {e}"))?;
    validate(&data)?;
    let template = fs::read_to_string(TEMPLATE).map_err(|e| format!("reading {TEMPLATE}: {e}"))?;

    let page = render(&data, &template, &version_of(JS_ASSET)?, &version_of(FLAG_ASSET)?);
    if let Some(pos) = page.find("{{") {
        let end = page[pos..].find("}}").map_or(pos + 20, |e| pos + e + 2);
        return Err(format!("unfilled placeholder in template: {}", &page[pos..end]));
    }

    let rulers: usize = data.dynasty.iter().map(|d| d.ruler.len()).sum();
    if check {
        let current = fs::read_to_string(OUTPUT).unwrap_or_default();
        if current != page {
            return Err(format!("{OUTPUT} is out of date. Run `cargo run --release` and commit the result."));
        }
        println!("{OUTPUT} is up to date ({} dynasties, {rulers} rulers)", data.dynasty.len());
    } else {
        fs::write(OUTPUT, &page).map_err(|e| format!("writing {OUTPUT}: {e}"))?;
        println!("Wrote {OUTPUT}: {} dynasties, {rulers} rulers", data.dynasty.len());
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        process::exit(1);
    }
}
