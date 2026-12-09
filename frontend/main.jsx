import React, { useEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import * as Tabs from '@radix-ui/react-tabs';
import { ArrowUpRightIcon as ArrowUpRight } from '@phosphor-icons/react/dist/csr/ArrowUpRight';
import { HeartIcon as Heart } from '@phosphor-icons/react/dist/csr/Heart';
import { StarIcon as Star } from '@phosphor-icons/react/dist/csr/Star';
import { GiftIcon as Gift } from '@phosphor-icons/react/dist/csr/Gift';
import { DiamondIcon as Diamond } from '@phosphor-icons/react/dist/csr/Diamond';
import { UsersThreeIcon as Raid } from '@phosphor-icons/react/dist/csr/UsersThree';
import { CoinsIcon as Coins } from '@phosphor-icons/react/dist/csr/Coins';
import { PlugsIcon as Plugs } from '@phosphor-icons/react/dist/csr/Plugs';
import { BellSimpleIcon as Bell } from '@phosphor-icons/react/dist/csr/BellSimple';
import { SpeakerHighIcon as SpeakerOn } from '@phosphor-icons/react/dist/csr/SpeakerHigh';
import { SpeakerSlashIcon as SpeakerOff } from '@phosphor-icons/react/dist/csr/SpeakerSlash';
import { CaretDownIcon as ChevronDown } from '@phosphor-icons/react/dist/csr/CaretDown';
import { QuestionIcon as CircleHelp } from '@phosphor-icons/react/dist/csr/Question';
import { ClipboardTextIcon as Clipboard } from '@phosphor-icons/react/dist/csr/ClipboardText';
import { CopySimpleIcon as Copy } from '@phosphor-icons/react/dist/csr/CopySimple';
import { RobotIcon as Robot } from '@phosphor-icons/react/dist/csr/Robot';
import { EyeIcon as Eye } from '@phosphor-icons/react/dist/csr/Eye';
import { UploadSimpleIcon as Upload } from '@phosphor-icons/react/dist/csr/UploadSimple';
import { ImageIcon } from '@phosphor-icons/react/dist/csr/Image';
import { GameControllerIcon as Gamepad2 } from '@phosphor-icons/react/dist/csr/GameController';
import { LinkSimpleIcon as Link2 } from '@phosphor-icons/react/dist/csr/LinkSimple';
import { LockSimpleIcon as Lock } from '@phosphor-icons/react/dist/csr/LockSimple';
import { MonitorIcon as Monitor } from '@phosphor-icons/react/dist/csr/Monitor';
import { PlayIcon as Play } from '@phosphor-icons/react/dist/csr/Play';
import { ShieldCheckIcon as ShieldCheck } from '@phosphor-icons/react/dist/csr/ShieldCheck';
import { SlidersHorizontalIcon as SlidersHorizontal } from '@phosphor-icons/react/dist/csr/SlidersHorizontal';
import { LockSimpleOpenIcon as Unlock } from '@phosphor-icons/react/dist/csr/LockSimpleOpen';
import { SpeakerSlashIcon as VolumeX } from '@phosphor-icons/react/dist/csr/SpeakerSlash';
import { XIcon as CloseIcon } from '@phosphor-icons/react/dist/csr/X';
import { ChatsCircleIcon as ChatIcon } from '@phosphor-icons/react/dist/csr/ChatsCircle';
import { ScreencastIcon as ObsIcon } from '@phosphor-icons/react/dist/csr/Screencast';
import { HandCoinsIcon as LivePixIcon } from '@phosphor-icons/react/dist/csr/HandCoins';
import { SignInIcon as SignIn } from '@phosphor-icons/react/dist/csr/SignIn';
import { SignOutIcon as SignOut } from '@phosphor-icons/react/dist/csr/SignOut';
import { SparkleIcon as Sparkle } from '@phosphor-icons/react/dist/csr/Sparkle';
import { HouseIcon as House } from '@phosphor-icons/react/dist/csr/House';
import { PaletteIcon as Palette } from '@phosphor-icons/react/dist/csr/Palette';
import { CheckCircleIcon as Check } from '@phosphor-icons/react/dist/csr/CheckCircle';
import { PlusIcon as Plus } from '@phosphor-icons/react/dist/csr/Plus';
import { ArrowClockwiseIcon as Refresh } from '@phosphor-icons/react/dist/csr/ArrowClockwise';
import { LightningIcon as Lightning } from '@phosphor-icons/react/dist/csr/Lightning';
import { SpeakerHighIcon as Speaker } from '@phosphor-icons/react/dist/csr/SpeakerHigh';
import { CaretRightIcon as CaretRight } from '@phosphor-icons/react/dist/csr/CaretRight';
import logo from '../ui/assets/enquadrae-mark.png';
import { ArrowLeftIcon as ArrowLeft } from '@phosphor-icons/react/dist/csr/ArrowLeft';
import { ArrowRightIcon as ArrowRight } from '@phosphor-icons/react/dist/csr/ArrowRight';
import emote from '../ui/assets/demo-emote.png';
import '../ui/sounds.js';
import './panel.css';

const bridge = window.__TAURI__;
const invoke = (command, args) => bridge
  ? bridge.core.invoke(command, args)
  : Promise.reject('Abra o Enquadraê no Windows para usar esta função.');
const fallback = { width:350, height:310, opacity:100, inactivity:25, arrivals:true };
const providers = [
  { id:'streamlabs', title:'Streamlabs', description:'Follows, inscrições e eventos.', action:'Abrir alertas', size:'410 × 245 px', icon:Bell, dashboard:'Caixa de alertas' },
  { id:'livepix', title:'LivePix', description:'Notificações do seu widget de apoio.', action:'Abrir alertas', size:'410 × 245 px', icon:LivePixIcon },
  { id:'viewers', title:'Espectadores', description:'Audiência das plataformas selecionadas.', action:'Abrir contador', size:'410 × 100 px', icon:Eye, dashboard:'Contador no Streamlabs' },
  { id:'twitch', title:'Twitch', description:'Follows, subs, bits, raids e pontos direto da Twitch.', action:'Abrir alertas', size:'410 × 245 px', icon:Sparkle, native:true },
];
const samples = [
  ['twitch','Twitch','bia_online','Boa live!'],
  ['youtube','YouTube','mari_live','Cheguei!'],
  ['kick','Kick','leo_joga','O áudio tá ótimo'],
  ['facebook','Facebook','cami_clips','Boa noite, chat!'],
  ['x','X','gabs_live','Bora pra próxima'],
];
const labelError = error => typeof error === 'string' ? error : error?.message || 'Não consegui concluir a ação.';

function useOverlayState() {
  const [state, setState] = useState(null);
  const [error, setError] = useState('');
  const reload = async () => {
    const next = await invoke('read_state');
    setState(next);
  };
  useEffect(() => {
    if (!bridge) return;
    let active = true;
    const apply = value => { if (active) setState(value); };
    const refresh = () => invoke('read_state').then(apply).catch(err => {
      if (active) setError(labelError(err));
    });
    const subscriptions = [
      bridge.event.listen('overlay-state', event => apply(event.payload)),
      bridge.event.listen('overlay-closed', refresh),
      bridge.event.listen('connect-result', event => window.dispatchEvent(new CustomEvent('enquadrae-connect', { detail:event.payload }))),
    ];
    for (const pending of subscriptions) pending.catch(err => { if (active) setError(labelError(err)); });
    void refresh();
    return () => {
      active = false;
      for (const pending of subscriptions) pending.then(unlisten => unlisten(), () => {});
    };
  }, []);
  return { state, setState, reload, error };
}

function useWidgetLink({ provider, reload, report }) {
  const [input, setInput] = useState('');
  const field = useRef(null);

  async function save(value) {
    if (!value.trim()) return;
    try {
      if (await invoke('save_link', { provider, input:value })) {
        await reload();
        report('Link salvo neste PC.');
      }
    } catch (error) { report(labelError(error), true); }
  }

  async function paste() {
    try {
      const value = await invoke(provider ? 'alert_clipboard' : 'clipboard_link', provider ? { provider } : undefined);
      setInput(value);
      await save(value);
    } catch (error) { report(labelError(error), true); }
  }

  return { input, clear:() => setInput(''), paste, field, props:{
    value:input,
    onChange:event => setInput(event.target.value),
    onBlur:() => save(input),
    onPaste:() => requestAnimationFrame(() => { if (field.current) void save(field.current.value); }),
  } };
}

function Hint({ notice }) {
  return <p className={`hint ${notice?.error ? 'error' : ''}`} role="status">{notice?.text}</p>;
}

function LinkField({ id, saved, link, disabled }) {
  return <>
    <label className="field-label" htmlFor={id}>URL do widget</label>
    <div className="link-field">
      <Link2 size={16}/>
      <input id={id} ref={link.field} type="password" disabled={disabled}
        placeholder={saved ? 'Link salvo · cole outro para trocar' : 'Cole o link do widget'}
        autoComplete="off" spellCheck="false" {...link.props}/>
      <button type="button" className="icon-button" aria-label="Colar URL"
        title="Colar URL" onClick={link.paste} disabled={disabled}><Clipboard size={16}/></button>
    </div>
  </>;
}

function Status({ active, children }) {
  return <span className="status" data-active={Boolean(active)}><i aria-hidden="true"/>{children}</span>;
}

function ChatPreview() {
  return <div className="monitor">
    <div className="monitor-top"><span><Monitor size={15}/> Prévia do chat</span><span className="preview-tag">Exemplo</span></div>
    <div className="stage">
      <div className="frame-mark top-left"/><div className="frame-mark bottom-right"/>
      <div className="feed" aria-label="Amostra de mensagens">
        {samples.map(([brand, platform, user, message]) => <div className="chat-line" key={brand}>
          <span className={`brand ${brand}`} role="img" aria-label={platform}/>
          <div>{brand === 'twitch' && <span className="sample-badge" role="img" aria-label="Moderador"><ShieldCheck size={13} weight="duotone"/></span>}<b>{user}</b><span>{message}</span>{brand === 'twitch' && <img className="sample-emote" src={emote} alt="Emote de exemplo"/>}</div>
        </div>)}
      </div>
    </div>
  </div>;
}

function Preferences({ state, setState, reload, report }) {
  const prefs = { ...fallback, ...state?.prefs };
  const [draft, setDraft] = useState(prefs);
  useEffect(() => setDraft(state?.prefs || fallback), [state?.prefs]);
  const dimensions = ['width','height','opacity'];
  const limits = { width:[280,580], height:[190,560], opacity:[40,100] };
  async function changeSize() {
    try {
      const values = Object.fromEntries(dimensions.map(key => [key,draft[key]]));
      if (dimensions.every(key => values[key] === prefs[key])) return;
      await invoke('adjust', values);
      setState(prev => prev && { ...prev, prefs:{ ...prev.prefs, ...values } });
    } catch (error) { report(labelError(error),true); void reload().catch(() => {}); }
  }
  async function changeBehavior(patch) {
    const values = { inactivity:prefs.inactivity, arrivals:prefs.arrivals, ...patch };
    try {
      await invoke('chat_behavior', values);
      setState(prev => prev && { ...prev, prefs:{ ...prev.prefs, ...values } });
    } catch (error) { report(labelError(error),true); }
  }
  return <details className="tuning">
    <summary><SlidersHorizontal size={17}/> Ajustes da sobreposição <ChevronDown size={16} className="chevron"/></summary>
    <div className="tuning-body">
      {dimensions.map((key,index) => <label className="range-row" key={key}>
        <span>{['Largura','Altura','Opacidade'][index]}</span>
        <output>{draft[key]}{key === 'opacity' ? '%' : ' px'}</output>
        <input type="range" min={limits[key][0]} max={limits[key][1]} value={draft[key]}
          onChange={event => { const value = Number(event.target.value); setDraft(prev => ({ ...prev, [key]:value })); }}
          onPointerUp={changeSize} onKeyUp={changeSize} onBlur={changeSize}/>
      </label>)}
      <label className="choice">Sumir sem mensagens
        <select value={prefs.inactivity} onChange={event => changeBehavior({inactivity:Number(event.target.value)})}>
          {[10,15,25,30,45,60,90,120,0].map(sec => <option key={sec} value={sec}>{sec ? `${sec} s` : 'Nunca'}</option>)}
        </select>
      </label>
      <label className="choice">Marcar primeira mensagem
        <input type="checkbox" checked={prefs.arrivals} onChange={event => changeBehavior({arrivals:event.target.checked})}/>
      </label>
    </div>
  </details>;
}

function useConnectNotices(report) {
  useEffect(() => {
    const listener = event => report(event.detail.text, event.detail.error);
    window.addEventListener('enquadrae-connect', listener);
    return () => window.removeEventListener('enquadrae-connect', listener);
  });
}

function useAction(initial) {
  const [notice, setNotice] = useState(initial ? { text:initial } : {});
  const [busy, setBusy] = useState(false);
  const report = (text, error) => setNotice({ text, error });
  async function run(action) {
    setBusy(true);
    try { await action(); }
    catch (error) { report(labelError(error), true); }
    finally { setBusy(false); }
  }
  return { notice, report, busy, run };
}

/* ---------- OBS (obs-websocket v5) ---------- */

const obsStore = { socket:null, status:'off', version:'', scene:'', error:'', needsPassword:false, listeners:new Set(), pending:new Map(), id:0 };
const obsEmit = () => obsStore.listeners.forEach(listener => listener({ ...obsStore }));
const toBase64 = buffer => btoa(String.fromCharCode(...new Uint8Array(buffer)));
const sha = async text => toBase64(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text)));

