//! Sürecin ne olduğu: çatı etiketi, grup ve proje adı. Yalnız metinden karar verir (test edilir).
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Geliştirme sunucusu: açılır, durdurulur, yeniden başlatılır.
    Dev,
    Database,
    Other,
    /// İşletim sistemi süreci: durdurulmaz.
    System,
}

const SYSTEM: &[&str] = &[
    "system", "idle", "svchost", "lsass", "services", "wininit", "winlogon", "csrss", "smss", "spoolsv",
    "launchd", "controlcenter", "rapportd", "mdnsresponder", "sharingd", "identityservicesd",
];

const DATABASES: &[(&str, &str)] = &[
    ("postgres", "PostgreSQL"), ("mysqld", "MySQL"), ("mariadbd", "MariaDB"), ("redis-server", "Redis"),
    ("mongod", "MongoDB"), ("memcached", "Memcached"), ("sqlservr", "SQL Server"),
];

// Komut satırında aranan parça → etiket. Sıra önemli: özel olan önce.
const FRAMEWORKS: &[(&str, &str)] = &[
    ("next", "Next.js"), ("nuxt", "Nuxt"), ("astro", "Astro"), ("vite", "Vite"), ("webpack", "Webpack"),
    ("react-scripts", "React"), ("ng serve", "Angular"), ("manage.py", "Django"), ("uvicorn", "Uvicorn"),
    ("gunicorn", "Gunicorn"), ("flask", "Flask"), ("http.server", "Python"), ("rails", "Rails"), ("puma", "Rails"),
];

const RUNTIMES: &[(&str, &str)] = &[
    ("node", "Node"), ("python", "Python"), ("pythonw", "Python"), ("python3", "Python"), ("deno", "Deno"),
    ("bun", "Bun"), ("ruby", "Ruby"), ("php", "PHP"), ("java", "Java"), ("dotnet", ".NET"), ("caddy", "Caddy"),
    ("nginx", "nginx"), ("hugo", "Hugo"),
];

/// «C:\…\node.exe» → «node»
pub fn stem(name: &str) -> String {
    let n = name.to_ascii_lowercase();
    n.strip_suffix(".exe").unwrap_or(&n).to_string()
}

/// Parça komutta tek başına bir sözcük mü? («context» içindeki «next» sayılmaz.)
fn has_word(cmd: &str, word: &str) -> bool {
    let ayrac = |c: char| !c.is_ascii_alphanumeric();
    cmd.match_indices(word).any(|(i, _)| {
        cmd[..i].chars().next_back().is_none_or(ayrac) && cmd[i + word.len()..].chars().next().is_none_or(ayrac)
    })
}

/// (grup, etiket). `project`: çalışma klasöründe proje dosyası bulundu mu.
pub fn classify(pid: u32, name: &str, cmd: &str, project: bool) -> (Kind, String) {
    let n = stem(name);
    if pid <= 4 || SYSTEM.contains(&n.as_str()) {
        return (Kind::System, String::new());
    }
    if let Some((_, label)) = DATABASES.iter().find(|(p, _)| n == *p) {
        return (Kind::Database, (*label).into());
    }
    let runtime = RUNTIMES.iter().find(|(p, _)| n == *p || (n.starts_with("python3.") && *p == "python"));
    let lower = cmd.to_ascii_lowercase();
    if runtime.is_some() || project {
        if let Some((_, label)) = FRAMEWORKS.iter().find(|(p, _)| has_word(&lower, p)) {
            return (Kind::Dev, (*label).into());
        }
    }
    match runtime {
        Some((_, label)) => (Kind::Dev, (*label).into()),
        None if project => (Kind::Dev, String::new()),
        None => (Kind::Other, String::new()),
    }
}

const MARKERS: &[&str] = &["package.json", "manage.py", "Cargo.toml", "pyproject.toml", "go.mod", "Gemfile", "composer.json", ".git"];

/// Çalışma klasöründen yukarı doğru ilk proje klasörünün adı (en çok 4 basamak).
pub fn project_name(cwd: &Path) -> Option<String> {
    cwd.ancestors()
        .take(4)
        .find(|d| MARKERS.iter().any(|m| d.join(m).exists()))
        .and_then(|d| d.file_name())
        .map(|n| n.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frameworks_and_groups() {
        assert_eq!(classify(100, "node.exe", "node C:\\a\\node_modules\\next\\dist\\bin\\next dev", true), (Kind::Dev, "Next.js".into()));
        assert_eq!(classify(100, "node", "node /a/node_modules/.bin/vite", true), (Kind::Dev, "Vite".into()));
        assert_eq!(classify(100, "python.exe", "python manage.py runserver", true), (Kind::Dev, "Django".into()));
        assert_eq!(classify(100, "node.exe", "node context-server.js", false), (Kind::Dev, "Node".into()));
        assert_eq!(classify(100, "postgres.exe", "", false), (Kind::Database, "PostgreSQL".into()));
        assert_eq!(classify(4, "System", "", false).0, Kind::System);
        assert_eq!(classify(900, "svchost.exe", "", false).0, Kind::System);
        assert_eq!(classify(100, "Spotify.exe", "", false).0, Kind::Other);
    }

    #[test]
    fn project_folder_found_upwards() {
        let kok = std::env::temp_dir().join(format!("tport-test-{}", std::process::id()));
        let alt = kok.join("proje").join("src");
        std::fs::create_dir_all(&alt).unwrap();
        std::fs::write(kok.join("proje").join("package.json"), "{}").unwrap();
        assert_eq!(project_name(&alt).as_deref(), Some("proje"));
        std::fs::remove_dir_all(&kok).unwrap();
    }
}
