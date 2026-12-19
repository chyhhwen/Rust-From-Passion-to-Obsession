//! Day 6 題 2 參考解答
//!
//! 執行：cargo run --example q2

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

/// 用 Bevy 的 States 寫同一件事。States 要能比較、能雜湊、有預設值
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Stage {
    #[default]
    Title,
    Loading,
    Play,
}

#[derive(Resource, Default)]
struct Progress(f32);

fn title(frames: Res<FrameCount>, mut next: ResMut<NextState<Stage>>) {
    todo!("題 2：第 2 幀印「按下進入遊戲」並 next.set(Stage::Loading)，其他幀印「主畫面」")
}

fn loading(
    frames: Res<FrameCount>,
    mut progress: ResMut<Progress>,
    mut next: ResMut<NextState<Stage>>,
) {
    todo!("題 2：進度加 0.5、印出百分比，到 1 就 next.set(Stage::Play)")
}

/// 進到 Play 的那一刻跑一次
fn spawn_world(frames: Res<FrameCount>) {
    println!("第 {} 幀：進入 Play，生出世界", frames.0);
}

fn play(frames: Res<FrameCount>) {
    println!("第 {} 幀：在玩", frames.0);
}

fn main() {
    let mut app = App::new();
    // MinimalPlugins 沒有 StatesPlugin，要自己加；DefaultPlugins 已經有了
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .init_state::<Stage>()
        .init_resource::<Progress>()
        .add_systems(OnEnter(Stage::Play), spawn_world)
        .add_systems(
            Update,
            (
                title.run_if(in_state(Stage::Title)),
                loading.run_if(in_state(Stage::Loading)),
                play.run_if(in_state(Stage::Play)),
            ),
        );

    for _ in 0..8 {
        app.update();
    }
}