function obsRequest(requestType, requestData) {
  return new Promise((resolve, reject) => {
    const socket = obsStore.socket;
    if (!socket || obsStore.status !== 'on') return reject('Conecte o OBS primeiro.');
    const requestId = String(++obsStore.id);
    obsStore.pending.set(requestId, { resolve, reject });
    socket.send(JSON.stringify({ op:6, d:{ requestType, requestId, requestData } }));
    setTimeout(() => { if (obsStore.pending.delete(requestId)) reject('O OBS não respondeu.'); }, 8000);
  });
}

function obsConnect(port, password, quiet = false) {
  obsStore.socket?.close();
  obsStore.status = 'connecting'; obsStore.error = ''; obsEmit();
  let socket;
  try { socket = new WebSocket(`ws://127.0.0.1:${port}`); }
  catch { obsStore.status = 'off'; obsStore.error = 'Porta inválida.'; obsEmit(); return; }
  obsStore.socket = socket;
  socket.onmessage = async event => {
    const { op, d } = JSON.parse(event.data);
    if (op === 0) {
      const identify = { rpcVersion:1, eventSubscriptions:4 };
      if (d.authentication) {
        if (!password) { obsStore.needsPassword = true; obsStore.error = ''; obsEmit(); socket.close(); return; }
        identify.authentication = await sha(await sha(password + d.authentication.salt) + d.authentication.challenge);
      }
      obsStore.version = d.obsWebSocketVersion;
      socket.send(JSON.stringify({ op:1, d:identify }));
    } else if (op === 2) {
      obsStore.status = 'on'; obsStore.needsPassword = false; obsStore.error = ''; obsEmit();
      obsRequest('GetCurrentProgramScene').then(scene => { obsStore.scene = scene.currentProgramSceneName || scene.sceneName; obsEmit(); }).catch(() => {});
    } else if (op === 5 && d.eventType === 'CurrentProgramSceneChanged') {
      obsStore.scene = d.eventData.sceneName; obsEmit();
    } else if (op === 7) {
      const waiting = obsStore.pending.get(d.requestId);
      if (!waiting) return;
      obsStore.pending.delete(d.requestId);
      if (d.requestStatus.result) waiting.resolve(d.responseData || {});
      else waiting.reject({ code:d.requestStatus.code, message:d.requestStatus.comment || 'O OBS recusou o pedido.' });
    }
  };
  socket.onclose = event => {
    if (obsStore.socket !== socket) return;
    if (event.code === 4009) { obsStore.error = 'Senha errada. Confira em “Mostrar informações de conexão” no OBS.'; obsStore.needsPassword = true; }
    else if (quiet) obsStore.error = '';
    else if (obsStore.status === 'connecting' && !obsStore.error) obsStore.error = 'Não achei o OBS. Ele está aberto com o WebSocket ativado?';
    obsStore.status = 'off'; obsStore.socket = null; obsEmit();
  };
}

function useObs() {
  const [obs, setObs] = useState({ ...obsStore });
  useEffect(() => { obsStore.listeners.add(setObs); return () => obsStore.listeners.delete(setObs); }, []);
  return obs;
}

async function addToObs({ name, url, width, height }) {
  const scene = obsStore.scene;
  const inputSettings = { url, width, height, reroute_audio:false, shutdown:false, restart_when_active:false };
  try {
    await obsRequest('CreateInput', { sceneName:scene, inputName:name, inputKind:'browser_source', inputSettings, sceneItemEnabled:true });
    return `“${name}” adicionada à cena ${scene}.`;
  } catch (error) {
    if (error?.code !== 601) throw error.message || error;
    // Already exists: refresh its URL and size, and make sure it is in the current scene.
    await obsRequest('SetInputSettings', { inputName:name, inputSettings, overlay:true });
    try { await obsRequest('CreateSceneItem', { sceneName:scene, sourceName:name, sceneItemEnabled:true }); }
    catch { /* already in the scene */ }
    return `“${name}” atualizada na cena ${scene}.`;
  }
}

/* ---------- shared bits ---------- */

function Toggle({ label, hint, checked, onChange, disabled }) {
  return <label className="toggle">
    <span><b>{label}</b>{hint && <small>{hint}</small>}</span>
    <input type="checkbox" role="switch" checked={checked} disabled={disabled} onChange={event => onChange(event.target.checked)}/>
    <i aria-hidden="true"/>
  </label>;
}

function Slider({ label, value: raw, min, max, step = 1, unit, onCommit, onDrag }) {
  const value = Number.isFinite(raw) ? raw : min;
  const [draft, setDraft] = useState(value);
  useEffect(() => setDraft(value), [value]);
  const commit = () => { if (draft !== value) onCommit(draft); };
  return <label className="slider">
    <span>{label}</span><output>{draft}{unit}</output>
    <input type="range" min={min} max={max} step={step} value={draft} style={{ '--fill':`${(draft - min) / (max - min) * 100}%` }}
      onChange={event => { const next = Number(event.target.value); setDraft(next); onDrag?.(next); }} onPointerUp={commit} onKeyUp={commit} onBlur={commit}/>
  </label>;
}

function Choice({ options, value, onChange, label, big }) {
  return <div className={big ? 'choices big' : 'choices'} role="radiogroup" aria-label={label}>
    {options.map(([id, title, note]) => <button type="button" key={id} role="radio" aria-checked={value === id} onClick={() => onChange(id)}>
      <b>{title}</b>{note && <small>{note}</small>}{big && <i className="pick" aria-hidden="true"></i>}
    </button>)}
  </div>;
}

function Section({ title, icon:Icon, children, aside }) {
  return <section className="panel-card">
    <header><span className="card-icon"><Icon size={18} weight="duotone"/></span><h2>{title}</h2>{aside}</header>
    {children}
  </section>;
}

/** Sound and picture files, fetched once per version: the snapshot only carries versions. */
const mediaCache = {};
function useMedia(versions) {
  const [, bump] = useState(0);
  const wanted = JSON.stringify(versions || {});
  useEffect(() => {
    const now = versions || {};
    for (const key of Object.keys(mediaCache)) if (!now[key]) delete mediaCache[key];
    for (const [key, version] of Object.entries(now)) {
      if (mediaCache[key]?.version === version) continue;
      invoke('alert_media', { key }).then(data => { mediaCache[key] = { version, data }; bump(n => n + 1); }).catch(() => {});
    }
  }, [wanted]);
  return key => (versions?.[key] && mediaCache[key]?.version === versions[key]) ? mediaCache[key].data : null;
}

function useLook(state, setState, report) {
  const look = state?.look;
  async function patch(part, values) {
    if (!look) return;
    const next = { ...look, [part]:{ ...look[part], ...values } };
    setState(prev => prev && { ...prev, look:next });
    try { setState(await invoke('set_look', { look:next })); }
    catch (error) { report(labelError(error), true); }
  }
  return [look, patch];
}

function Live({ src, label, children }) {
  return <div className="live">
    <div className="live-top"><span className="rec"/> {label}<span className="tag">Prévia ao vivo</span></div>
    <div className="live-stage">
      {src ? <iframe src={src} title={label} tabIndex={-1}/> : children}
    </div>
  </div>;
}

/* ---------- Início ---------- */

function Step({ done, logo, title, optional, text, children }) {
  return <li className="step" data-done={done}>
    <span className={`step-mark logo-tile ${logo}`}>
      {logo === 'ai' ? <><span className="ai-half claude"><span className="brand"/></span><span className="ai-half openai"><span className="brand"/></span></> : <span className={`brand ${logo}`} aria-hidden="true"/>}
      {done && <span className="step-check"><Check size={11} weight="bold"/></span>}
    </span>
    <div className="step-text"><b>{title}{optional && <span className="tag">Opcional</span>}</b><p>{text}</p></div>
    <div className="step-action">{children}</div>
  </li>;
}

const ASK_MS = 90_000;
const AI_CLIENTS = [
  { id:'claude', label:'Claude', logo:'claude' },
  { id:'chatgpt', label:'ChatGPT', logo:'openai' },
  { id:'claude-code', label:'Claude Code', logo:'claude', code:true },
  { id:'codex', label:'Codex', logo:'openai', code:true },
];

function AiLogos() {
  return <span className="ai-logos" aria-hidden="true"><span className="ai-mark claude"><span className="brand"/></span><span className="ai-mark openai"><span className="brand"/></span></span>;
}

function AiStep({ state, setState, run, report, busy }) {
  const twitch = state?.twitch_login;
  const on = state?.ai_enabled === true;
  const ready = on && state?.ai_ready === true;
  const grant = () => run(async () => { await invoke('twitch_login', { extended:true }); report('Na janela da Twitch, clique em Autorizar. Aparecem permissões novas para o assistente.'); });
  const [picking, setPicking] = useState(false);
  const link = client => run(async () => { report(await invoke('ai_connect', { client })); setPicking(false); });
  const apps = state?.ai_clients || [];
  const rawSeen = state?.ai_seen || [];
  // O app do ChatGPT roda o Codex por dentro e pode se apresentar como Codex.
  const seen = apps.filter(id => rawSeen.includes(id) || (id === 'chatgpt' && rawSeen.includes('codex')));
  const name = id => AI_CLIENTS.find(client => client.id === id)?.label || id;
  const text = !twitch ? 'Entre com a Twitch primeiro.'
    : !on ? 'Peça ao Claude ou ao ChatGPT para ler o chat, trocar o título, criar enquete. Tudo que mexe no canal pede sua confirmação aqui.'
    : !ready ? 'Falta autorizar as permissões novas na Twitch.'
    : picking ? 'Qual app de IA você usa? Ele é configurado e aberto sozinho.'
    : seen.length ? 'Converse com ele. Por exemplo: "o que o chat está falando?"'
    : apps.length ? 'Configurado. Abra o app de IA e ele se conecta sozinho.'
    : 'Ligado. Conecte o app de IA que você usa (só uma vez) e converse com ele.';
  const waiting = apps.filter(id => !seen.includes(id));
  const join = ids => ids.map(name).join(' e ');
  const status = ready && !picking && apps.length > 0 && <span className="ai-line">
    {seen.length > 0 && <span className="ai-ok">Conectado ao {join(seen)}.</span>}
    {waiting.length > 0 && <span> {join(waiting)}: abra o app para conectar.</span>}</span>;
  const groups = ['claude', 'openai'].map(logo => {
    const ids = apps.filter(id => AI_CLIENTS.find(item => item.id === id)?.logo === logo);
    return { logo, ids, on: ids.some(id => seen.includes(id)) };
  }).filter(group => group.ids.length);
  const avatars = ready && !picking && groups.length > 0 && <span className="ai-avatars">{groups.map(group =>
    <span key={group.logo} className={`ai-mark ${group.logo}`} data-on={group.on}
      title={group.ids.map(id => `${name(id)}: ${seen.includes(id) ? 'conectado' : 'esperando abrir'}`).join(' · ')}><span className="brand"/></span>)}</span>;
  return <Step logo="ai" optional done={ready} title="Assistente de IA" text={<>{status || text}{status && seen.length > 0 && <span className="ai-tip">Peça, por exemplo: "o que o chat está falando?"</span>}</>}>
    {avatars}
    {twitch && !on && <button type="button" disabled={busy} onClick={() => run(async () => { setState(await invoke('ai_enable', { on:true })); if (!state?.ai_ready) await grant(); })}>Ligar</button>}
    {on && !ready && <button type="button" disabled={busy} onClick={grant}><SignIn size={15}/> Dar permissões</button>}
    {ready && (picking
      ? <div className="ai-pick" role="group" aria-label="App de IA">
          {AI_CLIENTS.map(client =>
            <button type="button" className="ai-client" key={client.id} title={client.code ? `${client.label} no terminal` : `App do ${client.label}`} disabled={busy} onClick={() => link(client.id)}>
              <span className={`ai-mark ${client.logo}`} aria-hidden="true"><span className="brand"/></span>
              {client.label}{client.code && <small>CLI</small>}
            </button>)}
          <button type="button" className="icon-button" aria-label="Voltar" onClick={() => setPicking(false)}><CloseIcon size={14}/></button>
        </div>
      : <button type="button" className={apps.length ? 'quiet small' : 'primary'} disabled={busy} onClick={() => setPicking(true)}>{apps.length ? 'Outro app' : <>Conectar app <ArrowRight size={15}/></>}</button>)}
    {on && !picking && <button type="button" className="quiet small" disabled={busy} onClick={() => run(async () => setState(await invoke('ai_enable', { on:false })))}>Desligar</button>}
  </Step>;
}

