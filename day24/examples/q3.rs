//! Day 24 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3 -- host（另一個終端機 cargo run --example q3 -- guest）
//!
//! 在同一台電腦開兩個視窗，用互傳碼連起來，看得到對方的方塊在動。開兩個終端機：
//!   cargo run --example q3 -- host     房主（藍色）：邀請碼做好就複製到剪貼簿
//!   cargo run --example q3 -- guest    客人（橘色）：在客人視窗按 V 貼上邀請碼，回覆碼會複製到剪貼簿
//! 再回到房主視窗按 V 貼上回覆碼，就連上了。方向鍵移動自己的方塊。
//!
//! MINI_SHOT=shot.png cargo run --example q3：房主自己再開一個客人視窗，碼放在暫存資料夾的檔案裡
//! 互傳（不用按 V），收到客人的位置 30 次就截圖，然後兩個視窗都關掉。

#[allow(dead_code)]
#[path = "q2.rs"]
mod q2;

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use q2::{Ev, Peer, unpack};
use serde_json::{Value, json};

/// 碼怎麼交給對方：剪貼簿（人用），或資料夾裡的檔案（測試用）。
enum Clip {
    Board(Option<arboard::Clipboard>),
    Dir(PathBuf),
}

impl Clip {
    fn copy(&mut self, host: bool, s: &str) -> bool {
        match self {
            Clip::Board(c) => {
                if c.is_none() {
                    *c = arboard::Clipboard::new().ok();
                }
                c.as_mut()
                    .is_some_and(|c| c.set_text(s.to_string()).is_ok())
            }
            // 先寫暫存檔再改名（第 20 天）：對方才不會讀到寫一半的碼
            Clip::Dir(d) => {
                let name = if host { "invite.txt" } else { "reply.txt" };
                let tmp = d.join(format!("{name}.tmp"));
                std::fs::write(&tmp, s)
                    .and_then(|_| std::fs::rename(&tmp, d.join(name)))
                    .is_ok()
            }
        }
    }

    fn paste(&mut self, host: bool) -> Option<String> {
        match self {
            Clip::Board(c) => {
                if c.is_none() {
                    *c = arboard::Clipboard::new().ok();
                }
                c.as_mut()?.get_text().ok()
            }
            Clip::Dir(d) => {
                std::fs::read_to_string(d.join(if host { "reply.txt" } else { "invite.txt" })).ok()
            }
        }
    }
}

#[derive(Resource)]
struct Net {
    host: bool,
    name: &'static str,
    peer: Option<Peer>,
    clip: Clip,
    copied: bool,
    accepted: bool,
    friend: String,
    open: bool,
    got: u32,
    child: Option<Child>,
}

#[derive(Component)]
struct Me;

#[derive(Component)]
struct Friend;

/// 貼上的碼：房主要的是回覆碼、客人要的是邀請碼；貼錯要說清楚。
fn take_code(net: &mut Net, text: &str) -> Result<(), String> {
    let d = unpack(text)?;
    if net.host {
        if !d.answer {
            return Err(
                "這是邀請碼，不是回覆碼：請朋友貼你的邀請碼，再把他給的回覆碼貼回來".into(),
            );
        }
        let peer = net.peer.as_ref().ok_or("邀請碼還沒做好")?;
        net.friend = d.name.clone();
        peer.accept(d);
    } else {
        if d.answer {
            return Err("這是回覆碼：要加入別人的房間，請貼房主給你的邀請碼".into());
        }
        net.friend = d.name.clone();
        net.peer = Some(Peer::answer(d, net.name));
    }
    net.accepted = true;
    Ok(())
}

