use super::Mesh;
use ebbstreet_engine::{City, Crossing, Tide};

const CREAM: u32 = 0xfff3d6;
const OCHRE: u32 = 0xf4ac3d;
const RUST: u32 = 0xc05132;
const SEA: u32 = 0x237a83;

#[derive(Clone, Copy)]
pub struct Harbor {
    pub high: bool,
    pub crossing: Crossing,
    pub homes: bool,
    pub working: bool,
}

impl Default for Harbor {
    fn default() -> Self {
        Self::from(&City::new(42))
    }
}

impl From<&City> for Harbor {
    fn from(city: &City) -> Self {
        let f = city.forecast(city.tide());
        Self {
            high: city.tide() == Tide::High,
            crossing: city.crossing(),
            homes: city.homes(),
            working: f.workers > 0 && (city.flour() > 0 || f.delivery > 0),
        }
    }
}

const INK: u32 = 0x243e40;
const SHADE: u32 = 0x819554;
const PATH: u32 = 0xf5d99e;
const GRASS: u32 = 0xbaca79;

impl Harbor {
    pub fn paint(self, m: &mut Mesh, t: f32) {
        shore(m, self.high, t);
        village(m, self, t);
        crossing(m, self, t);
        boats(m, self, t);
    }
}

// Each bank is an independent contour, sampled at 40 chart-unit intervals.
// Layers from deep water to meadow are drawn in the same order as a woodcut.
fn shore(m: &mut Mesh, high: bool, t: f32) {
    m.rect(-480., -300., 1920., 1200., SEA);
    const WEST: [f32; 16] = [
        264., 309., 316., 303., 355., 359., 335., 364., 364., 322., 342., 298., 197., 173., 196.,
        124.,
    ];
    const EAST: [f32; 16] = [
        737., 674., 654., 624., 599., 605., 633., 597., 597., 628., 636., 693., 711., 690., 759.,
        817.,
    ];
    for (bank, dir, edge) in [(WEST, 1., -480.), (EAST, -1., 1440.)] {
        let w = if high { 0. } else { 12. };
        for (offset, color) in [
            (66. + w, 0x308e92),
            (40. + w, 0x4aa6a0),
            (27. + w, 0x72bfb0),
            (18. + w, 0xc5edcd),
            (15. + w, 0xc29b62),
            (11. + w, PATH),
            (0., 0x899552),
            (-5., GRASS),
        ] {
            for (i, pair) in bank.windows(2).enumerate() {
                let y = i as f32 * 40.;
                m.polygon(
                    &[
                        [edge, y],
                        [pair[0] + dir * offset, y],
                        [pair[1] + dir * offset, y + 40.],
                        [edge, y + 40.],
                    ],
                    color,
                );
            }
            m.rect(
                edge.min(bank[0] + dir * offset),
                -300.,
                (edge - bank[0] - dir * offset).abs(),
                300.,
                color,
            );
            m.rect(
                edge.min(bank[15] + dir * offset),
                600.,
                (edge - bank[15] - dir * offset).abs(),
                300.,
                color,
            );
        }
    }
    // Flecks and wavelets are purely decorative. No simulation RNG is consumed.
    for i in 0..340 {
        let y = ((i * 263 + 23) % 613) as f32;
        let j = (y as usize / 40).min(14);
        let x = ((i * 193 + 37) % 997) as f32;
        if x > WEST[j] + 40. && x < EAST[j] - 40. {
            let dx = 5. * (t * 1.6 + y).sin();
            m.rect(
                x + dx,
                y,
                (i % 19 + 3) as f32,
                1.5,
                if i % 4 == 0 { 0xa9e3ce } else { 0x59aca6 },
            );
            if i % 6 == 0 {
                m.rect(x + dx + 5., y + 4., 9., 1., 0x92d4bf)
            }
        } else if x < WEST[j] - 36. || x > EAST[j] + 36. {
            for k in 0..3 {
                m.rect(
                    x + k as f32 * 4.,
                    y + (k % 2) as f32 * 2.,
                    2.,
                    3.,
                    if i % 7 == 0 { CREAM } else { 0xa4b763 },
                );
            }
        }
    }
    for (x, y) in [
        (367., 220.),
        (345., 357.),
        (304., 455.),
        (644., 384.),
        (636., 109.),
        (723., 500.),
        (324., 103.),
        (208., 518.),
    ] {
        m.oval(x, y + 3., 12., 6., 0x406c65);
        m.oval(x - 2., y, 9., 6., 0x90a58e);
        m.oval(x - 4., y - 2., 6., 3., 0xd3ce9f);
        m.oval(x + 12., y + 4., 4., 3., 0x536e62);
    }
}

