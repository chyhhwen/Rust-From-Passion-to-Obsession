# Day 26｜測試 ECS

[← Day 25](../day25/README.md)｜[課程總覽](../README.md)｜[Day 27 →](../day27/README.md)

> 第四週：連線和效能　·　預計 1.5 小時

## 今天的目標

- 規則寫成不碰畫面的普通函式和資料，`cargo test` 不開視窗就能測。
- 用 `World::run_system_once` 把真的系統放進一個空的 Bevy World 跑：自己放資源、自己撥時間。
- 測試有沒有用，要看它抓不抓得到 bug：準備一個寫壞的版本，確定測試會失敗。

今天把第 18 天的 `Herd` 搬進 `src/mobs.rs`，替它寫測試。

## 生活小故事：消防演習

大樓每年辦一次消防演習。沒有真的失火，可是警鈴真的響、大家真的走樓梯下去、管理員真的拿碼表計時。演習不用等真的火災，也不用把整棟樓燒掉，就知道逃生路線通不通。

有一年演習很順利，大家都說沒問題。後來才發現，那年其中一個樓梯間的門被堆了雜物，只是剛好沒人走那邊。從此管理員每次演習都故意把一條路封起來，看大家會不會改走另一條：演習要測得到問題，才算數。

| 故事裡 | 方塊世界裡 |
| --- | --- |
| 不用真的失火 | 不開視窗、不跑整個遊戲 |
| 警鈴真的響、真的走樓梯 | 真的 `rules`、`sync` 系統 |
| 碼表 | 自己把 `Time` 往前撥 |
| 剛好沒人走那邊 | 測試沒走到出問題的那條路 |
| 故意封一條路 | 準備一個寫壞的版本，測試要失敗 |

## 原理

### 1. 規則不碰畫面，就能直接測

第 18 天的 `Herd` 只碰 `Mobs` 帳本和 `Mob` 資料，不碰 Mesh、材質、視窗。測它不需要 Bevy 的 World：拿一個 `Vec<Mob>` 假裝「已經是實體的怪物」，借給 `Herd::new` 就好。

```rust
let mut st = Mobs::default();
let mut live = [mob(1), mob(2)];
let mut h = Herd::new(&mut st, live.iter_mut());
h.kill(0);
drop(h);
assert_eq!(st.gone, [1]);
```

完全沒有實體的時候，用 `Herd::alone`（voxel-Bevy 也有一樣的函式，專門給測試用）：

```rust
pub fn alone(st: &'a mut Mobs) -> Herd<'a> {
    Herd::new(st, std::iter::empty())
}
```

題 1 測五件事：

```text
running 5 tests
test tests::add_goes_to_born_after_drop ... ok
test tests::beaten_one_stays_away_until_sync ... ok
test tests::kill_live_records_gone ... ok
test tests::kill_new_is_forgotten ... ok
test tests::list_is_sorted_by_id ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`-- --test-threads=1` 讓測試一個一個跑，輸出的順序才每次一樣；平常不加，測試會同時跑，比較快。

### 2. 系統：`run_system_once`

`rules` 是一個系統，參數是 `Res<Time>`、`Res<Map>`、`ResMut<Mobs>`、`Query<&mut Mob>`、`Single<&Player>`。要測它，就準備一個有這些東西的 World：

```rust
let mut w = World::new();
w.insert_resource(Map(flat()));
w.insert_resource(Mobs::default());
w.insert_resource(Time::<()>::default());
w.spawn(Player::new([0.5, 11.0, 0.5]));

