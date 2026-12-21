/** Label kanal klien yang tercatat pada absensi. */
export function labelKanal(kanal?: string | null): string {
	switch (kanal) {
		case 'android':
			return 'Android';
		case 'ios':
			return 'iOS';
		case 'personel_web':
			return 'Web Personel';
		case 'web':
			return 'Web';
		default:
			return '';
	}
}

export function nadaKanal(kanal?: string | null): 'green' | 'blue' | 'amber' | 'slate' {
	switch (kanal) {
		case 'android':
			return 'green';
		case 'ios':
			return 'blue';
		case 'personel_web':
			return 'amber';
		default:
			return 'slate';
	}
}
