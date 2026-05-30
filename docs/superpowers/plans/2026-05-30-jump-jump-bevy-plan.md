# Jump-Jump Bevy 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 在 jump-jump-bevy 项目中完整实现微信跳一跳 3D 游戏，从源项目移植并修复 3 个 TODO。

**Architecture:** 5 个 Rust 模块 (main, camera, player, platform, ui) + Bevy 0.18 状态机驱动 + Hanabi 粒子特效。源项目代码直接移植，函数和结构保持一致。

**Tech Stack:** Rust 2024, Bevy 0.18.1, bevy_hanabi 0.18, rand 0.10 (仅桌面平台，无 WASM)

---

### Task 1: 项目初始化与资源拷贝

**Files:**
- Modify: `Cargo.toml`
- Create via copy: `assets/` (from source, exclude background.jpg)

- [ ] **Step 1: 更新 Cargo.toml 依赖**

```toml
[package]
name = "jump-jump"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy_hanabi = "0.18.0"
rand = "0.10.1"
bevy = { version = "0.18.1", features = ["mp3"] }
```

- [ ] **Step 2: 拷贝资源文件（排除 background.jpg）**

```bash
cp -r C:/ws/game/jump-jump/assets/fonts C:/ws/game/jump-jump-bevy/assets/fonts
cp -r C:/ws/game/jump-jump/assets/sounds C:/ws/game/jump-jump-bevy/assets/sounds
mkdir -p C:/ws/game/jump-jump-bevy/assets/texture
cp C:/ws/game/jump-jump/assets/texture/btn_back.png C:/ws/game/jump-jump-bevy/assets/texture/
cp C:/ws/game/jump-jump/assets/texture/btn_home.png C:/ws/game/jump-jump-bevy/assets/texture/
cp C:/ws/game/jump-jump/assets/texture/btn_restart.png C:/ws/game/jump-jump-bevy/assets/texture/
cp C:/ws/game/jump-jump/assets/texture/btn_start.png C:/ws/game/jump-jump-bevy/assets/texture/
cp C:/ws/game/jump-jump/assets/texture/player.png C:/ws/game/jump-jump-bevy/assets/texture/
cp C:/ws/game/jump-jump/assets/texture/title.png C:/ws/game/jump-jump-bevy/assets/texture/
```

- [ ] **Step 3: 验证编译**

```bash
cargo check
```

Expected: 编译通过（main.rs 仍是 hello world）。

- [ ] **Step 4: Commit**

```bash
git add Cargo.toml assets/
git commit -m "feat: initialize project with dependencies and assets"
```

---

### Task 2: 实现 GameState 和 UI 模块

**Files:**
- Create: `src/ui.rs`
- Modify: `src/main.rs` (添加 mod 声明)

- [ ] **Step 1: 创建 `src/ui.rs`**

