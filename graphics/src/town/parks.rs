use super::{LINEN, Mesh, motif};

// Interpolate canopy density over groups of lots. Groves cross lot boundaries
// and stay fixed when the camera pans or when an adjacent lot is cleared.
fn canopy(x: u32, y: u32, seed: u32) -> u32 {
    const GAP: u32 = 4;
    let [a, b] = [x % GAP, y % GAP];
    let value = |i, j| motif(x / GAP + i, y / GAP + j, seed) % 100;
    let along = |j| value(0, j) * (GAP - a) + value(1, j) * a;
    (along(0) * (GAP - b) + along(1) * b) / (GAP * GAP)
}

pub(super) fn verge(m: &mut Mesh, x: u32, y: u32, seed: u32, r: u32) {
    let density = canopy(x, y, seed);
    let shade = density + (r >> 16) % 26;
    for i in 0..(1 + r % 3) {
        let n = r.rotate_right(5 * i);
        let x = 4. + (n % 28) as f32;
        let y = 4. + (n / 71 % 32) as f32;
        let color = if n % 9 == 2 {
            LINEN
        } else if n % 9 == 3 {
            0xffdd63
        } else {
            0x89b566
        };
        m.rect(x, y, 2., 1.3, color);
        m.rect(x + 3., y - 2., 1.4, 1.9, color);
    }
    if r.is_multiple_of(23) {
        for (x, y, w) in [(13., 14., 6.), (22., 20., 8.), (12., 24., 3.)] {
            m.oval(x + 2., y + 2., w + 2., w * 0.7, 0x8db364);
            m.polygon(
                &[
                    [x - w, y],
                    [x - w * 0.55, y - w],
                    [x + w * 0.52, y - w],
                    [x + w, y],
                    [x + w * 0.44, y + w * 0.42],
                    [x - w * 0.7, y + w * 0.42],
                ],
                0x638277,
            );
            m.polygon(
                &[
                    [x - w, y],
                    [x - w * 0.55, y - w],
                    [x + w * 0.52, y - w],
                    [x + w * 0.28, y],
                ],
                0xb1bea0,
            );
            m.rect(x - w * 0.45, y - w, w * 0.9, 1.6, 0xece1ae);
        }
    } else if shade > 71 {
        if density > 68 {
            m.rect(0., 0., 39.3, 39.3, 0x99c06c);
        }
        let tall = (r >> 14) & 1 == 0;
        tree(m, 10., 17., 0.8, tall, r);
        tree(m, 28., 23., 1., !tall, r >> 4);
        tree(m, 15. + (r % 6) as f32, 34., 1.2, tall, r >> 9);
    } else if shade > 64 || r % 31 == 9 {
        tree(
            m,
            13. + (r % 13) as f32,
            23. + (r % 10) as f32,
            1.08,
            r & 1 == 0,
            r >> 3,
        );
    } else if (r >> 13).is_multiple_of(6) {
        for j in 0..3 {
            let x = 10. + (j * 7) as f32;
            let y = 14. + (r.rotate_right(j * 3) % 10) as f32;
            m.line([x, y], [x - 2., y - 4.], 1.4, 0x82af60);
            m.line([x, y], [x + 2., y - 4.], 1.4, 0x82af60);
        }
    }
}

/// Draw rooted at the trunk. Lighting faces the upper left throughout the map.
pub(super) fn tree(m: &mut Mesh, x: f32, y: f32, s: f32, pine: bool, r: u32) {
    let (shadow, crown, light) = match r % 4 {
        0 => (0x327653, 0x5da458, 0x96c94d),
        1 => (0x245f4e, 0x368859, 0x68ae58),
        2 => (0x357850, 0x68aa4d, 0xb8d753),
        _ => (0x236655, 0x429451, 0x7ab749),
    };
    m.panel(x, y, s, |m| {
        m.polygon(
            &[
                [-6., 0.],
                [0., -3.],
                [10., -1.],
                [11., 2.],
                [3., 4.],
                [-4., 3.],
            ],
            0x80a859,
        );
        m.rect(-1.4, -8., 3., 10., 0x754735);
        if pine {
            for (h, w) in [(-4., 8.), (-10., 6.)] {
                m.polygon(&[[-w, h], [0., h - 11.], [w, h]], shadow);
                m.polygon(&[[-w, h], [0., h - 11.], [w * 0.24, h - 1.5]], crown);
                m.polygon(&[[-w, h], [0., h - 11.], [-w * 0.47, h - 1.4]], light);
            }
        } else {
            m.oval(0., -10., 8., 8.5, shadow);
            m.oval(-1., -12.5, 7., 7., crown);
            m.oval(-3., -15., 4.5, 3.7, light);
            m.rect(-5., -17., 3., 1.4, 0xd2e680);
        }
    });
}

pub(super) fn square(m: &mut Mesh) {
    m.rect(0., 0., 40., 40., 0x407953);
    m.rect(1.4, 1.4, 37.2, 37.2, 0x73b969);
    for (x, y) in [(4., 4.), (36., 4.), (36., 36.), (4., 36.)] {
        m.line([x, y], [20., 20.], 6., 0xf0d591);
    }
    tree(m, 8., 16., 0.72, false, 1);
    tree(m, 30., 17., 0.76, true, 2);
    m.oval(20., 22., 10., 8., 0x678d69);
    m.oval(20., 20., 10., 8., LINEN);
    m.oval(20., 20., 8., 6., 0x379daa);
    m.rect(19., 12., 2., 10., 0xace7db);
    for dx in [-1., 1.] {
        m.line([20., 12.], [20. + 4. * dx, 16.], 1.75, LINEN);
        m.rect(19. + dx * 4., 17., 2., 3., 0xace7db);
    }
    for x in [10., 30.] {
        m.oval(x, 31., 5., 4., 0x41844d);
        m.rect(x - 3., 30., 2., 2., 0xf07f55);
        m.rect(x + 1., 28., 2., 2., 0xffde63);
    }
}
