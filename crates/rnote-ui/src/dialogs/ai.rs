// AI Companion dialog — keyless, privacy-conscious AI helpers powered by
// the free Pollinations OpenAI-compatible endpoint (no API key required).
//
// The user pastes (or types) text, picks a task, and gets an AI result
// to copy back into their notes. Requests run on a background thread;
// results are delivered back to the UI thread over a glib channel.

use crate::RnAppWindow;
use adw::prelude::*;
use gettextrs::gettext;
use gtk4::{self as gtk, Button, ComboBoxText, TextView, WindowPosition, glib};
use tracing::{debug, error};

const AI_ENDPOINT: &str = "https://text.pollinations.ai/openai";
const AI_MODEL: &str = "openai";

/// The available AI tasks shown in the dialog.
const TASKS: &[(&str, &str)] = &[
    (
        "Summarize",
        "Summarize the following text into a concise, well-structured summary. Keep the original language:\n\n",
    ),
    (
        "Fix grammar",
        "Fix grammar, spelling and punctuation of the following text. Return only the corrected text, keeping the original language and formatting:\n\n",
    ),
    (
        "Improve writing",
        "Rewrite the following text to be clearer and better structured, keeping the meaning and language:\n\n",
    ),
    (
        "Generate title",
        "Generate one short, fitting title (max 6 words, no quotes) for the following text. Return only the title:\n\n",
    ),
    (
        "Bullet points",
        "Convert the following text into tight bullet points (markdown '- ' bullets), keeping the language:\n\n",
    ),
    (
        "Translate to English",
        "Translate the following text into English. Return only the translation:\n\n",
    ),
];

fn call_ai(prompt: &str) -> Result<String, String> {
    let body = serde_json::json!({
        "model": AI_MODEL,
        "messages": [{"role": "user", "content": prompt}],
    });
    let resp = ureq::post(AI_ENDPOINT)
        .set("Content-Type", "application/json")
        .timeout(std::time::Duration::from_secs(90))
        .send_json(&body)
        .map_err(|e| match e {
            ureq::Error::Status(code, resp) => {
                let body = resp.into_string().unwrap_or_default();
                format!(
                    "HTTP {code}: {}",
                    body.chars().take(300).collect::<String>()
                )
            }
            other => format!("network error: {other}"),
        })?;
    let json: serde_json::Value =
        serde_json::from_str(&resp.into_string().map_err(|e| e.to_string())?)
            .map_err(|e| format!("invalid response: {e}"))?;
    let content = json
        .pointer("/choices/0/message/content")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "unexpected response shape".to_string())?
        .to_string();
    Ok(content)
}

pub(crate) fn dialog_ai_companion(appwindow: &RnAppWindow) {
    let dialog = gtk::Dialog::builder()
        .title(gettext("AI Companion"))
        .transient_for(appwindow)
        .modal(true)
        .default_width(560)
        .default_height(640)
        .position(WindowPosition::CenterOnParent)
        .build();
    dialog.add_button(&gettext("Close"), gtk::ResponseType::Close);

    let content = dialog.content_area();
    content.set_spacing(12);
    content.set_margin_top(12);
    content.set_margin_bottom(12);
    content.set_margin_start(12);
    content.set_margin_end(12);

    let hint = gtk::Label::builder()
        .label(gettext(
            "Paste or type text below, choose a task, and run it through the free built-in AI (no account, no API key).",
        ))
        .wrap(true)
        .xalign(0.0)
        .build();
    hint.add_css_class("dim-label");
    content.append(&hint);

    let input = TextView::builder()
        .wrap_mode(gtk::WrapMode::Word)
        .height_request(120)
        .build();
    let input_scroll = gtk::ScrolledWindow::builder()
        .child(&input)
        .height_request(120)
        .vexpand(false)
        .build();
    input_scroll.add_css_class("card");
    content.append(&input_scroll);

    let task_combo = ComboBoxText::builder().build();
    for (label, _) in TASKS {
        task_combo.append_text(label);
    }
    task_combo.set_active(Some(0));
    content.append(&task_combo);

    let run_button = gtk::Button::builder()
        .label(gettext("✨ Run with AI"))
        .css_classes(vec!["suggested-action"])
        .build();
    content.append(&run_button);

    let output = TextView::builder()
        .wrap_mode(gtk::WrapMode::Word)
        .editable(false)
        .height_request(180)
        .build();
    let output_scroll = gtk::ScrolledWindow::builder()
        .child(&output)
        .height_request(180)
        .vexpand(true)
        .build();
    output_scroll.add_css_class("card");
    content.append(&output_scroll);

    let copy_button = gtk::Button::builder()
        .label(gettext("Copy result"))
        .sensitive(false)
        .build();
    content.append(&copy_button);

    let buffer = output.buffer();
    let input_buffer = input.buffer();

    // Run
    {
        let buffer = buffer.clone();
        let input_buffer = input_buffer.clone();
        let task_combo = task_combo.clone();
        let copy_button = copy_button.clone();
        let run_button = run_button.clone();
        run_button.connect_clicked(move |_| {
                let text = input_buffer
                    .text(&input_buffer.start_iter(), &input_buffer.end_iter(), true)
                    .trim()
                    .to_string();
                if text.is_empty() {
                    return;
                }
                let task = TASKS
                    .get(task_combo.active() as usize)
                    .map(|(_, prefix)| *prefix)
                    .unwrap_or(TASKS[0].1);
                let prompt = format!("{task}{text}");

                buffer.set_text(&gettext("⏳ Asking the AI… (free endpoint, may take a few seconds)"));
                run_button.set_sensitive(false);
                copy_button.set_sensitive(false);

                let (tx, rx) = glib::MainContext::channel::<Result<String, String>>(glib::PRIORITY_DEFAULT);
                std::thread::spawn(move || {
                    let _ = tx.send(call_ai(&prompt));
                });
                let buffer_c = buffer.clone();
                let run_c = run_button.clone();
                let copy_c = copy_button.clone();
                rx.attach(
                    None,
                    move |result| {
                        run_c.set_sensitive(true);
                        match result {
                            Ok(content) => {
                                buffer_c.set_text(&content);
                                copy_c.set_sensitive(true);
                            }
                            Err(e) => {
                                error!("AI companion request failed: {e}");
                                buffer_c.set_text(&gettext("⚠️ The AI request failed. Check your internet connection and try again."));
                            }
                        }
                        glib::ControlFlow::Break
                    },
                );
            });
    }

    // Copy
    {
        let buffer = buffer.clone();
        let clipboard = appwindow.display().clipboard();
        copy_button.connect_clicked(move |_| {
            let text = buffer
                .text(&buffer.start_iter(), &buffer.end_iter(), true)
                .to_string();
            clipboard.set_text(&text);
        });
    }

    dialog.set_visible(true);
    debug!("AI companion dialog opened");
}