```rust
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::player::{JumpState, INITIAL_PLAYER_POS};

#[derive(Debug, Clone, Eq, PartialEq, Hash, Default, States)]
pub enum GameState {
    #[default]
    MainMenu,
    Playing,
    GameOver,
}

#[derive(Debug, Resource)]
pub struct GameSounds {
    pub start: Handle<AudioSource>,
    pub accumulation: Handle<AudioSource>,
    pub fall: Handle<AudioSource>,
    pub success: Handle<AudioSource>,
}

#[derive(Component)]
pub enum MenuButtonAction {
    StartGame,
    RestartGame,
    BackToMainMenu,
}

#[derive(Component)]
pub struct OnMainMenuScreen;
#[derive(Component)]
pub struct OnGameOverMenuScreen;

#[derive(Debug, Resource)]
pub struct Score(pub u32);

#[derive(Debug, Component)]
pub struct Scoreboard;

#[derive(Debug, Resource)]
pub struct ScoreUpQueue(pub Vec<ScoreUpEvent>);
#[derive(Debug)]
pub struct ScoreUpEvent {
    pub landing_pos: Vec3,
}

#[derive(Debug, Component)]
pub struct ScoreUpEffect(pub Vec3);

pub fn setup_game_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(GameSounds {
        start: asset_server.load("sounds/start.mp3"),
        accumulation: asset_server.load("sounds/accumulation.mp3"),
        fall: asset_server.load("sounds/fall.mp3"),
        success: asset_server.load("sounds/success.mp3"),
    });
}

pub fn setup_main_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            OnMainMenuScreen,
        ))
        .with_children(|parent| {
            parent
                .spawn((Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                },))
                .with_children(|parent| {
                    parent.spawn((ImageNode::new(
                        asset_server.load("texture/title.png").into(),
                    ),));

                    parent.spawn((
                        Button,
                        Node {
                            width: Val::Px(150.),
                            height: Val::Px(60.),
                            margin: UiRect::all(Val::Px(10.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        ImageNode::new(asset_server.load("texture/btn_start.png").into()),
                        MenuButtonAction::StartGame,
                    ));
                });
        });
}

pub fn setup_game_over_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            OnGameOverMenuScreen,
        ))
        .with_children(|parent| {
            parent
                .spawn((Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                },))
                .with_children(|parent| {
                    parent.spawn((ImageNode::new(asset_server.load("texture/title.png")),));

                    parent
                        .spawn((Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            ..default()
                        },))
                        .with_children(|parent| {
                            parent.spawn((
                                Button,
                                Node {
                                    width: Val::Px(40.),
                                    height: Val::Px(40.),
                                    margin: UiRect::all(Val::Px(10.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                ImageNode::new(asset_server.load("texture/btn_home.png")),
                                MenuButtonAction::BackToMainMenu,
                            ));

                            parent.spawn((
                                Button,
                                Node {
                                    width: Val::Px(150.),
                                    height: Val::Px(60.),
                                    margin: UiRect::all(Val::Px(10.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                ImageNode::new(asset_server.load("texture/btn_restart.png")),
                                MenuButtonAction::RestartGame,
                            ));
                        });
                });
        });
}

pub fn setup_scoreboard(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Text::new("Score: "),
        TextColor(Color::srgb(0.5, 0.5, 1.0)),
        TextFont {
            font: asset_server.load("fonts/num.ttf"),
            font_size: 40.0,
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(30.0),
            left: Val::Px(30.0),
            ..default()
        },
        Scoreboard,
    ));
}

pub fn update_scoreboard(score: Res<Score>, mut texts: Query<&mut Text, With<Scoreboard>>) {
    if score.is_changed() {
        for mut text in &mut texts {
            text.0 = score.0.to_string();
        }
    }
}

pub fn sync_score_up_effect(
    mut q_score_up_effect: Query<(&mut Node, &mut ScoreUpEffect)>,
    q_camera: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    q_windows: Query<&Window, With<PrimaryWindow>>,
) {
    let (camera, camera_global_transform) = q_camera.single().unwrap();
    let window = q_windows.single().unwrap();
    for (mut score_up_effect_style, score_up_effect) in &mut q_score_up_effect {
        let viewport_pos = camera
            .world_to_viewport(camera_global_transform, score_up_effect.0)
            .unwrap();
        score_up_effect_style.top = Val::Px(window.resolution.height() - viewport_pos.y);
        score_up_effect_style.left = Val::Px(viewport_pos.x);
    }
}

pub fn shift_score_up_effect(
    mut commands: Commands,
    mut q_score_up_effect: Query<(Entity, &mut TextColor, &mut ScoreUpEffect)>,
    time: Res<Time>,
) {
    for (entity, mut text_color, mut score_up_effect) in &mut q_score_up_effect {
        score_up_effect.0.y += 1.0 * time.delta_secs();
        let alpha = text_color.0.alpha();
        text_color.0.set_alpha(alpha * 0.97);
        if score_up_effect.0.y > INITIAL_PLAYER_POS.y + 1.2 {
            commands.entity(entity).despawn();
        }
    }
}

pub fn spawn_score_up_effect(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut score_up_queue: ResMut<ScoreUpQueue>,
    jump_state: Res<JumpState>,
    q_camera: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    q_windows: Query<&Window, With<PrimaryWindow>>,
) {
    if jump_state.completed {
        let window = q_windows.single().unwrap();
        for score_up_event in score_up_queue.0.iter_mut() {
            let (camera, camera_global_transform) = q_camera.single().unwrap();
            let viewport_pos = camera
                .world_to_viewport(camera_global_transform, score_up_event.landing_pos)
                .unwrap();
            commands.spawn((
                Text::new("+1"),
                TextColor(Color::srgb(0.5, 0.5, 1.0)),
                TextFont {
                    font: asset_server.load("fonts/num.ttf"),
                    font_size: 40.0,
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(window.resolution.height() - viewport_pos.y),
                    left: Val::Px(viewport_pos.x),
                    ..default()
                },
                ScoreUpEffect(score_up_event.landing_pos),
            ));
        }
        score_up_queue.0.clear();
    }
}

pub fn click_button(
    mut interaction_query: Query<
        (&Interaction, &MenuButtonAction),
        (Changed<Interaction>, With<Button>),
    >,
    mut next_game_state: ResMut<NextState<GameState>>,
) {
    for (interaction, menu_button_action) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => match menu_button_action {
                MenuButtonAction::StartGame => {
                    info!("StartGame button clicked");
                    next_game_state.set(GameState::Playing);
                }
                MenuButtonAction::RestartGame => {
                    info!("RestartGame button clicked");
                    next_game_state.set(GameState::Playing);
                }
                MenuButtonAction::BackToMainMenu => {
                    info!("BackToMainMenu button clicked");
                    next_game_state.set(GameState::MainMenu);
                }
            },
            _ => {}
        }
    }
}

pub fn despawn_screen<T: Component>(to_despawn: Query<Entity, With<T>>, mut commands: Commands) {
    for entity in &to_despawn {
        commands.entity(entity).despawn();
    }
}

pub fn despawn_scoreboard(mut commands: Commands, q_scoreboard: Query<Entity, With<Scoreboard>>) {
    for scoreboard in &q_scoreboard {
        commands.entity(scoreboard).despawn();
    }
}

pub fn reset_score(mut score: ResMut<Score>) {
    score.0 = 0;
}
```