/** Asks the person before the AI changes anything on the channel. */
function AiAsk() {
  const [asks, setAsks] = useState([]);
  useEffect(() => {
    if (!bridge) return;
    const subscriptions = [
      bridge.event.listen('ai-ask', event => setAsks(list => [...list, { ...event.payload, at:Date.now() }])),
      bridge.event.listen('ai-ask-done', event => setAsks(list => list.filter(ask => ask.id !== event.payload))),
    ];
    return () => { for (const pending of subscriptions) pending.then(unlisten => unlisten(), () => {}); };
  }, []);
  const ask = asks[0];
  if (!ask) return null;
  const answer = allow => {
    setAsks(list => list.filter(item => item.id !== ask.id));
    invoke('ai_answer', { id:ask.id, allow }).catch(() => {});
  };
  return <div className="ai-ask" role="alertdialog" aria-modal="true" aria-labelledby="ai-ask-text">
    <div className="ai-ask-box">
      <span className="ai-ask-label"><Robot size={16} weight="duotone"/> O assistente de IA pediu</span>
      <p id="ai-ask-text">{ask.text}</p>
      <div className="ai-ask-actions">
        <button type="button" className="quiet" onClick={() => answer(false)}>Negar</button>
        <button type="button" className="primary" autoFocus onClick={() => answer(true)}>Permitir</button>
      </div>
      {asks.length > 1 && <small>Mais {asks.length - 1} pedido{asks.length > 2 ? 's' : ''} na fila</small>}
      <span className="ai-ask-time" key={ask.id} title="Sem resposta, o pedido é negado sozinho"
        style={{ animationDelay:`-${Math.min(Date.now() - ask.at, ASK_MS)}ms` }}/>
    </div>
  </div>;
}

function Home({ state, setState, reload, go }) {
  const { notice, report, busy, run } = useAction();
  const obs = useObs();
  useConnectNotices(report);
  const twitch = state?.twitch_login;
  const alert = state?.alerts?.[3];
  const pix = state?.alerts?.[1];
  const chatReady = state?.source === 'twitch' ? Boolean(state?.twitch) : state?.saved;
  const greeting = twitch ? `E aí, ${twitch}!` : 'Bora configurar sua live';
  return <>
    <div className="heading"><div><h1>{greeting}</h1><p>{twitch ? 'Tudo pronto para abrir o chat e os alertas.' : 'Só a Twitch é obrigatória. O resto você liga quando quiser.'}</p></div>
      <button type="button" className="quiet small" onClick={() => window.dispatchEvent(new Event('enquadrae-setup'))}>Configurar do zero</button></div>
    <ol className="steps">
      <Step logo="twitch" done={Boolean(twitch)} title="Conectar a Twitch" text={twitch ? `Conectado como ${twitch}. Chat e alertas já sabem seu canal.` : 'Chat, follows, subs, bits, raids e pontos, sem copiar link nenhum.'}>
        {twitch
          ? <button type="button" className="quiet" disabled={busy} onClick={() => run(async () => setState(await invoke('twitch_logout')))}><SignOut size={15}/> Sair</button>
          : <button type="button" className="twitch-login" disabled={busy || !state?.twitch_client} onClick={() => run(async () => { await invoke('twitch_login'); report('Entre na sua conta na janela da Twitch.'); })}><SignIn size={16}/> Entrar com a Twitch</button>}
      </Step>
      <Step logo="streamlabs" optional done={Boolean(state?.saved)} title="Streamlabs" text={state?.saved ? 'Widgets do Streamlabs prontos: chat multiplataforma, alertas e contador.' : 'Para juntar YouTube e Kick no chat ou usar seus alertas do Streamlabs.'}>
        <button type="button" disabled={busy} onClick={() => run(async () => { await invoke('streamlabs_connect'); report('Abriu uma janela: entre na sua conta do Streamlabs. O resto é automático.'); })}>
          {state?.saved ? <><Refresh size={15}/> Reconectar</> : <><SignIn size={15}/> Conectar</>}</button>
      </Step>
      <Step logo="obs" optional done={obs.status === 'on'} title="OBS Studio" text={obs.status === 'on' ? `Conectado. Cena atual: ${obs.scene || '…'}.` : 'Coloca o chat e os alertas na sua cena com um clique.'}>
        <button type="button" onClick={() => go('obs')}>{obs.status === 'on' ? 'Ver fontes' : 'Configurar'} <CaretRight size={14}/></button>
      </Step>
      <AiStep state={state} setState={setState} run={run} report={report} busy={busy}/>
    </ol>
    <Hint notice={notice}/>
    <h2 className="section-title">Na sua tela</h2>
    <div className="quick">
      <ScreenSwitch icon={ChatIcon} title="Chat" on={Boolean(state?.opened)} ready={chatReady}
        text={state?.opened ? 'Aparecendo na sua tela.' : chatReady ? 'Desligado. Clique para mostrar.' : 'Conecte uma conta primeiro.'}
        detail={state?.source === 'twitch' ? `Twitch · ${state?.twitch || 'sem canal'}` : 'Streamlabs · várias plataformas'}
        busy={busy} onToggle={() => run(async () => state?.opened ? await invoke('close_chat') : setState(await invoke('show_chat', { input:'', demo:false })))}
        more={<button type="button" className="quiet small" onClick={() => go('chat')}>Mudar visual <ArrowRight size={14}/></button>}/>
      <ScreenSwitch icon={Bell} title="Alertas" on={Boolean(alert?.opened)} ready={Boolean(state?.twitch)}
        text={alert?.opened ? 'Esperando follows, subs e bits.' : state?.twitch ? 'Desligado. Clique para mostrar.' : 'Conecte a Twitch primeiro.'}
        detail={twitch ? 'Todos os eventos da Twitch' : 'Subs, bits e raids'}
        busy={busy} onToggle={() => run(async () => alert?.opened ? await invoke('close_alert', { provider:'twitch' }) : setState(await invoke('show_alert', { provider:'twitch', input:'' })))}
        more={<>{alert?.opened && <button type="button" className="small" disabled={busy} onClick={() => run(() => invoke('alert_test', { provider:'twitch', kind:null }))}><Sparkle size={14}/> Testar um alerta</button>}
          <button type="button" className="quiet small" onClick={() => go('alerts')}>Escolher eventos <ArrowRight size={14}/></button></>}/>
      {pix?.saved && <ScreenSwitch icon={LivePixIcon} title="LivePix" on={Boolean(pix?.opened)} ready
        text={pix?.opened ? 'Esperando doações.' : 'Desligado. Clique para mostrar.'}
        detail="Só na sua tela, fora da imagem da live."
        busy={busy} onToggle={() => run(async () => pix?.opened ? await invoke('close_alert', { provider:'livepix' }) : setState(await invoke('show_alert', { provider:'livepix', input:'' })))}
        more={<button type="button" className="quiet small" onClick={() => go('alerts')}>Trocar link <ArrowRight size={14}/></button>}/>}
    </div>
    <LockBar state={state} reload={reload}/>
  </>;
}

/* ---------- Chat ---------- */

function Chat({ state, setState, reload }) {
  const { notice, report, busy, run } = useAction();
  const link = useWidgetLink({ provider:null, reload, report });
  const [look, patch] = useLook(state, setState, report);
  const twitch = state?.source === 'twitch';
  const chat = look?.chat;
  useConnectNotices(report);
  function show(demo) {
    return run(async () => {
      setState(await invoke('show_chat', { input:demo ? '' : link.input, demo }));
      if (!demo) link.clear();
      report('Arraste pela barra da janela e depois trave.');
    });
  }
  const setSource = source => run(async () => setState(await invoke('chat_source', { source, channel:null })));
  return <>
    <div className="heading"><div><h1>Chat</h1><p>Mensagens por cima do jogo e no OBS, do seu jeito.</p></div>
      <Status active={state?.opened}>{state?.locked ? 'Travado' : state?.opened ? 'Na tela' : 'Fechado'}</Status></div>
    <div className="split">
      <div className="stack">
        <Section title="Você faz live onde?" icon={Plugs}>
          <Choice big label="Origem do chat" value={twitch ? 'twitch' : 'streamlabs'} onChange={setSource} options={[
            ['twitch', 'Só a Twitch', 'Visual do Enquadraê. Mais leve.'], ['streamlabs', 'Várias plataformas', 'Twitch, YouTube e Kick juntos, pelo Streamlabs']]}/>
          {twitch ? (state?.twitch_login
            ? <p className="helper"><Check size={16} weight="fill" className="ok"/> Canal <b>{state.twitch}</b>, da sua conta.</p>
            : <TwitchSource state={state} setState={setState} report={report} disabled={busy}/>)
            : <>
              <button type="button" className="connect-account" disabled={busy} onClick={() => run(async () => { await invoke('streamlabs_connect'); report('Abriu uma janela: entre na sua conta do Streamlabs. O resto é automático.'); })}>
                <SignIn size={16}/> {state?.saved ? 'Reconectar Streamlabs' : 'Conectar Streamlabs'}</button>
              {!state?.saved && <p className="helper">Abre uma janela para você entrar na sua conta. Depois o Enquadraê pega o chat, os alertas e o contador sozinho.</p>}
              <details className="more"><summary>Prefiro colar o link</summary>
                <LinkField id="chat-url" saved={state?.saved} link={link} disabled={busy}/></details>
            </>}
        </Section>
        {twitch && chat && <Section title="Visual" icon={Palette}>
          <Choice label="Tema" value={chat.theme} onChange={theme => patch('chat', { theme })} options={[
            ['native', 'Limpo', 'Só o texto'], ['strip', 'Caixa', 'Fundo discreto'], ['sticker', 'Enquadraê', 'Borda lilás']]}/>
          <Slider label="Tamanho da letra" value={chat.font} min={11} max={30} unit=" px" onCommit={font => patch('chat', { font })}/>
          <Toggle label="Selos" hint="Mod, VIP, inscrito…" checked={chat.badges} onChange={badges => patch('chat', { badges })}/>
          <Toggle label="Emotes extras" hint="7TV, BTTV e FFZ" checked={chat.emotes} onChange={emotes => patch('chat', { emotes })}/>
          <Toggle label="Esconder bots" hint="Nightbot, StreamElements…" checked={chat.hide_bots} onChange={hide_bots => patch('chat', { hide_bots })}/>
          <Toggle label="Esconder comandos" hint="Mensagens que começam com !" checked={chat.hide_commands} onChange={hide_commands => patch('chat', { hide_commands })}/>
          <Toggle label="Alinhar à direita" checked={chat.align === 'right'} onChange={right => patch('chat', { align:right ? 'right' : 'left' })}/>
          <Toggle label="Começar de cima" hint="Para chat no topo da tela: as mensagens descem a partir do alto" checked={chat.from_top === true} onChange={top => patch('chat', { from_top:top })}/>
        </Section>}
        <ChatWindow state={state} setState={setState} reload={reload} report={report}/>
      </div>
      <div className="stack sticky">
        <Live label={twitch ? 'Chat da Twitch' : 'Chat do Streamlabs'} src={twitch && state?.local_base ? `${state.local_base}/chat?demo=1` : null}><ChatPreview/></Live>
        <div className="actions">
          {state?.opened ? <>
            <button type="button" disabled={busy} onClick={() => run(async () => { await invoke('close_chat'); report('Chat fechado.'); })}><CloseIcon size={16}/> Fechar</button>
          </> : <>
            <button type="button" className="primary" disabled={busy} onClick={() => show(false)}><Play size={16} weight="fill"/> Abrir chat</button>
            <button type="button" disabled={busy} onClick={() => show(true)}>Testar janela</button>
          </>}
        </div>
        <Hint notice={notice}/>
        <p className="helper"><Gamepad2 size={16}/> Deixe o jogo em janela sem bordas para o chat ficar por cima.</p>
      </div>
    </div>
  </>;
}

