//! Desfoque atrás das janelas translúcidas (o protocolo `ext-background-effect-v1`): um app
//! diz que região da janela quer com o fundo desfocado (o Terminal com fundo translúcido, e
//! qualquer app de fora que fale o protocolo), e o compositor desenha embaixo dela, a cada
//! quadro, o que está atrás desfocado pela placa de vídeo.
//!
//! Custa pouco: o que está atrás é desenhado numa textura do tamanho da região com o seu
//! próprio controle de danos (só o que mudou atrás é desenhado de novo) e só é desfocado de
//! novo quando algo atrás mudou ou a janela mexeu; digitar no Terminal não desfoca nada.

use std::{collections::HashMap, sync::Mutex};

use smithay::{
    backend::renderer::{
        damage::OutputDamageTracker,
        element::{
            texture::TextureRenderElement,
            utils::{Relocate, RelocateRenderElement, RescaleRenderElement},
            Id, Kind,
        },
        gles::{GlesRenderer, GlesTexture},
        Bind, Offscreen, Renderer,
    },
    reexports::{
        wayland_protocols::ext::background_effect::v1::server::{
            ext_background_effect_manager_v1::{self as mgr, ExtBackgroundEffectManagerV1},
            ext_background_effect_surface_v1::{self as eff, ExtBackgroundEffectSurfaceV1},
        },
        wayland_server::{backend::ObjectId, protocol::wl_surface::WlSurface, Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource, Weak},
    },
    utils::{Buffer as BufferCoords, Logical, Physical, Point, Rectangle, Size, Transform},
    wayland::compositor::{get_region_attributes, with_states, RectangleKind},
};

use crate::state::Glove;

/// Quanto o fundo é reduzido antes do desfoque (mais rápido e mais macio) e o desfoque, em
/// pixels da textura reduzida.
const DOWN: i32 = 4;
const SIGMA: f32 = 5.0;

/// A região pedida (em coordenadas da superfície): a que vale e a que vem no próximo commit.
#[derive(Default)]
struct BlurState {
    pending: Option<Option<Rectangle<i32, Logical>>>,
    current: Option<Rectangle<i32, Logical>>,
}

type BlurData = Mutex<BlurState>;

pub fn create_global(dh: &DisplayHandle) {
    dh.create_global::<Glove, ExtBackgroundEffectManagerV1, ()>(1, ());
}

impl GlobalDispatch<ExtBackgroundEffectManagerV1, ()> for Glove {
    fn bind(_: &mut Self, _: &DisplayHandle, _: &Client, res: New<ExtBackgroundEffectManagerV1>, _: &(), init: &mut DataInit<'_, Self>) {
        let m = init.init(res, ());
        m.capabilities(mgr::Capability::Blur);
    }
}

impl Dispatch<ExtBackgroundEffectManagerV1, ()> for Glove {
    fn request(_: &mut Self, _: &Client, _: &ExtBackgroundEffectManagerV1, request: mgr::Request, _: &(), _: &DisplayHandle, init: &mut DataInit<'_, Self>) {
        if let mgr::Request::GetBackgroundEffect { id, surface } = request {
            init.init(id, surface.downgrade());
        }
    }
}

/// Muda o que vem no próximo commit da superfície.
fn set_pending(surface: &Weak<WlSurface>, region: Option<Rectangle<i32, Logical>>) {
    let Ok(s) = surface.upgrade() else { return };
    with_states(&s, |st| {
        st.data_map.insert_if_missing_threadsafe(BlurData::default);
        if let Some(d) = st.data_map.get::<BlurData>() {
            d.lock().unwrap().pending = Some(region);
        }
    });
}

impl Dispatch<ExtBackgroundEffectSurfaceV1, Weak<WlSurface>> for Glove {
    fn request(_: &mut Self, _: &Client, _: &ExtBackgroundEffectSurfaceV1, request: eff::Request, surface: &Weak<WlSurface>, _: &DisplayHandle, _: &mut DataInit<'_, Self>) {
        match request {
            eff::Request::SetBlurRegion { region } => {
                // A caixa do que foi somado (o que é tirado não conta: as janelas pedem um
                // retângulo, com os cantos arredondados da própria janela).
                let r = region.map(|r| {
                    let a = get_region_attributes(&r);
                    a.rects.iter().filter(|(k, _)| matches!(k, RectangleKind::Add)).map(|(_, r)| *r).reduce(|a, b| a.merge(b))
                });
                // Sem região (nula): nada desfocado.
                set_pending(surface, r.flatten());
            }
            eff::Request::Destroy => set_pending(surface, None),
            _ => {}
        }
    }
}