w.resource_mut::<Time>().advance_by(Duration::from_secs_f64(1.0 / 64.0));
w.run_system_once(rules).unwrap();
w.run_system_once(sync).unwrap();
```

`run_system_once` 把一個系統（一般的函式就可以，閉包也可以）放進這個 World 跑一次，跑完就丟掉。不用 `App`、不用 `DefaultPlugins`、不開視窗，一個測試只要幾毫秒。

`sync` 原本會順便加上 Mesh 和材質，那就得在 World 裡放 `Assets<Mesh>`、`Assets<StandardMaterial>`。今天把它拆成兩個：`sync` 只生帶著 `Mob` 的實體，`dress` 看到 `Added<Mob>` 才加外觀。測試只跑 `sync`。

題 2：

```text
running 4 tests
test tests::mobs_get_beaten ... ok
test tests::mobs_walk_toward_you ... ok
test tests::rules_spawn_every_24_steps ... ok
test tests::sync_spawns_and_despawns ... ok
```

### 3. 先看它壞掉：忘了東西

**忘了撥時間。** `Time` 剛放進去時，`delta_secs()` 是 0。不撥時間就跑 64 步：

```text
---- tests::mobs_walk_toward_you stdout ----
一秒只從 10.51 走到 10.51
```

怪物每一步都走「速度 × 0 秒」。規則本身沒錯，是測試沒把時間給它。

**忘了放資源。** 沒有 `Map`：

```text
called `Result::unwrap()` on an `Err` value: Failed(SystemParamValidationError { skipped: false, message: "Resource does not exist", param: "bevy_ecs::change_detection::params::Res<'_, day26::stream::Map>", field: "" }
```

**忘了生玩家。** 沒有 `Player` 實體：

```text
called `Result::unwrap()` on an `Err` value: Skipped(SystemParamValidationError { skipped: true, message: "No matching entities", param: "bevy_ecs::system::query::Single<'_, '_, &day26::physics::Player>", field: "" })
```

第 3 天說過，遊戲裡 `Single` 找不到會**靜靜跳過**這個系統。在 `run_system_once` 裡，跳過會變成 `Err(Skipped(…))`，`unwrap()` 就會 panic：測試反而幫你發現「這個系統其實沒有跑」。

### 4. 測試抓得到 bug 嗎

測試全部通過，可能是程式對了，也可能是測試沒測到會出錯的地方。檢查的方法：故意準備一個寫壞的版本，同一個檢查拿去測它，要失敗。

題 3 準備兩個寫壞的版本：

- `new_forgets_gone`：`Herd::new` 沒有跳過 `gone` 裡的。同一幀裡打倒一隻、再借一次，打倒的那隻又出現了（第 18 天說的「死掉的怪物還會打人」）。
- `sync_keeps_born`：生了實體，可是沒有清空 `born`。下一幀又生一次，同一隻變成兩個實體。

檢查寫成一個函式，參數是「要檢查的那個版本」：

```rust
fn check_herd(new: impl for<'a> Fn(&'a mut Mobs, std::slice::IterMut<'a, Mob>) -> Herd<'a>) { … }
fn check_sync<M>(sys: impl IntoSystem<(), (), M> + Copy) { … }
```

好的版本要過，壞的版本要 panic，用 `#[should_panic(expected = "…")]` 表示「這個測試要 panic，而且訊息要包含這段字」：

```text
running 3 tests
test tests::forgets_gone_is_caught - should panic ... ok
test tests::keeps_born_is_caught - should panic ... ok
test tests::real_ones_pass ... ok
```

`for<'a>` 是說「不管哪個生命週期 `'a` 都要能用」：`check_herd` 裡會借兩次，兩次的 `'a` 不一樣。`check_sync` 的 `M` 是 Bevy 用來分辨「函式系統」「閉包系統」的標記，照抄就好。

### 5. 先看它壞掉：`should_panic` 也會騙人

寫這一題的練習檔時，我把 `todo!()` 的說明寫成「……不然 panic「打倒的那隻又出現了」」。結果練習檔還沒寫，三個測試裡兩個就通過了：

```text
running 3 tests
.. 2/3
tests::real_ones_pass --- FAILED
```

`todo!()` 也是 panic，訊息裡剛好包含 `expected` 那段字，`should_panic` 就算它通過。`should_panic` 只看「有沒有 panic、訊息有沒有包含那段字」，不管是不是你想的那個原因。`expected` 要寫得夠特別，而且要搭配一個「好的版本要通過」的測試一起看。

## 對照 voxel-Bevy

以下行號都是 voxel-Bevy commit `f45f476`。

README 寫著：「`cargo test` 116 個測試（其中 4 個是匯出、量速度用的，要加 `--ignored` 才跑）」，還有一條規則：

> 規則檔不碰畫面（`voxel/world.rs`、`mob/mobs.rs`、`play/farm.rs`、`mob/pets.rs`、`play/rpg.rs` 這些），`cargo test` 不用開視窗；系統可以用 `run_system_once` 測（`dev/tests.rs` 最後的 `ecs_` 測試）。

116 個是 `src/dev/tests.rs` 109 個、`src/net/mp.rs` 6 個、`src/net/rtc.rs` 1 個（第 24 天的互傳碼）。`src/dev/mod.rs` 用 `#[cfg(test)] mod tests;`：只有 `cargo test` 才編這個檔，遊戲本身不會帶著它。

`src/mob/mobs.rs` 第 1160–1163 行 `Herd::alone`，`src/mob/pets.rs` 第 796 行 `Pen::alone`、`src/item/drops.rs` 第 172 行 `Pile::alone` 也是同樣的想法。

`src/dev/tests.rs` 第 1870 行 `ecs_world` 放好一個測試用的 World（平地、時鐘、地形、連線、背包……），後面 11 個 `ecs_` 測試都從它開始。第 1929 行 `ecs_mobs_are_entities` 跟題 1、題 3 測的是同一件事：

```rust
// 借成一排來改:打倒第一隻、第二隻掉血;同一幀裡再借一次,已經看不到打倒的那隻
w.run_system_once(|mut st: ResMut<Mobs>, mut mq: Query<&'static mut Mob>, mut aq: Query<&'static mut Arrow>, mut lq: Query<&'static mut Ally>| {
    let mut h = mobs::herd(&mut st, &mut mq, &mut aq, &mut lq);
    assert_eq!(h.list.len(), 2);
    assert!(h.list.iter().all(|m| matches!(m, Held::Live(_))));
    h.kill(0);
    h.list[0].hp = 1;
    drop(h);
    let h = mobs::herd(&mut st, &mut mq, &mut aq, &mut lq);
    assert_eq!(h.list.len(), 1);
    assert_eq!(h.list[0].hp, 1);
})
.unwrap();
```

閉包也可以當系統，參數照寫系統的方式寫；`Query<&'static mut Mob>` 的 `'static` 是閉包當系統時要寫的。

## 常見錯誤

### 測試的時間是 0

`Time` 不會自己走。用 `advance_by` 撥，一步撥多少就是 `delta_secs()`。

### 用 `let _ =` 吞掉系統的錯誤

`run_system_once` 回傳 `Result`。如果寫 `let _ = w.run_system_once(rules);`，少了資源、少了玩家的時候系統根本沒跑，測試卻照樣往下走，最後的錯誤訊息完全看不出原因。一律 `.unwrap()`。

### 測試互相影響

每個測試都從 `world()` 重新做一個新的 World，不要共用。Rust 的測試預設會同時跑好幾個，共用一個全域的東西（例如第 21 天的 `LazyLock<Mutex>` 清單）會互相干擾，時好時壞。

### 只測「會過」的路

題 1 的 `beaten_one_stays_away_until_sync` 要在**同一幀裡借兩次**才測得到 `gone` 的問題；只借一次、打倒一隻、看剩幾隻，寫壞的版本也會過。寫完一個測試，想想：如果程式這裡寫錯了，這個測試會失敗嗎？

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo test --bin q1 -- --test-threads=1` | `cargo test --example q1 -- --test-threads=1` |
| 題 2 | `cargo test --bin q2 -- --test-threads=1` | `cargo test --example q2 -- --test-threads=1` |
| 題 3（挑戰） | `cargo test --bin q3 -- --test-threads=1` | `cargo test --example q3 -- --test-threads=1` |

今天的題目是測試，用 `cargo test` 跑（`cargo run` 只會印一行提示）。`src/` 多了 `mobs.rs`（第 18 天題 3 的 `Herd`、`rules`，`sync` 拆成 `sync` 和 `dress`）。

### 題 1：替 Herd 寫測試

寫 `add_goes_to_born_after_drop`、`kill_live_records_gone`、`beaten_one_stays_away_until_sync` 三個測試的內容。參考解答的輸出：

```text
running 5 tests
test tests::add_goes_to_born_after_drop ... ok
test tests::beaten_one_stays_away_until_sync ... ok
test tests::kill_live_records_gone ... ok
test tests::kill_new_is_forgotten ... ok
test tests::list_is_sorted_by_id ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 題 2：把系統放進 World 跑

寫 `step` 和 `rules_spawn_every_24_steps`、`mobs_walk_toward_you`。參考解答的輸出：

```text
running 4 tests
test tests::mobs_get_beaten ... ok
test tests::mobs_walk_toward_you ... ok
test tests::rules_spawn_every_24_steps ... ok
test tests::sync_spawns_and_despawns ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

### 題 3（挑戰）：測試抓不抓得到 bug

寫 `check_herd` 和 `check_sync`。好的版本要過，兩個寫壞的版本要 panic。參考解答的輸出：

```text
running 3 tests
test tests::forgets_gone_is_caught - should panic ... ok
test tests::keeps_born_is_caught - should panic ... ok
test tests::real_ones_pass ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## 小結

- 規則不碰畫面，就能拿普通的資料測；`alone` 這種「沒有實體也能用」的建構函式是給測試的。
- `run_system_once` 在空的 World 裡跑真的系統：資源自己放、時間自己撥，錯誤一律 `unwrap()`。
- 測試要測得到 bug：準備寫壞的版本，確定測試會失敗；`should_panic` 的 `expected` 要寫得夠特別。

## 延伸閱讀

- [The Rust Programming Language：How to Write Tests](https://doc.rust-lang.org/book/ch11-01-writing-tests.html)（英文）：`#[test]`、`assert_eq!`、`should_panic`
- [Bevy 的 `RunSystemOnce`](https://docs.rs/bevy/0.20.1/bevy/ecs/system/trait.RunSystemOnce.html)（英文）
