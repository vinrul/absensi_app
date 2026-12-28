import { api, setAccessToken } from '#lib/api/client';

export interface Pengguna {
	id: string;
	nrp: string | null;
	username: string | null;
	jenis_akun: 'admin' | 'personel';
	nama: string;
	pangkat: string;
	jabatan: string;
	satker_id: string;
	satker_nama: string;
	satker_level: string;
	roles: string[];
	must_change_password: boolean;
}

export const session = $state<{ user: Pengguna | null; siap: boolean }>({
	user: null,
	siap: false
});

export function adalahSuperuser(user: Pengguna | null = session.user) {
	return (user?.roles ?? []).includes('admin_sistem');
}

export async function login(username: string, password: string): Promise<Pengguna> {
	const data = await api<{ access_token: string; user: Pengguna }>('/auth/login', {
		method: 'POST',
		body: {
			username,
			password,
			device_id: 'robot',
			client: 'robot'
		},
		retry: false
	});
	setAccessToken(data.access_token);
	session.user = data.user;
	session.siap = true;
	return data.user;
}

export async function pulihkanSesi(): Promise<boolean> {
	if (session.user) {
		session.siap = true;
		return adalahSuperuser();
	}
	try {
		const user = await api<Pengguna>('/auth/me');
		if (!adalahSuperuser(user)) {
			setAccessToken(null);
			session.user = null;
			session.siap = true;
			return false;
		}
		session.user = user;
		session.siap = true;
		return true;
	} catch {
		session.user = null;
		session.siap = true;
		return false;
	}
}

export async function logout() {
	try {
		await api('/auth/logout', { method: 'POST' });
	} finally {
		setAccessToken(null);
		session.user = null;
	}
}