function ChatWindow({ state, setState, reload, report }) {
  const prefs = { ...fallback, ...state?.prefs };
  async function size(key, value) {
    const values = { width:prefs.width, height:prefs.height, opacity:prefs.opacity, [key]:value };
    try { await invoke('adjust', values); setState(prev => prev && { ...prev, prefs:{ ...prev.prefs, ...values } }); }
    catch (error) { report(labelError(error), true); void reload().catch(() => {}); }
  }
  async function behavior(patch) {
    const values = { inactivity:prefs.inactivity, arrivals:prefs.arrivals, ...patch };
    try { await invoke('chat_behavior', values); setState(prev => prev && { ...prev, prefs:{ ...prev.prefs, ...values } }); }
    catch (error) { report(labelError(error), true); }
  }
  return <Section title="Janela" icon={SlidersHorizontal}>
    <Slider label="Largura" value={prefs.width} min={280} max={580} unit=" px" onCommit={value => size('width', value)}/>
    <Slider label="Altura" value={prefs.height} min={190} max={560} unit=" px" onCommit={value => size('height', value)}/>
    <Slider label="Opacidade" value={prefs.opacity} min={40} max={100} unit="%" onCommit={value => size('opacity', value)}/>
    <div className="fade-row"><span><b>Sumir quando o chat parar</b><small>Volta sozinho na próxima mensagem</small></span>
      <div className="chips" role="radiogroup" aria-label="Sumir quando o chat parar">
        {[[0, 'Nunca'], [10, '10 s'], [25, '25 s'], [60, '1 min'], [120, '2 min']].map(([sec, label]) =>
          <button type="button" key={sec} role="radio" aria-checked={prefs.inactivity === sec} onClick={() => behavior({ inactivity:sec })}>{label}</button>)}
      </div></div>
    <Toggle label="Destacar quem chegou" hint="Primeira mensagem de cada pessoa" checked={prefs.arrivals} onChange={arrivals => behavior({ arrivals })}/>
  </Section>;
}

function TwitchSource({ state, setState, report, disabled }) {
  const [channel, setChannel] = useState('');
  async function save() {
    if (!channel.trim()) return;
    try { setState(await invoke('chat_source', { source:'twitch', channel })); setChannel(''); report('Canal salvo.'); }
    catch (error) { report(labelError(error), true); }
  }
  return <div className="stack tight">
    <button type="button" className="twitch-login" disabled={disabled || !state?.twitch_client}
      onClick={() => invoke('twitch_login').then(() => report('Entre na sua conta na janela da Twitch.'), error => report(labelError(error), true))}>
      <SignIn size={16}/> Entrar com a Twitch</button>
    <details className="more"><summary>Só quero ler o chat de um canal</summary>
      <div className="link-field">
        <span className="brand twitch" aria-hidden="true"/>
        <input aria-label="Canal da Twitch" disabled={disabled} value={channel} autoComplete="off" spellCheck="false"
          placeholder={state?.twitch ? `${state.twitch} · digite outro para trocar` : 'nome do canal'}
          onChange={event => setChannel(event.target.value)} onBlur={save}
          onKeyDown={event => { if (event.key === 'Enter') { event.preventDefault(); void save(); } }}/>
      </div></details>
  </div>;
}

/* ---------- Alertas ---------- */

const events = [['follow', 'Follows'], ['sub', 'Inscrições'], ['gift', 'Presentes'], ['bits', 'Bits'], ['raid', 'Raids'], ['points', 'Pontos']];
const EVENT_ICON = { follow:Heart, sub:Star, gift:Gift, bits:Diamond, raid:Raid, points:Coins };
const EVENT_SAMPLE = { quantidade:'5', recompensa:'Hidratar' };
const EVENT_TEXT = { follow:'começou a seguir!', sub:'se inscreveu!', gift:'presenteou {quantidade} inscrições!', bits:'mandou {quantidade} bits!', raid:'chegou com {quantidade} pessoas!', points:'resgatou {recompensa}!' };

const EVENT_KIND = { follow:'Follow', sub:'Inscrição', gift:'Presente', bits:'Bits', raid:'Raid', points:'Pontos' };
// Eventos em que o espectador pode escrever algo junto.
const EVENT_MESSAGE = { sub:true, bits:true, points:true };

/** One editable line of an alert, saved in alerts.texts under `key`. */
function useText(alerts, patch, key) {
  const saved = alerts.texts?.[key] || '';
  const [draft, setDraft] = useState(saved);
  useEffect(() => setDraft(saved), [saved]);
  const save = value => {
    const text = value.trim();
    if (text === saved) return;
    const texts = { ...(alerts.texts || {}) };
    if (text) texts[key] = text; else delete texts[key];
    patch('alerts', { texts });
  };
  return { saved, draft, setDraft, commit: () => save(draft), save };
}

function TextField({ id, label, field, placeholder, autoFocus }) {
  return <label className="event-field"><span className="field-label">{label}</span>
    <input id={id} className="event-text" value={field.draft === '~' ? '' : field.draft} maxLength={120} placeholder={placeholder} autoFocus={autoFocus}
      onChange={event => field.setDraft(event.target.value)} onBlur={field.commit} onKeyDown={event => event.key === 'Enter' && event.currentTarget.blur()}/></label>;
}

/** One event: a row that opens to edit its lines, picture and test. */
function EventRow({ id, label, alerts, patch, hint, file, setError, onTest, testable, open, onOpen }) {
  const main = useText(alerts, patch, id);
  const title = useText(alerts, patch, `${id}_title`);
  const detail = useText(alerts, patch, `${id}_detail`);
  const saved = main.saved || title.saved || detail.saved;
  const draft = main.draft;
  const hidden = detail.saved === '~';
  const Icon = EVENT_ICON[id];
  const on = alerts[id];
  const line = (draft.trim() || EVENT_TEXT[id]).replace(/\{(quantidade|recompensa)\}/gi, (_, key) => EVENT_SAMPLE[key.toLowerCase()]);
  const custom = Boolean(saved) || Boolean(file(id));
  return <div className="event-card" data-on={on} data-open={open} data-tone={id}>
    <div className="event-head">
      <button type="button" className="event-open" aria-expanded={open} disabled={!on} onClick={onOpen}>
        <span className="event-icon"><Icon size={17} weight="fill"/></span>
        <span className="event-name"><b>{label}{custom && <em>personalizado</em>}</b>
          <small>{hint || (on ? <><strong>Fulano</strong> {line}</> : 'Desligado')}</small></span>
        {on && <ChevronDown className="event-caret" size={15}/>}
      </button>
      <label className="switch-only"><input type="checkbox" role="switch" aria-label={label} checked={on}
        onChange={event => patch('alerts', { [id]:event.target.checked })}/><i aria-hidden="true"/></label>
    </div>
    {open && on && <div className="event-edit">
      <div className="event-fields">
        <TextField id={`title-${id}`} label="Título" field={title} placeholder={EVENT_KIND[id]}/>
        <TextField id={`text-${id}`} label="Frase" field={main} placeholder={EVENT_TEXT[id]} autoFocus/>
      </div>
      {EVENT_MESSAGE[id]
        ? <div className="event-detail">
            {!hidden && <TextField id={`detail-${id}`} label="Linha de baixo" field={detail} placeholder="{mensagem} (o que o espectador escreveu)"/>}
            <label className="check-line"><input type="checkbox" checked={!hidden} onChange={event => detail.save(event.target.checked ? '' : '~')}/> Mostrar linha de baixo</label>
          </div>
        : <TextField id={`detail-${id}`} label="Linha de baixo (opcional)" field={detail} placeholder="Ex.: valeu demais!"/>}
      <p className="helper event-help">Use {'{quantidade}'}, {'{recompensa}'} e {'{mensagem}'} para trocar pelo valor de verdade.</p>
      <div className="event-tools">
        <ImageSlot slot={id} small label={`Imagem de ${label}`} file={file} setError={setError}/>
        <span className="helper">{file(id) ? 'Imagem própria' : file('all') ? 'Usando a imagem geral' : 'Sem imagem'}</span>
        <button type="button" className="small" disabled={!testable} onClick={onTest}><Sparkle size={14}/> Testar</button>
      </div>
    </div>}
  </div>;
}

