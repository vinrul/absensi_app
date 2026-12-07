// Cetak dek paparan ke PDF dengan latar belakang ikut tercetak.
// Jalankan dari akar repo:  bun tools/paparan/pdf.mjs
import { mkdir } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';

const CHROME = 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';
const PORT = 9337;
const ROOT = `${import.meta.dir}/../..`;
const PROFIL = `${ROOT}/.zed-tmp-chrome-pdf-${Date.now()}`;
const SUMBER = pathToFileURL(`${ROOT}/docs/paparan/index.html`).href;
const HASIL = `${ROOT}/docs/paparan/SIAP-Bali-Paparan.pdf`;

await mkdir(PROFIL, { recursive: true });
const chrome = Bun.spawn(
	[
		CHROME,
		'--headless=new',
		'--disable-gpu',
		`--remote-debugging-port=${PORT}`,
		`--user-data-dir=${PROFIL}`,
		'--no-first-run',
		'--no-default-browser-check',
		'--window-size=1280,720',
		'about:blank'
	],
	{ stdout: 'ignore', stderr: 'ignore' }
);

async function tungguPort() {
	for (let i = 0; i < 100; i++) {
		try {
			const res = await fetch(`http://127.0.0.1:${PORT}/json/version`);
			if (res.ok) return;
		} catch {}
		await Bun.sleep(200);
	}
	throw new Error('Chrome DevTools tidak siap');
}

await tungguPort();
const target = await (
	await fetch(`http://127.0.0.1:${PORT}/json/new?about:blank`, { method: 'PUT' })
).json();
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve, reject) => {
	ws.onopen = resolve;
	ws.onerror = reject;
});

let id = 0;
const pending = new Map();
ws.onmessage = (event) => {
	const pesan = JSON.parse(event.data);
	if (pesan.id && pending.has(pesan.id)) {
		const { resolve, reject } = pending.get(pesan.id);
		pending.delete(pesan.id);
		if (pesan.error) reject(new Error(pesan.error.message));
		else resolve(pesan.result);
	}
};
const kirim = (method, params = {}) =>
	new Promise((resolve, reject) => {
		const i = ++id;
		pending.set(i, { resolve, reject });
		ws.send(JSON.stringify({ id: i, method, params }));
	});

await kirim('Page.enable');
await kirim('Runtime.enable');
await kirim('Page.navigate', { url: SUMBER });
await Bun.sleep(2500);

const hasil = await kirim('Page.printToPDF', {
	landscape: false,
	printBackground: true,
	preferCSSPageSize: true,
	paperWidth: 13.333,
	paperHeight: 7.5,
	marginTop: 0,
	marginBottom: 0,
	marginLeft: 0,
	marginRight: 0
});

await Bun.write(HASIL, Buffer.from(hasil.data, 'base64'));
console.log('PDF ditulis:', HASIL);

ws.close();
Bun.spawnSync(['taskkill', '/PID', String(chrome.pid), '/T', '/F'], {
	stdio: ['ignore', 'ignore', 'ignore']
});
