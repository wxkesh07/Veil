import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getIceServers, InternetLink, type InternetConfig } from './internet';

type Check = { kind: string; direction: string; bytes: number; sha256: string | null; evidence: string };
type Report = { status: string; sessionId: string; computerName: string; peerComputerName: string; checks: Check[] };
type Outcome = { kind: string; detail: string; report?: Report };
type Device = { name: string; address: string; fingerprint: string; route?: string };
type Message = { id: string; text: string; direction: 'in' | 'out'; file: boolean; time: string };
type Page = 'chat' | 'pair' | 'settings';
const validPin = (value: string) => /^[0-9a-f]{64}$/i.test(value);
const validAddress = (value: string) => /^\d{1,3}(\.\d{1,3}){3}:\d{1,5}$/.test(value);
const fileName = (path: string) => path.split(/[/\\]/).pop() || path;
const clock = () => new Date().toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
function Icon({ name }: { name: string }) {
  const paths: Record<string, string> = {
    chat: 'M4 4h16v12H9l-5 4V4z', plus: 'M12 5v14M5 12h14', settings: 'M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2 2m8.8 8.8 2 2M18.4 5.6l-2 2m-8.8 8.8-2 2M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8', send: 'M3 3l18 9-18 9 4-9-4-9zm4 9h14', attach: 'M8 13l6-6a3 3 0 0 1 4 4l-8 8a5 5 0 0 1-7-7l9-9', lock: 'M5 10h14v11H5zM8 10V7a4 4 0 0 1 8 0v3', check: 'm5 12 4 4L19 6', copy: 'M8 8h12v12H8zM4 16V4h12', back: 'm15 5-7 7 7 7', close: 'm6 6 12 12M18 6 6 18'
  };
  return <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d={paths[name] || paths.chat}/></svg>;
}
export default function App() {
  const [page, setPage] = useState<Page>('chat');
  const [profile, setProfile] = useState('default');
  const [identity, setIdentity] = useState('');
  const [local, setLocal] = useState('');
  const [invite, setInvite] = useState('');
  const [candidate, setCandidate] = useState<Device | null>(null);
  const [confirmed, setConfirmed] = useState(false);
  const [device, setDevice] = useState<Device | null>(null);
  const [listening, setListening] = useState(false);
  const [starting, setStarting] = useState(false);
  const [receivedFolder, setReceivedFolder] = useState('');
  const [messages, setMessages] = useState<Message[]>([]);
  const [draft, setDraft] = useState('');
  const [attachment, setAttachment] = useState('');
  const [showAttach, setShowAttach] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [progress, setProgress] = useState<[number, number] | null>(null);
  const [verifyAddress, setVerifyAddress] = useState('');
  const [verification, setVerification] = useState<Outcome | null>(null);
  const [verifyStatus, setVerifyStatus] = useState('');
  const [internet, setInternet] = useState<InternetConfig>({ provider: 'metered', endpoint: '', token: '', relayOnly: false });
  const [internetStatus, setInternetStatus] = useState('');
  const [internetDraft, setInternetDraft] = useState<InternetConfig>({ provider: 'metered', endpoint: '', token: '', relayOnly: false });
  const [checkingInternet, setCheckingInternet] = useState(false);
  const route = useRef(crypto.randomUUID());
  const internetLink = useRef<InternetLink | null>(null);
  const bottom = useRef<HTMLDivElement>(null);

  useEffect(() => {
    void invoke<string>('identity', { profile: 'default' }).then(setIdentity).catch(e => setError(String(e)));
    void invoke<string>('local_address').then(address => { setLocal(address); setVerifyAddress(address.replace(/:\d+$/, ':9101')); }).catch(() => {});
    const subscriptions = [
      listen<string>('veil-chat-ready', event => { setListening(true); setStarting(false); setReceivedFolder(event.payload); }),
      listen<Outcome>('veil-chat-message', event => setMessages(old => [...old, { id: crypto.randomUUID(), text: event.payload.detail, direction: 'in', file: event.payload.kind === 'file', time: clock() }])),
      listen<string>('veil-chat-error', event => setError(event.payload)),
      listen<string>('veil-verification-status', event => setVerifyStatus(event.payload)),
      listen<[number, number]>('veil-progress', event => setProgress(event.payload)),
      listen<{ paths: string[] }>('tauri://drag-drop', event => { const path = event.payload.paths[0]; if (path) { setAttachment(path); setShowAttach(true); } })
    ];
    return () => { for (const subscription of subscriptions) void subscription.then(unlisten => unlisten()).catch(() => {}); };
  }, []);
  useEffect(() => { bottom.current?.scrollIntoView({ behavior: 'instant' }); }, [messages, page]);
  useEffect(() => {
    if (!device?.route || !internet.token || !listening) {
      setInternetStatus(internet.token ? 'TURN credentials verified. Pair a device to start internet messaging.' : '');
      return;
    }
    const peer = { route: device.route, fingerprint: device.fingerprint };
    const link = new InternetLink(internet, route.current, profile, peer,
      value => setMessages(old => [...old, { id: crypto.randomUUID(), text: value.detail, direction: 'in', file: value.kind === 'file', time: clock() }]),
      value => setInternetStatus(old => value === 'Internet signaling ready' && old.includes('encrypted exchange completed') ? old : value));
    internetLink.current = link;
    link.start();
    return () => { link.close(); if (internetLink.current === link) internetLink.current = null; };
  }, [device, internet, listening, profile]);

  const ownInvite = identity && validAddress(local) ? JSON.stringify({ name: profile, address: local, fingerprint: identity, route: route.current }) : '';
  function parseInvite(value: string) {
    setInvite(value); setConfirmed(false); setCandidate(null);
    try {
      const peer = JSON.parse(value) as Device;
      if (typeof peer.name === 'string' && peer.name.length > 0 && peer.name.length <= 80 && typeof peer.address === 'string' && typeof peer.fingerprint === 'string' && validAddress(peer.address) && validPin(peer.fingerprint) && (peer.route === undefined || (typeof peer.route === 'string' && /^[0-9a-f-]{36}$/.test(peer.route))) && peer.fingerprint.toLowerCase() !== identity.toLowerCase()) setCandidate(peer);
    } catch { /* input may be incomplete */ }
  }
  async function loadProfile() {
    setError('');
    try { setIdentity(await invoke<string>('identity', { profile })); setCandidate(null); setConfirmed(false); }
    catch (e) { setError(String(e)); }
  }
  async function pair() {
    if (!candidate || !confirmed || starting || listening) return;
    setError(''); setStarting(true); setMessages([]); setDevice(candidate); setPage('chat');
    try { await invoke('listen_chat', { request: { profile, peer: candidate.fingerprint, address: local, confirmed: true } }); }
    catch (e) { setError(String(e)); }
    finally { setListening(false); setStarting(false); }
  }
  async function disconnect() {
    internetLink.current?.close();
    await invoke('stop_chat').catch(e => setError(String(e)));
    setDevice(null); setMessages([]); setCandidate(null); setConfirmed(false); setInvite(''); setPage('pair');
  }
  async function enableInternet() {
    setCheckingInternet(true); setError('');
    try {
      await getIceServers(internetDraft);
      setInternet({ ...internetDraft });
      setInternetStatus('TURN credentials verified.');
    } catch (error) { setError(String(error)); }
    finally { setCheckingInternet(false); }
  }
  async function send(file = false) {
    if (!device || busy || (file ? !attachment.trim() : !draft.trim())) return;
    const text = file ? attachment.trim() : draft.trim();
    setBusy(true); setError(''); setProgress(null);
    try {
      let result: Outcome;
      const transfer = { message: file ? '' : text, file: file ? text : '' };
      if (internet.relayOnly) {
        if (!internetLink.current) throw new Error('Pair both devices with internet connectivity enabled first.');
        result = await internetLink.current.send(transfer);
      } else {
        try {
          result = await invoke<Outcome>('exchange', { request: { profile, address: device.address, peer: device.fingerprint, mode: file ? 'file' : 'send', ...transfer, directory: '' } });
        } catch (error) {
          if (!String(error).includes('DIRECT_UNAVAILABLE') || !internetLink.current) throw error;
          setInternetStatus('Direct connection unavailable. Connecting through ICE…');
          result = await internetLink.current.send(transfer);
        }
      }
      if (result.detail !== (file ? 'file verified' : 'received')) throw new Error('Unexpected peer receipt');
      setMessages(old => [...old, { id: crypto.randomUUID(), text, direction: 'out', file, time: clock() }]);
      if (file) { setAttachment(''); setShowAttach(false); } else setDraft('');
    } catch (e) { setError(String(e)); }
    finally { setBusy(false); setProgress(null); }
  }
  async function runVerification(host: boolean) {
    if (!device || busy) return;
    setBusy(true); setError(''); setVerification(null); setVerifyStatus('Starting verification');
    try { setVerification(await invoke<Outcome>('verify_lan', { request: { profile, address: verifyAddress, peer: device.fingerprint, confirmed: true, host } })); }
    catch (e) { setError(String(e)); }
    finally { setBusy(false); }
  }
  async function copyInvite() {
    try { await navigator.clipboard.writeText(ownInvite); setNotice('Pairing code copied'); }
    catch { setNotice('Select and copy the pairing code below.'); }
  }
  function exportReport() {
    const url = URL.createObjectURL(new Blob([JSON.stringify(verification?.report, null, 2)], { type: 'application/json' }));
    const link = document.createElement('a'); link.href = url; link.download = 'Veil-LAN-Report.json'; link.click(); setTimeout(() => URL.revokeObjectURL(url), 1000);
  }
  const connected = !!device && listening;

  return <div className="app">
    <aside className="rail">
      <img className="logo" src="/veil-logo.png" alt="Veil"/>
      <button className={page === 'chat' ? 'rail-button selected' : 'rail-button'} aria-label="Chats" title="Chats" onClick={() => setPage('chat')}><Icon name="chat"/></button>
      <button className={page === 'pair' ? 'rail-button selected' : 'rail-button'} aria-label="Pair device" title="Pair device" onClick={() => setPage('pair')}><Icon name="plus"/></button>
      <div className="rail-spacer"/>
      <button className={page === 'settings' ? 'rail-button selected' : 'rail-button'} aria-label="Settings" title="Settings" onClick={() => setPage('settings')}><Icon name="settings"/></button>
      <div className="profile-avatar" title={profile}>{profile.slice(0, 1).toUpperCase()}</div>
    </aside>
    <aside className="sidebar">
      <div className="sidebar-head"><div><span className="wordmark">VEIL</span><h1>Chats</h1></div><button className="icon-button" aria-label="Pair a device" title="Pair a device" onClick={() => setPage('pair')}><Icon name="plus"/></button></div>
      <p className="sidebar-caption">Private connections</p>
      {device ? <button className="conversation active" onClick={() => setPage('chat')}><span className="avatar">{device.name.slice(0, 1).toUpperCase()}</span><span className="conversation-info"><strong>{device.name}</strong><small>{messages.length ? (messages.at(-1)?.file ? 'File attachment' : messages.at(-1)?.text) : connected ? 'Ready to receive' : 'Connecting'}</small></span><span className={connected ? 'online' : 'offline'}/></button> : <button className="conversation empty-convo" onClick={() => setPage('pair')}><span className="avatar add"><Icon name="plus"/></span><span className="conversation-info"><strong>Pair a device</strong><small>Start a private conversation</small></span></button>}
      <div className="sidebar-bottom"><Icon name="lock"/><span>Encrypted peer-to-peer<br/><small>Veil 0.1.8</small></span></div>
    </aside>
    <main>
      {page === 'chat' && <>
        <header className="chat-header"><span className="avatar">{device ? device.name.slice(0, 1).toUpperCase() : <Icon name="chat"/>}</span><div className="header-title"><strong>{device?.name || 'Chats'}</strong><small>{connected ? 'Ready to receive · Fingerprint confirmed' : starting ? 'Starting receiver…' : 'No active connection'}</small>{internetStatus && <small role="status">{internetStatus}</small>}</div>{device && <button className="secondary" disabled={busy || starting} onClick={disconnect}>Disconnect</button>}</header>
        <div className="chat-body">
          {!device ? <div className="empty-state"><img src="/veil-logo.png" alt=""/><h2>Your space for private chats.</h2><p>Pair another device on your network to exchange encrypted messages and files.</p><button className="primary" onClick={() => setPage('pair')}><Icon name="plus"/> Pair a device</button></div> : <><div className="chat-date">Today</div><div className="encryption-note"><Icon name="lock"/> Messages and files use an authenticated encrypted connection.</div>{messages.map(message => <div key={message.id} className={'message ' + message.direction}>{message.file ? <div className="file-message"><Icon name="attach"/><span>{fileName(message.text)}<small>{message.direction === 'in' ? message.text : 'File sent and verified'}</small></span></div> : <div className="message-text">{message.text}</div>}<div className="message-time">{message.time}{message.direction === 'out' && <Icon name="check"/>}</div></div>)}<div ref={bottom}/></>}
        </div>
        {device && <div className="compose-area">
          {showAttach && <div className="attachment"><input aria-label="File path" placeholder="Drop a file here, or enter its absolute path" value={attachment} onChange={e => setAttachment(e.target.value)}/><button className="primary" disabled={!connected || busy || !attachment} onClick={() => send(true)}>Send file</button><button className="icon-button" aria-label="Remove attachment" onClick={() => { setShowAttach(false); setAttachment(''); }}><Icon name="close"/></button></div>}
          <form className="composer" onSubmit={e => { e.preventDefault(); void send(); }}><button type="button" className="icon-button attach-button" aria-label="Attach file" title="Attach file" disabled={!connected || busy} onClick={() => setShowAttach(!showAttach)}><Icon name="attach"/></button><textarea aria-label="Message" placeholder="Write a message…" value={draft} disabled={!connected || busy} rows={1} onChange={e => setDraft(e.target.value)} onKeyDown={e => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); void send(); } }}/><button className="send-button" aria-label="Send message" disabled={!connected || busy || !draft.trim()}><Icon name="send"/></button></form>
        </div>}
      </>}
      {page === 'pair' && <div className="settings-scroll"><div className="page-heading"><button className="icon-button" aria-label="Back to chats" onClick={() => setPage('chat')}><Icon name="back"/></button><div><h2>Pair a device</h2><p>Connect two devices on the same local network.</p></div></div>
        <div className="card"><h3>Your device</h3><label>Device name<input disabled={!!device || starting} value={profile} onChange={e => { setProfile(e.target.value); setIdentity(''); setCandidate(null); }}/></label><button className="secondary" disabled={!!device || !profile || starting} onClick={loadProfile}>Load identity</button><label>Your local address<input value={local} disabled={!!device || starting} onChange={e => setLocal(e.target.value)} placeholder="192.168.1.100:9100"/></label><label>Pairing code<textarea readOnly value={ownInvite} rows={3}/></label><button className="primary" disabled={!ownInvite} onClick={copyInvite}><Icon name="copy"/> Copy pairing code</button>{notice && <small className="muted">{notice}</small>}</div>
        <div className="card"><h3>Connect to another device</h3><label>Paste the other device's pairing code<textarea rows={3} value={invite} disabled={!!device || starting} onChange={e => parseInvite(e.target.value)} placeholder="Paste pairing code"/></label>{candidate && <div className="peer-preview"><strong>{candidate.name}</strong><small>{candidate.address}</small><code>{candidate.fingerprint}</code><label className="checkbox"><input type="checkbox" checked={confirmed} disabled={!!device || starting} onChange={e => setConfirmed(e.target.checked)}/> I compared this fingerprint with the other device through a trusted channel.</label></div>}<button className="primary" disabled={!candidate || !confirmed || !validAddress(local) || !identity || !!device || starting} onClick={pair}>Pair and start receiving</button>{device && <button className="secondary" disabled={busy || starting} onClick={disconnect}>Disconnect current device</button>}</div>
      </div>}
      {page === 'settings' && <div className="settings-scroll"><div className="page-heading"><button className="icon-button" aria-label="Back to chats" onClick={() => setPage('chat')}><Icon name="back"/></button><div><h2>Settings</h2><p>Manage security and verification.</p></div></div>
<div className="card">
  <h3>Internet connection</h3>
  <p>Veil tries a direct connection, then ICE and TURN. Use the same signaling provider on both devices.</p>
  <label>Provider
    <select value={internetDraft.provider} disabled={busy || checkingInternet} onChange={e => setInternetDraft({ provider: e.target.value as InternetConfig['provider'], endpoint: '', token: '', relayOnly: false })}>
      <option value="metered">Metered Open Relay + Realtime</option>
      <option value="https">HTTPS signaling service</option>
    </select>
  </label>
  {internetDraft.provider === 'https' && <label>HTTPS signaling endpoint<input placeholder="https://veil-signaling.your-name.workers.dev" value={internetDraft.endpoint} disabled={busy || checkingInternet} onChange={e => setInternetDraft(old => ({ ...old, endpoint: e.target.value }))}/></label>}
  <label>{internetDraft.provider === 'metered' ? 'Metered publishable key' : 'Service access token'}
    <input type="password" autoComplete="off" placeholder={internetDraft.provider === 'metered' ? 'pk_live_...' : ''} value={internetDraft.token} disabled={busy || checkingInternet} onChange={e => setInternetDraft(old => ({ ...old, token: e.target.value }))}/>
  </label>
  {internetDraft.provider === 'metered' && <p>Use a free Open Relay plan and a Realtime publishable key with TURN credential injection enabled.</p>}
  <label className="checkbox"><input type="checkbox" checked={internetDraft.relayOnly} disabled={busy || checkingInternet} onChange={e => setInternetDraft(old => ({ ...old, relayOnly: e.target.checked }))}/> Force TURN relay for testing</label>
  <div className="actions">
    <button className="primary" disabled={busy || checkingInternet || !internetDraft.token || (internetDraft.provider === 'https' && !internetDraft.endpoint)} onClick={enableInternet}>{checkingInternet ? 'Checking service...' : 'Enable internet connection'}</button>
    <button className="secondary" disabled={busy || checkingInternet || !internet.token} onClick={() => setInternet({ provider: internetDraft.provider, endpoint: '', token: '', relayOnly: false })}>Disable</button>
  </div>
  {internetStatus && <p role="status">{internetStatus}</p>}
</div><div className="card"><h3>LAN verification</h3><p>Run 13 tests on two Windows devices. The tests include incorrect fingerprints, interrupted transfers and SHA-256 file verification.</p><label>Host verification address<input value={verifyAddress} onChange={e => setVerifyAddress(e.target.value)} disabled={busy} placeholder="192.168.1.100:9101"/></label><div className="actions"><button className="primary" disabled={!connected || busy} onClick={() => runVerification(true)}>Host test</button><button className="secondary" disabled={!connected || busy} onClick={() => runVerification(false)}>Join and run tests</button></div>{busy && verifyStatus && <p role="status">{verifyStatus}</p>}{verification && <><strong>{verification.kind}</strong><p className="wrap">{verification.detail}</p>{verification.report && <><h3>{verification.report.checks.length} of 13 checks passed</h3>{verification.report.checks.map((check, index) => <div key={index} className="report-row"><strong>{check.kind} · {check.direction}</strong><small>{check.evidence}</small>{check.sha256 && <code>{check.sha256}</code>}</div>)}<button className="primary" onClick={exportReport}>Export verification report</button></>}</>}</div><div className="card"><h3>Security</h3><p>ML-DSA-65 · ML-KEM-768 · AES-256-GCM · HKDF-SHA-256</p><p>Confirm peer fingerprints through a trusted channel. Veil uses an experimental protocol and has no independent audit.</p>{receivedFolder && <><h4>Received files</h4><code>{receivedFolder}</code></>}<p>Chat history stays in this session. Veil 0.1.8.</p></div></div>}
      {(error || busy) && <div className={'status-bar ' + (error ? 'error' : '')} role={error ? 'alert' : 'status'}><span>{error || (progress ? progress[0].toLocaleString() + ' / ' + progress[1].toLocaleString() + ' bytes' : 'Operation in progress')}</span>{error ? <button className="icon-button" aria-label="Dismiss error" onClick={() => setError('')}><Icon name="close"/></button> : <button className="secondary" onClick={() => { internetLink.current?.cancelSend(); void invoke('cancel_exchange').catch(e => setError(String(e))); }}>Cancel</button>}</div>}
    </main>
  </div>;
}
