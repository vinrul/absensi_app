// Membuat versi PowerPoint (PPTX) dari dek paparan SIAP Bali.
// Semua teks, bentuk, tabel, dan gambar tetap dapat diedit di PowerPoint/Canva.
// Jalankan dari folder ini:  bun run pptx
import pptxgen from 'pptxgenjs';

const ROOT = `${import.meta.dir}/../..`;
const IMG = `${ROOT}/docs/paparan/img`;
const OUT = `${ROOT}/docs/paparan/SIAP-Bali-Paparan.pptx`;

const FONT = 'Segoe UI';
const NAVY = '0B2545';
const NAVY2 = '123A67';
const NAVY3 = '1B4F86';
const GOLD = 'F0B429';
const GOLD2 = 'FFD166';
const INK = '0F172A';
const MUTED = '5B6B82';
const LINE = 'DBE3EE';
const BG = 'F4F7FB';
const WHITE = 'FFFFFF';
const GREEN = '0F9D6A';
const ROSE = 'D43B53';
const BLUE = '1D78C1';
const PURPLE = '7B5CD6';

const W = 13.333;
const H = 7.5;
const M = 0.55;
const CW = W - M * 2;
const TOTAL = 17;

const pptx = new pptxgen();
pptx.defineLayout({ name: 'PAPARAN', width: W, height: H });
pptx.layout = 'PAPARAN';
pptx.author = 'Polda Bali';
pptx.company = 'Polda Bali';
pptx.subject = 'Paparan alur aplikasi SIAP Bali';
pptx.title = 'SIAP Bali — Paparan Alur Aplikasi';
pptx.lang = 'id-ID';
pptx.theme = { headFontFace: FONT, bodyFontFace: FONT, lang: 'id-ID' };

const S = pptx.ShapeType;

function cekWarna(nilai, label) {
	if (nilai !== undefined && typeof nilai !== 'string') {
		console.error('WARNA BUKAN STRING:', label, nilai);
		process.exit(1);
	}
}

function txt(slide, text, x, y, w, h, o = {}) {
	cekWarna(o.color, 'txt.color');
	cekWarna(o.fill, 'txt.fill');
	if (typeof o.line === 'string') cekWarna(o.line, 'txt.line');
	const opts = {
		x,
		y,
		w,
		h,
		fontFace: FONT,
		fontSize: o.size ?? 10,
		color: o.color ?? INK,
		bold: o.bold ?? false,
		italic: o.italic ?? false,
		align: o.align ?? 'left',
		valign: o.valign ?? 'top',
		margin: 0,
		fit: o.fit ?? 'shrink',
		lineSpacingMultiple: typeof o.line === 'number' ? o.line : 1.0,
		charSpacing: o.spacing,
		isTextBox: true
	};
	if (o.fill) opts.fill = { color: o.fill, transparency: o.fillTransparency ?? 0 };
	if (typeof o.line === 'string')
		opts.line = { color: o.line, width: o.lineWidth ?? 0.75 };
	slide.addText(text, opts);
}

function rect(slide, x, y, w, h, o = {}) {
	cekWarna(o.fill, 'rect.fill');
	cekWarna(o.line, 'rect.line');
	const opts = {
		x,
		y,
		w,
		h,
		fill: { color: o.fill ?? BG, transparency: o.transparency ?? 0 },
		line: {
			color: o.line ?? LINE,
			width: o.lineWidth ?? 1,
			transparency: o.lineTransparency ?? 0
		},
		rectRadius: o.radius ?? 0.06
	};
	if (o.shape) opts.shape = o.shape;
	slide.addShape(o.shape ?? S.roundRect, opts);
}

function line(slide, x, y, w, h, o = {}) {
	cekWarna(o.color, 'line.color');
	slide.addShape(S.line, {
		x,
		y,
		w,
		h,
		line: {
			color: o.color ?? '94A3B8',
			width: o.width ?? 1,
			endArrowType: o.arrow ? 'triangle' : 'none'
		}
	});
}

function header(slide, kicker, title, sub) {
	rect(slide, M, 0.43, 0.28, 0.05, { fill: GOLD, line: GOLD, radius: 0.02 });
	txt(slide, kicker.toUpperCase(), M + 0.4, 0.33, CW - 0.5, 0.24, {
		size: 8.2,
		bold: true,
		color: NAVY2,
		spacing: 1.6
	});
	txt(slide, title, M, 0.6, CW, 0.46, { size: 23.5, bold: true, color: NAVY, fit: 'none' });
	if (sub) txt(slide, sub, M, 1.06, CW, 0.3, { size: 10.2, color: MUTED });
}

function footer(slide, label, n, dark = false) {
	line(slide, M, 6.98, CW, 0, { color: dark ? '2A4A73' : LINE, width: 0.75 });
	txt(slide, label, M, 7.03, 8.5, 0.22, {
		size: 7.4,
		color: dark ? '94ADC9' : '8A99AD',
		fit: 'none'
	});
	txt(slide, `${String(n).padStart(2, '0')} / ${TOTAL}`, W - M - 1.2, 7.03, 1.2, 0.22, {
		size: 7.4,
		color: dark ? '94ADC9' : '8A99AD',
		align: 'right',
		fit: 'none'
	});
}

function chip(slide, text, x, y, w, h, o = {}) {
	rect(slide, x, y, w, h, {
		fill: o.fill ?? BG,
		line: o.line ?? LINE,
		radius: h / 2,
		lineWidth: 0.75,
		transparency: o.transparency ?? 0
	});
	txt(slide, text, x, y, w, h, {
		size: o.size ?? 8.2,
		bold: o.bold ?? true,
		color: o.color ?? NAVY2,
		align: 'center',
		valign: 'middle',
		fit: 'shrink'
	});
}

function note(slide, text, x, y, w, h) {
	rect(slide, x, y, w, h, { fill: 'FFF8E1', line: 'F3CF74', radius: 0.08 });
	txt(slide, text, x + 0.16, y + 0.1, w - 0.32, h - 0.2, {
		size: 8.8,
		color: '6B4E05',
		line: 1.15
	});
}

function numCircle(slide, n, x, y, d = 0.28, o = {}) {
	slide.addShape(S.ellipse, {
		x,
		y,
		w: d,
		h: d,
		fill: { color: o.fill ?? NAVY },
		line: { color: o.line ?? o.fill ?? NAVY, width: 0.5 }
	});
	txt(slide, String(n), x, y, d, d, {
		size: o.size ?? 8.5,
		bold: true,
		color: o.color ?? WHITE,
		align: 'center',
		valign: 'middle',
		fit: 'none'
	});
}

function img(slide, file, x, y, w, ratio, caption) {
	const h = w / ratio;
	rect(slide, x - 0.03, y - 0.03, w + 0.06, h + 0.06, {
		fill: WHITE,
		line: 'C9D5E4',
		radius: 0.06,
		lineWidth: 0.75
	});
	slide.addImage({
		path: `${IMG}/${file}`,
		x,
		y,
		w,
		h,
		altText: caption ?? file,
		shadow: { type: 'outer', color: '0B2545', opacity: 0.16, blur: 8, offset: 2, angle: 90 }
	});
	if (caption) {
		txt(slide, caption, x, y + h + 0.07, w, 0.3, { size: 7.4, color: MUTED, line: 1.08 });
	}
	return h;
}

