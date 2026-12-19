//! Day 18 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3
//! 點一下畫面抓住滑鼠，WASD 走、Space 跳、滑鼠看，Esc 放開滑鼠。怪物一隻一隻冒出來圍住你，
//! 靠近你的會被你打，打 40 下倒下。
//! MINI_SHOT=shot.png cargo run --example q3：你站著不動，6 秒後截一張圖，然後結束。

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use day18::block::solid;
use day18::physics::{self, PH, Player};
use day18::stream::{Chunks, Map, StreamPlugin, center, seen_ready};
use day18::walk::{Look, WalkPlugin, around_loaded, spawn_player};
use day18::world::{CH, World};

/// 一隻怪物：編號、身體、血量
#[derive(Component, Clone, Debug)]
struct Mob {
    id: u32,
    body: Player,
    hp: i32,
}

/// 怪物的帳本：這一幀新生的、打倒的，等 sync 去生實體、拿掉實體
#[derive(Resource, Default)]
struct Mobs {
    born: Vec<Mob>,
    gone: Vec<u32>,
    seq: u32,
    /// 一共生了幾隻、打倒幾隻
    made: u32,
    beaten: u32,
    steps: u32,
}

/// 同時最多幾隻
const MAX: usize = 12;
const MOB_SPEED: f32 = 3.0;

/// 一隻怪物：已經是實體的（借來改），或這一幀剛生的（還不是實體）
enum Held<'a> {
    Live(&'a mut Mob),
    New(Mob),
}

impl std::ops::Deref for Held<'_> {
    type Target = Mob;
    fn deref(&self) -> &Mob {
        match self {
            Held::Live(m) => m,
            Held::New(m) => m,
        }
    }
}

impl std::ops::DerefMut for Held<'_> {
    fn deref_mut(&mut self) -> &mut Mob {
        match self {
            Held::Live(m) => m,
            Held::New(m) => m,
        }
    }
}

/// 一整批怪物排成一排（照編號），規則一次看全部
struct Herd<'a> {
    st: &'a mut Mobs,
    list: Vec<Held<'a>>,
}

impl<'a> Herd<'a> {
    fn new(st: &'a mut Mobs, live: impl IntoIterator<Item = &'a mut Mob>) -> Herd<'a> {
        let mut list: Vec<Held<'a>> = live
            .into_iter()
            .filter(|m| !st.gone.contains(&m.id))
            .map(Held::Live)
            .collect();
        list.extend(st.born.drain(..).map(Held::New));
        list.sort_by_key(|m| m.id);
        Herd { st, list }
    }

    /// 生一隻：先放在 list 裡（這一幀的規則就看得到牠），Drop 時才交給 born
    fn add(&mut self, pos: [f32; 3]) {
        let id = self.st.seq;
        self.st.seq += 1;
        self.st.made += 1;
        self.list.push(Held::New(Mob {
            id,
            body: Player::new(pos),
            hp: 40,
        }));
    }

    /// 打倒第 i 隻：是實體的就記進 gone
    fn kill(&mut self, i: usize) -> Mob {
        match self.list.remove(i) {
            Held::Live(m) => {
                self.st.gone.push(m.id);
                m.clone()
            }
            Held::New(m) => m,
        }
    }
}

impl Drop for Herd<'_> {
    /// 還沒變成實體的放回 born
    fn drop(&mut self) {
        for m in self.list.drain(..) {
            if let Held::New(m) = m {
                self.st.born.push(m);
            }
        }
    }
}

/// 地面的高度：從天上往下找第一個實心方塊
fn ground(w: &World, x: f32, z: f32) -> f32 {
    let (x, z) = (x.floor() as i32, z.floor() as i32);
    (0..CH)
        .rev()
        .find(|&y| solid(w.get(x, y, z)))
        .map_or(0.0, |y| y as f32 + 1.0)
}