- [ ] **Step 2: 更新 `src/main.rs` 添加 ui 模块声明**

将 main.rs 内容替换为：
```rust
mod ui;

fn main() {
    println!("Hello, world!");
}
```

- [ ] **Step 3: 验证编译**

```bash
cargo check
```

Expected: 编译通过，可能有未使用导入的警告（后续任务会使用）。

---

### Task 3: 实现 Camera 和 Platform 模块

**Files:**
- Create: `src/camera.rs`
- Create: `src/platform.rs`
- Modify: `src/main.rs` (添加 mod 声明)

- [ ] **Step 1: 创建 `src/camera.rs`**

```rust
use crate::player::{FallState, JumpState, Player, INITIAL_PLAYER_POS};
use bevy::prelude::*;

pub const INITIAL_CAMERA_POS: Vec3 = Vec3::new(-5.0, 8.0, 5.0);

#[derive(Debug, Resource)]
pub struct CameraMoveState {
    step: Vec3,
    player_pos: Vec3,
}

impl Default for CameraMoveState {
    fn default() -> Self {
        Self {
            step: Vec3::ZERO,
            player_pos: INITIAL_PLAYER_POS,
        }
    }
}

pub fn setup_camera(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: 15000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(2.0, 10.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(INITIAL_CAMERA_POS).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

pub fn setup_ground(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(
            meshes.add(
                Plane3d::new(Vec3::Y, Vec2::new(1000000.0, 1000000.0))
                    .mesh()
                    .size(1000000.0, 1000000.0),
            ),
        ),
        MeshMaterial3d(materials.add(Color::srgb(0.95, 0.87, 0.88))),
    ));
}

pub fn move_camera(
    q_player: Query<&Transform, With<Player>>,
    mut q_camera: Query<&mut Transform, (With<Camera>, Without<Player>)>,
    mut camera_move_state: ResMut<CameraMoveState>,
    jump_state: Res<JumpState>,
    fall_state: Res<FallState>,
) {
    if jump_state.completed && fall_state.completed {
        let player = q_player.single().unwrap();
        let mut camera = q_camera.single_mut().unwrap();
        let camera_destination = INITIAL_CAMERA_POS + player.translation;

        if camera_move_state.player_pos.distance(player.translation) > 0.1 {
            let delta = camera_destination - camera.translation;
            camera_move_state.step = 0.05 * delta;
            camera_move_state.player_pos = player.translation;
        }

        if camera.translation.distance(camera_destination)
            > Vec3::ZERO.distance(camera_move_state.step)
        {
            camera.translation = camera.translation + camera_move_state.step;
        }
    }
}
```

