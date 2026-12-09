// Mode gelap
document.querySelector('[data-tema]')?.addEventListener('click', () => {
  const gelap = document.documentElement.classList.toggle('gelap');
  localStorage.setItem('tema', gelap ? 'gelap' : 'terang');
});

// Salin tautan
document.querySelector('[data-salin]')?.addEventListener('click', async (e) => {
  await navigator.clipboard.writeText(e.target.dataset.salin);
  e.target.textContent = 'Tautan disalin';
});

// Simpan artikel (localStorage)
const ambilTersimpan = () => JSON.parse(localStorage.getItem('tersimpan') || '[]');
const artikel = document.querySelector('[data-artikel]');
const tombolSimpan = document.querySelector('[data-simpan]');
if (artikel && tombolSimpan) {
  const url = artikel.dataset.url;
  const tampil = () => {
    const ada = ambilTersimpan().some((x) => x.url === url);
    tombolSimpan.textContent = ada ? 'Tersimpan' : 'Simpan';
    tombolSimpan.setAttribute('aria-pressed', ada);
  };
  tombolSimpan.addEventListener('click', () => {
    let daftar = ambilTersimpan();
    daftar = daftar.some((x) => x.url === url)
      ? daftar.filter((x) => x.url !== url)
      : [{ url, judul: artikel.dataset.judul }, ...daftar];
    localStorage.setItem('tersimpan', JSON.stringify(daftar));
    tampil();
  });
  tampil();
}

// Daftar artikel untuk halaman Cari & Tersimpan
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
const kartu = (a) => `<article class="kartu"><div>
  ${a.kategori ? `<span class="label">${esc(a.kategori)}</span>` : ''}
  <h2><a href="${esc(a.url)}">${esc(a.judul)}</a></h2>
  ${a.ringkasan ? `<p>${esc(a.ringkasan)}</p>` : ''}
  ${a.tanggal ? `<time>${esc(a.tanggal)}</time>` : ''}</div></article>`;

const wadahTersimpan = document.querySelector('[data-tersimpan]');
if (wadahTersimpan) {
  const daftar = ambilTersimpan();
  wadahTersimpan.innerHTML = daftar.length ? daftar.map(kartu).join('') : '<p class="kosong">Belum ada artikel yang disimpan.</p>';
}

const kotakCari = document.querySelector('[data-cari]');
if (kotakCari) {
  const hasil = document.querySelector('[data-hasil]');
  const dataPromise = fetch('/cari.json').then((r) => r.json());
  const cari = async () => {
    const kata = kotakCari.value.toLowerCase().split(/\s+/).filter(Boolean);
    history.replaceState(null, '', kata.length ? `?q=${encodeURIComponent(kotakCari.value)}` : location.pathname);
    if (!kata.length) { hasil.innerHTML = ''; return; }
    const cocok = (await dataPromise).filter((a) => {
      const teks = `${a.judul} ${a.ringkasan} ${a.kategori ?? ''}`.toLowerCase();
      return kata.every((k) => teks.includes(k));
    });
    hasil.innerHTML = cocok.length ? cocok.map(kartu).join('') : '<p class="kosong">Tidak ada hasil.</p>';
  };
  kotakCari.value = new URLSearchParams(location.search).get('q') || '';
  kotakCari.addEventListener('input', cari);
  cari();
}
