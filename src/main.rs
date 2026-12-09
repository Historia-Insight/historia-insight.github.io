//! Generator situs statis: content/*.md + templates/*.html -> dist/
//!
//!   cargo run -- build   buat situs ke folder dist/
//!   cargo run -- serve   jalankan di http://localhost:1111 (dibangun ulang tiap halaman dibuka)

use anyhow::{bail, Context as _, Result};
use chrono::{DateTime, Datelike, FixedOffset};
use pulldown_cmark::{html, Options, Parser};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use tera::{Context, Tera};
use walkdir::WalkDir;

const PORT: u16 = 1111;
const BULAN: [&str; 12] = [
    "Januari", "Februari", "Maret", "April", "Mei", "Juni",
    "Juli", "Agustus", "September", "Oktober", "November", "Desember",
];

#[derive(Deserialize, Serialize)]
struct Situs {
    nama: String,
    #[serde(default)]
    deskripsi: String,
    url: String,
}

/// Front matter (bagian `---` di atas file .md). Dipakai bersama oleh artikel, kategori, dan halaman.
#[derive(Deserialize, Default)]
struct Depan {
    judul: Option<String>,
    nama: Option<String>,
    tanggal: Option<String>,
    kategori: Option<String>,
    ringkasan: Option<String>,
    gambar: Option<String>,
    #[serde(default)]
    draf: bool,
}

#[derive(Serialize, Clone)]
struct Kategori {
    nama: String,
    slug: String,
    url: String,
}

#[derive(Serialize)]
struct Artikel {
    judul: String,
    url: String,
    kategori: Option<Kategori>,
    ringkasan: String,
    gambar: String,
    tanggal: String,
    iso: String,
    isi: String,
    #[serde(skip)]
    waktu: DateTime<FixedOffset>,
}

#[derive(Serialize)]
struct Halaman {
    judul: String,
    url: String,
    isi: String,
}

fn main() -> Result<()> {
    let root = Path::new(".");
    match std::env::args().nth(1).as_deref() {
        None | Some("build") => {
            build(root, None)?;
            println!("Selesai: situs dibuat di dist/");
        }
        Some("serve") => serve(root)?,
        Some(x) => bail!("perintah tidak dikenal: {x} (pakai: build | serve)"),
    }
    Ok(())
}

