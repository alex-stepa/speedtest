use std::io::Read;
use std::time::{Duration, Instant};

use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
use tray_icon::TrayIconBuilder;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use ureq::SendBody;

const BASE: &str = "https://speed.cloudflare.com";
const DOWN_BYTES: u64 = 50_000_000; // Cloudflare returns 403 for 100 MB
const UP_BYTES: u64 = 100_000_000;
/// Max time spent per direction, so slow links finish in about 20 s total.
const CAP: Duration = Duration::from_secs(10);

/// Upload body: zeros until UP_BYTES or CAP, whichever comes first.
struct Zeros {
    start: Instant,
    sent: u64,
}

impl Read for Zeros {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.start.elapsed() >= CAP || self.sent >= UP_BYTES {
            return Ok(0);
        }
        let k = buf.len().min((UP_BYTES - self.sent) as usize);
        buf[..k].fill(0);
        self.sent += k as u64;
        Ok(k)
    }
}

struct Stats {
    down: f64,
    up: f64,
    ping: Duration,
}

enum UserEvent {
    Menu(MenuEvent),
    Done(Result<Stats, String>),
}

fn mbps(bytes: u64, d: Duration) -> f64 {
    bytes as f64 * 8.0 / d.as_secs_f64() / 1_000_000.0
}

fn median(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

// ponytail: one stream per direction, no warm-up; under-reports on >1 Gbps links, add parallel connections if that matters
/// `report` gets one finished result line per phase, as soon as it's measured.
fn run_test(report: impl Fn(String)) -> Result<Stats, ureq::Error> {
    let mut pings = Vec::new();
    for _ in 0..5 {
        let t = Instant::now();
        ureq::get(format!("{BASE}/__down?bytes=0")).call()?;
        pings.push(t.elapsed());
    }
    let ping = median(pings);
    report(format!("Ping:     {} ms", ping.as_millis()));

    let t = Instant::now();
    let mut body = ureq::get(format!("{BASE}/__down?bytes={DOWN_BYTES}"))
        .call()?
        .into_body();
    let mut reader = body.as_reader();
    let mut buf = [0u8; 64 * 1024];
    let mut n = 0u64;
    while t.elapsed() < CAP {
        match reader.read(&mut buf)? {
            0 => break,
            k => n += k as u64,
        }
    }
    let down = mbps(n, t.elapsed());
    report(format!("Download: {down:.1} Mbps"));

    let mut zeros = Zeros {
        start: Instant::now(),
        sent: 0,
    };
    ureq::post(format!("{BASE}/__up"))
        .send(SendBody::from_reader(&mut zeros))?
        .into_body()
        .as_reader()
        .read_to_end(&mut Vec::new())?;
    let up = mbps(zeros.sent, zeros.start.elapsed());
    report(format!("Upload:   {up:.1} Mbps"));

    Ok(Stats { down, up, ping })
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        None => cli(),
        Some("menubar") => menubar(),
        Some(_) => {
            eprintln!(
                "usage: speedtest            run test in terminal\n       speedtest menubar    run as menubar app"
            );
            std::process::exit(2);
        }
    }
}

fn cli() {
    eprintln!("Testing against speed.cloudflare.com (~20 s)…");
    if let Err(e) = run_test(|line| println!("{line}")) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn menubar() {
    let mut event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    event_loop.set_activation_policy(ActivationPolicy::Accessory);

    let proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e| {
        let _ = proxy.send_event(UserEvent::Menu(e));
    })));

    let run = MenuItem::new("Run test", true, None);
    let down = MenuItem::new("Download: — Mbps", false, None);
    let up = MenuItem::new("Upload: — Mbps", false, None);
    let ping = MenuItem::new("Ping: — ms", false, None);
    let menu = Menu::new();
    menu.append_items(&[
        &run,
        &PredefinedMenuItem::separator(),
        &down,
        &up,
        &ping,
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::quit(None),
    ])
    .expect("build menu");

    let proxy = event_loop.create_proxy();
    let mut tray = None;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            // tray must be created after the event loop starts on macOS
            Event::NewEvents(StartCause::Init) => {
                tray = Some(
                    TrayIconBuilder::new()
                        .with_menu(Box::new(menu.clone()))
                        .with_title("⇅")
                        .build()
                        .expect("build tray"),
                );
            }
            Event::UserEvent(UserEvent::Menu(e)) if e.id == run.id() => {
                run.set_enabled(false);
                tray.as_ref().unwrap().set_title(Some("…"));
                let proxy = proxy.clone();
                std::thread::spawn(move || {
                    let _ = proxy
                        .send_event(UserEvent::Done(run_test(|_| {}).map_err(|e| e.to_string())));
                });
            }
            Event::UserEvent(UserEvent::Done(res)) => {
                run.set_enabled(true);
                let title = match res {
                    Ok(s) => {
                        down.set_text(format!("Download: {:.0} Mbps", s.down));
                        up.set_text(format!("Upload: {:.0} Mbps", s.up));
                        ping.set_text(format!("Ping: {} ms", s.ping.as_millis()));
                        format!("↓{:.0} ↑{:.0}", s.down, s.up)
                    }
                    Err(e) => {
                        down.set_text(format!("Error: {e}"));
                        up.set_text("Upload: — Mbps");
                        ping.set_text("Ping: — ms");
                        "⚠".into()
                    }
                };
                tray.as_ref().unwrap().set_title(Some(title));
            }
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers() {
        assert_eq!(mbps(1_000_000, Duration::from_secs(1)), 8.0);
        let ms = Duration::from_millis;
        assert_eq!(median(vec![ms(30), ms(10), ms(20), ms(90), ms(15)]), ms(20));
    }

    #[test]
    #[ignore = "hits the network; run with --ignored"]
    fn live() {
        let s = run_test(|_| {}).unwrap();
        println!("down {:.0} up {:.0} ping {:?}", s.down, s.up, s.ping);
        assert!(s.down > 0.0 && s.up > 0.0);
    }
}
