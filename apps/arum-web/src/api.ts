export type Scope={tenant:number;company:number};
export type Role='seller'|'supervisor'|'viewer';
export type Status='draft'|'pending'|'approved';
export type Quote={id:number;total_minor:number;revision:number;currency:'USD';status:Status};
export type Page={items:Quote[];next_after:number|null;role:Role};
export type CreateOpportunity = {
  id: number;
  title: string;
  customer_id: number;
  product_id: number;
  quantity: number;
  unit_price_minor: number;
};
export type Opportunity = CreateOpportunity & { revision: 0 | 1; quotation_id: number | null };
export type FieldKind='text'|'integer'|'boolean'|'money_minor'|'relation';
export type Field={id:string;kind:FieldKind;required:boolean;target:string|null;storage:'descriptor_only'};
export type Registry={generation:number;revision:number;models:string[]};
export type Model={generation:number;revision:number;id:string;fields:Field[]};
export type Create={id:number;qty:number;price_minor:number};
function parseOpportunity(value: unknown): Opportunity {
  const item = object(value);
  valid(positive(item.id) && typeof item.title === 'string' &&
    item.title.length > 0 && Array.from(item.title).length <= 160 &&
    positive(item.customer_id) && positive(item.product_id) &&
    positive(item.quantity) && positive(item.unit_price_minor) &&
    Number.isSafeInteger(item.quantity * item.unit_price_minor) &&
    ((item.revision === 0 && item.quotation_id === null) ||
      (item.revision === 1 && positive(item.quotation_id))));
  return item as Opportunity;
}

export class ApiError extends Error {
  constructor(public status:number){super(({401:'La sesión no es válida. Inicia sesión nuevamente.',403:'Acceso denegado para esta empresa u operación.',404:'No se encontró el recurso solicitado.',409:'Conflicto de estado, revisión o identificador. Actualiza los datos.',422:'Los datos no cumplen las reglas del servicio.',503:'El servicio no está disponible.'} as Record<number,string>)[status]??'No se pudo completar la solicitud.');}
}
export const positive=(v:unknown):v is number=>typeof v==='number'&&Number.isSafeInteger(v)&&v>0;
const nonnegative=(v:unknown):v is number=>typeof v==='number'&&Number.isSafeInteger(v)&&v>=0;
function object(v:unknown):Record<string,unknown>{if(!v||typeof v!=='object'||Array.isArray(v))throw new Error('Respuesta incompatible con el contrato.');return v as Record<string,unknown>;}
function valid(ok:unknown):asserts ok {if(!ok)throw new Error('Respuesta incompatible o entero fuera del rango seguro.');}
const name=(v:unknown):v is string=>typeof v==='string'&&v.length<=128&&/^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$/.test(v);
export function parseQuote(v:unknown):Quote{
  const q=object(v);valid(positive(q.id)&&positive(q.total_minor)&&nonnegative(q.revision)&&q.currency==='USD'&&['draft','pending','approved'].includes(String(q.status)));return q as Quote;
}
export function parsePage(v:unknown):Page{
  const p=object(v);valid(Array.isArray(p.items)&&p.items.length<=100&&(p.next_after===null||positive(p.next_after))&&['seller','supervisor','viewer'].includes(String(p.role)));
  const items=p.items.map(parseQuote);valid(items.every((q,i)=>i===0||q.id>items[i-1].id));valid(p.next_after===null||items.at(-1)?.id===p.next_after);
  return {items,next_after:p.next_after as number|null,role:p.role as Role};
}
export function parseRegistry(v:unknown):Registry{
  const r=object(v);valid(positive(r.generation)&&positive(r.revision)&&Array.isArray(r.models)&&r.models.length<=2&&r.models.every(m=>m==='sales.quotation'||m==='sales.order'));
  return r as Registry;
}
export function parseModel(v:unknown):Model{
  const m=object(v);valid(positive(m.generation)&&positive(m.revision)&&name(m.id)&&Array.isArray(m.fields)&&m.fields.length<=512);
  const fields=m.fields.map(f=>{const d=object(f);valid(name(d.id)&&['text','integer','boolean','money_minor','relation'].includes(String(d.kind))&&typeof d.required==='boolean'&&(d.target===null||name(d.target))&&d.storage==='descriptor_only');return d as Field;});
  valid(new Set(fields.map(f=>f.id)).size===fields.length);return {generation:m.generation,revision:m.revision,id:m.id,fields};
}
export class Api {
  constructor(private token:string){}
  private base(s:Scope){valid(positive(s.tenant)&&positive(s.company));return '/api/v1/tenants/'+s.tenant+'/companies/'+s.company;}
  private async request(path:string,method='GET',body?:unknown,signal?:AbortSignal,key?:string):Promise<unknown>{
    // Relative, internally constructed API paths only. Never follow redirects with credentials.
    if(!path.startsWith('/api/v1/'))throw new Error('Ruta no permitida.');
    const headers:Record<string,string>={Authorization:'Bearer '+this.token,Accept:'application/json'};
    if(body!==undefined)headers['Content-Type']='application/json';
    if(key)headers['Idempotency-Key']=key;
    const r=await fetch(path,{method,headers,body:body===undefined?undefined:JSON.stringify(body),signal,cache:'no-store',credentials:'omit',redirect:'error',referrerPolicy:'no-referrer'});
    if(!r.ok)throw new ApiError(r.status);
    return r.json();
  }
  async opportunities(scope: Scope, after: number, signal: AbortSignal) {
    valid(nonnegative(after));
    const path = this.base(scope) + '/crm/opportunities?after=' + after + '&limit=25';
    const page = object(await this.request(path, 'GET', undefined, signal));
    valid(Array.isArray(page.items) && page.items.length <= 25);
    const items = page.items.map(parseOpportunity);
    valid(items.every((item, i) => item.id > after && (i === 0 || item.id > items[i - 1].id)));
    const cursor = page.next_after;
    valid(cursor === null || (positive(cursor) && cursor === items.at(-1)?.id));
    return {items, next_after: cursor};
  }

