//! Fired enamel in the floor and on the lift apron. A quiet silhouette as well
//! as a colour identifies the proprietor, even from the overhead camera.
use super::*;
use sim::{
    grid::FactionId,
    prototype_map::{BIOTECH_HOUSE, POWER_UTILITY, WATER_MONOPOLY},
    sites::*,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Finish {
    Inlaid,
    Plain,
    Patched,
}

pub(super) fn finish(site: Location) -> Finish {
    use Finish::*;
    match site.building() {
        Building::Street(l) if l.outer() || (l.plot() + l.ring()).is_multiple_of(5) => Patched,
        Building::Street(l) if l.ring() < 4 && site.wing() == Wing::Front => Inlaid,
        Building::Reserve | Building::Pax => Inlaid,
        Building::Senate | Building::Caisson | Building::Skyward => Patched,
        _ => Plain,
    }
}

/// Draws in the units of `art/ui/crests.svg`: a 48 unit square with y pointing down.
struct Pen<'a> {
    batch: &'a mut Batch,
    centre: Vec3,
}

type Point = (f32, f32);
// The brass rim is 22.4 units out in the drawing and 0.396 m out on the floor.
const UNIT: f32 = 0.396 / 22.4;
const RELIEF: f32 = 0.013;

impl Pen<'_> {
    fn at(&self, (x, y): Point) -> Vec3 {
        self.centre + Vec3::new(x - 24., 0., y - 24.) * UNIT
    }

    /// Later marks sit on top of earlier ones.
    fn raise(&mut self) {
        self.centre += up(0.005);
    }

    /// A convex outline in either direction.
    fn fill(&mut self, outline: &[Point], ink: Paint) {
        let area: f32 = (0..outline.len())
            .map(|i| {
                let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
                a.0 * b.1 - b.0 * a.1
            })
            .sum();
        let mut top: Vec<_> = outline.iter().map(|p| self.at(*p) + up(RELIEF)).collect();
        if area > 0. {
            top.reverse();
        }
        for i in 1..top.len() - 1 {
            self.batch
                .quad([top[0], top[i], top[i + 1], top[i + 1]], ink);
        }
        for i in 0..top.len() {
            let (a, b) = (top[i], top[(i + 1) % top.len()]);
            self.batch.quad([a - up(RELIEF), b - up(RELIEF), b, a], ink);
        }
    }

    fn rect(&mut self, (x, y): Point, (w, h): Point, ink: Paint) {
        self.fill(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], ink);
    }

    fn line(&mut self, a: Point, b: Point, width: f32, ink: Paint) {
        let along = Vec2::new(b.0 - a.0, b.1 - a.1).normalize() * (width * 0.5);
        let (x, y) = (along.x, along.y);
        self.fill(
            &[
                (a.0 - y, a.1 + x),
                (a.0 + y, a.1 - x),
                (b.0 + y, b.1 - x),
                (b.0 - y, b.1 + x),
            ],
            ink,
        );
    }

    fn dot(&mut self, p: Point, r: f32, ink: Paint) {
        let base = self.at(p);
        self.batch.drum(base, r * UNIT, r * UNIT, RELIEF, 16, ink);
    }

    fn hoop(&mut self, p: Point, r: f32, width: f32, ink: Paint) {
        let base = self.at(p);
        self.batch.ring(base, r * UNIT, width * UNIT, RELIEF, ink);
    }
}

/// Points along a quadratic curve, both ends included.
fn curve(a: Point, control: Point, b: Point) -> [Point; 7] {
    std::array::from_fn(|i| {
        let t = i as f32 / 6.;
        let (u, v, w) = ((1. - t) * (1. - t), 2. * t * (1. - t), t * t);
        (
            a.0 * u + control.0 * v + b.0 * w,
            a.1 * u + control.1 * v + b.1 * w,
        )
    })
}

/// Points around part of an ellipse, turned by `tilt`.
fn arc(p: Point, (rx, ry): Point, tilt: f32, from: f32, to: f32) -> [Point; 13] {
    let (sin, cos) = tilt.sin_cos();
    std::array::from_fn(|i| {
        let a = from + (to - from) * i as f32 / 12.;
        let (x, y) = (rx * a.cos(), ry * a.sin());
        (p.0 + x * cos - y * sin, p.1 + x * sin + y * cos)
    })
}

fn mirrored<const N: usize>(points: [Point; N]) -> [Point; N] {
    points.map(|(x, y)| (48. - x, y))
}

