//! Day 6 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Stage {
    #[default]
    Title,
    Play,
}

/// 主畫面上的按鈕
#[derive(Component)]
struct Button(&'static str);

/// 遊戲裡的怪物
#[derive(Component)]
struct Mob;

/// 一開始在主畫面放兩個按鈕。DespawnOnExit(Stage::Title)：離開 Title 時 Bevy 會自己拿掉它
fn spawn_title(mut commands: Commands) {
    commands.spawn((Button("進入遊戲"), DespawnOnExit(Stage::Title)));
    commands.spawn((Button("離開"), DespawnOnExit(Stage::Title)));
}

/// 進遊戲時生三隻怪物
fn spawn_mobs(mut commands: Commands) {
    for _ in 0..3 {
        commands.spawn(Mob);
    }
}

fn press_enter(frames: Res<FrameCount>, mut next: ResMut<NextState<Stage>>) {
    if frames.0 == 1 {
        next.set(Stage::Play);
    }
}

/// 每一幀最後：印出現在在哪、有哪些按鈕、幾隻怪物。
/// FrameCount 也在 Last 加一，跟 report 誰先跑不一定，所以這裡自己用 Local 數第幾幀
fn report(
    mut n: Local<u32>,
    stage: Res<State<Stage>>,
    buttons: Query<&Button>,
    mobs: Query<(), With<Mob>>,
) {
    let names: Vec<&str> = buttons.iter().map(|b| b.0).collect();
    println!(
        "第 {} 幀 {:?}：按鈕 {names:?}，怪物 {} 隻",
        *n,
        stage.get(),
        mobs.iter().count()
    );
    *n += 1;
}

fn main() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .init_state::<Stage>()
        .add_systems(OnEnter(Stage::Title), spawn_title)
        .add_systems(OnEnter(Stage::Play), spawn_mobs)
        .add_systems(Update, press_enter.run_if(in_state(Stage::Title)))
        .add_systems(Last, report);

    for _ in 0..4 {
        app.update();
    }
}