fn build(root: &Path, url_lokal: Option<&str>) -> Result<()> {
    let mut situs: Situs = toml::from_str(
        &fs::read_to_string(root.join("site.toml")).context("tidak bisa membaca site.toml")?,
    )
    .context("site.toml tidak valid")?;
    if let Some(u) = url_lokal {
        situs.url = u.to_string();
    }
    situs.url = situs.url.trim_end_matches('/').to_string();

    let pola = root.join("templates").display().to_string().replace('\\', "/") + "/*.html";
    let tera = Tera::new(&pola).context("template tidak valid")?;

    let dist = root.join("dist");
    if dist.exists() {
        fs::remove_dir_all(&dist).context("tidak bisa menghapus dist/ lama")?;
    }
    salin(&root.join("static"), &dist)?;

    // Kategori
    let mut kategori = Vec::new();
    for (slug, d, _) in baca(&root.join("content/kategori"))? {
        kategori.push(Kategori {
            nama: d.nama.unwrap_or_else(|| slug.clone()),
            url: format!("/{slug}/"),
            slug,
        });
    }
    kategori.sort_by(|a, b| a.nama.cmp(&b.nama));

    // Artikel
    let mut artikel = Vec::new();
    for (slug, d, isi) in baca(&root.join("content/artikel"))? {
        if d.draf {
            continue;
        }
        let tgl = d.tanggal.unwrap_or_default();
        let waktu = DateTime::parse_from_rfc3339(&tgl)
            .with_context(|| format!("artikel '{slug}': tanggal tidak valid: {tgl:?}"))?;
        let kat = match d.kategori.filter(|k| !k.is_empty()) {
            None => None,
            Some(k) => Some(
                kategori
                    .iter()
                    .find(|c| c.slug == k)
                    .cloned()
                    .with_context(|| format!("artikel '{slug}': kategori '{k}' tidak ada"))?,
            ),
        };
        let url = match &kat {
            Some(k) => format!("/{}/{slug}/", k.slug),
            None => format!("/artikel/{slug}/"),
        };
        artikel.push(Artikel {
            judul: d.judul.unwrap_or_else(|| slug.clone()),
            url,
            kategori: kat,
            ringkasan: d.ringkasan.unwrap_or_default(),
            gambar: d.gambar.unwrap_or_default(),
            tanggal: format!("{} {} {}", waktu.day(), BULAN[waktu.month0() as usize], waktu.year()),
            iso: waktu.to_rfc3339(),
            isi: markdown(&isi),
            waktu,
        });
    }
    artikel.sort_by(|a, b| b.waktu.cmp(&a.waktu));

    // Halaman (Tentang, Kontak, dll.)
    let mut halaman = Vec::new();
    for (slug, d, isi) in baca(&root.join("content/halaman"))? {
        if d.draf {
            continue;
        }
        halaman.push(Halaman {
            judul: d.judul.unwrap_or_else(|| slug.clone()),
            url: format!("/{slug}/"),
            isi: markdown(&isi),
        });
    }
    halaman.sort_by(|a, b| a.judul.cmp(&b.judul));

    let mut dasar = Context::new();
    dasar.insert("situs", &situs);
    dasar.insert("semua_kategori", &kategori);
    dasar.insert("semua_halaman", &halaman);

    let w = |path: &str, tpl: &str, isi: Context| -> Result<()> {
        let mut c = dasar.clone();
        c.extend(isi);
        c.insert("alamat", &format!("{}{}", situs.url, path));
        tulis(&tera, &dist, path, tpl, &c)
    };

    let mut c = Context::new();
    c.insert("artikel", &artikel);
    w("/", "beranda.html", c)?;

    for k in &kategori {
        let isi: Vec<&Artikel> = artikel
            .iter()
            .filter(|a| a.kategori.as_ref().map(|x| &x.slug) == Some(&k.slug))
            .collect();
        let mut c = Context::new();
        c.insert("k", k);
        c.insert("artikel", &isi);
        w(&k.url, "kategori.html", c)?;
    }
    for a in &artikel {
        let mut c = Context::new();
        c.insert("a", a);
        w(&a.url, "artikel.html", c)?;
    }
    for h in &halaman {
        let mut c = Context::new();
        c.insert("h", h);
        w(&h.url, "halaman.html", c)?;
    }
    w("/cari/", "cari.html", Context::new())?;
    w("/tersimpan/", "tersimpan.html", Context::new())?;

    let mut c = dasar.clone();
    c.insert("alamat", &situs.url);
    fs::write(dist.join("404.html"), tera.render("404.html", &c)?)?;

    // Data untuk pencarian di browser
    let data: Vec<_> = artikel
        .iter()
        .map(|a| {
            serde_json::json!({
                "judul": a.judul, "url": a.url, "ringkasan": a.ringkasan,
                "kategori": a.kategori.as_ref().map(|k| &k.nama), "tanggal": a.tanggal,
            })
        })
        .collect();
    fs::write(dist.join("cari.json"), serde_json::to_string(&data)?)?;
    Ok(())
}