/// 怪物的規則：每 24 步在你周圍 10 格的地方生一隻；往你走；太近的互相推開；
/// 走到你身邊被打，血沒了就倒下
fn rules(
    time: Res<Time>,
    map: Res<Map>,
    mut st: ResMut<Mobs>,
    mut q: Query<&mut Mob>,
    you: Single<&Player>,
) {
    let w = &map.0;
    // MINI_SHOT 的時候只跑 384 步就停：一幀可能跑好幾步，停在固定的步數，結果才每次一樣
    let shot = std::env::var_os("MINI_SHOT").is_some();
    if !around_loaded(w, you.pos) || (shot && st.steps >= 384) {
        return;
    }
    st.steps += 1;
    let step = st.steps;
    let mut herd = Herd::new(&mut st, q.iter_mut().map(|m| m.into_inner()));
    if step % 24 == 1 && herd.list.len() < MAX {
        // 每隻差 2.4 弧度（大約 137 度），一圈一圈散開
        let a = herd.st.seq as f32 * 2.4;
        let (x, z) = (you.pos[0] + 10.0 * a.cos(), you.pos[2] + 10.0 * a.sin());
        herd.add([x, ground(w, x, z), z]);
    }
    let h = time.delta_secs();
    for m in herd.list.iter_mut() {
        let (dx, dz) = (you.pos[0] - m.body.pos[0], you.pos[2] - m.body.pos[2]);
        let mv = if dx.hypot(dz) > 1.2 { 1.0 } else { 0.0 };
        if m.body.on_ground && m.body.vx == 0.0 && m.body.vz == 0.0 && mv > 0.0 {
            physics::jump(&mut m.body);
        }
        physics::step(w, &mut m.body, h, dx.atan2(dz), 0.0, mv, MOB_SPEED);
    }
    // 兩兩比：太近就各退一點（只改位置，牆的事交給下一步的物理）
    for i in 0..herd.list.len() {
        let (a, b) = herd.list.split_at_mut(i + 1);
        let m = &mut a[i];
        for n in b.iter_mut() {
            let (dx, dz) = (n.body.pos[0] - m.body.pos[0], n.body.pos[2] - m.body.pos[2]);
            let d = dx.hypot(dz);
            if d < 0.9 && d > 0.0 {
                let k = (0.9 - d) / d * 0.5;
                m.body.pos[0] -= dx * k;
                m.body.pos[2] -= dz * k;
                n.body.pos[0] += dx * k;
                n.body.pos[2] += dz * k;
            }
        }
    }
    let mut i = 0;
    while i < herd.list.len() {
        let b = &herd.list[i].body;
        if (you.pos[0] - b.pos[0]).hypot(you.pos[2] - b.pos[2]) < 2.0 {
            herd.list[i].hp -= 1;
            if herd.list[i].hp <= 0 {
                herd.kill(i);
                herd.st.beaten += 1;
                continue;
            }
        }
        i += 1;
    }
}

/// 照帳本生實體（盒子）、拿掉實體
fn sync(
    mut commands: Commands,
    mut st: ResMut<Mobs>,
    q: Query<(Entity, &Mob)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (e, m) in &q {
        if st.gone.contains(&m.id) {
            commands.entity(e).despawn();
        }
    }
    st.gone.clear();
    for m in st.born.drain(..) {
        // 每隻顏色不一樣，看得出誰是誰
        let hue = (m.id as f32 * 47.0) % 360.0;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.6, PH, 0.6))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::hsl(hue, 0.7, 0.5),
                unlit: true,
                ..default()
            })),
            Transform::default(),
            m,
        ));
    }
}

fn place(mut q: Query<(&Mob, &mut Transform)>) {
    for (m, mut tf) in &mut q {
        let p = m.body.pos;
        tf.translation = Vec3::new(p[0], p[1] + PH / 2.0, p[2]);
    }
}

fn setup(mut commands: Commands) {
    spawn_player(&mut commands, [-0.5, CH as f32, 18.5], 2.2, -0.35);
}

/// MINI_SHOT 有設：過了 384 步（6 秒）、看得到的都畫好了，把你抬高往下看，下一幀截圖
fn shot(
    mut commands: Commands,
    (st, ch): (Res<Mobs>, Res<Chunks>),
    cam: Single<(&Transform, &mut Look, &mut Player)>,
    q: Query<&Mob>,
    frames: Res<FrameCount>,
    mut at: Local<Option<u32>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(path) = std::env::var("MINI_SHOT") else {
        return;
    };
    let (tf, mut look, mut you) = cam.into_inner();
    if at.is_none() && st.steps >= 384 && seen_ready(&ch, center(tf)) {
        let mut ids: Vec<u32> = q.iter().map(|m| m.id).collect();
        ids.sort();
        println!(
            "6 秒：生了 {} 隻、打倒 {} 隻，場上 {} 隻 {:?}",
            st.made,
            st.beaten,
            ids.len(),
            ids
        );
        // 把你抬高 12 格往下看，才看得到整群
        you.pos[1] += 12.0;
        look.pitch = -1.5;
        *at = Some(frames.0);
    }
    if at.is_some_and(|f| frames.0 == f + 2) {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
    if at.is_some_and(|f| frames.0 >= f + 30) {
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
        .add_plugins((StreamPlugin, WalkPlugin))
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        .init_resource::<Mobs>()
        .add_systems(Startup, setup)
        .add_systems(
            FixedUpdate,
            (rules, sync).chain().after(day18::walk::physics),
        )
        .add_systems(Update, (place, shot).chain())
        .run();
}
