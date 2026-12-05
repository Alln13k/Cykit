use super::{catalog::listen, element, invoke, Listener};
use std::{cell::Cell, cell::RefCell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::Element;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Session {
    id: i64,
    title: String,
    created_at: i64,
    elapsed_seconds: i64,
    completed_at: Option<i64>,
}

fn icon(parent: &Element, paths: &[&str]) -> Result<(), JsValue> {
    let doc = parent.owner_document().ok_or("documentUnavailable")?;
    let svg = doc.create_element_ns(Some("http://www.w3.org/2000/svg"), "svg")?;
    for (name, value) in [
        ("width", "17"),
        ("height", "17"),
        ("viewBox", "0 0 24 24"),
        ("fill", "none"),
        ("stroke", "currentColor"),
        ("stroke-width", "2"),
        ("stroke-linecap", "round"),
        ("stroke-linejoin", "round"),
        ("aria-hidden", "true"),
    ] {
        svg.set_attribute(name, value)?;
    }
    for d in paths {
        let path = doc.create_element_ns(Some("http://www.w3.org/2000/svg"), "path")?;
        path.set_attribute("d", d)?;
        svg.append_child(&path)?;
    }
    parent.append_child(&svg)?;
    Ok(())
}

#[wasm_bindgen]
pub struct Dashboard {
    root: Element,
    alive: Rc<Cell<bool>>,
    listeners: Rc<RefCell<Vec<(String, Listener)>>>,
}

#[wasm_bindgen]
impl Dashboard {
    #[wasm_bindgen(constructor)]
    pub fn new(root: Element, english: bool, weekly_goal: u32) -> Result<Dashboard, JsValue> {
        let alive = Rc::new(Cell::new(true));
        let listeners = Rc::new(RefCell::new(Vec::new()));
        let welcome = element(&root, "section", "welcome pane", "")?;
        welcome.set_attribute("aria-labelledby", "welcome-heading")?;
        let hero = element(&welcome, "div", "", "")?;
        let evening = js_sys::Date::new_0().get_hours() >= 18;
        element(
            &hero,
            "p",
            "greeting",
            match (evening, english) {
                (false, false) => "Bonjour.",
                (true, false) => "Bonsoir.",
                (false, true) => "Hello.",
                (true, true) => "Good evening.",
            },
        )?;
        element(
            &hero,
            "h1",
            "",
            if english {
                "It starts here."
            } else {
                "Tout commence ici."
            },
        )?
        .set_id("welcome-heading");
        element(
            &hero,
            "p",
            "lede",
            if english {
                "Find your CTF workspaces and prepare your next learning sessions."
            } else {
                "Retrouve tes espaces CTF et prépare tes prochaines sessions d’apprentissage."
            },
        )?;
        let open = element(&hero, "a", "primary", "")?;
        open.set_attribute("href", "#espaces")?;
        // Same Lucide folder glyph used by the transitional React view.
        icon(&open, &["M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2", "M8 10v4", "M12 10v2", "M16 10v6"])?;
        element(
            &open,
            "span",
            "",
            if english {
                "Browse CTF workspaces"
            } else {
                "Voir les espaces CTF"
            },
        )?;
        let grid = element(&root, "div", "dashboard-grid", "")?;
        let week = element(&grid, "section", "about pane", "")?;
        element(
            &week,
            "h2",
            "",
            if english {
                "This week"
            } else {
                "Cette semaine"
            },
        )?;
        let figures = element(&week, "dl", "week-figures", "")?;
        let mut values = Vec::new();
        for label in [
            if english {
                "Weekly goal"
            } else {
                "Objectif hebdomadaire"
            },
            if english {
                "Completed CTFs"
            } else {
                "CTF terminés"
            },
            if english { "Total time" } else { "Temps total" },
        ] {
            let figure = element(&figures, "div", "", "")?;
            element(&figure, "dt", "", label)?;
            values.push(element(&figure, "dd", "", "—")?);
        }
        let progress = element(&week, "progress", "", "")?;
        progress.set_attribute(
            "aria-label",
            if english {
                "Weekly goal"
            } else {
                "Objectif hebdomadaire"
            },
        )?;
        progress.set_attribute("max", &weekly_goal.max(1).to_string())?;
        progress.set_attribute("value", "0")?;
        let recent = element(&grid, "section", "about pane", "")?;
        element(
            &recent,
            "h2",
            "",
            if english {
                "Recent sessions"
            } else {
                "Sessions récentes"
            },
        )?;
        let rows = element(&recent, "div", "", "")?;
        element(
            &rows,
            "p",
            "empty-row",
            if english {
                "Loading…"
            } else {
                "Chargement…"
            },
        )?;
        let platforms = element(&grid, "section", "about pane platform-card", "")?;
        element(
            &platforms,
            "h2",
            "",
            if english {
                "Learning platforms"
            } else {
                "Plateformes d’apprentissage"
            },
        )?;
        let links = element(&platforms, "div", "platforms", "")?;
        let error = element(&platforms, "p", "inline-error", "")?;
        error.set_attribute("role", "status")?;
        for (name, platform) in [
            ("Root-Me", "rootMe"),
            ("Hack The Box", "hackTheBox"),
            ("TryHackMe", "tryHackMe"),
        ] {
            let button = element(&links, "button", "secondary", name)?;
            icon(&button, &["M7 17 17 7", "M7 7h10v10"])?;
            let status = error.clone();
            let live = alive.clone();
            listen(
                &button,
                "click",
                Closure::new(move |_| {
                    let args = js_sys::Object::new();
                    let _ = js_sys::Reflect::set(&args, &"platform".into(), &platform.into());
                    let status = status.clone();
                    let live = live.clone();
                    spawn_local(async move {
                        let result = JsFuture::from(invoke("open_platform", args.into())).await;
                        if live.get() {
                            status.set_text_content(Some(if result.is_ok() {
                                ""
                            } else if english {
                                "Could not open the platform in the system browser."
                            } else {
                                "Impossible d’ouvrir la plateforme dans le navigateur système."
                            }));
                        }
                    });
                }),
                &listeners,
            )?;
        }
        let live = alive.clone();
        spawn_local(async move {
            let result = async {
                let value = JsFuture::from(invoke("session_list", JsValue::NULL)).await?;
                let sessions: Vec<Session> = serde_wasm_bindgen::from_value(value)?;
                if !live.get() {
                    return Ok::<(), JsValue>(());
                }
                let week = js_sys::Date::new_0();
                week.set_hours(0);
                week.set_minutes(0);
                week.set_seconds(0);
                week.set_milliseconds(0);
                let day = week.get_date();
                let offset = (week.get_day() + 6) % 7;
                if day >= offset {
                    week.set_date(day - offset);
                } else {
                    week.set_date(0);
                    week.set_date(week.get_date() - (offset - day));
                }
                let minutes = sessions
                    .iter()
                    .filter(|s| s.created_at as f64 * 1000.0 >= week.get_time())
                    .map(|s| s.elapsed_seconds.max(0))
                    .sum::<i64>()
                    / 60;
                let total = sessions
                    .iter()
                    .map(|s| s.elapsed_seconds.max(0))
                    .sum::<i64>()
                    / 60;
                values[0].set_text_content(Some(&format!("{minutes} / {weekly_goal} min")));
                values[1].set_text_content(Some(
                    &sessions
                        .iter()
                        .filter(|s| s.completed_at.is_some())
                        .count()
                        .to_string(),
                ));
                values[2].set_text_content(Some(&format!("{total} min")));
                progress.set_attribute("value", &minutes.min(weekly_goal as i64).to_string())?;
                rows.set_text_content(None);
                if sessions.is_empty() {
                    element(
                        &rows,
                        "p",
                        "empty-row",
                        if english {
                            "No sessions yet."
                        } else {
                            "Aucune session pour le moment."
                        },
                    )?;
                }
                for session in sessions.iter().take(5) {
                    let row = element(&rows, "p", "empty-row", "")?;
                    icon(
                        &row,
                        &["M3 12a9 9 0 1 0 2.64-6.36L3 8", "M3 3v5h5", "M12 7v5l3 2"],
                    )?;
                    element(
                        &row,
                        "span",
                        "",
                        &if session.title.is_empty() {
                            format!("CTF #{}", session.id)
                        } else {
                            session.title.clone()
                        },
                    )?;
                }
                Ok(())
            }
            .await;
            if live.get() && result.is_err() {
                error.set_text_content(Some(if english {
                    "Local sessions are unavailable."
                } else {
                    "Les sessions locales sont indisponibles."
                }));
            }
        });
        Ok(Dashboard {
            root,
            alive,
            listeners,
        })
    }
}

impl Drop for Dashboard {
    fn drop(&mut self) {
        self.alive.set(false);
        for (event, (node, listener)) in self.listeners.borrow().iter() {
            let _ =
                node.remove_event_listener_with_callback(event, listener.as_ref().unchecked_ref());
        }
        self.root.set_text_content(None);
    }
}
