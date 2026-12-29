import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { randomUUID } from 'node:crypto';
import { test } from 'node:test';
import ts from 'typescript';

const source = await readFile(new URL('../src/metered.ts', import.meta.url), 'utf8');
const { outputText, diagnostics } = ts.transpileModule(source, { reportDiagnostics: true, compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } });
assert.equal(diagnostics.length, 0);
const { MeteredSession, pairedChannel, checkMeteredCredentials } = await import('data:text/javascript;base64,' + Buffer.from(outputText).toString('base64'));
const servers = [
  { urls: ['stun:stun.relay.metered.ca:80'] },
  { urls: ['turns:global.relay.metered.ca:443'], username: 'test', credential: 'test-only' },
];
const key = 'pk_live_test_key';

function mockService(iceServers = servers) {
  const sockets = new Set();
  class Socket extends EventTarget {
    readyState = 0;
    channel = null;
    constructor(url) {
      super();
      const endpoint = new URL(url);
      assert.equal(endpoint.origin, 'wss://rms.metered.ca');
      assert.equal(endpoint.pathname, '/v1');
      assert.equal(endpoint.searchParams.get('key'), key);
      sockets.add(this);
      queueMicrotask(() => {
        if (this.readyState !== 0) return;
        this.readyState = 1;
        this.deliver({ type: 'welcome', peerId: randomUUID(), metadata: { iceServers } });
      });
    }
    deliver(frame) { this.dispatchEvent(new MessageEvent('message', { data: JSON.stringify(frame) })); }
    send(text) {
      const request = JSON.parse(text);
      queueMicrotask(() => {
        if (this.readyState !== 1) return;
        if (request.type === 'subscribe') this.channel = request.channel;
        if (request.type === 'publish') {
          for (const other of sockets) {
            if (other !== this && other.channel === request.channel) other.deliver({ type: 'message', channel: request.channel, data: request.data });
          }
        }
        this.deliver({ type: 'ack', requestId: request.requestId, ok: true });
      });
    }
    close() {
      if (this.readyState === 3) return;
      this.readyState = 3;
      sockets.delete(this);
      this.dispatchEvent(new Event('close'));
    }
  }
  return url => new Socket(url);
}

test('Metered welcome provides TURN credentials without a separate server', async () => {
  assert.deepEqual(await checkMeteredCredentials(key, mockService()), servers);
  await assert.rejects(checkMeteredCredentials(key, mockService([])), /No TURN credentials/);
  await assert.rejects(checkMeteredCredentials('sk_secret_not_a_publishable_key', mockService()), /publishable key/);
});

test('paired Metered channels exchange only bounded signaling descriptions', async () => {
  const a = randomUUID(), b = randomUUID(), c = randomUUID();
  const channel = await pairedChannel(a, b);
  assert.equal(await pairedChannel(b, a), channel);
  assert.notEqual(await pairedChannel(a, c), channel);
  await assert.rejects(pairedChannel(a, a), /Invalid pairing/);
  const factory = mockService();
  const receivedA = [], receivedB = [], receivedC = [];
  const left = new MeteredSession(key, channel, signal => receivedA.push(signal), factory);
  const right = new MeteredSession(key, channel, signal => receivedB.push(signal), factory);
  const unrelated = new MeteredSession(key, await pairedChannel(a, c), signal => receivedC.push(signal), factory);
  try {
    await Promise.all([left.ready, right.ready, unrelated.ready]);
    const session = randomUUID();
    const offer = { from: a, to: b, session, description: { type: 'offer', sdp: 'v=0\r\n' } };
    const answer = { from: b, to: a, session, description: { type: 'answer', sdp: 'v=0\r\n' } };
    await left.publish(offer);
    await right.publish(answer);
    assert.deepEqual(receivedA, [answer]);
    assert.deepEqual(receivedB, [offer]);
    assert.deepEqual(receivedC, []);
    await assert.rejects(left.publish({ ...offer, description: { type: 'offer', sdp: 'x'.repeat(65536) } }), /64 KB/);
    await assert.rejects(left.publish({ ...offer, session: 'invalid' }), /Invalid signaling/);
  } finally { left.close(); right.close(); unrelated.close(); }
});
