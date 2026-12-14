"use strict";
/**
 * Dynasties of Nepal: page behaviour.
 *
 * Compiled to assets/main.js with `npm run build`. The page works without it:
 * ticks, counters and the CSS animations are all HTML/CSS. This script adds:
 *   - saved ticks (localStorage) and a Reset button
 *   - confetti when you tick a ruler, a bigger burst when you finish
 *   - count-up numbers in the header
 *   - a reading-progress bar and the current dynasty highlighted in the nav
 *   - a gentle 3D tilt on cards (mouse and trackpad only)
 *   - play-once scroll reveals (cards, headers, timeline line)
 *   - the English / नेपाली language switch (remembered between visits)
 * Everything that moves is skipped when the visitor prefers reduced motion.
 */
const STORAGE_KEY = "nepal-dynasties:learned";
const LANG_KEY = "nepal-dynasties:lang";
const FLAG_COLOURS = ["#DC143C", "#003893", "#ffffff", "#f2b134", "#1f7a4d"];
const root = document.documentElement;
const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
function $(selector) {
    return document.querySelector(selector);
}
function $$(selector) {
    return Array.from(document.querySelectorAll(selector));
}
/* ------------------------------------------------------------------ */
/* Saved ticks                                                         */
/* ------------------------------------------------------------------ */
function loadSaved() {
    try {
        const parsed = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "[]");
        return new Set(Array.isArray(parsed) ? parsed.filter((x) => typeof x === "string") : []);
    }
    catch {
        return new Set();
    }
}
function saveTicks(boxes) {
    try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(boxes.filter((b) => b.checked).map((b) => b.id)));
    }
    catch {
        /* storage full or blocked: ticks still work for this visit */
    }
}
/* ------------------------------------------------------------------ */
/* Confetti                                                            */
/* ------------------------------------------------------------------ */
function confetti(x, y, count, spread) {
    if (reducedMotion)
        return;
    const layer = document.createElement("div");
    layer.className = "confetti-layer";
    layer.setAttribute("aria-hidden", "true");
    document.body.append(layer);
    let done = 0;
    for (let i = 0; i < count; i++) {
        const piece = document.createElement("span");
        piece.className = "confetti";
        const colour = FLAG_COLOURS[i % FLAG_COLOURS.length];
        piece.style.background = colour;
        if (colour === "#ffffff")
            piece.style.outline = "1px solid rgba(0,0,0,.15)";
        piece.style.left = `${x}px`;
        piece.style.top = `${y}px`;
        if (i % 3 === 0)
            piece.style.borderRadius = "50%";
        layer.append(piece);
        const angle = Math.random() * Math.PI * 2;
        const distance = spread * (0.45 + Math.random() * 0.55);
        const dx = Math.cos(angle) * distance;
        const dy = Math.sin(angle) * distance - spread * 0.35;
        const spin = (Math.random() - 0.5) * 720;
        const anim = piece.animate([
            { transform: "translate(-50%, -50%) rotate(0deg) scale(1)", opacity: 1 },
            { transform: `translate(calc(-50% + ${dx}px), calc(-50% + ${dy}px)) rotate(${spin / 2}deg) scale(1)`, opacity: 1, offset: 0.6 },
            { transform: `translate(calc(-50% + ${dx * 1.1}px), calc(-50% + ${dy + spread * 0.6}px)) rotate(${spin}deg) scale(.6)`, opacity: 0 },
        ], { duration: 900 + Math.random() * 500, easing: "cubic-bezier(.2,.7,.3,1)" });
        anim.onfinish = () => {
            if (++done === count)
                layer.remove();
        };
    }
}
/* ------------------------------------------------------------------ */
/* Progress pill bump                                                  */
/* ------------------------------------------------------------------ */
function bumpProgress() {
    if (reducedMotion)
        return;
    $(".progress")?.animate([
        { transform: "translate(-50%, 0) scale(1)" },
        { transform: "translate(-50%, -6px) scale(1.08)" },
        { transform: "translate(-50%, 0) scale(1)" },
    ], { duration: 380, easing: "ease-out" });
}
/* ------------------------------------------------------------------ */
/* Ticks: restore, save, celebrate, reset                              */
/* ------------------------------------------------------------------ */
function setupTicks() {
    const boxes = $$(".learn");
    const saved = loadSaved();
    boxes.forEach((b) => {
        if (saved.has(b.id))
            b.checked = true;
    });
    document.addEventListener("change", (event) => {
        const box = event.target?.closest(".learn");
        if (!box)
            return;
        const li = box.closest("li");
        if (li) {
            li.classList.remove("ticked-now");
            void li.offsetWidth; // restart the CSS animation
            li.classList.add("ticked-now");
        }
        saveTicks(boxes);
        bumpProgress();
        if (box.checked) {
            const label = document.querySelector(`label[for="${box.id}"]`);
            const rect = (label ?? box).getBoundingClientRect();
            confetti(rect.left + rect.width / 2, rect.top + rect.height / 2, 18, 70);
            if (boxes.every((b) => b.checked)) {
                const pill = $(".progress")?.getBoundingClientRect();
                if (pill)
                    confetti(pill.left + pill.width / 2, pill.top, 90, 260);
            }
        }
    });
    const reset = $(".reset-progress");
    if (!reset)
        return;
    reset.hidden = false;
    reset.addEventListener("click", () => {
        if (!boxes.some((b) => b.checked))
            return;
        if (!window.confirm("Clear all your ticks and start again?"))
            return;
        boxes.forEach((b) => {
            b.checked = false;
        });
        try {
            localStorage.removeItem(STORAGE_KEY);
        }
        catch {
            /* ignore */
        }
        bumpProgress();
    });
}
const TITLES = {
    en: "Dynasties of Nepal — नेपालका राजवंशहरू",
    ne: "नेपालका राजवंशहरू — Dynasties of Nepal",
};
function toNepaliDigits(s) {
    return s.replace(/[0-9]/g, (d) => String.fromCharCode(0x0966 + Number(d)));
}
function preferredLang() {
    try {
        const saved = localStorage.getItem(LANG_KEY);
        if (saved === "en" || saved === "ne")
            return saved;
    }
    catch {
        /* ignore */
    }
    return navigator.languages?.some((l) => l.toLowerCase().startsWith("ne")) ? "ne" : "en";
}
function setLang(lang, remember) {
    root.lang = lang;
    document.title = TITLES[lang];
    $$("[data-set-lang]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.setLang === lang)));
    $$("[data-digits=ne]").forEach((el) => (el.textContent = toNepaliDigits(el.textContent ?? "")));
    if (remember) {
        try {
            localStorage.setItem(LANG_KEY, lang);
        }
        catch {
            /* ignore */
        }
    }
}
function setupLanguage() {
    setLang(preferredLang(), false);
    $$("[data-set-lang]").forEach((b) => b.addEventListener("click", () => {
        const lang = b.dataset.setLang === "ne" ? "ne" : "en";
        if (lang === root.lang)
            return;
        if (!reducedMotion) {
            document.body.classList.remove("lang-flip");
            void document.body.offsetWidth;
            document.body.classList.add("lang-flip");
        }
        setLang(lang, true);
    }));
}
/* ------------------------------------------------------------------ */
/* Count-up numbers                                                    */
/* ------------------------------------------------------------------ */
function setupCountUp() {
    if (reducedMotion)
        return;
    $$(".count").forEach((el, i) => {
        const target = Number(el.dataset.to ?? el.textContent);
        if (!Number.isFinite(target) || target <= 0)
            return;
        const duration = 1100;
        const delay = 450 + i * 150;
        el.textContent = "0";
        let start = 0;
        const step = (now) => {
            if (!start)
                start = now;
            const t = Math.min(1, (now - start) / duration);
            const eased = 1 - Math.pow(1 - t, 3);
            const n = String(Math.round(target * eased));
            el.textContent = el.dataset.digits === "ne" ? toNepaliDigits(n) : n;
            if (t < 1)
                requestAnimationFrame(step);
        };
        window.setTimeout(() => requestAnimationFrame(step), delay);
    });
}
/* ------------------------------------------------------------------ */
/* Reading progress + active dynasty in the nav                        */
/* ------------------------------------------------------------------ */
function setupScrollProgress() {
    const bar = $(".scroll-progress");
    if (!bar)
        return;
    let queued = false;
    const update = () => {
        queued = false;
        const max = root.scrollHeight - window.innerHeight;
        bar.style.transform = `scaleX(${max > 0 ? Math.min(1, window.scrollY / max) : 0})`;
    };
    window.addEventListener("scroll", () => {
        if (!queued) {
            queued = true;
            requestAnimationFrame(update);
        }
    }, { passive: true });
    window.addEventListener("resize", update);
    update();
}
function setupActiveNav() {
    const links = new Map();
    $$('.dyn-nav a[href^="#"]').forEach((a) => links.set(a.hash.slice(1), a));
    const sections = $$("section.dynasty");
    if (!sections.length || !("IntersectionObserver" in window))
        return;
    const visible = new Set();
    let current = "";
    const observer = new IntersectionObserver((entries) => {
        entries.forEach((e) => (e.isIntersecting ? visible.add(e.target.id) : visible.delete(e.target.id)));
        const first = sections.find((s) => visible.has(s.id))?.id ?? "";
        if (first === current)
            return;
        links.get(current)?.classList.remove("active");
        current = first;
        const link = links.get(current);
        if (link) {
            link.classList.add("active");
            // Scroll only the nav strip sideways. Never use scrollIntoView here:
            // it also scrolls the page and fights the visitor's own scrolling.
            const strip = link.closest("ul");
            if (strip && strip.scrollWidth > strip.clientWidth) {
                const lr = link.getBoundingClientRect();
                const sr = strip.getBoundingClientRect();
                const left = strip.scrollLeft + (lr.left - sr.left) - (strip.clientWidth - lr.width) / 2;
                strip.scrollTo({ left: Math.max(0, left), behavior: reducedMotion ? "auto" : "smooth" });
            }
        }
    }, { rootMargin: "-35% 0px -55% 0px" });
    sections.forEach((s) => observer.observe(s));
}
/* ------------------------------------------------------------------ */
/* Card tilt                                                           */
/* ------------------------------------------------------------------ */
function setupTilt() {
    if (reducedMotion || !window.matchMedia("(hover: hover) and (pointer: fine)").matches)
        return;
    const MAX = 6; // degrees
    $$(".card").forEach((card) => {
        card.addEventListener("pointermove", (e) => {
            const r = card.getBoundingClientRect();
            const px = (e.clientX - r.left) / r.width - 0.5;
            const py = (e.clientY - r.top) / r.height - 0.5;
            card.style.setProperty("--ry", `${(px * MAX).toFixed(2)}deg`);
            card.style.setProperty("--rx", `${(-py * MAX).toFixed(2)}deg`);
            card.style.setProperty("--gx", `${((px + 0.5) * 100).toFixed(1)}%`);
            card.style.setProperty("--gy", `${((py + 0.5) * 100).toFixed(1)}%`);
            card.classList.add("tilting");
        });
        card.addEventListener("pointerleave", () => {
            card.classList.remove("tilting");
            card.style.removeProperty("--rx");
            card.style.removeProperty("--ry");
        });
    });
}
/* ------------------------------------------------------------------ */
/* Scroll reveal fallback (browsers without animation-timeline)        */
/* ------------------------------------------------------------------ */
function setupReveal() {
    if (reducedMotion || !("IntersectionObserver" in window))
        return;
    const targets = $$(".rulers > li, .rulers, .dyn-head, .toc-wrap, .foot-col");
    // Anything already on screen stays visible, so nothing blinks out when the script loads.
    const fold = window.innerHeight;
    targets.forEach((el) => {
        const r = el.getBoundingClientRect();
        if (r.top < fold && r.bottom > 0)
            el.classList.add("in");
    });
    root.classList.add("reveal-io");
    const observer = new IntersectionObserver((entries, obs) => {
        entries.forEach((e) => {
            if (e.isIntersecting) {
                e.target.classList.add("in"); // play once, then stop watching
                obs.unobserve(e.target);
            }
        });
    }, { rootMargin: "0px 0px -6% 0px", threshold: 0.01 });
    targets.forEach((el) => {
        if (!el.classList.contains("in"))
            observer.observe(el);
    });
}
/* ------------------------------------------------------------------ */
root.classList.add("js");
setupLanguage();
setupTicks();
setupCountUp();
setupScrollProgress();
setupActiveNav();
setupTilt();
setupReveal();
