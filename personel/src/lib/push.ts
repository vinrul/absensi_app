import { getApps, initializeApp, type FirebaseApp, type FirebaseOptions } from 'firebase/app';
import {
	deleteToken,
	getMessaging,
	getToken,
	isSupported,
	onMessage,
	type MessagePayload,
	type Messaging
} from 'firebase/messaging';
import { api } from '#lib/api/client';

type KonfigurasiFirebase = FirebaseOptions & {
	apiKey: string;
	authDomain: string;
	projectId: string;
	storageBucket: string;
	messagingSenderId: string;
	appId: string;
};

// Konfigurasi web Firebase bersifat publik (klien). Dipilih otomatis menurut
// hostname atau VITE_FIREBASE_PROJECT_ID saat build.
const KONFIGURASI_STAGING: KonfigurasiFirebase = {
	apiKey: 'AIzaSyBGiVMbYnFGuXD74b7JLLIhaKsAO_wbCa4',
	authDomain: 'siap-bali-staging.firebaseapp.com',
	projectId: 'siap-bali-staging',
	storageBucket: 'siap-bali-staging.firebasestorage.app',
	messagingSenderId: '494569485927',
	appId: '1:494569485927:web:1d7ff969d8b035a0a206c2'
};

const KONFIGURASI_PRODUKSI: KonfigurasiFirebase = {
	apiKey: 'AIzaSyAvRdGL9RJjg9gF2KIFF_0kynyZ8MlTRvU',
	authDomain: 'siap-bali-release.firebaseapp.com',
	projectId: 'siap-bali-release',
	storageBucket: 'siap-bali-release.firebasestorage.app',
	messagingSenderId: '557495090037',
	appId: '1:557495090037:web:2ea2dfab494203c6bc313c'
};

const DEVICE_ID = 'web-personel';

function envVite(): Record<string, string | undefined> {
	return (import.meta.env ?? {}) as Record<string, string | undefined>;
}

function lingkunganStaging(): boolean {
	const paksa = envVite().VITE_FIREBASE_PROJECT_ID?.trim();
	if (paksa) return paksa === KONFIGURASI_STAGING.projectId;
	if (typeof window === 'undefined') return false;
	const host = window.location.hostname.toLowerCase();
	return host.includes('staging') || host === 'localhost' || host === '127.0.0.1';
}

function konfigurasi(): KonfigurasiFirebase {
	return lingkunganStaging() ? KONFIGURASI_STAGING : KONFIGURASI_PRODUKSI;
}

/** VAPID key dari Firebase Console → Cloud Messaging → Web Push certificates. */
function kunciVapid(): string {
	const env = envVite();
	const nilai = lingkunganStaging()
		? env.VITE_FCM_VAPID_STAGING
		: env.VITE_FCM_VAPID_PRODUKSI;
	return (nilai ?? '').trim();
}

let appFirebase: FirebaseApp | null = null;
let messagingAktif: Messaging | null = null;
let tokenAktif: string | null = null;
let pendengarTerpasang = false;
let prosesDaftar: Promise<void> | null = null;

export type StatusPush = 'granted' | 'denied' | 'prompt' | 'unsupported';

export function statusIzinPush(): StatusPush {
	if (typeof window === 'undefined' || typeof Notification === 'undefined') return 'unsupported';
	if (!('serviceWorker' in navigator) || !('PushManager' in window)) return 'unsupported';
	return Notification.permission as StatusPush;
}

function dukunganPush(): boolean {
	return typeof window !== 'undefined' && statusIzinPush() !== 'unsupported';
}

async function siapkanMessaging(): Promise<Messaging | null> {
	if (!dukunganPush()) return null;
	if (!(await isSupported())) return null;
	const cfg = konfigurasi();
	if (!cfg.apiKey || !cfg.projectId || !cfg.appId) return null;
	appFirebase = getApps()[0] ?? initializeApp(cfg);
	messagingAktif = getMessaging(appFirebase);
	return messagingAktif;
}

