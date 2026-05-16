use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
};
use std::f32::consts::{PI, TAU};

const WINDOW_WIDTH: f32 = 1280.0;
const WINDOW_HEIGHT: f32 = 720.0;
const PANEL_POSITION: Vec3 = Vec3::new(40.0, -110.0, 2.0);
const SUN_ORBIT_CENTER: Vec2 = Vec2::new(20.0, -80.0);
const SUN_ORBIT_RADIUS: Vec2 = Vec2::new(470.0, 320.0);
const MAX_SYSTEM_KW: f32 = 2.8;
const PANEL_AREA_M2: f32 = 12.0;
const PANEL_EFFICIENCY: f32 = 0.23;
const LOAD_MIN_KW: f32 = 0.2;
const LOAD_MAX_KW: f32 = 4.0;
const TILT_MIN_DEG: f32 = -65.0;
const TILT_MAX_DEG: f32 = 65.0;
const LIGHT_RAY_COUNT: usize = 6;
const SCREENSHOT_DELAY_FRAMES: u32 = 20;

fn main() {
    let app_config = AppConfig::from_args();

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.53, 0.78, 0.96)))
        .insert_resource(app_config.simulation_state())
        .insert_resource(app_config)
        .insert_resource(ScreenshotState::default())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Solar Panel Simulator".into(),
                resolution: (WINDOW_WIDTH, WINDOW_HEIGHT).into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                handle_input,
                advance_time,
                update_simulation,
                update_sun_visuals,
                update_panel_visuals,
                update_light_rays,
                update_clouds,
                update_dashboard,
                update_meters,
                spawn_photons,
                animate_photons,
                capture_screenshot_mode,
            ),
        )
        .run();
}

#[derive(Resource, Clone)]
struct AppConfig {
    initial_state: SimulationState,
    screenshot: Option<ScreenshotConfig>,
}

#[derive(Clone)]
struct ScreenshotConfig {
    path: String,
}

#[derive(Resource, Default)]
struct ScreenshotState {
    frames_elapsed: u32,
    requested: bool,
}

impl AppConfig {
    fn from_args() -> Self {
        let mut args = std::env::args().skip(1);
        let mut screenshot_path = None;
        let mut preset = None;

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--screenshot" => screenshot_path = args.next(),
                "--preset" => preset = args.next(),
                _ => {}
            }
        }

        let screenshot = screenshot_path.map(|path| ScreenshotConfig { path });
        let preset = preset.unwrap_or_else(|| "default".to_string());
        let initial_state = SimulationState::for_preset(&preset);

        Self {
            initial_state,
            screenshot,
        }
    }

    fn simulation_state(&self) -> SimulationState {
        self.initial_state.clone()
    }
}

#[derive(Resource, Clone)]
struct SimulationState {
    time_of_day: f32,
    panel_tilt_deg: f32,
    cloud_cover: f32,
    load_kw: f32,
    auto_advance: bool,
    sun_visible: bool,
    sun_pos: Vec2,
    sun_strength: f32,
    incidence_efficiency: f32,
    irradiance_kw_m2: f32,
    output_kw: f32,
    net_kw: f32,
}

impl Default for SimulationState {
    fn default() -> Self {
        Self {
            time_of_day: 13.0,
            panel_tilt_deg: 18.0,
            cloud_cover: 0.2,
            load_kw: 1.4,
            auto_advance: true,
            sun_visible: true,
            sun_pos: Vec2::ZERO,
            sun_strength: 0.0,
            incidence_efficiency: 0.0,
            irradiance_kw_m2: 0.0,
            output_kw: 0.0,
            net_kw: 0.0,
        }
    }
}

impl SimulationState {
    fn for_preset(name: &str) -> Self {
        match name {
            "morning" => Self {
                time_of_day: 8.2,
                panel_tilt_deg: 34.0,
                cloud_cover: 0.12,
                load_kw: 0.9,
                ..Default::default()
            },
            "cloudy" => Self {
                time_of_day: 15.4,
                panel_tilt_deg: 12.0,
                cloud_cover: 0.72,
                load_kw: 1.8,
                ..Default::default()
            },
            "sunset" => Self {
                time_of_day: 17.4,
                panel_tilt_deg: 28.0,
                cloud_cover: 0.28,
                load_kw: 1.1,
                ..Default::default()
            },
            _ => Self::default(),
        }
    }
}

