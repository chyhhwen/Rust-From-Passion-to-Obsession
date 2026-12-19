//! Day 24 題 2 參考解答
//!
//! 執行：cargo run --example q2
//!
//! 一條真的 WebRTC 連線：在同一個程式裡開房主和客人兩條連線，用互傳碼接起來。
//!
//! 每條連線一條執行緒、一個 UDP 埠；遊戲那邊只透過 `Peer` 的 `send` / `poll` 跟它說話，
//! 所以執行緒裡的 str0m 不會卡住畫面。

#[allow(dead_code)]
#[path = "q1.rs"]
mod q1;

use std::collections::VecDeque;
use std::net::{Ipv4Addr, UdpSocket};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

pub use q1::{Cand, Desc, pack, unpack};
use str0m::channel::{ChannelConfig, ChannelId, Reliability};
use str0m::crypto::Fingerprint;
use str0m::net::{Protocol, Receive};
use str0m::{Candidate, Event, IceConnectionState, IceCreds, Input, Output, Rtc};

/// 對方沒說可以收多大，str0m 就照 64 KB 算：比這大的訊息送不出去。
pub const MAX_MSG: usize = 64 * 1024;

pub enum Ev {
    /// 'r' 通道開了：可以說話了
    Open,
    Text(String),
    /// 連線斷了（或一直連不上），原因是給人看的
    Closed(String),
}

enum Cmd {
    Remote(Desc),
    Send(bool, String),
}

/// 一條連線。丟掉它，執行緒收不到指令就會關掉連線。
pub struct Peer {
    cmd: mpsc::Sender<Cmd>,
    // Receiver 不能同時給兩條執行緒用（不是 Sync），Bevy 的資源卻要 Sync：包一層 Mutex
    ev: Mutex<mpsc::Receiver<Ev>>,
    code: Arc<Mutex<Option<String>>>,
}

impl Peer {
    /// 房主：開一張邀請碼。
    pub fn offer(name: &str) -> Peer {
        Peer::start(None, name)
    }

    /// 客人：拿房主的邀請碼，做一張回覆碼。
    pub fn answer(offer: Desc, name: &str) -> Peer {
        Peer::start(Some(offer), name)
    }

    fn start(remote: Option<Desc>, name: &str) -> Peer {
        let (ctx, crx) = mpsc::channel();
        let (etx, erx) = mpsc::channel();
        let code = Arc::new(Mutex::new(None));
        let (c2, name) = (code.clone(), name.to_string());
        std::thread::spawn(move || {
            if let Err(e) = run(remote, name, crx, &etx, &c2) {
                let _ = etx.send(Ev::Closed(e));
            }
        });
        Peer {
            cmd: ctx,
            ev: Mutex::new(erx),
            code,
        }
    }

    /// 自己這邊的互傳碼：None = 還沒做好。
    pub fn code(&self) -> Option<String> {
        self.code.lock().unwrap().clone()
    }

    /// 房主：貼上客人的回覆碼。
    pub fn accept(&self, answer: Desc) {
        let _ = self.cmd.send(Cmd::Remote(answer));
    }

    /// `fast` 走 'u'（掉了就算了，像位置），其他走 'r'（一定到、照順序）。
    pub fn send(&self, text: &str, fast: bool) {
        let _ = self.cmd.send(Cmd::Send(fast, text.to_string()));
    }

    pub fn poll(&self) -> Vec<Ev> {
        self.ev.lock().unwrap().try_iter().collect()
    }
}

/// 拿到對方的碼之後：告訴 str0m 對方的帳密和指紋，開始加密握手，開兩條通道，加上對方的位址。
/// 房主管 ICE（controlling），握手時當伺服器（passive）；客人當主動那邊。
fn connect(rtc: &mut Rtc, d: &Desc, we_offer: bool) -> (ChannelId, ChannelId) {
    let mut api = rtc.direct_api();
    api.set_remote_ice_credentials(IceCreds {
        ufrag: d.ufrag.clone(),
        pass: d.pwd.clone(),
    });
    api.set_remote_fingerprint(Fingerprint {
        hash_func: "sha-256".into(),
        bytes: d.fp.to_vec(),
    });
    api.set_ice_controlling(we_offer);
    let active = !we_offer;
    api.start_dtls(active).unwrap();
    api.start_sctp(active);
    // negotiated：兩邊事先講好通道編號，就不用再多一來一回
    let r = api.create_data_channel(ChannelConfig {
        label: "r".into(),
        negotiated: Some(0),
        ..Default::default()
    });
    let u = api.create_data_channel(ChannelConfig {
        label: "u".into(),
        negotiated: Some(1),
        ordered: false,
        reliability: Reliability::MaxRetransmits { retransmits: 0 },
        ..Default::default()
    });
    for (i, c) in d.cands.iter().enumerate() {
        // SDP 的一行候選：編號、元件 1、udp、優先順序、位址、埠、種類
        let sdp = format!(
            "candidate:{} 1 udp {} {} {} typ host",
            i + 1,
            2_130_706_431 - i as u32,
            c.addr,
            c.port
        );
        rtc.add_remote_candidate(Candidate::from_sdp_string(&sdp).unwrap());
    }
    (r, u)
}