async function pastikanServiceWorker(): Promise<ServiceWorkerRegistration> {
	const cfg = konfigurasi();
	const params = new URLSearchParams({
		apiKey: cfg.apiKey,
		authDomain: cfg.authDomain,
		projectId: cfg.projectId,
		storageBucket: cfg.storageBucket,
		messagingSenderId: cfg.messagingSenderId,
		appId: cfg.appId
	});
	const registrasi = await navigator.serviceWorker.register(
		`/firebase-messaging-sw.js?${params.toString()}`,
		{ scope: '/' }
	);
	await navigator.serviceWorker.ready;
	return registrasi;
}

function tampilkanNotifikasiDepan(payload: MessagePayload) {
	if (typeof Notification === 'undefined' || Notification.permission !== 'granted') return;
	const judul = payload.notification?.title || 'SIAP Bali';
	const isi = payload.notification?.body || 'Ada pengingat baru.';
	const data = payload.data ?? {};
	void navigator.serviceWorker.ready
		.then((registrasi) =>
			registrasi.showNotification(judul, {
				body: isi,
				icon: '/siap_bali_rev.png',
				badge: '/favicon.png',
				tag: data.jenis,
				data: { url: '/beranda', ...data }
			})
		)
		.catch(() => {});
}

/**
 * Ambil token FCM dan kirim ke `POST /push/token`. Hanya berjalan bila izin
 * notifikasi sudah diberikan dan VAPID key tersedia.
 */
export async function daftarkanPush(): Promise<boolean> {
	if (!dukunganPush() || Notification.permission !== 'granted') return false;
	if (!kunciVapid()) {
		console.warn(
			'FCM web belum dikonfigurasi: isi VITE_FCM_VAPID_PRODUKSI / VITE_FCM_VAPID_STAGING.'
		);
		return false;
	}
	if (prosesDaftar) {
		try {
			await prosesDaftar;
			return true;
		} catch {
			return false;
		}
	}

	prosesDaftar = (async () => {
		const messaging = await siapkanMessaging();
		if (!messaging) throw new Error('Firebase Messaging tidak didukung peramban ini');
		const registrasi = await pastikanServiceWorker();
		const token = await getToken(messaging, {
			vapidKey: kunciVapid(),
			serviceWorkerRegistration: registrasi
		});
		if (!token) throw new Error('Token FCM kosong');
		await api('/push/token', {
			method: 'POST',
			body: { token, platform: 'web', device_id: DEVICE_ID }
		});
		tokenAktif = token;
		if (!pendengarTerpasang) {
			onMessage(messaging, tampilkanNotifikasiDepan);
			pendengarTerpasang = true;
		}
	})();

	try {
		await prosesDaftar;
		return true;
	} catch (err) {
		console.warn('Gagal mendaftarkan notifikasi push:', err);
		return false;
	} finally {
		prosesDaftar = null;
	}
}

/** Nonaktifkan token perangkat saat logout (dipanggil sebelum sesi dihapus). */
export async function hapusPush(): Promise<void> {
	if (!dukunganPush()) return;
	try {
		const messaging = await siapkanMessaging();
		if (!messaging) return;
		let token = tokenAktif;
		if (!token && Notification.permission === 'granted' && kunciVapid()) {
			try {
				const registrasi = await navigator.serviceWorker.getRegistration('/');
				if (registrasi) {
					token = await getToken(messaging, {
						vapidKey: kunciVapid(),
						serviceWorkerRegistration: registrasi
					});
				}
			} catch {
				// abaikan: token mungkin belum pernah dibuat
			}
		}
		if (token) {
			await api('/push/token', {
				method: 'DELETE',
				body: { token },
				retry: false
			});
		}
		await deleteToken(messaging);
	} catch {
		// Sesi tetap dibersihkan walau server tidak terjangkau.
	} finally {
		tokenAktif = null;
	}
}
