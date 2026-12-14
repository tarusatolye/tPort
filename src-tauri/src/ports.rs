//! Dinleyen TCP portları, durdurma ve yeniden başlatma.
use crate::detect::{self, Kind};
use netstat2::{get_sockets_info, AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsString;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortDto {
    pub port: u16,
    pub pid: u32,
    pub name: String,
    pub label: String,
    pub kind: Kind,
    pub can_open: bool,
    pub can_stop: bool,
    pub can_restart: bool,
    /// Yeniden başlatma başarısız olduysa nedeni ve çıktısı.
    pub error: Option<String>,
    pub output: Option<String>,
}

/// port → pid (IPv4 ve IPv6 birleşik).
pub fn listening() -> Result<BTreeMap<u16, u32>, String> {
    let soketler = get_sockets_info(AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6, ProtocolFlags::TCP)
        .map_err(|e| e.to_string())?;
    let mut out = BTreeMap::new();
    for s in soketler {
        if let ProtocolSocketInfo::Tcp(t) = s.protocol_socket_info {
            if t.state == TcpState::Listen {
                if let Some(pid) = s.associated_pids.first() {
                    out.entry(t.local_port).or_insert(*pid);
                }
            }
        }
    }
    Ok(out)
}

pub fn processes() -> System {
    let mut sys = System::new();
    refresh(&mut sys);
    sys
}

pub fn refresh(sys: &mut System) {
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_cmd(UpdateKind::OnlyIfNotSet)
            .with_cwd(UpdateKind::OnlyIfNotSet)
            .with_exe(UpdateKind::OnlyIfNotSet)
            .with_environ(UpdateKind::OnlyIfNotSet),
    );
}

fn joined(p: &Process) -> String {
    p.cmd().iter().map(|a| a.to_string_lossy()).collect::<Vec<_>>().join(" ")
}

fn describe(port: u16, pid: u32, sys: &System) -> PortDto {
    let proc_ = sys.process(Pid::from_u32(pid));
    let pname = proc_.map(|p| p.name().to_string_lossy().into_owned()).unwrap_or_default();
    let folder = proc_.and_then(|p| p.cwd()).and_then(detect::project_name);
    let cmd = proc_.map(joined).unwrap_or_default();
    let (mut kind, label) = detect::classify(pid, &pname, &cmd, folder.is_some());
    // Okunamayan süreç (yetki yok) dokunulmaz sayılır; yönetici istemeyiz.
    let readable = proc_.is_some_and(|p| p.exe().is_some());
    if !readable && kind == Kind::Other {
        kind = Kind::System;
    }
    let own = pid == std::process::id();
    let can_stop = readable && kind != Kind::System && !own;
    let name = match (kind, folder) {
        (Kind::Dev, Some(f)) => f,
        _ if pname.is_empty() => "?".into(),
        _ => pname.strip_suffix(".exe").unwrap_or(&pname).to_string(),
    };
    PortDto {
        port,
        pid,
        name,
        label,
        kind,
        can_open: kind == Kind::Dev || (kind == Kind::Other && can_stop),
        can_stop,
        can_restart: can_stop && proc_.is_some_and(|p| !p.cmd().is_empty() && p.cwd().is_some()),
        error: None,
        output: None,
    }
}

pub fn list(sys: &mut System) -> Result<Vec<PortDto>, String> {
    refresh(sys);
    Ok(listening()?.into_iter().map(|(port, pid)| describe(port, pid, sys)).collect())
}

/// Durdurulacak süreç hâlâ o portu dinliyor mu ve durdurulabilir mi? (Eski listeye güvenilmez.)
fn verify(sys: &mut System, port: u16, pid: u32) -> Result<PortDto, String> {
    refresh(sys);
    if listening()?.get(&port) != Some(&pid) {
        return Err("changed".into());
    }
    let dto = describe(port, pid, sys);
    if !dto.can_stop {
        return Err("protected".into());
    }
    Ok(dto)
}

/// `root` ve bütün alt süreçleri.
fn tree(sys: &System, root: Pid) -> Vec<Pid> {
    let mut children: HashMap<Pid, Vec<Pid>> = HashMap::new();
    for (pid, p) in sys.processes() {
        if let Some(parent) = p.parent() {
            // Windows'ta ölen üst sürecin kimliği yeniden kullanılabilir: çocuk üstünden yaşlı olamaz.
            if sys.process(parent).is_some_and(|u| u.start_time() <= p.start_time()) {
                children.entry(parent).or_default().push(*pid);
            }
        }
    }
    let mut out = vec![root];
    let mut seen: HashSet<Pid> = out.iter().copied().collect();
    let mut i = 0;
    while i < out.len() {
        for c in children.get(&out[i]).into_iter().flatten() {
            if seen.insert(*c) {
                out.push(*c);
            }
        }
        i += 1;
    }
    out
}

