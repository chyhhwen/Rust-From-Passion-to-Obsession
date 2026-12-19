# Day 7｜鍵盤、滑鼠和相機

[← Day 6](../day06/README.md)｜[課程總覽](../README.md)｜[Day 8 →](../day08/README.md)

> 第一週：Bevy 的地基（ECS）　·　預計 1 小時

## 今天的目標

- 用 `ButtonInput<KeyCode>` 讀鍵盤，照面向的方向走，斜著走不能比較快。
- 用 `AccumulatedMouseMotion` 轉視角：自己記住 yaw、pitch，每一幀重新算出方向，抬頭不會翻過頭。
- 抓住、放開滑鼠游標，做出第一週的成果：一台能在方塊地板上飛的相機。

## 生活小故事：學開車的方向盤

小明去學開車。教練第一天先教方向盤：「轉多少，車就偏多少，鬆手會自己回正。」車子要往哪走，看的是車頭朝哪，不是看地圖的北方。

第二天，小明發現油門和方向盤一起用的時候，轉彎轉得比他想的快。教練說：「你同時踩油門又打方向，車子不會變快，只是換個方向走。」

第三天練倒車入庫，要一直回頭看。小明頭轉太用力，差點扭到脖子。教練笑著說：「頭最多轉到看得到後窗就好，再轉就是看到自己的背了。」

| 故事裡 | Bevy 裡 |
| --- | --- |
| 方向盤、油門 | `ButtonInput<KeyCode>`：哪些鍵按著 |
| 看車頭朝哪，不是看北方 | 照 yaw 把「往前、往右」換成世界的 x、z |
| 一起踩油門和打方向不會變快 | 斜著走要把長度縮回 1 |
| 頭最多轉到看得到後窗 | pitch 夾在 ±1.55 弧度，不到 90 度 |
| 記得自己頭轉了幾度 | 把 yaw、pitch 存在元件裡，不是一直轉 `Transform` |

## 原理

### 1. 讀鍵盤

```rust
fn walk(keys: Res<ButtonInput<KeyCode>>, /* …… */) {
    if keys.pressed(KeyCode::KeyW) {
        // W 按著
    }
}
```

`ButtonInput<KeyCode>` 是 Bevy 準備好的資源，記著每個鍵現在的狀態。第 1 天用過 `just_pressed`（剛按下的那一幀），走路要用 `pressed`（按著就一直是 `true`）。

它是 `InputPlugin` 放進去的，`DefaultPlugins` 裡有，`MinimalPlugins` 裡沒有。今天題 1、題 2 不開視窗，用 `(MinimalPlugins, InputPlugin)`，再在 `main` 裡直接告訴 Bevy 哪個鍵按著：

```rust
app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyW);
```

這跟第 5 天的 `world_mut()` 一樣，測試時很好用。

### 2. 照面向的方向走

按 W 是「往前」，但「前」是哪個方向，要看相機轉了多少。用 `yaw` 記左右轉了幾弧度（0 是看著 -z，往左轉是正的），就能把「往前、往右」換成世界的 x、z：

```rust
let (s, c) = me.yaw.sin_cos();
tf.translation.x += (-s * mv + c * mu) * SPEED;
tf.translation.z += (-c * mv - s * mu) * SPEED;
```

`mv` 是往前後（W 是 1、S 是 -1），`mu` 是往左右（D 是 1、A 是 -1）。

### 3. 先看它壞掉：斜著走比較快

同時按 W 和 D，`mv` 和 `mu` 都是 1，往右前方走的長度是 √2。題 1 拿掉縮回 1 的那幾行跑一次：

```text
按住 W：
在 (0.00, -1.00)，這一幀走了 1.00 格
在 (0.00, -2.00)，這一幀走了 1.00 格
再按住 D：
在 (1.00, -3.00)，這一幀走了 1.41 格
在 (2.00, -4.00)，這一幀走了 1.41 格
```

斜著走快了 41%。很多遊戲早期都有這個 bug，玩家會發現一直斜著走比較快。修法是長度超過 1 就縮回 1：

```rust
let len = (mu * mu + mv * mv).sqrt();
if len > 1.0 {
    mu /= len;
    mv /= len;
}
```

### 4. 用滑鼠轉視角

```rust
fn look(motion: Res<AccumulatedMouseMotion>, me: Single<(&mut Me, &mut Transform)>) {
    let (mut me, mut tf) = me.into_inner();
    let d = motion.delta;
    me.yaw -= d.x * MOUSE_SENS;
    me.pitch = (me.pitch - d.y * MOUSE_SENS).clamp(-PITCH_MAX, PITCH_MAX);
    tf.rotation = Quat::from_euler(EulerRot::YXZ, me.yaw, me.pitch, 0.0);
}
```