function phone(slide, file, x, y, w, caption, frame = true) {
	const h = w * (1568 / 706);
	if (frame) {
		rect(slide, x - 0.055, y - 0.055, w + 0.11, h + 0.11, {
			fill: NAVY,
			line: NAVY,
			radius: 0.16,
			lineWidth: 1
		});
	}
	slide.addImage({
		path: `${IMG}/${file}`,
		x,
		y,
		w,
		h,
		altText: caption ?? file
	});
	if (caption) {
		txt(slide, caption, x - 0.15, y + h + 0.1, w + 0.3, 0.24, {
			size: 8,
			bold: true,
			color: NAVY,
			align: 'center',
			fit: 'none'
		});
	}
	return h;
}

function step(slide, n, title, desc, x, y, w, h, o = {}) {
	numCircle(slide, n, x, y + 0.01, 0.28, o.gold ? { fill: GOLD, color: NAVY } : {});
	txt(slide, title, x + 0.42, y - 0.01, w - 0.42, 0.25, {
		size: o.titleSize ?? 10.5,
		bold: true,
		color: NAVY,
		fit: 'none'
	});
	txt(slide, desc, x + 0.42, y + 0.25, w - 0.42, h - 0.25, {
		size: o.descSize ?? 8.8,
		color: MUTED,
		line: 1.15
	});
}

function vArrow(slide, x, y, h) {
	line(slide, x, y, 0, h, { color: 'C1CDDD', width: 1.25, arrow: true });
}

function flowNode(slide, n, title, desc, x, y, w, h, o = {}) {
	rect(slide, x, y, w, h, {
		fill: o.fill ?? BG,
		line: o.line ?? 'C9D5E4',
		radius: 0.08
	});
	if (n !== null)
		numCircle(slide, n, x + 0.12, y + 0.12, 0.25, o.gold ? { fill: GOLD, color: NAVY } : {});
	const tx = n === null ? x + 0.12 : x + 0.46;
	txt(slide, title, tx, y + 0.09, w - (tx - x) - 0.1, 0.26, {
		size: o.titleSize ?? 9,
		bold: true,
		color: o.color ?? NAVY,
		fit: 'shrink'
	});
	txt(slide, desc, tx, y + 0.35, w - (tx - x) - 0.1, h - 0.4, {
		size: o.descSize ?? 7.5,
		color: o.muted ?? MUTED,
		line: 1.1
	});
}

function hArrow(slide, x, y, w = 0.2) {
	slide.addShape(S.rightArrow, {
		x,
		y,
		w,
		h: 0.14,
		fill: { color: '94A3B8' },
		line: { color: '94A3B8', width: 0 }
	});
}

function card(slide, x, y, w, h, title, body, o = {}) {
	rect(slide, x, y, w, h, {
		fill: o.fill ?? BG,
		line: o.line ?? LINE,
		radius: 0.09
	});
	txt(slide, title, x + 0.18, y + 0.14, w - 0.36, 0.28, {
		size: o.titleSize ?? 11,
		bold: true,
		color: o.titleColor ?? NAVY,
		fit: 'shrink'
	});
	txt(slide, body, x + 0.18, y + 0.46, w - 0.36, h - 0.55, {
		size: o.size ?? 8.6,
		color: o.color ?? MUTED,
		line: 1.15
	});
}

function statCard(slide, x, y, w, h, value, label, accent) {
	rect(slide, x, y, w, h, { fill: WHITE, line: LINE, radius: 0.1 });
	rect(slide, x + 0.2, y + 0.18, 0.38, 0.05, { fill: accent, line: accent, radius: 0.02 });
	txt(slide, value, x + 0.2, y + 0.32, w - 0.4, 0.55, {
		size: 24,
		bold: true,
		color: NAVY,
		fit: 'none'
	});
	txt(slide, label, x + 0.2, y + 0.92, w - 0.4, 0.46, { size: 8, color: MUTED, line: 1.15 });
}

/* ------------------------------------------------------------------ */
/* 1. Sampul                                                          */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: NAVY };
	s.addShape(S.ellipse, {
		x: 10.2,
		y: -1.7,
		w: 4.6,
		h: 4.6,
		fill: { color: NAVY, transparency: 100 },
		line: { color: '1B4F86', width: 22, transparency: 45 }
	});
	s.addShape(S.ellipse, {
		x: -1.9,
		y: 5.3,
		w: 4.2,
		h: 4.2,
		fill: { color: NAVY, transparency: 100 },
		line: { color: '1B4F86', width: 18, transparency: 55 }
	});
	s.addImage({ path: `${IMG}/logo-512.png`, x: 0.55, y: 0.38, w: 1.08, h: 1.07 });
	txt(s, 'POLDA BALI', 1.82, 0.53, 4, 0.26, {
		size: 10,
		bold: true,
		color: GOLD2,
		spacing: 2.2,
		fit: 'none'
	});
	txt(s, 'Sistem Informasi Absensi Personel', 1.82, 0.81, 5.2, 0.24, {
		size: 8.8,
		color: 'B9CBE2',
		fit: 'none'
	});

	rect(s, 0.55, 2.02, 0.3, 0.05, { fill: GOLD, line: GOLD, radius: 0.02 });
	txt(s, 'PAPARAN APLIKASI', 0.95, 1.91, 4, 0.25, {
		size: 8.8,
		bold: true,
		color: GOLD2,
		spacing: 1.8,
		fit: 'none'
	});
	txt(s, 'SIAP Bali', 0.55, 2.2, 8, 0.85, { size: 44, bold: true, color: WHITE, fit: 'none' });
	rect(s, 0.55, 3.22, 1.0, 0.06, { fill: GOLD, line: GOLD, radius: 0.03 });
	txt(
		s,
		'Alur kerja aplikasi dari login personel, absensi berbasis lokasi dan selfie, strong point, hingga dashboard dan rekap pimpinan.',
		0.55,
		3.5,
		7.4,
		0.9,
		{ size: 13.2, color: 'C7D8EC', line: 1.25 }
	);

	const chips = [
		['Android personel', 2.0],
		['Web personel', 1.75],
		['Dashboard admin & pimpinan', 2.9],
		['Demo 4 Desember 2026', 2.35]
	];
	let cx = 0.55;
	for (const [label, cw] of chips) {
		rect(s, cx, 4.78, cw, 0.4, {
			fill: '173A63',
			line: '2A4A73',
			radius: 0.2,
			transparency: 15
		});
		txt(s, label, cx, 4.78, cw, 0.4, {
			size: 8,
			bold: true,
			color: 'DCE8F6',
			align: 'center',
			valign: 'middle',
			fit: 'shrink'
		});
		cx += cw + 0.16;
	}

	line(s, M, 6.95, CW, 0, { color: '2A4A73', width: 0.75 });
	txt(s, 'SIAP Bali · Sistem Informasi Absensi Personel Bali', M, 7.02, 8, 0.22, {
		size: 7.4,
		color: '94ADC9',
		fit: 'none'
	});
	txt(s, `01 / ${TOTAL}`, W - M - 1.2, 7.02, 1.2, 0.22, {
		size: 7.4,
		color: '94ADC9',
		align: 'right',
		fit: 'none'
	});
	s.addNotes(
		'SIAP Bali adalah Sistem Informasi Absensi Personel Bali. Paparan ini menjelaskan alur kerja nyata: dari personel di lapangan sampai laporan pimpinan. Tiga kanal yang dipakai adalah Android, web personel, dan dashboard.'
	);
}

