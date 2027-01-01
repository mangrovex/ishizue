import {useState,type FormEvent} from 'react';
import {cents,integer,currency,type Create,type Model,type Quote} from './api';
import raw from '../views/sales.json';
type Key='id'|'qty'|'price_minor';
type Column='id'|'status'|'total_minor'|'revision';
type View={version:1;model:'sales.quotation';title:string;create:{key:Key;label:string;kind:'integer'|'money';required:true}[];columns:{key:Column;label:string;kind:'id'|'status'|'money'|'integer'}[]};
const fields={id:'integer',qty:'integer',price_minor:'money'};
const columns={id:'id',status:'status',total_minor:'money',revision:'integer'};
function validateView(v:typeof raw):View{
  if(v.version!==1||v.model!=='sales.quotation'||v.create.length!==3||v.columns.length!==4||
     new Set(v.create.map(x=>x.key)).size!==3||new Set(v.columns.map(x=>x.key)).size!==4||
     v.create.some(x=>!Object.hasOwn(fields,x.key)||fields[x.key as Key]!==x.kind||!x.required)||
     v.columns.some(x=>!Object.hasOwn(columns,x.key)||columns[x.key as Column]!==x.kind)) throw new Error('Vista local incompatible.');
  return v as View;
}
export const view=validateView(raw);
export const labels={draft:'Borrador',pending:'En revisión',approved:'Aprobada'};
export function QuoteTable({rows,open}:{rows:Quote[];open:(id:number)=>void}){
  return <div className="table-wrap"><table><thead><tr>{view.columns.map(c=><th key={c.key}>{c.label}</th>)}<th>Detalle</th></tr></thead><tbody>
    {rows.map(q=><tr key={q.id}>{view.columns.map(c=><td key={c.key}>{c.kind==='status'?<span className={'status '+q.status}>{labels[q.status]}</span>:c.kind==='money'?currency(q.total_minor):String(q[c.key])}</td>)}<td><button className="quiet" onClick={()=>open(q.id)}>Abrir {q.id}</button></td></tr>)}
  </tbody></table>{!rows.length&&<p className="empty">No hay cotizaciones en esta página.</p>}</div>;
}
export function QuoteForm({busy,onCreate}:{busy:boolean;onCreate:(v:Create)=>Promise<void>}){
  const [draft,setDraft]=useState<Record<Key,string>>({id:'',qty:'',price_minor:''});
  const [error,setError]=useState('');
  async function submit(e:FormEvent){e.preventDefault();setError('');try{
    const data=Object.fromEntries(view.create.map(f=>[f.key,f.kind==='money'?cents(draft[f.key]):integer(draft[f.key])])) as Create;
    if(!Number.isSafeInteger(data.qty*data.price_minor))throw new Error('Total fuera del rango seguro.');
    await onCreate(data);setDraft({id:'',qty:'',price_minor:''});
  }catch(err){setError(err instanceof Error?err.message:'No se pudo guardar.');}}
  return <form className="form-grid" onSubmit={submit}>{view.create.map(f=><label key={f.key}>{f.label}<input required={f.required} inputMode={f.kind==='money'?'decimal':'numeric'} value={draft[f.key]} onChange={e=>setDraft({...draft,[f.key]:e.target.value})}/></label>)}<button disabled={busy} type="submit" className="primary">Crear cotización</button>{error&&<p role="alert" className="error">{error}</p>}</form>;
}
export function Descriptor({model}:{model:Model}){
  return <section><div className="section-heading"><div><h2>{model.id}</h2><p>Generación {model.generation} · Revisión {model.revision}</p></div><span className="status neutral">Solo diseño</span></div><p className="notice">Estos descriptores provienen del registro activo. La vista de diseño no escribe datos ni crea columnas.</p><div className="descriptor-grid">{model.fields.map(f=><div key={f.id} className="descriptor"><label>{f.id}{f.required?' *':''}{f.kind==='boolean'?<input type="checkbox" disabled/>:<input disabled placeholder={f.kind==='relation'?(f.target??'Relación no publicada'):f.kind==='money_minor'?'USD 0,00':f.kind==='integer'?'0':'Texto'}/>}</label><small>{f.kind} · descriptor únicamente</small></div>)}</div></section>;
}