#[derive(Component)]
struct Sun;

#[derive(Component)]
struct SunGlow;

#[derive(Component)]
struct Panel;

#[derive(Component)]
struct PanelMeterFill;

#[derive(Component)]
struct LoadMeterFill;

#[derive(Component)]
struct NetMeterFill;

#[derive(Component)]
struct DashboardText;

#[derive(Component)]
struct Photon {
    velocity: Vec3,
    lifetime: Timer,
}

#[derive(Component)]
struct Cloud;

#[derive(Component)]
struct LightRay {
    index: usize,
}

#[derive(Component)]
struct SunFlare {
    index: usize,
}

#[derive(Component)]
struct CloudPuff {
    anchor: Vec2,
    local_offset: Vec2,
    bob_phase: f32,
    drift_speed: f32,
    scale: f32,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    commands.spawn((
        Sprite {
            color: Color::srgb(0.93, 0.97, 1.0),
            custom_size: Some(Vec2::new(WINDOW_WIDTH, WINDOW_HEIGHT * 0.45)),
            ..default()
        },
        Transform::from_xyz(0.0, 150.0, -20.0),
    ));

    commands.spawn((
        Sprite {
            color: Color::srgb(0.26, 0.57, 0.28),
            custom_size: Some(Vec2::new(WINDOW_WIDTH, 230.0)),
            ..default()
        },
        Transform::from_xyz(0.0, -290.0, -10.0),
    ));

    commands.spawn((
        Sprite {
            color: Color::srgb(0.73, 0.75, 0.78),
            custom_size: Some(Vec2::new(520.0, 18.0)),
            ..default()
        },
        Transform::from_xyz(PANEL_POSITION.x, PANEL_POSITION.y - 120.0, 1.0),
    ));

    commands.spawn((
        Mesh2d(meshes.add(Circle::new(88.0))),
        MeshMaterial2d(materials.add(Color::srgba(1.0, 0.82, 0.32, 0.18))),
        Transform::from_xyz(0.0, 0.0, 4.0),
        Visibility::Hidden,
        SunGlow,
    ));

    commands.spawn((
        Mesh2d(meshes.add(Circle::new(42.0))),
        MeshMaterial2d(materials.add(Color::srgb(1.0, 0.83, 0.22))),
        Transform::from_xyz(0.0, 0.0, 5.0),
        Sun,
    ));

    for index in 0..10 {
        commands.spawn((
            Sprite {
                color: Color::srgba(1.0, 0.88, 0.38, 0.0),
                custom_size: Some(Vec2::new(78.0, 12.0)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 4.5),
            Visibility::Hidden,
            SunFlare { index },
        ));
    }

    for index in 0..LIGHT_RAY_COUNT {
        commands.spawn((
            Sprite {
                color: Color::srgba(1.0, 0.96, 0.72, 0.0),
                custom_size: Some(Vec2::new(220.0, 8.0)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 3.0),
            Visibility::Hidden,
            LightRay { index },
        ));
    }

    commands.spawn((
        Sprite {
            color: Color::srgb(0.15, 0.19, 0.24),
            custom_size: Some(Vec2::new(270.0, 22.0)),
            ..default()
        },
        Transform::from_translation(PANEL_POSITION),
        Panel,
    ));

    commands.spawn((
        Sprite {
            color: Color::srgb(0.45, 0.47, 0.52),
            custom_size: Some(Vec2::new(18.0, 120.0)),
            ..default()
        },
        Transform::from_xyz(PANEL_POSITION.x, PANEL_POSITION.y - 58.0, 1.0),
    ));

    for (x, y, offset, speed, scale) in [
        (-420.0, 210.0, 0.0, 0.55, 1.0),
        (320.0, 180.0, 1.9, 0.42, 0.9),
        (-40.0, 260.0, 3.5, 0.63, 1.15),
    ] {
        for (puff_x, puff_y, puff_scale) in [
            (-58.0, -4.0, 0.95),
            (-18.0, 18.0, 1.18),
            (22.0, 12.0, 1.05),
            (58.0, -2.0, 0.9),
            (8.0, -12.0, 1.2),
        ] {
            commands.spawn((
                Mesh2d(meshes.add(Circle::new(34.0 * scale * puff_scale))),
                MeshMaterial2d(materials.add(Color::srgb(0.99, 0.995, 1.0))),
                Transform::from_xyz(x + puff_x * scale, y + puff_y * scale, 0.0),
                Cloud,
                CloudPuff {
                    anchor: Vec2::new(x, y),
                    local_offset: Vec2::new(puff_x * scale, puff_y * scale),
                    bob_phase: offset + puff_scale,
                    drift_speed: speed,
                    scale: scale * puff_scale,
                },
            ));
        }
    }

    spawn_meter(
        &mut commands,
        Vec2::new(-520.0, -235.0),
        330.0,
        Color::srgb(0.96, 0.76, 0.18),
        PanelMeterFill,
    );
    spawn_meter(
        &mut commands,
        Vec2::new(-520.0, -280.0),
        330.0,
        Color::srgb(0.91, 0.34, 0.29),
        LoadMeterFill,
    );
    spawn_meter(
        &mut commands,
        Vec2::new(-520.0, -325.0),
        330.0,
        Color::srgb(0.18, 0.77, 0.49),
        NetMeterFill,
    );

    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 26.0,
            ..default()
        },
        TextColor(Color::srgb(0.08, 0.12, 0.18)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(28.0),
            top: Val::Px(20.0),
            ..default()
        },
        DashboardText,
    ));
}

