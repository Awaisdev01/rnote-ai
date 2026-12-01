<div align="center">

# 🪶 Rnote AI — a smarter, smoother Rnote

**Fork of [flxzt/rnote](https://github.com/flxzt/rnote) — sketchbook, handwriting & vector notes — with a built-in keyless AI Companion and a refined visual polish.**

[![CI](https://github.com/Awaisdev01/rnote-ai/actions/workflows/ci.yml/badge.svg)](https://github.com/Awaisdev01/rnote-ai/actions/workflows/ci.yml)
![platform](https://img.shields.io/badge/platform-Linux%20·%20Windows%20·%20macOS(unsupported%20upstream)-232528)
![framework](https://img.shields.io/badge/stack-Rust%20·%20GTK4%20·%20libadwaita-4a90d9?logo=rust)
![ai](https://img.shields.io/badge/AI-free%20·%20keyless%20·%20no-account-3AA655)
![license](https://img.shields.io/badge/license-GPL--3.0-B7FF45)

</div>

---

## ✨ What this fork adds

### 🤖 AI Companion (keyless, free)
A new **“AI Companion”** entry in the app menu opens a dialog that works with any text:
- Paste or type text → choose a task → **“✨ Run with AI”**
- **Six one-tap tasks:** Summarize · Fix grammar · Improve writing · Generate title · Bullet points · Translate to English
- Powered by the **free Pollinations endpoint** (OpenAI-compatible) — no account, no API key, nothing to configure
- Runs on a background thread with a live “asking…” state; results land in a copy-ready pane
- Requests are only made when you press the button — nothing is sent in the background

*Implementation: `crates/rnote-ui/src/dialogs/ai.rs` (ureq + JSON, glib channel back to the UI thread).*

### 🎨 Visual reskin
- Softer, calmer canvas background tint
- Overlay toolbars: larger radius (14px), deeper shadow, more breathing room
- Rounded tool buttons with gentle hover states
- Styled AI Companion dialog

*Implementation: additions at the bottom of `crates/rnote-ui/data/style.css` — works in both light & dark color schemes.*

### 🙏 Upstream
Everything else is **upstream Rnote** by [Florian Zacherl (flxzt)](https://github.com/flxzt) and contributors — all credit for the app itself belongs to them. This fork follows the **GPL-3.0** (same as upstream), so all improvements here remain open source.

## 🚀 Build

Same as upstream — see [BUILDING.md](BUILDING.md):

```bash
meson setup build
meson compile -C build
```

The GitHub Actions CI on this fork builds and tests every push automatically.

## 🧭 Roadmap for this fork

- [ ] Insert AI results directly as text strokes on the canvas
- [ ] AI title auto-fill when saving a new document
- [ ] Handwriting (text strokes) → AI polish flow end-to-end
- [ ] Provider picker (Pollinations / OpenRouter free models)

## 📄 License

GPL-3.0 — same as upstream. See [LICENSE](LICENSE) / [COPYING](COPYING).

---

<div align="center">
<b>Reskin & AI Companion by Awais Ur Rehman</b> · <a href="mailto:Awaisdev5765@gmail.com">Awaisdev5765@gmail.com</a> · <a href="https://github.com/Awaisdev01">github.com/Awaisdev01</a>
</div>
```
```
