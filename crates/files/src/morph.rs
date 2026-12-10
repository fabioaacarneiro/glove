//! A transição entre as visões, como no Finder: cada item sai de onde estava (o ícone
//! grande na grade, a linha da Lista, a coluna) e desliza até o lugar dele na visão
//! nova, mudando de tamanho no caminho. Ao abrir uma pasta, os itens novos crescem
//! até o lugar deles, um depois do outro. O resto da visão nova aparece por baixo
//! no fim do movimento.

use std::collections::HashMap;
use std::path::PathBuf;

use glove_ui::paint::draw::*;
use glove_ui::{Rect, Ui};

use crate::Entry;

/// Onde um item foi desenhado: o ícone (canto e lado) e o nome (começo, linha de base e
/// tamanho da letra), em coordenadas da janela.
#[derive(Clone)]
pub struct Spot {
    pub entry: Entry,
    pub x: f32,
    pub y: f32,
    pub s: f32,
    pub lx: f32,
    pub ly: f32,
    pub px: f32,
    pub name: String,
}

/// Quanto dura a troca de visão e a entrada dos itens de outra pasta.
pub const MORPH_MS: u64 = 380;
pub const ENTER_MS: u64 = 300;
/// O atraso máximo entre o primeiro e o último item que entra.
const STAGGER: f32 = 0.35;

/// Acelera e freia suave (cúbica), como os movimentos do Mac.
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// O lugar de um item no andamento `t` (0 a 1) entre `from` e `to`.
pub fn between(from: &Spot, to: &Spot, t: f32) -> (f32, f32, f32, f32, f32, f32) {
    (lerp(from.x, to.x, t), lerp(from.y, to.y, t), lerp(from.s, to.s, t), lerp(from.lx, to.lx, t), lerp(from.ly, to.ly, t), lerp(from.px, to.px, t))
}

/// O andamento do item `i` de `n` que entra (os primeiros saem antes).
pub fn staggered(k: f32, i: usize, n: usize) -> f32 {
    let d = if n > 1 { STAGGER * i as f32 / (n - 1) as f32 } else { 0.0 };
    ((k - d) / (1.0 - STAGGER)).clamp(0.0, 1.0)
}

/// Desenha cada item no lugar do momento, por cima da visão nova (que, durante o
/// movimento, é desenhada sem os ícones e os nomes). Sem véu: o resto da visão já está
/// lá, e os itens chegam para formá-la.
pub fn draw(ui: &mut Ui, area: Rect, from: &HashMap<PathBuf, Spot>, to: &[Spot], k: f32) {
    let t = ease_in_out(k);
    let old_clip = ui.c.clip();
    let sc = ui.c.scale;
    ui.c.set_clip(Some([(area.x * sc).floor() as i32, (area.y * sc).floor() as i32, ((area.x + area.w) * sc).ceil() as i32, ((area.y + area.h) * sc).ceil() as i32]));
    let ink = rgba(20, 20, 20, 255);
    let n = to.len();
    for (i, spot) in to.iter().enumerate() {
        // O nome na letra final (mudar o tamanho da letra a cada quadro custa e treme).
        let (x, y, s, lx, ly, name) = match from.get(&spot.entry.path) {
            Some(f) => {
                let (x, y, s, lx, ly, _) = between(f, spot, t);
                (x, y, s, lx, ly, true)
            }
            None => {
                // Entra crescendo a partir do meio do ícone.
                let ti = ease_in_out(staggered(k, i, n));
                if ti <= 0.0 {
                    continue;
                }
                let g = 0.6 + 0.4 * ti;
                let (cx, cy) = (spot.x + spot.s / 2.0, spot.y + spot.s / 2.0);
                let s = spot.s * g;
                let drop = (1.0 - ti) * 8.0;
                (cx - s / 2.0, cy - s / 2.0 + drop, s, spot.lx, spot.ly + drop, ti > 0.5)
            }
        };
        spot.entry.draw_icon(ui.c, ui.fonts, x, y, s);
        if name {
            ui.fonts.draw(ui.c, &spot.name, lx, ly, spot.px, false, ink);
        }
    }
    ui.c.set_clip(old_clip);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ease_is_symmetric() {
        assert_eq!(ease_in_out(0.0), 0.0);
        assert_eq!(ease_in_out(1.0), 1.0);
        assert!((ease_in_out(0.5) - 0.5).abs() < 1e-6);
        assert!(ease_in_out(0.25) < 0.25 && ease_in_out(0.75) > 0.75);
    }

    #[test]
    fn stagger_spreads_the_start() {
        assert_eq!(staggered(0.0, 0, 10), 0.0);
        assert!(staggered(0.2, 0, 10) > staggered(0.2, 9, 10));
        assert_eq!(staggered(0.2, 9, 10), 0.0);
        assert_eq!(staggered(1.0, 9, 10), 1.0);
        assert_eq!(staggered(1.0, 0, 1), 1.0);
    }
}
