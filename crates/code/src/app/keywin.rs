//! The window of one shortcut (Preferências ▸ Atalhos ▸ a click on a command): what it is now
//! and what it was by default, and Trocar (record the new keys, one or two in a row), Restaurar
//! o Padrão and Limpar. Written in the keymap.json, as the Zed writes it.

use super::commands;
use crate::core::settings;
use glove_config::tr;
use glove_ui::{Rect, Ui, WindowOptions};
use std::collections::{HashMap, HashSet};

pub const WIN: u32 = 12;

pub fn window() -> WindowOptions {
    WindowOptions { title: tr!("Atalho").into(), app_id: "glove.Code".into(), size: (500, 330), fixed: false, min_size: Some((420, 300)) }
}

pub enum Done {
    None,
    Close,
    /// The keymap.json changed (the app reads the shortcuts again).
    Changed,
}

/// The keymap now (the defaults with the keymap.json) and the file's own combos.
struct Keymap {
    map: HashMap<String, &'static str>,
    user: HashSet<String>,
}

fn load() -> Keymap {
    let user = settings::load_keymap(&settings::keymap_path());
    Keymap { map: commands::keymap(&user), user: user.iter().map(|(c, _)| commands::canonical(c)).collect() }
}

/// The shortcuts of `id` now, sorted.
fn keys_of(map: &HashMap<String, &'static str>, id: &str) -> Vec<String> {
    let mut k: Vec<String> = map.iter().filter(|(_, v)| **v == id).map(|(k, _)| k.clone()).collect();
    k.sort();
    k
}

/// The command `id` was changed by the person: a shortcut of it is in the file, or a default
/// of it was taken away.
pub fn changed(map: &HashMap<String, &'static str>, user: &HashSet<String>, c: &commands::Cmd) -> bool {
    keys_of(map, c.id).iter().any(|k| user.contains(k)) || c.keys.iter().any(|k| user.contains(&commands::canonical(k)))
}

pub fn title_of(id: &str) -> &'static str {
    commands::all().into_iter().find(|c| c.id == id).map(|c| c.title).unwrap_or("")
}

pub struct KeyWin {
    pub id: &'static str,
    km: Keymap,
    /// Recording: the keys pressed so far (one, or two for a chord).
    recording: Option<Vec<String>>,
    msg: String,
}

impl KeyWin {
    pub fn new(id: &'static str) -> Self {
        Self { id, km: load(), recording: None, msg: String::new() }
    }

    fn cmd(&self) -> Option<commands::Cmd> {
        commands::all().into_iter().find(|c| c.id == self.id)
    }

    /// `combo` becomes the only shortcut of the command (one per command, as in the VS Code);
    /// the command that had it loses it.
    fn set(&mut self, combo: &str) -> Result<(), String> {
        let file = settings::keymap_path();
        let zed = self.cmd().and_then(|c| c.zed.first().copied()).unwrap_or(self.id);
        let mut res = Ok(());
        for k in keys_of(&self.km.map, self.id).iter().filter(|k| *k != combo) {
            res = res.and(settings::set_binding(&file, k, None));
        }
        res.and(settings::set_binding(&file, combo, Some(zed))).map_err(|e| e.to_string())
    }

    fn clear(&mut self) -> Result<(), String> {
        let file = settings::keymap_path();
        keys_of(&self.km.map, self.id).iter().try_for_each(|k| settings::set_binding(&file, k, None)).map_err(|e| e.to_string())
    }

    /// Out of the file: the command's shortcuts there and the defaults taken away.
    fn reset(&mut self) -> Result<(), String> {
        let file = settings::keymap_path();
        let Some(c) = self.cmd() else { return Ok(()) };
        let mut list: Vec<String> = keys_of(&self.km.map, self.id).into_iter().filter(|k| self.km.user.contains(k)).collect();
        list.extend(c.keys.iter().map(|k| commands::canonical(k)));
        list.iter().try_for_each(|k| settings::reset_binding(&file, k)).map_err(|e| e.to_string())
    }

