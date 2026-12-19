//! Day 5 題 3（挑戰）：一個要改的包、一個只看的包
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 怪物的資料分在兩個地方：每隻的血量是元件（Hp），打倒了幾隻是資源（Kills）。
//! 系統要動怪物就要兩個都拿，所以把它們綁成一包。改的系統拿 MobsMut，只看的系統拿 MobsRef。

// 還沒寫完時，有些東西用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

#[derive(Component)]
struct Hp(i32);

/// 打倒了幾隻
#[derive(Resource, Default)]
struct Kills(u32);

/// 要改怪物的系統拿這個。Query 要多一個 's（系統自己的狀態），元件的參照要寫 &'static
#[derive(SystemParam)]
struct MobsMut<'w, 's> {
    kills: ResMut<'w, Kills>,
    q: Query<'w, 's, (Entity, &'static mut Hp)>,
    commands: Commands<'w, 's>,
}

impl MobsMut<'_, '_> {
    /// 每隻扣 n 點血；扣到 0 以下就拿掉，打倒的數量加一
    fn hit_all(&mut self, n: i32) {
        todo!(
            "題 3：for (e, mut hp) in &mut self.q，扣血，<= 0 的 self.commands.entity(e).despawn() 再 self.kills.0 += 1"
        )
    }
}

// 題 3：在這裡定義只看的 MobsRef<'w, 's>：kills 是 Res<'w, Kills>，q 是 Query<'w, 's, &'static Hp>。
// 再寫一個方法 fn summary(&self) -> String，回傳「還有 2 隻，剩下的血 3，打倒 1 隻」。

fn setup(mut commands: Commands) {
    for hp in [1, 2, 3] {
        commands.spawn(Hp(hp));
    }
}

fn damage(mut mobs: MobsMut) {
    mobs.hit_all(1);
}

/// 這個系統應該只收一個參數：mobs: MobsRef
fn report() {
    todo!("題 3：把參數改成 mobs: MobsRef，印出 mobs.summary()")
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Kills>()
        .add_systems(Startup, setup)
        .add_systems(Update, (damage, report).chain());

    for _ in 0..3 {
        app.update();
    }
}