/// 自己的碼做好了就複製；按 V（測試時每一幀）貼上對方的碼。
fn codes(mut net: ResMut<Net>, keys: Res<ButtonInput<KeyCode>>) {
    if !net.copied
        && let Some(code) = net.peer.as_ref().and_then(|p| p.code())
    {
        let host = net.host;
        let ok = net.clip.copy(host, &code);
        net.copied = true;
        let who = if host { "邀請碼" } else { "回覆碼" };
        let next = if host {
            "請朋友在他的視窗按 V"
        } else {
            "回到房主的視窗按 V"
        };
        if !ok {
            println!("{}：{who}做好了，可是剪貼簿打不開", net.name);
        } else if matches!(net.clip, Clip::Board(_)) {
            println!(
                "{}：{who}做好了（{} 字），已經複製到剪貼簿：{next}",
                net.name,
                code.len()
            );
        } else {
            println!("{}：{who}做好了（{} 字）", net.name, code.len());
        }
    }
    let wants = !net.accepted && (!net.host || net.copied);
    let auto = matches!(net.clip, Clip::Dir(_));
    if !wants || !(auto || keys.just_pressed(KeyCode::KeyV)) {
        return;
    }
    let host = net.host;
    let Some(text) = net.clip.paste(host) else {
        if !auto {
            println!("{}：剪貼簿是空的", net.name);
        }
        return;
    };
    match take_code(&mut net, &text) {
        Ok(()) => println!("{}：讀到 {} 的碼，開始連", net.name, net.friend),
        Err(e) if !auto => println!("{}：{e}", net.name),
        Err(_) => {}
    }
}

/// 收對方的訊息、送自己的位置（走 'u'：位置一直在送，掉一筆下一筆就補上了）。
fn talk(
    mut net: ResMut<Net>,
    me: Single<&Transform, (With<Me>, Without<Friend>)>,
    friend: Single<(&mut Transform, &mut Visibility), With<Friend>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(peer) = &net.peer else { return };
    let (mut tf, mut vis) = friend.into_inner();
    let mut gone = None;
    let mut open = net.open;
    let mut got = 0;
    for ev in peer.poll() {
        match ev {
            Ev::Open => open = true,
            Ev::Text(s) => {
                let Ok(m) = serde_json::from_str::<Value>(&s) else {
                    continue;
                };
                match m["t"].as_str() {
                    Some("pos") => {
                        let (Some(x), Some(z)) = (m["x"].as_f64(), m["z"].as_f64()) else {
                            continue;
                        };
                        tf.translation.x = x as f32;
                        tf.translation.z = z as f32;
                        *vis = Visibility::Visible;
                        got += 1;
                    }
                    Some("bye") => gone = Some("對方離開了".to_string()),
                    _ => {}
                }
            }
            Ev::Closed(why) => gone = Some(why),
        }
    }
    if open && !net.open {
        println!("{}：連上了", net.name);
    }
    net.open = open;
    net.got += got;
    if let Some(why) = gone {
        println!("{}：{why}", net.name);
        exit.write(AppExit::Success);
        return;
    }
    if open && let Some(peer) = &net.peer {
        let p = me.translation;
        peer.send(&json!({"t": "pos", "x": (p.x * 100.0).round() / 100.0, "z": (p.z * 100.0).round() / 100.0}).to_string(), true);
    }
}

/// 方向鍵移動；測試的時候自己繞圈。
fn walk(
    mut me: Single<&mut Transform, With<Me>>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    net: Res<Net>,
) {
    if matches!(net.clip, Clip::Dir(_)) {
        let (t, c) = (time.elapsed_secs(), if net.host { -1.5 } else { 1.5 });
        me.translation.x = c + t.cos();
        me.translation.z = t.sin();
        return;
    }
    let mut d = Vec3::ZERO;
    for (k, v) in [
        (KeyCode::ArrowLeft, Vec3::NEG_X),
        (KeyCode::ArrowRight, Vec3::X),
        (KeyCode::ArrowUp, Vec3::NEG_Z),
        (KeyCode::ArrowDown, Vec3::Z),
    ] {
        if keys.pressed(k) {
            d += v;
        }
    }
    me.translation += d.normalize_or_zero() * 4.0 * time.delta_secs();
}

