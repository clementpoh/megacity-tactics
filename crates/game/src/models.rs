//! Shared, vertex-coloured meshes sized for the tactical grid.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use finishes::{Finish, Paint};

pub(crate) mod actors;
pub(crate) mod finishes;
mod geometry;
pub(crate) mod scenery;

const STEEL: u32 = 0x334958;
const IVORY: u32 = 0xe4e1cc;
const BLUE: u32 = 0x409ed2;
const AMBER: u32 = 0xeac35b;
const ORANGE: u32 = 0xea8b4c;

fn paint(rgb: u32) -> Color {
    let channel = |shift| ((rgb >> shift) & 255u32) as f32 / 255.0;
    Color::srgb(channel(16), channel(8), channel(0))
}

#[derive(Default)]
struct Model(Option<Mesh>);

impl Model {
    fn block(&mut self, centre: [f32; 3], size: [f32; 3], rgb: impl Into<Paint>) {
        self.angled_block(centre, size, Quat::IDENTITY, rgb);
    }

    fn angled_block(
        &mut self,
        centre: [f32; 3],
        [width, height, depth]: [f32; 3],
        rotation: Quat,
        rgb: impl Into<Paint>,
    ) {
        self.add(
            Cuboid::new(width, height, depth).into(),
            centre,
            rotation,
            Vec3::ONE,
            rgb,
        );
    }

    fn tube(
        &mut self,
        centre: [f32; 3],
        radius: f32,
        length: f32,
        rotation: Quat,
        rgb: impl Into<Paint>,
    ) {
        let mesh = Cylinder::new(radius, length).mesh().resolution(28).build();
        self.add(mesh, centre, rotation, Vec3::ONE, rgb);
    }

    fn bolt(&mut self, centre: [f32; 3], radius: f32, rotation: Quat, rgb: impl Into<Paint>) {
        let mesh = Cylinder::new(radius, radius * 0.84)
            .mesh()
            .resolution(6)
            .build();
        self.add(mesh, centre, rotation, Vec3::ONE, rgb);
    }

    fn ball(&mut self, centre: [f32; 3], radii: [f32; 3], rgb: impl Into<Paint>) {
        let mesh = Sphere::new(1.0).mesh().uv(24, 12);
        self.add(mesh, centre, Quat::IDENTITY, Vec3::from_array(radii), rgb);
    }

    fn rounded(&mut self, centre: [f32; 3], size: [f32; 3], radius: f32, rgb: impl Into<Paint>) {
        self.rounded_rotated(centre, size, radius, Quat::IDENTITY, rgb);
    }

    fn rounded_rotated(
        &mut self,
        centre: [f32; 3],
        size: [f32; 3],
        radius: f32,
        rotation: Quat,
        rgb: impl Into<Paint>,
    ) {
        self.add(
            geometry::filleted_box(size, radius),
            centre,
            rotation,
            Vec3::ONE,
            rgb,
        );
    }

    fn taper(
        &mut self,
        start: [f32; 3],
        end: [f32; 3],
        [base, tip]: [f32; 2],
        rgb: impl Into<Paint>,
    ) {
        let (start, end) = (Vec3::from_array(start), Vec3::from_array(end));
        let axis = end - start;
        let mesh = ConicalFrustum {
            radius_top: tip,
            radius_bottom: base,
            height: axis.length(),
        }
        .mesh()
        .resolution(16)
        .build();
        let rotation = Quat::from_rotation_arc(Vec3::Y, axis.normalize());
        self.add(
            mesh,
            start.midpoint(end).to_array(),
            rotation,
            Vec3::ONE,
            rgb,
        );
    }

    fn split_pipe(&mut self, centre: [f32; 3], radius: f32, length: f32, rotation: Quat, rgb: u32) {
        let (tube, rim) = geometry::fractured_pipe(radius, length);
        self.add(tube, centre, rotation, Vec3::ONE, Finish::Paint.colour(rgb));
        self.add(
            rim,
            centre,
            rotation,
            Vec3::ONE,
            Finish::Metal.colour(0xdce3dd),
        );
    }

    fn coloured_mesh(&mut self, mesh: Mesh, centre: [f32; 3], rgb: impl Into<Paint>) {
        self.add(mesh, centre, Quat::IDENTITY, Vec3::ONE, rgb);
    }

    fn panel(&mut self, corners: [[f32; 3]; 4], rgb: impl Into<Paint>) {
        self.coloured_mesh(geometry::panel(corners), [0.; 3], rgb);
    }

    fn add(
        &mut self,
        mut mesh: Mesh,
        centre: [f32; 3],
        rotation: Quat,
        scale: Vec3,
        rgb: impl Into<Paint>,
    ) {
        let paint = rgb.into();
        let colour = self::paint(paint.rgb).to_linear().to_f32_array();
        if let Some(VertexAttributeValues::Float32x2(uvs)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
        {
            for uv in uvs {
                *uv = paint.finish.atlas_uv(*uv);
            }
        }
        let count = mesh.count_vertices();
        let piece = mesh
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![colour; count])
            .transformed_by(Transform {
                translation: centre.into(),
                rotation,
                scale,
            });
        match &mut self.0 {
            Some(model) => model
                .merge(&piece)
                .expect("matching primitive mesh attributes"),
            None => self.0 = Some(piece),
        }
    }

    fn build(self) -> Mesh {
        self.0.expect("every tactical model has geometry")
    }
}