fn run(
    mut remote: Option<Desc>,
    name: String,
    cmd: mpsc::Receiver<Cmd>,
    ev: &mpsc::Sender<Ev>,
    code: &Mutex<Option<String>>,
) -> Result<(), String> {
    let we_offer = remote.is_none();
    // 這一題只在同一台電腦連：127.0.0.1。區網要用網卡的位址，網際網路還要問 STUN（看 voxel-Bevy）
    let sock = UdpSocket::bind("127.0.0.1:0").map_err(|e| format!("開不了網路埠：{e}"))?;
    let host = sock.local_addr().map_err(|e| e.to_string())?;
    let mut rtc = Rtc::new(Instant::now());
    rtc.add_local_candidate(Candidate::host(host, "udp").map_err(|e| e.to_string())?);
    let creds = rtc.direct_api().local_ice_credentials();
    let fp = rtc.direct_api().local_dtls_fingerprint().bytes.clone();
    let mine = Desc {
        answer: !we_offer,
        ufrag: creds.ufrag,
        pwd: creds.pass,
        fp: fp.try_into().map_err(|_| "指紋長度不對".to_string())?,
        cands: vec![Cand {
            addr: Ipv4Addr::LOCALHOST,
            port: host.port(),
        }],
        name,
    };
    *code.lock().unwrap() = Some(pack(&mine));

    let mut chans: Option<(ChannelId, ChannelId)> = None;
    let mut queue: VecDeque<(bool, String)> = VecDeque::new();
    let mut open = false;
    let mut started = None;
    let mut buf = vec![0u8; 2000];
    loop {
        // 遊戲那邊說的話
        loop {
            match cmd.try_recv() {
                Ok(Cmd::Remote(d)) if we_offer && remote.is_none() => remote = Some(d),
                Ok(Cmd::Remote(_)) => {}
                Ok(Cmd::Send(fast, s)) if open && s.len() <= MAX_MSG => queue.push_back((fast, s)),
                Ok(Cmd::Send(..)) => {} // 還沒連上或太大：丟掉
                Err(mpsc::TryRecvError::Disconnected) => {
                    rtc.disconnect();
                    return Ok(());
                }
                Err(mpsc::TryRecvError::Empty) => break,
            }
        }
        if chans.is_none()
            && let Some(d) = &remote
        {
            chans = Some(connect(&mut rtc, d, we_offer));
            started = Some(Instant::now());
        }
        if !open && started.is_some_and(|t: Instant| t.elapsed() > Duration::from_secs(10)) {
            return Err("連不上對方".into());
        }
        // 排著的訊息，能送多少送多少
        while let (Some((fast, s)), Some((r, u))) = (queue.front(), chans) {
            let Some(mut ch) = rtc.channel(if *fast { u } else { r }) else {
                break;
            };
            if !matches!(ch.write(false, s.as_bytes()), Ok(true)) {
                break;
            }
            queue.pop_front();
        }
        // str0m 想送的封包、發生的事、下次要叫它的時間
        let timeout = loop {
            match rtc.poll_output().map_err(|e| format!("連線出錯：{e}"))? {
                Output::Transmit(t) => {
                    let _ = sock.send_to(&t.contents, t.destination);
                }
                Output::Timeout(t) => break t,
                Output::Event(Event::ChannelOpen(id, _)) if chans.is_some_and(|(r, _)| r == id) => {
                    open = true;
                    let _ = ev.send(Ev::Open);
                }
                Output::Event(Event::ChannelData(d)) => {
                    let _ = ev.send(Ev::Text(String::from_utf8_lossy(&d.data).into_owned()));
                }
                Output::Event(Event::ChannelClose(id)) if chans.is_some_and(|(r, _)| r == id) => {
                    return Err("對方離開了".into());
                }
                Output::Event(Event::IceConnectionStateChange(
                    IceConnectionState::Disconnected,
                )) if open => {
                    return Err("網路斷了".into());
                }
                Output::Event(_) => {}
            }
        };
        if !rtc.is_alive() {
            return Err("連線結束了".into());
        }
        // 等封包，最多等到 str0m 說的時間（也不超過 10 ms，才看得到遊戲的新指令）
        let wait = timeout.saturating_duration_since(Instant::now());
        let wait = wait.clamp(Duration::from_millis(1), Duration::from_millis(10));
        sock.set_read_timeout(Some(wait))
            .map_err(|e| e.to_string())?;
        let input = match sock.recv_from(&mut buf) {
            Ok((n, source)) => {
                let Ok(contents) = buf[..n].try_into() else {
                    continue;
                };
                Input::Receive(
                    Instant::now(),
                    Receive {
                        proto: Protocol::Udp,
                        source,
                        destination: host,
                        contents,
                    },
                )
            }
            Err(_) => Input::Timeout(Instant::now()),
        };
        if rtc.accepts(&input) {
            rtc.handle_input(input)
                .map_err(|e| format!("連線出錯：{e}"))?;
        }
    }
}

