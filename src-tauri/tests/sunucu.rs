//! Gerçek süreçle uçtan uca: yalnız testin kendi açtığı node sunucusuna dokunur.
use port_yoneticisi_lib::ports;
use std::net::TcpListener;
use std::process::{Child, Command};
use std::time::Duration;

fn bos_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

/// `tek` verilirse sunucu yalnız ilk açılışta çalışır; ikincisinde hata yazıp çıkar.
fn sunucu(port: u16, tek: bool) -> (Child, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("tport-sunucu-{port}"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("package.json"), "{}").unwrap();
    let js = "const fs=require('fs');if(process.argv[3]==='tek'){if(fs.existsSync('isaret')){console.error('bozuk ayar');process.exit(1)}fs.writeFileSync('isaret','')}require('net').createServer().listen(+process.argv[2],'127.0.0.1')";
    std::fs::write(dir.join("s.js"), js).unwrap();
    let child = Command::new("node").args(["s.js", &port.to_string(), if tek { "tek" } else { "-" }]).current_dir(&dir).spawn().unwrap();
    for _ in 0..50 {
        if ports::listening().unwrap().contains_key(&port) {
            return (child, dir);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("sunucu açılmadı");
}

#[test]
fn listele_yeniden_baslat_durdur() {
    let port = bos_port();
    let (mut child, dir) = sunucu(port, false);
    let mut sys = ports::processes();
    let liste = ports::list(&mut sys).unwrap();
    let satir = liste.iter().find(|p| p.port == port).expect("listede yok");
    assert_eq!(satir.pid, child.id());
    assert_eq!(satir.label, "Node");
    assert_eq!(satir.name, dir.file_name().unwrap().to_string_lossy());
    assert!(satir.can_stop && satir.can_restart);

    assert_eq!(ports::stop(&mut sys, port, satir.pid + 1).unwrap_err(), "changed");

    ports::restart(port, child.id(), &dir.join("log")).unwrap().expect("yeniden başlamadı");
    child.wait().unwrap();
    let yeni = ports::listening().unwrap()[&port];
    assert_ne!(yeni, child.id());

    ports::stop(&mut sys, port, yeni).unwrap();
    assert!(!ports::listening().unwrap().contains_key(&port));
}

#[test]
fn basarisiz_yeniden_baslatma_ciktiyi_verir() {
    let port = bos_port();
    let (mut child, dir) = sunucu(port, true);
    let hata = ports::restart(port, child.id(), &dir.join("log")).unwrap().expect_err("başlamamalıydı");
    child.wait().unwrap();
    assert_eq!(hata.dto.error.as_deref(), Some("exited"));
    assert!(hata.dto.output.as_deref().unwrap().contains("bozuk ayar"));
    std::fs::remove_file(dir.join("isaret")).unwrap();
    hata.retry(&dir.join("log")).expect("ikinci deneme başlamalıydı");
    let pid = ports::listening().unwrap()[&port];
    ports::stop(&mut ports::processes(), port, pid).unwrap();
}
