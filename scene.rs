mod fireworks;
type Point = [f32; 3];
struct Scene {
    vertices: Vec<f32>,
    aspect: f32,
    turn: f32,
    seed: u32,
}
impl Scene {
    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.
    }
    fn triangle(&mut self, points: [Point; 3], color: u32, light: f32) {
        for [x, y, z] in points {
            let depth = z - self.turn * x;
            self.vertices.extend_from_slice(&[
                (x + self.turn * (z - 10.)) * 1.6 / depth / self.aspect,
                -0.36 + (y - 2.) * 1.6 / depth,
                depth * 0.04 - 0.95,
            ]);
            for shift in [16, 8, 0] {
                self.vertices
                    .push(((color >> shift) & 255) as f32 * light / 255.);
            }
        }
    }
    fn cone(&mut self, x: f32, y: f32, z: f32, r: f32, h: f32, color: u32) {
        let ring = |i: f32| {
            let (s, c) = (i * std::f32::consts::FRAC_PI_4).sin_cos();
            [x + r * c, y, z + r * s]
        };
        for i in 0..8 {
            self.triangle(
                [[x, y + h, z], ring(i as f32), ring(i as f32 + 1.)],
                color,
                [0.65, 0.55, 0.6, 0.8, 1., 1.1, 0.94, 0.78][i],
            );
        }
    }
    fn pine(&mut self, x: f32, z: f32, h: f32) {
        for i in 0..5 {
            let level = i as f32;
            let y = h * (0.05 + level * 0.15);
            let r = h * (0.23 - level * 0.034);
            self.cone(x, y, z, r, h * 0.35, 0x102144);
            self.cone(x, y + h * 0.044, z, r * 0.94, h * 0.33, 0x5478a9);
        }
    }
    fn house(&mut self, x: f32, z: f32) {
        let scale = 0.56 * self.aspect.min(1.0);
        let p = |a: f32, b: f32| [x + a * scale, b * scale, z];
        self.triangle([p(-0.65, 0.), p(0.65, 0.), p(0., 2.)], 0x773b36, 1.);
        for side in [-1., 1.] {
            self.triangle(
                [p(side * 0.65, 0.), p(side * 0.65, 1.), p(0., 1.)],
                0x773b36,
                1.,
            );
            self.triangle([p(side * 0.85, 0.9), p(0., 2.05), p(0., 1.8)], 0xffe6ca, 1.);
            let mut w = |a: f32, b: f32| {
                let left = side * a;
                let right = left + 0.22;
                let q = |u, v| [x + u * scale, v * scale, z - 0.02];
                self.triangle([q(left, b), q(right, b), q(right, b + 0.36)], 0xffbc53, 1.);
                self.triangle(
                    [q(left, b), q(left, b + 0.36), q(right, b + 0.36)],
                    0xffeb94,
                    1.,
                );
            };
            w(if side < 0. { 0.45 } else { 0.23 }, 0.3);
        }
    }
}
static mut WORLD: Vec<f32> = Vec::new();
#[no_mangle]
pub extern "C" fn landscape(aspect: f32, turn: f32) -> *const f32 {
    let mut scene = Scene {
        vertices: Vec::with_capacity(150000),
        aspect,
        turn,
        seed: 42,
    };
    for side in [-1., 1.] {
        for i in 0..65 {
            let z = 5. + scene.rand() * 13.;
            let x = (0.33 + scene.rand() * 0.52) * aspect * z;
            let height = (0.7 + scene.rand() * 2.4) * aspect.min(1.);
            scene.pine(x * side, z, height);
            if i % 7 == 0 {
                scene.house(side * (x - 0.55), z - 0.5);
            }
        }
        for i in 0..5 {
            scene.pine(
                side * (1.52 + i as f32 * 0.26) * aspect,
                3. + i as f32 * 0.38,
                1.62 + i as f32 * 0.26,
            );
        }
    }
    unsafe {
        WORLD = scene.vertices;
        std::ptr::addr_of!(WORLD).as_ref().unwrap().as_ptr()
    }
}
#[no_mangle]
pub extern "C" fn size() -> usize {
    unsafe { (*std::ptr::addr_of!(WORLD)).len() / 6 }
}
