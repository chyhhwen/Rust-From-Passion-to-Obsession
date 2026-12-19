//! Day 26 題 3（挑戰）參考解答
//!
//! 執行：cargo test --example q3 -- --test-threads=1
//!
//! 測試有沒有用，要看它抓不抓得到 bug。這一題準備了兩個「寫壞的版本」：
//! `Herd` 忘了跳過打倒的、`sync` 忘了清空 born。同一個檢查拿去測好的版本要過，
//! 拿去測壞的版本要失敗（`#[should_panic]`）。

fn main() {
    println!("這一題是測試，請用：cargo test --example q3 -- --test-threads=1");
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::*;
    use day26::mobs::{Held, Herd, MOB_HP, Mob, Mobs, sync};
    use day26::physics::Player;

    fn mob(id: u32) -> Mob {
        Mob {
            id,
            body: Player::new([0.0, 11.0, 0.0]),
            hp: MOB_HP,
        }
    }

    /// 寫壞的 Herd::new：沒有跳過 gone 裡的
    fn new_forgets_gone<'a>(st: &'a mut Mobs, live: std::slice::IterMut<'a, Mob>) -> Herd<'a> {
        let mut list: Vec<Held<'a>> = live.map(Held::Live).collect();
        list.extend(st.born.drain(..).map(Held::New));
        list.sort_by_key(|m| m.id);
        Herd { st, list }
    }

    /// 寫壞的 sync：生了實體，可是 born 沒清空
    fn sync_keeps_born(mut commands: Commands, mut st: ResMut<Mobs>, q: Query<(Entity, &Mob)>) {
        for (e, m) in &q {
            if st.gone.contains(&m.id) {
                commands.entity(e).despawn();
            }
        }
        st.gone.clear();
        for m in st.born.iter().cloned() {
            commands.spawn((Transform::default(), m));
        }
    }

    /// 檢查一個 Herd::new：同一幀打倒的那隻，再借一次時不能出現
    fn check_herd(new: impl for<'a> Fn(&'a mut Mobs, std::slice::IterMut<'a, Mob>) -> Herd<'a>) {
        let mut st = Mobs::default();
        let mut live = [mob(1), mob(2), mob(3)];
        let mut h = new(&mut st, live.iter_mut());
        let i = h.list.iter().position(|m| m.id == 2).unwrap();
        h.kill(i);
        drop(h);
        let h = new(&mut st, live.iter_mut());
        let ids: Vec<u32> = h.list.iter().map(|m| m.id).collect();
        assert_eq!(ids, [1, 3], "打倒的那隻又出現了");
    }

    /// 檢查一個 sync：跑兩次，實體還是兩隻
    fn check_sync<M>(sys: impl IntoSystem<(), (), M> + Copy) {
        let mut w = World::new();
        w.insert_resource(Mobs::default());
        {
            let mut st = w.resource_mut::<Mobs>();
            let mut h = Herd::alone(&mut st);
            h.add([0.0, 11.0, 0.0]);
            h.add([1.0, 11.0, 0.0]);
        }
        w.run_system_once(sys).unwrap();
        w.run_system_once(sys).unwrap();
        let n = w.query::<&Mob>().iter(&w).count();
        assert_eq!(n, 2, "同一隻變成好幾個實體");
    }

    #[test]
    fn real_ones_pass() {
        check_herd(|st, live| Herd::new(st, live));
        check_sync(sync);
    }

    #[test]
    #[should_panic(expected = "打倒的那隻又出現了")]
    fn forgets_gone_is_caught() {
        check_herd(new_forgets_gone);
    }

    #[test]
    #[should_panic(expected = "同一隻變成好幾個實體")]
    fn keeps_born_is_caught() {
        check_sync(sync_keeps_born);
    }
}
