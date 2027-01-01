import {Workflow} from './Workflow';
import {Crm} from './Crm';
import {Declarative} from './Declarative';
import {useEffect,useRef,useState,useMemo,type FormEvent} from 'react';
import {Api,ApiError,integer,currency,type Scope,type Page,type Registry,type Model,type Quote,type Create} from './api';
import type {Auth,Session} from './auth';
import {Descriptor,QuoteForm,QuoteTable,labels,view} from './views';
const roleLabels={seller:'Vendedor',supervisor:'Supervisor',viewer:'Consulta'};
const modelLabels:Record<string,string>={'sales.quotation':'Cotización','sales.order':'Pedido de venta'};
function message(e:unknown){return e instanceof ApiError?e.message:e instanceof Error?e.message:'No se pudo completar la solicitud.';}
export function App({auth}:{auth:Auth}){
  const [session,setSession]=useState<Session|null>(null),[loading,setLoading]=useState(true),[error,setError]=useState('');
  const [tenant,setTenant]=useState('1'),[company,setCompany]=useState('1');
  const [scope,setScope]=useState<Scope|null>(null),[epoch,setEpoch]=useState(0);
  const expire=()=>{setSession(null);setScope(null);setError('La sesión terminó. Inicia sesión nuevamente.');void auth.logout().catch(()=>{});};
  useEffect(()=>{let alive=true;auth.init().then(s=>{if(alive)setSession(s);}).catch(()=>{if(alive)setError('No se pudo iniciar la sesión OIDC.');}).finally(()=>{if(alive)setLoading(false);});
    const off=auth.onExpired(()=>{if(alive)expire();});return()=>{alive=false;off();};},[auth]);
  async function logout(){setSession(null);setScope(null);setError('');try{await auth.logout();}catch{setError('La sesión local terminó; revisa el proveedor.');}}
  function selectScope(e:FormEvent){e.preventDefault();try{const next={tenant:integer(tenant),company:integer(company)};setError('');setScope(next);setEpoch(x=>x+1);}catch(e){setScope(null);setError(message(e));}}
  if(loading)return <main className="login"><div className="brandmark">i</div><h1>ishizue</h1><p role="status">Comprobando sesión…</p></main>;
  if(!session)return <main className="login"><div className="brandmark">i</div><h1>ishizue</h1><p>Accede a tu espacio de trabajo empresarial.</p><button className="primary" onClick={()=>{setError('');void auth.login().catch(()=>setError('No se pudo conectar al proveedor OIDC.'));}}>Iniciar sesión</button>{error&&<p className="error" role="alert">{error}</p>}</main>;
  return <div className="shell"><aside className="sidebar"><div className="brand"><div className="brandmark">i</div><div><strong>ishizue</strong><small>Core · 0.7</small></div></div>
    <div className="side-content"><p className="side-label">Espacio de trabajo</p><form onSubmit={selectScope} className="scope-form"><label>Tenant<input value={tenant} inputMode="numeric" onChange={e=>setTenant(e.target.value)} required/></label><label>Empresa<input value={company} inputMode="numeric" onChange={e=>setCompany(e.target.value)} required/></label><button type="submit">Consultar empresa</button></form>
    <p className="side-hint">El servidor verifica la membresía de cada empresa. Ingresa los identificadores asignados por tu administrador.</p></div><div className="side-footer">ishizue · Laboratorio</div></aside>
    <main className="workspace"><header className="topbar"><span>Espacio empresarial</span><div className="profile"><span>{session.name}</span><button className="quiet" onClick={()=>void logout()}>Cerrar sesión local</button></div></header>
      {error&&<p role="alert" className="error">{error}</p>}
      {scope?<ScopeWorkspace key={epoch} token={session.token} scope={scope} onUnauthorized={expire}/>:<div className="welcome"><p className="eyebrow">Tu espacio de trabajo</p><h1>Selecciona una empresa</h1><p>Consulta los modelos y operaciones disponibles en tu contexto autorizado.</p></div>}
    </main></div>;
}
function ScopeWorkspace({token,scope,onUnauthorized}:{token:string;scope:Scope;onUnauthorized:()=>void}){
  const api=useMemo(()=>new Api(token),[token]);
  const [page,setPage]=useState<Page|null>(null),[registry,setRegistry]=useState<Registry|null>(null),[model,setModel]=useState<Model|null>(null);
  const [tab,setTab]=useState<'quotes'|'metadata'|'applications'|'workflows'|'crm'>('quotes'),[selected,setSelected]=useState<Quote|null>(null),[busy,setBusy]=useState(true),[error,setError]=useState(''),[notice,setNotice]=useState(''),[search,setSearch]=useState('');
  const [after,setAfter]=useState(0),[history,setHistory]=useState<number[]>([]);
  const controller=useRef<AbortController|null>(null),keys=useRef(new Map<string,string>());
  const signal=()=>controller.current!.signal;
  function handle(e:unknown){if(signal().aborted)return;if(e instanceof ApiError&&e.status===401){onUnauthorized();return;}if(e instanceof ApiError&&e.status===403){setSelected(null);setModel(null);setPage(null);setRegistry(null);}setError(message(e));}
  async function load(first=true){const p=await api.page(scope,first?0:after,signal());const r=await api.registry(scope,signal());if(signal().aborted)return;setPage(p);setRegistry(r);if(first){setAfter(0);setHistory([]);}if(!r.models.includes(view.model)){setTab('metadata');setSelected(null);}}
  useEffect(()=>{const ac=new AbortController();controller.current=ac;setBusy(true);void load().catch(handle).finally(()=>{if(!ac.signal.aborted)setBusy(false);});return()=>ac.abort();},[api]);
  async function task(work:()=>Promise<void>,propagate=false){if(busy)return;setBusy(true);setError('');setNotice('');try{await work();}catch(e){handle(e);if(propagate)throw e;}finally{if(!signal().aborted)setBusy(false);}}
  const open=(id:number)=>void task(async()=>{
    setSelected(null);
    const q=await api.read(scope,id,signal());
    if(!signal().aborted){setSelected(q);setTab('quotes');}
  });
  const find=(e:FormEvent)=>{e.preventDefault();try{open(integer(search));}catch(e){setError(message(e));}};
  const create=async(data:Create)=>task(async()=>{const q=await api.create(scope,data,signal());await load();if(!signal().aborted){setSelected(q);setNotice('Cotización creada.');}},true);
  const transition=(q:Quote,command:'submit'|'approve')=>void task(async()=>{
    if(command==='submit'){const result=await api.submit(scope,q,signal());await load();if(!signal().aborted){setSelected(result);setNotice('Cotización enviada a revisión.');}}
    else{
      const k=q.id+':'+q.revision;let key=keys.current.get(k);if(!key){key=crypto.randomUUID();keys.current.set(k,key);}
      const order=await api.approve(scope,q,key,signal());const fresh=await api.read(scope,q.id,signal());await load();
      if(!signal().aborted){keys.current.delete(k);setSelected(fresh);setNotice('Pedido '+order+' creado.');}
    }
  });
  const navigatePage=(next:boolean)=>void task(async()=>{if(!page)return;const target=next?page.next_after:history.at(-1);if(target==null)return;const p=await api.page(scope,target,signal());if(!signal().aborted){setHistory(next?[...history,after]:history.slice(0,-1));setAfter(target);setSelected(null);setPage(p);}});
  const showModel=(id:string)=>void task(async()=>{setModel(null);const m=await api.model(scope,id,signal());if(!registry||m.revision!==registry.revision||m.generation!==registry.generation){setRegistry(null);setPage(null);throw new Error('El registro cambió. Actualiza el contexto.');}if(!signal().aborted)setModel(m);});
  return <div className="content">
    <div className="section-heading"><div><div className="eyebrow">Tenant {scope.tenant} / Empresa {scope.company}</div><h1>{tab==='quotes'?'Cotizaciones':tab==='metadata'?'Metadatos':tab==='applications'?'Aplicaciones':tab==='crm'?'CRM':'Procesos'}</h1><p>{page&&registry?'Contexto verificado por el servidor':'Contexto pendiente de verificación'}</p></div>
    <div className="heading-actions">{page&&registry&&<span className="status neutral">{roleLabels[page.role]}</span>}<button className="quiet" disabled={busy} onClick={()=>void task(async()=>{setPage(null);setRegistry(null);setModel(null);setSelected(null);await load();})}>Actualizar</button></div></div>
    {busy&&<p role="status" className="notice">Consultando el servicio…</p>}{error&&<p role="alert" className="error">{error}</p>}{notice&&<p role="status" className="success">{notice}</p>}
    {page&&registry&&<><nav className="tabs" aria-label="Aplicaciones"><button disabled={busy||!registry.models.includes(view.model)} className={tab==='quotes'?'active':''} onClick={()=>setTab('quotes')}>Cotizaciones</button><button disabled={busy} className={tab==='metadata'?'active':''} onClick={()=>setTab('metadata')}>Metadatos</button><button disabled={busy} className={tab==='applications'?'active':''} onClick={()=>setTab('applications')}>Aplicaciones</button><button disabled={busy} className={tab==='workflows'?'active':''} onClick={()=>setTab('workflows')}>Procesos</button><button disabled={busy} className={tab==='crm'?'active':''} onClick={()=>setTab('crm')}>CRM</button></nav>
    {tab==='crm'?<Crm api={api} scope={scope} role={page.role} onUnauthorized={onUnauthorized} onQuote={registry.models.includes(view.model)?open:undefined}/>:tab==='workflows'?<Workflow api={api} scope={scope} onUnauthorized={onUnauthorized} onDenied={()=>{setPage(null);setRegistry(null);setSelected(null);setError('Acceso denegado para esta empresa u operación.');}}/>:tab==='applications'?<Declarative api={api} scope={scope} onUnauthorized={onUnauthorized} onDenied={()=>{setPage(null);setRegistry(null);setSelected(null);setError('Acceso denegado para esta empresa u operación.');}}/>:tab==='quotes'&&registry.models.includes(view.model)?<>
      <div className="card"><div className="section-heading"><div><h2>Registro de cotizaciones</h2><p>Página de {page.items.length} registros</p></div><form className="search" onSubmit={find}><label>Buscar por ID<input value={search} onChange={e=>setSearch(e.target.value)} inputMode="numeric" required/></label><button disabled={busy}>Buscar</button></form></div>
        <QuoteTable rows={page.items} open={id=>{if(!busy)open(id);}}/><div className="pagination"><button disabled={busy||history.length===0} onClick={()=>navigatePage(false)}>Anterior</button><button disabled={busy||page.next_after===null} onClick={()=>navigatePage(true)}>Siguiente</button></div></div>
      {selected&&<section className="card"><div className="section-heading"><h2>Cotización {selected.id}</h2><span className={'status '+selected.status}>{labels[selected.status]}</span></div><div className="detail-grid"><div><small>Total</small><strong>{currency(selected.total_minor)}</strong></div><div><small>Revisión</small><strong>{selected.revision}</strong></div></div><div className="heading-actions">{page.role==='seller'&&selected.status==='draft'&&<button className="primary" disabled={busy} onClick={()=>transition(selected,'submit')}>Enviar a revisión</button>}{page.role==='supervisor'&&selected.status==='pending'&&<button className="primary" disabled={busy} onClick={()=>transition(selected,'approve')}>Aprobar cotización</button>}</div></section>}
      {page.role==='seller'&&<section className="card"><h2>Nueva cotización</h2><p>Operación comercial del núcleo. Los campos de extensión no se guardan desde este formulario.</p><QuoteForm busy={busy} onCreate={create}/></section>}
    </>:<section className="card"><div className="section-heading"><div><h2>Modelos publicados</h2><p>Registro activo · generación {registry.generation} · revisión {registry.revision}</p></div></div><div className="model-buttons">{registry.models.map(id=><button disabled={busy} key={id} onClick={()=>showModel(id)}>{modelLabels[id]??id}</button>)}</div>{model&&<Descriptor model={model}/>}</section>}</>}
  </div>;
}