/// No commit da superfície: o que foi pedido passa a valer.
pub fn commit(surface: &WlSurface) {
    with_states(surface, |st| {
        if let Some(d) = st.data_map.get::<BlurData>() {
            let mut d = d.lock().unwrap();
            if let Some(p) = d.pending.take() {
                d.current = p;
            }
        }
    });
}

/// A região que `surface` quer desfocada agora (coordenadas dela).
pub fn region(surface: &WlSurface) -> Option<Rectangle<i32, Logical>> {
    with_states(surface, |st| st.data_map.get::<BlurData>().and_then(|d| d.lock().unwrap().current)).filter(|r| r.size.w > 0 && r.size.h > 0)
}

/// A região que a janela `w` quer desfocada (da superfície dela).
pub fn region_of(w: &smithay::desktop::Window) -> Option<Rectangle<i32, Logical>> {
    use smithay::wayland::seat::WaylandFocus;
    w.wl_surface().and_then(|s| region(&s))
}

/// O que se guarda de uma janela desfocada entre os quadros.
pub struct Cache {
    back: GlesTexture,
    px: (i32, i32),
    damage: OutputDamageTracker,
    blurred: Option<(GlesTexture, Id)>,
    /// The textures of the blur's passes, kept for the next time.
    passes: Vec<GlesTexture>,
    /// Onde a região estava na última vez (mexeu: desfoca de novo).
    at: Rectangle<i32, Physical>,
    /// A região desfocada, relativa à superfície.
    region: Rectangle<i32, Logical>,
    seen: bool,
}

#[derive(Default)]
/// The windows' (by surface and monitor) and the Glove's own pieces' (by a number of its own).
pub struct Caches(pub HashMap<(ObjectId, (i32, i32)), Cache>, pub HashMap<(u8, (i32, i32)), Cache>);

/// Uma janela que quer o fundo desfocado neste quadro: onde ele entra na lista (logo atrás
/// dela) e onde começa o que está atrás dela.
pub struct Job {
    pub window: smithay::desktop::Window,
    pub insert_at: usize,
    pub below_from: usize,
    /// O canto da superfície, relativo ao monitor.
    pub origin: Point<i32, Logical>,
    /// O canto do monitor (cada monitor guarda o seu fundo da janela).
    pub monitor: (i32, i32),
}

/// O fundo desfocado de cada janela de `jobs`, já posto em `out` (desenhado só quando o que
/// está atrás mudou).
pub fn blurred_behind<E: smithay::backend::renderer::element::RenderElement<GlesRenderer>>(renderer: &mut GlesRenderer, caches: &mut Caches, sc: f64, out: &[E], job: &Job) -> Option<(TextureRenderElement<GlesTexture>, Rectangle<i32, Physical>)> {
    use smithay::wayland::seat::WaylandFocus;
    let surface = job.window.wl_surface()?.into_owned();
    let r = region(&surface)?;
    let lr = Rectangle::<f64, Logical>::new((job.origin.x as f64 + r.loc.x as f64, job.origin.y as f64 + r.loc.y as f64).into(), (r.size.w as f64, r.size.h as f64).into());
    let key = (surface.id(), job.monitor);
    let fresh = caches.0.get(&key).is_none_or(|c| c.px != half(lr, sc));
    if fresh {
        caches.0.insert(key.clone(), new_cache(renderer, lr, sc, r)?);
    }
    let c = caches.0.get_mut(&key)?;
    c.region = r;
    blur_into(renderer, c, sc, &out[job.below_from.min(out.len())..], lr, None)
}

/// A piece of the Glove itself (the menu bar, the glass of the Dock) with what is behind it
/// blurred: `rect` on the monitor, `below` what is drawn behind it. `alpha`: how much of it
/// shows (the Dock fading out).
pub fn blurred_chrome<E: smithay::backend::renderer::element::RenderElement<GlesRenderer>>(renderer: &mut GlesRenderer, caches: &mut Caches, sc: f64, below: &[E], key: (u8, (i32, i32)), rect: Rectangle<f64, Logical>, alpha: Option<f32>) -> Option<(TextureRenderElement<GlesTexture>, Rectangle<i32, Physical>)> {
    let fresh = caches.1.get(&key).is_none_or(|c| c.px != half(rect, sc));
    if fresh {
        let r = Rectangle::<i32, Logical>::from_size((rect.size.w.round() as i32, rect.size.h.round() as i32).into());
        caches.1.insert(key, new_cache(renderer, rect, sc, r)?);
    }
    let c = caches.1.get_mut(&key)?;
    blur_into(renderer, c, sc, below, rect, alpha)
}

