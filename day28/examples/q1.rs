//! Day 28 題 1 參考解答
//!
//! 執行：MINI_SHOT=shot.png cargo run --example q1
//!
//! 方塊世界讀好、畫好之後，分三段、每段 30 幀：不碰材質、`get_mut` 只拿來看、`get_mut` 寫一樣的值。
//! 每一幀數一數 Bevy 記下「要重新準備」的區塊實體有幾個（`EntitiesNeedingSpecialization`）。
//! 沒設 MINI_SHOT 也會照樣量、照樣印，印完不截圖、不結束。

use bevy::pbr::EntitiesNeedingSpecialization;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use day28::stream::{Chunks, StreamPlugin};
use day28::tex::LitMaterial;

/// 讀好之後的第幾幀，和每一段加起來的數
#[derive(Resource, Default)]
struct Test {
    calm: u32,
    last: usize,
    frame: u32,
    sum: [usize; 3],
}

/// 三段：0 不碰、1 只拿來看、2 寫一樣的值
fn poke(test: Res<Test>, ch: Res<Chunks>, mut materials: ResMut<Assets<LitMaterial>>) {
    if test.calm < 10 {
        return;
    }
    match test.frame / 30 {
        1 => {
            // 拿到 AssetMut，只讀：沒有用到 DerefMut，不算改過
            if let Some(m) = materials.get_mut(&ch.mat) {
                let _ = m.tex.id();
            }
        }
        2 => {
            // 寫一樣的值：一寫就算改過，不管值有沒有變
            if let Some(mut m) = materials.get_mut(&ch.mat) {
                m.tex = m.tex.clone();
            }
        }
        _ => {}
    }
}

/// 在 Last（PostUpdate 之後）數這一幀要重新準備的實體
fn count(
    mut commands: Commands,
    mut test: ResMut<Test>,
    ch: Res<Chunks>,
    need: Res<EntitiesNeedingSpecialization<LitMaterial>>,
    mut exit: MessageWriter<AppExit>,
) {
    // 等世界讀好、畫好：背景沒有工作，區塊數連續 10 幀都沒變
    if test.calm < 10 {
        let n = ch.entities.len();
        let busy = !(ch.loads.is_empty() && ch.tasks.is_empty()) || n == 0 || n != test.last;
        test.last = n;
        test.calm = if busy { 0 } else { test.calm + 1 };
        if test.calm == 10 {
            println!("世界畫好了：畫面上有 {} 塊區塊", ch.entities.len());
        }
        return;
    }
    let phase = (test.frame / 30) as usize;
    if phase < 3 {
        test.sum[phase] += need.changed.len();
    }
    test.frame += 1;
    if test.frame == 90 {
        for (name, s) in ["不碰材質", "get_mut 只拿來看", "get_mut 寫一樣的值"]
            .iter()
            .zip(test.sum)
        {
            println!(
                "{name}：30 幀一共 {s} 個實體要重新準備（每幀 {:.0} 個）",
                s as f32 / 30.0
            );
        }
    }
    let Ok(path) = std::env::var("MINI_SHOT") else {
        return;
    };
    if test.frame == 92 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
    if test.frame == 120 {
        exit.write(AppExit::Success);
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "迷你方塊世界".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(StreamPlugin)
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        .init_resource::<Test>()
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn((
                Camera3d::default(),
                Transform::from_xyz(8.0, 60.0, 8.0)
                    .looking_at(Vec3::new(30.0, 20.0, 30.0), Vec3::Y),
            ));
        })
        .add_systems(Update, poke)
        .add_systems(Last, count)
        .run();
}
