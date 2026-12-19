import type * as Y from 'yjs';
import * as encoding from 'lib0/encoding';
import * as decoding from 'lib0/decoding';
import { ObservableV2 } from 'lib0/observable';
import * as syncProtocol from 'y-protocols/sync';
import * as awarenessProtocol from 'y-protocols/awareness';

// One WebSocket carries every file of a project. Each frame is a varUint kind, the file id as a
// varString, then the y-protocol message the per-file y-websocket connection used to send.
const FRAME_SYNC = 0;
const FRAME_JOIN = 1;
const FRAME_LEAVE = 2;
const FRAME_CLOSED = 3;
const CLOSED_UNAVAILABLE = 1;

const MESSAGE_SYNC = 0;
const MESSAGE_AWARENESS = 1;
const MESSAGE_AUTH = 2;
const MESSAGE_QUERY_AWARENESS = 3;

const MAX_BACKOFF_MS = 2500;
const MESSAGE_TIMEOUT_MS = 30000;

type Status = 'connecting' | 'connected' | 'disconnected';
type FileEvents = {
	status: (event: { status: Status }) => void;
	sync: (synced: boolean) => void;
	synced: (synced: boolean) => void;
};

function frame(kind: number, fileId: string, payload?: Uint8Array): Uint8Array {
	const encoder = encoding.createEncoder();
	encoding.writeVarUint(encoder, kind);
	encoding.writeVarString(encoder, fileId);
	if (payload) encoding.writeUint8Array(encoder, payload);
	return encoding.toUint8Array(encoder);
}

function backoff(attempts: number) {
	return Math.min(2 ** attempts * 100, MAX_BACKOFF_MS);
}

export class ProjectSocket {
	ws: WebSocket | null = null;
	connected = false;
	unsuccessfulReconnects = 0;
	private files = new Map<string, ProjectFileProvider>();
	private destroyed = false;
	private lastMessage = 0;
	private reconnectTimer: ReturnType<typeof setTimeout> | undefined;
	private watchdog: ReturnType<typeof setInterval>;

	constructor(private url: string) {
		this.watchdog = setInterval(() => {
			if (this.connected && this.files.size > 0 && Date.now() - this.lastMessage > MESSAGE_TIMEOUT_MS) this.ws?.close();
		}, MESSAGE_TIMEOUT_MS / 10);
		this.connect();
	}

	open(fileId: string, doc: Y.Doc): ProjectFileProvider {
		if (this.files.size === 0) this.lastMessage = Date.now();
		const provider = new ProjectFileProvider(this, fileId, doc);
		this.files.set(fileId, provider);
		if (this.connected) provider.join();
		else provider.emit('status', [{ status: 'connecting' }]);
		return provider;
	}

	forget(provider: ProjectFileProvider) {
		if (this.files.get(provider.fileId) !== provider) return;
		this.files.delete(provider.fileId);
		this.send(frame(FRAME_LEAVE, provider.fileId));
	}

	send(data: Uint8Array) {
		if (this.connected && this.ws?.readyState === WebSocket.OPEN) this.ws.send(data);
	}

	markSynced() {
		this.unsuccessfulReconnects = 0;
	}

	destroy() {
		this.destroyed = true;
		clearInterval(this.watchdog);
		clearTimeout(this.reconnectTimer);
		for (const provider of [...this.files.values()]) provider.destroy();
		const ws = this.ws;
		this.ws = null;
		this.connected = false;
		ws?.close();
	}

	private connect() {
		if (this.destroyed || this.ws) return;
		const ws = new WebSocket(this.url);
		ws.binaryType = 'arraybuffer';
		this.ws = ws;
		ws.onmessage = (event) => {
			if (ws !== this.ws) return;
			this.lastMessage = Date.now();
			this.receive(new Uint8Array(event.data as ArrayBuffer));
		};
		ws.onopen = () => {
			if (ws !== this.ws) return;
			this.connected = true;
			this.lastMessage = Date.now();
			for (const provider of this.files.values()) provider.join();
		};
		ws.onclose = () => this.closed(ws);
		ws.onerror = () => {};
		for (const provider of this.files.values()) provider.emit('status', [{ status: 'connecting' }]);
	}

	private closed(ws: WebSocket) {
		if (ws !== this.ws) return;
		this.ws = null;
		this.connected = false;
		this.unsuccessfulReconnects++;
		for (const provider of this.files.values()) provider.socketClosed();
		if (!this.destroyed) this.reconnectTimer = setTimeout(() => this.connect(), backoff(this.unsuccessfulReconnects));
	}

	private receive(data: Uint8Array) {
		const decoder = decoding.createDecoder(data);
		const kind = decoding.readVarUint(decoder);
		const provider = this.files.get(decoding.readVarString(decoder));
		if (!provider) return;
		if (kind === FRAME_SYNC) provider.receive(decoding.readTailAsUint8Array(decoder));
		else if (kind === FRAME_CLOSED) provider.closedByServer(decoding.hasContent(decoder) ? decoding.readUint8(decoder) : 0);
	}
}