function Alerts({ state, setState, reload }) {
  const { notice, report, busy, run } = useAction();
  const [look, patch] = useLook(state, setState, report);
  const value = state?.alerts?.[3];
  const alerts = look?.alerts;
  const [frame] = useState(0);
  const [source, setSourceRaw] = useState(() => localStorage.getItem('alert-source') || 'enquadrae');
  const setSource = next => { localStorage.setItem('alert-source', next); setSourceRaw(next); };
  const sl = state?.alerts?.[0];
  const [imageError, setImageError] = useState('');
  const file = useMedia(state?.media);
  const [openEvent, setOpenEvent] = useState(null);
  const test = kind => value?.opened
    ? run(() => invoke('alert_test', { provider:'twitch', kind }))
    : run(async () => { setState(await invoke('show_alert', { provider:'twitch', input:'' })); setTimeout(() => invoke('alert_test', { provider:'twitch', kind }).catch(() => {}), 1200); });
  return <>
    <div className="heading"><div><h1>Alertas</h1><p>Alertas próprios do Enquadraê, direto da Twitch. Nada de widget.</p></div>
      <Status active={value?.opened}>{value?.locked ? 'Travado' : value?.opened ? 'Na tela' : 'Fechado'}</Status></div>
    {!state?.twitch && <div className="banner"><Sparkle size={18}/> Entre com a Twitch na aba Início para receber os alertas.</div>}
    <div className="split">
      <div className="stack">
        <Section title="Quem mostra seus alertas?" icon={Sparkle}>
          <Choice big label="Origem dos alertas" value={source} onChange={setSource} options={[
            ['enquadrae', 'O Enquadraê', 'Pronto pra usar. Nada pra configurar.'], ['streamlabs', 'Meu Streamlabs', 'Usa os alertas que você já montou lá']]}/>
        </Section>
        {source === 'streamlabs' && <StreamlabsAlerts value={sl} setState={setState} reload={reload}/>}
        {source === 'enquadrae' && alerts && <>
          <Section title="Estilo" icon={Palette}>
            <Slider label="Tamanho" value={alerts.scale} min={60} max={160} step={5} unit="%" onCommit={scale => patch('alerts', { scale })}/>
            <Slider label="Tempo na tela" value={alerts.duration} min={3} max={20} unit=" s" onCommit={duration => patch('alerts', { duration })}/>
            <div className="image-row">
              <ImageSlot slot="all" label="Imagem de todos os alertas" file={file} setError={setImageError}/>
              <div><b>Imagem ou GIF</b><p className="helper">{file('all') ? 'Aparece em cima de todos os alertas. Clique nela para trocar.' : 'Opcional. Aparece em cima de todos os alertas. GIF, PNG ou JPG até 2 MB.'}</p></div>
            </div>
            {imageError && <p className="hint error">{imageError}</p>}
          </Section>
          <Section title="Quais eventos" icon={Bell}>
            <div className="event-rows">{events.map(([id, label]) => <EventRow key={id} id={id} label={label} alerts={alerts} patch={patch} file={file}
              open={openEvent === id} onOpen={() => setOpenEvent(openEvent === id ? null : id)}
              setError={setImageError} hint={id === 'follow' || id === 'points' ? (state?.twitch_login ? null : 'Precisa do login') : null}
              testable={!busy && Boolean(state?.twitch)} onTest={() => test(id)}/>)}</div>
            <p className="helper">Clique num evento para mudar a frase, pôr uma imagem só dele ou testar. Na frase, {'{quantidade}'} vira o número.</p>
            <Slider label="Bits mínimos para alertar" value={alerts.min_bits} min={1} max={1000} unit="" onCommit={min_bits => patch('alerts', { min_bits })}/>
          </Section>
          <AlertSound alerts={alerts} patch={patch} file={file} setState={setState}/>
        </>}
        <LivePix value={state?.alerts?.[1]} reload={reload} setState={setState}/>
        <ScreenSound state={state} setState={setState}/>
        <Viewers state={state} setState={setState} reload={reload}/>
        <OtherApps state={state} setState={setState}/>
      </div>
      {source === 'enquadrae' && <div className="stack sticky">
        <Live label="Alertas" src={state?.local_base ? `${state.local_base}/alerts?demo=1&mute=1&v=${frame}` : null}/>
        <div className="actions">
          {value?.opened ? <>
            <button type="button" className="primary" disabled={busy} onClick={() => test(null)}><Sparkle size={16}/> Testar na tela</button>
            <button type="button" className="icon-button" aria-label="Fechar alertas" disabled={busy} onClick={() => run(() => invoke('close_alert', { provider:'twitch' }))}><CloseIcon size={16}/></button>
          </> : <button type="button" className="primary" disabled={busy || !state?.twitch} onClick={() => run(async () => { setState(await invoke('show_alert', { provider:'twitch', input:'' })); report('Arraste para o lugar e clique em Travar tudo.'); })}><Play size={16} weight="fill"/> Mostrar na tela</button>}
        </div>
        <Hint notice={notice}/>
        <p className="helper"><Speaker size={16}/> {state?.twitch_login ? `Conectado como ${state.twitch_login}: todos os eventos chegam.` : 'Sem login, só subs, bits e raids chegam pelo chat.'}</p>
      </div>}
    </div>
  </>;
}

function StreamlabsAlerts({ value, setState, reload }) {
  const { notice, report, busy, run } = useAction();
  const link = useWidgetLink({ provider:'streamlabs', reload, report });
  if (!value?.saved) return <section className="panel-card">
    <p className="helper">Conecte sua conta e o Enquadraê pega sua Caixa de alertas sozinho.</p>
    <button type="button" className="connect-account" disabled={busy} onClick={() => run(async () => { await invoke('streamlabs_connect'); report('Entre na sua conta na janela que abriu. O resto é automático.'); })}><SignIn size={16}/> Conectar Streamlabs</button>
    <Hint notice={notice}/>
  </section>;
  return <section className="panel-card">
    <p className="helper"><Check size={16} weight="fill" className="ok"/> Sua Caixa de alertas do Streamlabs está pronta.</p>
    <div className="provider-actions">
      {!value.opened ? <button type="button" className="primary" disabled={busy} onClick={() => run(async () => { setState(await invoke('show_alert', { provider:'streamlabs', input:'' })); report('Arraste para o lugar e clique em Travar tudo.'); })}><Play size={15} weight="fill"/> Mostrar na tela</button> : <>
        <button type="button" disabled={busy} onClick={() => run(() => invoke('close_alert', { provider:'streamlabs' }))}><CloseIcon size={15}/> Fechar</button></>}
      <button type="button" className="quiet" disabled={busy} onClick={() => run(() => invoke('alert_dashboard', { provider:'streamlabs' }))}>Editar no Streamlabs <ArrowUpRight size={14}/></button>
    </div>
    <p className="helper">Para testar, use o botão de teste no painel do Streamlabs.</p>
    <Hint notice={notice}/>
    <details className="more"><summary>Colar outro link</summary>
      <form onSubmit={event => { event.preventDefault(); void run(async () => { setState(await invoke('show_alert', { provider:'streamlabs', input:link.input })); link.clear(); }); }}>
        <LinkField id="streamlabs-url" link={link} saved disabled={busy}/>
        <button className="small" disabled={busy || !link.input.trim()}>Usar este link</button>
      </form></details>
  </section>;
}

function Provider({ item, value, setState, reload }) {
  const { notice, report, busy, run } = useAction();
  const Icon = item.icon;
  const provider = item.id;
  const link = useWidgetLink({ provider, reload, report });
  return <section className="provider-row">
    <div className="card-head"><div className="source-icon"><Icon size={18} weight="duotone"/></div>
      <div><h2>{item.title}</h2><p>{item.description}</p></div>
      <Status active={value?.opened}>{value?.locked ? 'Travado' : value?.opened ? 'Na tela' : value?.saved ? 'Pronto' : 'Sem link'}</Status>
    </div>
    <form onSubmit={event => { event.preventDefault(); void run(async () => { setState(await invoke('show_alert', { provider, input:link.input })); link.clear(); }); }}>
      <LinkField id={`${provider}-url`} link={link} saved={value?.saved} disabled={busy}/>
      <div className="provider-actions">
        {(!value?.opened || link.input.trim()) && <button className="primary" disabled={busy}><Play size={15} weight="fill"/>{value?.opened ? 'Trocar' : item.action}</button>}
        {value?.opened && <>
          <button type="button" disabled={busy} onClick={() => run(() => invoke('close_alert', { provider }))}><CloseIcon size={15}/> Fechar</button>
        </>}
        {item.dashboard && <button type="button" className="quiet" disabled={busy} onClick={() => run(() => invoke('alert_dashboard', { provider }))}>{item.dashboard} <ArrowUpRight size={14}/></button>}
      </div>
      <Hint notice={notice}/>
    </form>
  </section>;
}

const MAX_IMAGE = 2_000_000;

/** A GIF or picture for every alert ("all") or for one event. */
function ImageSlot({ slot, label, file: media, setError, small }) {
  const file = useRef(null);
  const image = media(slot);
  const inherited = !image && slot !== 'all' && media('all');
  const set = value => invoke('set_alert_media', { key:slot, data:value }).then(() => setError('')).catch(error => setError(labelError(error)));
  const load = event => {
    const chosen = event.target.files?.[0];
    event.target.value = '';
    if (!chosen) return;
    if (!/^image\/(gif|png|webp|jpeg)$/.test(chosen.type)) return setError('Use GIF, PNG, WebP ou JPG.');
    if (chosen.size > MAX_IMAGE) return setError('Essa imagem passa de 2 MB. Use uma menor.');
    const reader = new FileReader();
    reader.onload = () => set(reader.result);
    reader.readAsDataURL(chosen);
  };
  return <span className={small ? 'image-slot small' : 'image-slot'} data-set={Boolean(image)}>
    <button type="button" className="image-thumb" aria-label={image ? `Trocar ${label.toLowerCase()}` : label}
      title={image ? 'Trocar imagem' : inherited ? 'Usando a imagem geral. Clique para pôr outra.' : 'Escolher imagem ou GIF'}
      onClick={() => file.current?.click()}>
      {image || inherited ? <img src={image || inherited} alt="" data-inherited={Boolean(inherited)}/> : <ImageIcon size={small ? 14 : 20}/>}
    </button>
    {image && <button type="button" className="image-clear" aria-label={`Tirar ${label.toLowerCase()}`} title="Tirar imagem"
      onClick={() => set(null)}><CloseIcon size={10}/></button>}
    <input ref={file} type="file" accept="image/gif,image/png,image/webp,image/jpeg" hidden onChange={load}/>
  </span>;
}

const SOUNDS = [['kalimba', 'Kalimba', 'Suave'], ['moeda', 'Moeda', 'De jogo'], ['sino', 'Sino', 'Brilhante'], ['bolha', 'Bolha', 'Divertido'], ['digital', 'Digital', 'Bipe curto']];
const MAX_SOUND = 1_000_000;

/** Which sound the alerts play: a built-in one or the person's own file. */
function AlertSound({ alerts, patch, file: media, setState }) {
  const [error, setError] = useState('');
  const file = useRef(null);
  const own = media('sound');
  const hasOwn = Boolean(alerts && (own || alerts.sound_kind === 'custom'));
  const [ownName, setOwnName] = useState(() => localStorage.getItem('sound-name') || 'Meu som');
  const last = useRef(0);
  const listen = (kind, volume = alerts.volume, data = own) => window.EnquadraeSounds?.play(kind, 'sub', volume, data, true);
  const pick = kind => { patch('alerts', { sound_kind:kind, sound:true }); listen(kind); };
  const save = data => invoke('set_alert_media', { key:'sound', data }).then(next => { setState(next); setError(''); return true; })
    .catch(failure => { setError(labelError(failure)); return false; });
  const load = event => {
    const chosen = event.target.files?.[0];
    event.target.value = '';
    if (!chosen) return;
    if (!chosen.type.startsWith('audio/')) return setError('Escolha um arquivo de áudio, como MP3 ou WAV.');
    if (chosen.size > MAX_SOUND) return setError('Esse som passa de 1 MB. Use um mais curto.');
    const reader = new FileReader();
    reader.onload = async () => {
      if (!await save(reader.result)) return;
      const title = chosen.name.replace(/\.[^.]+$/, '').slice(0, 40) || 'Meu som';
      localStorage.setItem('sound-name', title); setOwnName(title);
      listen('custom', alerts.volume, reader.result);
    };
    reader.readAsDataURL(chosen);
  };
  // Enquanto arrasta, toca de leve a cada passo, já no volume novo.
  const drag = volume => { const now = Date.now(); if (now - last.current < 160) return; last.current = now; listen(alerts.sound_kind, volume); };
  const on = alerts.sound;
  const using = alerts.sound_kind === 'custom';
  return <Section title="Som do alerta" icon={on ? SpeakerOn : SpeakerOff}
    aside={<Toggle label="Tocar som" checked={on} onChange={sound => patch('alerts', { sound })}/>}>
    <div className="sound-grid" role="radiogroup" aria-label="Som" data-off={!on}>
      {SOUNDS.map(([id, label, note]) => <button type="button" role="radio" key={id} className="sound-tile" aria-checked={alerts.sound_kind === id} disabled={!on}
        onClick={() => pick(id)}><span className="sound-play"><Play size={12} weight="fill"/></span><span><b>{label}</b><small>{note}</small></span></button>)}
      {hasOwn
        ? <button type="button" role="radio" className="sound-tile own" aria-checked={using} disabled={!on} onClick={() => pick('custom')}>
            <span className="sound-play"><Play size={12} weight="fill"/></span><span><b title={ownName}>{ownName}</b><small>Seu som</small></span></button>
        : <button type="button" className="sound-tile upload" disabled={!on} onClick={() => file.current?.click()}>
            <span className="sound-play"><Upload size={13}/></span><span><b>Enviar som</b><small>MP3 ou WAV, até 1 MB</small></span></button>}
    </div>
    {hasOwn && on && <div className="sound-file"><span>Arquivo: <b>{ownName}</b></span>
      <button type="button" className="quiet small" onClick={() => file.current?.click()}>Trocar</button>
      <button type="button" className="quiet small" onClick={() => save(null)}>Remover</button></div>}
    <input ref={file} type="file" accept="audio/*" hidden onChange={load}/>
    {on && <div className="volume-row">
      <Slider label="Volume" value={alerts.volume} min={0} max={100} step={5} unit="%" onDrag={drag} onCommit={volume => patch('alerts', { volume })}/>
      <button type="button" className="small" onClick={() => listen(alerts.sound_kind)}><Play size={13} weight="fill"/> Ouvir</button>
    </div>}
    {error && <p className="hint error">{error}</p>}
  </Section>;
}

