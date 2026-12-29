import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
type Page = 'Identity'|'LAN Verification'|'Peers'|'Messaging'|'Files'|'Security'|'Settings'|'About';
type VerificationCheck = { kind: string; direction: string; bytes: number; sha256: string | null; evidence: string };
type VerificationReport = { status: string; sessionId: string; computerName: string; peerComputerName: string; checks: VerificationCheck[] };
type Outcome = { kind: string; detail: string; report?: VerificationReport };
const pages: Page[] = ['Identity','LAN Verification','Peers','Messaging','Files','Security','Settings','About'];
export default function App(){
 const [page,setPage]=useState<Page>('Identity');
 const [profile,setProfile]=useState('alice');
 const [identity,setIdentity]=useState('');
 const [peer,setPeer]=useState('');
 const [verified,setVerified]=useState(false);
 const [address,setAddress]=useState('127.0.0.1:9100');
 const [message,setMessage]=useState('');
 const [file,setFile]=useState('');
 const [directory,setDirectory]=useState('');
 const [busy,setBusy]=useState(false);
 const [outcome,setOutcome]=useState<Outcome|null>(null);
 const [error,setError]=useState('');
 const [progress,setProgress]=useState<[number,number]|null>(null);
 const [verificationStatus,setVerificationStatus]=useState('');
 useEffect(()=>{const subscription=listen<string>('veil-verification-status',event=>setVerificationStatus(event.payload));return ()=>{void subscription.then(unlisten=>unlisten()).catch(()=>{})}},[]);
 useEffect(()=>{const subscription=listen<[number,number]>('veil-progress',event=>setProgress(event.payload));return ()=>{void subscription.then(unlisten=>unlisten()).catch(()=>{})}},[]);
 const ready=!!identity && verified && /^[0-9a-f]{64}$/i.test(peer);
 async function createIdentity(){setBusy(true);setError('');try{setIdentity(await invoke<string>('identity',{profile}));setVerified(false)}catch(e){setError(String(e))}finally{setBusy(false)}}
 async function operate(mode:'send'|'file'|'listen'){
   setBusy(true);setError('');setOutcome(null);setProgress(null);
   try{setOutcome(await invoke<Outcome>('exchange',{request:{profile,address,peer,mode,message,file,directory}}));}
   catch(e){setError(String(e))}finally{setBusy(false)}
 }
 const field=(label:string,value:string,change:(v:string)=>void,placeholder?:string)=><label>{label}<input value={value} onChange={e=>change(e.target.value)} placeholder={placeholder} disabled={busy}/></label>;
 return <div className="shell"><aside><div className="brand"><img className="brand-logo" src="/veil-logo.png" alt="" width={42} height={42}/><div>VEIL<small>Secure communication</small></div></div><nav aria-label="Main navigation">{pages.map((p)=><button key={p} onClick={()=>setPage(p)} className={page===p?'active':''}>{p}<span>{page===p?'›':''}</span></button>)}</nav><div className="aside-footer"><span className="dot"/> Academic prototype <small>Protocol v1 · Local & LAN</small></div></aside>
 <main><header><span className="eyebrow">VEIL / {page.toUpperCase()}</span><span className="state">{busy?'Operation active':ready?'Peer fingerprint confirmed':'Setup required'}</span></header><section className="content"><h1>{page}</h1>
 {page==='Identity'&&<><p>Create or load an identity backed by your operating system's credential store.</p><div className="panel">{field('Identity profile',profile,v=>{setProfile(v);setIdentity('');setVerified(false)})}<button className="primary" disabled={busy||!profile} onClick={createIdentity}>Load identity</button>{identity&&<div className="fingerprint"><span>YOUR SHA-256 FINGERPRINT</span><code>{identity}</code><p>Share this fingerprint with your peer through an independent trusted channel.</p></div>}</div></>}
 {page==='Peers'&&<><p>Enter the peer fingerprint and compare it through a trusted channel before connecting.</p><div className="panel">{field('Peer fingerprint',peer,v=>{setPeer(v.trim());setVerified(false)},'64 hexadecimal characters')}<label className="check"><input type="checkbox" checked={verified} onChange={e=>setVerified(e.target.checked)} disabled={busy||!/^[0-9a-f]{64}$/i.test(peer)}/> I have independently verified this fingerprint.</label>{field('Peer or listen address',address,setAddress,'127.0.0.1:9100')}</div></>}
 {page==='Messaging'&&<><p>Send an encrypted message or wait for a verified peer to connect.</p><div className="panel">{field('Address',address,setAddress)}<label>Message<textarea value={message} onChange={e=>setMessage(e.target.value)} disabled={busy} placeholder="Write a message…" rows={5}/></label><div className="actions"><button className="primary" disabled={busy||!ready||!message} onClick={()=>operate('send')}>Send message</button><button disabled={busy||!ready} onClick={()=>operate('listen')}>Listen for peer</button></div></div></>}
 {page==='Files'&&<><p>Transfer a local file to a verified peer. Received content is checked and saved without overwriting an existing file.</p><div className="panel">{field('Address',address,setAddress)}{field('File to send',file,setFile,'Absolute file path')}<button className="primary" disabled={busy||!ready||!file} onClick={()=>operate('file')}>Send file</button>{field('Receive directory',directory,setDirectory,'Existing absolute directory')}<button disabled={busy||!ready||!directory} onClick={()=>operate('listen')}>Receive file</button></div></>}
 {page==='LAN Verification'&&<><p>Load your identity and confirm the other fingerprint in Peers on both computers. The host enters its own Wi-Fi IPv4 address. The joining computer enters that same address.</p><div className="panel">{field('Host address and port',address,setAddress,'192.168.1.101:9100')}<p>Start Host first, then Join. Veil runs 13 checks automatically. These include messages, file hashes (up to 64 MiB), wrong fingerprints, interrupted transfers and idle listener cancellation. Reports save automatically.</p><div className="actions">{[true,false].map(host=><button key={String(host)} disabled={busy||!ready} onClick={async()=>{setBusy(true);setError('');setOutcome(null);try{setOutcome(await invoke<Outcome>('verify_lan',{request:{profile,address,peer,confirmed:verified,host}}))}catch(e){setError(String(e))}finally{setBusy(false)}}}>{host?'Host verification':'Join and run tests'}</button>)}</div></div></>}
 {page==='Security'&&<><p>Session details are based on the implemented protocol and most recent operation.</p><div className="panel security">{[['Identity authentication','ML-DSA-65'],['Ephemeral exchange','ML-KEM-768'],['Record encryption','AES-256-GCM'],['Key derivation','HKDF-SHA-256'],['Peer verification',verified?'Confirmed by you':'Pending'],['Last exchange',outcome?'Authenticated operation completed':'No completed exchange']].map(([a,b])=><div key={a}><span>{a}</span><strong>{b}</strong></div>)}</div></>}
 {page==='Settings'&&<><p>Configure the address used for messaging and file transfer during this application session.</p><div className="panel">{field('Address',address,setAddress)}{field('Receive directory',directory,setDirectory)}<button disabled={busy} onClick={()=>{setAddress('127.0.0.1:9100');setDirectory('')}}>Reset connection settings</button></div></>}
 {page==='About'&&<><p>Veil 0.1.3 — Post-Quantum Secure Communication Framework.</p><div className="panel"><h2>Academic research prototype</h2><p>Veil uses standardized cryptographic algorithms in an experimental protocol. It has no independent audit or production certification. Peer fingerprints must be verified independently. Network addresses, timing and transfer sizes may be exposed.</p></div></>}
 {busy&&<div role="status" className="notice">Operation in progress <button onClick={()=>invoke('cancel_exchange').catch(e=>setError(String(e)))}>Cancel</button>{progress&&<div><progress value={progress[0]} max={Math.max(progress[1],1)}/><p>{progress[0].toLocaleString()} / {progress[1].toLocaleString()} bytes</p></div>}</div>}
 {error&&<div role="alert" className="notice error">{error}</div>}
 {outcome&&<div role="status" className="notice"><strong>{outcome.kind}</strong><p>{outcome.detail}</p></div>}
 {busy&&page==='LAN Verification'&&<p role="status">{verificationStatus||'Starting verification'}</p>}
 {outcome?.report&&<div className="panel"><strong>{outcome.report.checks.length} of 13 checks passed</strong><p>{outcome.report.computerName} / {outcome.report.peerComputerName}</p>{outcome.report.checks.map((check,index)=><div key={index}><strong>{check.kind} · {check.direction}</strong><p>{check.evidence}</p>{check.sha256&&<code>{check.bytes.toLocaleString()} bytes · {check.sha256}</code>}</div>)}</div>}
 {outcome?.report&&<button onClick={()=>{const url=URL.createObjectURL(new Blob([JSON.stringify(outcome.report,null,2)],{type:'application/json'}));const link=document.createElement('a');link.href=url;link.download='Veil-LAN-Report.json';link.click();setTimeout(()=>URL.revokeObjectURL(url),1000)}}>Export verification report</button>}
 </section><footer>Experimental protocol · Verify fingerprints before exchanging data.</footer></main></div>
}
