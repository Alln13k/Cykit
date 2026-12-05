use super::{catalog::listen, element, invoke, Listener};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Element, HtmlDialogElement};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Plan {
    command: String,
    license_url: String,
    source_terms: String,
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Outcome {
    exit_code: i32,
    verified: bool,
}

pub fn attach(
    actions: &Element,
    status: &Element,
    listeners: &Rc<RefCell<Vec<(String, Listener)>>>,
    alive: Rc<RefCell<bool>>,
    english: bool,
) -> Result<(), JsValue> {
    let button = element(
        actions,
        "button",
        "secondary tool-install",
        if english { "Install" } else { "Installer" },
    )?;
    let dialog: HtmlDialogElement =
        element(actions, "dialog", "page-search pane install-dialog", "")?.dyn_into()?;
    element(&dialog, "h2", "", "Wireshark · WinGet")?;
    element(
        &dialog,
        "p",
        "",
        if english {
            "Download via WinGet and interactive Windows installer. Internet and Windows approval may be required."
        } else {
            "Téléchargement depuis WinGet puis installateur interactif Windows. Internet et éventuellement une autorisation Windows sont nécessaires."
        },
    )?;
    let preview = element(&dialog, "pre", "tool-example install-command", "")?;
    let terms = element(&dialog, "p", "install-terms", "")?;
    element(
        &dialog,
        "p",
        "",
        if english {
            "Confirming accepts the package and source terms shown. Finish or cancel the Windows installer before closing Cykit."
        } else {
            "En confirmant, tu acceptes les conditions du paquet et de la source indiquées. Termine ou annule l’installateur Windows avant de fermer Cykit."
        },
    )?;
    let footer = element(&dialog, "div", "platforms", "")?;
    let cancel = element(
        &footer,
        "button",
        "secondary install-cancel",
        if english { "Cancel" } else { "Annuler" },
    )?;
    let confirm = element(
        &footer,
        "button",
        "primary install-confirm",
        if english {
            "Accept and install"
        } else {
            "Accepter et installer"
        },
    )?;
    let d = dialog.clone();
    listen(
        &cancel,
        "click",
        Closure::new(move |_| d.close()),
        listeners,
    )?;
    let d = dialog.clone();
    let status_copy = status.clone();
    let live = alive.clone();
    listen(
        &button,
        "click",
        Closure::new(move |_| {
            let d = d.clone();
            let preview = preview.clone();
            let terms = terms.clone();
            let status = status_copy.clone();
            let live = live.clone();
            spawn_local(async move {
                let args = js_sys::Object::new();
                let _ = js_sys::Reflect::set(&args, &"id".into(), &"wireshark".into());
                let result = async {
                    let value = JsFuture::from(invoke("tool_install_plan", args.into())).await?;
                    serde_wasm_bindgen::from_value::<Plan>(value).map_err(JsValue::from)
                }
                .await;
                if !*live.borrow() {
                    return;
                }
                match result {
                    Ok(plan) => {
                        preview.set_text_content(Some(&plan.command));
                        terms.set_text_content(Some(&format!(
                            "{}\n{}",
                            plan.license_url, plan.source_terms
                        )));
                        let _ = d.show_modal();
                    }
                    Err(error) => status.set_text_content(Some(&format!(
                        "Installation indisponible / unavailable: {}",
                        error.as_string().unwrap_or_default()
                    ))),
                }
            });
        }),
        listeners,
    )?;
    let status_copy = status.clone();
    let b = button.clone();
    let live = alive;
    listen(
        &confirm,
        "click",
        Closure::new(move |_| {
            dialog.close();
            let _ = b.set_attribute("disabled", "");
            status_copy.set_text_content(Some(if english {
                "Installation running: finish or cancel the Windows installer."
            } else {
                "Installation en cours : termine ou annule l’installateur Windows."
            }));
            let status = status_copy.clone();
            let b = b.clone();
            let live = live.clone();
            spawn_local(async move {
                let args = js_sys::Object::new();
                let _ = js_sys::Reflect::set(&args, &"id".into(), &"wireshark".into());
                let _ = js_sys::Reflect::set(&args, &"accepted".into(), &true.into());
                let result = async {
                    let value = JsFuture::from(invoke("tool_install", args.into())).await?;
                    serde_wasm_bindgen::from_value::<Outcome>(value).map_err(JsValue::from)
                }
                .await;
                if !*live.borrow() {
                    return;
                }
                match result {
                Ok(outcome) if outcome.verified => status.set_text_content(Some(&format!("Wireshark détecté par WinGet / detected. Code: {}", outcome.exit_code))),
                Ok(outcome) => status.set_text_content(Some(&format!("Installation non vérifiée / not verified. Code: {}", outcome.exit_code))),
                Err(error) => status.set_text_content(Some(&format!("Installation non vérifiée / not verified: {}. Vérifie Windows : une installation native peut continuer après expiration du délai. / Check Windows: a native installer may continue after timeout.", error.as_string().unwrap_or_default()))),
            }
                let _ = b.remove_attribute("disabled");
            });
        }),
        listeners,
    )?;
    Ok(())
}
