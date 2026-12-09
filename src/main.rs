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
    tagline: String,
    #[serde(default)]
    deskripsi: String,
    url: String,
    /// Komentar & reaksi (Giscus). Kosong = tidak ditampilkan. Nilainya dari https://giscus.app
    #[serde(default)]
    giscus_repo: String,
    #[serde(default)]
    giscus_repo_id: String,
    #[serde(default)]
    giscus_kategori: String,
    #[serde(default)]
    giscus_kategori_id: String,
    /// Alamat penerima form Kirim Berita (mis. Formspree). Kosong = form belum aktif.
    #[serde(default)]
    form_kirim: String,
}

/// Front matter (bagian `---` di atas file .md). Dipakai bersama oleh artikel, kategori, dan halaman.
#[derive(Deserialize, Default)]
struct Depan {
    judul: Option<String>,
    nama: Option<String>,
    tanggal: Option<String>,
    kategori: Option<String>,
    penulis: Option<String>,
    ringkasan: Option<String>,
    gambar: Option<String>,
    gambar_keterangan: Option<String>,
    gambar_kredit: Option<String>,
    gambar_sumber: Option<String>,
    #[serde(default)]
    sumber: Vec<Sumber>,
    #[serde(default)]
    tag: Vec<String>,
    #[serde(default)]
    utama: bool,
    #[serde(default)]
    pilihan: bool,
    #[serde(default)]
    draf: bool,
}

#[derive(Deserialize, Serialize, Clone)]
struct Sumber {
    nama: String,
    url: String,
}

#[derive(Serialize, Clone)]
struct Kategori {
    nama: String,
    slug: String,
    url: String,
}

#[derive(Serialize, Clone)]
struct Artikel {
    judul: String,
    url: String,
    kategori: Option<Kategori>,
    penulis: String,
    ringkasan: String,
    gambar: String,
    gambar_keterangan: String,
    gambar_kredit: String,
    gambar_sumber: String,
    sumber: Vec<Sumber>,
    tag: Vec<String>,
    utama: bool,
    pilihan: bool,
    tanggal: String,
    jam: String,
    hari: String,
    iso: String,
    menit_baca: usize,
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
            penulis: d.penulis.unwrap_or_else(|| format!("Redaksi {}", situs.nama)),
            ringkasan: d.ringkasan.unwrap_or_default(),
            gambar: d.gambar.unwrap_or_default(),
            gambar_keterangan: d.gambar_keterangan.unwrap_or_default(),
            gambar_kredit: d.gambar_kredit.unwrap_or_default(),
            gambar_sumber: d.gambar_sumber.unwrap_or_default(),
            sumber: d.sumber,
            tag: d.tag,
            utama: d.utama,
            pilihan: d.pilihan,
            tanggal: format!("{} {} {}", waktu.day(), BULAN[waktu.month0() as usize], waktu.year()),
            jam: waktu.format("%H.%M").to_string(),
            hari: waktu.format("%Y-%m-%d").to_string(),
            iso: waktu.to_rfc3339(),
            menit_baca: isi.split_whitespace().count().div_ceil(200).max(1),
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
    dasar.insert("tahun", &chrono::Local::now().year());
    dasar.insert("terkini", &artikel.iter().take(5).collect::<Vec<_>>());

    let w = |path: &str, tpl: &str, isi: Context| -> Result<()> {
        let mut c = dasar.clone();
        c.extend(isi);
        c.insert("alamat", &format!("{}{}", situs.url, path));
        tulis(&tera, &dist, path, tpl, &c)
    };

    let per_kat = |slug: &str| -> Vec<&Artikel> {
        artikel.iter().filter(|a| a.kategori.as_ref().map(|x| x.slug.as_str()) == Some(slug)).collect()
    };

    // Beranda: berita utama, sorotan, terbaru, pilihan redaksi, per kategori
    let utama = artikel.iter().find(|a| a.utama).or(artikel.first());
    let sisa: Vec<&Artikel> = artikel.iter().filter(|a| Some(a.url.as_str()) != utama.map(|u| u.url.as_str())).collect();
    let mut c = Context::new();
    c.insert("utama", &utama);
    c.insert("sorotan", &sisa.iter().take(4).collect::<Vec<_>>());
    c.insert("terbaru", &sisa.iter().skip(4).take(10).collect::<Vec<_>>());
    c.insert("pilihan", &artikel.iter().filter(|a| a.pilihan).take(6).collect::<Vec<_>>());
    let blok: Vec<_> = kategori
        .iter()
        .map(|k| serde_json::json!({ "k": k, "artikel": per_kat(&k.slug).into_iter().take(4).collect::<Vec<_>>() }))
        .filter(|b| b["artikel"].as_array().is_some_and(|x| !x.is_empty()))
        .collect();
    c.insert("per_kategori", &blok);
    w("/", "beranda.html", c)?;

    for k in &kategori {
        let mut c = Context::new();
        c.insert("k", k);
        c.insert("artikel", &per_kat(&k.slug));
        w(&k.url, "kategori.html", c)?;
    }
    for a in &artikel {
        // Terkait: kategori sama dulu, lalu yang terbaru lainnya.
        let mut terkait: Vec<&Artikel> = artikel
            .iter()
            .filter(|x| x.url != a.url && x.kategori.as_ref().map(|k| &k.slug) == a.kategori.as_ref().map(|k| &k.slug))
            .collect();
        let lain: Vec<&Artikel> =
            artikel.iter().filter(|x| x.url != a.url && !terkait.iter().any(|t| t.url == x.url)).collect();
        terkait.extend(lain);
        terkait.truncate(4);
        let mut c = Context::new();
        c.insert("a", a);
        c.insert("terkait", &terkait);
        w(&a.url, "artikel.html", c)?;
    }
    w("/indeks/", "indeks.html", Context::new())?;
    w("/kirim-berita/", "kirim.html", Context::new())?;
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
                "kategori": a.kategori.as_ref().map(|k| &k.nama),
                "kategori_slug": a.kategori.as_ref().map(|k| &k.slug),
                "tanggal": a.tanggal, "hari": a.hari, "jam": a.jam, "iso": a.iso,
                "gambar": a.gambar, "tag": a.tag,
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
