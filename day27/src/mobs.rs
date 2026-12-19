//! 怪物（第 18 天題 3）：帳本 `Mobs`、借成一排的 `Herd`、規則 `rules`、生實體的 `sync`。
//!
//! 第 26 天要替它寫測試，所以把畫面的部分（`dress`、`place`）跟規則分開：
//! 規則和 `sync` 不碰 Mesh、材質，不開視窗也能跑。

use bevy::prelude::*;

use crate::block::solid;
use crate::physics::{self, PH, Player};
use crate::stream::Map;
use crate::walk::around_loaded;
use crate::world::{CH, World};

/// 一隻怪物：編號、身體、血量
#[derive(Component, Clone, Debug)]
pub struct Mob {
    pub id: u32,
    pub body: Player,
    pub hp: i32,
}

/// 怪物的帳本：這一幀新生的、打倒的，等 sync 去生實體、拿掉實體
#[derive(Resource, Default)]
pub struct Mobs {
    pub born: Vec<Mob>,
    pub gone: Vec<u32>,
    pub seq: u32,
    /// 一共生了幾隻、打倒幾隻、規則跑了幾步
    pub made: u32,
    pub beaten: u32,
    pub steps: u32,
}

/// 同時最多幾隻
pub const MAX: usize = 12;
pub const MOB_SPEED: f32 = 3.0;
/// 新生的怪物有幾點血
pub const MOB_HP: i32 = 40;

/// 一隻怪物：已經是實體的（借來改），或這一幀剛生的（還不是實體）
pub enum Held<'a> {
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
pub struct Herd<'a> {
    pub st: &'a mut Mobs,
    pub list: Vec<Held<'a>>,
}

impl<'a> Herd<'a> {
    pub fn new(st: &'a mut Mobs, live: impl IntoIterator<Item = &'a mut Mob>) -> Herd<'a> {
        let mut list: Vec<Held<'a>> = live
            .into_iter()
            .filter(|m| !st.gone.contains(&m.id))
            .map(Held::Live)
            .collect();
        list.extend(st.born.drain(..).map(Held::New));
        list.sort_by_key(|m| m.id);
        Herd { st, list }
    }

    /// 沒有實體的（測試用）：全部都在 born 裡
    pub fn alone(st: &'a mut Mobs) -> Herd<'a> {
        Herd::new(st, std::iter::empty())
    }

    /// 生一隻：先放在 list 裡（這一幀的規則就看得到牠），Drop 時才交給 born
    pub fn add(&mut self, pos: [f32; 3]) {
        let id = self.st.seq;
        self.st.seq += 1;
        self.st.made += 1;
        self.list.push(Held::New(Mob {
            id,
            body: Player::new(pos),
            hp: MOB_HP,
        }));
    }

    /// 打倒第 i 隻：是實體的就記進 gone
    pub fn kill(&mut self, i: usize) -> Mob {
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
pub fn ground(w: &World, x: f32, z: f32) -> f32 {
    let (x, z) = (x.floor() as i32, z.floor() as i32);
    (0..CH)
        .rev()
        .find(|&y| solid(w.get(x, y, z)))
        .map_or(0.0, |y| y as f32 + 1.0)
}

/// 怪物的規則：每 24 步在你周圍 10 格的地方生一隻；往你走；太近的互相推開；
/// 走到你身邊被打，血沒了就倒下
pub fn rules(
    time: Res<Time>,
    map: Res<Map>,
    mut st: ResMut<Mobs>,
    mut q: Query<&mut Mob>,
    you: Single<&Player>,
) {
    let w = &map.0;
    if !around_loaded(w, you.pos) {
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

/// 照帳本生實體、拿掉實體。只放 `Mob` 和位置，長什麼樣子交給 `dress`
pub fn sync(mut commands: Commands, mut st: ResMut<Mobs>, q: Query<(Entity, &Mob)>) {
    for (e, m) in &q {
        if st.gone.contains(&m.id) {
            commands.entity(e).despawn();
        }
    }
    st.gone.clear();
    for m in st.born.drain(..) {
        commands.spawn((Transform::default(), m));
    }
}

/// 剛變成實體的怪物：給牠一個盒子（每隻顏色不一樣，看得出誰是誰）
pub fn dress(
    mut commands: Commands,
    q: Query<(Entity, &Mob), Added<Mob>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (e, m) in &q {
        let hue = (m.id as f32 * 47.0) % 360.0;
        commands.entity(e).insert((
            Mesh3d(meshes.add(Cuboid::new(0.6, PH, 0.6))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::hsl(hue, 0.7, 0.5),
                unlit: true,
                ..default()
            })),
        ));
    }
}

/// 盒子跟著身體
pub fn place(mut q: Query<(&Mob, &mut Transform)>) {
    for (m, mut tf) in &mut q {
        let p = m.body.pos;
        tf.translation = Vec3::new(p[0], p[1] + PH / 2.0, p[2]);
    }
}

/// 規則和 sync 排在 FixedUpdate、走路的物理後面；畫面的部分在 Update
pub struct MobsPlugin;

impl Plugin for MobsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Mobs>()
            .add_systems(
                FixedUpdate,
                (rules, sync).chain().after(crate::walk::physics),
            )
            .add_systems(Update, (dress, place).chain());
    }
}
