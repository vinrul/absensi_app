// Ambil tangkapan layar dashboard lewat Chrome headless + DevTools Protocol.
// Jalankan dari akar repo:  bun tools/paparan/screenshot.mjs
import { mkdir } from 'node:fs/promises';

const CHROME = 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';
const PORT = 9333;
const BASE = process.env.PAPARAN_BASE ?? 'http://localhost:5173';
const ROOT = `${import.meta.dir}/../..`;
const OUT = `${ROOT}/docs/paparan/img`;
const PROFIL = `${ROOT}/.zed-tmp-chrome-paparan-${Date.now()}`;

await mkdir(OUT, { recursive: true });

const chrome = Bun.spawn(
	[
		CHROME,
		'--headless=new',
		`--remote-debugging-port=${PORT}`,
		`--user-data-dir=${PROFIL}`,
		'--no-first-run',
		'--no-default-browser-check',
		'--disable-gpu',
		'--hide-scrollbars',
		'--window-size=1600,1000',
		'--force-device-scale-factor=1',
		'about:blank'
	],
	{ stdout: 'ignore', stderr: 'ignore' }
);

async function tungguPort() {
	for (let i = 0; i < 100; i++) {
		try {
			const res = await fetch(`http://127.0.0.1:${PORT}/json/version`);
			if (res.ok) return await res.json();
		} catch {}
		await Bun.sleep(200);
	}
	throw new Error('Chrome DevTools tidak siap');
}

const versi = await tungguPort();
console.log('Chrome', versi.Browser);

const target = await (
	await fetch(`http://127.0.0.1:${PORT}/json/new?about:blank`, { method: 'PUT' })
).json();

const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve, reject) => {
	ws.onopen = resolve;
	ws.onerror = reject;
});

let nextId = 0;
const pending = new Map();

ws.onmessage = (event) => {
	const pesan = JSON.parse(event.data);
	if (pesan.id && pending.has(pesan.id)) {
		const { resolve, reject } = pending.get(pesan.id);
		pending.delete(pesan.id);
		if (pesan.error) reject(new Error(`${pesan.error.message} (${pesan.error.code})`));
		else resolve(pesan.result);
	}
};

function kirim(method, params = {}) {
	const id = ++nextId;
	return new Promise((resolve, reject) => {
		pending.set(id, { resolve, reject });
		ws.send(JSON.stringify({ id, method, params }));
	});
}

async function evaluasi(expression) {
	const hasil = await kirim('Runtime.evaluate', {
		expression,
		awaitPromise: true,
		returnByValue: true
	});
	if (hasil.exceptionDetails) {
		throw new Error(hasil.exceptionDetails.exception?.description ?? 'Evaluasi gagal');
	}
	return hasil.result.value;
}

async function tunggu(expression, batasMs = 30000) {
	const mulai = Date.now();
	while (Date.now() - mulai < batasMs) {
		if (await evaluasi(`!!(${expression})`)) return;
		await Bun.sleep(250);
	}
	throw new Error(`Timeout menunggu: ${expression}`);
}

// Samakan jam browser dengan jam server palsu (4 Des 2026 09:30 WITA).
const skripJam = `
(() => {
	const PALSU = new Date('2026-12-04T09:30:00+08:00').getTime();
	const Asli = Date;
	const selisih = PALSU - Asli.now();
	class TanggalPalsu extends Asli {
		constructor(...args) {
			if (args.length === 0) super(Asli.now() + selisih);
			else super(...args);
		}
		static now() { return Asli.now() + selisih; }
	}
	window.Date = TanggalPalsu;
})();
`;

await kirim('Page.enable');
await kirim('Runtime.enable');
await kirim('Emulation.setDeviceMetricsOverride', {
	width: 1600,
	height: 1000,
	deviceScaleFactor: 1,
	mobile: false
});
await kirim('Page.addScriptToEvaluateOnNewDocument', { source: skripJam });

async function buka(path, jeda = 4500, siap = `document.body.innerText.trim().length > 80`) {
	await kirim('Page.navigate', { url: `${BASE}${path}` });
	await tunggu(`document.readyState === 'complete'`, 30000);
	await tunggu(siap, 45000);
	await Bun.sleep(jeda);
}

async function potret(nama) {
	await evaluasi(`
(() => {
	for (const el of document.querySelectorAll('span')) {
		if (el.textContent.trim() === 'PALSU') el.style.display = 'none';
	}
	return true;
})();
`);
	const hasil = await kirim('Page.captureScreenshot', {
		format: 'png',
		captureBeyondViewport: false
	});
	await Bun.write(`${OUT}/${nama}.png`, Buffer.from(hasil.data, 'base64'));
	console.log('  ✓', nama);
}

const hanya = process.argv.slice(2);

console.log('Membuka halaman login…');
await buka('/login', 1500, `document.querySelector('#nrp') || location.pathname === '/dashboard'`);
if (hanya.length === 0) await potret('00-login');

const perluLogin = await evaluasi(`!!document.querySelector('#nrp')`);
if (perluLogin) {
	console.log('Login sebagai superuser…');
	await evaluasi(`
(() => {
	const isi = (el, nilai) => {
		const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
		setter.call(el, nilai);
		el.dispatchEvent(new Event('input', { bubbles: true }));
	};
	isi(document.querySelector('#nrp'), 'superuser');
	isi(document.querySelector('#password'), 'Superuser#2026');
	document.querySelector('form').requestSubmit();
	return true;
})();
`);
} else {
	console.log('Sesi lama dipulihkan dari profil.');
}
await tunggu(`location.pathname === '/dashboard'`, 45000);
console.log('  ✓ login berhasil');

const halaman = [
	['/dashboard', '01-dashboard', 6500],
	['/absensi/rekap?tab=rekap', '02-rekap-kehadiran', 5500],
	['/absensi/rekap?tab=harian', '03-rekap-harian', 5500],
	['/absensi/rekap?tab=verifikasi', '04-verifikasi', 4500],
	['/ph?tab=jadwal', '05-ph-jadwal', 4500],
	['/ph?tab=rekap', '06-ph-rekap', 5500],
	['/ph?tab=harian', '07-ph-harian', 5500],
	['/personel', '08-data-personel', 4000],
	['/absensi/titik-dinas', '09-titik-dinas', 5000],
	['/satker', '10-satker-jam-kerja', 3500],
	['/admin', '11-akun-admin', 3500],
	['/tracking', '12-tracking', 5500],
	['/audit', '13-audit-log', 3500],
	['/libur', '14-hari-libur', 3500],
	['/profil', '15-profil', 3500]
];

for (const [path, nama, jeda] of halaman) {
	if (hanya.length > 0 && !hanya.some((kata) => nama.includes(kata))) continue;
	console.log('Membuka', path);
	try {
		await buka(path, jeda);
		await potret(nama);
	} catch (err) {
		console.error('  ✗', path, err.message);
	}
}

ws.close();
await Bun.sleep(300);
Bun.spawnSync(['taskkill', '/PID', String(chrome.pid), '/T', '/F'], { stdio: ['ignore', 'ignore', 'ignore'] });
console.log('Selesai. Hasil di', OUT);