  async createOpportunity(scope: Scope, input: CreateOpportunity, signal: AbortSignal) {
    const path = this.base(scope) + '/crm/opportunities';
    const item = parseOpportunity(await this.request(path, 'POST', input, signal));
    valid(item.id === input.id && item.revision === 0);
    return item;
  }

  async convertOpportunity(scope: Scope, item: Opportunity, quotationId: number, signal: AbortSignal) {
    valid(positive(item.id) && positive(quotationId) && item.quotation_id === null);
    const path = this.base(scope) + '/crm/opportunities/' + item.id + '/quotation';
    const result = parseOpportunity(await this.request(path, 'POST', {
      quotation_id: quotationId, expected_revision: item.revision,
    }, signal));
    valid(result.id === item.id && result.quotation_id === quotationId && result.revision === 1);
    return result;
  }

  async workflows(s:Scope,signal?:AbortSignal){return parseWorkflowCatalog(await this.request(this.base(s)+'/workflows','GET',undefined,signal));}
  private flowPath(s:Scope,model:string){valid(safeKey(model));return this.base(s)+'/workflows/'+encodeURIComponent(model);}
  async workflowTasks(s:Scope,model:string,after:number,signal?:AbortSignal,overdueOnly=false){
    valid(nonnegative(after));
    const params = new URLSearchParams({after: String(after), limit: '25'});
    if (overdueOnly) params.set('overdue_only', 'true');
    const r=object(await this.request(this.flowPath(s,model)+'/tasks?'+params,'GET',undefined,signal));
    valid(Array.isArray(r.items)&&r.items.length<=100&&(r.next_after===null||positive(r.next_after)));
    const items=r.items.map(v=>parseWorkflow(v,model));valid(items.every((v,i)=>v.id>after&&(i===0||v.id>items[i-1].id)&&(!overdueOnly||v.overdue)));
    valid(r.next_after===null||(positive(r.next_after)&&r.next_after>after&&r.next_after>=(items.at(-1)?.id??0)));
    return {items,next_after:r.next_after as number|null};
  }
  async workflowRead(s:Scope,model:string,id:number,signal?:AbortSignal){valid(positive(id));const r=parseWorkflow(await this.request(this.flowPath(s,model)+'/instances/'+id,'GET',undefined,signal),model);valid(r.id===id);return r;}
  async workflowStart(s:Scope,model:string,id:number,revision:number,signal?:AbortSignal){valid(positive(id)&&nonnegative(revision));const r=parseWorkflow(await this.request(this.flowPath(s,model)+'/instances/'+id,'POST',{expected_revision:revision},signal),model);valid(r.id===id);return r;}
  async workflowStep(s:Scope,r:WorkflowInstance,key:string,signal?:AbortSignal){valid(safeKey(key)&&r.actions.some(a=>a.id===key));const x=parseWorkflow(await this.request(this.flowPath(s,r.model)+'/instances/'+r.id+'/transitions/'+encodeURIComponent(key),'POST',{expected_revision:r.revision},signal),r.model);valid(x.id===r.id);return x;}
  async catalog(s:Scope,signal?:AbortSignal){return parseCatalog(await this.request(this.base(s)+'/applications','GET',undefined,signal));}
  private dynamicPath(s:Scope,model:string){valid(safeKey(model));return this.base(s)+'/applications/'+encodeURIComponent(model)+'/records';}
  async dynamicPage(s:Scope,model:string,m:DynamicModel,after:number,signal?:AbortSignal):Promise<DynamicPage>{
    valid(nonnegative(after));const r=object(await this.request(this.dynamicPath(s,model)+'?after='+after+'&limit=25','GET',undefined,signal));
    valid(Array.isArray(r.items)&&r.items.length<=100&&(r.next_after===null||positive(r.next_after)));
    const items=r.items.map(v=>parseDynamic(v,m));valid(items.every((v,i)=>v.id>after&&(i===0||v.id>items[i-1].id))&&(r.next_after===null||items.at(-1)?.id===r.next_after));
    return {items,next_after:r.next_after as number|null};
  }
  async dynamicRead(s:Scope,model:string,m:DynamicModel,id:number,signal?:AbortSignal){valid(positive(id));const r=parseDynamic(await this.request(this.dynamicPath(s,model)+'/'+id,'GET',undefined,signal),m);valid(r.id===id);return r;}
  async dynamicCreate(s:Scope,model:string,m:DynamicModel,id:number,data:DynamicData,signal?:AbortSignal){valid(positive(id));const r=parseDynamic(await this.request(this.dynamicPath(s,model),'POST',{id,data},signal),m);valid(r.id===id);return r;}
  async dynamicEdit(s:Scope,model:string,m:DynamicModel,r:DynamicRecord,data:DynamicData,signal?:AbortSignal){const x=parseDynamic(await this.request(this.dynamicPath(s,model)+'/'+r.id,'PATCH',{expected_revision:r.revision,data},signal),m);valid(x.id===r.id);return x;}
  async dynamicAction(s:Scope,model:string,m:DynamicModel,r:DynamicRecord,action:string,signal?:AbortSignal){valid(safeKey(action)&&Object.hasOwn(m.actions,action));const x=parseDynamic(await this.request(this.dynamicPath(s,model)+'/'+r.id+'/actions/'+encodeURIComponent(action),'POST',{expected_revision:r.revision},signal),m);valid(x.id===r.id);return x;}
  async page(s:Scope,after=0,signal?:AbortSignal){return parsePage(await this.request(this.base(s)+'/quotations?after='+after+'&limit=25','GET',undefined,signal));}
  async read(s:Scope,id:number,signal?:AbortSignal){valid(positive(id));const q=parseQuote(await this.request(this.base(s)+'/quotations/'+id,'GET',undefined,signal));valid(q.id===id);return q;}
  async registry(s:Scope,signal?:AbortSignal){return parseRegistry(await this.request(this.base(s)+'/metadata/models','GET',undefined,signal));}
  async model(s:Scope,id:string,signal?:AbortSignal){valid(id==='sales.quotation'||id==='sales.order');const m=parseModel(await this.request(this.base(s)+'/metadata/models/'+encodeURIComponent(id),'GET',undefined,signal));valid(m.id===id);return m;}
  async create(s:Scope,data:Create,signal?:AbortSignal){valid(positive(data.id)&&positive(data.qty)&&positive(data.price_minor)&&Number.isSafeInteger(data.qty*data.price_minor));const q=parseQuote(await this.request(this.base(s)+'/quotations','POST',data,signal));valid(q.id===data.id);return q;}
  async submit(s:Scope,q:Quote,signal?:AbortSignal){const r=parseQuote(await this.request(this.base(s)+'/quotations/'+q.id+'/submit','POST',{expected_revision:q.revision},signal));valid(r.id===q.id);return r;}
  async approve(s:Scope,q:Quote,key:string,signal?:AbortSignal){const o=object(await this.request(this.base(s)+'/quotations/'+q.id+'/approve','POST',{expected_revision:q.revision},signal,key));valid(positive(o.id)&&o.quotation_id===q.id&&positive(o.total_minor)&&o.currency==='USD');return o.id;}
}
export function integer(text:string){if(!/^\d{1,16}$/.test(text))throw new Error('Ingresa un entero positivo.');const n=Number(text);if(!positive(n))throw new Error('Entero fuera del rango permitido.');return n;}
export function cents(text:string){if(!/^\d{1,14}(?:[.,]\d{1,2})?$/.test(text))throw new Error('Ingresa un precio positivo con hasta dos decimales.');const [whole,fraction='']=text.replace(',','.').split('.');const n=BigInt(whole)*100n+BigInt(fraction.padEnd(2,'0'));if(n<=0n||n>BigInt(Number.MAX_SAFE_INTEGER))throw new Error('Precio fuera del rango permitido.');return Number(n);}
export function currency(minor:number){const n=BigInt(minor);return '$'+(n/100n).toLocaleString('en-US')+'.'+String(n%100n).padStart(2,'0');}