/* ------------------------------------------------------------------ */
/* 2. Tiga kanal                                                      */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'01 · Gambaran umum',
		'Satu aplikasi, tiga kanal kerja',
		'Semua kanal memakai satu API dan satu database, sehingga data absensi dan strong point selalu konsisten.'
	);

	const cards = [
		{
			icon: 'A',
			title: 'Android — personel & atasan',
			body: 'Absensi GPS + selfie, strong point, riwayat harian, pengingat jadwal, dan antrean offline. Dipakai personel, atasan langsung, dan pimpinan di lapangan.',
			tech: 'Kotlin + Compose · MediaPipe · WorkManager'
		},
		{
			icon: 'W',
			title: 'Web personel — browser',
			body: 'Alternatif tanpa memasang aplikasi. Tampilan mobile-first dengan alur absensi dan strong point yang sama; sesi aman memakai cookie httpOnly.',
			tech: 'SvelteKit SPA · Kanal personel_web'
		},
		{
			icon: 'D',
			title: 'Dashboard — admin & pimpinan',
			body: 'Master data, penjadwalan strong point, monitoring harian, peta, rekap, verifikasi, audit log, dan ekspor PDF. Akun admin hanya masuk lewat kanal ini.',
			tech: 'Svelte 5 · Leaflet / OSM · RBAC satker'
		}
	];
	const xs = [0.55, 4.7, 8.85];
	cards.forEach((c, i) => {
		const x = xs[i];
		rect(s, x, 1.5, 3.93, 3.2, { fill: WHITE, line: LINE, radius: 0.1 });
		rect(s, x + 0.22, 1.72, 0.55, 0.55, { fill: NAVY, line: NAVY, radius: 0.1 });
		txt(s, c.icon, x + 0.22, 1.72, 0.55, 0.55, {
			size: 14,
			bold: true,
			color: GOLD,
			align: 'center',
			valign: 'middle',
			fit: 'none'
		});
		txt(s, c.title, x + 0.22, 2.44, 3.49, 0.52, {
			size: 12.2,
			bold: true,
			color: NAVY,
			line: 1.05
		});
		txt(s, c.body, x + 0.22, 3.02, 3.49, 1.3, { size: 9.4, color: MUTED, line: 1.22 });
		txt(s, c.tech, x + 0.22, 4.38, 3.49, 0.22, {
			size: 7.6,
			bold: true,
			color: NAVY2,
			fit: 'none'
		});
	});

	note(
		s,
		'Aturan kanal: akun admin ditolak di Android dan web personel (HTTP 403). Akun personel tidak dapat membuka dashboard kecuali memiliki role pimpinan. Pemisahan ini mencegah kebocoran data dan menyederhanakan audit.',
		M,
		5.0,
		CW,
		0.85
	);
	footer(s, 'SIAP Bali · Gambaran umum', 2);
	s.addNotes(
		'Personel dan atasan memakai Android atau web personel. Admin dan pimpinan memakai dashboard. Semua kanal memakai API dan database yang sama, sehingga tidak ada rekap ganda.'
	);
}

/* ------------------------------------------------------------------ */
/* 3. Arsitektur                                                      */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'02 · Arsitektur',
		'Alur data dari perangkat ke laporan',
		'Backend Rust menjadi satu-satunya pintu validasi dan sumber kebenaran data.'
	);

	const lefts = [
		['A', 'Android', 'Kotlin · Compose · OkHttp · MediaPipe · WorkManager'],
		['B', 'Web personel', 'SvelteKit SPA · cookie httpOnly · Leaflet'],
		['C', 'Dashboard', 'Svelte 5 · SvelteKit · Tailwind · Leaflet']
	];
	lefts.forEach(([n, title, desc], i) => {
		const y = 1.5 + i * 1.05;
		rect(s, M, y, 3.05, 0.9, { fill: BG, line: 'C9D5E4', radius: 0.08 });
		numCircle(s, n, M + 0.14, y + 0.14, 0.26);
		txt(s, title, M + 0.48, y + 0.11, 2.4, 0.24, { size: 9.5, bold: true, color: NAVY });
		txt(s, desc, M + 0.48, y + 0.36, 2.42, 0.42, { size: 7.4, color: MUTED, line: 1.1 });
		hArrow(s, M + 3.1, y + 0.38, 0.18);
	});

	rect(s, 3.95, 1.5, 4.05, 3.72, { fill: NAVY, line: NAVY, radius: 0.1 });
	txt(s, 'REST API', 4.15, 1.66, 3.6, 0.22, {
		size: 8,
		bold: true,
		color: GOLD2,
		spacing: 1.6
	});
	txt(s, '/api/v1', 4.15, 1.88, 3.6, 0.46, { size: 21, bold: true, color: WHITE, fit: 'none' });
	txt(
		s,
		'Rust 1.99 · axum 0.8.9 · sqlx 0.9\nJWT access 15 menit + refresh 30 hari\nRBAC per satker · rate limit · audit middleware\nvalidasi geofence & kebijakan mock location di server',
		4.15,
		2.48,
		3.65,
		1.55,
		{ size: 8.2, color: 'B9CBE2', line: 1.3 }
	);
	chip(s, 'SQL literal', 4.15, 4.5, 1.0, 0.3, { fill: GOLD, line: GOLD, color: NAVY, size: 7 });
	chip(s, 'Idempoten', 5.23, 4.5, 1.0, 0.3, { fill: GOLD, line: GOLD, color: NAVY, size: 7 });
	chip(s, 'Teruji', 6.31, 4.5, 0.8, 0.3, { fill: GOLD, line: GOLD, color: NAVY, size: 7 });

	const rights = [
		['1', 'PostgreSQL 18', 'personel, absensi, strong point, audit'],
		['2', 'Berkas unggahan', 'selfie absensi, lampiran, foto profil'],
		['3', 'Chrome headless', 'ekspor PDF rekap, jadwal, detail'],
		['4', 'Audit log', 'semua POST/PUT/PATCH/DELETE']
	];
	rights.forEach(([n, title, desc], i) => {
		const y = 1.5 + i * 0.94;
		rect(s, 8.45, y, 3.38, 0.8, { fill: BG, line: 'C9D5E4', radius: 0.08 });
		numCircle(s, n, 8.57, y + 0.12, 0.24);
		txt(s, title, 8.88, y + 0.09, 2.8, 0.23, { size: 9, bold: true, color: NAVY });
		txt(s, desc, 8.88, y + 0.32, 2.82, 0.4, { size: 7.2, color: MUTED, line: 1.05 });
	});

	const bottom = [
		['Satu pintu validasi', 'Jarak, radius, jam sesi, dan status presensi diputuskan server — bukan aplikasi.'],
		['Tahan sinyal buruk', 'Absensi dan strong point masuk antrean lokal dengan client_uuid; kirim ulang tidak menggandakan data.'],
		['Siap VPS & Play Store', 'Deploy systemd + nginx mTLS; APK/AAB bertanda tangan; aset dan kebijakan privasi Play Store.']
	];
	bottom.forEach(([title, body], i) => {
		card(s, M + i * 4.15, 5.5, 3.93, 1.12, title, body, { size: 8, titleSize: 10 });
	});

	footer(s, 'SIAP Bali · Arsitektur', 3);
	s.addNotes(
		'Backend Rust/axum adalah satu-satunya pintu validasi. Perangkat tidak menentukan sah atau tidaknya absensi; server menghitung jarak, jam, radius, dan kebijakan mock location. Data pendukung: PostgreSQL, berkas unggahan, PDF via Chrome headless, dan audit log.'
	);
}

