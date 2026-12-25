//! Procedural aerial shells. Each frame is a packed GL_LINES stream (xy, rgb).
use std::cell::RefCell;
use std::f32::consts::TAU;

const STRIDE: usize = 5;
const LIMIT: usize = 40_000 * STRIDE;
type RGB = [f32; 3];
type Point = [f32; 2];

thread_local! {
    static FRAME: RefCell<Vec<f32>> = RefCell::new(Vec::with_capacity(LIMIT));
}

const GOLD: RGB = [1.0, 0.57, 0.16];
const ROSE: RGB = [1.0, 0.15, 0.34];
const AQUA: RGB = [0.12, 0.78, 0.95];
const PEARL: RGB = [1.0, 0.84, 0.55];

// x, y, radius (in half-heights), initial age, interval, primary colour
const SHELLS: [(f32, f32, f32, f32, f32, RGB); 9] = [
    (-0.67, 0.58, 0.51, 1.15, 5.57, GOLD),
    (0.65, 0.52, 0.48, 0.75, 5.19, ROSE),
    (0.15, 0.80, 0.26, 1.56, 4.93, AQUA),
    (-0.92, 0.06, 0.28, 2.03, 5.39, ROSE),
    (0.90, 0.08, 0.30, 0.36, 5.71, GOLD),
    (-0.34, 0.76, 0.32, 3.94, 5.03, ROSE),
    (0.82, 0.61, 0.41, 3.12, 5.32, GOLD),
    (-0.78, 0.39, 0.42, 3.36, 4.88, AQUA),
    (0.40, 0.70, 0.35, 4.59, 5.66, GOLD),
];

struct Random(u32);
impl Random {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.0
    }
}

fn mix(a: RGB, b: RGB, w: f32) -> RGB {
    [
        a[0] + (b[0] - a[0]) * w,
        a[1] + (b[1] - a[1]) * w,
        a[2] + (b[2] - a[2]) * w,
    ]
}

fn line(out: &mut Vec<f32>, a: Point, b: Point, rgb: RGB, start: f32, end: f32) {
    if out.len() >= LIMIT || start.max(end) < 0.003 {
        return;
    }
    for (p, light) in [(a, start), (b, end)] {
        out.extend_from_slice(&[p[0], p[1], rgb[0] * light, rgb[1] * light, rgb[2] * light]);
    }
}

fn glint(out: &mut Vec<f32>, p: Point, aspect: f32, size: f32, light: f32, color: RGB) {
    for d in [[size * 0.68 / aspect, 0.0], [0.0, size]] {
        for s in [-1.0, 1.0] {
            line(
                out,
                p,
                [p[0] + s * d[0], p[1] + s * d[1]],
                color,
                light,
                0.0,
            );
        }
    }
}

