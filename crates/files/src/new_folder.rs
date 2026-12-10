//! Nova Pasta: uma janela pequena pede o nome, já preenchido com "Pasta sem título"
//! (ou "Pasta sem título 1", "2"… se já existir) e escolhido para trocar digitando.
//! Enter ou Criar cria; Esc ou Cancelar fecha sem criar.

use std::path::PathBuf;

use glove_ui::paint::draw::*;
use glove_ui::{tr, ui::Key, Rect, Ui, WindowOptions};

use crate::Files;

/// Número da janela da Nova Pasta (a do Arquivos é a 0, a Olhada Rápida a 70).
pub const NEW_FOLDER_WIN: u32 = 71;

/// O pedido em andamento: onde criar, o nome escrito, se o campo acabou de abrir e o
/// problema com o nome (vazio, "/", já existe).
pub struct NewFolder {
    pub dir: PathBuf,
    pub name: String,
    pub first: bool,
    pub error: Option<String>,
}

pub fn window_options() -> WindowOptions {
    WindowOptions { title: tr!("Nova Pasta").into(), app_id: "glove.Files".into(), size: (380, 136), fixed: true, min_size: None }
}

impl Files {
    /// Arquivo ▸ Nova Pasta: abre a janela com o nome proposto.
    pub(crate) fn ask_new_folder(&mut self, ui: &mut Ui, dir: PathBuf) {
        let name = glove_config::arquivos::untitled_folder_name(&dir);
        self.new_folder = Some(NewFolder { dir, name, first: true, error: None });
        ui.open_window(NEW_FOLDER_WIN, window_options());
    }

    /// A janela da Nova Pasta.
    pub(crate) fn new_folder_ui(&mut self, ui: &mut Ui) {
        let Some(mut nf) = self.new_folder.take() else {
            ui.close = true;
            return;
        };
        let (w, h) = (ui.c.w, ui.c.h);
        ui.c.fill_rect(0.0, 0.0, w, h, &solid(ui.theme.body_b));
        if !ui.theme.modern {
            ui.c.pinstripes(0.0, 0.0, w, h, ui.theme.body_a, ui.theme.body_b);
        }
        ui.fonts.draw(ui.c, tr!("Nome da nova pasta:"), 18.0, 26.0, 13.0, true, rgba(20, 20, 20, 255));
        let len = nf.name.len();
        let before = nf.name.clone();
        let (_, mut create) = ui.text_field_in_selected(Rect::new(18.0, 36.0, w - 36.0, 22.0), &mut nf.name, nf.first, 0..len);
        if nf.name != before {
            nf.error = None;
        }
        nf.first = false;
        if let Some(e) = &nf.error {
            let e = ui.fonts.ellipsize(e, 11.0, false, w - 36.0);
            ui.fonts.draw(ui.c, &e, 18.0, 76.0, 11.0, false, rgba(170, 30, 30, 255));
        }
        let mut cancel = ui.keys().iter().any(|k| k.key == Key::Escape);
        ui.area(Rect::new(w - 210.0, h - 40.0, 90.0, 24.0), |ui| cancel |= ui.button(tr!("Cancelar")));
        ui.area(Rect::new(w - 110.0, h - 40.0, 90.0, 24.0), |ui| create |= ui.default_button(tr!("Criar")));
        if cancel {
            ui.close = true;
            ui.redraw_all_windows();
            return;
        }
        if create {
            match glove_config::arquivos::folder_name_problem(&nf.dir, &nf.name) {
                Some(e) => nf.error = Some(e),
                None => {
                    let path = nf.dir.join(nf.name.trim());
                    match std::fs::create_dir(&path) {
                        Ok(()) => {
                            self.message = None;
                            self.cache.clear();
                            self.selected = Some(path);
                            self.extra.clear();
                            self.reveal = true;
                            ui.close = true;
                            ui.redraw_all_windows();
                            return;
                        }
                        Err(e) => nf.error = Some(tr!("Não foi possível criar a pasta: {}", e)),
                    }
                }
            }
        }
        self.new_folder = Some(nf);
    }
}
