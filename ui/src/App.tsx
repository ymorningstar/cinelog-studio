import { useEffect, useMemo, useRef, useState } from "react";
import { AmbientMixer, CHANNEL_LABELS, type Channel } from "./ambient";

interface Film { id:string; title:string; year:number; imdb_id:string|null; rating:number|null; watched:boolean; director:string|null; country:string|null; genre:string|null; synopsis:string|null; runtime:number|null }
interface Stats { total:number; watched:number; rated:number; average_rating:number; decades:[string,number][]; directors:[string,number][]; countries:[string,number][] }
interface Draft { style:string; body:string }
const THEMES = [
  ["velvet","Cinema Velvet"],["sepia","Warm Criterion"],["emerald","Charcoal Emerald"],["nord","Midnight Nord"],["amber","Late-Night Amber"],
] as const;
const TAURI = (window as unknown as { __TAURI_INTERNALS__?: { invoke: (cmd:string,args:Record<string,unknown>)=>Promise<unknown> } }).__TAURI_INTERNALS__;

async function call<T>(command:string, args:Record<string,unknown>):Promise<T>{
  if(TAURI) {
    if(command==="drafts") return TAURI.invoke("drafts",{filmId:args.film_id,stars:args.stars,language:args.lang,spoiler:Boolean(args.spoiler)}) as Promise<T>;
    return TAURI.invoke(command,args) as Promise<T>;
  }
  const params=new URLSearchParams(Object.entries(args).map(([k,v])=>[k,String(v)]));
  if(command==="films") { const data = await (await fetch(`/api/films?${params}`)).json(); return data.films as T; }
  if(command==="stats") return (await fetch("/api/stats")).json() as Promise<T>;
  if(command==="drafts") return (await fetch(`/api/drafts?${params}`)).json() as Promise<T>;
  throw new Error(`${command} is desktop-only`);
}