/// The faction's crest from `art/ui/crests.svg`, in fired enamel.
pub(super) fn plaque(m: &mut Batch, p: Vec3, id: FactionId) {
    use std::f32::consts::{PI, TAU};
    let field = livery(id);
    let ink = match id {
        BIOTECH_HOUSE | PAX => IVORY,
        _ => NAVY,
    };
    m.disk(p, 0.41, 0.014, field);
    m.ring(p + up(0.014), 0.396, 0.031, 0.009, BRASS);
    let mut pen = Pen {
        batch: m,
        centre: p + up(0.014),
    };
    match id {
        // The palace rotunda inside a laurel.
        SENATE => {
            for (x, y, tilt) in [
                (15.9, 34.4, 14_f32),
                (11.5, 28.3, 47.),
                (11.2, 20.8, 80.),
                (15., 14.3, 113.),
            ] {
                let leaf = arc((x, y), (4.1, 2.), tilt.to_radians(), 0., TAU);
                pen.fill(&leaf[..12], ink);
                pen.fill(&mirrored(leaf)[..12], ink);
            }
            pen.fill(&arc((24., 20.5), (6., 6.), 0., PI, TAU), ink);
            pen.rect((22.9, 11.5), (2.2, 4.), ink);
            pen.rect((16.5, 21.8), (15., 2.2), ink);
            for x in [18., 22.8, 27.6] {
                pen.rect((x, 25.2), (2.4, 6.), ink);
            }
            pen.rect((16.5, 32.2), (15., 2.4), ink);
        }
        // Six petals around a brass heart.
        BIOTECH_HOUSE => {
            for petal in [
                (24., 15.4),
                (31.4, 19.7),
                (31.4, 28.3),
                (24., 32.6),
                (16.6, 28.3),
                (16.6, 19.7),
            ] {
                pen.dot(petal, 5., ink);
            }
            pen.raise();
            pen.dot((24., 24.), 5.4, field);
            pen.raise();
            pen.dot((24., 24.), 3.7, BRASS);
        }
        // A drop between two sluice posts.
        WATER_MONOPOLY => {
            let mut drop = vec![(24., 10.5), (25.2, 12.1), (27.8, 16.2), (30.3, 21.4)];
            drop.extend(arc((24., 26.5), (7.5, 7.5), 0., 0., PI));
            drop.extend([(17.7, 21.4), (20.2, 16.2), (22.8, 12.1)]);
            pen.fill(&drop, ink);
            for x in [11., 37.] {
                pen.line((x, 15.8), (x, 32.2), 3., ink);
            }
        }
        // A spring that divides inside the ring main.
        POWER_UTILITY => {
            pen.hoop((24., 24.), 13., 3.2, ink);
            pen.line((24., 32.7), (24., 18.), 3., ink);
            let branch = curve((24., 19.5), (17.8, 15.5), (17., 24.));
            for side in [branch, mirrored(branch)] {
                for step in side.windows(2) {
                    pen.line(step[0], step[1], 3., ink);
                }
                // Round the elbows and the tip.
                for joint in &side[1..] {
                    pen.dot(*joint, 1.5, ink);
                }
            }
        }
        // A keystone holding its arch.
        RESERVE => {
            let stone = BRASS.tint(0xcf9847);
            for block in [
                [(9., 29.), (11.9, 20.2), (17.5, 24.3), (16., 29.)],
                [(12.7, 19.2), (19.1, 14.8), (21.4, 21.4), (18., 23.8)],
            ] {
                pen.fill(&block, stone);
                pen.fill(&mirrored(block), stone);
            }
            for x in [9., 32.] {
                pen.rect((x, 31.), (7., 5.5), stone);
            }
            pen.fill(
                &[(18.5, 10.), (29.5, 10.), (26.8, 23.5), (21.2, 23.5)],
                BRASS,
            );
        }
        // A shield with a ribbon across it.
        PAX => {
            pen.fill(
                &[
                    (24., 9.5),
                    (35.5, 13.5),
                    (35.5, 23.5),
                    (34.2, 29.3),
                    (30.5, 34.3),
                    (24., 38.7),
                    (17.5, 34.3),
                    (13.8, 29.3),
                    (12.5, 23.5),
                    (12.5, 13.5),
                ],
                ink,
            );
            pen.raise();
            pen.rect((9., 19.), (30., 9.), field);
            pen.raise();
            pen.rect((10., 20.8), (28., 5.4), BRASS);
        }
        // An eye that fills the screen.
        PANORAMA => {
            for y in [13., 32.] {
                pen.rect((9.5, y), (29., 3.), ink);
            }
            for x in [9.5, 35.5] {
                pen.rect((x, 13.), (3., 22.), ink);
            }
            let mut eye = curve((14.5, 24.), (24., 14.5), (33.5, 24.)).to_vec();
            eye.extend(&curve((33.5, 24.), (24., 33.5), (14.5, 24.))[1..6]);
            pen.fill(&eye, ink);
            pen.raise();
            pen.dot((24., 24.), 3., field);
        }
        // A lidless eye looking up.
        SKYWARD => {
            pen.hoop((24., 27.5), 8.5, 3., ink);
            pen.dot((24., 27.5), 3.2, ink);
            for (a, b) in [
                ((24., 15.7), (24., 8.3)),
                ((16.4, 18.2), (11.6, 11.8)),
                ((31.7, 18.2), (36.3, 11.8)),
            ] {
                pen.line(a, b, 3., ink);
            }
        }
        // The city deck on three driven piles.
        CAISSON => {
            pen.rect((8.5, 13.), (31., 3.5), ink);
            for (left, width, tip) in [(13., 5., 37.5), (20.3, 7.4, 38.5), (30., 5., 37.5)] {
                let right = left + width;
                pen.fill(
                    &[
                        (left, 19.),
                        (right, 19.),
                        (right, 34.),
                        (left + width * 0.5, tip),
                        (left, 34.),
                    ],
                    ink,
                );
            }
        }
        _ => pen.hoop((24., 24.), 11.9, 2.4, ink),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::image::{CompressedImageFormats, ImageType};
    use bevy::mesh::{Mesh, VertexAttributeValues};

    /// Looks straight down on the mesh and reads the highest colour at each point.
    fn seen(mesh: &Mesh, x: f32, z: f32) -> Option<[f32; 4]> {
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions");
        };
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("colours");
        };
        let indices: Vec<_> = mesh.indices().unwrap().iter().collect();
        let mut best: Option<(f32, [f32; 4])> = None;
        for t in indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| Vec3::from(points[i]));
            let normal = (b - a).cross(c - a);
            // Skip the sides, and anything whose face points down.
            if normal.y <= 1e-9 || normal.y < normal.length() * 0.9 {
                continue;
            }
            let p = Vec3::new(x, a.y, z);
            let inside = [(a, b), (b, c), (c, a)]
                .into_iter()
                .all(|(s, e)| (e - s).cross(p - s).y >= -1e-9);
            if inside && best.is_none_or(|(y, _)| a.y > y) {
                best = Some((a.y, colors[t[0]]));
            }
        }
        best.map(|(_, c)| c)
    }

    #[test]
    fn the_floor_enamel_matches_each_drawn_crest() {
        let sheet = Image::from_buffer(
            include_bytes!("../../../assets/ui/crests.png"),
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            default(),
            default(),
        )
        .unwrap();
        for id in [
            SENATE,
            PAX,
            POWER_UTILITY,
            WATER_MONOPOLY,
            CAISSON,
            BIOTECH_HOUSE,
            PANORAMA,
            SKYWARD,
            RESERVE,
        ] {
            let cell = crate::symbols::Crest::of(id).unwrap().rect();
            let mut batch = Batch::enamel();
            plaque(&mut batch, Vec3::ZERO, id);
            let mesh = batch.mesh();
            let (mut same, mut total) = (0, 0);
            for row in 0..32 {
                for column in 0..32 {
                    // Each sheet cell is 64 pixels for 48 units.
                    let (px, py) = (column * 2 + 1, row * 2 + 1);
                    let p = (Vec2::new(px as f32, py as f32) + 0.5) * 0.75 - 24.;
                    // The rim is shared. Only the field and its ink can differ.
                    if p.length() > 18.5 {
                        continue;
                    }
                    let (x, y) = (cell.min.x as u32 + px, cell.min.y as u32 + py);
                    let ink = |x, y| sheet.get_color_at(x, y).unwrap().to_linear();
                    let gap = |a: LinearRgba, b: LinearRgba| {
                        (a.red - b.red).abs() + (a.green - b.green).abs() + (a.blue - b.blue).abs()
                    };
                    let drawn = ink(x, y);
                    // An outline's blended pixels match neither side of it.
                    if [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                        .iter()
                        .any(|&(x, y)| gap(drawn, ink(x, y)) > 0.1)
                    {
                        continue;
                    }
                    let enamel = seen(&mesh, p.x * UNIT, p.y * UNIT).unwrap();
                    total += 1;
                    same += usize::from(gap(drawn, LinearRgba::from_f32_array(enamel)) < 0.35);
                }
            }
            assert!(total > 100);
            assert!(same * 100 >= total * 95, "{id:?} matches {same} of {total}");
        }
    }
}
