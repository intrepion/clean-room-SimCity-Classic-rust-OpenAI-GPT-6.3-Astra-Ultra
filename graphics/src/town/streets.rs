use super::{INK, Kind, LINEN, Mesh};
use ebbstreet_engine::sandbox::Tile;

pub(super) fn paint(m: &mut Mesh, adjacent: [Kind; 4], tile: Tile, x: u32, y: u32, time: f32) {
    let arms @ [w, n, e, s] = adjacent.map(|k| matches!(k, Kind::Road | Kind::Bridge));
    let bridge = tile.kind == Kind::Bridge;
    let border = if bridge { INK } else { 0x869b78 };
    let curb = if bridge { 0xe79444 } else { 0xe6d8ad };
    for (half, c) in [(15., border), (13., curb), (10., 0x344c52), (9., 0x597075)] {
        let a = 20. - half;
        let b = half * 2.;
        m.rect(a, a, b, b, c);
        if w {
            m.rect(0., a, a, b, c);
        }
        if n {
            m.rect(a, 0., b, a, c);
        }
        if e {
            m.rect(40. - a, a, a, b, c);
        }
        if s {
            m.rect(a, 40. - a, b, a, c);
        }
    }
    let junction = (w || e) && (n || s);
    let stripe = if tile.powered { 0xffd869 } else { 0xd1d9c2 };
    for (i, connected) in arms.iter().enumerate() {
        if !connected {
            continue;
        }
        let vertical = i % 2 == 1;
        let at = if i < 2 { 2. } else { 33. };
        let mut mark = |x, y, w, h, c| {
            if vertical {
                m.rect(y, x, h, w, c)
            } else {
                m.rect(x, y, w, h, c)
            }
        };
        if junction {
            for j in 0..5 {
                mark(at, 12. + 3.5 * j as f32, 5., 1.8, LINEN);
            }
        } else {
            mark(at, 19.2, 5., 1.6, stripe);
            if bridge {
                let x = if i < 2 { 0. } else { 20. };
                for y in [6., 32.] {
                    mark(x, y, 20., 1., 0xffdd8a);
                    mark(x + 2., y - 1., 3., 3., INK);
                }
            }
        }
    }
    if !junction {
        if n || s {
            m.rect(19.2, 16., 1.6, 8., stripe);
        } else {
            m.rect(16., 19.2, 8., 1.6, stripe);
        }
    }
    if tile.powered && !bridge {
        m.rect(4., 3., 4., 5., INK);
        m.rect(4.5, 3., 3., 3., 0xffe369);
    }
    // Decorative traffic follows powered street segments. It never feeds
    // passenger counts or clock time back to the simulation.
    if tile.powered && (w && e || n && s) {
        let vertical = !(w && e);
        let (along, across) = if vertical { (y, x) } else { (x, y) };
        let phase = (time * 1.2 + (across % 5) as f32 - along as f32 + 1.).rem_euclid(5.) - 1.;
        if (-0.35..1.).contains(&phase) {
            // Adjacent lots each own their part of the same passing car.
            let mut strip = |start: f32, width: f32, height: f32, color| {
                let x = phase * 40. + start;
                let w = (x + width).min(40.) - x.max(0.);
                if w > 0. {
                    if vertical {
                        m.rect(12., x.max(0.), height, w, color);
                    } else {
                        m.rect(x.max(0.), 22., w, height, color);
                    }
                }
            };
            strip(1., 13., 7., INK);
            strip(
                0.,
                12.,
                6.,
                [0xf3964d, LINEN, 0x7ed1c2][(across % 3) as usize],
            );
            strip(7., 2., 6., 0x365a66);
        }
    }
}