/* ------------------------------------------------------------------ */
/* 4. Peran & akses                                                   */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'03 · Pengguna',
		'Peran, cakupan, dan kanal akses',
		'12 peran ber-scope: setiap query difilter dengan cakupan satker pengguna.'
	);

	const data = [
		['Personel', 'Data sendiri', 'Absen, strong point, riwayat'],
		['Atasan Langsung', 'Satker + bawahan', 'Verifikasi absensi, kelola titik dinas'],
		['Pimpinan (Polda/Polres/Satker)', 'Satker + turunan', 'Dashboard, rekap, laporan, PDF'],
		['Admin Satker', 'Satu satker', 'Master data, jadwal, penempatan & titik (tanpa peta)'],
		['Admin Polres', 'Polres + turunan', 'Master data, jadwal, penempatan & titik (tanpa peta)'],
		['Admin Polda', 'Polda + turunan', 'Seluruh data & audit log'],
		['Admin Sistem', 'Semua', 'Akun admin, master global']
	];
	const rows = [
		['Peran', 'Cakupan data', 'Kemampuan utama'].map((t) => ({
			text: t,
			options: { bold: true, color: NAVY, fill: 'EEF3FA', fontSize: 8 }
		})),
		...data.map((r, i) =>
			r.map((t, j) => ({
				text: t,
				options: {
					bold: j === 0,
					color: j === 0 ? NAVY : '3B4A61',
					fill: i % 2 ? WHITE : 'F8FAFD',
					fontSize: 8
				}
			}))
		)
	];
	s.addTable(rows, {
		x: M,
		y: 1.5,
		w: 7.85,
		colW: [2.05, 2.1, 3.7],
		rowH: 0.42,
		fontFace: FONT,
		border: { type: 'solid', color: LINE, pt: 0.5 },
		margin: 0.05,
		valign: 'middle',
		autoPage: false
	});

	const cards = [
		['Struktur 3 level', 'Polda → Polres → Satker. Satker dapat berada langsung di bawah Polda atau di bawah Polres.'],
		['Kanal login', 'Admin → dashboard saja. Personel/atasan → Android atau web personel. Pimpinan → Android + dashboard.'],
		['Prinsip akses', 'Data hanya terlihat sesuai cakupan; personel tidak dapat membuka dashboard pimpinan atau data rekan.']
	];
	cards.forEach(([title, body], i) => {
		card(s, 8.65, 1.5 + i * 1.4, 4.13, 1.25, title, body, { size: 8.6, titleSize: 10.5 });
	});
	note(
		s,
		'Aturan teknis: setiap query difilter satker_id = ANY(cakupan); cakupan dihitung rekursif dari role pengguna. Personel biasa hanya menerima baris miliknya sendiri.',
		M,
		5.5,
		7.85,
		0.9
	);
	footer(s, 'SIAP Bali · Peran & akses', 4);
	s.addNotes(
		'Struktur organisasi Polda → Polres → Satker. Setiap peran punya cakupan satker. Admin hanya dashboard; personel/atasan hanya Android atau web personel. Ini mencegah personel melihat data rekan dan admin masuk dari kanal yang salah.'
	);
}

/* ------------------------------------------------------------------ */
/* 5. Login                                                           */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'04 · Masuk aplikasi',
		'Dari membuka aplikasi sampai beranda',
		'Sesi aman dengan access token pendek dan refresh token berotasi.'
	);

	const steps = [
		['Wizard izin pertama kali (Android)', 'Lokasi, kamera, notifikasi. Ditandai selesai di DataStore agar tidak muncul berulang.'],
		['Login NRP (personel) atau username (admin)', 'Parameter client menentukan kanal: web, android, atau personel_web.'],
		['Server memeriksa kanal & peran', 'Admin hanya web; Android hanya akun personel. Dashboard menolak akun tanpa role admin/pimpinan (403).'],
		['Terbitkan sesi', 'Access token 15 menit; refresh token 30 hari dengan rotasi. Logout mencabut token.'],
		['Beranda atau dashboard', 'Android menampilkan kehadiran hari ini dan sesi strong point; dashboard menampilkan ringkasan kehadiran & peta.']
	];
	let y = 1.45;
	steps.forEach(([title, desc], i) => {
		step(s, i + 1, title, desc, M, y, 7.0, 0.8, { gold: i === 4 });
		if (i < steps.length - 1) vArrow(s, M + 0.14, y + 0.33, 0.43);
		y += 0.87;
	});
	note(
		s,
		'Perlindungan: maksimal 5 percobaan login per menit per IP → HTTP 429 + Retry-After. Pesan gagal login dibuat seragam.',
		M,
		5.9,
		7.0,
		0.8
	);

	img(s, '00-login.png', 8.05, 1.42, 4.75, 1.6, 'Login dashboard admin/pimpinan — logo SIAP Bali, kolom username/NRP, dan tautan kebijakan privasi.');
	card(s, 8.05, 4.95, 2.3, 1.0, 'Access token', 'Hanya di memori aplikasi/browser', {
		size: 8,
		titleSize: 9.5
	});
	card(s, 10.5, 4.95, 2.3, 1.0, 'Refresh token', 'Cookie httpOnly (web) atau DataStore (Android)', {
		size: 8,
		titleSize: 9.5
	});
	footer(s, 'SIAP Bali · Alur login', 5);
	s.addNotes(
		'Wizard izin muncul sekali di Android: lokasi, kamera, notifikasi. Login memakai NRP atau username; server memeriksa kanal dan peran. Access token 15 menit, refresh 30 hari berotasi; login dibatasi 5 kali per menit per IP.'
	);
}

