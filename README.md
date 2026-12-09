# Historia Insight

Situs statis untuk https://historia-insight.github.io, dibuat dengan generator Rust sendiri.

## Struktur

- `site.toml`: nama, deskripsi, dan alamat situs
- `content/artikel/`, `content/kategori/`, `content/halaman/`: tulisan (Markdown), biasanya diisi lewat panel menulis
- `templates/`: tampilan HTML (Tera)
- `static/`: CSS, JS, gambar unggahan, dan panel menulis (`static/admin/`)
- `src/main.rs`: generator

## Menjalankan di komputer

```
cargo run -- serve    # buka http://localhost:1111
cargo run -- build    # hasil di folder dist/
```

## Menerbitkan

1. Push repo ini ke `historia-insight/historia-insight.github.io`, cabang `main`.
2. Di GitHub: Settings → Pages → Source: **GitHub Actions**.
3. Setiap push ke `main` akan membangun dan menerbitkan situs (`.github/workflows/terbitkan.yml`).

## Menulis

Buka `https://historia-insight.github.io/admin/` lalu pilih **Sign in with Token**, dan masukkan GitHub
Personal Access Token (fine-grained, khusus repo ini, izin *Contents: Read and write*).
Setiap kali Anda menyimpan, panel membuat commit dan situs terbit ulang dalam 1–2 menit.

Buat kategori dulu, lalu artikel. Centang **Draf** untuk menyimpan tanpa menerbitkan.
