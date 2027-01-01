import {useEffect,useState,useRef,type FormEvent} from 'react';
import {Api,ApiError,integer,type Scope,type AppCatalog,type DynamicModel,type DynamicRecord,type DynamicPage,type DynamicData,type DynamicField} from './api';
function display(v:unknown){return typeof v==='boolean'?(v?'Sí':'No'):String(v??'—');}
function FieldInput({field,value,change}:{field:DynamicField;value:string|boolean;change:(v:string|boolean)=>void}){
 return <label>{field.label}{field.kind==='boolean'?<input type="checkbox" checked={value===true} onChange={e=>change(e.target.checked)}/>:<input required={field.required} inputMode={field.kind==='text'?'text':'numeric'} value={String(value??'')} onChange={e=>change(e.target.value)}/>}</label>;
}
function Form({model,record,busy,submit}:{model:DynamicModel;record:DynamicRecord|null;busy:boolean;submit:(id:number,data:DynamicData)=>Promise<void>}){
 const fields=model.form.filter(k=>model.fields[k].writable);
 const [id,setId]=useState(record?String(record.id):'');
 const [values,setValues]=useState<Record<string,string|boolean>>(()=>Object.fromEntries(fields.map(k=>{const f=model.fields[k],v=record?.data[k]??f.default;return [k,f.kind==='boolean'?v===true:String(v??'')];})));
 const [error,setError]=useState('');
 async function save(e:FormEvent){e.preventDefault();setError('');try{
  const data:DynamicData={};for(const k of fields){const f=model.fields[k],v=values[k];if(f.kind==='boolean'){data[k]=v===true;continue;}if(v===''&&!f.required)continue;
   if(f.kind==='text'){data[k]=String(v);continue;}
   if(!/^-?\d{1,16}$/.test(String(v)))throw new Error('Ingresa enteros; el dinero se expresa en centavos.');
   const n=Number(v);if(!Number.isSafeInteger(n)||(f.kind==='money_minor'&&n<0)||(f.min!==null&&n<f.min)||(f.max!==null&&n>f.max))throw new Error('Valor fuera del rango permitido.');data[k]=n;
  }await submit(integer(id),data);
 }catch(e){setError(e instanceof Error?e.message:'No se pudo guardar.');}}
 return <form className="form-grid" onSubmit={save}>{!record&&<label>ID del registro<input value={id} onChange={e=>setId(e.target.value)} required inputMode="numeric"/></label>}{fields.map(k=><FieldInput key={k} field={model.fields[k]} value={values[k]} change={v=>setValues(x=>({...x,[k]:v}))}/>)}<button className="primary" disabled={busy} type="submit">{record?'Guardar cambios':'Crear registro'}</button>{error&&<p role="alert" className="error">{error}</p>}</form>;
}
export function Declarative({api,scope,onUnauthorized,onDenied}:{api:Api;scope:Scope;onUnauthorized:()=>void;onDenied:()=>void}){
 const [catalog,setCatalog]=useState<AppCatalog|null>(null),[modelId,setModelId]=useState(''),[page,setPage]=useState<DynamicPage|null>(null),[record,setRecord]=useState<DynamicRecord|null>(null),[busy,setBusy]=useState(true),[error,setError]=useState('');
 const ac=useRef<AbortController|null>(null);const model=catalog?.models[modelId];
 function failure(e:unknown){if(ac.current?.signal.aborted)return;if(e instanceof ApiError&&e.status===401){onUnauthorized();return;}if(e instanceof ApiError&&e.status===403){setCatalog(null);setPage(null);setRecord(null);onDenied();return;}setError(e instanceof Error?e.message:'Error de aplicación.');}
 useEffect(()=>{const c=new AbortController();ac.current=c;api.catalog(scope,c.signal).then(v=>{if(!c.signal.aborted)setCatalog(v);}).catch(failure).finally(()=>{if(!c.signal.aborted)setBusy(false);});return()=>c.abort();},[api,scope]);
 async function task(f:()=>Promise<void>){if(busy)return;setBusy(true);setError('');try{await f();}catch(e){failure(e);}finally{if(!ac.current?.signal.aborted)setBusy(false);}}
 const signal=()=>ac.current!.signal;
 async function load(id:string,m:DynamicModel,after=0){const p=await api.dynamicPage(scope,id,m,after,signal());if(!signal().aborted)setPage(p);}
 const select=(id:string)=>void task(async()=>{setRecord(null);setPage(null);setModelId(id);await load(id,catalog!.models[id]);});
 return <section className="card"><div className="section-heading"><div><h2>Aplicaciones declarativas</h2><p>Menús, vistas y acciones publicados por el servidor.</p></div></div>
 {busy&&<p role="status" className="notice">Consultando aplicación…</p>}{error&&<p role="alert" className="error">{error}</p>}
 {catalog&&<div className="model-buttons">{catalog.menus.map(menu=><button disabled={busy} key={menu.model} onClick={()=>select(menu.model)}>{menu.label}</button>)}</div>}
 {model&&page&&<><h2>{model.label}</h2><div className="table-wrap"><table><thead><tr><th>ID</th>{model.list.map(k=><th key={k}>{model.fields[k].label}</th>)}<th>Detalle</th></tr></thead><tbody>{page.items.map(r=><tr key={r.id}><td>{r.id}</td>{model.list.map(k=><td key={k}>{display(r.data[k])}</td>)}<td><button disabled={busy} onClick={()=>void task(async()=>{setRecord(await api.dynamicRead(scope,modelId,model,r.id,signal()));})}>Abrir registro {r.id}</button></td></tr>)}</tbody></table></div>
 <div className="pagination"><button disabled={busy} onClick={()=>void task(async()=>{setRecord(null);await load(modelId,model);})}>Primera página</button><button disabled={busy||page.next_after===null} onClick={()=>void task(async()=>{setRecord(null);await load(modelId,model,page.next_after!);})}>Siguiente página</button></div>
 {record&&<section className="card"><h2>Registro {record.id}</h2><p>Revisión {record.revision}</p><div className="descriptor-grid">{model.form.map(k=><div className="descriptor" key={k}><small>{model.fields[k].label}</small><strong>{display(record.data[k])}</strong></div>)}</div>
 {model.edit&&<Form key={record.id+':'+record.revision} model={model} record={record} busy={busy} submit={async(_,data)=>task(async()=>{const r=await api.dynamicEdit(scope,modelId,model,record,data,signal());setRecord(r);await load(modelId,model);})}/>}
 <div className="heading-actions">{Object.entries(model.actions).map(([k,a])=><button className="primary" key={k} disabled={busy} onClick={()=>void task(async()=>{const r=await api.dynamicAction(scope,modelId,model,record,k,signal());setRecord(r);await load(modelId,model);})}>{a.label}</button>)}</div></section>}
 {model.create&&<section className="card"><h2>Nuevo registro</h2><Form key={modelId} model={model} record={null} busy={busy} submit={async(id,data)=>task(async()=>{const r=await api.dynamicCreate(scope,modelId,model,id,data,signal());setRecord(r);await load(modelId,model);})}/></section>}</>}
 </section>;
}