/* ------------------------------------------------------------------ */
/* 6. Absensi harian                                                  */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'05 · Absensi harian',
		'Status → GPS → selfie → kirim',
		'Satu wizard di Android; server tetap menjadi penentu sah atau tidaknya absensi.'
	);

	const steps = [
		['Pilih status kehadiran', 'Dinas Kantor, Dinas Luar, PH, Piket/Shift, Operasi/Pam, Cuti, Izin, Sakit, atau Tanpa Keterangan.'],
		['Validasi lokasi', 'Aplikasi mengambil GPS, menampilkan peta OSM, titik dinas terdekat, radius, jarak, dan akurasi. Server menghitung ulang dengan Haversine + toleransi akurasi.'],
		['Selfie wajib untuk status presensi', 'MediaPipe mendeteksi wajah di perangkat, foto dipotong, diperkecil maks. 640 px JPEG, lalu dikirim base64. Cuti/izin/sakit tanpa selfie.'],
		['Kirim atau simpan offline', 'Dalam radius → tersimpan. Di luar radius → HTTP 422 dengan jarak aktual. Tanpa sinyal → antrean lokal dan dikirim otomatis.'],
		['Tandai & verifikasi', 'Offline, mock location, akurasi > 100 m, atau tanpa keterangan ditandai perlu_verifikasi untuk atasan.']
	];
	let y = 1.42;
	steps.forEach(([title, desc], i) => {
		step(s, i + 1, title, desc, M, y, 6.5, 0.82, { gold: i === 4, descSize: 8.4 });
		if (i < steps.length - 1) vArrow(s, M + 0.14, y + 0.33, 0.44);
		y += 0.86;
	});
	note(
		s,
		'Aturan hari: satu absen masuk dan satu absen pulang per hari. Dinas Luar wajib check-in dan check-out. Piket/Operasi lintas hari ditutup pada scan berikutnya; tanpa check-out, hari itu dihitung tidak absen.',
		M,
		5.95,
		6.5,
		0.82
	);

	phone(s, 'android-2-absensi.png', 7.55, 1.33, 2.05, 'Tab Absensi');
	phone(s, 'android-3-validasi-gps.png', 9.95, 1.33, 2.05, 'Validasi GPS & radius');
	footer(s, 'SIAP Bali · Absensi harian', 6);
	s.addNotes(
		'Alur absensi: status → GPS → selfie → kirim. GPS menampilkan peta, titik terdekat, radius, jarak, dan akurasi. Selfie wajib untuk status presensi; cuti/izin/sakit tidak. Di luar radius ditolak 422; tanpa sinyal masuk antrean offline. Data offline/mock/akurasi rendah ditandai perlu verifikasi atasan.'
	);
}

/* ------------------------------------------------------------------ */
/* 7. Tampilan Android                                                */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'06 · Tampilan Android',
		'Alur personel dalam empat layar',
		'Tab hanya Beranda dan Absensi; strong point diproses lewat wizard absensi yang sama.'
	);

	const phones = [
		['android-1-beranda.png', '1 · Beranda'],
		['android-2-absensi.png', '2 · Mulai absensi'],
		['android-3-validasi-gps.png', '3 · Lokasi tervalidasi'],
		['android-4-riwayat.png', '4 · Riwayat per tanggal']
	];
	const xs = [2.05, 4.6, 7.15, 9.7];
	phones.forEach(([file, cap], i) => phone(s, file, xs[i], 1.3, 1.6, cap));

	const notes = [
		['Beranda kontekstual', 'Jam server WITA, status masuk/pulang hari ini, dan sesi strong point yang harus dijalankan.'],
		['Offline-first', 'Data yang gagal terkirim disimpan di perangkat dan dikirim ulang dengan client_uuid — tidak dobel.'],
		['Riwayat satu baris per hari', 'Menggabungkan absensi masuk/pulang, status, dan sesi strong point; filter tanggal awal–akhir bulan.']
	];
	notes.forEach(([title, body], i) => {
		card(s, M + i * 4.15, 5.24, 3.93, 1.2, title, body, { size: 8.2, titleSize: 10 });
	});
	footer(s, 'SIAP Bali · Android', 7);
	s.addNotes(
		'Empat layar: Beranda, mulai absensi, validasi GPS, dan riwayat. Riwayat disusun satu baris per tanggal, menggabungkan absensi dan strong point. Jam mengikuti server WITA dan disinkronkan berkala.'
	);
}

/* ------------------------------------------------------------------ */
/* 8. Strong point — pengelolaan                                      */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'07 · Strong point',
		'Menyusun strong point: titik → anggota → jadwal',
		'Titik dapat dimiliki Polda/Polres/satker; satu anggota dapat ditempatkan pada beberapa titik.'
	);

	const nodes = [
		['Titik strong point', 'Dibuat sesuai cakupan (Polda/Polres/satker), radius default 20 m.'],
		['Penempatan anggota', 'Satu anggota dapat memiliki beberapa titik; tanpa riwayat tanggal.'],
		['Jadwal bulanan', 'Sesi pagi/sore, jam, regu, anggota; titik dipilih dari penempatan.'],
		['Salin / fallback', 'Salin bulan lalu; jika lupa, sistem memakai jadwal bulan terakhir.']
	];
	let x = M;
	nodes.forEach(([title, desc], i) => {
		flowNode(s, i + 1, title, desc, x, 1.42, 2.9, 1.0);
		if (i < nodes.length - 1) hArrow(s, x + 2.95, 1.85, 0.18);
		x += 3.1;
	});

	img(
		s,
		'05-ph-jadwal.png',
		M,
		2.65,
		6.3,
		1.6,
		'Tab Jadwal — matriks anggota × tanggal, sesi P (pagi) dan S (sore), dengan pengingat menyusun bulan berikutnya.'
	);

	const cards = [
		['Pengingat bulan depan', 'Dashboard mengingatkan sebelum tanggal 1. Jadwal bulan berjalan dapat disalin lewat POST /ph/jadwal/salin.'],
		['Satu jadwal = satu sesi + satu titik', 'Check-in dibuka 30 menit sebelum jam mulai dan ditolak setelah jam selesai. Check-out sesi sampai 23:59.'],
		['Lima tab pengelolaan', 'Jadwal, Rekap, Rekap Harian, Penempatan Anggota, dan Titik Strong Point — semua dengan filter satker dan pencarian.']
	];
	cards.forEach(([title, body], i) => {
		card(s, 7.05, 2.65 + i * 1.32, 5.73, 1.18, title, body, { size: 8.6, titleSize: 10.5 });
	});
	footer(s, 'SIAP Bali · Strong point — pengelolaan', 8);
	s.addNotes(
		'Titik strong point dapat dimiliki Polda, Polres, atau satker. Satu anggota dapat ditempatkan pada beberapa titik. Jadwal disusun per bulan: sesi pagi/sore, jam, regu, dan anggota. Bila lupa menyusun, sistem menyalin jadwal bulan terakhir dan menandainya.'
	);
}

/* ------------------------------------------------------------------ */
/* 9. Strong point — pelaksanaan                                      */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'08 · Strong point',
		'Pelaksanaan, keterlambatan, dan rekap',
		'Setiap sesi menghasilkan bukti check-in/out yang dapat ditelusuri hingga PDF.'
	);

	img(
		s,
		'07-ph-harian.png',
		M,
		1.4,
		7.15,
		1.6,
		'Rekap Harian Strong Point — kartu ringkasan, daftar personel per sesi, badge Lengkap/TC/TA, dan total telat.'
	);

	const steps = [
		['Check-in sesi', 'Wajib koordinat & dalam radius titik. Setelah jam mulai → menit_telat.'],
		['Check-out sesi', 'Sebelum jam selesai → menit_pulang_cepat. Check-out sampai 23:59.'],
		['Status sesi', 'Lengkap (CI+CO), TC (hanya check-in), TA (tidak strong point).'],
		['Rekap & PDF', 'Ringkasan per personel, matriks harian, detail per orang; ekspor A4 landscape dibagi per minggu.']
	];
	let y = 1.42;
	steps.forEach(([title, desc], i) => {
		step(s, i + 1, title, desc, 7.95, y, 4.8, 0.78, { gold: i === 3, descSize: 8.4 });
		y += 0.84;
	});
	note(
		s,
		'Kehadiran tercermin ke absensi: check-in strong point dicatat sebagai status PH, sehingga ikut dihitung hadir, telat, dan pulang cepat pada rekap kehadiran.',
		7.95,
		4.95,
		4.8,
		1.05
	);
	footer(s, 'SIAP Bali · Strong point — pelaksanaan', 9);
	s.addNotes(
		'Check-in dibuka 30 menit sebelum jam mulai; check-out sampai 23:59. Telat dan pulang cepat dihitung per sesi. Badge Lengkap/TC/TA memudahkan pemantauan. Kehadiran strong point tercermin ke absensi harian sebagai status PH.'
	);
}