/// Membaca semua file .md di folder: (slug dari nama file, front matter, isi).
fn baca(dir: &Path) -> Result<Vec<(String, Depan, String)>> {
    let mut hasil = Vec::new();
    if !dir.exists() {
        return Ok(hasil);
    }
    for e in fs::read_dir(dir)? {
        let p = e?.path();
        if p.extension().and_then(|x| x.to_str()) != Some("md") {
            continue;
        }
        let slug = p.file_stem().unwrap().to_string_lossy().to_string();
        let teks = fs::read_to_string(&p)?.replace("\r\n", "\n");
        let (fm, isi) = match teks.strip_prefix("---\n").and_then(|r| r.split_once("\n---")) {
            Some((fm, sisa)) => (fm, sisa.split_once('\n').map_or("", |x| x.1)),
            None => ("", teks.as_str()),
        };
        let d: Depan = if fm.trim().is_empty() {
            Depan::default()
        } else {
            serde_yaml::from_str(fm).with_context(|| format!("front matter tidak valid: {}", p.display()))?
        };
        hasil.push((slug, d, isi.to_string()));
    }
    Ok(hasil)
}

fn markdown(md: &str) -> String {
    let opsi = Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES | Options::ENABLE_STRIKETHROUGH;
    let mut out = String::new();
    html::push_html(&mut out, Parser::new_ext(md, opsi));
    out
}

fn tulis(tera: &Tera, dist: &Path, path: &str, tpl: &str, c: &Context) -> Result<()> {
    let dir = dist.join(path.trim_matches('/'));
    let file = dir.join("index.html");
    if file.exists() {
        bail!("alamat {path} dipakai dua kali (slug kategori/halaman/artikel bentrok)");
    }
    fs::create_dir_all(&dir)?;
    let html = tera.render(tpl, c).with_context(|| format!("gagal membuat {path}"))?;
    fs::write(file, html)?;
    Ok(())
}

fn salin(src: &Path, dst: &Path) -> Result<()> {
    for e in WalkDir::new(src) {
        let e = e?;
        let tujuan = dst.join(e.path().strip_prefix(src)?);
        if e.file_type().is_dir() {
            fs::create_dir_all(&tujuan)?;
        } else if e.file_name() != ".gitkeep" {
            fs::copy(e.path(), &tujuan)?;
        }
    }
    Ok(())
}

fn serve(root: &Path) -> Result<()> {
    let url = format!("http://localhost:{PORT}");
    build(root, Some(&url))?;
    let server = tiny_http::Server::http(("127.0.0.1", PORT)).map_err(|e| anyhow::anyhow!("{e}"))?;
    println!("Situs berjalan di {url}  (Ctrl+C untuk berhenti)");
    let dist = root.join("dist");
    for req in server.incoming_requests() {
        let path = req.url().split('?').next().unwrap_or("/").to_string();
        let mut file = dist.join(path.trim_start_matches('/'));
        if path.contains("..") {
            let _ = req.respond(tiny_http::Response::empty(400));
            continue;
        }
        if file.is_dir() && !path.ends_with('/') {
            let h = tiny_http::Header::from_bytes("Location", format!("{path}/")).unwrap();
            let _ = req.respond(tiny_http::Response::empty(301).with_header(h));
            continue;
        }
        if file.is_dir() || path.ends_with('/') {
            // Bangun ulang supaya perubahan konten langsung terlihat.
            if let Err(e) = build(root, Some(&url)) {
                let _ = req.respond(tiny_http::Response::from_string(format!("Galat build:\n{e:#}")).with_status_code(500));
                continue;
            }
            file = file.join("index.html");
        }
        let (kode, file) = if file.is_file() { (200, file) } else { (404, dist.join("404.html")) };
        let jenis = match file.extension().and_then(|x| x.to_str()).unwrap_or("") {
            "html" => "text/html; charset=utf-8",
            "css" => "text/css",
            "js" => "text/javascript",
            "json" => "application/json",
            "svg" => "image/svg+xml",
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "webp" => "image/webp",
            "yml" | "yaml" => "text/yaml",
            _ => "application/octet-stream",
        };
        let h = tiny_http::Header::from_bytes("Content-Type", jenis).unwrap();
        let isi = fs::read(&file).unwrap_or_default();
        let _ = req.respond(tiny_http::Response::from_data(isi).with_status_code(kode).with_header(h));
    }
    Ok(())
}
