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
/// (section id, English label, Nepali label, start year, end year)
const SEGMENTS: &[(&str, &str, &str, f64, f64)] = &[
    ("licchavi", "Licchavi", "लिच्छवि", 400.0, 879.0),
    ("thakuri", "Thakuri", "ठकुरी", 879.0, 1200.0),
    ("malla", "Malla", "मल्ल", 1200.0, 1769.0),
    ("shah", "Shah", "शाह", 1769.0, 2008.0),
    ("republic", "Rep.", "गणतन्त्र", 2008.0, 2026.0),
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
    summary_ne: String,
    #[serde(default)]
    recent_note: Option<String>,
    #[serde(default)]
    recent_note_ne: Option<String>,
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
    note_ne: String,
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
    fn label_ne(self) -> &'static str {
        match self {
            Tag::Founder => "संस्थापक",
            Tag::Key => "प्रमुख शासक",
            Tag::Last => "अन्तिम शासक",
            Tag::Legend => "किंवदन्ती",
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

/// The same text in both languages. CSS shows the one that matches `<html lang>`.
fn bi(en: &str, ne: &str) -> String {
    format!(r#"<span data-l="en">{}</span><span data-l="ne">{}</span>"#, esc(en), esc(ne))
}

/// Western digits to Devanagari digits.
fn ne_digits(s: &str) -> String {
    s.chars()
        .map(|c| match c.to_digit(10) {
            Some(d) => char::from_u32(0x0966 + d).unwrap_or(c),
            None => c,
        })
        .collect()
}

/// Turn an English date label into Nepali:
/// "c. 464 – 505 AD" → "करिब ४६४ – ५०५ ई.", "c. 12th – 14th c. AD" → "करिब १२औं – १४औं शताब्दी",
/// "Before c. 300 AD" → "करिब ३०० ई. भन्दा अघि", "Until 1790s AD" → "१७९० को दशकसम्म".
fn date_ne(en: &str) -> String {
    let mut s = en.trim().to_string();
    if s == "Legendary" {
        return "किंवदन्ती".into();
    }
    let (mut before, mut until) = (false, false);
    if let Some(rest) = s.strip_prefix("Before ") {
        s = rest.to_string();
        before = true;
    }
    if let Some(rest) = s.strip_prefix("Until ") {
        s = rest.to_string();
        until = true;
    }
    // "1790s" -> "1790 को दशक"
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        if *c == 's' && i > 0 && chars[i - 1].is_ascii_digit() && chars.get(i + 1).map_or(true, |n| !n.is_alphanumeric()) {
            out.push_str(" को दशक");
        } else {
            out.push(*c);
        }
    }
    let mut s = out
        .replace("th c. AD", "औं शताब्दी")
        .replace("th c.", "औं शताब्दी")
        .replace("th", "औं")
        .replace("c. ", "करिब ")
        .replace("today", "हालसम्म")
        .replace("June ", "जुन ")
        .replace(" AD", " ई.");
    if s.ends_with("शताब्दी ई.") {
        s = s.trim_end_matches(" ई.").to_string();
    }
    let s = ne_digits(&s);
    if before {
        format!("{s} भन्दा अघि")
    } else if until {
        format!("{s}सम्म")
    } else {
        s
    }
}

/// "BS 457" in both languages.
fn bs_bi(bs: &str) -> String {
    if bs.trim() == "—" {
        return bi("BS —", "वि.सं. —");
    }
    bi(&format!("BS {bs}"), &format!("वि.सं. {}", date_ne(bs)))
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
        if d.summary_ne.trim().is_empty() {
            return Err(format!("dynasty {:?} needs summary_ne (Nepali summary)", d.id));
        }
        if d.recent_note.is_some() != d.recent_note_ne.is_some() {
            return Err(format!("dynasty {:?}: give recent_note and recent_note_ne together", d.id));
        }
        for r in &d.ruler {
            if r.note_ne.trim().is_empty() {
                return Err(format!("{:?} in {:?} needs note_ne (Nepali note)", r.name, d.id));
            }
        }
        if d.ruler.is_empty() {
            return Err(format!("dynasty {:?} has no rulers", d.id));
        }
    }
    for (id, ..) in SEGMENTS.iter().map(|s| (s.0, ())) {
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
            r##"<tr><td>{}</td><td><a href="#{}">{}</a></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>"##,
            bi(&(i + 1).to_string(), &ne_digits(&(i + 1).to_string())),
            esc(&d.id),
            bi(&d.name, &d.name_ne),
            bi(&d.name_ne, &d.name),
            bi(&d.period_ad, &date_ne(&d.period_ad)),
            bi(&d.period_bs, &date_ne(&d.period_bs)),
            bi(&d.ruler.len().to_string(), &ne_digits(&d.ruler.len().to_string()))
        );
    }

    let mut nav = String::new();
    for d in &data.dynasty {
        let ne_short = d.name_ne.trim_end_matches(" वंश");
        let _ = writeln!(nav, r##"<li><a href="#{}">{}</a></li>"##, esc(&d.id), bi(&short_name(&d.name), ne_short));
    }

    let mut segs = String::new();
    for (id, label, label_ne, a, b) in SEGMENTS {
        let _ = writeln!(
            segs,
            r##"<a class="seg seg-{id}" href="#{id}" style="width:{w}" title="{label} {a}–{b} AD"><span>{text}</span></a>"##,
            w = pct(*a, *b),
            text = bi(label, label_ne)
        );
    }

    let mut sections = Vec::new();
    for (i, d) in data.dynasty.iter().enumerate() {
        let mut cards = String::new();
        for (j, r) in d.ruler.iter().enumerate() {
            let cid = format!("{}-{}", d.id, j);
            let (cls, label) = (r.tag.class(), bi(r.tag.label(), r.tag.label_ne()));
            let _ = write!(
                cards,
                r#"        <li>
          <article class="card {cls}">
            <input type="checkbox" class="learn" id="{cid}">
            <p class="year"><span class="ad">{ad}</span><span class="bs">{bs}</span></p>
            <h3><span data-l="en">{name}</span><span data-l="ne" lang="ne">{ne}</span></h3>
            <p class="np"><span data-l="en" lang="ne">{ne}</span><span data-l="ne" lang="en">{name}</span></p>
            <p class="why">{note}</p>
            <div class="card-foot">
              <span class="tag {cls}">{label}</span>
              <label class="learn-btn" for="{cid}"><span class="todo">{todo}</span><span class="done">{done}</span></label>
            </div>
          </article>
        </li>
"#,
                ad = bi(&r.reign_ad, &date_ne(&r.reign_ad)),
                bs = bs_bi(&r.reign_bs),
                name = esc(&r.name),
                ne = esc(&r.name_ne),
                note = bi(&r.note, &r.note_ne),
                todo = bi("I've learned this", "मैले सिकें"),
                done = bi("Learned", "सिकियो"),
            );
        }
        let recent = match (d.recent_note.as_deref(), d.recent_note_ne.as_deref()) {
            (Some(en), Some(ne)) => format!(r#" <span class="recent">{}</span>"#, bi(en, ne)),
            _ => String::new(),
        };
        sections.push(format!(
            r##"    <section class="dynasty" id="{id}">
      <header class="dyn-head">
        <span class="num">{num}</span>
        <div>
          <h2><span data-l="en">{name}</span><span data-l="ne" lang="ne">{ne}</span></h2>
          <p class="np"><span data-l="en" lang="ne">{ne}</span><span data-l="ne" lang="en">{name}</span></p>
          <p class="range">{ad} · {bs}</p>
          <p class="summary">{summary}{recent}</p>
        </div>
      </header>
      <ol class="rulers">
{cards}      </ol>
      <p class="dyn-foot"><span class="dyn-count"></span> <a href="#contents">{up}</a></p>
    </section>"##,
            id = esc(&d.id),
            num = bi(&format!("{:02}", i + 1), &ne_digits(&format!("{:02}", i + 1))),
            name = esc(&d.name),
            ne = esc(&d.name_ne),
            ad = bi(&d.period_ad, &date_ne(&d.period_ad)),
            bs = bi(&format!("BS {}", d.period_bs), &format!("वि.सं. {}", date_ne(&d.period_bs))),
            summary = bi(&d.summary, &d.summary_ne),
            up = bi("↑ Contents", "↑ विषयसूची"),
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
