use super::{element, invoke, Listener};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Element, HtmlInputElement, HtmlSelectElement};

#[derive(serde::Deserialize)]
struct Tool {
    id: String,
    name: String,
    category: String,
    description: String,
    example: String,
    explanation: String,
    platforms: String,
    favorite: bool,
}

fn filter(root: &Element) -> Result<(), JsValue> {
    let search: HtmlInputElement = root
        .query_selector(".tool-search")?
        .ok_or("searchMissing")?
        .dyn_into()?;
    let category: HtmlSelectElement = root
        .query_selector(".tool-category")?
        .ok_or("categoryMissing")?
        .dyn_into()?;
    let favorites: HtmlInputElement = root
        .query_selector(".tool-only-favorites")?
        .ok_or("favoritesMissing")?
        .dyn_into()?;
    let rows = root.query_selector_all(".tool-card")?;
    for i in 0..rows.length() {
        let row: Element = rows.item(i).ok_or("rowMissing")?.dyn_into()?;
        let matches = row
            .get_attribute("data-search")
            .unwrap_or_default()
            .contains(&search.value().to_lowercase())
            && (category.value() == "all"
                || row.get_attribute("data-category").as_deref()
                    == Some(category.value().as_str()))
            && (!favorites.checked()
                || row.get_attribute("data-favorite").as_deref() == Some("true"));
        if matches {
            row.remove_attribute("hidden")?;
        } else {
            row.set_attribute("hidden", "")?;
        }
    }
    Ok(())
}

pub(super) fn listen(
    node: &Element,
    event: &str,
    callback: Closure<dyn FnMut(web_sys::Event)>,
    listeners: &Rc<RefCell<Vec<(String, Listener)>>>,
) -> Result<(), JsValue> {
    node.add_event_listener_with_callback(event, callback.as_ref().unchecked_ref())?;
    listeners
        .borrow_mut()
        .push((event.to_owned(), (node.clone(), callback)));
    Ok(())
}

#[wasm_bindgen]
pub struct Catalog {
    root: Element,
    alive: Rc<RefCell<bool>>,
    listeners: Rc<RefCell<Vec<(String, Listener)>>>,
}

