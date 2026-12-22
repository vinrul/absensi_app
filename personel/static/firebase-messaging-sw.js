/* Service worker Firebase Cloud Messaging untuk web personel SIAP Bali.
 * Konfigurasi Firebase dikirim lewat query string saat registrasi
 * (lihat src/lib/push.ts) agar satu berkas dipakai untuk staging & produksi.
 */
/* global importScripts, firebase, clients */

const VERSI_FIREBASE = '13.5.1';
const params = new URLSearchParams(self.location.search);

const firebaseConfig = {
	apiKey: params.get('apiKey') || '',
	authDomain: params.get('authDomain') || '',
	projectId: params.get('projectId') || '',
	storageBucket: params.get('storageBucket') || '',
	messagingSenderId: params.get('messagingSenderId') || '',
	appId: params.get('appId') || ''
};

self.addEventListener('install', () => {
	self.skipWaiting();
});

self.addEventListener('activate', (event) => {
	event.waitUntil(clients.claim());
});

if (firebaseConfig.projectId) {
	importScripts(`https://www.gstatic.com/firebasejs/${VERSI_FIREBASE}/firebase-app-compat.js`);
	importScripts(
		`https://www.gstatic.com/firebasejs/${VERSI_FIREBASE}/firebase-messaging-compat.js`
	);
	firebase.initializeApp(firebaseConfig);
	const messaging = firebase.messaging();
	messaging.onBackgroundMessage((payload) => {
		const notifikasi = payload.notification || {};
		const data = payload.data || {};
		const judul = notifikasi.title || 'SIAP Bali';
		const isi = notifikasi.body || 'Ada pengingat baru.';
		return self.registration.showNotification(judul, {
			body: isi,
			icon: '/siap_bali_rev.png',
			badge: '/favicon.png',
			tag: data.jenis || undefined,
			data: { url: '/beranda', ...data }
		});
	});
}

self.addEventListener('notificationclick', (event) => {
	event.notification.close();
	const data = event.notification.data || {};
	const tujuan = data.url || '/beranda';
	event.waitUntil(
		clients.matchAll({ type: 'window', includeUncontrolled: true }).then((daftar) => {
			for (const klien of daftar) {
				if ('focus' in klien) {
					if ('navigate' in klien) {
						void klien.navigate(tujuan);
					}
					return klien.focus();
				}
			}
			return clients.openWindow(tujuan);
		})
	);
});