/** The viewer counter: the app's own one for Twitch, or the Streamlabs widget. */
function Viewers({ state, setState, reload }) {
  const { notice, report, busy, run } = useAction();
  const value = state?.alerts?.[2];
  const twitch = Boolean(state?.twitch_login);
  const [pick, setPick] = useState(null);
  const kind = pick || (twitch && (state?.viewers_own || !value?.saved) ? 'enquadrae' : 'streamlabs');
  const link = useWidgetLink({ provider:'viewers', reload, report });
  const open = input => run(async () => { setState(await invoke('show_alert', { provider:'viewers', input })); link.clear(); setPick(null); });
  const choose = next => {
    setPick(next);
    if (next === 'enquadrae' && value?.opened && !state?.viewers_own) open('enquadrae');
  };
  const own = kind === 'enquadrae';
  return <Section title="Contador de espectadores" icon={Eye}
    aside={<Status active={value?.opened}>{value?.locked ? 'Travado' : value?.opened ? 'Na tela' : 'Fechado'}</Status>}>
    {twitch && <Choice label="Contador" value={kind} onChange={choose} options={[
      ['enquadrae', 'Do Enquadraê', 'Direto da Twitch'], ['streamlabs', 'Do Streamlabs', 'Várias plataformas']]}/>}
    {own ? <p className="helper">Mostra quantas pessoas estão vendo a live agora. Atualiza sozinho a cada 30 s.</p>
      : <LinkField id="viewers-url" link={link} saved={value?.saved && !state?.viewers_own} disabled={busy}/>}
    <div className="provider-actions">
      {(!value?.opened || (!own && link.input.trim())) && <button type="button" className="primary" disabled={busy || (!own && !link.input.trim() && !(value?.saved && !state?.viewers_own))}
        onClick={() => open(own ? 'enquadrae' : link.input)}><Play size={15} weight="fill"/>{value?.opened ? 'Trocar' : 'Mostrar na tela'}</button>}
      {value?.opened && <button type="button" disabled={busy} onClick={() => run(() => invoke('close_alert', { provider:'viewers' }))}><CloseIcon size={15}/> Fechar</button>}
      {!own && <button type="button" className="quiet" disabled={busy} onClick={() => run(() => invoke('alert_dashboard', { provider:'viewers' }))}>Contador no Streamlabs <ArrowUpRight size={14}/></button>}
    </div>
    <Hint notice={notice}/>
  </Section>;
}

function OtherApps({ state, setState }) {
  const { notice, report, busy, run } = useAction();
  const on = state?.notify_enabled === true;
  return <details className="more widgets"><summary><Link2 size={16}/> Extras: avisos de outros apps</summary>
    <div className="other-apps">
      <Toggle label="Aceitar avisos de outros apps" hint="Stream Deck, n8n ou um script mandam um texto e ele aparece nos alertas."
        checked={on} disabled={busy} onChange={value => run(async () => setState(await invoke('notify_enable', { on:value })))}/>
      {on && <>
        <div className="provider-actions">
          <button type="button" disabled={busy} onClick={() => run(async () => { await invoke('notify_copy_token'); report('Senha copiada. Não mostre na live.'); })}><Copy size={15}/> Copiar senha</button>
          <button type="button" className="quiet" disabled={busy} onClick={() => run(async () => { setState(await invoke('notify_new_token')); report('Senha trocada. A antiga parou de valer.'); })}>Trocar senha</button>
        </div>
        <p className="helper">Cole a senha no app que vai mandar os avisos. Só este computador consegue usar.</p>
        <details className="sound-faq"><summary>Para quem programa <ChevronDown size={14}/></summary>
          <p><b>POST</b> <code>{state?.local_base}/notify</code> com <code>Authorization: Bearer SENHA</code> e o corpo <code>{'{"title":"…","text":"…"}'}</code>.</p>
        </details>
      </>}
      <Hint notice={notice}/>
    </div>
  </details>;
}

function ScreenSound({ state, setState }) {
  const { run } = useAction();
  const on = state?.prefs?.screen_sound === true;
  const set = value => run(async () => setState(await invoke('set_screen_sound', { on:value })));
  return <Section title="Som na sua tela" icon={on ? SpeakerOn : SpeakerOff}>
    <Toggle label={on ? 'Ligado' : 'Desligado'} hint={on ? 'Você ouve os alertas e o LivePix.' : 'Só você não ouve. A live continua igual.'} checked={on} onChange={set}/>
    <details className="sound-faq">
      <summary>Alerta tocando duas vezes na live? <ChevronDown size={14}/></summary>
      <p>O OBS grava todo som do PC, então o som da sua tela vai junto. Desligue o som aqui, ou no OBS troque o <b>Áudio da área de trabalho</b> por <b>Captura de áudio de aplicativo</b> só do jogo.</p>
    </details>
  </Section>;
}

function LivePix({ value, reload, setState }) {
  const { notice, report, busy, run } = useAction();
  const link = useWidgetLink({ provider:'livepix', reload, report });
  const [editing, setEditing] = useState(false);
  const saved = Boolean(value?.saved) && !editing;
  return <section className="livepix" data-on={Boolean(value?.opened)}>
    <header>
      <span className="logo-tile livepix-tile"><LivePixIcon size={24} weight="fill"/></span>
      <div><h3>Doações do LivePix</h3><p>O alerta aparece <b>só na sua tela</b>, fora da imagem da live.</p></div>
      {saved && <span className="lp-state">{value?.opened ? 'Ligado' : 'Pronto'}</span>}
    </header>
    {saved ? <div className="lp-actions">
      {value?.opened
        ? <button type="button" disabled={busy} onClick={() => run(() => invoke('close_alert', { provider:'livepix' }))}><CloseIcon size={15}/> Desligar</button>
        : <button type="button" className="primary" disabled={busy} onClick={() => run(async () => setState(await invoke('show_alert', { provider:'livepix', input:'' })))}><Play size={15} weight="fill"/> Ligar na minha tela</button>}
      <button type="button" className="quiet small" onClick={() => setEditing(true)}>Trocar link</button>
    </div> : <ol className="lp-steps">
      <li><span>1</span><div><p>Abra o LivePix. No widget de <b>Alertas</b>, clique no ícone de <b>link</b> e depois em <b>copiar</b>.</p>
        <button type="button" className="small" disabled={busy} onClick={() => run(() => invoke('alert_dashboard', { provider:'livepix' }))}>Abrir LivePix <ArrowUpRight size={13}/></button></div></li>
      <li><span>2</span><div><p>Volte aqui e clique em colar. Pronto.</p>
        <div className="lp-paste">
          <button type="button" className="primary" disabled={busy} onClick={async () => { await link.paste(); setEditing(false); }}>Colar link copiado</button>
          <input ref={link.field} placeholder="ou cole aqui: widget.livepix.gg/embed/..." {...link.props} onBlur={async () => { await link.props.onBlur(); setEditing(false); }}/>
        </div></div></li>
    </ol>}
    <Hint notice={notice}/>
  </section>;
}

/* ---------- OBS ---------- */

function Obs({ state }) {
  const obs = useObs();
  const { notice, report, busy, run } = useAction();
  const [port, setPort] = useState(4455);
  const [password, setPassword] = useState('');
  const saved = useRef({ port:4455, password:'' });
  useEffect(() => {
    if (!bridge) return;
    invoke('obs_settings').then(value => { saved.current = value; setPort(value.port); setPassword(value.password); }).catch(() => {});
  }, []);
  // While this page is open and OBS is not connected, keep looking for it quietly.
  useEffect(() => {
    if (obs.status === 'on' || obs.needsPassword) return;
    const timer = setInterval(() => { if (!document.hidden && obsStore.status === 'off') obsConnect(saved.current.port, saved.current.password, true); }, 4000);
    return () => clearInterval(timer);
  }, [obs.status, obs.needsPassword]);
  const prefs = { ...fallback, ...state?.prefs };
  const twitchChat = state?.source === 'twitch';
  const rows = [
    { id:null, name:'Enquadraê · Chat', title:twitchChat ? 'Chat da Twitch' : 'Chat do Streamlabs', width:prefs.width, height:prefs.height, ready:twitchChat ? Boolean(state?.twitch) : state?.saved, icon:ChatIcon },
    { id:'twitch', name:'Enquadraê · Alertas', title:'Alertas do Enquadraê', width:800, height:400, ready:Boolean(state?.twitch), icon:Sparkle },
    { id:'streamlabs', name:'Enquadraê · Alertas Streamlabs', title:'Alertas do Streamlabs', width:800, height:600, ready:state?.alerts?.[0]?.saved, icon:Bell },
    { id:'viewers', name:'Enquadraê · Espectadores', title:'Espectadores', width:410, height:100, ready:state?.alerts?.[2]?.saved, icon:Eye },
  ].filter(row => row.ready);
  function connect(event) {
    event?.preventDefault();
    const target = Number(port) || 4455;
    run(async () => { await invoke('save_obs_settings', { port:target, password }); saved.current = { port:target, password }; obsConnect(target, password); });
  }
  const add = row => run(async () => report(await addToObs({ name:row.name, url:await invoke('obs_source_url', { provider:row.id }), width:row.width, height:row.height })));
  const copy = row => run(async () => { await invoke('copy_obs_source', { provider:row.id }); report(`Link copiado. No OBS: Fontes → + → Navegador, cole em URL e use ${row.width} × ${row.height}.`); });
  const on = obs.status === 'on';
  return <>
    <div className="heading"><div><h1>OBS Studio</h1><p>Coloque o chat e os alertas na sua cena.</p></div></div>
    {on ? <div className="obs-bar"><i/><span>OBS conectado</span><span className="scene-chip">Cena atual: <b>{obs.scene || '…'}</b></span><small>Troque de cena no OBS para escolher onde as fontes entram.</small></div>
      : <section className="obs-connect">
        {obs.needsPassword ? <form onSubmit={connect}>
          <h2>O OBS pediu a senha</h2>
          <p>No OBS: <b>Ferramentas → Configurações do servidor WebSocket → Mostrar informações de conexão</b>. Copie a <b>Senha do servidor</b> e cole aqui.</p>
          <div className="obs-pass">
            <input type="password" autoFocus value={password} placeholder="Senha do servidor" autoComplete="off" onChange={event => setPassword(event.target.value)}/>
            <button className="primary" disabled={busy || !password}>Conectar</button>
          </div>
          {obs.error && <p className="hint error" role="status">{obs.error}</p>}
        </form> : <>
          <div className="obs-wait"><span className="radar" aria-hidden="true"/><div><h2>Procurando o OBS…</h2><p>Abra o OBS neste PC. Se ele já estiver aberto, faça isto uma vez:</p></div></div>
          <ol className="howto">
            <li>No OBS, clique em <b>Ferramentas</b> → <b>Configurações do servidor WebSocket</b>.</li>
            <li>Marque <b>Ativar servidor WebSocket</b> e clique em <b>OK</b>.</li>
          </ol>
          <p className="helper">Pronto: o Enquadraê conecta sozinho em alguns segundos. Se o OBS pedir senha, o campo aparece aqui.</p>
        </>}
        <details className="more"><summary>Avançado</summary>
          <div className="obs-pass"><label className="port"><span>Porta</span><input inputMode="numeric" value={port} onChange={event => setPort(event.target.value.replace(/\D/g, '').slice(0, 5))}/></label>
            <button type="button" disabled={busy} onClick={connect}>Tentar agora</button></div>
        </details>
      </section>}
    <section className="panel-card">
      <header><span className="card-icon"><ObsIcon size={18} weight="duotone"/></span><h2>Suas fontes</h2></header>
      {rows.length ? <ul className="sources">{rows.map(row => { const Icon = row.icon; return <li key={row.name}>
        <span className="card-icon"><Icon size={18} weight="duotone"/></span>
        <div><b>{row.title}</b><small>{row.width} × {row.height}</small></div>
        {on ? <button type="button" className="primary" disabled={busy} onClick={() => add(row)}><Plus size={15} weight="bold"/> Pôr na cena</button>
          : <button type="button" disabled={busy} onClick={() => copy(row)}><Copy size={15}/> Copiar link</button>}
      </li>; })}</ul> : <p className="helper">Conecte a Twitch ou o Streamlabs na aba Início e as fontes aparecem aqui.</p>}
      <Hint notice={notice}/>
      {!on && rows.length > 0 && <p className="helper">Sem conectar o OBS também funciona: copie o link e crie uma fonte <b>Navegador</b> no OBS.</p>}
    </section>
  </>;
}

