export type MeteredSignal = { from: string; to: string; session: string; description: RTCSessionDescriptionInit };
type SocketFactory = (url: string) => WebSocket;
const socketFactory: SocketFactory = url => new WebSocket(url);
const MAX_FRAME = 64 * 1024;
const ROUTE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

export function validateIceServers(value: unknown): RTCIceServer[] {
  if (!Array.isArray(value) || !value.some(server => server && typeof server.username === 'string' &&
    typeof server.credential === 'string' && (Array.isArray(server.urls) ? server.urls : [server.urls])
      .some((url: unknown) => typeof url === 'string' && /^turns?:/.test(url)))) {
    throw new Error('No TURN credentials. Enable an Open Relay plan and auto-inject TURN on the Metered key.');
  }
  return value as RTCIceServer[];
}

export async function pairedChannel(a: string, b: string): Promise<string> {
  if (!ROUTE.test(a) || !ROUTE.test(b) || a === b) throw new Error('Invalid pairing routes.');
  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode([a, b].sort().join('|')));
  return 'veil-' + Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, '0')).join('');
}

function validSignal(value: unknown): value is MeteredSignal {
  if (!value || typeof value !== 'object') return false;
  const signal = value as MeteredSignal;
  return typeof signal.from === 'string' && ROUTE.test(signal.from) && typeof signal.to === 'string' && ROUTE.test(signal.to) &&
    typeof signal.session === 'string' && ROUTE.test(signal.session) && !!signal.description &&
    ['offer', 'answer'].includes(signal.description.type) && typeof signal.description.sdp === 'string';
}

export class MeteredSession {
  readonly ready: Promise<RTCIceServer[]>;
  readonly closed: Promise<void>;
  private socket: WebSocket;
  private resolveReady!: (servers: RTCIceServer[]) => void;
  private rejectReady!: (error: Error) => void;
  private resolveClosed!: () => void;
  private welcomeTimer: ReturnType<typeof setTimeout>;
  private ended = false;
  private receivedWelcome = false;
  private pending = new Map<string, { resolve: () => void; reject: (error: Error) => void; timer: ReturnType<typeof setTimeout> }>();

  constructor(key: string, private channel: string | null, private onSignal: (signal: MeteredSignal) => void,
    factory: SocketFactory = socketFactory) {
    if (!key.startsWith('pk_live_') || key.length > 1024) throw new Error('Enter a Metered publishable key (pk_live_…).');
    this.ready = new Promise((resolve, reject) => { this.resolveReady = resolve; this.rejectReady = reject; });
    void this.ready.catch(() => {});
    this.closed = new Promise(resolve => { this.resolveClosed = resolve; });
    const url = new URL('wss://rms.metered.ca/v1');
    url.searchParams.set('key', key);
    this.socket = factory(url.toString());
    this.welcomeTimer = setTimeout(() => this.finish(new Error('Metered connection timed out.')), 20_000);
    this.socket.addEventListener('message', event => this.message(event));
    this.socket.addEventListener('error', () => this.finish(new Error('Metered connection failed. Check the key and network.')));
    this.socket.addEventListener('close', () => this.finish(new Error('Metered connection closed.')));
  }

  private message(event: MessageEvent) {
    if (this.ended || typeof event.data !== 'string' || new TextEncoder().encode(event.data).length > MAX_FRAME) return;
    let frame;
    try { frame = JSON.parse(event.data); } catch { return; }
    if (!frame || typeof frame !== 'object') return;
    if (frame.type === 'welcome' && !this.receivedWelcome) {
      this.receivedWelcome = true;
      try {
        const servers = validateIceServers(frame.metadata?.iceServers);
        const subscribed = this.channel ? this.command({ type: 'subscribe', channel: this.channel }) : Promise.resolve();
        void subscribed.then(() => {
          clearTimeout(this.welcomeTimer);
          if (!this.ended) this.resolveReady(servers);
        }, error => this.finish(error));
      } catch (error) { this.finish(new Error(String(error))); }
    } else if ((frame.type === 'ack' || frame.type === 'error') && typeof frame.requestId === 'string') {
      const pending = this.pending.get(frame.requestId);
      if (!pending) return;
      clearTimeout(pending.timer);
      this.pending.delete(frame.requestId);
      if (frame.type === 'ack' && frame.ok === true) pending.resolve();
      else pending.reject(new Error('Metered rejected the signaling request: ' + (typeof frame.code === 'string' ? frame.code : 'unknown error')));
    } else if (frame.type === 'message' && this.channel && frame.channel === this.channel && validSignal(frame.data)) {
      this.onSignal(frame.data);
    } else if (frame.type === 'going_away') {
      this.finish(new Error('Metered requested reconnection.'));
    }
  }

