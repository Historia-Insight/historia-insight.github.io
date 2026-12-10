const $ = (s) => document.querySelector(s);
const $$ = (s) => [...document.querySelectorAll(s)];
const simpanan = (kunci) => JSON.parse(localStorage.getItem(kunci) || '[]');
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
let dataArtikel;
const ambilData = () => (dataArtikel ??= fetch('/cari.json').then((r) => r.json()));

// Tanggal & jam (WIB) di bawah logo
const hariIni = $('[data-hari-ini]');
if (hariIni) hariIni.textContent = new Intl.DateTimeFormat('id-ID', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric', timeZone: 'Asia/Jakarta' }).format(new Date());
const jam = $('[data-jam]');
if (jam) {
  const format = new Intl.DateTimeFormat('id-ID', { hour: '2-digit', minute: '2-digit', timeZone: 'Asia/Jakarta' });
  const detak = () => { jam.textContent = `${format.format(new Date())} WIB`; };
  detak();
  setInterval(detak, 15000);
}

// Kepala mengecil saat digulir
const kepala = $('[data-kepala]');
if (kepala) {
  let atas = true;
  let terakhir = scrollY;
  const cek = () => {
    // Abaikan efek pantulan (rubber-band) di ujung atas/bawah halaman
    const y = Math.min(Math.max(scrollY, 0), document.documentElement.scrollHeight - innerHeight);
    // Jarak aman: berubah di 60 px, kembali hanya di bawah 10 px
    if (atas && y > 60) { atas = false; document.body.classList.add('menggulir'); }
    else if (!atas && y < 10) { atas = true; document.body.classList.remove('menggulir'); }
    // Di layar kecil: sembunyikan header saat menggulir ke bawah, tampilkan saat ke atas
    const selisih = y - terakhir;
    if (Math.abs(selisih) > 12) {
      document.body.classList.toggle('kepala-turun', selisih > 0 && y > 160);
      terakhir = y;
    }
  };
  addEventListener('scroll', cek, { passive: true });
  cek();
}

// Menu: tandai halaman aktif + penanda yang bergeser mengikuti kursor
const menu = $('[data-menu]');
if (menu) {
  const penanda = menu.querySelector('.menu-penanda');
  const tautan = [...menu.querySelectorAll('a')];
  const aktif = tautan.filter((a) => a.getAttribute('href') !== '/' ? location.pathname.startsWith(a.getAttribute('href')) : location.pathname === '/')[0];
  aktif?.setAttribute('aria-current', 'page');
  const pindah = (a) => {
    if (!a) { penanda.style.opacity = 0; return; }
    penanda.style.left = `${a.offsetLeft}px`;
    penanda.style.width = `${a.offsetWidth}px`;
    penanda.style.opacity = 1;
  };
  tautan.forEach((a) => a.addEventListener('mouseenter', () => pindah(a)));
  menu.addEventListener('mouseleave', () => pindah(aktif));
  addEventListener('resize', () => pindah(aktif));
  pindah(aktif);
  aktif?.scrollIntoView({ block: 'nearest', inline: 'center' });
}

// Pintasan: Ctrl/Cmd + K atau "/" untuk mencari
addEventListener('keydown', (e) => {
  const mengetik = /INPUT|TEXTAREA|SELECT/.test(document.activeElement?.tagName);
  if (((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') || (e.key === '/' && !mengetik)) {
    e.preventDefault();
    const kotak = $('[data-cari]');
    if (kotak) kotak.focus();
    else location.href = '/cari/';
  }
});

// Waktu relatif ("2 jam lalu")
for (const t of $$('time[data-relatif]')) {
  const menit = (Date.now() - new Date(t.getAttribute('datetime'))) / 60000;
  if (menit < 0) continue;
  if (menit < 60) t.textContent = `${Math.max(1, Math.round(menit))} menit lalu`;
  else if (menit < 1440) t.textContent = `${Math.round(menit / 60)} jam lalu`;
  else if (menit < 2880) t.textContent = 'Kemarin';
}

// Mode gelap
$('[data-tema]')?.addEventListener('click', () => {
  const gelap = document.documentElement.classList.toggle('gelap');
  localStorage.setItem('tema', gelap ? 'gelap' : 'terang');
  $('meta[name=theme-color]').content = gelap ? '#000000' : '#f6f4ef';
});

// Bilah progres baca
const progres = $('[data-progres]');
const artikel = $('[data-artikel]');
if (progres && artikel) {
  const ukur = () => {
    const r = artikel.getBoundingClientRect();
    const p = Math.min(1, Math.max(0, -r.top / (r.height - innerHeight)));
    progres.style.width = `${p * 100}%`;
  };
  addEventListener('scroll', ukur, { passive: true });
  ukur();
}

// Ukuran huruf
$('[data-huruf]')?.addEventListener('click', () => {
  const urutan = ['', 'besar', 'kecil'];
  const sekarang = document.documentElement.dataset.huruf || '';
  const baru = urutan[(urutan.indexOf(sekarang) + 1) % urutan.length];
  if (baru) document.documentElement.dataset.huruf = baru;
  else delete document.documentElement.dataset.huruf;
  localStorage.setItem('huruf', baru);
});

// Salin tautan
$('[data-salin]')?.addEventListener('click', async (e) => {
  await navigator.clipboard.writeText(e.currentTarget.dataset.salin);
  e.currentTarget.querySelector('span').textContent = 'Tersalin ✓';
});

// Simpan artikel
const tombolSimpan = $('[data-simpan]');
if (artikel && tombolSimpan) {
  const url = artikel.dataset.url;
  const tampil = () => {
    const ada = simpanan('tersimpan').some((x) => x.url === url);
    tombolSimpan.querySelector('span').textContent = ada ? 'Tersimpan ✓' : 'Simpan';
    tombolSimpan.setAttribute('aria-pressed', ada);
  };
  tombolSimpan.addEventListener('click', () => {
    let daftar = simpanan('tersimpan');
    daftar = daftar.some((x) => x.url === url)
      ? daftar.filter((x) => x.url !== url)
      : [{ url, judul: artikel.dataset.judul }, ...daftar];
    localStorage.setItem('tersimpan', JSON.stringify(daftar));
    tampil();
  });
  tampil();
}

// Kartu untuk daftar yang dibuat di browser
const kartu = (a) => `<article class="kartu">
  <a class="kartu-gambar" href="${esc(a.url)}" tabindex="-1" aria-hidden="true">${a.gambar ? `<img src="${esc(a.gambar)}" alt="" loading="lazy">` : ''}</a>
  <div class="kartu-teks">
    ${a.kategori ? `<span class="label">${esc(a.kategori)}</span>` : ''}
    <h3><a href="${esc(a.url)}">${esc(a.judul)}</a></h3>
    ${a.ringkasan ? `<p>${esc(a.ringkasan)}</p>` : ''}
    ${a.tanggal ? `<time>${esc(a.tanggal)}</time>` : ''}
  </div></article>`;
const kosong = (teks) => `<p class="kosong">${teks}</p>`;

const wadahTersimpan = $('[data-tersimpan]');
if (wadahTersimpan) {
  const daftar = simpanan('tersimpan');
  wadahTersimpan.innerHTML = daftar.length ? daftar.map(kartu).join('') : kosong('Belum ada artikel yang disimpan.');
}

// Ikuti rubrik + "Untuk Anda"
const wadahUntukAnda = $('[data-untuk-anda-isi]');
const tampilIkuti = async () => {
  const ikuti = simpanan('ikuti');
  for (const b of $$('[data-ikuti]')) {
    const aktif = ikuti.includes(b.dataset.ikuti);
    b.setAttribute('aria-pressed', aktif);
    b.textContent = b.textContent.replace(/^(\+ |✓ )/, aktif ? '✓ ' : '+ ');
  }
  if (!wadahUntukAnda) return;
  if (!ikuti.length) { wadahUntukAnda.innerHTML = ''; return; }
  const cocok = (await ambilData()).filter((a) => ikuti.includes(a.kategori_slug)).slice(0, 5);
  wadahUntukAnda.innerHTML = cocok.length ? cocok.map(kartu).join('') : kosong('Belum ada berita di rubrik yang kamu ikuti.');
};
for (const b of $$('[data-ikuti]')) {
  b.addEventListener('click', () => {
    const slug = b.dataset.ikuti;
    const ikuti = simpanan('ikuti');
    localStorage.setItem('ikuti', JSON.stringify(ikuti.includes(slug) ? ikuti.filter((s) => s !== slug) : [...ikuti, slug]));
    tampilIkuti();
  });
}
tampilIkuti();

// Pencarian
const kotakCari = $('[data-cari]');
if (kotakCari) {
  const hasil = $('[data-hasil]');
  const cari = async () => {
    const kata = kotakCari.value.toLowerCase().split(/\s+/).filter(Boolean);
    history.replaceState(null, '', kata.length ? `?q=${encodeURIComponent(kotakCari.value)}` : location.pathname);
    if (!kata.length) { hasil.innerHTML = ''; return; }
    const cocok = (await ambilData()).filter((a) => {
      const teks = `${a.judul} ${a.ringkasan} ${a.kategori ?? ''} ${(a.tag || []).join(' ')}`.toLowerCase();
      return kata.every((k) => teks.includes(k));
    });
    hasil.innerHTML = cocok.length ? cocok.map(kartu).join('') : kosong('Tidak ada hasil.');
  };
  kotakCari.value = new URLSearchParams(location.search).get('q') || '';
  kotakCari.addEventListener('input', cari);
  cari();
}

// Indeks berita per tanggal & rubrik
const formIndeks = $('[data-indeks]');
if (formIndeks) {
  const isi = $('[data-indeks-isi]');
  const judul = $('[data-indeks-judul]');
  const param = new URLSearchParams(location.search);
  formIndeks.tanggal.value = param.get('tanggal') || '';
  formIndeks.rubrik.value = param.get('rubrik') || '';
  const tampil = async () => {
    const tgl = formIndeks.tanggal.value;
    const rubrik = formIndeks.rubrik.value;
    const p = new URLSearchParams();
    if (tgl) p.set('tanggal', tgl);
    if (rubrik) p.set('rubrik', rubrik);
    history.replaceState(null, '', p.size ? `?${p}` : location.pathname);
    judul.textContent = tgl
      ? new Intl.DateTimeFormat('id-ID', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }).format(new Date(`${tgl}T00:00`))
      : 'Semua berita';
    const daftar = (await ambilData()).filter((a) => (!tgl || a.hari === tgl) && (!rubrik || a.kategori_slug === rubrik));
    isi.innerHTML = daftar.length
      ? daftar.map((a) => `<li><time datetime="${esc(a.iso)}">${tgl ? esc(a.jam) : esc(a.tanggal)}</time><div>${a.kategori ? `<span class="label">${esc(a.kategori)}</span><br>` : ''}<a href="${esc(a.url)}">${esc(a.judul)}</a></div></li>`).join('')
      : `<li>${kosong('Tidak ada berita untuk pilihan ini.')}</li>`;
  };
  formIndeks.addEventListener('change', tampil);
  $('[data-indeks-reset]').addEventListener('click', () => { formIndeks.tanggal.value = ''; tampil(); });
  tampil();
}
