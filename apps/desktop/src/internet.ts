import { invoke } from '@tauri-apps/api/core';

import { checkMeteredCredentials, MeteredSignaling, validateIceServers } from './metered';

export type InternetConfig = { provider: 'metered' | 'https'; endpoint: string; token: string; relayOnly: boolean };
export type TransferOutcome = { kind: string; detail: string };
type Peer = { route: string; fingerprint: string };
type Signal = { from: string; session: string; description: RTCSessionDescriptionInit };
type Transfer = { message: string; file: string };
const pause = (ms: number) => new Promise<void>(resolve => setTimeout(resolve, ms));
function timeout<T>(promise: Promise<T>, ms: number, label: string): Promise<T> {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(label)), ms);
    promise.then(value => { clearTimeout(timer); resolve(value); }, error => { clearTimeout(timer); reject(error); });
  });
}

async function request<T>(config: InternetConfig, path: string, body: object, signal?: AbortSignal): Promise<T> {
  const url = new URL(config.endpoint);
  if (url.protocol !== 'https:' || url.username || url.password || url.search || url.hash) throw new Error('Enter an HTTPS signaling endpoint.');
  const response = await fetch(url.origin + path, {
    method: 'POST', headers: { Authorization: 'Bearer ' + config.token, 'Content-Type': 'application/json' },
    body: JSON.stringify(body), signal: signal ? AbortSignal.any([signal, AbortSignal.timeout(20000)]) : AbortSignal.timeout(20000), cache: 'no-store'
  });
  if (!response.ok) throw new Error('Internet service returned HTTP ' + response.status);
  return await response.json() as T;
}
export async function getIceServers(config: InternetConfig): Promise<RTCIceServer[]> {
  if (config.provider === 'metered') return checkMeteredCredentials(config.token);
  const { iceServers } = await request<{ iceServers: RTCIceServer[] }>(config, '/ice', {});
  return validateIceServers(iceServers);
}
async function gather(pc: RTCPeerConnection, description: RTCSessionDescriptionInit): Promise<RTCSessionDescriptionInit> {
  await pc.setLocalDescription(description);
  if (pc.iceGatheringState !== 'complete') {
    await timeout(new Promise<void>(resolve => {
      pc.addEventListener('icegatheringstatechange', function done() {
        if (pc.iceGatheringState === 'complete') { pc.removeEventListener('icegatheringstatechange', done); resolve(); }
      });
    }), 20000, 'ICE candidate gathering timed out');
  }
  if (!pc.localDescription) throw new Error('Missing local ICE description');
  return pc.localDescription.toJSON();
}

async function bridge(channel: RTCDataChannel, id: string, profile: string, peer: Peer, receive: boolean, transfer: Transfer): Promise<TransferOutcome> {
  channel.binaryType = 'arraybuffer';
  let acknowledge: (() => void) | undefined;
  let rejectWait: ((error: Error) => void) | undefined;
  let closed = false;
  let finished = false;
  const interrupted = new Promise<never>((_, reject) => { rejectWait = reject; });
  // Register before the first binary frame can arrive.
  const opened = new Promise<void>((resolve, reject) => {
    if (channel.readyState === 'open') resolve();
    else {
      channel.addEventListener('open', () => resolve(), { once: true });
      channel.addEventListener('error', () => reject(new Error('Data channel failed')), { once: true });
      channel.addEventListener('close', () => reject(new Error('Data channel closed')), { once: true });
    }
  });
  const ready = timeout(opened, 90000, 'ICE connection did not open').then(() => {
    if (closed) throw new Error('Data channel closed');
    return invoke('rtc_open', { request: { id, profile, peer: peer.fingerprint, receive, ...transfer } });
  });
  channel.onclose = () => { closed = true; if (!finished) rejectWait?.(new Error('Data channel closed')); };
  channel.onerror = () => rejectWait?.(new Error('Data channel failed'));
  let inbox = Promise.resolve();
  let writing = false;
  channel.onmessage = event => {
    if (event.data === 'ack') { acknowledge?.(); acknowledge = undefined; return; }
    if (writing || !(event.data instanceof ArrayBuffer) || event.data.byteLength === 0 || event.data.byteLength > 16384) {
      rejectWait?.(new Error('Invalid data channel frame')); return;
    }
    writing = true;
    const bytes = Array.from(new Uint8Array(event.data));
    inbox = inbox.then(async () => {
      await ready;
      await invoke('rtc_write', { id, data: bytes });
      if (!closed) channel.send('ack');
    }).catch(error => rejectWait?.(new Error(String(error)))).finally(() => { writing = false; });
  };
  const pump = async () => {
    await ready;
    for (;;) {
      const bytes = await invoke<number[]>('rtc_read', { id });
      if (!bytes.length) return;
      await timeout(new Promise<void>(resolve => {
        acknowledge = resolve;
        channel.send(new Uint8Array(bytes));
      }), 120000, 'Peer stopped acknowledging data');
    }
  };
  try {
    const result = await Promise.race([
      Promise.all([ready.then(() => invoke<TransferOutcome>('rtc_result', { id })), pump()]).then(([value]) => value),
      interrupted
    ]);
    finished = true;
    return result;
  } finally {
    finished = true;
    await ready.catch(() => {});
    await invoke('rtc_close', { id }).catch(() => {});
  }
}