fn draw(out: &mut Vec<f32>, time: f32, aspect: f32, quality: f32) {
    let narrow = aspect.min(1.0);
    for (id, &(x, y, radius, offset, interval, base)) in SHELLS.iter().enumerate() {
        let clock = time + offset;
        let cycle = (clock / interval).floor();
        let age = clock - cycle * interval;
        let mut rng =
            Random((id as u32 + 3).wrapping_mul(429887) ^ (cycle as u32).wrapping_mul(0x9e3779b9));
        let cx = x * (0.86 + 0.14 * narrow) + (rng.next() - 0.5) * 0.10;
        let cy = y + (1.0 - narrow) * 0.105 + (rng.next() - 0.5) * 0.095;
        let r = radius * narrow.sqrt() * (0.93 + 0.15 * rng.next());
        let color = if cycle > 0.0 && rng.next() < 0.34 {
            GOLD
        } else {
            base
        };
        let willow = color == GOLD;
        let life = if willow { 2.83 } else { 2.22 };

        // Rising comet decelerates just before ignition.
        let launch = 1.0 + (age - interval) / 1.32;
        if launch >= 0.0 {
            let at = |t: f32| {
                let left = 1.0 - t;
                [
                    cx + x * 0.12 * left + 0.002 * (t * 37.0).sin() / aspect,
                    cy - (cy + 0.93) * left * (1.0 - 0.44 * t),
                ]
            };
            let mut last = at(launch);
            for j in 1..=24 {
                let f = j as f32 / 24.0;
                let tip = at((launch - f * 0.29).max(0.0));
                line(
                    out,
                    last,
                    tip,
                    GOLD,
                    0.8 * (1.0 - f).powi(2),
                    0.66 * (1.0 - f).powi(2),
                );
                last = tip;
            }
            glint(out, at(launch), aspect, 0.009, 1.2, PEARL);
            continue;
        }
        if age >= life {
            continue;
        }
        let flash = (1.0 - age / 0.23).max(0.0);
        glint(out, [cx, cy], aspect, 0.15 * r, 2.4 * flash, PEARL);

        let n = ((54.0 + radius * 202.0) * quality) as usize;
        let steps = if quality < 0.8 { 8 } else { 13 };
        for i in 0..n {
            // A spherical outer shell and a slower, contrasting inner peony.
            let core = i % 5 == 0;
            let z = 2.0 * rng.next() - 1.0;
            let phi = TAU * rng.next();
            let speed = if core { 0.32 } else { 0.77 } + 0.27 * rng.next();
            let lateral = (1.0 - z * z).sqrt() * speed;
            let (sin, cos) = phi.sin_cos();
            let vx = lateral * cos;
            let vy = lateral * sin + 0.105;
            let vz = speed * z;
            let drag = 1.44 + rng.next() * 0.49;
            let gravity = 0.135 + rng.next() * 0.055;
            let curl = (rng.next() - 0.38) * 0.053;
            let lifetime = life * (0.59 + 0.41 * rng.next()) * if core { 0.72 } else { 1.0 };
            let phase = rng.next() * TAU;
            let seed = rng.next();
            let duration = (if willow { 1.10 } else { 0.74 }) * (0.64 + 0.59 * rng.next());
            if age >= lifetime {
                continue;
            }
            let at = |t: f32| {
                let distance = 2.8 * t / (1.0 + drag * t);
                let projection = r / (1.0 - 0.235 * vz * distance);
                [
                    cx + projection * (vx * distance + curl * t * t) / aspect,
                    cy + projection * (vy * distance - gravity * t * t),
                ]
            };
            let fade = ((lifetime - age) * 2.1).min(1.0);
            let shimmer = 0.76 + 0.24 * (phase + age * (10.0 + seed * 15.0)).sin();
            let intensity =
                1.65 * fade * shimmer * (0.86 + vz * 0.27) * (1.0 - 0.58 * age / lifetime);
            let tint = if core || seed < 0.09 {
                PEARL
            } else {
                mix(color, PEARL, seed * 0.17)
            };
            let tip = at(age);
            let tail = duration.min(age * 0.94);
            let mut last = tip;
            let mut light = intensity;
            for j in 1..=steps {
                let f = j as f32 / steps as f32;
                let next = at(age - tail * f);
                let mut brightness = intensity * (1.0 - f) * (0.74 - 0.33 * f);
                if willow && j % 3 == 0 {
                    brightness *= 0.38;
                }
                line(out, last, next, tint, light, brightness);
                last = next;
                light = brightness;
            }
            if seed > 0.74 || (willow && shimmer > 0.92) {
                glint(
                    out,
                    tip,
                    aspect,
                    0.006 + 0.006 * seed,
                    1.5 * intensity,
                    mix(tint, PEARL, 0.48),
                );
            }
        }
    }
}

/// The pointer is valid until the next render on this thread.
#[no_mangle]
pub extern "C" fn render(time: f32, aspect: f32, quality: f32) -> *const f32 {
    FRAME.with(|frame| {
        let mut data = frame.borrow_mut();
        data.clear();
        draw(
            &mut data,
            time.max(0.0),
            aspect.max(0.05),
            quality.clamp(0.5, 1.0),
        );
        data.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn count() -> i32 {
    FRAME.with(|frame| (frame.borrow().len() / STRIDE) as i32)
}
