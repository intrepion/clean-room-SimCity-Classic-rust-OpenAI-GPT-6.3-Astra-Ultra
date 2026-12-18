use super::{INK, Kind, LINEN, Mesh, Town, neighbors};

fn dry(kind: Kind) -> bool {
    !matches!(kind, Kind::Water | Kind::Bridge)
}

pub(super) fn paint(m: &mut Mesh, town: &Town, x: u32, y: u32, r: u32, time: f32) {
    let [west, north, east, south] = neighbors(town, x, y).map(dry);
    let coves = [
        (
            0.,
            0.,
            1.,
            1.,
            west,
            north,
            x.wrapping_sub(1),
            y.wrapping_sub(1),
        ),
        (40., 0., -1., 1., east, north, x + 1, y.wrapping_sub(1)),
        (0., 40., 1., -1., west, south, x.wrapping_sub(1), y + 1),
        (40., 40., -1., -1., east, south, x + 1, y + 1),
    ];
    m.rect(0., 0., 40., 40., 0x268f9e);
    for i in 0..6 {
        let q = r.rotate_left(i * 5);
        let dx = (time * 1.6 + (q % 23) as f32).sin() * 2.;
        m.rect(
            3. + dx + (q % 24) as f32,
            3. + i as f32 * 6.,
            3. + (q % 5) as f32,
            1.,
            if q % 4 == 1 { 0x94ded0 } else { 0x44abb3 },
        );
    }
    // The sand, foam and shallows follow the actual buildable cells. Keep
    // the same coastline under a bridge, including diagonal headlands.
    for (w, color) in [
        (10., 0x39acae),
        (6., 0x68c6ba),
        (4., 0xd2ead0),
        (3., 0xf6d897),
        (1.2, 0xca975d),
    ] {
        if west {
            m.rect(0., 0., w, 40., color);
        }
        if east {
            m.rect(40. - w, 0., w, 40., color);
        }
        if north {
            m.rect(0., 0., 40., w, color);
        }
        if south {
            m.rect(0., 40. - w, 40., w, color);
        }
        for &(a, b, u, v, horizontal, vertical, dx, dy) in &coves {
            if horizontal && vertical {
                let d = w * 2. + 5.;
                m.polygon(&[[a, b], [a + u * d, b], [a, b + v * d]], color);
            } else if !horizontal && !vertical && dry(town.tile(dx, dy).kind) {
                m.polygon(
                    &[
                        [a, b],
                        [a + u * w, b],
                        [a + u * w * 0.72, b + v * w * 0.72],
                        [a, b + v * w],
                    ],
                    color,
                );
            }
        }
    }
    if (west || east) && r % 3 == 2 {
        let x = if west { 6. } else { 34. };
        for (x, y, w) in [(x, 17., 3.5), (x + 1., 22., 2.)] {
            m.oval(x, y + 1., w, w * 0.7, 0x357f81);
            m.oval(x - 0.4, y, w * 0.9, w * 0.6, 0x93a992);
            m.rect(x - 1.6, y - 1.2, w, 0.85, 0xe3daac);
        }
    }
    if y % 8 == 1
        && !west
        && !east
        && !north
        && !south
        && dry(town.tile(x.wrapping_sub(2), y).kind)
        && town.tile(x, y).kind == Kind::Water
    {
        skiff(m, time, r);
    }
}

fn skiff(m: &mut Mesh, t: f32, r: u32) {
    let bob = 5. * (t * 0.85 + (r % 6) as f32).sin();
    m.panel(12., 6. + bob, 1., |m| {
        m.oval(9., 16., 7., 11., 0x56b8b6);
        m.polygon(&[[8., 0.], [15., 7.], [13., 23.], [3., 23.], [1., 7.]], INK);
        m.polygon(
            &[[8., 2.], [14., 8.], [12., 21.], [4., 21.], [2., 8.]],
            LINEN,
        );
        m.rect(4., 9., 8., 10., 0xa56e42);
        m.rect(5., 10., 6., 4., 0xe27843);
        m.rect(6., 15., 5., 3., 0xfbc961);
        m.line([2., 22.], [0., 26.], 1., 0x9bdcca);
        m.line([14., 22.], [16., 26.], 1., 0x9bdcca);
    });
}