// Stands in for y-websocket's WebsocketProvider for one file, with the parts of its API the editor uses.
export class ProjectFileProvider extends ObservableV2<FileEvents> {
	readonly awareness: awarenessProtocol.Awareness;
	private joined = false;
	private destroyed = false;
	private failures = 0;
	private rejoinTimer: ReturnType<typeof setTimeout> | undefined;
	private _synced = false;

	constructor(
		private socket: ProjectSocket,
		readonly fileId: string,
		readonly doc: Y.Doc
	) {
		super();
		this.awareness = new awarenessProtocol.Awareness(doc);
		doc.on('update', this.handleDocUpdate);
		this.awareness.on('update', this.handleAwarenessUpdate);
	}

	get synced() {
		return this._synced;
	}

	set synced(state: boolean) {
		if (this._synced === state) return;
		this._synced = state;
		if (state) {
			this.failures = 0;
			this.socket.markSynced();
		}
		this.emit('synced', [state]);
		this.emit('sync', [state]);
	}

	get wsconnected() {
		return this.joined && this.socket.connected;
	}

	get ws() {
		return this.socket.ws;
	}

	get wsUnsuccessfulReconnects() {
		return Math.max(this.socket.unsuccessfulReconnects, this.failures);
	}

	join() {
		if (this.joined || this.destroyed) return;
		clearTimeout(this.rejoinTimer);
		this.joined = true;
		this.socket.send(frame(FRAME_JOIN, this.fileId));
		this.emit('status', [{ status: 'connected' }]);

		const sync = encoding.createEncoder();
		encoding.writeVarUint(sync, MESSAGE_SYNC);
		syncProtocol.writeSyncStep1(sync, this.doc);
		this.sendMessage(sync);
		if (this.awareness.getLocalState() !== null) this.sendAwareness([this.doc.clientID]);
	}

	receive(payload: Uint8Array) {
		const decoder = decoding.createDecoder(payload);
		const encoder = encoding.createEncoder();
		switch (decoding.readVarUint(decoder)) {
			case MESSAGE_SYNC: {
				encoding.writeVarUint(encoder, MESSAGE_SYNC);
				const type = syncProtocol.readSyncMessage(decoder, encoder, this.doc, this);
				if (encoding.length(encoder) > 1) this.sendMessage(encoder);
				if (type === syncProtocol.messageYjsSyncStep2 && !this.synced) this.synced = true;
				break;
			}
			case MESSAGE_QUERY_AWARENESS:
				this.sendAwareness([...this.awareness.getStates().keys()]);
				break;
			case MESSAGE_AWARENESS:
				awarenessProtocol.applyAwarenessUpdate(this.awareness, decoding.readVarUint8Array(decoder), this);
				break;
			case MESSAGE_AUTH:
				console.warn(`Permission denied to access ${this.fileId}`);
				break;
		}
	}

	socketClosed() {
		this.drop();
		this.emit('status', [{ status: 'disconnected' }]);
	}

	closedByServer(reason: number) {
		this.drop();
		this.failures++;
		this.emit('status', [{ status: 'disconnected' }]);
		if (reason !== CLOSED_UNAVAILABLE) this.rejoinTimer = setTimeout(() => this.socket.connected && this.join(), backoff(this.failures));
	}

	disconnect() {
		if (!this.joined) return;
		awarenessProtocol.removeAwarenessStates(this.awareness, [this.doc.clientID], 'leave');
		this.socket.forget(this);
		this.drop();
	}

	destroy() {
		if (this.destroyed) return;
		this.disconnect();
		this.socket.forget(this);
		this.destroyed = true;
		clearTimeout(this.rejoinTimer);
		this.doc.off('update', this.handleDocUpdate);
		this.awareness.off('update', this.handleAwarenessUpdate);
		this.awareness.destroy();
		super.destroy();
	}

	private drop() {
		clearTimeout(this.rejoinTimer);
		this.joined = false;
		this.synced = false;
		const others = [...this.awareness.getStates().keys()].filter((client) => client !== this.doc.clientID);
		awarenessProtocol.removeAwarenessStates(this.awareness, others, this);
	}

	private sendMessage(encoder: encoding.Encoder) {
		if (this.joined) this.socket.send(frame(FRAME_SYNC, this.fileId, encoding.toUint8Array(encoder)));
	}

	private sendAwareness(clients: number[]) {
		const encoder = encoding.createEncoder();
		encoding.writeVarUint(encoder, MESSAGE_AWARENESS);
		encoding.writeVarUint8Array(encoder, awarenessProtocol.encodeAwarenessUpdate(this.awareness, clients));
		this.sendMessage(encoder);
	}

	private handleDocUpdate = (update: Uint8Array, origin: unknown) => {
		if (origin === this) return;
		const encoder = encoding.createEncoder();
		encoding.writeVarUint(encoder, MESSAGE_SYNC);
		syncProtocol.writeUpdate(encoder, update);
		this.sendMessage(encoder);
	};

	private handleAwarenessUpdate = ({ added, updated, removed }: { added: number[]; updated: number[]; removed: number[] }, origin: unknown) => {
		if (origin === this) return;
		this.sendAwareness([...added, ...updated, ...removed]);
	};
}