- `AccumulatedMouseMotion` 是這一幀滑鼠一共移了多少像素。往右是 x 變大、往上是 y **變小**（螢幕的 y 往下是正的）。
- `MOUSE_SENS` 是靈敏度：移 1 個像素轉幾弧度。
- `Single<(&mut Me, &mut Transform)>` 一次拿兩個元件，`into_inner()` 把它拆成兩個變數。
- `Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0)`：先繞 y 轉 yaw（左右），再繞自己的 x 轉 pitch（上下），不轉 z（頭不會歪）。

### 5. 先看它壞掉：一直轉 `Transform`，頭會翻過去

最直覺的寫法是每一幀直接轉相機：

```rust
tf.rotate_y(-d.x * MOUSE_SENS);
tf.rotate_local_x(-d.y * MOUSE_SENS);
```

題 2 把兩種寫法放在一起，每一幀送「滑鼠往上移 300 像素」：

```text
記角度：仰角  43.0 度，頭頂朝上　直接轉：仰角  43.0 度，頭頂朝上
記角度：仰角  85.9 度，頭頂朝上　直接轉：仰角  85.9 度，頭頂朝上
記角度：仰角  88.8 度，頭頂朝上　直接轉：仰角  51.1 度，頭頂朝下
```

第三幀，直接轉的那台相機轉過了正上方，變成頭下腳上、往後看。它沒有記「現在抬頭幾度」，所以沒辦法擋住。自己記 `pitch`，就能 `clamp` 在 ±1.55 弧度（大約 ±88.8 度），永遠不會翻過去。

不轉到剛好 90 度，是因為正上方時「往前」和「往上」重疊，左右轉的方向會算不出來。

### 6. 抓住滑鼠

視窗裡的滑鼠游標要「抓住」，移動時才不會跑出視窗、也不會被看到：

```rust
fn grab_cursor(mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>, /* …… */) {
    cursor.grab_mode = CursorGrabMode::Locked;
    cursor.visible = false;
}
```

`CursorOptions` 是掛在視窗實體上的元件，`PrimaryWindow` 標記主視窗。慣例是點一下畫面抓住、Esc 放開；沒抓住的時候不轉視角，不然在別的視窗移滑鼠，遊戲裡也會跟著轉。

## 對照 voxel-Bevy

### 自己記角度

`main.rs` 第 75 行和第 890–897 行：

```rust
const MOUSE_SENS: f32 = 0.0025;

fn look(cursor: Single<&CursorOptions, With<PrimaryWindow>>, motion: Res<AccumulatedMouseMotion>, mut me: Single<&mut Me>) {
    if !grabbed(&cursor) {
        return;
    }
    let d = motion.delta;
    me.yaw -= d.x * MOUSE_SENS;
    me.pitch = (me.pitch - d.y * MOUSE_SENS).clamp(-1.55, 1.55);
}
```

跟題 2 幾乎一樣，靈敏度 0.0025、夾在 ±1.55 都是從這裡來的。差別是 voxel-Bevy 的 `look` 只改 `Me`，不碰 `Transform`；相機的方向在 `play/walk.rs` 第 232 行才設：

```rust
tf.rotation = Quat::from_euler(EulerRot::YXZ, me.yaw + jx * sh * 0.03, me.pitch + jy * sh * 0.03, 0.0);
```

多出來的 `jx * sh * 0.03` 是被打到時的畫面晃動。因為角度是自己記的，晃動只要在算方向時加一點點，不會影響真正的 yaw、pitch，晃完自己就回正。

### 斜著走縮回 1

`play/walk.rs` 第 23–43 行的 `movement`，讀鍵盤和縮回 1 的寫法跟題 1 一樣：

```rust
let mut mu = 0.0;
let mut mv = 0.0;
// ……
if keys.pressed(KeyCode::KeyW) {
    mv += 1.0;
}
// ……
let l: f32 = (mu * mu + mv * mv) as f32;
if l > 1.0 {
    mu /= l.sqrt();
    mv /= l.sqrt();
}
```

注意 `let l: f32 =`：寫了型別，`mu`、`mv` 才知道是 `f32`。少了它就是「常見錯誤」的第一個。

### 抓住滑鼠

`main.rs` 第 866–888 行的 `grab_cursor` 就是題 3 的寫法，多了兩個判斷：

```rust
if inv.open || health.dead {
    return; // 面板開著：Esc 先關面板（ui::keys）；被擊倒時要按重生
}
```

同一個 Esc 鍵，背包開著時是關背包，被擊倒時不能放開滑鼠。按鍵的意思看遊戲的狀態，這種判斷會越來越多，第 2 天說的系統順序在這裡就很重要。

## 常見錯誤

### 數字沒寫型別

```rust
let mut mv = 0.0;
let mut mu = 0.0;
// ……
let len = (mu * mu + mv * mv).sqrt();
```