/// 等某一邊出現一個事件，最多等 `secs` 秒。
pub fn wait(p: &Peer, secs: u64, want: impl Fn(&Ev) -> bool) -> Option<Ev> {
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(secs) {
        if let Some(e) = p.poll().into_iter().find(&want) {
            return Some(e);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    None
}

fn code_of(p: &Peer) -> String {
    loop {
        if let Some(c) = p.code() {
            return c;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn text(e: Option<Ev>) -> String {
    match e {
        Some(Ev::Text(s)) => s,
        Some(Ev::Closed(why)) => format!("（斷了：{why}）"),
        Some(Ev::Open) => "（通道開了）".into(),
        None => "（什麼都沒收到）".into(),
    }
}

#[allow(dead_code)]
fn main() {
    let t0 = Instant::now();
    let host = Peer::offer("小明");
    let invite = code_of(&host);
    println!("小明的邀請碼：{} 字", invite.len());

    // 小華貼上邀請碼（真的遊戲裡是從聊天軟體複製過來）
    let offer = unpack(&invite).unwrap();
    println!(
        "小華讀到邀請碼：是 {} 開的房間，要連 {} 個位址",
        offer.name,
        offer.cands.len()
    );
    let guest = Peer::answer(offer, "小華");
    let reply = unpack(&code_of(&guest)).unwrap();
    println!(
        "小明讀到回覆碼：是 {} 回的，answer = {}",
        reply.name, reply.answer
    );
    host.accept(reply);

    let a = wait(&host, 10, |e| matches!(e, Ev::Open)).is_some();
    let b = wait(&guest, 10, |e| matches!(e, Ev::Open)).is_some();
    println!("通道開了：小明 {a}、小華 {b}");
    let ms = t0.elapsed().as_millis();
    println!(
        "從開房間到連上：{} 秒內",
        if ms < 1000 { 1 } else { ms.div_ceil(1000) }
    );

    host.send("哈囉", false);
    println!(
        "小華收到：{}",
        text(wait(&guest, 3, |e| matches!(e, Ev::Text(_))))
    );
    guest.send("你好", false);
    println!(
        "小明收到：{}",
        text(wait(&host, 3, |e| matches!(e, Ev::Text(_))))
    );

    host.send(r#"{"t":"pos","x":1.5}"#, true);
    println!(
        "走 'u' 的位置：{}",
        text(wait(&guest, 3, |e| matches!(e, Ev::Text(_))))
    );

    let big = "a".repeat(70_000);
    host.send(&big, false);
    let got = wait(&guest, 1, |e| matches!(e, Ev::Text(_)));
    println!("送 {} bytes：{}", big.len(), text(got));
    host.send("還在嗎", false);
    println!(
        "再送一則短的：{}",
        text(wait(&guest, 3, |e| matches!(e, Ev::Text(_))))
    );

    // 好好說再見：對方馬上就知道
    guest.send("bye", false);
    println!(
        "小華按離開，小明收到：{}",
        text(wait(&host, 3, |e| matches!(e, Ev::Text(_))))
    );
    // 直接關掉：對方只能等 ICE 一直收不到回應
    drop(guest);
    let t = Instant::now();
    let why = text(wait(&host, 90, |e| matches!(e, Ev::Closed(_))));
    println!(
        "小華直接關掉遊戲，小明 {} 秒後才看到：{why}",
        t.elapsed().as_secs_f32().round()
    );
}