function ScreenSwitch({ icon:Icon, title, on, ready, text, detail, busy, onToggle, more }) {
  return <article className="screen-switch" data-on={on}>
    <button type="button" className="switch-hit" role="switch" aria-checked={on} disabled={busy || (!on && !ready)} onClick={onToggle}>
      <span className="switch-icon"><Icon size={24} weight={on ? 'fill' : 'duotone'}/></span>
      <span className="switch-copy"><b>{title}</b><span>{text}</span><small>{detail}</small></span>
      <span className="big-toggle" aria-hidden="true"><i/></span>
    </button>
    <div className="switch-more">{more}</div>
  </article>;
}

/* ---------- Travar tudo ---------- */

function screenState(state) {
  const open = [state?.opened && { locked:state.locked }, ...(state?.alerts || []).filter(item => item?.opened)].filter(Boolean);
  return { open:open.length, editing:open.some(item => !item.locked) };
}

function UpdateBar() {
  const [update, setUpdate] = useState(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  useEffect(() => {
    if (!bridge) return;
    const check = () => invoke('check_update').then(setUpdate).catch(() => {});
    check();
    const timer = setInterval(check, 6 * 60 * 60 * 1000);
    return () => clearInterval(timer);
  }, []);
  if (!update) return null;
  const install = () => { setBusy(true); setError(''); invoke('install_update').catch(err => { setBusy(false); setError(labelError(err)); }); };
  return <div className="update-card">
    <strong>Versão {update.version} disponível</strong>
    <span>{busy ? 'Baixando. O app reabre sozinho.' : error || 'Leva poucos segundos e não mexe nas suas configurações.'}</span>
    <button type="button" className="primary" disabled={busy} onClick={install}>{busy ? 'Atualizando…' : 'Atualizar agora'}</button>
  </div>;
}

function LockBar({ state, reload, compact }) {
  const { notice, busy, run } = useAction();
  const { open, editing } = screenState(state);
  const flip = () => run(async () => { await invoke('lock_all'); await reload(); });
  const keys = state?.shortcut && <span className="keys"><kbd>Ctrl</kbd><kbd>Shift</kbd><kbd>F9</kbd></span>;
  if (compact) return open ? <button type="button" className={`lock-pill ${editing ? 'editing' : ''}`} disabled={busy} onClick={flip}>
    {editing ? <Lock size={16} weight="bold"/> : <Unlock size={16}/>}<span>{editing ? 'Travar tudo' : 'Ajustar tela'}</span>{keys}{state?.shortcut && <small className="pill-hint">Ctrl + Shift + F9</small>}</button> : null;
  if (!open) return null;
  return <section className={`lockbar ${editing ? 'editing' : ''}`}>
    <span className="lock-icon">{editing ? <Unlock size={22} weight="bold"/> : <Lock size={22} weight="bold"/>}</span>
    <div>
      <b>{editing ? 'Modo ajuste ligado' : 'Tudo travado no lugar'}</b>
      <p>{editing ? 'Arraste o chat e os alertas pela barra de cima até onde quiser. Depois, trave.' : 'Os cliques passam direto para o jogo. Para mudar algo de lugar, ligue o modo ajuste.'}</p>
      {keys && <small>Atalho em qualquer lugar, até dentro do jogo: {keys}</small>}
      <Hint notice={notice}/>
    </div>
    <button type="button" className={editing ? 'primary big' : 'big'} disabled={busy} onClick={flip}>{editing ? 'Travar tudo' : 'Ajustar posições'}</button>
  </section>;
}

/* ---------- Primeira configuração ---------- */

function Pick({ value, onChange, options, multi = false }) {
  const on = id => multi ? value.includes(id) : value === id;
  const choose = id => onChange(!multi ? id : on(id) ? value.filter(v => v !== id) : [...value, id]);
  return <div className={`pick-list ${multi ? 'multi' : ''}`} role={multi ? 'group' : 'radiogroup'}>
    {options.map(option => <button type="button" key={option.id} role={multi ? 'checkbox' : 'radio'} aria-checked={on(option.id)} className="pick-card" onClick={() => choose(option.id)}>
      <span className={`logo-tile ${option.logo}`} aria-hidden="true">{option.logo === 'at' ? '@' : option.logo === 'enquadrae' ? <img src={logo} alt=""/> : <span className="brand"/>}</span>
      <span className="pick-body">
        <span className="pick-title"><b>{option.title}</b>{option.tag && <em>{option.tag}</em>}</span>
        <span className="pick-text">{option.text}</span>
        {option.limits && <span className="limits"><span>Limites</span>{option.limits.join('. ')}.</span>}
      </span>
      <i className="tick" aria-hidden="true"/>
    </button>)}
  </div>;
}

function Setup({ state, setState, reload, done }) {
  const [step, setStep] = useState(0);
  const [way, setWay] = useState('account');
  const [where, setWhere] = useState(['obs', 'screen']);
  const inObs = where.includes('obs');
  const onScreen = where.includes('screen');
  const [channel, setChannel] = useState('');
  const [password, setPassword] = useState('');
  const { notice, report, busy, run } = useAction();
  const link = useWidgetLink({ provider:null, reload, report });
  const obs = useObs();
  useConnectNotices(report);
  const pix = useWidgetLink({ provider:'livepix', reload, report });
  const pixReady = Boolean(state?.alerts?.[1]?.saved);
  // Start from a clean screen: the setup opens the windows itself at the right step.
  useEffect(() => {
    invoke('close_chat').catch(() => {});
    for (const provider of ['twitch', 'streamlabs', 'livepix', 'viewers']) invoke('close_alert', { provider }).catch(() => {});
  }, []);
  const pixOn = () => setStep(4);

  const connected = way === 'account' ? Boolean(state?.twitch_login)
    : way === 'channel' ? Boolean(state?.twitch) && state?.source === 'twitch'
    : Boolean(state?.saved);

  // Keep knocking on OBS while its step is open.
  useEffect(() => {
    if (step !== 3.5 || where !== 'obs' || obs.status === 'on' || obs.needsPassword) return;
    const knock = () => invoke('obs_settings').then(saved => { if (obsStore.status === 'off') obsConnect(saved.port, saved.password, true); }).catch(() => {});
    knock();
    const timer = setInterval(knock, 3000);
    return () => clearInterval(timer);
  }, [step, where, obs.status, obs.needsPassword]);

  function chooseWay(next) {
    setWay(next);
    localStorage.setItem('alert-source', next === 'streamlabs' ? 'streamlabs' : 'enquadrae');
  }
  const saveChannel = () => run(async () => {
    if (!channel.trim()) return;
    setState(await invoke('chat_source', { source:'twitch', channel }));
    setStep(3);
  });
  const useStreamlabs = () => run(async () => { setState(await invoke('chat_source', { source:'streamlabs', channel:null })); setStep(3); });

  const chatProvider = null;
  const alertProvider = way === 'streamlabs' ? 'streamlabs' : 'twitch';
  const prefs = { ...fallback, ...state?.prefs };
  const putInObs = () => run(async () => {
    await addToObs({ name:'Enquadraê · Chat', url:await invoke('obs_source_url', { provider:chatProvider }), width:prefs.width, height:prefs.height });
    await addToObs({ name:way === 'streamlabs' ? 'Enquadraê · Alertas Streamlabs' : 'Enquadraê · Alertas', url:await invoke('obs_source_url', { provider:alertProvider }), width:800, height:way === 'streamlabs' ? 600 : 400 });
    setStep(3.8);
  });
  // The windows only appear once the setup is over.
  const openOverlays = () => setStep(3.8);
  const finish = () => run(async () => {
    localStorage.setItem('setup-done', '1');
    if (step === 4) {
      const now = await invoke('read_state').catch(() => state);
      if (onScreen) {
        if (!now?.opened) await invoke('show_chat', { input:'', demo:false }).catch(() => {});
        if (!now?.alerts?.[alertProvider === 'twitch' ? 3 : 0]?.opened) await invoke('show_alert', { provider:alertProvider, input:'' }).catch(() => {});
      }
      if (now?.alerts?.[1]?.saved && !now.alerts[1].opened) await invoke('show_alert', { provider:'livepix', input:'' }).catch(() => {});
    }
    await reload();
    done();
  });

  const total = 4;
  return <div className="setup" role="dialog" aria-modal="true" aria-label="Configuração inicial">
    <div className="setup-top">
      <div className="wordmark"><img src={logo} alt="" width="30" height="30"/><span>Enquadraê</span></div>
      {step > 0 && step < total && <ol className="dots" aria-label={`Passo ${step >= 3.8 ? 4 : Math.floor(step)} de ${total}`}>{[1, 2, 3, 4].map(n => <li key={n} data-on={n <= (step >= 3.8 ? 4 : step)}/>)}</ol>}
      {step < total && <button type="button" className="quiet small" onClick={finish}>Pular</button>}
    </div>
    <div className="setup-body" key={step}>
      {step === 0 && <>
        <img className="hero-mark" src={logo} alt="" width="72" height="72"/>
        <h1>Bora deixar sua live pronta.</h1>
        <p className="lead">Chat e alertas por cima do jogo ou direto no OBS. São três passos e menos de um minuto.</p>
        <button type="button" className="primary big" onClick={() => setStep(1)}>Começar <ArrowRight size={17} weight="bold"/></button>
      </>}

      {step === 1 && <>
        <h1>Como você quer conectar?</h1>
        <p className="lead">Escolha um jeito. Dá pra trocar depois.</p>
        <Pick value={way} onChange={chooseWay} options={[
          { id:'account', logo:'twitch', title:'Entrar com a minha Twitch', tag:'Recomendado', text:'Um clique e acabou. Chat, todos os alertas e os selos do seu canal.' },
          { id:'channel', logo:'at', title:'Só digitar o nome do canal', text:'Sem login. Bom para testar ou ler o chat de outro canal.',
            limits:['Alertas de follow e de pontos não chegam', 'Selos de inscrito do canal não aparecem'] },
          { id:'streamlabs', logo:'streamlabs', title:'Usar meu Streamlabs', text:'Para quem faz live em várias plataformas ao mesmo tempo (Twitch, YouTube e Kick).',
            limits:['Chat e alertas ficam com o visual do Streamlabs', 'Se o Streamlabs mudar algo, pode precisar conectar de novo'] },
        ]}/>
        <div className="setup-nav"><button type="button" className="quiet" onClick={() => setStep(0)}><ArrowLeft size={16}/> Voltar</button>
          <button type="button" className="primary big" onClick={() => setStep(2)}>Continuar <ArrowRight size={17} weight="bold"/></button></div>
      </>}

      {step === 2 && <>
        {way === 'account' && <>
          <h1>{connected ? `Pronto, ${state.twitch_login}.` : 'Entre com a sua Twitch.'}</h1>
          <p className="lead">{connected ? 'Sua conta está conectada.' : 'Abre uma janela da Twitch. Entre, clique em Autorizar e volte aqui.'}</p>
          {connected ? <p className="done-line"><Check size={20} weight="fill"/> Conectado como <b>{state.twitch_login}</b></p>
            : <button type="button" className="twitch-login big" disabled={busy || !state?.twitch_client}
              onClick={() => run(() => invoke('twitch_login'))}><SignIn size={18}/> Entrar com a Twitch</button>}
        </>}
        {way === 'channel' && <>
          <h1>Qual é o seu canal?</h1>
          <p className="lead">O nome que aparece no link: twitch.tv/<b>seu_canal</b></p>
          <form className="channel-form" onSubmit={event => { event.preventDefault(); saveChannel(); }}>
            <span>@</span><input autoFocus value={channel} placeholder="seu_canal" autoComplete="off" spellCheck="false" onChange={event => setChannel(event.target.value)}/>
          </form>
        </>}
        {way === 'streamlabs' && <>
          <h1>{connected ? 'Streamlabs conectado.' : 'Conecte seu Streamlabs.'}</h1>
          <p className="lead">{connected ? 'Achamos seu chat, seus alertas e o contador.' : 'Abre uma janela do Streamlabs. Entre na sua conta e o resto é automático.'}</p>
          {connected ? <p className="done-line"><Check size={20} weight="fill"/> Widgets encontrados</p> : <>
            <button type="button" className="connect-account big" disabled={busy} onClick={() => run(() => invoke('streamlabs_connect'))}><SignIn size={18}/> Conectar Streamlabs</button>
            <details className="more"><summary>Prefiro colar um link de widget</summary>
              <LinkField id="setup-link" link={link} saved={false} disabled={busy}/>
              <p className="helper">Um link só basta (chat ou alertas). Os outros são preenchidos sozinhos.</p></details>
          </>}
        </>}
        <Hint notice={notice}/>
        <div className="setup-nav"><button type="button" className="quiet" onClick={() => setStep(1)}><ArrowLeft size={16}/> Voltar</button>
          {way === 'channel' ? <button type="button" className="primary big" disabled={busy || !channel.trim()} onClick={saveChannel}>Continuar <ArrowRight size={17} weight="bold"/></button>
            : <button type="button" className="primary big" disabled={busy || !connected} onClick={way === 'streamlabs' ? useStreamlabs : () => setStep(3)}>Continuar <ArrowRight size={17} weight="bold"/></button>}</div>
      </>}

      {step === 3 && <>
        <h1>Onde vai aparecer?</h1>
        <p className="lead">Marque um ou os dois. Muita gente usa os dois: a live vê pelo OBS e você lê o chat por cima do jogo.</p>
        <Pick multi value={where} onChange={setWhere} options={[
          { id:'obs', logo:'obs', title:'Na live, pelo OBS', tag:'Quem assiste vê', text:'O chat e os alertas entram na sua cena sozinhos.' },
          { id:'screen', logo:'enquadrae', title:'Por cima do jogo', tag:'Só você vê', text:'No seu monitor, para ler o chat enquanto joga.',
            limits:['O jogo precisa estar em janela sem bordas'] },
        ]}/>
        <div className="setup-nav"><button type="button" className="quiet" onClick={() => setStep(2)}><ArrowLeft size={16}/> Voltar</button>
          <button type="button" className="primary big" disabled={busy || !where.length} onClick={inObs ? () => setStep(3.5) : openOverlays}>Continuar <ArrowRight size={17} weight="bold"/></button></div>
        <Hint notice={notice}/>
      </>}

      {step === 3.5 && <>
        <h1>{obs.status === 'on' ? 'OBS conectado.' : 'Agora, o OBS.'}</h1>
        <p className="lead">{obs.status === 'on' ? 'Clique no botão e o chat e os alertas entram na cena que está aberta no OBS.' : 'Só precisa fazer isso uma vez. O Enquadraê percebe sozinho quando der certo.'}</p>
        <div className={`obs-live ${obs.status === 'on' ? 'on' : ''}`}>
          <span className="logo-tile obs" aria-hidden="true"><span className="brand"/></span>
          <div><b>{obs.status === 'on' ? 'Conectado' : obs.needsPassword ? 'O OBS pediu senha' : 'Esperando o OBS…'}</b>
            <small>{obs.status === 'on' ? <>Cena atual: <b>{obs.scene}</b></> : obs.needsPassword ? 'Cole a senha abaixo' : 'Siga os passos abaixo com o OBS aberto'}</small></div>
          <i className="live-dot" aria-hidden="true"/>
        </div>
        {obs.status !== 'on' && (obs.needsPassword
          ? <form className="obs-pass" onSubmit={event => { event.preventDefault(); run(async () => { const saved = await invoke('obs_settings'); await invoke('save_obs_settings', { port:saved.port, password }); obsConnect(saved.port, password); }); }}>
              <input type="password" autoFocus value={password} placeholder="Senha do servidor" onChange={event => setPassword(event.target.value)}/>
              <button className="primary" disabled={!password}>Conectar</button>
              {obs.error && <p className="hint error">{obs.error}</p>}
            </form>
          : <ol className="obs-steps">
              <li><p><b>Abra o OBS</b> neste computador.</p></li>
              <li><p>No menu de cima, clique em <kbd>Ferramentas</kbd> e depois em <kbd>Configurações do servidor WebSocket</kbd>.</p></li>
              <li><p>Marque <kbd>Ativar servidor WebSocket</kbd> e clique em <kbd>OK</kbd>.</p></li>
            </ol>)}
        <Hint notice={notice}/>
        <div className="setup-nav"><button type="button" className="quiet" onClick={() => setStep(3)}><ArrowLeft size={16}/> Voltar</button>
          {obs.status === 'on'
            ? <button type="button" className="primary big" disabled={busy} onClick={putInObs}>Pôr na cena <ArrowRight size={17} weight="bold"/></button>
            : <button type="button" className="quiet" onClick={() => setStep(3.8)}>Faço isso depois</button>}</div>
      </>}

      {step === 3.8 && <>
        <span className="logo-tile livepix-tile hero-tile"><LivePixIcon size={34} weight="fill"/></span>
        <h1>{pixReady ? 'LivePix conectado.' : 'Recebe Pix pelo LivePix?'}</h1>
        <p className="lead">{pixReady ? 'Os alertas de doação vão aparecer só na sua tela, fora da imagem da live.'
          : 'O Enquadraê mostra o alerta de doação só na sua tela, fora da imagem da live.'}</p>
        {!pixReady && <ol className="lp-steps setup-steps">
          <li><span>1</span><div><p>Abra o LivePix. No widget de <b>Alertas</b>, clique no ícone de <b>link</b> e depois em <b>copiar</b>.</p>
            <button type="button" className="small" disabled={busy} onClick={() => run(() => invoke('alert_dashboard', { provider:'livepix' }))}>Abrir LivePix <ArrowUpRight size={13}/></button></div></li>
          <li><span>2</span><div><p>Volte aqui e clique em colar.</p>
            <div className="lp-paste">
              <button type="button" className="primary" disabled={busy} onClick={pix.paste}>Colar link copiado</button>
              <input ref={pix.field} placeholder="ou cole aqui: widget.livepix.gg/embed/..." {...pix.props}/>
            </div></div></li>
        </ol>}
        <Hint notice={notice}/>
        <div className="setup-nav"><button type="button" className="quiet" onClick={() => setStep(3)}><ArrowLeft size={16}/> Voltar</button>
          {pixReady
            ? <button type="button" className="primary big" disabled={busy} onClick={pixOn}>Continuar <ArrowRight size={17} weight="bold"/></button>
            : <button type="button" className="quiet" onClick={() => setStep(4)}>Não uso LivePix</button>}</div>
      </>}

      {step === 4 && <>
        <span className="big-check"><Check size={44} weight="fill"/></span>
        <h1>Tudo pronto.</h1>
        {inObs && <p className="lead">{obs.status === 'on' ? 'Na live: o chat e os alertas já estão na sua cena do OBS. Posicione do jeito que quiser.' : 'Na live: quando quiser, vá na aba OBS Studio para pôr tudo na cena.'}</p>}
        {onScreen && <p className="lead">Na sua tela: ao entrar no painel, o chat e os alertas aparecem. Arraste para o lugar e clique em Travar tudo, ou aperte Ctrl + Shift + F9.</p>}
        <p className="helper center">Visual do chat, eventos dos alertas e o resto ficam nas abas do painel.</p>
        <button type="button" className="primary big" onClick={finish}>Ir para o painel <ArrowRight size={17} weight="bold"/></button>
      </>}
    </div>
  </div>;
}

/* ---------- App ---------- */

const tabs = [
  { value:'home', label:'Início', Icon:House },
  { value:'chat', label:'Chat', Icon:ChatIcon },
  { value:'alerts', label:'Alertas', Icon:Bell },
  { value:'obs', label:'OBS Studio', Icon:ObsIcon },
];

function Connections({ state }) {
  const obs = useObs();
  const items = [
    ['Twitch', state?.twitch_login || 'desconectada', Boolean(state?.twitch_login)],
    ['Streamlabs', state?.saved ? 'conectado' : 'opcional', Boolean(state?.saved)],
    ['OBS', obs.status === 'on' ? 'conectado' : 'opcional', obs.status === 'on'],
  ];
  return <ul className="connections" aria-label="Conexões">
    {items.map(([name, text, on]) => <li key={name} data-on={on}><i aria-hidden="true"/><b>{name}</b><span>{text}</span></li>)}
  </ul>;
}

function App() {
  const model = useOverlayState();
  const [panel, setPanel] = useState('home');
  const [socialError, setSocialError] = useState('');
  const [setup, setSetup] = useState(() => !localStorage.getItem('setup-done'));
  useEffect(() => { const again = () => setSetup(true); window.addEventListener('enquadrae-setup', again); return () => window.removeEventListener('enquadrae-setup', again); }, []);
  useEffect(() => {
    if (!bridge) return;
    invoke('obs_settings').then(saved => obsConnect(saved.port, saved.password, true)).catch(() => {});
  }, []);
  if (setup) return <Setup {...model} done={() => { setSetup(false); setPanel('home'); }}/>;
  return <><AiAsk/><Tabs.Root className="shell" value={panel} onValueChange={setPanel} orientation="vertical">
    <aside className="rail">
      <div className="wordmark"><img src={logo} alt="" width="34" height="34"/><span>Enquadraê</span></div>
      <Tabs.List className="nav" aria-label="Áreas do Enquadraê">
        {tabs.map(({ value, label, Icon }) => <Tabs.Trigger key={value} value={value}><Icon size={20} weight="duotone"/>{label}</Tabs.Trigger>)}
      </Tabs.List>
      <UpdateBar/>
      <LockBar compact state={model.state} reload={model.reload}/>
      <div className="rail-foot">
      <Connections state={model.state}/>
      <div className="credit">
        <span className="credit-name">Feito por <b>Pdroinho</b></span>
        <div className="credit-links">
          {[['twitch', 'Pdroinho na Twitch'], ['x', 'Pdroinho no X']].map(([platform, label]) => <button type="button" className="credit-link" key={platform}
            aria-label={label} title={label}
            onClick={() => invoke('creator_link', { platform }).catch(err => setSocialError(labelError(err)))}><span className={`brand ${platform}`} aria-hidden="true"/></button>)}
        </div>
      </div>
      </div>
    </aside>
    <main className="content">
      {model.error && <Hint notice={{ text:model.error, error:true }}/>}
      {socialError && <Hint notice={{ text:socialError, error:true }}/>}
      {tabs.filter(({ value }) => value === panel).map(({ value }) => <Tabs.Content key={value} value={value}>
        <div className="tab-body">
          {value === 'home' ? <Home {...model} go={setPanel}/>
            : value === 'chat' ? <Chat {...model}/>
            : value === 'alerts' ? <Alerts {...model}/>
            : <Obs state={model.state}/>}
        </div>
      </Tabs.Content>)}
    </main>
  </Tabs.Root></>;
}

createRoot(document.getElementById('root')).render(<App/>);