export type DynamicValue=string|number|boolean;
export type DynamicData=Record<string,DynamicValue>;
export type DynamicField={label:string;kind:'text'|'integer'|'boolean'|'money_minor';required:boolean;writable:boolean;default:DynamicValue|null;min:number|null;max:number|null};
export type DynamicModel={label:string;create:boolean;edit:boolean;fields:Record<string,DynamicField>;form:string[];list:string[];actions:Record<string,{label:string}>};
export type AppCatalog={version:1;models:Record<string,DynamicModel>;menus:{label:string;model:string}[]};
export type DynamicRecord={id:number;revision:number;data:DynamicData};
export type DynamicPage={items:DynamicRecord[];next_after:number|null};
const safeValue=(v:unknown):v is DynamicValue=>typeof v==='boolean'||(typeof v==='string'&&v.length<=512)||(typeof v==='number'&&Number.isSafeInteger(v));
const safeKey=(v:unknown):v is string=>typeof v==='string'&&v.length<=64&&/^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$/.test(v)&&!['constructor','prototype','__proto__'].includes(v);
function entries(v:unknown,max:number){const e=Object.entries(object(v));valid(e.length<=max&&e.every(([k])=>safeKey(k)));return e;}
const textLabel=(v:unknown):v is string=>typeof v==='string'&&v.length>0&&v.length<=120;
export function parseCatalog(v:unknown):AppCatalog{
 const c=object(v);valid(c.version===1&&Array.isArray(c.menus)&&c.menus.length<=32);
 const models=Object.fromEntries(entries(c.models,16).map(([key,val])=>{
  const m=object(val);valid(textLabel(m.label)&&typeof m.create==='boolean'&&typeof m.edit==='boolean');
  const fields=Object.fromEntries(entries(m.fields,32).map(([k,val])=>{const f=object(val);valid(textLabel(f.label)&&['text','integer','boolean','money_minor'].includes(String(f.kind))&&typeof f.required==='boolean'&&typeof f.writable==='boolean'&&(f.default===null||safeValue(f.default))&&(f.min===null||(typeof f.min==='number'&&Number.isSafeInteger(f.min)))&&(f.max===null||(typeof f.max==='number'&&Number.isSafeInteger(f.max))));return [k,f as DynamicField];}));
  const actions=Object.fromEntries(entries(m.actions,16).map(([k,val])=>{const a=object(val);valid(textLabel(a.label));return [k,{label:a.label}];}));
  const cols=(v:unknown):string[]=>{valid(Array.isArray(v)&&v.length<=32&&v.every(k=>safeKey(k)&&Object.hasOwn(fields,k))&&new Set(v).size===v.length);return v;};
  return [key,{label:m.label,create:m.create,edit:m.edit,fields,form:cols(m.form),list:cols(m.list),actions}];
 }));
 const menus=c.menus.map(v=>{const m=object(v);valid(textLabel(m.label)&&safeKey(m.model)&&Object.hasOwn(models,m.model));return {label:m.label,model:m.model};});
 return {version:1,models,menus};
}
export function parseDynamic(v:unknown,m:DynamicModel):DynamicRecord{
 const r=object(v);valid(positive(r.id)&&nonnegative(r.revision));
 const data=Object.fromEntries(entries(r.data,32).map(([k,v])=>{valid(Object.hasOwn(m.fields,k)&&safeValue(v));const f=m.fields[k];valid(f.kind==='text'?typeof v==='string':f.kind==='boolean'?typeof v==='boolean':typeof v==='number'&&Number.isSafeInteger(v));return [k,v];}));
 return {id:r.id,revision:r.revision,data};
}