/* ------------------------------------------------------------------ */
/* 10. Dashboard pimpinan                                             */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'09 · Dashboard pimpinan',
		'Kondisi kehadiran dalam satu layar',
		'Filter tanggal & satker, kartu ringkasan, peta absensi dan strong point dalam tab terpisah, serta peringatan jadwal.'
	);

	const iw = 8.4;
	const ih = iw / 1.6;
	img(s, '01-dashboard.png', M, 1.4, iw, 1.6, null);

	const pins = [
		[0.94, 0.12, 1],
		[0.17, 0.22, 2],
		[0.96, 0.28, 3],
		[0.57, 0.66, 4]
	];
	for (const [px, py, n] of pins) {
		const cx = M + px * iw;
		const cy = 1.4 + py * ih;
		numCircle(s, n, cx - 0.15, cy - 0.15, 0.3, { fill: GOLD, color: NAVY, size: 9 });
	}
	txt(s, 'Peta dua tab — Peta Absensi & Peta Strong Point, ikon satker, titik dinas, dan radius.', M, 1.4 + ih + 0.08, iw, 0.28, {
		size: 7.4,
		color: MUTED
	});

	const items = [
		['Peringatan jadwal', 'Sistem mengingatkan bila jadwal strong point bulan depan belum disusun.'],
		['Filter tanggal & satker', 'Pimpinan dapat melihat seluruh satker atau satu satker pada tanggal tertentu.'],
		['Kartu ringkasan', 'Total personel, hadir, belum absen, telat, sesi strong point, serta cuti/izin/sakit.'],
		['Peta dua tab + ikon satker', 'Tab Peta Absensi dan Peta Strong Point; marker memakai ikon satker yang diunggah admin, satker tanpa ikon memakai marker bawaan.']
	];
	let y = 1.45;
	items.forEach(([title, desc], i) => {
		numCircle(s, i + 1, 9.25, y, 0.3);
		txt(s, title, 9.68, y - 0.02, 3.1, 0.27, { size: 10.2, bold: true, color: NAVY });
		txt(s, desc, 9.68, y + 0.26, 3.1, 0.75, { size: 8.3, color: MUTED, line: 1.15 });
		y += 1.2;
	});
	footer(s, 'SIAP Bali · Dashboard pimpinan', 10);
	s.addNotes(
		'Filter tanggal dan satker, lalu baca kartu ringkasan. Peta dipisah menjadi tab Peta Absensi dan Peta Strong Point. Marker memakai ikon satker yang diunggah admin; satker tanpa ikon memakai marker bawaan. Titik dinas dan radius tetap ditampilkan. Peringatan jadwal bulan depan muncul otomatis.'
	);
}

/* ------------------------------------------------------------------ */
/* 11. Rekap & laporan                                                */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'10 · Rekap & laporan',
		'Dari data harian menjadi laporan siap tanda tangan',
		'Rekap memakai rentang tanggal; PDF dihasilkan server dengan kop Polda Bali.'
	);

	img(
		s,
		'02-rekap-kehadiran.png',
		M,
		1.4,
		6.05,
		1.6,
		'Rekap Kehadiran — kartu total periode + matriks harian per personel (maks. 31 hari).'
	);
	img(
		s,
		'03-rekap-harian.png',
		6.73,
		1.4,
		6.05,
		1.6,
		'Rekap Harian — ringkasan satu tanggal: tidak absen, jadwal PH, sudah/belum PH, DK/DL/piket/operasi.'
	);

	const cards = [
		['4 tab absensi', 'Rekap Kehadiran, Rekap Harian, Verifikasi, Detail per Orang'],
		['Klik sel → lokasi', 'Modal alamat (Nominatim) + peta Leaflet serta rincian sesi'],
		['Export PDF', 'Ringkasan & matriks harian; verifikasi dan detail per orang'],
		['Galeri selfie', 'Bukti foto absensi dapat dilihat sesuai pemilik/cakupan satker']
	];
	cards.forEach(([title, body], i) => {
		card(s, M + i * 3.1, 5.62, 2.93, 1.0, title, body, { size: 8, titleSize: 9.8 });
	});
	footer(s, 'SIAP Bali · Rekap & laporan', 11);
	s.addNotes(
		'Rekap memakai rentang tanggal, bukan periode bulanan. Ada empat tab: Rekap Kehadiran, Rekap Harian, Verifikasi, dan Detail per Orang. Klik sel membuka lokasi dan rincian sesi. PDF ringkasan/matriks dihasilkan server dengan kop Polda Bali.'
	);
}

/* ------------------------------------------------------------------ */
/* 12. Master data                                                    */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'11 · Master data',
		'Fondasi data sebelum absensi berjalan',
		'Admin menyiapkan organisasi, titik lokasi, kalender, dan akun pengelola.'
	);

	img(
		s,
		'09-titik-dinas.png',
		M,
		1.4,
		6.05,
		1.6,
		'Titik Dinas — koordinat, radius, status aktif; form memakai peta OSM/satelit dan pencarian alamat.'
	);
	img(
		s,
		'10-satker-jam-kerja.png',
		6.73,
		1.4,
		6.05,
		1.6,
		'Satker & Jam Kerja — struktur 3 level, ikon marker peta, zona waktu WITA, hari kerja, dan Sabtu setengah hari.'
	);

	const cards = [
		['Hari libur', 'Nasional/cuti bersama & khusus satker; otomatis netral di penilaian'],
		['Data personel', 'NRP, pangkat (combobox), satker, atasan langsung, role & cakupan'],
		['Akun admin', 'Username tanpa NRP, pemisahan akun dari personel'],
		['Ikon satker', 'Unggah logo per satker sebagai marker peta; tanpa ikon memakai marker bawaan']
	];
	cards.forEach(([title, body], i) => {
		card(s, M + i * 3.1, 5.62, 2.93, 1.0, title, body, { size: 8, titleSize: 9.8 });
	});
	footer(s, 'SIAP Bali · Master data', 12);
	s.addNotes(
		'Satker dan jam kerja mengatur zona waktu, hari kerja, dan Sabtu setengah hari. Admin dapat mengunggah ikon satker yang dipakai sebagai marker pada peta dashboard; satker tanpa ikon memakai marker bawaan. Titik dinas memuat koordinat, radius, peta OSM/satelit, dan pencarian alamat. Hari libur, data personel, dan akun admin dikelola terpisah.'
	);
}

