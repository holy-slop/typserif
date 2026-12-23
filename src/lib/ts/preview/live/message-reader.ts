type SocketData = string | ArrayBuffer;

export const canReadCompressed = typeof DecompressionStream !== 'undefined';

async function unpack(data: ArrayBuffer): Promise<string> {
	const unpacked = new Blob([data]).stream().pipeThrough(new DecompressionStream('gzip'));
	return new Response(unpacked).text();
}

export class MessageReader {
	private waiting = 0;
	private queue: Promise<void> = Promise.resolve();

	constructor(private receive: (text: string) => void) {}

	add(data: SocketData): Promise<void> {
		if (typeof data === 'string' && this.waiting === 0) {
			this.receive(data);
			return this.queue;
		}
		this.waiting += 1;
		const text = typeof data === 'string' ? Promise.resolve(data) : unpack(data).catch(() => null);
		this.queue = this.queue
			.then(async () => {
				const unpacked = await text;
				this.waiting -= 1;
				if (unpacked !== null) this.receive(unpacked);
			})
			.catch((error) => console.error('A preview message could not be read', error));
		return this.queue;
	}
}