    pub fn ui(&mut self, ui: &mut Ui) -> Done {
        let Some(c) = self.cmd() else { return Done::Close };
        let (w, h) = (ui.c.w, ui.c.h);
        let text = ui.theme.text;
        let dim = if ui.theme.dark { glove_ui::paint::draw::rgba(160, 160, 168, 255) } else { glove_ui::paint::draw::rgba(105, 105, 112, 255) };
        let mut out = Done::None;
        let keys = keys_of(&self.km.map, self.id);
        let pretty = |l: &[String]| if l.is_empty() { tr!("nenhum").to_string() } else { l.iter().map(|k| commands::pretty(k)).collect::<Vec<_>>().join(", ") };
        let defaults: Vec<String> = c.keys.iter().map(|k| commands::canonical(k)).collect();
        // Recording: each key (not a modifier alone) goes in; a third starts again. Esc gives up.
        if let Some(got) = &mut self.recording {
            ui.drop_focus();
            for k in ui.keys().iter().map(|k| k.combo.clone()).filter(|c| !super::is_modifier(c)) {
                if k == "Escape" {
                    self.recording = None;
                    self.msg.clear();
                    break;
                }
                if got.len() == 2 {
                    got.clear();
                }
                got.push(commands::canonical(&k));
            }
            ui.redraw = true;
        }
        let pad = 18.0;
        let mut y = pad;
        let line = |ui: &mut Ui, t: &str, px: f32, bold: bool, color: glove_ui::paint::Color, y: &mut f32| {
            for l in glove_ui::paint::chrome::wrap_lines(ui.fonts, t, px, bold, w - 2.0 * pad) {
                ui.fonts.draw(ui.c, &l, pad, *y + px, px, bold, color);
                *y += px + 6.0;
            }
        };
        line(ui, c.title, 14.0, true, text, &mut y);
        y += 6.0;
        line(ui, &tr!("Atalho agora: {}", pretty(&keys)), 12.5, false, text, &mut y);
        line(ui, &tr!("Atalho de fábrica: {}", pretty(&defaults)), 12.0, false, dim, &mut y);
        y += 10.0;
        if let Some(got) = self.recording.clone() {
            let shown = if got.is_empty() { tr!("Aperte as teclas…").to_string() } else { got.iter().map(|k| commands::pretty(k)).collect::<Vec<_>>().join(" ") };
            let r = Rect::new(pad, y, w - 2.0 * pad, 40.0);
            ui.c.fill_rect(r.x, r.y, r.w, r.h, &glove_ui::paint::draw::solid(glove_ui::paint::draw::with_alpha(ui.theme.accent, 0.14)));
            ui.fonts.draw(ui.c, &shown, r.x + 12.0, r.y + 26.0, 15.0, true, text);
            y += 52.0;
            line(ui, tr!("Para uma combinação de duas (Ctrl+K Ctrl+D), aperte a segunda logo depois. Esc desiste."), 11.5, false, dim, &mut y);
            let combo = got.join(" ");
            if let Some(other) = self.km.map.get(&combo).copied().filter(|o| *o != self.id) {
                line(ui, &tr!("{} hoje é de \"{}\": passa a ser deste.", commands::pretty(&combo), title_of(other)), 12.0, false, text, &mut y);
            }
            let by = h - 46.0;
            let mut cancel = false;
            let mut usar = false;
            ui.area(Rect::new(w - 230.0, by, 220.0, 32.0), |ui| {
                ui.horizontal(|ui| {
                    cancel = ui.button(tr!("Cancelar"));
                    ui.set_active(!got.is_empty());
                    usar = ui.default_button(tr!("Usar"));
                    ui.set_active(true);
                });
            });
            if cancel {
                self.recording = None;
            } else if usar && !got.is_empty() {
                let was = self.km.map.get(&combo).copied().filter(|o| *o != self.id);
                match self.set(&combo) {
                    Err(e) => self.msg = e,
                    Ok(()) => {
                        self.msg = was.map(|o| tr!("\"{}\" ficou sem esse atalho.", title_of(o)).to_string()).unwrap_or_default();
                        out = Done::Changed;
                    }
                }
                self.recording = None;
                self.km = load();
            }
            return out;
        }
        if !self.msg.is_empty() {
            let m = self.msg.clone();
            line(ui, &m, 12.0, false, text, &mut y);
        }
        let changed = changed(&self.km.map, &self.km.user, &c);
        let by = h - 46.0;
        let (mut trocar, mut padrao, mut limpar, mut fechar) = (false, false, false, false);
        ui.area(Rect::new(pad - 4.0, by, w - 2.0 * pad + 8.0, 32.0), |ui| {
            ui.horizontal(|ui| {
                trocar = ui.default_button(tr!("Trocar…"));
                ui.set_active(changed);
                padrao = ui.button(tr!("Restaurar o Padrão"));
                ui.set_active(!keys.is_empty());
                limpar = ui.button(tr!("Limpar"));
                ui.set_active(true);
            });
        });
        ui.area(Rect::new(w - 100.0, by, 90.0, 32.0), |ui| {
            fechar = ui.button(tr!("Fechar"));
        });
        fechar |= ui.keys().iter().any(|k| k.combo == "Escape");
        if trocar {
            self.recording = Some(Vec::new());
            self.msg.clear();
            ui.redraw = true;
        }
        let res = if padrao {
            Some(self.reset())
        } else if limpar {
            Some(self.clear())
        } else {
            None
        };
        if let Some(r) = res {
            match r {
                Ok(()) => {
                    self.msg.clear();
                    out = Done::Changed;
                }
                Err(e) => self.msg = e,
            }
            self.km = load();
            ui.redraw = true;
        }
        if fechar {
            return Done::Close;
        }
        out
    }
}