/// 測試的時候：房主收到 30 次位置就截圖、跟客人說再見、結束。
fn shot(
    mut commands: Commands,
    net: Res<Net>,
    mut at: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(path) = std::env::var("MINI_SHOT") else {
        return;
    };
    if !net.host || net.got < 30 {
        return;
    }
    *at += 1;
    if *at == 1 {
        println!("{}：收到 {} 的位置 30 次了", net.name, net.friend);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
    // 先說再見，過一會兒才關：馬上關的話，連線的執行緒還沒把 bye 送出去就結束了
    if *at == 10
        && let Some(p) = &net.peer
    {
        p.send(r#"{"t":"bye"}"#, false);
    }
    if *at == 30 {
        exit.write(AppExit::Success);
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    net: Res<Net>,
) {
    let blue = Color::srgb(0.2, 0.4, 0.9);
    let orange = Color::srgb(0.95, 0.55, 0.15);
    let (mine, theirs) = if net.host {
        (blue, orange)
    } else {
        (orange, blue)
    };
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(12.0, 12.0))),
        MeshMaterial3d(mats.add(Color::srgb(0.3, 0.6, 0.3))),
    ));
    let start = if net.host { -1.5 } else { 1.5 };
    commands.spawn((
        Me,
        Mesh3d(cube.clone()),
        MeshMaterial3d(mats.add(mine)),
        Transform::from_xyz(start, 0.5, 0.0),
    ));
    commands.spawn((
        Friend,
        Mesh3d(cube),
        MeshMaterial3d(mats.add(theirs)),
        Transform::from_xyz(-start, 0.5, 0.0),
        Visibility::Hidden,
    ));
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(3.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 7.0, 7.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn main() {
    let host = std::env::args().nth(1).as_deref() != Some("guest");
    let test = std::env::var_os("MINI_SHOT").is_some() || std::env::var_os("MINI_DIR").is_some();
    let clip = if test {
        let d = std::env::var_os("MINI_DIR")
            .map_or_else(|| std::env::temp_dir().join("mini-rtc"), PathBuf::from);
        if host {
            let _ = std::fs::remove_dir_all(&d);
        }
        let _ = std::fs::create_dir_all(&d);
        Clip::Dir(d)
    } else {
        Clip::Board(None)
    };
    // 測試：房主自己開客人視窗（同一個程式、參數 guest），碼放同一個資料夾
    let child = match (&clip, host && std::env::var_os("MINI_SHOT").is_some()) {
        (Clip::Dir(d), true) => std::env::current_exe()
            .and_then(|exe| {
                Command::new(exe)
                    .arg("guest")
                    .env_remove("MINI_SHOT")
                    .env("MINI_DIR", d)
                    .stdout(Stdio::null())
                    .spawn()
            })
            .ok(),
        _ => None,
    };
    let name = if host { "小明" } else { "小華" };
    let net = Net {
        host,
        name,
        peer: host.then(|| Peer::offer(name)),
        clip,
        copied: false,
        accepted: false,
        friend: String::new(),
        open: false,
        got: 0,
        child,
    };
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: format!(
                    "迷你方塊世界：{}（{}）",
                    name,
                    if host { "房主" } else { "客人" }
                ),
                resolution: (640, 480).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        .insert_resource(net)
        .add_systems(Startup, setup)
        .add_systems(Update, (codes, walk, talk, shot).chain())
        .add_systems(Last, wait_child)
        .run();
}

/// 要結束的時候，等客人視窗自己關掉（最多 5 秒），不然就把它關掉。
fn wait_child(mut net: ResMut<Net>, mut exits: MessageReader<AppExit>) {
    if exits.read().next().is_none() {
        return;
    }
    let Some(mut c) = net.child.take() else {
        return;
    };
    for _ in 0..50 {
        if let Ok(Some(_)) = c.try_wait() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let _ = c.kill();
}
