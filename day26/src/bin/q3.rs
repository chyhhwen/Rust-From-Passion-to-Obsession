//! Day 26 題 3（挑戰）：測試抓不抓得到 bug
//!
//! 執行你的練習：cargo test --bin q3 -- --test-threads=1
//! 參考解答：examples/q3.rs（cargo test --example q3 -- --test-threads=1）
//!
//! 測試有沒有用，要看它抓不抓得到 bug。這一題準備了兩個「寫壞的版本」：
//! `Herd` 忘了跳過打倒的、`sync` 忘了清空 born。同一個檢查拿去測好的版本要過，
//! 拿去測壞的版本要失敗（`#[should_panic]`）。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

fn main() {
    println!("這一題是測試，請用：cargo test --bin q3 -- --test-threads=1");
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
        todo!(
            "三隻實體，借一次打倒 2 號、放掉，再借一次：要剩 [1, 3]，不然 panic（訊息照 should_panic 寫的）"
        )
    }

    /// 檢查一個 sync：跑兩次，實體還是兩隻
    fn check_sync<M>(sys: impl IntoSystem<(), (), M> + Copy) {
        todo!(
            "空的 World 放 Mobs，Herd::alone 生兩隻，sys 跑兩次，Mob 實體要是 2 隻，不然 panic（訊息照 should_panic 寫的）"
        )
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
