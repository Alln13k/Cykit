use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Element, HtmlButtonElement, HtmlTextAreaElement};
mod catalog;
mod dashboard;
mod installation;
mod rootme;
pub use catalog::Catalog;
pub use dashboard::Dashboard;
pub use rootme::RootMePanel;

#[wasm_bindgen(module = "/bridge.js")]
extern "C" {
    fn invoke(command: &str, args: JsValue) -> js_sys::Promise;
}

fn element(parent: &Element, tag: &str, class: &str, text: &str) -> Result<Element, JsValue> {
    let node = parent
        .owner_document()
        .ok_or("documentUnavailable")?
        .create_element(tag)?;
    let shared = match tag {
        "button" => "ui-button",
        "input" => "ui-input",
        "textarea" => "ui-textarea",
        _ => "",
    };
    node.set_class_name(&format!("{shared} {class}"));
    node.set_text_content(Some(text));
    parent.append_child(&node)?;
    Ok(node)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ReadArgs {
    session_id: i64,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SaveArgs {
    session_id: i64,
    content: String,
}

#[derive(serde::Deserialize)]
struct Note {
    content: String,
}

/// Owns the DOM listeners; React only supplies an empty mount point.
#[wasm_bindgen]
pub struct Notebook {
    root: Element,
    button: HtmlButtonElement,
    listener: Closure<dyn FnMut(web_sys::Event)>,
    alive: Rc<RefCell<bool>>,
}

#[wasm_bindgen]
impl Notebook {
    #[wasm_bindgen(constructor)]
    pub fn new(root: Element, session_id: i64, english: bool) -> Result<Notebook, JsValue> {
        root.set_class_name("about pane notebook");
        element(
            &root,
            "h2",
            "",
            if english {
                "Session notebook"
            } else {
                "Carnet de session"
            },
        )?;
        element(
            &root,
            "p",
            "",
            if english {
                "Local notes. Save before switching sessions."
            } else {
                "Notes locales. Enregistre avant de changer de session."
            },
        )?;
        let label = element(&root, "label", "field", "Notes")?;
        let area: HtmlTextAreaElement =
            element(&label, "textarea", "note-content", "")?.dyn_into()?;
        area.set_max_length(1_000_000);
        area.set_disabled(true);
        let actions = element(&root, "div", "platforms", "")?;
        let button: HtmlButtonElement = element(
            &actions,
            "button",
            "secondary note-save",
            if english {
                "Save notes"
            } else {
                "Enregistrer les notes"
            },
        )?
        .dyn_into()?;
        button.set_disabled(true);
        let status = element(&actions, "p", "note-status", "")?;
        status.set_attribute("role", "status")?;
        let alive = Rc::new(RefCell::new(true));
        let a = area.clone();
        let b = button.clone();
        let s = status.clone();
        let live = alive.clone();
        let listener = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
            let a = a.clone();
            let b = b.clone();
            let s = s.clone();
            let live = live.clone();
            b.set_disabled(true);
            a.set_disabled(true);
            spawn_local(async move {
                let result = async {
                    let args = serde_wasm_bindgen::to_value(&SaveArgs {
                        session_id,
                        content: a.value(),
                    })?;
                    JsFuture::from(invoke("note_save", args)).await
                }
                .await;
                if !*live.borrow() {
                    return;
                }
                s.set_text_content(Some(match (result.is_ok(), english) {
                    (true, true) => "Notes saved.",
                    (true, false) => "Notes enregistrées.",
                    (false, true) => "Could not save notes. Your text is preserved here.",
                    (false, false) => "Enregistrement impossible. Ton texte est conservé ici.",
                }));
                b.set_disabled(false);
                a.set_disabled(false);
            });
        });
        button.add_event_listener_with_callback("click", listener.as_ref().unchecked_ref())?;
        let live = alive.clone();
        let load_button = button.clone();
        spawn_local(async move {
            let result = async {
                let args = serde_wasm_bindgen::to_value(&ReadArgs { session_id })?;
                let value = JsFuture::from(invoke("note_read", args)).await?;
                serde_wasm_bindgen::from_value::<Note>(value).map_err(JsValue::from)
            }
            .await;
            if !*live.borrow() {
                return;
            }
            match result {
                Ok(note) => {
                    area.set_value(&note.content);
                    area.set_disabled(false);
                    load_button.set_disabled(false);
                }
                Err(_) => status.set_text_content(Some(if english {
                    "Could not load notes."
                } else {
                    "Lecture des notes impossible."
                })),
            }
        });
        Ok(Notebook {
            root,
            button,
            listener,
            alive,
        })
    }
}

impl Drop for Notebook {
    fn drop(&mut self) {
        *self.alive.borrow_mut() = false;
        let _ = self
            .button
            .remove_event_listener_with_callback("click", self.listener.as_ref().unchecked_ref());
        self.root.set_text_content(None);
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionSummary {
    id: i64,
    title: String,
    target: String,
    elapsed_seconds: i64,
    completed_at: Option<i64>,
}

type Listener = (Element, Closure<dyn FnMut(web_sys::Event)>);

#[wasm_bindgen]
pub struct History {
    root: Element,
    listeners: Vec<Listener>,
}

#[wasm_bindgen]
impl History {
    #[wasm_bindgen(constructor)]
    pub fn new(
        root: Element,
        sessions: JsValue,
        select: js_sys::Function,
        english: bool,
    ) -> Result<History, JsValue> {
        let sessions: Vec<SessionSummary> = serde_wasm_bindgen::from_value(sessions)?;
        root.set_class_name("about pane session-history");
        element(
            &root,
            "h2",
            "",
            if english {
                "Session history"
            } else {
                "Historique des sessions"
            },
        )?;
        let mut listeners = Vec::new();
        if sessions.is_empty() {
            element(
                &root,
                "p",
                "",
                if english {
                    "No sessions yet."
                } else {
                    "Aucune session pour le moment."
                },
            )?;
        }
        for session in sessions {
            let row = element(&root, "button", "history-row secondary", "")?;
            row.set_attribute("type", "button")?;
            let title = if session.title.is_empty() {
                format!("CTF #{}", session.id)
            } else {
                session.title
            };
            element(&row, "strong", "", &title)?;
            let state = match (session.completed_at.is_some(), english) {
                (true, true) => "Finished",
                (true, false) => "Terminée",
                (false, true) => "In progress",
                (false, false) => "En cours",
            };
            element(
                &row,
                "span",
                "",
                &format!(
                    "{} · {} min · {}",
                    session.target,
                    session.elapsed_seconds / 60,
                    state
                ),
            )?;
            let callback = select.clone();
            let handler = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
                let _ = callback.call1(&JsValue::NULL, &JsValue::from_f64(session.id as f64));
            });
            row.add_event_listener_with_callback("click", handler.as_ref().unchecked_ref())?;
            listeners.push((row, handler));
        }
        Ok(History { root, listeners })
    }
}

impl Drop for History {
    fn drop(&mut self) {
        for (row, handler) in &self.listeners {
            let _ =
                row.remove_event_listener_with_callback("click", handler.as_ref().unchecked_ref());
        }
        self.root.set_text_content(None);
    }
}
