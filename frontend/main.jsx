import React, { useEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import * as Tabs from '@radix-ui/react-tabs';
import { motion, useReducedMotion } from 'motion/react';
import { ArrowUpRightIcon as ArrowUpRight } from '@phosphor-icons/react/dist/csr/ArrowUpRight';
import { BellSimpleIcon as Bell } from '@phosphor-icons/react/dist/csr/BellSimple';
import { CaretDownIcon as ChevronDown } from '@phosphor-icons/react/dist/csr/CaretDown';
import { QuestionIcon as CircleHelp } from '@phosphor-icons/react/dist/csr/Question';
import { ClipboardTextIcon as Clipboard } from '@phosphor-icons/react/dist/csr/ClipboardText';
import { CopySimpleIcon as Copy } from '@phosphor-icons/react/dist/csr/CopySimple';
import { EyeIcon as Eye } from '@phosphor-icons/react/dist/csr/Eye';
import { GameControllerIcon as Gamepad2 } from '@phosphor-icons/react/dist/csr/GameController';
import { LinkSimpleIcon as Link2 } from '@phosphor-icons/react/dist/csr/LinkSimple';
import { LockSimpleIcon as Lock } from '@phosphor-icons/react/dist/csr/LockSimple';
import { MonitorIcon as Monitor } from '@phosphor-icons/react/dist/csr/Monitor';
import { PlayIcon as Play } from '@phosphor-icons/react/dist/csr/Play';
import { BroadcastIcon as Radio } from '@phosphor-icons/react/dist/csr/Broadcast';
import { ShieldCheckIcon as ShieldCheck } from '@phosphor-icons/react/dist/csr/ShieldCheck';
import { SlidersHorizontalIcon as SlidersHorizontal } from '@phosphor-icons/react/dist/csr/SlidersHorizontal';
import { LockSimpleOpenIcon as Unlock } from '@phosphor-icons/react/dist/csr/LockSimpleOpen';
import { SpeakerSlashIcon as VolumeX } from '@phosphor-icons/react/dist/csr/SpeakerSlash';
import { XIcon as CloseIcon } from '@phosphor-icons/react/dist/csr/X';
import { ChatsCircleIcon as ChatIcon } from '@phosphor-icons/react/dist/csr/ChatsCircle';
import { ScreencastIcon as ObsIcon } from '@phosphor-icons/react/dist/csr/Screencast';
import { HandCoinsIcon as LivePixIcon } from '@phosphor-icons/react/dist/csr/HandCoins';
import logo from '../ui/assets/enquadrae-mark.png';
import emote from '../ui/assets/demo-emote.png';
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
];
const samples = [
  ['twitch','Twitch','bia_online','Boa live!'],
  ['youtube','YouTube','mari_live','Cheguei! 💚'],
  ['kick','Kick','leo_joga','O áudio tá ótimo'],
  ['facebook','Facebook','cami_clips','Boa noite, chat!'],
  ['x','X','gabs_live','Bora pra próxima 🎮'],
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
  const prefs = state?.prefs || fallback;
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

function Chat({ state, setState, reload }) {
  const [notice, setNotice] = useState({text:'Copie a URL do Chat Box no painel do Streamlabs.'});
  const [busy, setBusy] = useState(false);
  const report = (text,error) => setNotice({text,error});
  const link = useWidgetLink({provider:null,reload,report});
  async function run(action) {
    setBusy(true);
    try { await action(); }
    catch (error) { report(labelError(error),true); }
    finally { setBusy(false); }
  }
  function show(demo) {
    return run(async () => {
      setState(await invoke('show_chat',{input:demo ? '' : link.input,demo}));
      if (!demo) link.clear();
      report(demo ? 'Exemplo aberto. Arraste pela barra da janela para mover.' : 'Chat aberto. Arraste pela barra da janela para mover.');
    });
  }
  return <>
    <div className="heading"><div><h1>Chat da live</h1><p>Acompanhe as mensagens por cima do jogo.</p></div>
      <Status active={state?.opened}>{state?.locked ? 'Travado' : state?.opened ? 'Aberto' : state?.saved ? 'Link salvo' : 'Aguardando link'}</Status>
    </div>
    <div className="chat-layout">
      <div className="controls">
        <section className="connection">
          <div className="card-head"><div className="source-icon"><Link2 size={20} weight="duotone"/></div>
            <div><h2>Streamlabs</h2><p>Caixa de chat</p></div>
            <button type="button" className="quiet" onClick={() => run(() => invoke('dashboard'))} aria-label="Abrir Caixa de chat no Streamlabs"><ArrowUpRight size={17}/></button>
          </div>
          <form onSubmit={event => { event.preventDefault(); void show(false); }}>
            <LinkField id="chat-url" saved={state?.saved} link={link} disabled={busy}/>
            <Hint notice={notice}/>
            <button className="primary wide" disabled={busy}><Play size={16} weight="fill"/>{busy ? 'Aguarde…' : 'Abrir chat'}</button>
          </form>
        </section>
        <Preferences state={state} setState={setState} reload={reload} report={report}/>
        <p className="helper"><Gamepad2 size={16}/> Use o jogo em janela sem bordas.</p>
      </div>
      <div className="preview-side">
        <ChatPreview/>
        <div className="preview-actions">
          <button type="button" onClick={() => show(true)} disabled={busy}><Play size={15} weight="fill"/> Testar janela</button>
          {state?.opened && <>
            <button type="button" disabled={busy} onClick={() => run(async () => { await invoke('toggle_lock'); await reload(); })}>
              {state.locked ? <Unlock size={15}/> : <Lock size={15}/>} {state.locked ? 'Destravar' : 'Travar'}
            </button>
            <button type="button" className="icon-button" aria-label="Fechar chat" disabled={busy} onClick={() => run(async () => { await invoke('close_chat'); report('Janela fechada.'); })}><CloseIcon size={16}/></button>
          </>}
        </div>
        {state?.shortcut && <p className="helper hotkey"><kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>F9</kbd> trava ou libera os cliques.</p>}
      </div>
    </div>
  </>;
}

function Provider({ item, value, setState, reload }) {
  const [notice, setNotice] = useState({});
  const [busy, setBusy] = useState(false);
  const Icon = item.icon;
  const provider = item.id;
  const report = (text,error) => setNotice({text,error});
  const link = useWidgetLink({provider,reload,report});
  async function run(action) {
    setBusy(true);
    try { await action(); }
    catch (error) { report(labelError(error),true); }
    finally { setBusy(false); }
  }
  return <section className="provider-row" aria-labelledby={`${provider}-heading`}>
    <div className="card-head"><div className="source-icon"><Icon size={20} weight="duotone"/></div>
      <div><h2 id={`${provider}-heading`}>{item.title}</h2><p>{item.description}</p></div>
      <Status active={value?.opened}>{value?.locked ? 'Travado' : value?.opened ? 'Aberto' : value?.saved ? 'Link salvo' : 'Aguardando link'}</Status>
    </div>
    <form onSubmit={event => { event.preventDefault(); void run(async () => {
      setState(await invoke('show_alert',{provider,input:link.input}));
      link.clear();
      report('Arraste pela barra e trave a posição.');
    }); }}>
      <LinkField id={`${provider}-url`} link={link} saved={value?.saved} disabled={busy}/>
      <div className="provider-actions">
        {(!value?.opened || link.input.trim()) && <button className="primary" disabled={busy}><Play size={15} weight="fill"/>{value?.opened ? 'Trocar widget' : item.action}</button>}
        {value?.opened && <>
          <button type="button" disabled={busy} onClick={() => run(async () => { await invoke('alert_lock',{provider}); await reload(); })}>{value.locked ? <Unlock size={15}/> : <Lock size={15}/>} {value.locked ? 'Mover' : 'Travar'}</button>
          <button type="button" disabled={busy} onClick={() => run(async () => { await invoke('close_alert',{provider}); report(''); })}><CloseIcon size={15}/> Fechar</button>
        </>}
        {item.dashboard && <button type="button" className="quiet" disabled={busy} onClick={() => run(() => invoke('alert_dashboard',{provider}))}>{item.dashboard} <ArrowUpRight size={14}/></button>}
      </div>
      <Hint notice={notice}/>
    </form>
  </section>;
}

function Obs({ state }) {
  const [notice, setNotice] = useState({text:'Salve a URL do widget em Chat ou Alertas para habilitar a cópia.'});
  const prefs = state?.prefs || fallback;
  const rows = [
    { id:null, title:'Chat', size:`${prefs.width} × ${prefs.height} px`, saved:state?.saved, icon:Monitor },
    ...providers.map((item,index) => ({ ...item, title:item.id === 'streamlabs' ? 'Alertas do Streamlabs' : item.title, saved:state?.alerts?.[index]?.saved })),
  ];
  async function copy(provider) {
    try {
      await invoke('copy_obs_source',{provider});
      setNotice({text:'URL copiada. Cole no campo URL da fonte Navegador do OBS.'});
    } catch (error) { setNotice({text:labelError(error),error:true}); }
  }
  return <>
    <div className="heading"><div><h1>Fontes do OBS</h1><p>Adicione seus widgets à cena do OBS Studio.</p></div></div>
    <div className="obs-card">
      <div className="instruction"><CircleHelp size={19}/><p>No OBS, abra <strong>Fontes → + → Navegador</strong>. Cole a URL e use as dimensões indicadas.</p></div>
      <ul className="obs-list">{rows.map(({ id, title, size, saved, icon:Icon }) => <li key={title}>
        <div className="source-icon"><Icon size={19} weight="duotone"/></div><div><strong>{title}</strong><span>{size}</span></div>
        <button type="button" disabled={!saved} onClick={() => copy(id)}><Copy size={15}/> Copiar URL</button>
      </li>)}</ul>
      <Hint notice={notice}/>
      <p className="helper"><VolumeX size={16}/> Para silenciar alertas no OBS, ative “Controlar áudio pelo OBS” na fonte e silencie-a no mixer.</p>
    </div>
  </>;
}

const tabs = [{value:'chat',label:'Chat',Icon:ChatIcon},{value:'alerts',label:'Alertas',Icon:Bell},{value:'obs',label:'OBS Studio',Icon:ObsIcon}];

function App() {
  const model = useOverlayState();
  const reduced = useReducedMotion();
  const [panel, setPanel] = useState('chat');
  const [socialError, setSocialError] = useState('');
  const transition = { duration:reduced ? 0 : .2, ease:[.2,.75,.25,1] };
  return <Tabs.Root className="shell" value={panel} onValueChange={setPanel} orientation="vertical">
    <aside className="rail">
      <div className="wordmark"><img src={logo} alt="" width="35" height="35"/><span>Enquadraê</span></div>
      <Tabs.List className="nav" aria-label="Áreas do Enquadraê">
        {tabs.map(({value,label,Icon}) => <Tabs.Trigger key={value} value={value}><Icon size={20} weight="duotone"/>{label}</Tabs.Trigger>)}
      </Tabs.List>
      <div className="credit">
        <div className="credit-name"><Radio size={15}/> @Pdroinho</div>
        <div className="credit-links">
          {[['twitch','Twitch'],['x','X']].map(([platform,label]) => <button type="button" className="quiet" key={platform}
            onClick={() => invoke('creator_link',{platform}).catch(err => setSocialError(labelError(err)))}><span className={`brand ${platform}`} aria-hidden="true"/>{label}<ArrowUpRight size={13}/></button>)}
        </div>
      </div>
    </aside>
    <main className="content">
      {model.error && <Hint notice={{text:model.error,error:true}}/>}
      {socialError && <Hint notice={{text:socialError,error:true}}/>}
      {tabs.map(({value}) => <Tabs.Content key={value} value={value} forceMount hidden={panel !== value}>
        <motion.div initial={false} animate={{opacity:panel === value ? 1 : 0,y:reduced || panel === value ? 0 : 4}} transition={transition}>
          {value === 'chat' ? <Chat {...model}/> : value === 'obs' ? <Obs state={model.state}/> : <>
            <div className="heading"><div><h1>Alertas e audiência</h1><p>Escolha quais widgets aparecem por cima do jogo.</p></div><Status><VolumeX size={14}/> Sem som</Status></div>
            <div className="providers">{providers.map((item,index) => <Provider key={item.id} item={item}
              value={model.state?.alerts?.[index]} setState={model.setState} reload={model.reload}/>)}</div>
          </>}
        </motion.div>
      </Tabs.Content>)}
    </main>
  </Tabs.Root>;
}

createRoot(document.getElementById('root')).render(<App/>);
