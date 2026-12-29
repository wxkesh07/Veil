import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { test } from 'node:test';
import { convertV4MiniflareOptions, Miniflare } from 'miniflare';

const token = 'veil-test-token-' + 'a'.repeat(32);
const key = 'test-turn-key';
const turnToken = 'test-turn-service-secret';
const iceServers = [
  { urls: ['stun:stun.cloudflare.com:3478'] },
  { urls: ['turns:turn.cloudflare.com:443?transport=tcp'], username: 'temporary', credential: 'test-only' },
];

test('Worker authentication, TURN credentials, and SQLite signaling', async () => {
  let upstreamRequests = 0;

  const mf = new Miniflare(convertV4MiniflareOptions({
    modules: true,
    scriptPath: 'worker.mjs',
    compatibilityDate: '2025-12-01',
    durableObjects: { MAILBOX: { className: 'Mailbox', useSQLite: true } },
    bindings: { VEIL_ACCESS_TOKEN: token, TURN_KEY_ID: key, TURN_KEY_API_TOKEN: turnToken },
    outboundService: async request => {
      upstreamRequests++;
      assert.equal(request.url, 'https://rtc.live.cloudflare.com/v1/turn/keys/' + key + '/credentials/generate-ice-servers');
      assert.equal(request.method, 'POST');
      assert.equal(request.headers.get('authorization'), 'Bearer ' + turnToken);
      assert.deepEqual(await request.json(), { ttl: 3600 });
      return upstreamRequests === 1 ? Response.json({ iceServers }, { status: 201 }) : new Response(null, { status: 503 });
    },
  }));
  const post = (path, body, authorization = token) => mf.dispatchFetch('https://veil.example.test' + path, {
    method: 'POST', headers: { Authorization: 'Bearer ' + authorization, 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  });
  try {
    const health = await mf.dispatchFetch('https://veil.example.test/health');
    assert.equal(health.status, 200);
    assert.equal((await health.json()).service, 'veil-signaling');
    const preflight = await mf.dispatchFetch('https://veil.example.test/poll', { method: 'OPTIONS' });
    assert.equal(preflight.status, 204);
    assert.equal(preflight.headers.get('access-control-allow-origin'), '*');
    assert.equal((await post('/ice', {}, 'wrong')).status, 401);
    const credentials = await post('/ice', {});
    assert.equal(credentials.status, 200);
    assert.deepEqual(await credentials.json(), { iceServers });
    assert.equal((await post('/ice', {})).status, 502);
    assert.equal(upstreamRequests, 2);

    const a = randomUUID(), b = randomUUID(), session = randomUUID();
    assert.equal((await post('/poll', { route: 'invalid' })).status, 400);
    assert.equal((await post('/signal', { to: b, from: a, session, description: { type: 'answer', sdp: 'x'.repeat(132_000) } })).status, 400);
    for (const [from, to, type] of [[a, b, 'offer'], [b, a, 'answer']]) {
      const description = { type, sdp: 'v=0\r\n' };
      assert.equal((await post('/signal', { from, to, session, description })).status, 200);
      assert.deepEqual(await (await post('/poll', { route: to })).json(), {
        messages: [{ from, session, description }], retryAfterMs: 5000,
      });
      assert.deepEqual(await (await post('/poll', { route: to })).json(), { messages: [], retryAfterMs: 5000 });
    }
    for (let index = 0; index < 8; index++) {
      assert.equal((await post('/signal', { from: a, to: b, session: randomUUID(), description: { type: 'offer', sdp: 'v=0' } })).status, 200);
    }
    assert.equal((await post('/signal', { from: a, to: b, session, description: { type: 'offer', sdp: 'v=0' } })).status, 429);
    const [first, second] = await Promise.all([post('/poll', { route: b }), post('/poll', { route: b })]);
    assert.equal((await first.json()).messages.length + (await second.json()).messages.length, 8);
  } finally {
    await mf.dispose();
  }
});
