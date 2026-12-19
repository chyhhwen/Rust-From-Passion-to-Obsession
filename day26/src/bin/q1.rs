//! Day 26 題 1：替 Herd 寫測試
//!
//! 執行你的練習：cargo test --bin q1 -- --test-threads=1
//! 參考解答：examples/q1.rs（cargo test --example q1 -- --test-threads=1）
//!
//! 替第 18 天的 `Herd` 寫測試：不用 Bevy 的 World，自己拿一個 `Vec<Mob>` 當「已經是實體的怪物」。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

fn main() {
    println!("這一題是測試，請用：cargo test --bin q1 -- --test-threads=1");
}

#[cfg(test)]
mod tests {
    use day26::mobs::{Herd, MOB_HP, Mob, Mobs};
    use day26::physics::Player;

    /// 一隻已經是實體的怪物（測試裡用 Vec 假裝）
    fn mob(id: u32) -> Mob {
        Mob {
            id,
            body: Player::new([0.0, 11.0, 0.0]),
            hp: MOB_HP,
        }
    }

    /// 生出來的先放在 list 裡，Herd 放掉之後才交給 born
    #[test]
    fn add_goes_to_born_after_drop() {
        todo!(
            "用 Herd::alone 生兩隻：放掉 Herd 之前 born 是空的，放掉之後 born 有編號 0、1，made 是 2"
        )
    }

    /// 實體的、剛生的混在一起，照編號排好
    #[test]
    fn list_is_sorted_by_id() {
        let mut st = Mobs {
            seq: 10,
            ..Default::default()
        };
        let mut live = [mob(5), mob(2), mob(8)];
        let mut h = Herd::new(&mut st, live.iter_mut());
        h.add([0.0, 11.0, 0.0]);
        drop(h);
        let mut h = Herd::new(&mut st, live.iter_mut());
        let ids: Vec<u32> = h.list.iter().map(|m| m.id).collect();
        assert_eq!(ids, [2, 5, 8, 10]);
        h.list[0].hp = 7;
        drop(h);
        assert_eq!(live[1].hp, 7, "改的是借來的那一隻");
    }

    /// 打倒實體的：記進 gone，等 sync 拿掉實體
    #[test]
    fn kill_live_records_gone() {
        todo!("拿 Vec<Mob> 當實體借給 Herd::new，打倒一隻，放掉之後 gone 裡有牠的編號")
    }

    /// 打倒剛生的（還不是實體）：不用記，born 裡也不能有牠
    #[test]
    fn kill_new_is_forgotten() {
        let mut st = Mobs::default();
        let mut h = Herd::alone(&mut st);
        h.add([0.0, 11.0, 0.0]);
        h.kill(0);
        drop(h);
        assert!(st.gone.is_empty());
        assert!(st.born.is_empty());
    }

    /// 同一幀裡再借一次：已經打倒、還沒被 sync 拿掉的那隻，不能再出現
    #[test]
    fn beaten_one_stays_away_until_sync() {
        todo!("打倒一隻、放掉，同一幀再借一次：打倒的那隻不能出現")
    }
}