fn spawn_meter<T: Component>(
    commands: &mut Commands,
    origin: Vec2,
    width: f32,
    fill_color: Color,
    marker: T,
) {
    commands.spawn((
        Sprite {
            color: Color::srgba(0.07, 0.1, 0.14, 0.22),
            custom_size: Some(Vec2::new(width, 24.0)),
            ..default()
        },
        Transform::from_xyz(origin.x + width * 0.5, origin.y, 8.0),
    ));

    commands.spawn((
        Sprite {
            color: fill_color,
            custom_size: Some(Vec2::new(width, 16.0)),
            ..default()
        },
        Transform::from_xyz(origin.x + width * 0.5, origin.y, 9.0),
        marker,
    ));
}

fn handle_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut sim: ResMut<SimulationState>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();

    if keys.just_pressed(KeyCode::Space) {
        sim.auto_advance = !sim.auto_advance;
    }

    if keys.pressed(KeyCode::ArrowLeft) {
        sim.panel_tilt_deg -= 55.0 * delta;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        sim.panel_tilt_deg += 55.0 * delta;
    }
    if keys.pressed(KeyCode::ArrowUp) {
        sim.load_kw += 1.4 * delta;
    }
    if keys.pressed(KeyCode::ArrowDown) {
        sim.load_kw -= 1.4 * delta;
    }
    if keys.pressed(KeyCode::KeyC) {
        sim.cloud_cover += 0.45 * delta;
    }
    if keys.pressed(KeyCode::KeyV) {
        sim.cloud_cover -= 0.45 * delta;
    }
    if keys.pressed(KeyCode::KeyA) {
        sim.time_of_day -= 3.0 * delta;
        sim.auto_advance = false;
    }
    if keys.pressed(KeyCode::KeyD) {
        sim.time_of_day += 3.0 * delta;
        sim.auto_advance = false;
    }

    sim.panel_tilt_deg = sim.panel_tilt_deg.clamp(TILT_MIN_DEG, TILT_MAX_DEG);
    sim.load_kw = sim.load_kw.clamp(LOAD_MIN_KW, LOAD_MAX_KW);
    sim.cloud_cover = sim.cloud_cover.clamp(0.0, 1.0);
}

fn advance_time(time: Res<Time>, mut sim: ResMut<SimulationState>) {
    if sim.auto_advance {
        sim.time_of_day = (sim.time_of_day + time.delta_secs() * 0.45).rem_euclid(24.0);
    } else {
        sim.time_of_day = sim.time_of_day.rem_euclid(24.0);
    }
}