- [ ] **Step 2: 创建 `src/platform.rs`**

```rust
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
```

- [ ] **Step 3: 更新 `src/main.rs` 添加 camera 和 platform 模块声明**

将 main.rs 内容替换为：
```rust
mod camera;
mod platform;
mod ui;

fn main() {
    println!("Hello, world!");
}
```

- [ ] **Step 4: 验证编译**

```bash
cargo check
```

Expected: 编译通过。

---

### Task 4: 实现 Player 模块

**Files:**
- Create: `src/player.rs`
- Modify: `src/main.rs` (更新为完整入口)

- [ ] **Step 1: 创建 `src/player.rs`**

```rust
use bevy::audio::AudioSink;
use bevy::color::palettes;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy_hanabi::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::platform::PlatformShape;
use crate::ui::{GameSounds, GameState, ScoreUpEvent, ScoreUpQueue};
use crate::{
    platform::{CurrentPlatform, NextPlatform},
    ui::Score,
};

pub const INITIAL_PLAYER_POS: Vec3 = Vec3::new(0.0, 1.5, 0.0);

#[derive(Debug, Resource)]
pub struct Accumulator(pub Option<Instant>);

#[derive(Debug, Component)]
pub struct AccumulationSound;

#[derive(Debug, Resource)]
pub struct PrepareJumpTimer(pub Timer);

#[derive(Debug, Resource)]
pub struct JumpState {
    pub start_pos: Vec3,
    pub end_pos: Vec3,
    pub animation_duration: f32,
    pub falled: bool,
    pub completed: bool,
}
impl Default for JumpState {
    fn default() -> Self {
        Self {
            start_pos: Vec3::ZERO,
            end_pos: Vec3::ZERO,
            animation_duration: 0.0,
            falled: false,
            completed: true,
        }
    }
}
impl JumpState {
    pub fn animate_jump(&mut self, start_pos: Vec3, end_pos: Vec3, animation_duration: f32) {
        info!("Start jump!");
        self.start_pos = start_pos;
        self.end_pos = end_pos;
        self.animation_duration = animation_duration;
        self.completed = false;
    }
}

#[derive(Debug, Resource)]
pub struct FallState {
    pub pos: Vec3,
    pub fall_type: FallType,
    pub tilt_completed: bool,
    pub completed: bool,
    pub played_sound: bool,
}
#[derive(Debug)]
pub enum FallType {
    Straight,
    Tilt(Vec3),
}
impl Default for FallState {
    fn default() -> Self {
        Self {
            pos: Vec3::ZERO,
            fall_type: FallType::Straight,
            tilt_completed: true,
            completed: true,
            played_sound: true,
        }
    }
}
impl FallState {
    pub fn animate_straight_fall(&mut self, pos: Vec3) {
        info!("Start straight fall!");
        self.pos = pos;
        self.fall_type = FallType::Straight;
        self.completed = false;
        self.played_sound = false;
    }
    pub fn animate_tilt_fall(&mut self, pos: Vec3, direction: Vec3) {
        info!("Start tilt fall!");
        self.pos = pos;
        self.fall_type = FallType::Tilt(direction);
        self.tilt_completed = false;
        self.completed = false;
        self.played_sound = false;
    }
}

#[derive(Debug, Component)]
pub struct Player;

#[derive(Debug, Resource)]
pub struct GenerateAccumulationParticleEffectTimer(pub Timer);

pub fn setup_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    game_sounds: Res<GameSounds>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Capsule3d::new(0.2, 0.5).mesh())),
        MeshMaterial3d(materials.add(Color::Srgba(palettes::css::PINK))),
        Transform::from_translation(INITIAL_PLAYER_POS),
        Player,
    ));
    commands.spawn((
        AudioPlayer(game_sounds.start.clone()),
        PlaybackSettings::DESPAWN,
    ));
}

pub fn player_jump(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    mut score: ResMut<Score>,
    mut accumulator: ResMut<Accumulator>,
    mut jump_state: ResMut<JumpState>,
    mut fall_state: ResMut<FallState>,
    mut score_up_queue: ResMut<ScoreUpQueue>,
    prepare_jump_timer: Res<PrepareJumpTimer>,
    time: Res<Time<Real>>,
    game_sounds: Res<GameSounds>,
    q_accumulation_sound: Query<&AudioSink, With<AccumulationSound>>,
    q_player: Query<&Transform, With<Player>>,
    q_current_platform: Query<(Entity, &Transform, &PlatformShape), With<CurrentPlatform>>,
    q_next_platform: Query<(Entity, &Transform, &PlatformShape), With<NextPlatform>>,
) {
    let timer_ready = prepare_jump_timer.0.elapsed() >= prepare_jump_timer.0.duration();

    if !timer_ready {
        return;
    }
    if buttons.just_pressed(MouseButton::Left) && jump_state.completed && fall_state.completed {
        accumulator.0 = time.last_update();
        commands.spawn((
            AccumulationSound,
            AudioPlayer(game_sounds.accumulation.clone()),
            PlaybackSettings::LOOP,
        ));
    }
    if buttons.just_released(MouseButton::Left)
        && jump_state.completed
        && fall_state.completed
        && accumulator.0.is_some()
    {
        if q_next_platform.is_empty() {
            warn!("There is no next platform");
            return;
        }
        let (current_platform_entity, current_platform_transform, current_platform_shape) =
            q_current_platform.single().unwrap();
        let (next_platform_entity, next_platform_transform, next_platform_shape) =
            q_next_platform.single().unwrap();
        let player = q_player.single().unwrap();

        let landing_pos = if (next_platform_transform.translation.x
            - current_platform_transform.translation.x)
            < 0.1
        {
            Vec3::new(
                player.translation.x,
                INITIAL_PLAYER_POS.y,
                player.translation.z
                    - 3.0 * accumulator.0.as_ref().unwrap().elapsed().as_secs_f32(),
            )
        } else {
            Vec3::new(
                player.translation.x
                    + 3.0 * accumulator.0.as_ref().unwrap().elapsed().as_secs_f32(),
                INITIAL_PLAYER_POS.y,
                player.translation.z,
            )
        };

        jump_state.animate_jump(
            player.translation,
            landing_pos,
            (accumulator.0.as_ref().unwrap().elapsed().as_secs_f32() / 2.0).max(0.5),
        );

        if current_platform_shape
            .is_landed_on_platform(current_platform_transform.translation, landing_pos)
            || next_platform_shape
                .is_landed_on_platform(next_platform_transform.translation, landing_pos)
        {
            jump_state.falled = false;
            if next_platform_shape
                .is_landed_on_platform(next_platform_transform.translation, landing_pos)
            {
                score.0 += 1;
                score_up_queue.0.push(ScoreUpEvent {
                    landing_pos: Vec3::new(landing_pos.x, landing_pos.y + 0.5, landing_pos.z),
                });

                commands
                    .entity(next_platform_entity)
                    .remove::<NextPlatform>();
                commands
                    .entity(next_platform_entity)
                    .insert(CurrentPlatform);
                commands
                    .entity(current_platform_entity)
                    .remove::<CurrentPlatform>();
            }
        } else {
            jump_state.falled = true;
            if current_platform_shape.is_touched_player(
                current_platform_transform.translation,
                landing_pos,
                0.2,
            ) {
                info!("Player touched current platform");
                let fall_direction = if landing_pos.x == player.translation.x {
                    Vec3::NEG_X
                } else {
                    Vec3::NEG_Z
                };
                fall_state.animate_tilt_fall(landing_pos, fall_direction);
            } else if next_platform_shape.is_touched_player(
                next_platform_transform.translation,
                landing_pos,
                0.2,
            ) {
                info!("Player touched next platform");
                let fall_direction = if landing_pos.x == player.translation.x {
                    if landing_pos.z < next_platform_transform.translation.z {
                        Vec3::NEG_X
                    } else {
                        Vec3::X
                    }
                } else {
                    if landing_pos.x < next_platform_transform.translation.x {
                        Vec3::Z
                    } else {
                        Vec3::NEG_Z
                    }
                };
                fall_state.animate_tilt_fall(landing_pos, fall_direction);
            } else {
                fall_state.animate_straight_fall(landing_pos);
            }
        }

        accumulator.0 = None;
        for sink in q_accumulation_sound.iter() {
            sink.pause();
        }
    }
}

pub fn animate_jump(
    mut commands: Commands,
    mut jump_state: ResMut<JumpState>,
    time: Res<Time>,
    mut q_player: Query<&mut Transform, With<Player>>,
    game_sounds: Res<GameSounds>,
) {
    if !jump_state.completed {
        let mut player = q_player.single_mut().unwrap();

        let current_pos = player.translation;
        let around_point = Vec3::new(
            (jump_state.start_pos.x + jump_state.end_pos.x) / 2.0,
            (jump_state.start_pos.y + jump_state.end_pos.y) / 2.0,
            (jump_state.start_pos.z + jump_state.end_pos.z) / 2.0,
        );

        let rotate_axis = if (jump_state.end_pos.x - jump_state.start_pos.x) < 0.1 {
            Vec3::X
        } else {
            Vec3::Z
        };
        let quat = Quat::from_axis_angle(
            rotate_axis,
            -(1.0 / jump_state.animation_duration) * PI * time.delta_secs(),
        );

        let offset = current_pos - around_point;
        let rotated_offset = quat * offset;
        let new_pos = around_point + rotated_offset;

        if new_pos.y < INITIAL_PLAYER_POS.y {
            player.translation = jump_state.end_pos;
            player.rotation = Quat::IDENTITY;

            jump_state.completed = true;
            if !jump_state.falled {
                commands.spawn((
                    AudioPlayer(game_sounds.success.clone()),
                    PlaybackSettings::DESPAWN,
                ));
            }
        } else {
            let offset = player.translation - around_point;
            let rotated_offset = quat * offset;
            player.translation = around_point + rotated_offset;

            player.rotate_local_axis(
                Dir3::new_unchecked(rotate_axis),
                -(1.0 / jump_state.animation_duration) * TAU * time.delta_secs(),
            );
        }
    }
}

pub fn animate_player_accumulation(
    accumulator: Res<Accumulator>,
    mut q_player: Query<&mut Transform, With<Player>>,
    q_current_platform: Query<&Transform, (With<CurrentPlatform>, Without<Player>)>,
    time: Res<Time>,
) {
    let mut player = q_player.single_mut().unwrap();
    match accumulator.0 {
        Some(_) => {
            let prev_scale_y = player.scale.y;
            player.scale.x = (player.scale.x + 0.12 * time.delta_secs()).min(1.3);
            player.scale.y = (player.scale.y - 0.15 * time.delta_secs()).max(0.6);
            player.scale.z = (player.scale.z + 0.12 * time.delta_secs()).min(1.3);
            // 修复：蓄力时保持角色底部与平台表面接触
            let current_platform = q_current_platform.single().unwrap();
            let scale_delta = player.scale.y - prev_scale_y;
            player.translation.y += scale_delta * 0.25;
        }
        None => {
            player.scale = Vec3::ONE;
        }
    }
}

pub fn animate_fall(
    mut commands: Commands,
    mut fall_state: ResMut<FallState>,
    jump_state: Res<JumpState>,
    time: Res<Time>,
    mut next_game_state: ResMut<NextState<GameState>>,
    mut q_player: Query<&mut Transform, With<Player>>,
    game_sounds: Res<GameSounds>,
) {
    if !fall_state.completed && jump_state.completed {
        if !fall_state.played_sound {
            commands.spawn((
                AudioPlayer(game_sounds.fall.clone()),
                PlaybackSettings::DESPAWN,
            ));
            fall_state.played_sound = true;
        }
        let mut player = q_player.single_mut().unwrap();
        match fall_state.fall_type {
            FallType::Straight => {
                if player.translation.y < 0.5 {
                    fall_state.completed = true;
                    info!("Game over!");
                    next_game_state.set(GameState::GameOver);
                } else {
                    player.translation.y -= 0.7 * time.delta_secs();
                }
            }
            FallType::Tilt(direction) => {
                if !fall_state.tilt_completed {
                    let around_point = Vec3::new(
                        fall_state.pos.x,
                        INITIAL_PLAYER_POS.y - 0.5,
                        fall_state.pos.z,
                    );
                    if player.translation.y < around_point.y {
                        fall_state.tilt_completed = true;
                    } else {
                        let quat =
                            Quat::from_axis_angle(direction, 1.0 * FRAC_PI_2 * time.delta_secs());
                        player.rotate_around(around_point, quat);
                    }
                } else {
                    if player.translation.y < 0.2 {
                        fall_state.completed = true;
                        info!("Game over!");
                        next_game_state.set(GameState::GameOver);
                    } else {
                        player.translation.y -= 0.7 * time.delta_secs();
                    }
                }
            }
        }
    }
}

pub fn animate_accumulation_particle_effect(
    mut commands: Commands,
    mut effects: ResMut<Assets<EffectAsset>>,
    accumulator: Res<Accumulator>,
    mut effect_timer: ResMut<GenerateAccumulationParticleEffectTimer>,
    time: Res<Time>,
    mut q_effect: Query<(Entity, &mut ParticleEffect, &mut Transform)>,
    q_player: Query<&Transform, (With<Player>, Without<ParticleEffect>)>,
) {
    if accumulator.0.is_some() {
        effect_timer.0.tick(time.delta());
        if effect_timer.0.just_finished() {
            let player = q_player.single().unwrap();
            let mut color_gradient = bevy_hanabi::prelude::Gradient::<Vec4>::new();
            color_gradient.add_key(0.0, Vec4::new(4.0, 4.0, 4.0, 1.0));
            color_gradient.add_key(0.1, Vec4::new(4.0, 4.0, 0.0, 1.0));
            color_gradient.add_key(0.9, Vec4::new(4.0, 0.0, 0.0, 1.0));
            color_gradient.add_key(1.0, Vec4::new(4.0, 0.0, 0.0, 0.0));

            let mut size_gradient = bevy_hanabi::prelude::Gradient::<Vec3>::new();
            size_gradient.add_key(0.0, Vec3::splat(0.05));
            size_gradient.add_key(0.3, Vec3::splat(0.05));
            size_gradient.add_key(1.0, Vec3::splat(0.0));

            let name = format!("accumulation{}", time.elapsed_secs() as u32);
            let mut module = Module::default();

            let init_pos = SetPositionSphereModifier {
                center: module.lit(player.translation),
                radius: module.lit(1.0),
                dimension: ShapeDimension::Volume,
            };

            let lifetime = module.lit(2.);
            let init_lifetime = SetAttributeModifier::new(Attribute::LIFETIME, lifetime);

            let update_linear_drag = LinearDragModifier::constant(&mut module, 8.0);

            let effect = effects.add(
                EffectAsset::new(3, SpawnerSettings::once(3.0.into()), module)
                    .init(init_pos)
                    .init(init_lifetime)
                    .update(update_linear_drag)
                    .render(ColorOverLifetimeModifier::new(color_gradient.clone()))
                    .render(SizeOverLifetimeModifier {
                        gradient: size_gradient.clone(),
                        screen_space_size: false,
                    }),
            );
            commands.spawn((
                Name::new(name),
                ParticleEffect::new(effect),
                Transform::IDENTITY,
            ));

            effect_timer.0.reset();
        }
    } else {
        for (entity, _, _) in &mut q_effect {
            commands.entity(entity).despawn();
        }
    }
}

pub fn clear_player(mut commands: Commands, q_player: Query<Entity, With<Player>>) {
    for player in &q_player {
        commands.entity(player).despawn();
    }
}

pub fn prepare_jump(time: Res<Time>, mut prepare_timer: ResMut<PrepareJumpTimer>) {
    prepare_timer.0.tick(time.delta());
}

pub fn reset_prepare_jump_timer(mut prepare_timer: ResMut<PrepareJumpTimer>) {
    prepare_timer.0.reset();
    prepare_timer.0.unpause();
}
```