fn kill_tree(sys: &mut System, root: Pid, port: u16) -> Result<(), String> {
    let hedef = tree(sys, root);
    for pid in hedef.iter().rev() {
        if pid.as_u32() != std::process::id() {
            if let Some(p) = sys.process(*pid) {
                p.kill();
            }
        }
    }
    let basla = Instant::now();
    while listening()?.contains_key(&port) {
        if basla.elapsed() > Duration::from_secs(5) {
            return Err("still-running".into());
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    Ok(())
}

pub fn stop(sys: &mut System, port: u16, pid: u32) -> Result<(), String> {
    verify(sys, port, pid)?;
    kill_tree(sys, Pid::from_u32(pid), port)
}

const SHELLS: &[&str] = &["cmd", "sh", "bash", "zsh", "dash"];
const LAUNCHERS: &[&str] = &["node", "python", "python3", "pythonw", "npm", "pnpm", "yarn", "bun", "deno", "ruby", "cargo"];

/// «npm run dev» gibi başlatıcıyı bulur: aynı klasördeki üst süreçlerden kabuk olmayanların en üsttekisi.
/// `cmd /c`, `sh -c` sarmalayıcılarının içinden geçilir; kullanıcının açık kabuğunda durulur.
fn launch_root(sys: &System, pid: Pid) -> Pid {
    let Some(start) = sys.process(pid) else { return pid };
    let cwd = start.cwd().map(PathBuf::from);
    let (mut best, mut cur) = (pid, start);
    for _ in 0..6 {
        let Some(up) = cur.parent().and_then(|p| sys.process(p)) else { break };
        if up.start_time() > cur.start_time() || up.cwd().map(PathBuf::from) != cwd {
            break;
        }
        let ad = detect::stem(&up.name().to_string_lossy());
        if SHELLS.contains(&ad.as_str()) {
            if !up.cmd().iter().any(|a| a.eq_ignore_ascii_case("/c") || a == "-c") {
                break;
            }
        } else if LAUNCHERS.contains(&ad.as_str()) {
            best = up.pid();
        } else {
            break;
        }
        cur = up;
    }
    best
}

#[derive(Debug, Clone)]
pub struct Launch {
    program: PathBuf,
    args: Vec<OsString>,
    cwd: PathBuf,
    env: Vec<(String, String)>,
}

fn launch_of(p: &Process) -> Option<Launch> {
    let cmd = p.cmd();
    let cwd = p.cwd()?.to_path_buf();
    let env = p
        .environ()
        .iter()
        .filter_map(|e| e.to_str().and_then(|s| s.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())))
        .filter(|(k, _)| !k.is_empty())
        .collect();
    let first = cmd.first()?.to_string_lossy().into_owned();
    // macOS'ta npm süreç adını «npm run dev» yapar; bu satır kabuğa verilir.
    let (program, args) = if cfg!(not(windows)) && cmd.len() == 1 && first.contains(' ') {
        (PathBuf::from("/bin/sh"), vec!["-c".into(), first.into()])
    } else {
        (p.exe()?.to_path_buf(), cmd[1..].to_vec())
    };
    Some(Launch { program, args, cwd, env })
}

fn tail(path: &PathBuf) -> String {
    let mut s = Vec::new();
    if let Ok(mut f) = fs::File::open(path) {
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        let _ = f.seek(SeekFrom::Start(len.saturating_sub(8 * 1024)));
        let _ = f.read_to_end(&mut s);
    }
    String::from_utf8_lossy(&s).trim().to_string()
}

#[derive(Debug, Clone)]
pub struct Failure {
    pub dto: PortDto,
    launch: Launch,
}

/// Süreç ağacını kapatıp aynı komutla yeniden açar; port açılana kadar (en çok 20 sn) bekler.
/// Başlatılamazsa nedeni ve çıktısı `Failure` içinde döner.
pub fn restart(port: u16, pid: u32, log_dir: &std::path::Path) -> Result<Result<(), Failure>, String> {
    let mut sys = processes();
    let dto = verify(&mut sys, port, pid)?;
    let root = launch_root(&sys, Pid::from_u32(pid));
    let launch = sys.process(root).and_then(launch_of).ok_or("no-command")?;
    kill_tree(&mut sys, root, port)?;
    Ok(start(dto, launch, log_dir))
}

fn fail(mut dto: PortDto, launch: Launch, error: &str, log: &PathBuf) -> Failure {
    dto.error = Some(error.into());
    dto.output = Some(tail(log));
    dto.can_open = false;
    dto.can_stop = false;
    dto.can_restart = true;
    Failure { dto, launch }
}

fn start(dto: PortDto, l: Launch, log_dir: &std::path::Path) -> Result<(), Failure> {
    let log = log_dir.join(format!("{}.log", dto.port));
    let port = dto.port;
    let out = fs::create_dir_all(log_dir).and_then(|_| fs::File::create(&log));
    let Ok(out) = out else { return Err(fail(dto, l, "start-failed", &log)) };
    let mut c = Command::new(&l.program);
    c.args(&l.args).current_dir(&l.cwd).stdin(Stdio::null());
    c.stdout(out.try_clone().map(Stdio::from).unwrap_or_else(|_| Stdio::null())).stderr(Stdio::from(out));
    if !l.env.is_empty() {
        c.env_clear().envs(l.env.iter().map(|(k, v)| (k, v)));
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0);
    }
    let mut child = match c.spawn() {
        Ok(c) => c,
        Err(e) => {
            let _ = fs::write(&log, e.to_string());
            return Err(fail(dto, l, "start-failed", &log));
        }
    };
    let basla = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(300));
        if listening().is_ok_and(|m| m.contains_key(&port)) {
            // Süreç bitince sistemde artık kalmasın.
            std::thread::spawn(move || child.wait());
            return Ok(());
        }
        if matches!(child.try_wait(), Ok(Some(_))) {
            return Err(fail(dto, l, "exited", &log));
        }
        if basla.elapsed() > Duration::from_secs(20) {
            std::thread::spawn(move || child.wait());
            return Err(fail(dto, l, "no-port", &log));
        }
    }
}

impl Failure {
    /// Kapanmış sunucuyu aynı komutla bir daha dener.
    pub fn retry(&self, log_dir: &std::path::Path) -> Result<(), Failure> {
        let mut dto = self.dto.clone();
        dto.error = None;
        dto.output = None;
        start(dto, self.launch.clone(), log_dir)
    }
}