/* ------------------------------------------------------------------ */
/* 13. Tracking                                                       */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'12 · Pemantauan',
		'Tracking lokasi & pengawasan personel',
		'Lokasi terakhir dikirim otomatis tiap jam oleh WorkManager, tanpa push server.'
	);

	img(
		s,
		'12-tracking.png',
		M,
		1.4,
		8.25,
		1.6,
		'Halaman Tracking — total anggota, sudah/belum mengirim lokasi, peta lokasi terakhir, auto-refresh 60 detik.'
	);

	const cards = [
		['Kirim tiap 1 jam', 'WorkManager periodik + pengiriman segera setelah login. Tidak memerlukan koneksi permanen.'],
		['Sesuai cakupan', 'Atasan/pimpinan/admin hanya melihat lokasi personel dalam cakupan satkernya.'],
		['Transparan ke pengguna', 'Izin lokasi latar belakang dijelaskan di wizard dan kartu status pada Profil.']
	];
	cards.forEach(([title, body], i) => {
		card(s, 9.05, 1.4 + i * 1.2, 3.73, 1.08, title, body, { size: 8.2, titleSize: 10 });
	});
	rect(s, 9.05, 5.0, 3.73, 1.1, { fill: 'FFF8E1', line: 'F3CF74', radius: 0.09 });
	txt(s, '▶ Video demo tracking (32 detik)', 9.23, 5.12, 3.4, 0.3, {
		size: 9.5,
		bold: true,
		color: '6B4E05'
	});
	txt(s, 'Wizard izin → pengaturan “Allow all the time” → dashboard Tracking.', 9.23, 5.42, 3.4, 0.55, {
		size: 8,
		color: '8A6D1F',
		line: 1.15
	});
	footer(s, 'SIAP Bali · Tracking', 13);
	s.addNotes(
		'Android mengirim lokasi tiap jam lewat WorkManager, tanpa push server. Dashboard menampilkan lokasi terakhir sesuai cakupan satker dan refresh 60 detik. Izin lokasi latar belakang dijelaskan ke pengguna. Video demo tersedia di docs/paparan/tracking-demo.mp4.'
	);
}

/* ------------------------------------------------------------------ */
/* 14. Keamanan                                                        */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'13 · Keamanan & kepatuhan',
		'Kepercayaan data dibangun berlapis',
		'Validasi di server, jejak audit menyeluruh, dan pembatasan akses per satker.'
	);

	const cards = [
		['JWT + rotasi refresh', 'Access 15 menit; refresh 30 hari; logout mencabut sesi.'],
		['RBAC per satker', 'Setiap query difilter cakupan; personel hanya data sendiri.'],
		['Geofence di server', 'Jarak dan radius dihitung ulang; di luar radius → 422.'],
		['Kebijakan fake GPS', 'flag saat development, reject di produksi.'],
		['Idempotensi', 'client_uuid mencegah data ganda saat kirim ulang.'],
		['Audit semua mutasi', 'Aktor, aksi, entitas, IP, user agent, status, before/after.'],
		['Rate limit login', '5 percobaan/menit/IP → 429 + Retry-After.'],
		['Berkas terlindungi', 'Selfie/lampiran dicek kepemilikan atau cakupan satker.']
	];
	cards.forEach(([title, body], i) => {
		const col = i % 2;
		const row = Math.floor(i / 2);
		card(s, M + col * 3.62, 1.4 + row * 1.07, 3.45, 0.95, title, body, {
			size: 7.8,
			titleSize: 9.3
		});
	});

	img(
		s,
		'13-audit-log.png',
		7.95,
		1.4,
		4.83,
		1.6,
		'Audit Log — filter entitas, pelaku, dan rentang tanggal; detail before/after.'
	);

	note(
		s,
		'Privasi data: selfie dan lokasi hanya dipakai untuk keperluan absensi; akses dibatasi pemilik data dan pengelola dalam cakupan satker. Kebijakan privasi dan prosedur hapus data tersedia untuk Google Play.',
		M,
		5.75,
		CW,
		0.8
	);
	footer(s, 'SIAP Bali · Keamanan', 14);
	s.addNotes(
		'Validasi server, RBAC per satker, rate limit login. Kebijakan fake GPS: flag untuk development, reject untuk produksi. Semua mutasi tercatat di audit log: aktor, IP, status, before/after. Berkas hanya dapat diakses pemilik atau pengelola dalam cakupan satker.'
	);
}

/* ------------------------------------------------------------------ */
/* 15. End-to-end                                                     */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'14 · Alur end-to-end',
		'Dari penyiapan admin sampai laporan pimpinan',
		'Empat lintasan kerja yang bertemu di satu API dan satu database.'
	);

	const lanes = [
		{
			label: 'Admin',
			color: NAVY,
			nodes: [
				['Satker, jam kerja, hari libur', 'struktur 3 level & kalender'],
				['Titik dinas & strong point', 'koordinat, radius, peta'],
				['Personel & penempatan', 'satu anggota satu titik'],
				['Jadwal bulanan', 'sesi, jam, regu, salin/fallback']
			]
		},
		{
			label: 'Personel',
			color: NAVY3,
			nodes: [
				['Login & wizard izin', 'Android / web personel'],
				['Absensi harian', 'status → GPS → selfie'],
				['Strong point', 'check-in & check-out sesi'],
				['Riwayat & pengingat', 'satu baris per tanggal']
			]
		},
		{
			label: 'Server',
			color: '2F6F5E',
			nodes: [
				['Validasi', 'radius, jam, mock, izin kanal'],
				['Simpan & tandai', 'offline/mock → perlu verifikasi'],
				['Hitung waktu', 'telat, pulang cepat, TC/TA'],
				['Audit & simpan berkas', 'jejak mutasi + selfie']
			]
		},
		{
			label: 'Pimpinan',
			color: '7A5A12',
			nodes: [
				['Dashboard harian', 'kartu + peta + filter satker'],
				['Verifikasi', 'data offline/mock'],
				['Rekap rentang tanggal', 'kehadiran & strong point'],
				['Laporan PDF / tindak lanjut', 'siap dicetak & diarsipkan', true]
			]
		}
	];

	const laneX = M;
	const laneW = 1.0;
	const nodeX = 1.7;
	const nodeW = 2.63;
	const nodeGap = 0.18;
	const laneH = 0.9;
	const laneGap = 0.16;
	let laneY = 1.36;
	lanes.forEach((lane) => {
		rect(s, laneX, laneY, laneW, laneH, { fill: lane.color, line: lane.color, radius: 0.07 });
		txt(s, lane.label, laneX, laneY, laneW, laneH, {
			size: 8.4,
			bold: true,
			color: WHITE,
			align: 'center',
			valign: 'middle',
			fit: 'shrink'
		});
		lane.nodes.forEach(([title, desc, gold], i) => {
			const x = nodeX + i * (nodeW + nodeGap);
			flowNode(s, i + 1, title, desc, x, laneY, nodeW, laneH, {
				gold: !!gold,
				titleSize: 8.3,
				descSize: 6.8
			});
			if (i < lane.nodes.length - 1) hArrow(s, x + nodeW + 0.005, laneY + laneH / 2 - 0.07, 0.15);
		});
		laneY += laneH + laneGap;
	});

	note(
		s,
		'Hasil akhir: satu catatan kehadiran yang objektif (lokasi + waktu + selfie), satu rekap strong point yang terukur, dan satu laporan yang dapat ditelusuri sampai bukti per kejadian.',
		M,
		5.72,
		CW,
		0.8
	);
	footer(s, 'SIAP Bali · Alur end-to-end', 15);
	s.addNotes(
		'Empat lintasan: Admin menyiapkan, Personel melaksanakan, Server memvalidasi dan menghitung, Pimpinan memantau dan membuat laporan. Ujungnya: catatan kehadiran objektif, rekap strong point terukur, dan laporan PDF.'
	);
}