  private command(frame: object): Promise<void> {
    if (this.ended || this.socket.readyState !== 1) return Promise.reject(new Error('Metered is not connected.'));
    const requestId = crypto.randomUUID();
    const text = JSON.stringify({ ...frame, requestId });
    if (new TextEncoder().encode(text).length > MAX_FRAME) return Promise.reject(new Error('Signaling message exceeds the Metered 64 KB limit.'));
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => { this.pending.delete(requestId); reject(new Error('Metered acknowledgment timed out.')); }, 15_000);
      this.pending.set(requestId, { resolve, reject, timer });
      try { this.socket.send(text); } catch (error) {
        clearTimeout(timer); this.pending.delete(requestId); reject(error);
      }
    });
  }

  async publish(signal: MeteredSignal) {
    await this.ready;
    if (!this.channel || !validSignal(signal)) throw new Error('Invalid signaling request.');
    await this.command({ type: 'publish', channel: this.channel, data: signal });
  }

  private finish(error: Error) {
    if (this.ended) return;
    this.ended = true;
    clearTimeout(this.welcomeTimer);
    this.rejectReady(error);
    for (const pending of this.pending.values()) { clearTimeout(pending.timer); pending.reject(error); }
    this.pending.clear();
    this.resolveClosed();
    if (this.socket.readyState === 0 || this.socket.readyState === 1) this.socket.close();
  }

  close() { this.finish(new Error('Metered disconnected.')); }
}

export async function checkMeteredCredentials(key: string, factory: SocketFactory = socketFactory): Promise<RTCIceServer[]> {
  const session = new MeteredSession(key, null, () => {}, factory);
  try { return await session.ready; } finally { session.close(); }
}

export class MeteredSignaling {
  private session: MeteredSession | null = null;
  private stopped = false;
  private retryTimer: ReturnType<typeof setTimeout> | undefined;
  private retryResolve: (() => void) | undefined;
  constructor(private key: string, private route: string, private peer: string,
    private onSignal: (signal: MeteredSignal) => void, private onStatus: (status: string) => void) {}

  async start() {
    const channel = await pairedChannel(this.route, this.peer);
    let delay = 3000;
    while (!this.stopped) {
      try {
        const session = new MeteredSession(this.key, channel, this.onSignal);
        this.session = session;
        await session.ready;
        delay = 3000;
        if (!this.stopped) this.onStatus('Internet signaling ready');
        await session.closed;
        if (!this.stopped) this.onStatus('Metered connection closed. Reconnecting…');
      } catch (error) {
        if (!this.stopped) this.onStatus('Metered signaling unavailable: ' + String(error) + ' Retrying…');
      } finally { this.session?.close(); this.session = null; }
      if (!this.stopped) {
        await new Promise<void>(resolve => { this.retryResolve = resolve; this.retryTimer = setTimeout(resolve, delay); });
        delay = Math.min(delay * 2, 30_000);
      }
    }
  }

  async iceServers() {
    if (!this.session) throw new Error('Metered is reconnecting. Try again when signaling is ready.');
    return this.session.ready;
  }

  async publish(signal: MeteredSignal) {
    if (!this.session) throw new Error('Metered is not connected.');
    await this.session.publish(signal);
  }

  close() {
    this.stopped = true;
    this.session?.close();
    if (this.retryTimer) clearTimeout(this.retryTimer);
    this.retryResolve?.();
  }
}