fn update_simulation(mut sim: ResMut<SimulationState>) {
    let daylight_progress = ((sim.time_of_day - 6.0) / 12.0).clamp(0.0, 1.0);
    let sky_angle = PI - daylight_progress * PI;
    let sun_x = SUN_ORBIT_CENTER.x + SUN_ORBIT_RADIUS.x * sky_angle.cos();
    let sun_y = SUN_ORBIT_CENTER.y + SUN_ORBIT_RADIUS.y * sky_angle.sin();
    sim.sun_pos = Vec2::new(sun_x, sun_y);
    sim.sun_visible = (6.0..=18.0).contains(&sim.time_of_day);

    let solar_height = if sim.sun_visible {
        (daylight_progress * PI).sin().max(0.0)
    } else {
        0.0
    };
    sim.sun_strength = solar_height.powf(1.15);

    let panel_normal = Vec2::from_angle((90.0 - sim.panel_tilt_deg).to_radians());
    let sun_direction = (sim.sun_pos - PANEL_POSITION.truncate()).normalize_or_zero();
    sim.incidence_efficiency = panel_normal.dot(sun_direction).max(0.0);

    let cloud_wave = (sim.time_of_day / 24.0 * TAU * 2.0).sin() * 0.08;
    let cloud_factor =
        (1.0 - (sim.cloud_cover + cloud_wave).clamp(0.0, 1.0) * 0.78).clamp(0.1, 1.0);
    sim.irradiance_kw_m2 = sim.sun_strength * cloud_factor;

    let raw_kw = PANEL_AREA_M2 * PANEL_EFFICIENCY * sim.irradiance_kw_m2 * sim.incidence_efficiency;
    sim.output_kw = raw_kw.min(MAX_SYSTEM_KW);
    sim.net_kw = sim.output_kw - sim.load_kw;
}