export default function App(){
  const [films,setFilms]=useState<Film[]>([]);
  const [stats,setStats]=useState<Stats|null>(null);
  const [selected,setSelected]=useState<Film|null>(null);
  const [search,setSearch]=useState("");
  const [stars,setStars]=useState(4);
  const [lang,setLang]=useState<"en"|"ar">("en");
  const [spoiler,setSpoiler]=useState(false);
  const [drafts,setDrafts]=useState<Draft[]>([]);
  const [letterboxd,setLetterboxd]=useState<string|null>(null);
  const [theme,setTheme]=useState("velvet");
  const [muted,setMuted]=useState(false);
  const [levels,setLevels]=useState<Record<Channel,number>>({projector:35,rain:20,vinyl:15,cafe:18,noise:10});
  const [toast,setToast]=useState<string|null>(null);
  const [importPath,setImportPath]=useState("");
  const [aiOpen,setAiOpen]=useState(false); const [catalog,setCatalog]=useState<Array<{id:string;name:string;category:string}>>([]);
  const [aiProvider,setAiProvider]=useState("openai"); const [aiKey,setAiKey]=useState(""); const [aiModel,setAiModel]=useState("");
  const [aiModels,setAiModels]=useState<string[]>([]); const [aiNote,setAiNote]=useState(""); const [aiUsed,setAiUsed]=useState(false);
  const mixer=useRef<AmbientMixer|null>(null);

  useEffect(()=>{ call<Film[]>("films",{search}).then(setFilms).catch((e:Error)=>setToast(e.message)); },[search]);
  useEffect(()=>{ call<Stats>("stats",{}).then(setStats).catch(()=>undefined); },[]);
  useEffect(()=>{ document.documentElement.dataset.theme=theme; },[theme]);
  useEffect(()=>{ if(!selected) return;
    const args={film_id:selected.id,stars,lang,spoiler:spoiler?1:0};
    const request = TAURI && aiModel ? TAURI.invoke("ai_drafts",{filmId:selected.id,stars,language:lang,spoiler,providerId:aiProvider,model:aiModel,apiKey:aiKey}) as Promise<{drafts:Draft[];letterboxd:string|null;ai:boolean;error?:string}> : call<{drafts:Draft[];letterboxd:string|null;ai?:boolean}>("drafts",args);
    request.then(data=>{setDrafts(data.drafts); setLetterboxd((data as {letterboxd?:string|null}).letterboxd ?? null); setAiUsed(Boolean((data as {ai?:boolean}).ai)); const err=(data as {error?:string}).error; if(err) setToast(`AI provider failed, using offline drafts: ${err}`);}).catch((e:Error)=>setToast(e.message));
  },[selected,stars,lang,spoiler,aiProvider,aiModel]);

  const decades=useMemo(()=>stats?.decades??[],[stats]);
  const maxDecade=Math.max(...decades.map(([,n])=>n),1);
  function ensureMixer(){ if(!mixer.current) mixer.current=new AmbientMixer(); mixer.current.ensure(); return mixer.current; }
  function setLevel(channel:Channel,value:number){ setLevels(prev=>({...prev,[channel]:value})); ensureMixer().set(channel,value/100*0.3); if(muted) setMuted(false); }
  function mute(){ const m=!muted; setMuted(m); ensureMixer().mute(m); }
  function nextFilm(direction:number){ if(!selected||!films.length) return; const index=films.findIndex(f=>f.id===selected.id); setSelected(films[(index+direction+films.length)%films.length]??films[0]!); }
  function copyDraft(index:number){ const draft=drafts[index]; if(!draft) return; void navigator.clipboard?.writeText(draft.body); setToast(`Draft ${index+1} copied — paste it and choose your own stars.`); }
  useEffect(()=>{ function onKey(event:KeyboardEvent){ if(event.target instanceof HTMLInputElement||event.target instanceof HTMLTextAreaElement) return; if(event.key==="s") nextFilm(1); if(event.key==="n") nextFilm(1); if(event.key.toLowerCase()==="m") mute(); if(["1","2","3","4"].includes(event.key)) copyDraft(Number(event.key)-1); } window.addEventListener("keydown",onKey); return ()=>window.removeEventListener("keydown",onKey); });
  async function openAi(){ setAiOpen(true); setAiNote("Keys remain in this app session; nothing is written to the log or database."); try{ setCatalog(await TAURI!.invoke("providers_catalog",{}) as Array<{id:string;name:string;category:string}>); }catch(e){ setAiNote((e as Error).message); } }
  async function saveAiKey(){ if(!aiKey.trim()){setAiNote("Paste a provider key first.");return} try{ const data=await TAURI!.invoke("set_provider_key",{providerId:aiProvider,apiKey:aiKey.trim()}) as {redacted:string}; setAiKey(""); setAiNote(`Key encrypted in the local vault (${data.redacted}).`); }catch(e){setAiNote((e as Error).message)} }
  async function discoverAi(){ if(!aiKey.trim()){setAiNote("Paste the provider key first.");return} try{ const data=await TAURI!.invoke("discover_models",{providerId:aiProvider,apiKey:aiKey,baseUrl:null}) as {models:string[];source:string;error?:string}; setAiModels(data.models); setAiModel(data.models[0]??""); setAiNote(`Models: ${data.source}${data.error?` · ${data.error}`:""}. You can paste any model id manually.`); }catch(e){setAiNote((e as Error).message)} }
  async function importZip(){ if(!TAURI){setToast("ZIP import is available in the desktop app. Browser demo loads the bundled fixture.");return} if(!importPath.trim()){setToast("Choose the Letterboxd export ZIP path first.");return} try{ const result=await TAURI.invoke("import_letterboxd",{path:importPath.trim()}) as {imported:number;skipped:number}; setToast(`Imported ${result.imported} films, skipped ${result.skipped} duplicates.`); const data=await call<Film[]>("films",{search:""}); setFilms(data); }catch(e){setToast((e as Error).message)} }
  async function openLetterboxd(){ if(!letterboxd) return; try{ if(TAURI) await TAURI.invoke("open_letterboxd",{imdbId:selected?.imdb_id}); else window.open(letterboxd,"_blank","noopener"); setToast("Letterboxd opened beside the studio. You sign in, choose stars, edit, and submit yourself."); }catch(e){setToast((e as Error).message)} }

  return <div className="app">
    <aside className="rail">
      <div className="brand"><span>CL</span><div>Cine<em>Log</em><small>Studio</small></div></div>
      <div className="stats">
        <div><strong>{stats?.total??0}</strong><span>films</span></div><div><strong>{stats?.average_rating.toFixed(1)??"0.0"}</strong><span>avg ★</span></div>
      </div>
      <div className="heatmap"><p className="eyebrow">Decades</p>{decades.map(([decade,count])=><div className="decade" key={decade}><span>{decade}</span><i style={{width:`${Math.max(4,count/maxDecade*100)}%`}}/><em>{count}</em></div>)}</div>
      <div className="themes"><p className="eyebrow">Themes</p>{THEMES.map(([id,label])=><button key={id} className={theme===id?"active":""} onClick={()=>setTheme(id)}>{label}</button>)}</div>
      <div className="mixer"><p className="eyebrow">Ambient <button className="mute" onClick={mute}>{muted?"unmute":"mute"}</button></p>
        {(Object.keys(CHANNEL_LABELS) as Channel[]).map(channel=><label key={channel}><span>{CHANNEL_LABELS[channel]}</span><input type="range" min="0" max="100" value={levels[channel]} onChange={e=>setLevel(channel,Number(e.target.value))}/></label>)}
        <small>procedural Web Audio · no audio files</small>
      </div>
    </aside>
    <main className="main">
      <header className="main-head"><div><p className="eyebrow">Backlog · imported local SQLite</p><h1>The watchlist,<br/><em>with a memory.</em></h1></div><div className="search"><input value={search} onChange={e=>setSearch(e.target.value)} placeholder="Search title…"/><span>{films.length} shown</span></div></header>
      <section className="backlog">
        {films.map(film=><button className={`film ${selected?.id===film.id?"active":""}`} key={film.id} onClick={()=>setSelected(film)}>
          <span className={`poster dec-${Math.floor(film.year/10)*10}`}><b>{film.title.slice(0,2)}</b><small>{film.year}</small></span>
          <strong>{film.title}</strong><small>{film.director??"Unknown director"} · {film.genre??"cinema"}</small><em>{film.rating?`${film.rating.toFixed(1)} ★`:"unrated"}</em>
        </button>)}
      </section>
      {selected?<section className="workspace">
        <div className="film-panel"><p className="eyebrow">{selected.year} · {selected.country??"—"} · {selected.runtime??"?"} min</p><h2>{selected.title}</h2><p className="synopsis">{selected.synopsis??"No synopsis cached yet. Import metadata or fetch TMDB."}</p><dl><div><dt>Director</dt><dd>{selected.director??"—"}</dd></div><div><dt>Genre</dt><dd>{selected.genre??"—"}</dd></div><div><dt>IMDb</dt><dd>{selected.imdb_id??"—"}</dd></div></dl>
          <div className="controls"><label>Stars<input type="range" min="1" max="5" step="0.5" value={stars} onChange={e=>setStars(Number(e.target.value))}/><b>{stars} ★</b></label>
          <div className="toggles"><button className={lang==="en"?"active":""} onClick={()=>setLang("en")}>EN</button><button className={lang==="ar"?"active":""} onClick={()=>setLang("ar")}>AR</button><label className="spoiler"><input type="checkbox" checked={spoiler} onChange={e=>setSpoiler(e.target.checked)}/> spoiler</label></div></div>
          <div className="ai-row"><button onClick={()=>void openAi()} disabled={!TAURI}>AI provider{aiModel?` · ${aiModel}`:""}</button><span>{aiUsed?"AI drafts active":"offline drafts"}</span></div>
          <div className="import-row"><input value={importPath} onChange={e=>setImportPath(e.target.value)} placeholder="C:\Users\you\Downloads\letterboxd-export.zip" aria-label="Letterboxd ZIP path"/><button onClick={()=>void importZip()}>Import ZIP</button></div>
          <button className="split" onClick={openLetterboxd} disabled={!letterboxd}>Open Letterboxd beside studio →</button>
          <p className="human">Human-in-the-loop: the app never posts, never selects stars for you, and never handles verification. You finish the entry yourself.</p>
          <div className="nav"><button onClick={()=>nextFilm(-1)}>← S / N</button><button onClick={()=>nextFilm(1)}>next →</button></div>
        </div>
        <div className="drafts"><div className="drafts-head"><p className="eyebrow">Four drafts · {drafts.length} styles</p><small>press 1–4 to copy</small></div>
          {drafts.map((draft,index)=><article className="draft" key={draft.style}><header><span>{draft.style}</span><button onClick={()=>copyDraft(index)}>{index+1}</button></header><p dir={lang==="ar"?"rtl":"ltr"}>{draft.body}</p></article>)}
          {drafts.length===0&&<p className="empty">Select a film to generate drafts.</p>}
        </div>
      </section>:<section className="empty-state"><h2>Select a film from the backlog.</h2><p>Imports come from the official Letterboxd export ZIP. Drafts are deterministic; the split-screen Letterboxd panel is where a human finishes the post.</p></section>}
    </main>
    {aiOpen&&<div className="ai-backdrop" onClick={()=>setAiOpen(false)}><div className="ai-modal" onClick={e=>e.stopPropagation()}><div className="drafts-head"><div><p className="eyebrow">BYOK · 65 providers</p><h2>AI drafts</h2></div><button className="close" onClick={()=>setAiOpen(false)}>×</button></div><p className="muted">Keys are stored in the local AES-256-GCM vault. Without a key, the deterministic four drafts remain.</p><label className="label">Provider<select value={aiProvider} onChange={e=>{setAiProvider(e.target.value);setAiModels([]);setAiModel("")}}>{catalog.map(p=><option key={p.id} value={p.id}>{p.name} · {p.category}</option>)}</select></label><div className="key-row"><input type="password" value={aiKey} onChange={e=>setAiKey(e.target.value)} placeholder="Provider API key"/><button className="secondary" onClick={()=>void saveAiKey()}>Save encrypted</button><button className="secondary" onClick={()=>void discoverAi()}>Discover models</button></div><label className="label">Model<input value={aiModel} onChange={e=>setAiModel(e.target.value)} placeholder="Paste a model id or discover"/></label>{aiModels.length>0&&<div className="model-chips">{aiModels.slice(0,30).map(m=><button key={m} onClick={()=>setAiModel(m)}>{m}</button>)}</div>}<p className="note">{aiNote}</p><button className="secondary" onClick={()=>setAiOpen(false)}>Use these settings</button></div></div>}
    {toast&&<div className="toast" onClick={()=>setToast(null)}>{toast}<button>×</button></div>}
  </div>
}
