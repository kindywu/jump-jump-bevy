use bevy::prelude::*;

use crate::player::Accumulator;

#[derive(Debug, Component)]
pub struct CurrentPlatform;

#[derive(Debug, Component)]
pub struct NextPlatform;

#[derive(Debug, Component)]
pub enum PlatformShape {
    Box,
    Cylinder,
}

impl PlatformShape {
    pub fn mesh(&self) -> Mesh {
        match self {
            Self::Box => Mesh::from(Cuboid::new(1.5, 1.0, 1.5)),
            Self::Cylinder => Mesh::from(Cylinder::new(0.75, 1.0)),
        }
    }

    pub fn is_landed_on_platform(&self, platform_pos: Vec3, landing_pos: Vec3) -> bool {
        match self {
            Self::Box => {
                (landing_pos.x - platform_pos.x).abs() < 1.5 / 2.0
                    && (landing_pos.z - platform_pos.z).abs() < 1.5 / 2.0
            }
            Self::Cylinder => {
                (landing_pos.x - platform_pos.x).abs() < 0.75
                    && (landing_pos.z - platform_pos.z).abs() < 0.75
            }
        }
    }

    pub fn is_touched_player(
        &self,
        platform_pos: Vec3,
        landing_pos: Vec3,
        player_radius: f32,
    ) -> bool {
        match self {
            Self::Box => {
                (landing_pos.x - platform_pos.x).abs() < (1.5 / 2.0 + player_radius)
                    && (landing_pos.z - platform_pos.z).abs() < (1.5 / 2.0 + player_radius)
            }
            Self::Cylinder => {
                (landing_pos.x - platform_pos.x).abs() < (0.75 + player_radius)
                    && (landing_pos.z - platform_pos.z).abs() < (0.75 + player_radius)
            }
        }
    }
}

fn spawn_rand_platform<T: Component>(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
    component: T,
) {
    let platform_shape = rand_platform_shape();
    commands.spawn((
        Mesh3d(meshes.add(platform_shape.mesh())),
        MeshMaterial3d(materials.add(rand_platform_color())),
        Transform::from_translation(pos),
        platform_shape,
        component,
    ));
}

pub fn setup_first_platform(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    spawn_rand_platform(
        &mut commands,
        &mut meshes,
        &mut materials,
        Vec3::new(0.0, 0.5, 0.0),
        CurrentPlatform,
    );
}

pub fn generate_next_platform(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    q_current_platform: Query<&Transform, With<CurrentPlatform>>,
    q_next_platform: Query<Entity, With<NextPlatform>>,
) {
    if q_next_platform.is_empty() {
        let current_platform = q_current_platform.single().unwrap();
        let rand_distance = rand::random::<f32>() * 1.5 + 2.5;
        let next_pos = if rand::random::<bool>() {
            Vec3::new(
                current_platform.translation.x + rand_distance,
                0.5,
                current_platform.translation.z,
            )
        } else {
            Vec3::new(
                current_platform.translation.x,
                0.5,
                current_platform.translation.z - rand_distance,
            )
        };

        spawn_rand_platform(
            &mut commands,
            &mut meshes,
            &mut materials,
            next_pos,
            NextPlatform,
        );
    }
}

pub fn animate_platform_accumulation(
    accumulator: Res<Accumulator>,
    mut q_current_platform: Query<&mut Transform, With<CurrentPlatform>>,
    time: Res<Time>,
) {
    let mut current_platform = q_current_platform.single_mut().unwrap();
    match accumulator.0 {
        Some(_) => {
            current_platform.scale.y =
                (current_platform.scale.y - 0.15 * time.delta_secs()).max(0.6);
        }
        None => {
            // 回弹效果：平滑 lerp 回 Vec3::ONE
            current_platform.scale = current_platform.scale.lerp(Vec3::ONE, 5.0 * time.delta_secs());
        }
    }
}

pub fn clear_platforms(mut commands: Commands, q_platforms: Query<Entity, With<PlatformShape>>) {
    for platform in &q_platforms {
        commands.entity(platform).despawn();
    }
}

fn rand_platform_color() -> Color {
    Color::srgb(rand::random(), rand::random(), rand::random())
}

fn rand_platform_shape() -> PlatformShape {
    let selection = (rand::random::<f32>() * 2.0) as i32;
    match selection {
        0 => PlatformShape::Box,
        1 => PlatformShape::Cylinder,
        _ => PlatformShape::Box,
    }
}
