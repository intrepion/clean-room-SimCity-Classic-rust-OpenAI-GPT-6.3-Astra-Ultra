use super::{INK, Kind, LINEN, Mesh};
use ebbstreet_engine::sandbox::Tile;

/// Turbine-driven generator, with a honey-yellow power sign on its switchgear.
pub(super) fn power(m: &mut Mesh, t: f32) {
    m.rect(0., 0., 40., 40., 0x426568);
    m.rect(1., 1., 38., 38., 0x75b2a6);
    m.oval(22., 32., 16., 6., 0x537c71);
    m.oval(16., 16., 14., 14., 0x539c97);
    m.polygon(&[[8., 33.], [13., 14.], [17., 14.], [22., 33.]], INK);
    m.polygon(&[[10., 32.], [14., 14.], [16., 14.], [18., 32.]], LINEN);
    for blade in 0..3 {
        let (s, c) = (t * 1.7 + blade as f32 * std::f32::consts::TAU / 3.).sin_cos();
        m.polygon(
            &[
                [15., 15.],
                [15. + s * 14., 15. + c * 14.],
                [15. + s * 7. + c * 3., 15. + c * 7. - s * 3.],
            ],
            LINEN,
        );
    }
    m.oval(15., 15., 3., 3., INK);
    m.oval(15., 15., 1.7, 1.7, 0xffcf4b);
    m.rect(19., 19., 18., 17., INK);
    m.rect(20., 20., 16., 14., 0xffcb40);
    bolt(m, 23., 21., INK);
}

fn bolt(m: &mut Mesh, x: f32, y: f32, c: u32) {
    m.panel(x, y, 1., |m| {
        m.polygon(&[[4., 0.], [9., 0.], [5., 7.], [0., 7.]], c);
        m.polygon(&[[5., 5.], [10., 5.], [2., 12.]], c);
    });
}

pub(super) fn zone(m: &mut Mesh, tile: Tile, random: u32, t: f32) {
    let (rim, fill) = match tile.kind {
        Kind::Homes => (0x1c704c, 0x79dd8f),
        Kind::Shops => (0x205b7d, 0x77cbea),
        _ => (0x925123, 0xffcf65),
    };
    if tile.level == 0 {
        plan(m, tile.kind, rim, fill);
    } else {
        m.rect(0., 0., 40., 40., rim);
        m.rect(
            1.,
            1.,
            38.,
            38.,
            match tile.kind {
                Kind::Homes => 0x9cc37e,
                Kind::Shops => 0x98bcb1,
                _ => 0xd4b076,
            },
        );
        match tile.kind {
            Kind::Homes => homes(m, tile.level, random),
            Kind::Shops => shops(m, tile.level, random),
            _ => industry(m, tile.level, random, t),
        }
    }
    if !tile.powered {
        m.oval(31., 31., 8., 8., INK);
        bolt(m, 26., 25., 0xffde60);
    }
}

fn plan(m: &mut Mesh, kind: Kind, rim: u32, fill: u32) {
    m.rect(0., 0., 40., 40., rim);
    m.rect(1.3, 1.3, 37.4, 37.4, fill);
    for x in [4., 33.] {
        for y in [4., 33.] {
            m.rect(x, y, 3., 3., LINEN);
        }
    }
    match kind {
        Kind::Homes => {
            m.polygon(&[[8., 19.], [20., 9.], [32., 19.]], rim);
            m.rect(12., 18., 16., 11., rim);
            m.rect(17., 22., 6., 7., fill);
        }
        Kind::Shops => {
            m.rect(11., 18., 18., 11., rim);
            for i in 0..5 {
                m.rect(
                    10. + i as f32 * 4.,
                    12.,
                    4.,
                    6.,
                    if i % 2 == 0 { rim } else { LINEN },
                );
            }
            m.rect(13., 20., 6., 5., fill);
            m.rect(22., 20., 5., 9., fill);
        }
        _ => {
            m.rect(10., 19., 21., 10., rim);
            for x in [10., 17.] {
                m.polygon(&[[x, 19.], [x + 7., 14.], [x + 7., 20.]], rim);
                m.rect(x + 2., 22., 4., 4., fill);
            }
            m.rect(26., 9., 5., 10., rim);
        }
    }
}

