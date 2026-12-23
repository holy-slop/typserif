const BUILT_IN_FORMATS: Record<number, string> = {
	1: '0',
	2: '0.00',
	3: '#,##0',
	4: '#,##0.00',
	9: '0%',
	10: '0.00%',
	14: 'yyyy-mm-dd',
	15: 'yyyy-mm-dd',
	16: 'yyyy-mm-dd',
	17: 'yyyy-mm-dd',
	18: 'h:mm',
	19: 'h:mm:ss',
	20: 'h:mm',
	21: 'h:mm:ss',
	22: 'yyyy-mm-dd h:mm',
	45: 'mm:ss',
	46: 'h:mm:ss',
	47: 'mm:ss'
};

const DAY_MS = 24 * 60 * 60 * 1000;
const FIRST_DAY_1900 = Date.UTC(1899, 11, 30);
const FIRST_DAY_1904 = Date.UTC(1904, 0, 1);
const RELIABLE_DIGITS = 15;

export function builtInFormat(id: number) {
	return BUILT_IN_FORMATS[id] ?? '';
}

function formatPattern(format: string) {
	return format
		.split(';')[0]
		.replace(/"[^"]*"/g, '')
		.replace(/\\./g, '')
		.replace(/\[(?![hms]+\])[^\]]*\]/gi, '')
		.replace(/[_*]./g, '');
}

function formatDate(serial: number, pattern: string, startsIn1904: boolean) {
	const date = new Date(Math.round(((startsIn1904 ? FIRST_DAY_1904 : FIRST_DAY_1900) + serial * DAY_MS) / 1000) * 1000);
	if (Number.isNaN(date.getTime())) return String(serial);
	const [day, time] = date.toISOString().slice(0, 19).split('T');
	const showsDay = /[yd]/i.test(pattern);
	const showsTime = /[hs]/i.test(pattern);
	const shownTime = /s/i.test(pattern) ? time : time.slice(0, 5);
	if (showsDay || !showsTime) return showsTime ? `${day} ${shownTime}` : day;
	return shownTime;
}

export function formatNumber(raw: string, format: string, startsIn1904 = false): string {
	const value = Number(raw);
	if (raw.trim() === '' || !Number.isFinite(value)) return raw;
	const pattern = formatPattern(format);
	const isScientific = /[0#]E[+-]/i.test(pattern);
	if (!isScientific && /[ymdhs]/i.test(pattern) && !/general/i.test(pattern)) return formatDate(value, pattern, startsIn1904);
	const decimals = pattern.match(/[0#]\.(0+)/)?.[1].length ?? 0;
	if (/%/.test(pattern)) return `${(value * 100).toFixed(decimals)}%`;
	if (!isScientific && /^[^0#]*[#,0]*0(\.0+)?[^0#]*$/.test(pattern)) return value.toFixed(decimals);
	return String(Number(value.toPrecision(RELIABLE_DIGITS)));
}