fn tree(m: &mut Mesh, x: f32, y: f32, s: f32) {
    m.oval(x + 5. * s, y, 13. * s, 6. * s, SHADE);
    m.rect(x - 2. * s, y - 12. * s, 4. * s, 14. * s, 0x834f35);
    m.oval(x, y - 17. * s, 13. * s, 15. * s, 0x235c47);
    m.oval(x - 2. * s, y - 21. * s, 11. * s, 12. * s, 0x3d8551);
    m.oval(x - 5. * s, y - 25. * s, 7. * s, 7. * s, 0x77a950);
    m.rect(x - 8. * s, y - 28. * s, 4. * s, 2. * s, 0xa7c854);
}

fn road(m: &mut Mesh, path: &[[f32; 2]], r: f32) {
    for (size, c) in [(r + 2., 0xcfb57b), (r, PATH)] {
        for [x, y] in path {
            m.oval(*x, *y, size, size, c);
        }
        for p in path.windows(2) {
            m.line(p[0], p[1], size * 2., c);
        }
    }
}

fn village(m: &mut Mesh, h: Harbor, t: f32) {
    // Wheat and the windmill above the bakery.
    for i in 0..3 {
        let x = 709. + 47. * i as f32;
        m.rect(x, 75., 41., 85., 0xcb8b38);
        for j in 0..6 {
            m.rect(x + 1., 76. + j as f32 * 14., 39., 10., 0xf3bd4c);
            m.rect(x + 1., 76. + j as f32 * 14., 39., 3., 0xffdf79);
        }
    }
    for x in [59., 137., 215., 285., 665., 794.] {
        let y = if x < 240. { 85. } else { 159. };
        road(m, &[[x, y], [x, 300.]], 7.);
    }
    road(m, &[[5., 172.], [215., 172.]], 8.);
    road(
        m,
        &[
            [87., 305.],
            [87., 382.],
            [135., 423.],
            [250., 423.],
            [286., 393.],
            [286., 300.],
        ],
        9.,
    );
    road(
        m,
        &[[965., 440.], [835., 440.], [797., 398.], [797., 300.]],
        10.,
    );
    if h.homes {
        road(m, &[[686., 300.], [686., 401.], [797., 401.]], 8.)
    }
    for x in [200., 312., 646.] {
        road(m, &[[x, 300.], [x, 400.]], 6.);
    }
    road(m, &[[-20., 300.], [353., 300.]], 13.);
    road(m, &[[612., 300.], [962., 300.]], 13.);
    for i in 0..24 {
        let x = ((i * 67 + 19) % 311) as f32;
        let y = ((i * 31 + 41) % 15) as f32 + 292.;
        m.rect(x, y, 6., 2., 0xdbb67c);
        m.rect(954. - x, y, 4., 2., 0xdbb67c);
    }
    for (x, y, n) in [
        (12., 6., 6),
        (9., 53., 2),
        (248., 44., 2),
        (858., 32., 4),
        (875., 69., 3),
        (16., 343., 6),
        (240., 352., 2),
        (704., 237., 3),
        (809., 221., 3),
        (5., 457., 5),
        (850., 367., 4),
        (57., 521., 3),
        (738., 483., 5),
        (212., 455., 1),
    ] {
        for i in 0..n {
            let dx = i as f32 * 27.;
            tree(
                m,
                x + dx,
                y + 10. * (i % 3) as f32,
                1. + (i % 2) as f32 * 0.3,
            );
        }
    }
    for (x, y) in [
        (30., 149.),
        (94., 143.),
        (184., 146.),
        (257., 138.),
        (39., 252.),
        (104., 249.),
        (177., 258.),
        (252., 252.),
        (305., 236.),
        (33., 399.),
        (147., 391.),
        (248., 397.),
        (870., 261.),
        (923., 252.),
    ] {
        let roof = if x % 4. < 2. { 0x337381 } else { RUST };
        cottage(m, x, y, roof);
    }
    for (x, y) in [
        (11., 205.),
        (146., 218.),
        (211., 144.),
        (282., 247.),
        (151., 353.),
        (48., 402.),
        (833., 271.),
        (690., 177.),
        (595., 198.),
        (927., 437.),
        (867., 440.),
        (750., 464.),
        (895., 254.),
        (341., 192.),
    ] {
        tree(m, x, y, 1.);
    }
    if h.homes {
        cottage(m, 684., 378., RUST);
        cottage(m, 744., 381., 0x337381);
    } else {
        for i in 0..7 {
            m.rect(656. + i as f32 * 17., 349., 10., 2., 0xeef1b0);
            m.rect(656. + i as f32 * 17., 394., 10., 2., 0xeef1b0);
        }
        for i in 0..3 {
            m.rect(656., 350. + i as f32 * 16., 2., 9., 0xeef1b0);
            m.rect(767., 350. + i as f32 * 16., 2., 9., 0xeef1b0);
        }
    }
    windmill(m, 887., 169., t);
    bakery(m, h.working, t);
    // Dock and bollards.
    pier(m, 568., 389., 90.);
    pier(m, 305., 395., 62.);
    flag(m, 574., 385., t);
    for i in 0..3 {
        m.oval(613. + i as f32 * 14., 390., 6., 7., 0xd4b176);
        m.oval(612. + i as f32 * 14., 388., 5., 4., CREAM);
    }
}