/// What is behind is drawn at half the size (a quarter of the pixels): the blur hides it.
fn half(lr: Rectangle<f64, Logical>, sc: f64) -> (i32, i32) {
    let at = lr.to_physical(sc).to_i32_round::<i32>();
    (((at.size.w + 1) / 2).max(1), ((at.size.h + 1) / 2).max(1))
}

fn new_cache(renderer: &mut GlesRenderer, lr: Rectangle<f64, Logical>, sc: f64, region: Rectangle<i32, Logical>) -> Option<Cache> {
    let px = half(lr, sc);
    let back: GlesTexture = renderer.create_buffer(smithay::backend::allocator::Fourcc::Abgr8888, Size::<i32, BufferCoords>::from(px)).ok()?;
    Some(Cache { back, px, damage: OutputDamageTracker::new(px, sc, Transform::Normal), blurred: None, passes: Vec::new(), at: lr.to_physical(sc).to_i32_round::<i32>(), region, seen: true })
}

/// `below` drawn into the cache's texture (only what changed) and blurred again when it
/// changed or moved; the element of the blurred picture over `lr`.
fn blur_into<E: smithay::backend::renderer::element::RenderElement<GlesRenderer>>(renderer: &mut GlesRenderer, c: &mut Cache, sc: f64, below: &[E], lr: Rectangle<f64, Logical>, alpha: Option<f32>) -> Option<(TextureRenderElement<GlesTexture>, Rectangle<i32, Physical>)> {
    let at = lr.to_physical(sc).to_i32_round::<i32>();
    if at.size.w < 2 || at.size.h < 2 {
        return None;
    }
    let px = c.px;
    c.seen = true;
    // O que está atrás, levado para o canto da textura.
    let below: Vec<RescaleRenderElement<RelocateRenderElement<&E>>> = below
        .iter()
        .map(|e| RescaleRenderElement::from_element(RelocateRenderElement::from_element(e, Point::<i32, Physical>::from((-at.loc.x, -at.loc.y)), Relocate::Relative), Point::<i32, Physical>::from((0, 0)), 0.5))
        .collect();
    let changed = {
        let mut fb = renderer.bind(&mut c.back).ok()?;
        match c.damage.render_output(renderer, &mut fb, 1, &below, [0.0, 0.0, 0.0, 1.0]) {
            Ok(res) => res.damage.is_some_and(|d| !d.is_empty()),
            Err(_) => return None,
        }
    };
    if changed || c.blurred.is_none() || c.at != at {
        let small = ((at.size.w / DOWN).max(1), (at.size.h / DOWN).max(1));
        if let Some(t) = crate::gpuchrome::blur_kept(renderer, &c.back, px, small, SIGMA, 0.0, &mut c.passes) {
            c.blurred = Some((t, Id::new()));
        }
        c.at = at;
    }
    let (tex, id) = c.blurred.clone()?;
    // All of the small blurred picture, stretched over the region (smoothed by the GPU).
    let ts = smithay::backend::renderer::Texture::size(&tex);
    let src = Rectangle::<f64, Logical>::from_size((ts.w as f64, ts.h as f64).into());
    let size = Size::<i32, Logical>::from((lr.size.w.round() as i32, lr.size.h.round() as i32));
    let el = TextureRenderElement::from_static_texture(id, renderer.context_id(), lr.loc.to_physical(sc), tex, 1, Transform::Normal, alpha, Some(src), Some(size), None, Kind::Unspecified);
    Some((el, at))
}

/// O último fundo desfocado de `surface` e a região dele (relativa à superfície), para
/// quando ela é desenhada sem o que está atrás (o Exposé, o fechar): fica guardado mais um
/// quadro.
pub fn kept(caches: &mut Caches, surface: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface) -> Option<(GlesTexture, Id, Rectangle<i32, Logical>)> {
    let id = surface.id();
    let mut found = None;
    for (k, c) in caches.0.iter_mut() {
        if k.0 == id {
            c.seen = true;
            if found.is_none() {
                found = c.blurred.as_ref().map(|(t, i)| (t.clone(), i.clone(), c.region));
            }
        }
    }
    found
}

/// Esquece o que não apareceu neste quadro do monitor `monitor` (janelas fechadas, sem
/// desfoque ou que saíram dele).
pub fn sweep(caches: &mut Caches, monitor: (i32, i32)) {
    caches.0.retain(|k, c| k.1 != monitor || std::mem::replace(&mut c.seen, false));
    caches.1.retain(|k, c| k.1 != monitor || std::mem::replace(&mut c.seen, false));
}