#[wasm_bindgen]
impl Catalog {
    #[wasm_bindgen(constructor)]
    pub fn new(root: Element, english: bool) -> Result<Catalog, JsValue> {
        let listeners = Rc::new(RefCell::new(Vec::new()));
        let alive = Rc::new(RefCell::new(true));
        element(&root, "h1", "page-header", "Toolbox")?;
        let controls = element(&root, "div", "about pane catalog-controls", "")?;
        let search = element(
            &element(
                &controls,
                "label",
                "field",
                if english { "Search" } else { "Rechercher" },
            )?,
            "input",
            "tool-search",
            "",
        )?;
        search.set_attribute("type", "search")?;
        let category = element(
            &element(
                &controls,
                "label",
                "field",
                if english { "Category" } else { "Catégorie" },
            )?,
            "select",
            "tool-category",
            "",
        )?;
        for (value, label) in [
            ("all", if english { "All" } else { "Toutes" }),
            ("Réseau", if english { "Network" } else { "Réseau" }),
            ("Système", if english { "System" } else { "Système" }),
            ("Données", if english { "Data" } else { "Données" }),
        ] {
            element(&category, "option", "", label)?.set_attribute("value", value)?;
        }
        let favorite_label = element(
            &controls,
            "label",
            "check",
            if english {
                "Favorites only"
            } else {
                "Favoris uniquement"
            },
        )?;
        let favorites = element(&favorite_label, "input", "tool-only-favorites", "")?;
        favorites.set_attribute("type", "checkbox")?;
        for (node, event) in [
            (search, "input"),
            (category, "change"),
            (favorites, "change"),
        ] {
            let r = root.clone();
            listen(
                &node,
                event,
                Closure::new(move |_| {
                    let _ = filter(&r);
                }),
                &listeners,
            )?;
        }
        let status = element(
            &root,
            "p",
            "catalog-status",
            if english {
                "Loading…"
            } else {
                "Chargement…"
            },
        )?;
        status.set_attribute("role", "status")?;
        let grid = element(&root, "div", "catalog-grid", "")?;
        let r = root.clone();
        let live = alive.clone();
        let handlers = listeners.clone();
        spawn_local(async move {
            let result = async {
                let value = JsFuture::from(invoke("tool_catalog", {
                    let args = js_sys::Object::new();
                    js_sys::Reflect::set(&args, &"english".into(), &english.into())?;
                    args.into()
                }))
                .await?;
                let tools: Vec<Tool> = serde_wasm_bindgen::from_value(value)?;
                if !*live.borrow() {
                    return Ok::<(), JsValue>(());
                }
                for tool in tools {
                    let card = element(&grid, "article", "about pane tool-card", "")?;
                    card.set_attribute("data-id", &tool.id)?;
                    card.set_attribute("data-category", &tool.category)?;
                    card.set_attribute(
                        "data-search",
                        &format!("{} {} {}", tool.name, tool.category, tool.description)
                            .to_lowercase(),
                    )?;
                    card.set_attribute(
                        "data-favorite",
                        if tool.favorite { "true" } else { "false" },
                    )?;
                    let heading = element(&card, "div", "tool-heading", "")?;
                    let logo = element(&heading, "img", "tool-logo", "")?;
                    logo.set_attribute("src", &format!("/tool-logos/{}.png", tool.id))?;
                    logo.set_attribute("alt", &format!("{} — logo officiel", tool.name))?;
                    logo.set_attribute("width", "36")?;
                    logo.set_attribute("height", "36")?;
                    element(&heading, "h2", "", &tool.name)?;
                    element(&card, "p", "", &tool.description)?;
                    element(&card, "p", "tool-platforms", &tool.platforms)?;
                    element(&card, "pre", "tool-example", &tool.example)?;
                    element(&card, "p", "", &tool.explanation)?;
                    let actions = element(&card, "div", "platforms", "")?;
                    if tool.id == "wireshark" {
                        super::installation::attach(
                            &actions,
                            &status,
                            &handlers,
                            live.clone(),
                            english,
                        )?;
                    }
                    let favorite = element(
                        &actions,
                        "button",
                        "secondary tool-favorite",
                        if english {
                            "★ Favorite"
                        } else {
                            "★ Favori"
                        },
                    )?;
                    favorite.set_attribute(
                        "aria-pressed",
                        if tool.favorite { "true" } else { "false" },
                    )?;
                    let b = favorite.clone();
                    let c = card.clone();
                    let id = tool.id.clone();
                    let root = r.clone();
                    let live = live.clone();
                    listen(
                        &favorite,
                        "click",
                        Closure::new(move |_| {
                            if b.has_attribute("disabled") {
                                return;
                            }
                            let _ = b.set_attribute("disabled", "");
                            let favorite =
                                c.get_attribute("data-favorite").as_deref() != Some("true");
                            let args = js_sys::Object::new();
                            let _ = js_sys::Reflect::set(&args, &"id".into(), &id.clone().into());
                            let _ =
                                js_sys::Reflect::set(&args, &"favorite".into(), &favorite.into());
                            let b = b.clone();
                            let c = c.clone();
                            let root = root.clone();
                            let live = live.clone();
                            spawn_local(async move {
                                let result =
                                    JsFuture::from(invoke("tool_favorite", args.into())).await;
                                if !*live.borrow() {
                                    return;
                                }
                                if result.is_ok() {
                                    let value = if favorite { "true" } else { "false" };
                                    let _ = c.set_attribute("data-favorite", value);
                                    let _ = b.set_attribute("aria-pressed", value);
                                    let _ = filter(&root);
                                } else if let Ok(Some(status)) =
                                    root.query_selector(".catalog-status")
                                {
                                    status.set_text_content(Some(
                                        "Favori indisponible / Favorite unavailable",
                                    ));
                                }
                                let _ = b.remove_attribute("disabled");
                            });
                        }),
                        &handlers,
                    )?;
                    let open = element(
                        &actions,
                        "button",
                        "secondary tool-open",
                        if english {
                            "Official website ↗"
                        } else {
                            "Site officiel ↗"
                        },
                    )?;
                    let id = tool.id;
                    listen(
                        &open,
                        "click",
                        Closure::new(move |_| {
                            let args = js_sys::Object::new();
                            let _ = js_sys::Reflect::set(&args, &"id".into(), &id.clone().into());
                            spawn_local(async move {
                                let _ = JsFuture::from(invoke("tool_open", args.into())).await;
                            });
                        }),
                        &handlers,
                    )?;
                }
                filter(&r)?;
                Ok(())
            }
            .await;
            if *live.borrow() {
                status.set_text_content(Some(if result.is_ok() {
                    ""
                } else {
                    "Catalogue indisponible / Catalog unavailable"
                }));
            }
        });
        Ok(Catalog {
            root,
            alive,
            listeners,
        })
    }
}

impl Drop for Catalog {
    fn drop(&mut self) {
        *self.alive.borrow_mut() = false;
        for (event, (node, handler)) in self.listeners.borrow().iter() {
            let _ =
                node.remove_event_listener_with_callback(event, handler.as_ref().unchecked_ref());
        }
        self.root.set_text_content(None);
    }
}
