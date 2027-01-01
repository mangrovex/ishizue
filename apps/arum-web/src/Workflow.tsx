import {useEffect,useState,useRef,type FormEvent} from 'react';
import {Api,ApiError,integer,type Scope,type WorkflowDescriptor,type WorkflowInstance} from './api';
export function Workflow({api,scope,onUnauthorized,onDenied}:{api:Api;scope:Scope;onUnauthorized:()=>void;onDenied:()=>void}){
 const [catalog,setCatalog]=useState<WorkflowDescriptor[]>([]),[model,setModel]=useState<WorkflowDescriptor|null>(null),[items,setItems]=useState<WorkflowInstance[]>([]),[next,setNext]=useState<number|null>(null),[selected,setSelected]=useState<WorkflowInstance|null>(null);
 const [id,setId]=useState(''),[revision,setRevision]=useState('0'),[busy,setBusy]=useState(true),[error,setError]=useState('');
 const [overdueOnly,setOverdueOnly]=useState(false);
 const [record,setRecord]=useState<{label:string;fields:{id:string;label:string;value:string}[]}|null>(null);
 const ac=useRef<AbortController|null>(null);const signal=()=>ac.current!.signal;
 function fail(e:unknown){if(signal().aborted)return;if(e instanceof ApiError&&e.status===401){onUnauthorized();return;}if(e instanceof ApiError&&e.status===403){setCatalog([]);setItems([]);setSelected(null);setRecord(null);onDenied();return;}if(e instanceof ApiError&&e.status===409){setSelected(null);setRecord(null);}setError(e instanceof Error?e.message:'No se pudo completar la operación.');}
 useEffect(()=>{const c=new AbortController();ac.current=c;api.workflows(scope,c.signal).then(v=>{if(!c.signal.aborted)setCatalog(v);}).catch(fail).finally(()=>{if(!c.signal.aborted)setBusy(false);});return()=>c.abort();},[api,scope]);
 async function task(f:()=>Promise<void>){if(busy)return;setBusy(true);setError('');try{await f();}catch(e){fail(e);}finally{if(!signal().aborted)setBusy(false);}}
 async function load(m:WorkflowDescriptor,after=0,filter=overdueOnly){const p=await api.workflowTasks(scope,m.model,after,signal(),filter);if(!signal().aborted){setItems(p.items);setNext(p.next_after);}}
 const choose=(m:WorkflowDescriptor)=>void task(async()=>{setModel(m);setSelected(null);setRecord(null);setItems([]);setNext(null);await load(m);});
 function find(e:FormEvent,start:boolean){e.preventDefault();if(!model)return;void task(async()=>{setSelected(null);setRecord(null);const n=integer(id);let r:WorkflowInstance;
  if(start){if(!/^\d{1,16}$/.test(revision)||!Number.isSafeInteger(Number(revision)))throw new Error('Revisión inválida.');r=await api.workflowStart(scope,model.model,n,Number(revision),signal());}
  else r=await api.workflowRead(scope,model.model,n,signal());
  if(!signal().aborted){setSelected(r);await load(model);}
 });}
 function step(key:string){if(!selected||!model)return;void task(async()=>{setRecord(null);const r=await api.workflowStep(scope,selected,key,signal());if(!signal().aborted){setSelected(r);await load(model);}});}
 function changeFilter(){
  if(!model)return;
  const filter=!overdueOnly;
  void task(async()=>{
   setOverdueOnly(filter);setItems([]);setNext(null);setSelected(null);setRecord(null);
   await load(model,0,filter);
  });
 }
 function openRecord(){
  if(!selected)return;
  void task(async()=>{
   setRecord(null);
   const requestSignal=signal();
   const catalog=await api.catalog(scope,requestSignal);
   const descriptor=catalog.models[selected.model];
   if(!descriptor)throw new ApiError(403);
   const result=await api.dynamicRead(scope,selected.model,descriptor,selected.id,requestSignal);
   if(requestSignal.aborted)return;
   const fields=descriptor.form.flatMap(id=>{
    const value=result.data[id];
    if(value===undefined)return [];
    const field=descriptor.fields[id];
    const display=typeof value==='boolean'?(value?'Sí':'No'):String(value);
    return [{id,label:field.label,value:display}];
   });
   setRecord({label:descriptor.label,fields});
  });
 }
 return <section className="card"><h2>Procesos empresariales</h2><p>Flujos declarativos, tareas y seguimiento de plazos.</p>
 {busy&&<p role="status" className="notice">Consultando proceso…</p>}{error&&<p role="alert" className="error">{error}</p>}
 <div className="model-buttons">{catalog.map(m=><button key={m.model} disabled={busy} onClick={()=>choose(m)}>{m.label}</button>)}</div>
 {model&&<><h2>{model.label}</h2><div className="descriptor-grid">{model.states.map(s=><div key={s.id} className="descriptor"><strong>{s.label}</strong><small>{s.terminal?'Estado final':model.edges.filter(e=>e.from===s.id).map(e=>e.label).join(' · ')}</small></div>)}</div>
 <form className="form-grid" onSubmit={e=>find(e,false)}><label>ID del proceso (registro)<input value={id} onChange={e=>setId(e.target.value)} required inputMode="numeric"/></label><button type="submit" disabled={busy}>Consultar proceso</button>{model.can_start&&<><label>Revisión del registro<input value={revision} onChange={e=>setRevision(e.target.value)} inputMode="numeric"/></label><button type="button" disabled={busy} onClick={e=>find(e,true)}>Iniciar proceso</button></>}</form>
 <div className="section-heading"><h2>Bandeja de tareas y aprobaciones</h2><label><input type="checkbox" checked={overdueOnly} disabled={busy} onChange={changeFilter}/> Solo vencidas</label></div><div className="table-wrap"><table><thead><tr><th>ID</th><th>Estado</th><th>Plazo</th><th>Detalle</th></tr></thead><tbody>{items.map(r=><tr key={r.id}><td>{r.id}</td><td>{r.label}</td><td>{r.due_epoch===null?'Sin plazo':r.overdue?'Vencido':'En plazo'}</td><td><button disabled={busy} onClick={()=>void task(async()=>{setSelected(null);setRecord(null);const item=await api.workflowRead(scope,model.model,r.id,signal());if(!signal().aborted)setSelected(item);})}>Abrir tarea {r.id}</button></td></tr>)}</tbody></table>{!busy&&items.length===0&&<p className="empty">{overdueOnly?'No hay tareas vencidas para tu rol.':'No hay tareas para tu rol.'}</p>}</div>
 <div className="pagination"><button disabled={busy} onClick={()=>void task(async()=>{setSelected(null);setRecord(null);await load(model);})}>Actualizar</button><button disabled={busy||next===null} onClick={()=>void task(()=>load(model,next!))}>Siguiente página</button></div>
 {selected&&<section className="card"><div className="section-heading"><h2>Proceso {selected.id}</h2><span className={'status '+(selected.overdue?'pending':'neutral')}>{selected.label}</span></div><p>Revisión del flujo {selected.revision} · Registro {selected.record_revision}</p>{selected.due_epoch!==null&&<p>{selected.overdue?'Plazo vencido':'Plazo vigente'} · {new Date(selected.due_epoch*1000).toLocaleString('es-EC')}</p>}<div className="heading-actions">{selected.actions.map(a=><button key={a.id} disabled={busy} className="primary" onClick={()=>step(a.id)}>{a.label}</button>)}</div>{!selected.actions.length&&<p>No tienes transiciones disponibles en este estado.</p>}
 <button type="button" disabled={busy} onClick={openRecord}>Ver registro original</button>
 {record&&<section aria-label="Registro original"><h3>{record.label}</h3><dl>{record.fields.map(field=><div key={field.id}><dt>{field.label}</dt><dd>{field.value}</dd></div>)}</dl></section>}</section>}</>}
 </section>;
}