```text
error[E0689]: can't call method `sqrt` on ambiguous numeric type `{float}`
  --> day07/examples/q1.rs:36:35
   |
36 |     let len = (mu * mu + mv * mv).sqrt();
   |                                   ^^^^
```

`0.0` 可能是 `f32` 也可能是 `f64`，Rust 要先知道是哪一個才能呼叫 `sqrt`。寫 `let mut mv: f32 = 0.0;` 就好。我寫題 1 時就是先遇到這個錯誤。

### 滑鼠往上，畫面往下看

螢幕的 y 往下是正的，所以滑鼠往上移時 `delta.y` 是負的。`pitch` 要減 `delta.y`，寫成加就會上下顛倒。有些玩家喜歡顛倒的操作，遊戲才會有「反轉 Y 軸」的設定。

### 走路的速度跟幀數有關

題 1、題 2 為了每次輸出都一樣，每一幀走 1 格。真的遊戲要乘上 `time.delta_secs()`（這一幀經過幾秒）：每秒 60 幀和每秒 144 幀的電腦，一秒都走一樣遠。題 3 就是這樣寫的。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：WASD 照面向的方向走

寫 `walk`：W/S 加減 `mv`、D/A 加減 `mu`，斜著走長度大於 1 就縮回 1，再照 `yaw` 換成 x、z。`main` 會先按住 W 兩幀，再加按 D 兩幀。參考解答的輸出：

```text
在 (0.00, 0.00)，這一幀走了 0.00 格
按住 W：
在 (0.00, -1.00)，這一幀走了 1.00 格
在 (0.00, -2.00)，這一幀走了 1.00 格
再按住 D：
在 (0.71, -2.71)，這一幀走了 1.00 格
在 (1.41, -3.41)，這一幀走了 1.00 格
```

做完之後，把 `Me` 的 `yaw` 改成 `std::f32::consts::FRAC_PI_2`（往左轉 90 度），再跑一次。按 W 應該往 -x 走。

### 題 2：用滑鼠轉視角，而且不會翻過頭

寫 `look`：更新 `yaw`、`pitch`（夾在 ±`PITCH_MAX`），再用 `Quat::from_euler` 設 `tf.rotation`。`main` 會用 `write_message` 送出三次「滑鼠往上移 300 像素」。參考解答的輸出：

```text
記角度：仰角  43.0 度，頭頂朝上　直接轉：仰角  43.0 度，頭頂朝上
記角度：仰角  85.9 度，頭頂朝上　直接轉：仰角  85.9 度，頭頂朝上
記角度：仰角  88.8 度，頭頂朝上　直接轉：仰角  51.1 度，頭頂朝下
```

左邊是你寫的 `look`，右邊是原理第 5 節直接轉 `Transform` 的寫法。

### 題 3（挑戰）：在視窗裡飛

這一題開視窗：一台相機、一盞燈、一片 9×9 的方塊地板。`look` 已經寫好了，你要寫：

- `grab_cursor`：Esc 放開滑鼠；按左鍵而且還沒抓住時抓住。
- `walk`：跟題 1 一樣，再加 Space 往上、左 Shift 往下；每一步要乘 `SPEED * time.delta_secs()`，每秒走 5 格。

點一下畫面，就能用 WASD 和滑鼠在地板上飛。

`MINI_FRAMES=300 cargo run --example q3` 會跑 300 幀自己關掉，印出最後在哪。我在沒有螢幕的雲端主機上，讓程式開起來 5 秒後按住 W 兩秒：

```text
跑了 300 幀，最後在 (0.0, 2.0, -4.3)
```

從 z = 6 走到 -4.3，大約 2 秒走了 10 格，跟每秒 5 格對得上。

## 小結

- `ButtonInput<KeyCode>` 讀鍵盤，`pressed` 是按著、`just_pressed` 是剛按下；`AccumulatedMouseMotion` 是這一幀滑鼠移了多少。
- 照 yaw 把「往前、往右」換成世界的方向；斜著走要把長度縮回 1。
- 自己記 yaw、pitch，每一幀用 `Quat::from_euler(EulerRot::YXZ, ...)` 重新算方向，pitch 夾在 90 度以內；直接一直轉 `Transform` 會翻過頭。

第一週結束了。我們有了視窗、系統、實體、資源、階段和一台會飛的相機，但地板只是 81 個各自獨立的方塊。下週開始做真正的方塊世界：一個沒有邊界、可以挖、可以放的地形。

## 延伸閱讀

- [bevy 0.20.1 的 API 文件](https://docs.rs/bevy/0.20.1/bevy/)：搜尋 `ButtonInput`、`AccumulatedMouseMotion`、`CursorOptions`
- 「從入門到放棄」[Day 3：數字型別與轉型](https://github.com/chyhhwen/Rust-From-Getting-Started-to-Giving-Up/blob/main/day03/README.md)：`f32` 和 `f64` 的差別