// A shaded side wall and a different roof height for each growth stage.
fn facade(m: &mut Mesh, x: f32, y: f32, width: f32, wall: u32) {
    m.rect(x + 3., y + 3., width + 1., 34. - y, 0x74896e);
    m.rect(x, y, width, 35. - y, INK);
    m.rect(x + 1., y + 1., width - 2., 33. - y, wall);
    m.rect(x + width - 5., y + 1., 4., 33. - y, 0xbf9f71);
    m.rect(x + 1., y + 1., width - 2., 2., 0x986f51);
}

fn window(m: &mut Mesh, x: f32, y: f32, lit: bool) {
    m.rect(x, y, 4., 5., INK);
    m.rect(
        x + 1.,
        y + 1.,
        2.,
        3.,
        if lit { 0xffc052 } else { 0x90c7d1 },
    );
    m.rect(x - 0.5, y + 5., 5., 1., LINEN);
}

fn homes(m: &mut Mesh, level: u8, r: u32) {
    let (roof, shade, tile) = match r % 4 {
        0 => (0xd65738, 0x983c31, 0xff9f52),
        1 => (0xe67549, 0xa44833, 0xffbc6f),
        2 => (0x418a82, 0x295b5e, 0x8bc7a1),
        _ => (0xc84734, 0x8c3835, 0xef8050),
    };
    let x = if level == 1 { 5. + (r % 7) as f32 } else { 4. };
    let w = if level == 1 { 21. } else { 29. };
    let y = 23. - 5. * f32::from(level - 1);
    m.rect(x + 6., 33., 9., 7., 0xf0d190);
    facade(m, x, y, w, if r & 4 == 0 { 0xffedc1 } else { 0xffda99 });
    m.rect(x + 8., 26., 6., 9., 0x653e34);
    m.rect(x + 9., 27., 3., 6., 0xa95838);
    window(m, x + 2., 27., r % 3 == 1);
    if level > 1 {
        for j in 1..level {
            let y = 27. - f32::from(j) * 6.;
            for i in 0..3 {
                window(m, x + 3. + i as f32 * 7., y, (r >> i) & 1 == 1);
            }
        }
        window(m, x + 17., 27., true);
    }
    let left = x - 2.;
    let right = x + w + 2.;
    m.polygon(
        &[
            [left, y + 1.],
            [x + 3., y - 10.],
            [right - 6., y - 10.],
            [right, y + 1.],
        ],
        INK,
    );
    m.polygon(
        &[
            [left + 2., y],
            [x + 4., y - 9.],
            [right - 7., y - 9.],
            [right - 4., y],
        ],
        roof,
    );
    m.polygon(
        &[
            [right - 8., y - 9.],
            [right - 7., y - 9.],
            [right - 1., y],
            [right - 9., y],
        ],
        shade,
    );
    m.rect(x + 4., y - 9., w - 9., 1.8, tile);
    m.rect(x + 1., y - 4., w - 9., 1., shade);
    m.rect(x + w - 8., y - 12., 4., 6., INK);
    m.rect(x + w - 8., y - 11., 2., 5., 0xa35338);
    if r & 8 != 0 {
        m.polygon(
            &[[x + 1., y - 2.], [x + 6., y - 8.], [x + 11., y - 2.]],
            shade,
        );
        m.rect(x + 4., y - 4., 4., 4., LINEN);
        m.rect(x + 5., y - 4., 2., 3., INK);
    }
    if level == 1 {
        super::parks::tree(m, 30., 32., 0.8, r & 4 == 0, r);
        m.rect(2., 34., 8., 3., 0x3a8852);
        m.rect(3., 33., 2., 2., 0xffcf45);
        m.rect(7., 34., 2., 2., LINEN);
    } else {
        m.rect(23., 34., 11., 3., 0x418355);
        m.rect(25., 34., 4., 1., 0x7fbe55);
    }
}