fn update_sun_visuals(
    sim: Res<SimulationState>,
    time: Res<Time>,
    mut sun_query: Query<&mut Transform, (With<Sun>, Without<SunGlow>, Without<SunFlare>)>,
    mut glow_query: Query<
        (&mut Transform, &mut Visibility),
        (With<SunGlow>, Without<Sun>, Without<SunFlare>),
    >,
    mut flare_query: Query<
        (&mut Transform, &mut Sprite, &mut Visibility, &SunFlare),
        (With<SunFlare>, Without<Sun>, Without<SunGlow>),
    >,
) {
    let time_phase = time.elapsed_secs();

    if let Ok(mut sun_transform) = sun_query.get_single_mut() {
        sun_transform.translation = sim.sun_pos.extend(5.0);
        sun_transform.scale = Vec3::splat(0.92 + sim.sun_strength * 0.18);
    }

    if let Ok((mut glow_transform, mut visibility)) = glow_query.get_single_mut() {
        glow_transform.translation = sim.sun_pos.extend(4.0);
        glow_transform.scale = Vec3::splat(0.85 + sim.sun_strength * 0.95);
        *visibility = if sim.sun_visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    for (mut transform, mut sprite, mut visibility, flare) in &mut flare_query {
        let angle = flare.index as f32 / 10.0 * TAU + time_phase * 0.08;
        let orbit = Vec2::from_angle(angle) * (58.0 + sim.sun_strength * 10.0);
        transform.translation = (sim.sun_pos + orbit).extend(4.5);
        transform.rotation = Quat::from_rotation_z(angle);
        transform.scale = Vec3::new(0.9 + sim.sun_strength * 0.45, 0.7, 1.0);
        sprite.color = Color::srgba(1.0, 0.9, 0.42, 0.10 + sim.sun_strength * 0.16);
        *visibility = if sim.sun_visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

fn update_panel_visuals(
    sim: Res<SimulationState>,
    mut panel_query: Query<&mut Transform, With<Panel>>,
) {
    if let Ok(mut panel_transform) = panel_query.get_single_mut() {
        panel_transform.translation = PANEL_POSITION;
        panel_transform.rotation = Quat::from_rotation_z((-sim.panel_tilt_deg).to_radians());
    }
}

fn update_light_rays(
    sim: Res<SimulationState>,
    time: Res<Time>,
    mut ray_query: Query<(&mut Transform, &mut Sprite, &mut Visibility, &LightRay)>,
) {
    let time_phase = time.elapsed_secs();
    let ray_strength = (sim.output_kw / MAX_SYSTEM_KW).clamp(0.0, 1.0);
    for (mut transform, mut sprite, mut visibility, ray) in &mut ray_query {
        let spread = ray.index as f32 - (LIGHT_RAY_COUNT.saturating_sub(1) as f32 * 0.5);
        let animated_wobble = (time_phase * 1.7 + ray.index as f32 * 0.9).sin() * 8.0;
        let start = sim.sun_pos + Vec2::new(spread * 15.0, spread * 28.0 + animated_wobble);
        let end = PANEL_POSITION.truncate() + Vec2::new(spread * 13.0, spread * 4.0);
        let ray_vector = end - start;
        let ray_length = ray_vector.length();
        let ray_midpoint = start + ray_vector * 0.5;
        let ray_angle = ray_vector.y.atan2(ray_vector.x);

        transform.translation = ray_midpoint.extend(3.0);
        transform.rotation = Quat::from_rotation_z(ray_angle);
        sprite.custom_size = Some(Vec2::new(ray_length, 5.0 + ray_strength * 6.0));
        sprite.color = Color::srgba(
            1.0,
            0.97,
            0.76,
            (0.10 + ray_strength * 0.35) * (1.0 - sim.cloud_cover * 0.55),
        );
        *visibility = if sim.sun_visible && ray_strength > 0.02 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

fn update_clouds(
    sim: Res<SimulationState>,
    time: Res<Time>,
    mut cloud_query: Query<(&mut Transform, &CloudPuff), With<Cloud>>,
) {
    let time_phase = time.elapsed_secs();

    for (mut transform, puff) in &mut cloud_query {
        let drift = ((time_phase * puff.drift_speed) + puff.bob_phase).sin() * 55.0;
        let bob = ((time_phase * 0.9) + puff.bob_phase * 1.4).cos() * 6.0;
        let scale_boost = 0.96 + sim.cloud_cover * 0.22;

        let mut x = puff.anchor.x + puff.local_offset.x + drift;
        if x > 700.0 {
            x -= 1400.0;
        }
        if x < -700.0 {
            x += 1400.0;
        }

        transform.translation = Vec3::new(x, puff.anchor.y + puff.local_offset.y + bob, 0.0);
        transform.scale = Vec3::splat(scale_boost * puff.scale);
    }
}

fn update_dashboard(
    sim: Res<SimulationState>,
    mut text_query: Query<&mut Text, With<DashboardText>>,
) {
    if let Ok(mut text) = text_query.get_single_mut() {
        let state_label = if sim.auto_advance { "auto" } else { "manual" };
        let flow_label = if sim.net_kw >= 0.0 {
            "Surplus power to battery/grid"
        } else {
            "Home is drawing from battery/grid"
        };
        text.0 = format!(
            "SOLAR PANEL SIMULATOR\n\nTime: {:02}:{:02} ({state_label})\nPanel tilt: {:+.0} deg\nCloud cover: {:>3.0}%\nHome load: {:.1} kW\n\nSunlight intensity: {:>3.0}%\nAngle efficiency: {:>3.0}%\nIrradiance: {:.2} kW/m^2\nPanel output: {:.2} kW\nNet power: {:+.2} kW\n\nHow it works:\nPower rises when sunlight is stronger, clouds are thinner,\nand the panel faces the sun more directly.\n\nControls:\nA / D adjust time\nLeft / Right tilt panel\nUp / Down change house load\nC / V add or remove clouds\nSpace toggles auto time\n\n{}",
            sim.time_of_day.floor() as i32,
            ((sim.time_of_day.fract() * 60.0).round() as i32).rem_euclid(60),
            sim.panel_tilt_deg,
            sim.cloud_cover * 100.0,
            sim.load_kw,
            sim.sun_strength * 100.0,
            sim.incidence_efficiency * 100.0,
            sim.irradiance_kw_m2,
            sim.output_kw,
            sim.net_kw,
            flow_label,
        );
    }
}

fn update_meters(
    sim: Res<SimulationState>,
    mut meter_queries: ParamSet<(
        Query<(&mut Transform, &mut Sprite), With<PanelMeterFill>>,
        Query<(&mut Transform, &mut Sprite), With<LoadMeterFill>>,
        Query<(&mut Transform, &mut Sprite), With<NetMeterFill>>,
    )>,
) {
    if let Ok((mut transform, mut sprite)) = meter_queries.p0().get_single_mut() {
        set_meter_fill(
            &mut transform,
            &mut sprite,
            (sim.output_kw / MAX_SYSTEM_KW).clamp(0.0, 1.0),
            -520.0,
            330.0,
        );
    }
    if let Ok((mut transform, mut sprite)) = meter_queries.p1().get_single_mut() {
        set_meter_fill(
            &mut transform,
            &mut sprite,
            (sim.load_kw / LOAD_MAX_KW).clamp(0.0, 1.0),
            -520.0,
            330.0,
        );
    }
    if let Ok((mut transform, mut sprite)) = meter_queries.p2().get_single_mut() {
        set_meter_fill(
            &mut transform,
            &mut sprite,
            (sim.net_kw.abs() / LOAD_MAX_KW).clamp(0.0, 1.0),
            -520.0,
            330.0,
        );
    }
}

fn set_meter_fill(
    transform: &mut Transform,
    sprite: &mut Sprite,
    fill: f32,
    left_edge: f32,
    width: f32,
) {
    let filled_width = width * fill.max(0.02);
    sprite.custom_size = Some(Vec2::new(filled_width, 16.0));
    transform.translation.x = left_edge + filled_width * 0.5;
}

fn spawn_photons(
    mut commands: Commands,
    time: Res<Time>,
    sim: Res<SimulationState>,
    mut accumulator: Local<f32>,
) {
    if !sim.sun_visible || sim.output_kw <= 0.02 {
        return;
    }

    *accumulator += time.delta_secs() * (10.0 + sim.output_kw * 18.0);

    while *accumulator >= 1.0 {
        *accumulator -= 1.0;

        let phase = time.elapsed_secs() * 1.7 + *accumulator * 0.31;
        let ray_offset = Vec2::new(phase.sin() * 38.0, phase.cos() * 26.0);
        let start = sim.sun_pos + ray_offset;
        let to_panel = (PANEL_POSITION.truncate() - start).normalize_or_zero();
        let velocity = to_panel.extend(0.0) * (420.0 + sim.output_kw * 55.0);

        commands.spawn((
            Sprite {
                color: Color::srgba(1.0, 0.96, 0.7, 0.8),
                custom_size: Some(Vec2::new(14.0, 4.0)),
                ..default()
            },
            Transform {
                translation: start.extend(3.0),
                rotation: Quat::from_rotation_z(to_panel.y.atan2(to_panel.x)),
                ..default()
            },
            Photon {
                velocity,
                lifetime: Timer::from_seconds(1.35, TimerMode::Once),
            },
        ));
    }
}

fn animate_photons(
    mut commands: Commands,
    time: Res<Time>,
    mut photons: Query<(Entity, &mut Transform, &mut Sprite, &mut Photon)>,
) {
    for (entity, mut transform, mut sprite, mut photon) in &mut photons {
        photon.lifetime.tick(time.delta());
        transform.translation += photon.velocity * time.delta_secs();

        let remaining = 1.0 - photon.lifetime.fraction();
        sprite.color = Color::srgba(1.0, 0.96, 0.7, remaining * 0.8);

        if photon.lifetime.finished() {
            commands.entity(entity).despawn();
        }
    }
}

fn capture_screenshot_mode(
    mut commands: Commands,
    app_config: Res<AppConfig>,
    mut screenshot_state: ResMut<ScreenshotState>,
) {
    let Some(config) = &app_config.screenshot else {
        return;
    };

    if screenshot_state.requested {
        return;
    }

    screenshot_state.frames_elapsed += 1;
    if screenshot_state.frames_elapsed < SCREENSHOT_DELAY_FRAMES {
        return;
    }

    screenshot_state.requested = true;
    let output_path = config.path.clone();
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(output_path))
        .observe(
            |_: Trigger<ScreenshotCaptured>, mut app_exit_events: EventWriter<AppExit>| {
                app_exit_events.send(AppExit::Success);
            },
        );
}
