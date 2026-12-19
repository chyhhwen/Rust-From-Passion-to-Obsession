//! Day 4 題 1 參考解答
//!
//! 執行：cargo run --example q1

use bevy::prelude::*;

/// 現在是第幾天、一天裡的哪個時候。tod 是 0..1：0 是半夜、0.5 是中午（跟 voxel-Bevy 一樣）
#[derive(Resource)]
struct Clock {
    day: u32,
    tod: f32,
}

impl Default for Clock {
    /// 第 1 天早上 6 點
    fn default() -> Self {
        Clock { day: 1, tod: 0.25 }
    }
}

/// 每一幀過 6 個小時（0.25 天）；過了半夜就是下一天
fn tick(mut clock: ResMut<Clock>) {
    clock.tod += 0.25;
    if clock.tod >= 1.0 {
        clock.tod -= 1.0;
        clock.day += 1;
    }
}

/// 每一幀最後：印出現在幾點
fn report(clock: Res<Clock>) {
    println!("第 {} 天 {:02}:00", clock.day, (clock.tod * 24.0) as u32);
}

/// 做出這一題的 App
fn build() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        // init_resource：用 Default 做一份放進去。要自己給值就用 insert_resource(Clock { ... })
        .init_resource::<Clock>()
        .add_systems(Update, tick)
        .add_systems(Last, report);
    app
}

fn main() {
    let mut app = build();
    for _ in 0..5 {
        app.update();
    }
}