fn shops(m: &mut Mesh, level: u8, r: u32) {
    let y = 21. - (level - 1) as f32 * 6.;
    let accent = [0xfa794f, 0xffbd37, 0xe95a46, 0x2f9092][(r % 4) as usize];
    m.rect(0., 32., 40., 7., 0xdcdac0);
    facade(m, 4., y, 29., 0x70b6c7);
    m.rect(3., y - 6., 32., 8., INK);
    m.rect(4., y - 5., 30., 5., 0x297991);
    m.rect(4., y - 5., 28., 1.5, 0x78c5d8);
    m.rect(22., y - 8., 7., 5., 0x345668);
    m.rect(22., y - 8., 6., 2., LINEN);
    if level == 1 {
        // Round harbor signs above the striped canopy.
        m.oval(13., 14., 6., 6., INK);
        m.oval(13., 14., 5., 5., LINEN);
        if r & 4 == 0 {
            m.oval(12., 14., 2.6, 1.6, 0x248f9b);
            m.polygon(&[[14., 14.], [16.5, 12.], [16.5, 16.]], 0x248f9b);
        } else {
            m.oval(13., 14., 3.5, 2.5, 0xb97138);
            m.rect(11., 12., 1., 2., 0xffd983);
            m.rect(13., 12., 1., 2., 0xffd983);
        }
    }
    for j in 1..level {
        for i in 0..4 {
            window(
                m,
                6. + i as f32 * 5.5,
                21. - f32::from(j) * 6.,
                (r >> i) & 2 != 0,
            );
        }
    }
    m.rect(6., 23., 25., 11., INK);
    m.rect(7., 24., 6., 8., 0x87d4e2);
    m.rect(23., 24., 7., 8., 0xa6d3d9);
    m.rect(16., 25., 4., 9., 0xffd97c);
    for i in 0..7 {
        let x = 2. + i as f32 * 4.8;
        let c = if i % 2 == 0 { accent } else { LINEN };
        m.rect(x, 20., 4.8, 5., c);
        m.oval(x + 2.4, 25., 2.4, 1.8, c);
    }
    m.rect(26., 32., 10., 5., 0x73472c);
    m.rect(26., 32., 10., 2., accent);
}

fn industry(m: &mut Mesh, level: u8, r: u32, time: f32) {
    let top = 23. - f32::from(level - 1) * 3.;
    facade(
        m,
        4.,
        top,
        29.,
        if r & 1 == 0 { 0xb86746 } else { 0xd68a42 },
    );
    if level == 1 && r & 2 == 0 {
        m.rect(6., 12., 9., 10., 0x597075);
        m.rect(7., 12., 5., 10., 0xa5bcad);
        m.oval(10.5, 12., 4.5, 2., 0xd6dcc1);
    }
    for x in [6., 12., 18.] {
        window(m, x, top + 2., true);
        m.polygon(&[[x - 2., top], [x + 5., top - 6.], [x + 5., top]], INK);
        m.polygon(
            &[[x, top - 1.], [x + 4., top - 4.], [x + 4., top - 1.]],
            0x8ea9a7,
        );
    }
    m.rect(11., 28., 11., 7., INK);
    for j in 0..3 {
        m.rect(12., 29. + j as f32 * 2., 9., 1., 0x779393);
    }
    for i in 0..level {
        let x = 27. - f32::from(i) * 8.;
        m.rect(x, 8., 6., top - 7., INK);
        m.rect(x + 1., 9., 3., top - 8., 0xca5738);
        m.rect(x + 1., 11., 4., 3., 0xfad6a2);
        let phase = (time * 0.6 + (r % 9) as f32 * 0.16 + f32::from(i) * 0.43).fract();
        m.oval(x + 3. + phase * 4., 7. - phase * 5., 3. - phase, 2., LINEN);
    }
    for j in 0..level {
        let y = 32. - f32::from(j) * 4.;
        m.rect(26., y, 10., 5., 0x925123);
        m.rect(27., y, 8., 3., 0xffad3a);
        m.rect(28., y + 1., 5., 1., 0xffdc77);
    }
}
