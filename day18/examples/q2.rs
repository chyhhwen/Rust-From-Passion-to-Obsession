//! Day 18 題 2 參考解答
//!
//! 執行：cargo run --example q2

use bevy::prelude::*;

/// 一隻怪物：編號、位置（平面上）、血量
#[derive(Component, Clone, Debug)]
struct Mob {
    id: u32,
    x: f32,
    z: f32,
    hp: i32,
}

/// 怪物的帳本：這一幀新生的、打倒的，等 sync 去生實體、拿掉實體
#[derive(Resource, Default)]
struct Mobs {
    born: Vec<Mob>,
    gone: Vec<u32>,
    seq: u32,
}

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
    fn add(&mut self, x: f32, z: f32) {
        let id = self.st.seq;
        self.st.seq += 1;
        self.list.push(Held::New(Mob { id, x, z, hp: 2 }));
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

#[derive(Resource, Default)]
struct Frame(u32);

/// 怪物的規則：往你（原點）走、太近的互相推開、走到你身邊被打、每兩幀生兩隻
fn rules(mut st: ResMut<Mobs>, mut q: Query<&mut Mob>, mut frame: ResMut<Frame>) {
    frame.0 += 1;
    let mut herd = Herd::new(&mut st, q.iter_mut().map(|m| m.into_inner()));
    if frame.0 % 2 == 1 {
        // 兩隻生在同一個地方
        herd.add(6.0, 0.0);
        herd.add(6.0, 0.0);
    }
    for m in herd.list.iter_mut() {
        let d = m.x.hypot(m.z);
        if d > 1.0 {
            m.x -= m.x / d;
            m.z -= m.z / d;
        }
    }
    // 兩兩比：太近就各退一點。要同時改兩隻，用 split_at_mut 把一排切成兩半
    for i in 0..herd.list.len() {
        let (a, b) = herd.list.split_at_mut(i + 1);
        let m = &mut a[i];
        for n in b.iter_mut() {
            let (dx, dz) = (n.x - m.x, n.z - m.z);
            if dx.hypot(dz) < 0.8 {
                // 疊在一起時往 z 分開，照編號決定誰往哪邊
                let (px, pz) = if dx == 0.0 && dz == 0.0 {
                    (0.0, 0.4)
                } else {
                    (dx * 0.5, dz * 0.5)
                };
                m.x -= px;
                m.z -= pz;
                n.x += px;
                n.z += pz;
            }
        }
    }
    let mut i = 0;
    while i < herd.list.len() {
        if herd.list[i].x.hypot(herd.list[i].z) < 1.5 {
            herd.list[i].hp -= 1;
            if herd.list[i].hp <= 0 {
                herd.kill(i);
                continue;
            }
        }
        i += 1;
    }
}

/// 照帳本生實體、拿掉實體
fn sync(mut commands: Commands, mut st: ResMut<Mobs>, q: Query<(Entity, &Mob)>) {
    for (e, m) in &q {
        if st.gone.contains(&m.id) {
            commands.entity(e).despawn();
        }
    }
    let born: Vec<u32> = st.born.iter().map(|m| m.id).collect();
    let gone = std::mem::take(&mut st.gone);
    for m in st.born.drain(..) {
        commands.spawn(m);
    }
    if !born.is_empty() || !gone.is_empty() {
        println!("  sync：生 {born:?}，拿掉 {gone:?}");
    }
}

fn report(q: Query<&Mob>, frame: Res<Frame>) {
    let mut all: Vec<&Mob> = q.iter().collect();
    all.sort_by_key(|m| m.id);
    let list: Vec<String> = all
        .iter()
        .map(|m| format!("{}({:.1},{:.1})", m.id, m.x, m.z))
        .collect();
    println!("第 {} 幀結束：{}", frame.0, list.join(" "));
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Mobs>()
        .init_resource::<Frame>()
        .add_systems(Update, (rules, sync, report).chain());
    for _ in 0..8 {
        app.update();
    }
}
