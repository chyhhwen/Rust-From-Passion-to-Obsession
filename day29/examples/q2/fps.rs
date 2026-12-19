//! 量幀數（第 27 天）：設了 MINI_FPS 就每秒印一行。

use bevy::prelude::*;

fn fps_log(time: Res<Time<Real>>, mut acc: Local<(u32, f32, f32, u32, f32)>) {
    let ms = time.delta_secs() * 1000.0;
    let (n, sum, worst, slow, t) = &mut *acc;
    *n += 1;
    *sum += ms;
    *worst = worst.max(ms);
    *slow += (ms > 33.3) as u32;
    *t += time.delta_secs();
    if *t >= 1.0 {
        println!(
            "[fps] {:.0} 幀/秒 平均 {:.1} ms 最慢 {:.1} ms 超過 33 ms 的 {} 幀",
            *n as f32 / *t,
            *sum / *n as f32,
            *worst,
            *slow
        );
        *acc = default();
    }
}

pub struct FpsPlugin;

impl Plugin for FpsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Last,
            fps_log.run_if(|| std::env::var_os("MINI_FPS").is_some()),
        );
    }
}