fn cottage(m: &mut Mesh, x: f32, y: f32, roof: u32) {
    m.rect(x - 18., y - 23., 47., 29., SHADE);
    m.rect(x - 21., y - 31., 42., 32., INK);
    m.rect(x - 19., y - 24., 38., 23., 0xffe1aa);
    m.rect(x + 10., y - 52., 6., 17., 0x80523b);
    m.rect(x + 9., y - 53., 8., 4., INK);
    m.rect(x - 25., y - 44., 50., 23., INK);
    m.rect(x - 23., y - 42., 46., 18., roof);
    m.rect(x - 23., y - 42., 46., 3., 0xeaad64);
    for i in 0..5 {
        m.rect(x - 21. + 9. * i as f32, y - 32., 5., 1.5, 0x7d5347);
    }
    m.rect(x - 5., y - 15., 10., 15., 0x764131);
    for dx in [-13., 13.] {
        m.rect(x + dx - 4., y - 16., 8., 9., INK);
        m.rect(x + dx - 2., y - 14., 4., 5., 0x9dcfc5);
        m.rect(x + dx - 5., y - 7., 10., 2., roof);
    }
    m.rect(x - 6., y, 12., 3., 0xc9a273);
}

fn windmill(m: &mut Mesh, x: f32, y: f32, t: f32) {
    m.oval(x + 6., y, 38., 13., SHADE);
    m.polygon(
        &[
            [x - 15., y - 70.],
            [x + 15., y - 70.],
            [x + 27., y],
            [x - 27., y],
        ],
        CREAM,
    );
    m.polygon(
        &[
            [x + 10., y - 70.],
            [x + 15., y - 70.],
            [x + 27., y],
            [x + 10., y],
        ],
        0xd1ab81,
    );
    m.rect(x - 6., y - 20., 12., 20., INK);
    m.polygon(
        &[[x - 24., y - 63.], [x, y - 90.], [x + 24., y - 63.]],
        RUST,
    );
    for i in 0..4 {
        let (s, c) = (0.6 + t * 0.4 + i as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
        let pt = |d: f32, w: f32| [x + d * c + w * s, y - 59. + d * s - w * c];
        m.polygon(
            &[pt(14., 0.), pt(44., 0.), pt(44., 10.), pt(14., 4.)],
            CREAM,
        );
        m.line(pt(0., 0.), pt(47., 0.), 3., INK);
    }
    m.oval(x, y - 59., 6., 6., INK);
    m.oval(x, y - 59., 3., 3., OCHRE);
}

fn bakery(m: &mut Mesh, working: bool, t: f32) {
    m.rect(621., 207., 106., 72., SHADE);
    m.rect(612., 202., 100., 67., INK);
    m.rect(615., 205., 94., 61., 0xffe2aa);
    m.rect(625., 145., 14., 42., 0x964535);
    m.rect(622., 141., 20., 8., INK);
    for i in 0..3 {
        m.rect(625., 153. + 9. * i as f32, 14., 2., 0xe1814a);
    }
    if working {
        for i in 0..5 {
            let f = (i as f32 * 0.2 + t * 0.24).fract();
            m.oval(
                632. + 22. * f + (f * 9.).sin() * 4.,
                134. - f * 59.,
                9. - 7. * f,
                7. - 4. * f,
                CREAM,
            );
        }
    }
    m.rect(606., 181., 112., 43., INK);
    m.rect(609., 184., 106., 37., RUST);
    for i in 0..5 {
        let y = 185. + i as f32 * 7.;
        m.rect(609., y, 106., 2., 0xe4783e);
        for j in 0..8 {
            m.rect(
                612. + j as f32 * 13. + (i % 2) as f32 * 6.,
                y,
                1.,
                6.,
                0xab4129,
            );
        }
    }
    for x in [624., 684.] {
        m.rect(x, 234., 17., 24., INK);
        m.rect(
            x + 2.,
            236.,
            13.,
            18.,
            if working { 0xffca57 } else { 0x789d95 },
        );
        m.rect(x + 7., 236., 2., 18., INK);
        m.rect(x, 244., 16., 2., INK);
        m.rect(x - 4., 257., 25., 4., RUST);
    }
    m.rect(650., 231., 24., 38., 0x673b32);
    m.rect(654., 238., 16., 28., INK);
    m.rect(643., 268., 38., 5., 0xe4b372);
    for i in 0..14 {
        let x = 613. + 7. * i as f32;
        let c = if i % 2 == 0 { RUST } else { CREAM };
        m.rect(x, 218., 7., 10., c);
        m.oval(x + 3.5, 228., 3.5, 3.5, c);
    }
    // Loaf sign.
    m.oval(662., 197., 25., 18., INK);
    m.oval(662., 197., 20., 13., CREAM);
    m.oval(662., 197., 15., 9., 0x9e512b);
    m.oval(662., 195., 15., 7., OCHRE);
    for x in [654., 661., 668.] {
        m.line([x, 191.], [x + 3., 196.], 2., CREAM);
    }
    for x in [741., 770.] {
        m.rect(x, 254., 23., 16., 0x865635);
        m.rect(x, 251., 23., 6., 0xe19e48);
        m.rect(x + 2., 248., 7., 5., CREAM);
        m.rect(x + 11., 248., 8., 5., CREAM);
    }
}

fn flag(m: &mut Mesh, x: f32, y: f32, t: f32) {
    m.rect(x, y - 31., 2., 33., INK);
    m.polygon(
        &[
            [x, y - 30.],
            [x + 16., y - 25. + 2. * (t * 4.).sin()],
            [x, y - 19.],
        ],
        0xef5334,
    );
}

fn pier(m: &mut Mesh, x: f32, y: f32, len: f32) {
    m.rect(x, y - 8., len, 24., INK);
    for j in 0..(len / 7.) as i32 {
        m.rect(x + j as f32 * 7. + 1., y - 7., 6., 18., 0xce8d50)
    }
    for xx in [x + 3., x + len - 5.] {
        m.rect(xx, y - 12., 5., 26., 0x845135);
        m.rect(xx, y - 13., 5., 4., CREAM);
    }
}

fn crossing(m: &mut Mesh, h: Harbor, t: f32) {
    if !h.high || h.crossing == Crossing::Causeway {
        // Tan sandbar or hard stone fill.
        let fill = h.crossing == Crossing::Causeway;
        m.rect(
            352.,
            281.,
            256.,
            41.,
            if fill { 0x7d7763 } else { 0xc3e0b4 },
        );
        m.rect(
            354.,
            284.,
            252.,
            33.,
            if fill { 0xbab79d } else { 0xd5b06b },
        );
        m.rect(352., 287., 256., 26., if fill { 0xdad7b7 } else { PATH });
        for i in 0..18 {
            m.rect(
                355. + i as f32 * 14.,
                292. + (i * 7 % 14) as f32,
                8.,
                3.,
                if fill { 0x939889 } else { 0xd2ad74 },
            );
        }
    }
    if h.crossing == Crossing::Bridge {
        m.rect(345., 277., 270., 51., INK);
        m.rect(348., 281., 264., 36., 0xc17d42);
        for i in 0..32 {
            m.rect(352. + 8. * i as f32, 283., 6., 31., 0xe2a65d);
        }
        for x in [357., 417., 543., 603.] {
            m.rect(x, 253., 6., 33., INK);
            m.rect(x, 252., 6., 5., CREAM);
            m.rect(x, 311., 6., 13., INK);
        }
        for p in [[360., 420.], [420., 546.], [546., 606.]] {
            let mid = (p[0] + p[1]) * 0.5;
            m.line([p[0], 257.], [mid, 270.], 3., INK);
            m.line([p[1], 257.], [mid, 270.], 3., INK);
            m.line([mid, 269.], [mid, 281.], 2., INK);
        }
    }
    if h.crossing == Crossing::Ferry {
        pier(m, 343., 328., 56.);
        pier(m, 562., 328., 56.);
        flag(m, 395., 329., t);
        flag(m, 566., 329., t);
        let x = if h.high {
            480. - 55. * (t * 0.6).cos()
        } else {
            425.
        };
        m.oval(x, 336., 27., 7., 0x95cfc0);
        m.polygon(
            &[
                [x - 25., 326.],
                [x + 25., 326.],
                [x + 18., 336.],
                [x - 18., 336.],
            ],
            INK,
        );
        m.rect(x - 16., 314., 32., 12., CREAM);
        m.rect(x - 19., 310., 38., 5., OCHRE);
        for i in 0..4 {
            m.rect(x - 13. + i as f32 * 7., 317., 4., 6., INK);
        }
    }
    // Pedestrians can cross when the lane is exposed or a fixed road exists.
    if !h.high || matches!(h.crossing, Crossing::Causeway | Crossing::Bridge) {
        for i in 0..6 {
            let x = 280. + ((t * 20. + i as f32 * 63.) % 367.);
            let y = 302. + (i % 2) as f32 * 5. + (x * 0.7).sin();
            m.oval(x + 2., y + 2., 5., 2., 0xb28355);
            m.rect(x - 2., y - 8., 5., 10., INK);
            m.rect(x - 3., y - 7., 7., 6., if i % 2 == 0 { RUST } else { SEA });
            m.oval(x, y - 9., 3., 3., INK);
            m.rect(x - 4., y - 12., 8., 3., CREAM);
        }
    }
}

fn boats(m: &mut Mesh, h: Harbor, t: f32) {
    let y = if h.high && h.crossing != Crossing::Causeway {
        390. + (t * 0.34).cos() * 14.
    } else {
        404.
    };
    let x = if h.high && h.crossing != Crossing::Causeway {
        536.
    } else {
        486.
    };
    for i in 1..5 {
        let dx = 17. + i as f32 * 4.;
        let y = y + 34. + 8. * i as f32 + 3. * (t * 2.).sin();
        for dir in [-1., 1.] {
            m.line(
                [x + dx * dir, y],
                [x + (dx + 4.) * dir, y + 9.],
                2.,
                0x8acfc1,
            );
        }
    }
    m.oval(x, y + 4., 27., 51., 0x4ea6a1);
    m.oval(x, y, 25., 47., INK);
    m.oval(x, y - 2., 21., 42., CREAM);
    m.rect(x - 17., y - 24., 34., 46., 0xa46941);
    for j in 0..3 {
        for i in 0..2 {
            let x = x - 8. + 16. * i as f32;
            let y = y - 15. + 13. * j as f32;
            m.oval(x, y, 7., 6., 0xe9b871);
            m.oval(x, y - 2., 6., 5., CREAM);
        }
    }
    m.rect(x - 15., y + 18., 30., 17., 0x743528);
    m.rect(x - 15., y + 16., 30., 13., RUST);
    m.rect(x - 15., y + 16., 30., 3., OCHRE);
    flag(m, x + 1., y - 28., t);
    for (x, y) in [(398., 144.), (548., 75.), (357., 466.), (648., 539.)] {
        let y = y + 2. * (t * 1.3 + x).sin();
        m.oval(x, y + 2., 10., 3., 0x8ccfc3);
        m.oval(x, y, 6., 4., INK);
        m.rect(x - 3., y - 11., 6., 10., 0xe14d33);
        m.rect(x - 3., y - 8., 6., 3., CREAM);
    }
    for i in 0..3 {
        let x = 450. + 23. * i as f32 + 16. * (t * 0.3).sin();
        let y = 114. + 8. * i as f32 + 11. * (t * 0.6).cos();
        for dir in [-1., 1.] {
            m.line(
                [x, y],
                [x + 7. * dir, y - 4. + 1.8 * (t * 3.).sin()],
                2.,
                CREAM,
            );
        }
    }
}