export class InternetLink {
  private controller = new AbortController();
  private connections = new Set<RTCPeerConnection>();
  private answers = new Map<string, (description: RTCSessionDescriptionInit) => void>();
  private incoming = new Set<string>();
  private outgoing: AbortController | null = null;
  private metered: MeteredSignaling | null = null;
  constructor(private config: InternetConfig, private route: string, private profile: string,
    private peer: Peer, private onReceive: (value: TransferOutcome) => void, private onStatus: (value: string) => void) {}

  start() {
    if (this.config.provider === 'metered') {
      this.metered = new MeteredSignaling(this.config.token, this.route, this.peer.route,
        signal => { if (signal.to === this.route) this.handleSignal(signal); }, this.onStatus);
      void this.metered.start().catch(error => this.onStatus('Metered setup failed: ' + String(error)));
    } else void this.poll();
  }
  close() {
    this.controller.abort();
    this.metered?.close();
    this.cancelSend();
    for (const pc of this.connections) pc.close();
    this.connections.clear();
    this.answers.clear();
  }
  cancelSend() { this.outgoing?.abort(); }
  private async connection() {
    const iceServers = this.metered ? await this.metered.iceServers() : await getIceServers(this.config);
    if (this.controller.signal.aborted) throw new Error('Internet pairing disconnected');
    const pc = new RTCPeerConnection({ iceServers, iceTransportPolicy: this.config.relayOnly ? 'relay' : 'all' });
    this.connections.add(pc);
    return pc;
  }
  private async signal(session: string, description: RTCSessionDescriptionInit) {
    const signal = { to: this.peer.route, from: this.route, session, description };
    if (this.metered) await this.metered.publish(signal);
    else await request(this.config, '/signal', signal);
  }
  private handleSignal(signal: Signal) {
    if (signal.from !== this.peer.route) return;
    if (signal.description.type === 'answer') this.answers.get(signal.session)?.(signal.description);
    else if (signal.description.type === 'offer' && this.incoming.size < 2 && !this.incoming.has(signal.session)) {
      this.incoming.add(signal.session);
      void this.receive(signal).finally(() => this.incoming.delete(signal.session));
    }
  }
  private async poll() {
    while (!this.controller.signal.aborted) {
      try {
        const { messages, retryAfterMs } = await request<{ messages: Signal[]; retryAfterMs?: number }>(this.config, '/poll', { route: this.route }, this.controller.signal);
        this.onStatus('Internet signaling ready');
        for (const signal of messages) this.handleSignal(signal);
        if (typeof retryAfterMs === 'number' && Number.isFinite(retryAfterMs)) {
          await pause(Math.min(15_000, Math.max(1000, retryAfterMs)));
        }
      } catch (error) {
        if (!this.controller.signal.aborted) { this.onStatus('Internet signaling unavailable: ' + String(error)); await pause(2500); }
      }
    }
  }
  async send(transfer: Transfer): Promise<TransferOutcome> {
    const cancel = new AbortController();
    this.outgoing = cancel;
    const cancelled = new Promise<never>((_, reject) => cancel.signal.addEventListener('abort', () => reject(new Error('Internet transfer cancelled')), { once: true }));
    void cancelled.catch(() => {});
    const session = crypto.randomUUID();
    let pc: RTCPeerConnection | undefined;
    try {
      pc = await this.connection();
      if (cancel.signal.aborted) throw new Error('Internet transfer cancelled');
      const channel = pc.createDataChannel('veil', { ordered: true });
      const result = bridge(channel, session, this.profile, this.peer, false, transfer);
      void result.catch(() => {});
      const answer = new Promise<RTCSessionDescriptionInit>(resolve => this.answers.set(session, resolve));
      const offer = await Promise.race([gather(pc, await pc.createOffer()), cancelled]);
      await Promise.race([this.signal(session, offer), cancelled]);
      await pc.setRemoteDescription(await Promise.race([timeout(answer, 45000, 'Peer did not answer the internet connection'), cancelled]));
      const value = await Promise.race([result, cancelled]);
      const stats = await pc.getStats();
      let route = 'ICE connection';
      for (const stat of stats.values()) {
        if (stat.type === 'candidate-pair' && stat.state === 'succeeded' && stat.nominated) {
          const local = stats.get(stat.localCandidateId);
          const remote = stats.get(stat.remoteCandidateId);
          route = local?.candidateType === 'relay' || remote?.candidateType === 'relay' ? 'TURN relay' : 'Direct ICE';
        }
      }
      this.onStatus(route + ' · encrypted exchange completed');
      return value;
    } finally {
      this.answers.delete(session);
      await pause(150);
      if (pc) { pc.close(); this.connections.delete(pc); }
      if (this.outgoing === cancel) this.outgoing = null;
    }
  }
  private async receive(signal: Signal) {
    let pc: RTCPeerConnection | undefined;
    try {
      pc = await this.connection();
      const result = new Promise<TransferOutcome>((resolve, reject) => {
        pc!.ondatachannel = event => {
          bridge(event.channel, signal.session, this.profile, this.peer, true, { message: '', file: '' }).then(resolve, reject);
        };
      });
      void result.catch(() => {});
      await pc.setRemoteDescription(signal.description);
      await this.signal(signal.session, await gather(pc, await pc.createAnswer()));
      const value = await timeout(result, 600000, 'Internet receive timed out');
      this.onReceive(value);
    } catch (error) {
      if (!this.controller.signal.aborted) this.onStatus('Internet receive failed: ' + String(error));
    } finally {
      await pause(150);
      if (pc) { pc.close(); this.connections.delete(pc); }
    }
  }
}
