# Dynasties of Nepal — नेपालका राजवंशहरू

[![Live demo](https://img.shields.io/badge/live%20demo-GitHub%20Pages-DC143C?style=for-the-badge)](https://sujanchhetri.github.io/nepal-dynasties/)
![HTML](https://img.shields.io/badge/HTML-003893?style=for-the-badge&logo=html5&logoColor=white)
![CSS](https://img.shields.io/badge/CSS-003893?style=for-the-badge&logo=css3&logoColor=white)
![Rust](https://img.shields.io/badge/built%20with-Rust-DC143C?style=for-the-badge&logo=rust&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-003893?style=for-the-badge&logo=typescript&logoColor=white)

A timeline of the dynasties and rulers of Nepal, from the legendary Gopal kings to today's Republic. The page is HTML and CSS, with optional TypeScript for saved progress and extra animation, styled in the colours of the Nepali flag. A small Rust program builds it from one data file. Every reign is dated in both **AD** and **BS** (Bikram Sambat), and you can tick off rulers as you learn them.

## Screenshots

| Desktop | Mobile |
|---|---|
| ![Desktop view](screenshots/desktop.png) | ![Mobile view](screenshots/mobile.png) |

## Contents

| # | Dynasty | नाम | Period (AD) | Rulers shown |
|---|---|---|---|---|
| 1 | Gopal dynasty | गोपाल वंश | Legendary | 1 |
| 2 | Mahishpal (Abhir) dynasty | महिषपाल वंश | Legendary | 1 |
| 3 | Kirat dynasty | किरात वंश | Before c. 300 | 3 |
| 4 | Licchavi dynasty | लिच्छवि वंश | c. 400 – 879 | 5 |
| 5 | Thakuri / transitional period | ठकुरी वंश | c. 879 – 1200 | 2 |
| 6 | Malla dynasty | मल्ल वंश | 1200 – 1769 | 9 |
| 7 | Regional kingdoms (Karnat, Khas Malla, Sen, Baise/Chaubise) | क्षेत्रीय राज्यहरू | c. 1097 – 1790s | 4 |
| 8 | Shah dynasty | शाह वंश | 1559 – 2008 | 13 |
| 9 | Rana prime ministers | राणा शासन | 1846 – 1951 | 10 |
| 10 | Federal Democratic Republic (presidents) | संघीय लोकतान्त्रिक गणतन्त्र | 2008 – today | 3 |

## Features

- **English / नेपाली switch.** One tap turns the whole page into Nepali: headings, ruler notes, dynasty summaries, tags, buttons and counters. Dates switch to Devanagari digits (सन् ४६४, वि.सं. ५२१), "c." becomes करिब, and so on. Your choice is remembered, and Nepali-language browsers start in Nepali. Both languages are built into the page by the Rust generator, so switching is instant and doesn't depend on any service.
- **At a glance:** a to-scale bar from 400 AD to today, with the Rana period shown as an overlay on the Shah period
- **Contents table** with BS and AD periods and a ruler count for each dynasty
- **Sticky dynasty nav** for jumping between sections
- **Animation:** prayer flags flutter across the header, the title shimmers, numbers count up, cards slide in and tilt in 3D under the mouse, a reading-progress bar runs along the top, the nav highlights the dynasty you're reading, and confetti in flag colours bursts when you tick a ruler (bigger when you finish all 51). It all switches off for visitors who prefer reduced motion.
- **Zig-zag timeline** on desktop that becomes a single vertical line on phones
- **CSS-only "I've learned this" ticks**, with a counter for each dynasty and an overall counter (CSS counters and `:has()`)
- **Ruler tags:** Founder, Key ruler, Last ruler and Legend
- **Visitor counter** in the header, an image from [hits.sh](https://hits.sh) (no JavaScript). Stats: [hits.sh/sujanchhetri.github.io/nepal-dynasties/](https://hits.sh/sujanchhetri.github.io/nepal-dynasties/)
- Nepali names set in Tiro Devanagari Hindi, with Mukta for the body text
- Flag colours: crimson `#DC143C` and deep blue `#003893`, with a hand-drawn animated SVG flag built from the geometry in Nepal's constitution

> Your ticks are saved in your own browser (`localStorage`), so they're still there next time. Nothing is sent anywhere. Use **Reset** on the progress pill to start over. Without JavaScript, the ticks still work but reset on reload.

## How it's built

```
data/dynasties.toml   ← all dynasties and rulers (edit this)
templates/index.html  ← page layout and CSS
src/main.rs           ← Rust generator → index.html
ts/main.ts            ← TypeScript (language switch, saved ticks, confetti, count-up, tilt…)
assets/main.js        ← compiled from ts/main.ts
assets/nepal-flag.svg ← animated flag
index.html            ← generated page, served by GitHub Pages
```

You need [Rust](https://rustup.rs) and [Node.js](https://nodejs.org). Then run:

```bash
npm install                      # once, installs the TypeScript compiler
npm run build                    # compile ts/main.ts → assets/main.js
cargo run --release              # rebuild index.html from the data
cargo run --release -- --check   # check index.html is up to date (CI runs this)
```

The page still works if `main.js` fails to load: ticks, counters and the CSS animations are all plain HTML and CSS.

The generator checks the data before it writes anything. It catches duplicate or invalid ids, dynasties with no rulers, and unknown tags.

## Deploy to GitHub Pages

1. Push to `main`.
2. Go to **Settings → Pages**, then set **Source** to `Deploy from a branch` and choose `main` / `root`.
3. Your site will be live at `https://sujanchhetri.github.io/nepal-dynasties/`.

## Contribute

Nepal's history belongs to everyone. Corrections and new rulers are welcome. **नेपालको इतिहास सबैको हो। सुधार र सुझाव स्वागत छ।**

**To add a ruler:**

1. Fork the repo and create a branch, for example `add-shivadeva`.
2. In `data/dynasties.toml`, add a `[[dynasty.ruler]]` entry under the right dynasty, in date order:

   ```toml
     [[dynasty.ruler]]
     reign_ad = "c. 590 – 604 AD"
     reign_bs = "c. 647 – 661"
     name = "Shivadeva I"
     name_ne = "शिवदेव प्रथम"
     note = "One short sentence on why this ruler matters."
     note_ne = "यो शासक किन महत्त्वपूर्ण छन् भन्ने एक वाक्य।"
     tag = "key"   # founder, key, last or legend
   ```

3. Run `cargo run --release` to rebuild `index.html`. The contents table and counters update automatically, and the Nepali dates are converted for you. The builder stops with a clear message if a Nepali note is missing.
4. Commit both files and open a pull request that **names your source**.

You don't need to touch the HTML to add or correct a ruler.

**Guidelines:**

- **Cite a source.** Good ones include Nepal's Department of Archaeology, Curriculum Development Centre (CDC) textbooks, and histories such as those by Baburam Acharya or Dilli Raman Regmi.
- **Expect sources to disagree on early dates.** Reigns before about 1400 AD vary between chronicles, so mark them with "c.".
- **Check BS conversions carefully.** BS runs about 56–57 years ahead of AD, and the BS new year falls in mid-April, so one AD year usually spans two BS years.
- **Keep recent entries short and factual.**
- Keep each note to one or two sentences.

## Licence

MIT.

---

**Topics:** `nepal` `history` `dynasties` `timeline` `education` `rust` `typescript` `html` `css`
