import { DurableObject } from 'cloudflare:workers';

const MAX_BODY = 128 * 1024;
const MAX_QUEUE = 8;
const MAX_TOTAL = 128;
const TTL = 90_000;
const ROUTE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
const HEADERS = {
  'content-type': 'application/json',
  'cache-control': 'no-store',
  'access-control-allow-origin': '*',
  'access-control-allow-methods': 'GET, POST, OPTIONS',
  'access-control-allow-headers': 'Authorization, Content-Type',
  'access-control-max-age': '7200',
};

function reply(body, status = 200) {
  return Response.json(body, { status, headers: HEADERS });
}

async function authorized(request, secret) {
  if (typeof secret !== 'string' || secret.length < 32) return false;
  const actual = request.headers.get('Authorization') || '';
  if (actual.length > 1024) return false;
  const encoder = new TextEncoder();
  const [expectedHash, actualHash] = await Promise.all([
    crypto.subtle.digest('SHA-256', encoder.encode('Bearer ' + secret)),
    crypto.subtle.digest('SHA-256', encoder.encode(actual)),
  ]);
  const expected = new Uint8Array(expectedHash);
  const supplied = new Uint8Array(actualHash);
  let difference = 0;
  for (let index = 0; index < expected.length; index++) difference |= expected[index] ^ supplied[index];
  return difference === 0;
}

async function readJson(request) {
  if (!request.body) throw new Error('Missing request body');
  const reader = request.body.getReader();
  const decoder = new TextDecoder('utf-8', { fatal: true });
  let length = 0;
  let text = '';
  try {
    for (;;) {
      const { value, done } = await reader.read();
      if (done) break;
      length += value.byteLength;
      if (length > MAX_BODY) throw new Error('Request too large');
      text += decoder.decode(value, { stream: true });
    }
    text += decoder.decode();
    const data = JSON.parse(text);
    if (!data || typeof data !== 'object' || Array.isArray(data)) throw new Error('Invalid request');
    return data;
  } catch (error) {
    await reader.cancel().catch(() => {});
    throw error;
  } finally {
    reader.releaseLock();
  }
}

function validRoute(value) {
  return typeof value === 'string' && ROUTE.test(value);
}

function validSignal(body) {
  const { to, from, session, description } = body;
  return validRoute(to) && validRoute(from) && validRoute(session) && to !== from &&
    description && ['offer', 'answer'].includes(description.type) &&
    typeof description.sdp === 'string' && description.sdp.length <= MAX_BODY;
}

async function iceServers(env) {
  if (!env.TURN_KEY_ID || !env.TURN_KEY_API_TOKEN) return reply({ error: 'TURN service is not configured' }, 503);
  try {
    const response = await fetch('https://rtc.live.cloudflare.com/v1/turn/keys/' +
      encodeURIComponent(env.TURN_KEY_ID) + '/credentials/generate-ice-servers', {
      method: 'POST',
      headers: { Authorization: 'Bearer ' + env.TURN_KEY_API_TOKEN, 'Content-Type': 'application/json' },
      body: JSON.stringify({ ttl: 3600 }),
      signal: AbortSignal.timeout(10_000),
    });
    if (!response.ok) return reply({ error: 'TURN credential service unavailable' }, 502);
    const data = await response.json();
    if (!Array.isArray(data.iceServers) || !data.iceServers.some(server =>
      typeof server.username === 'string' && typeof server.credential === 'string' &&
      Array.isArray(server.urls) && server.urls.some(url => typeof url === 'string' && /^turns?:/.test(url)))) {
      return reply({ error: 'Invalid TURN credential response' }, 502);
    }
    return reply({ iceServers: data.iceServers });
  } catch {
    return reply({ error: 'TURN credential service unavailable' }, 502);
  }
}

export default {
  async fetch(request, env) {
    const path = new URL(request.url).pathname;
    if (request.method === 'OPTIONS') return new Response(null, { status: 204, headers: HEADERS });
    if (path === '/health' && request.method === 'GET') return reply({ service: 'veil-signaling', version: 1 });
    if (request.method !== 'POST') return reply({ error: 'Method not allowed' }, 405);
    if (!await authorized(request, env.VEIL_ACCESS_TOKEN)) return reply({ error: 'Authorization required' }, 401);
    if (!['/ice', '/signal', '/poll'].includes(path)) return reply({ error: 'Unknown endpoint' }, 404);
    let body;
    try { body = await readJson(request); } catch { return reply({ error: 'Invalid request body' }, 400); }
    if (path === '/ice') return iceServers(env);
    if (path === '/signal' ? !validSignal(body) : !validRoute(body.route)) return reply({ error: 'Invalid signaling request' }, 400);
    const mailbox = env.MAILBOX.getByName('veil-signaling-v1');
    return mailbox.fetch('https://mailbox.internal' + path, {
      method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body),
    });
  },
};

export class Mailbox extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    this.sql = ctx.storage.sql;
    this.sql.exec('CREATE TABLE IF NOT EXISTS messages (id INTEGER PRIMARY KEY, route TEXT NOT NULL, expires INTEGER NOT NULL, message TEXT NOT NULL)');
    this.sql.exec('CREATE INDEX IF NOT EXISTS messages_route ON messages(route, id)');
    this.sql.exec('CREATE INDEX IF NOT EXISTS messages_expiry ON messages(expires)');
  }

  async scheduleCleanup() {
    const next = this.sql.exec('SELECT MIN(expires) AS next FROM messages').one().next;
    if (next === null) await this.ctx.storage.deleteAlarm();
    else await this.ctx.storage.setAlarm(next);
  }

  async alarm() {
    this.sql.exec('DELETE FROM messages WHERE expires <= ?', Date.now());
    await this.scheduleCleanup();
  }

  async fetch(request) {
    const body = await request.json();
    const path = new URL(request.url).pathname;
    const now = Date.now();
    this.sql.exec('DELETE FROM messages WHERE expires <= ?', now);
    if (path === '/signal') {
      const { count: total } = this.sql.exec('SELECT COUNT(*) AS count FROM messages').one();
      const { count: queued } = this.sql.exec('SELECT COUNT(*) AS count FROM messages WHERE route = ?', body.to).one();
      if (total >= MAX_TOTAL || queued >= MAX_QUEUE) return reply({ error: 'Signaling inbox full' }, 429);
      const { from, session, description } = body;
      const message = JSON.stringify({ from, session, description: { type: description.type, sdp: description.sdp } });
      this.sql.exec('INSERT INTO messages(route, expires, message) VALUES (?, ?, ?)', body.to, now + TTL, message);
      await this.scheduleCleanup();
      return reply({});
    }
    if (path === '/poll') {
      const messages = this.ctx.storage.transactionSync(() => {
        const rows = this.sql.exec('SELECT message FROM messages WHERE route = ? ORDER BY id', body.route).toArray();
        this.sql.exec('DELETE FROM messages WHERE route = ?', body.route);
        return rows.map(row => JSON.parse(row.message));
      });
      // The client waits between polls so two devices stay inside the Free plan allowance.
      return reply({ messages, retryAfterMs: 5000 });
    }
    return reply({ error: 'Unknown endpoint' }, 404);
  }
}