- [ ] **Step 2: 更新 `src/main.rs` 为完整入口**

```rust
use std::time::Duration;

use crate::camera::*;
use crate::platform::*;
use crate::player::*;
use crate::ui::*;
use bevy::prelude::*;
use bevy_hanabi::prelude::*;

mod camera;
mod platform;
mod player;
mod ui;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    app.add_plugins(HanabiPlugin);

    app.init_state::<GameState>()
        .insert_resource(CameraMoveState::default())
        .insert_resource(Score(0))
        .insert_resource(Accumulator(None))
        .insert_resource(JumpState::default())
        .insert_resource(FallState::default())
        .insert_resource(GenerateAccumulationParticleEffectTimer(Timer::new(
            Duration::from_millis(200),
            TimerMode::Once,
        )))
        .insert_resource(PrepareJumpTimer(Timer::new(
            Duration::from_millis(200),
            TimerMode::Once,
        )))
        .insert_resource(ScoreUpQueue(Vec::new()))
        .add_systems(Startup, (setup_camera, setup_ground, setup_game_sounds))
        // Main Menu
        .add_systems(
            OnEnter(GameState::MainMenu),
            (
                setup_main_menu,
                clear_player,
                clear_platforms,
                despawn_scoreboard,
            ),
        )
        .add_systems(
            Update,
            (click_button,).run_if(in_state(GameState::MainMenu)),
        )
        .add_systems(
            OnExit(GameState::MainMenu),
            (despawn_screen::<OnMainMenuScreen>,),
        )
        // Playing
        .add_systems(
            OnEnter(GameState::Playing),
            (
                clear_player,
                clear_platforms,
                despawn_scoreboard,
                setup_first_platform.after(clear_platforms),
                setup_player.after(clear_player),
                setup_scoreboard.after(despawn_scoreboard),
                reset_score,
                reset_prepare_jump_timer,
            ),
        )
        .add_systems(
            Update,
            (
                prepare_jump,
                generate_next_platform,
                move_camera,
                player_jump,
                update_scoreboard,
                animate_jump,
                animate_fall,
                animate_player_accumulation,
                animate_platform_accumulation.after(player_jump),
                spawn_score_up_effect,
                sync_score_up_effect,
                shift_score_up_effect,
            )
                .run_if(in_state(GameState::Playing)),
        )
        // GameOver
        .add_systems(OnEnter(GameState::GameOver), (setup_game_over_menu,))
        .add_systems(
            Update,
            (click_button,).run_if(in_state(GameState::GameOver)),
        )
        .add_systems(
            OnExit(GameState::GameOver),
            (despawn_screen::<OnGameOverMenuScreen>,),
        );

    app.add_systems(Update, animate_accumulation_particle_effect);

    app.run();
}
```