export type WorkflowOption={id:string;label:string};
export type WorkflowDescriptor={model:string;label:string;can_start:boolean;states:{id:string;label:string;terminal:boolean}[];edges:{from:string;to:string;label:string}[]};
export type WorkflowInstance={model:string;id:number;state:string;label:string;revision:number;record_revision:number;task_role:'seller'|'supervisor'|null;due_epoch:number|null;overdue:boolean;actions:WorkflowOption[]};
export function parseWorkflowCatalog(v:unknown):WorkflowDescriptor[]{
 const o=object(v);valid(Array.isArray(o.items)&&o.items.length<=16);
 return o.items.map(v=>{const d=object(v);valid(safeKey(d.model)&&textLabel(d.label)&&typeof d.can_start==='boolean'&&Array.isArray(d.states)&&d.states.length<=24&&Array.isArray(d.edges)&&d.edges.length<=48);
 const states=d.states.map(s=>{const x=object(s);valid(safeKey(x.id)&&textLabel(x.label)&&typeof x.terminal==='boolean');return {id:x.id,label:x.label,terminal:x.terminal};});
 const edges=d.edges.map(e=>{const x=object(e);valid(safeKey(x.from)&&safeKey(x.to)&&textLabel(x.label)&&states.some(s=>s.id===x.from)&&states.some(s=>s.id===x.to));return {from:x.from,to:x.to,label:x.label};});
 return {model:d.model,label:d.label,can_start:d.can_start,states,edges};
 });
}
export function parseWorkflow(v:unknown,model:string):WorkflowInstance{
 const x=object(v);valid(x.model===model&&positive(x.id)&&safeKey(x.state)&&textLabel(x.label)&&nonnegative(x.revision)&&positive(x.record_revision)&&(x.task_role===null||x.task_role==='seller'||x.task_role==='supervisor')&&(x.due_epoch===null||positive(x.due_epoch))&&typeof x.overdue==='boolean'&&Array.isArray(x.actions)&&x.actions.length<=48);
 const actions=x.actions.map(a=>{const d=object(a);valid(safeKey(d.id)&&textLabel(d.label));return {id:d.id,label:d.label};});return {...x,actions} as WorkflowInstance;
}
