use super::{catalog::listen, element, invoke, Listener};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Element, HtmlInputElement};

fn args(key: &str, value: &JsValue) -> JsValue {
    let args = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&args, &key.into(), value);
    args.into()
}
fn error(status: &Element, failure: JsValue) {
    status.set_text_content(Some(&format!(
        "Root-Me : {}",
        failure
            .as_string()
            .unwrap_or_else(|| "indisponible / unavailable".to_owned())
    )));
}

#[derive(serde::Deserialize)]
struct Challenge {
    id: u32,
    title: String,
    description: String,
}

#[wasm_bindgen]
pub struct RootMePanel {
    root: Element,
    alive: Rc<Cell<bool>>,
    listeners: Rc<RefCell<Vec<(String, Listener)>>>,
}

#[wasm_bindgen]
impl RootMePanel {
    #[wasm_bindgen(constructor)]
    pub fn new(
        root: Element,
        english: bool,
        on_import: js_sys::Function,
    ) -> Result<RootMePanel, JsValue> {
        root.set_class_name("about pane rootme-panel");
        element(&root, "h2", "", "Root-Me")?;
        element(
            &root,
            "p",
            "",
            if english {
                "Optional integration. The API key stays in the system vault. Only an explicit preview sends a request to Root-Me."
            } else {
                "Intégration facultative. La clé API reste dans le coffre système. Seule une demande d’aperçu envoie une requête à Root-Me."
            },
        )?;
        let label = element(
            &root,
            "label",
            "field",
            if english { "API key" } else { "Clé API" },
        )?;
        let key: HtmlInputElement = element(&label, "input", "rootme-key", "")?.dyn_into()?;
        key.set_type("password");
        key.set_max_length(1024);
        key.set_autocomplete("new-password");
        let buttons = element(&root, "div", "platforms", "")?;
        let save = element(
            &buttons,
            "button",
            "secondary rootme-key-save",
            if english {
                "Save key"
            } else {
                "Enregistrer la clé"
            },
        )?;
        let delete = element(
            &buttons,
            "button",
            "secondary rootme-key-delete",
            if english {
                "Remove key"
            } else {
                "Supprimer la clé"
            },
        )?;
        let status = element(&root, "p", "rootme-status", "")?;
        status.set_attribute("role", "status")?;
        let id_label = element(
            &root,
            "label",
            "field",
            if english {
                "Challenge ID"
            } else {
                "Identifiant du challenge"
            },
        )?;
        let id: HtmlInputElement = element(&id_label, "input", "rootme-id", "")?.dyn_into()?;
        id.set_type("number");
        id.set_min("1");
        id.set_max("1000000000");
        let preview_button = element(
            &root,
            "button",
            "secondary rootme-preview",
            if english {
                "Request preview"
            } else {
                "Demander un aperçu"
            },
        )?;
        let preview = element(&root, "div", "rootme-result", "")?;
        let import = element(
            &root,
            "button",
            "secondary rootme-import",
            if english {
                "Create a session from this preview"
            } else {
                "Créer une session depuis cet aperçu"
            },
        )?;
        import.set_attribute("disabled", "")?;
        let alive = Rc::new(Cell::new(true));
        let listeners = Rc::new(RefCell::new(Vec::new()));
        let busy = Rc::new(Cell::new(false));
        let selected = Rc::new(Cell::new(None::<u32>));
        for (button, command) in [(&save, "rootme_key_save"), (&delete, "rootme_key_delete")] {
            let key = key.clone();
            let status = status.clone();
            let live = alive.clone();
            let busy = busy.clone();
            let b = button.clone();
            let confirm_delete = Rc::new(Cell::new(false));
            listen(
                button,
                "click",
                Closure::new(move |_| {
                    if busy.get() {
                        return;
                    }
                    if command == "rootme_key_delete" && !confirm_delete.replace(true) {
                        b.set_text_content(Some(if english {
                            "Confirm key removal"
                        } else {
                            "Confirmer la suppression"
                        }));
                        return;
                    }
                    confirm_delete.set(false);
                    if command == "rootme_key_delete" {
                        b.set_text_content(Some(if english {
                            "Remove key"
                        } else {
                            "Supprimer la clé"
                        }));
                    }
                    busy.set(true);
                    let payload = if command == "rootme_key_save" {
                        args("key", &key.value().into())
                    } else {
                        JsValue::NULL
                    };
                    key.set_value("");
                    let key = key.clone();
                    let status = status.clone();
                    let live = live.clone();
                    let busy = busy.clone();
                    spawn_local(async move {
                        let result = JsFuture::from(invoke(command, payload)).await;
                        busy.set(false);
                        if !live.get() {
                            return;
                        }
                        key.set_value("");
                        match result {
                            Ok(_) => status.set_text_content(Some(if english {
                                "Vault updated."
                            } else {
                                "Coffre mis à jour."
                            })),
                            Err(failure) => error(&status, failure),
                        }
                    });
                }),
                &listeners,
            )?;
        }
        let live = alive.clone();
        let status_copy = status.clone();
        spawn_local(async move {
            let result = JsFuture::from(invoke("rootme_key_present", JsValue::NULL)).await;
            if !live.get() {
                return;
            }
            match result {
                Ok(value) => status_copy.set_text_content(Some(
                    match (value.as_bool().unwrap_or(false), english) {
                        (true, true) => "Key saved in the system vault.",
                        (true, false) => "Clé enregistrée dans le coffre système.",
                        (false, true) => "No saved key.",
                        (false, false) => "Aucune clé enregistrée.",
                    },
                )),
                Err(failure) => error(&status_copy, failure),
            }
        });
        let live = alive.clone();
        let b = busy.clone();
        let s = selected.clone();
        let status_copy = status.clone();
        let import_copy = import.clone();
        listen(
            &preview_button,
            "click",
            Closure::new(move |_| {
                if b.get() {
                    return;
                }
                s.set(None);
                let _ = import_copy.set_attribute("disabled", "");
                preview.set_text_content(None);
                let Ok(id) = id.value().parse::<u32>() else {
                    status_copy.set_text_content(Some("invalidChallengeId"));
                    return;
                };
                b.set(true);
                s.set(None);
                let _ = import_copy.set_attribute("disabled", "");
                preview.set_text_content(None);
                status_copy.set_text_content(Some(if english {
                    "Contacting Root-Me…"
                } else {
                    "Connexion à Root-Me…"
                }));
                let live = live.clone();
                let busy = b.clone();
                let selected = s.clone();
                let status = status_copy.clone();
                let preview = preview.clone();
                let import = import_copy.clone();
                spawn_local(async move {
                    let result = async {
                        let value =
                            JsFuture::from(invoke("rootme_preview", args("id", &id.into())))
                                .await?;
                        serde_wasm_bindgen::from_value::<Challenge>(value).map_err(JsValue::from)
                    }
                    .await;
                    busy.set(false);
                    if !live.get() {
                        return;
                    }
                    match result {
                        Ok(challenge) => {
                            selected.set(Some(challenge.id));
                            let _ = element(&preview, "h3", "", &challenge.title);
                            let _ =
                                element(&preview, "pre", "tool-example", &challenge.description);
                            let _ = import.remove_attribute("disabled");
                            status.set_text_content(Some(if english {
                                "Preview ready. Nothing has been imported."
                            } else {
                                "Aperçu prêt. Aucune session n’a été importée."
                            }));
                        }
                        Err(failure) => error(&status, failure),
                    }
                });
            }),
            &listeners,
        )?;
        let live = alive.clone();
        let status_copy = status;
        listen(
            &import.clone(),
            "click",
            Closure::new(move |_| {
                let Some(id) = selected.get() else {
                    return;
                };
                if busy.replace(true) {
                    return;
                }
                let payload = args("id", &id.into());
                let _ = js_sys::Reflect::set(&payload, &"confirmed".into(), &true.into());
                let live = live.clone();
                let busy = busy.clone();
                let selected = selected.clone();
                let status = status_copy.clone();
                let import = import.clone();
                let callback = on_import.clone();
                spawn_local(async move {
                    let result = JsFuture::from(invoke("rootme_import", payload)).await;
                    busy.set(false);
                    if !live.get() {
                        return;
                    }
                    match result {
                        Ok(id) => {
                            selected.set(None);
                            let _ = import.set_attribute("disabled", "");
                            status.set_text_content(Some(if english {
                                "Session imported."
                            } else {
                                "Session importée."
                            }));
                            let _ = callback.call1(&JsValue::NULL, &id);
                        }
                        Err(failure) => error(&status, failure),
                    }
                });
            }),
            &listeners,
        )?;
        Ok(RootMePanel {
            root,
            alive,
            listeners,
        })
    }
}

impl Drop for RootMePanel {
    fn drop(&mut self) {
        self.alive.set(false);
        for (event, (node, listener)) in self.listeners.borrow().iter() {
            let _ =
                node.remove_event_listener_with_callback(event, listener.as_ref().unchecked_ref());
        }
        if let Ok(Some(key)) = self.root.query_selector(".rootme-key") {
            if let Ok(key) = key.dyn_into::<HtmlInputElement>() {
                key.set_value("");
            }
        }
        self.root.set_text_content(None);
    }
}
