use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::sprite::ColorMaterial;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, bevy::render::render_asset::RenderAssetUsages::RENDER_WORLD);
    
    // Triangle vertices (positions)
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [0.0, 0.5, 0.0],   // Top vertex
            [-0.5, -0.5, 0.0], // Bottom left vertex
            [0.5, -0.5, 0.0],  // Bottom right vertex
        ],
    );

    // Vertex colors: red, green, blue
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_COLOR,
        vec![
            [1.0, 0.0, 0.0, 1.0], // Red
            [0.0, 1.0, 0.0, 1.0], // Green  
            [0.0, 0.0, 1.0, 1.0], // Blue
        ],
    );

    // Triangle indices
    mesh.insert_indices(Indices::U32(vec![0, 1, 2]));

    commands.spawn((
        Mesh2d(meshes.add(mesh)),
        MeshMaterial2d(materials.add(ColorMaterial::default())),
        Transform::from_scale(Vec3::splat(200.0)), // Scale up the triangle to make it visible
    ));
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .run();
}
