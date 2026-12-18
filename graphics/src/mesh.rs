use super::Chart;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, bytemuck::Zeroable, bytemuck::Pod)]
pub(crate) struct Vertex {
    pos: [f32; 2],
    rgba: [u8; 4],
}

/// Flat chart triangles in painter's order, batched into one GPU draw.
#[derive(PartialEq)]
pub struct Mesh {
    chart: Chart,
    origin: [f32; 2],
    scale: f32,
    pub(crate) vertices: Vec<Vertex>,
}

impl Mesh {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            chart: Chart::new(width, height),
            origin: [0., 0.],
            scale: 1.,
            vertices: vec![],
        }
    }
    pub fn clear(&mut self) {
        self.vertices.clear()
    }
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    /// Draw in local chart coordinates, without clipping or adding a GPU pass.
    pub fn panel(&mut self, x: f32, y: f32, scale: f32, draw: impl FnOnce(&mut Self)) {
        let (origin, previous) = (self.origin, self.scale);
        self.origin = [origin[0] + x * previous, origin[1] + y * previous];
        self.scale *= scale;
        draw(self);
        self.origin = origin;
        self.scale = previous;
    }

    fn vertex(&self, [x, y]: [f32; 2], rgb: u32) -> Vertex {
        let [x, y] = self.chart.point(
            self.origin[0] + x * self.scale,
            self.origin[1] + y * self.scale,
        );
        let [_, r, g, b] = rgb.to_be_bytes();
        Vertex {
            pos: [
                x * 2. / self.chart.width - 1.,
                1. - y * 2. / self.chart.height,
            ],
            rgba: [r, g, b, 255],
        }
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        let [a, b, c, d] =
            [[x, y], [x + w, y], [x + w, y + h], [x, y + h]].map(|pt| self.vertex(pt, color));
        self.vertices.extend_from_slice(&[a, b, c, c, d, a]);
    }
}

impl Mesh {
    /// Fan triangulation for convex shapes.
    pub fn polygon(&mut self, points: &[[f32; 2]], color: u32) {
        if points.len() < 3 {
            return;
        }
        let a = self.vertex(points[0], color);
        let mut b = self.vertex(points[1], color);
        for &point in &points[2..] {
            let c = self.vertex(point, color);
            self.vertices.extend_from_slice(&[a, b, c]);
            b = c;
        }
    }

    pub fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, color: u32) {
        const CIRCLE: [[f32; 2]; 12] = [
            [1., 0.],
            [0.866, 0.5],
            [0.5, 0.866],
            [0., 1.],
            [-0.5, 0.866],
            [-0.866, 0.5],
            [-1., 0.],
            [-0.866, -0.5],
            [-0.5, -0.866],
            [0., -1.],
            [0.5, -0.866],
            [0.866, -0.5],
        ];
        self.polygon(&CIRCLE.map(|[u, v]| [x + u * rx, y + v * ry]), color);
    }

    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, color: u32) {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let h = 0.5 * width / (dx * dx + dy * dy).sqrt().max(f32::EPSILON);
        let x = -dy * h;
        let y = dx * h;
        self.polygon(
            &[
                [a[0] + x, a[1] + y],
                [a[0] - x, a[1] - y],
                [b[0] - x, b[1] - y],
                [b[0] + x, b[1] + y],
            ],
            color,
        );
    }
}