- [ ] **Step 3: 编译并运行验证**

```bash
cargo build
```

Expected: 编译成功，无错误。

- [ ] **Step 4: 运行游戏测试**

```bash
cargo run
```

Expected: 游戏窗口打开，显示主菜单，可点击开始游戏，蓄力跳跃核心循环正常。

- [ ] **Step 5: Commit**

```bash
git add src/
git commit -m "feat: implement complete jump-jump game with all modules"
```

---

### 与源项目的差异汇总

1. **无 WASM 支持**: 去掉 `getrandom` 依赖和所有 `#[cfg(not(target_arch = "wasm32"))]` 条件编译，Hanabi 粒子特效始终启用。

2. **平台回弹效果** (`platform.rs`): `animate_platform_accumulation` 中 `None` 分支从 `current_platform.scale = Vec3::ONE` 改为 `current_platform.scale = current_platform.scale.lerp(Vec3::ONE, 5.0 * time.delta_secs())` — 平滑回弹。

3. **蓄力时角色与平台接触** (`player.rs`): `animate_player_accumulation` 中增加了 `q_current_platform` 查询，根据 scale 变化量同步调整 Y 位置，使角色底部保持贴合平台。

4. **阴影**: 无需代码变更，Bevy 0.18 默认支持 `shadows_enabled: true`。

5. **资产**: 不拷贝 `assets/texture/background.jpg`。