/* ------------------------------------------------------------------ */
/* 16. Status                                                         */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: WHITE };
	header(
		s,
		'15 · Status implementasi',
		'Sudah berjalan dan terverifikasi',
		'Angka dari lingkungan demo development, 4 Desember 2026.'
	);

	const stats = [
		['1 / 9 / 21', 'Polda / Polres / Satker pada seed demo', GOLD],
		['145', 'Personel + 5 akun admin pengelola', GREEN],
		['±96', 'Endpoint API terdokumentasi di openapi.json', BLUE],
		['40', 'Unit test backend (scoring, auth, validasi)', ROSE],
		['89', 'Cek API end-to-end pada database uji', GOLD],
		['±32 MB', 'AAB release bertanda tangan, siap Play Store', GREEN]
	];
	stats.forEach(([value, label, accent], i) => {
		const col = i % 3;
		const row = Math.floor(i / 3);
		statCard(s, M + col * 4.15, 1.42 + row * 1.62, 3.93, 1.5, value, label, accent);
	});

	const bullets = [
		['Dashboard & web personel lulus bun run check dan build.', 'APK debug, AAB release, dan keystore release teruji.'],
		['Deploy VPS: systemd, nginx mTLS, dan panduan docs/deploy-vps.md.', 'Seed demo lengkap: absensi, jadwal strong point, lampiran PDF/PNG.'],
		['Play Store: aset store, kebijakan privasi & hapus data tersedia.', 'Audit log, rate limit, dan peta dashboard diuji Chrome headless.']
	];
	let bx = M;
	for (let col = 0; col < 2; col++) {
		let by = 4.9;
		for (let row = 0; row < 3; row++) {
			txt(s, `•  ${bullets[row][col]}`, bx, by, 5.95, 0.28, {
				size: 8.4,
				color: '3B4A61',
				fit: 'shrink'
			});
			by += 0.3;
		}
		bx += 6.1;
	}

	note(
		s,
		'Fokus aktif: absensi kehadiran dan strong point. Modul rencana/hasil/output, periode, dan penilaian 20/20/30/30 tetap tersimpan di kode dan database, tetapi menu serta navigasinya dinonaktifkan sampai ada keputusan produk berikutnya.',
		M,
		6.0,
		CW,
		0.8
	);
	footer(s, 'SIAP Bali · Status', 16);
	s.addNotes(
		'Demo: 1 Polda, 9 Polres, 21 Satker, 145 personel, 5 admin. ±96 endpoint terdokumentasi, 40 unit test, 89 cek API. AAB release ±32 MB siap Play Store; deploy VPS systemd + nginx mTLS. Modul kinerja/periode masih dorman; kode dan data dipertahankan.'
	);
}

/* ------------------------------------------------------------------ */
/* 17. Penutup                                                        */
/* ------------------------------------------------------------------ */
{
	const s = pptx.addSlide();
	s.background = { color: NAVY };
	s.addShape(S.ellipse, {
		x: 10.4,
		y: -1.6,
		w: 4.4,
		h: 4.4,
		fill: { color: NAVY, transparency: 100 },
		line: { color: '1B4F86', width: 20, transparency: 45 }
	});

	rect(s, M, 0.72, 0.3, 0.05, { fill: GOLD, line: GOLD, radius: 0.02 });
	txt(s, 'PENUTUP', 0.95, 0.61, 3, 0.25, {
		size: 8.8,
		bold: true,
		color: GOLD2,
		spacing: 1.8
	});
	txt(s, 'Terima kasih', M, 0.95, 8, 0.75, { size: 40, bold: true, color: WHITE, fit: 'none' });
	rect(s, M, 1.83, 1.0, 0.06, { fill: GOLD, line: GOLD, radius: 0.03 });
	txt(
		s,
		'SIAP Bali menyatukan absensi berbasis lokasi, strong point, dan pelaporan dalam satu alur digital yang dapat diaudit — dari personel di lapangan sampai pimpinan di meja kerja.',
		M,
		2.1,
		10.6,
		0.8,
		{ size: 11.8, color: 'C7D8EC', line: 1.3 }
	);

	const sums = [
		['Absensi objektif', 'Lokasi, waktu, dan selfie tercatat di server.'],
		['Strong point terukur', 'Sesi, telat, dan pulang cepat dapat ditelusuri.'],
		['Laporan siap pakai', 'Rekap dan PDF tanpa rekap manual.']
	];
	sums.forEach(([title, body], i) => {
		const x = M + i * 3.12;
		rect(s, x, 3.25, 2.95, 0.95, {
			fill: '173A63',
			line: '2A4A73',
			radius: 0.08,
			transparency: 10
		});
		txt(s, title, x + 0.16, 3.37, 2.63, 0.24, { size: 9.5, bold: true, color: GOLD2 });
		txt(s, body, x + 0.16, 3.63, 2.63, 0.48, { size: 8, color: 'C7D8EC', line: 1.12 });
	});

	txt(s, 'LANGKAH BERIKUTNYA', M, 4.55, 5, 0.24, {
		size: 8.4,
		bold: true,
		color: GOLD2,
		spacing: 1.6
	});
	const nexts = [
		['Verifikasi identitas selfie', 1.95],
		['Push notification (FCM)', 1.8],
		['Ekspor CSV strong point', 1.85],
		['Integrasi SSO/AD Polri', 1.75]
	];
	let nx = M;
	for (const [label, cw] of nexts) {
		rect(s, nx, 4.85, cw, 0.38, {
			fill: '173A63',
			line: '2A4A73',
			radius: 0.19,
			transparency: 10
		});
		txt(s, label, nx, 4.85, cw, 0.38, {
			size: 7.6,
			bold: true,
			color: 'DCE8F6',
			align: 'center',
			valign: 'middle',
			fit: 'shrink'
		});
		nx += cw + 0.14;
	}

	s.addImage({ path: `${IMG}/logo-512.png`, x: M, y: 5.6, w: 0.85, h: 0.84 });
	txt(s, 'SIAP Bali', 1.55, 5.72, 4, 0.3, { size: 14, bold: true, color: WHITE });
	txt(s, 'Sistem Informasi Absensi Personel Bali', 1.55, 6.04, 5, 0.24, {
		size: 8.2,
		color: 'B9CBE2'
	});

	line(s, M, 6.95, CW, 0, { color: '2A4A73', width: 0.75 });
	txt(s, 'Polda Bali · 2026', M, 7.02, 6, 0.22, { size: 7.4, color: '94ADC9' });
	txt(s, `17 / ${TOTAL}`, W - M - 1.2, 7.02, 1.2, 0.22, {
		size: 7.4,
		color: '94ADC9',
		align: 'right'
	});
	s.addNotes(
		'Nilai utama: absensi objektif, strong point terukur, dan laporan siap pakai. Langkah berikutnya: verifikasi identitas selfie, push FCM, ekspor CSV, dan integrasi SSO/AD Polri. Terima kasih.'
	);
}

/* ------------------------------------------------------------------ */
await pptx.writeFile({ fileName: OUT });
console.log('PPTX ditulis:', OUT);
