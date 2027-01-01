import {test,expect,type Page} from '@playwright/test';
import type {Quote,Role} from '../src/api';
const base='/api/v1/tenants/1/companies/1';
const quote=(id:number,status:Quote['status']='draft',revision=0):Quote=>({id,total_minor:1500,currency:'USD',status,revision});
async function fixture(page:Page,role:Role='seller',options:{delay?:boolean;unauthorized?:boolean;big?:boolean;metadataMissing?:boolean;stale?:boolean;approveFail?:boolean}={}){
  let quotes=[quote(101,role==='supervisor'?'pending':'draft',role==='supervisor'?1:0)];
  const creations:unknown[]=[], approvals:string[]=[], tokens:string[]=[];
  let approvalAttempts=0;
  const fulfill=(route:import('@playwright/test').Route,status:number,json:unknown)=>route.fulfill({status,json});
  await page.route('**/api/v1/**',async route=>{
    const req=route.request(),u=new URL(req.url()),p=u.pathname;
    tokens.push(req.headers()['authorization']);
    if(options.unauthorized)return fulfill(route,401,{});
    if(!p.startsWith(base+'/'))return fulfill(route,403,{});
    if(p===base+'/quotations'&&req.method()==='GET'){
      if(options.delay)await new Promise(r=>setTimeout(r,500));
      if(options.big)return fulfill(route,200,{items:[quote(9007199254740992)],next_after:null,role});
      const after=Number(u.searchParams.get('after')||0);
      if(after===0)return fulfill(route,200,{items:quotes,next_after:quotes.at(-1)?.id??null,role});
      return fulfill(route,200,{items:[quote(900)],next_after:null,role});
    }
    if(p===base+'/metadata/models')return fulfill(route,options.metadataMissing?404:200,{generation:1,revision:2,models:['sales.quotation','sales.order']});
    if(p===base+'/metadata/models/sales.quotation')return fulfill(route,200,{generation:1,revision:options.stale?3:2,id:'sales.quotation',fields:[{id:'customer_ref',kind:'text',required:true,target:null,storage:'descriptor_only'},{id:'sales.review.note',kind:'text',required:false,target:null,storage:'descriptor_only'},{id:'approved',kind:'boolean',required:true,target:null,storage:'descriptor_only'}]});
    if(p===base+'/quotation' || !p.startsWith(base+'/quotations'))return fulfill(route,404,{});
    if(p===base+'/quotations'&&req.method()==='POST'){
      const data=req.postDataJSON();creations.push(data);
      const newQuote={...quote(data.id),total_minor:data.qty*data.price_minor};quotes.push(newQuote);quotes.sort((a,b)=>a.id-b.id);
      return fulfill(route,201,newQuote);
    }
    const match=p.match(/\/quotations\/(\d+)(?:\/(submit|approve))?$/);
    if(!match)return fulfill(route,404,{});
    const q=quotes.find(q=>q.id===Number(match[1]));if(!q)return fulfill(route,404,{});
    if(match[2]==='submit'&&role==='seller'){
      if(req.postDataJSON().expected_revision!==q.revision)return fulfill(route,409,{});
      q.status='pending';q.revision++;return fulfill(route,200,q);
    }
    if(match[2]==='approve'&&role==='supervisor'){
      approvals.push(req.headers()['idempotency-key']);
      if(options.approveFail&&approvalAttempts++===0)return fulfill(route,503,{});
      q.status='approved';q.revision++;return fulfill(route,200,{id:501,quotation_id:q.id,total_minor:q.total_minor,currency:'USD'});
    }
    if(req.method()==='GET')return fulfill(route,200,q);
    return fulfill(route,403,{});
  });
  await page.goto('/tests/harness.html');
  await page.getByRole('button',{name:'Consultar empresa'}).click();
  return {creations,approvals,tokens};
}
test('seller creates precise cents and submits current revision',async({page})=>{
  const {creations,tokens}=await fixture(page);
  await expect(page.getByText('Contexto verificado por el servidor')).toBeVisible();
  await page.getByLabel('Identificador').fill('202');await page.getByLabel('Cantidad').fill('3');await page.getByLabel('Precio unitario (USD)').fill('12,35');
  await page.getByRole('button',{name:'Crear cotización'}).click();
  await expect(page.getByRole('heading',{name:'Cotización 202',exact:true})).toBeVisible();expect(creations).toEqual([{id:202,qty:3,price_minor:1235}]);expect(tokens.every(t=>t==='Bearer fixture-token-not-a-jwt')).toBeTruthy();
  await page.getByRole('button',{name:'Enviar a revisión'}).click();await expect(page.getByText('Cotización enviada a revisión.')).toBeVisible();await expect(page.getByRole('button',{name:'Aprobar cotización'})).toHaveCount(0);
});
test('viewer: pagination and exact search; no mutation controls',async({page})=>{
  await fixture(page,'viewer');await expect(page.getByRole('button',{name:'Abrir 101'})).toBeVisible();await expect(page.getByRole('button',{name:'Crear cotización'})).toHaveCount(0);
  await page.getByRole('button',{name:'Siguiente'}).click();await expect(page.getByRole('button',{name:'Abrir 900'})).toBeVisible();await page.getByRole('button',{name:'Anterior'}).click();
  await page.getByLabel('Buscar por ID').fill('101');await page.getByRole('button',{name:'Buscar',exact:true}).click();await expect(page.getByRole('heading',{name:'Cotización 101',exact:true})).toBeVisible();await expect(page.getByRole('button',{name:'Enviar a revisión'})).toHaveCount(0);
});
test('approval retains same idempotency key on retry',async({page})=>{
  const {approvals}=await fixture(page,'supervisor',{approveFail:true});await page.getByRole('button',{name:'Abrir 101'}).click();
  await page.getByRole('button',{name:'Aprobar cotización'}).click();await expect(page.getByRole('alert')).toContainText('no está disponible');
  await page.getByRole('button',{name:'Aprobar cotización'}).click();await expect(page.getByText('Pedido 501 creado.')).toBeVisible();expect(approvals.length).toBe(2);expect(approvals[0]).toBeTruthy();expect(approvals[0]).toBe(approvals[1]);
});
test('scope switch clears former data and rejects unrelated company',async({page})=>{
  await fixture(page);await expect(page.getByRole('button',{name:'Abrir 101'})).toBeVisible();
  await page.getByLabel('Empresa',{exact:true}).fill('2');await page.getByRole('button',{name:'Consultar empresa'}).click();await expect(page.getByRole('alert')).toContainText('Acceso denegado');await expect(page.getByRole('button',{name:'Abrir 101'})).toHaveCount(0);
});
test('late responses cannot overwrite next scope',async({page})=>{
  await fixture(page,'seller',{delay:true});await page.getByLabel('Empresa',{exact:true}).fill('2');await page.getByRole('button',{name:'Consultar empresa'}).click();await expect(page.getByRole('alert')).toContainText('Acceso denegado');
  await page.waitForTimeout(700);await expect(page.getByRole('button',{name:'Abrir 101'})).toHaveCount(0);
});
test('metadata extension renders disabled field, no persistence action',async({page})=>{
  await fixture(page);await page.getByRole('button',{name:'Metadatos',exact:true}).click();await page.getByRole('button',{name:'Cotización',exact:true}).click();await expect(page.getByLabel('sales.review.note')).toBeDisabled();await expect(page.getByText('Solo diseño')).toBeVisible();await expect(page.getByRole('button',{name:'Crear cotización'})).toHaveCount(0);
});
test('registry version mismatch fails closed',async({page})=>{
  await fixture(page,'viewer',{stale:true});await page.getByRole('button',{name:'Metadatos',exact:true}).click();await page.getByRole('button',{name:'Cotización',exact:true}).click();await expect(page.getByRole('alert')).toContainText('El registro cambió');await expect(page.getByLabel('sales.review.note')).toHaveCount(0);
});
test('401 removes current session and data',async({page})=>{await fixture(page,'seller',{unauthorized:true});await expect(page.getByRole('button',{name:'Iniciar sesión'})).toBeVisible();await expect(page.getByRole('alert')).toContainText('La sesión terminó');});
test('unsafe int64 payload is not silently rounded',async({page})=>{await fixture(page,'viewer',{big:true});await expect(page.getByRole('alert')).toContainText('rango seguro');await expect(page.getByRole('table')).toHaveCount(0);});
test('missing registry prevents rendering business form',async({page})=>{await fixture(page,'seller',{metadataMissing:true});await expect(page.getByRole('alert')).toContainText('No se encontró');await expect(page.getByRole('button',{name:'Crear cotización'})).toHaveCount(0);});
test('local sign out removes company data',async({page})=>{await fixture(page);await expect(page.getByRole('button',{name:'Abrir 101'})).toBeVisible();await page.getByRole('button',{name:'Cerrar sesión local'}).click();await expect(page.getByRole('button',{name:'Abrir 101'})).toHaveCount(0);});
test('mobile scope and table remain within viewport',async({page})=>{
  await page.setViewportSize({width:390,height:844});
  await fixture(page,'viewer');
  await expect(page.getByRole('heading',{name:'Registro de cotizaciones'})).toBeVisible();
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});
test('invalid monetary precision never sends write request',async({page})=>{
  const {creations}=await fixture(page);
  await page.getByLabel('Identificador').fill('222');
  await page.getByLabel('Cantidad').fill('3');
  await page.getByLabel('Precio unitario (USD)').fill('1.234');
  await page.getByRole('button',{name:'Crear cotización'}).click();
  await expect(page.getByRole('alert')).toContainText('hasta dos decimales');
  expect(creations).toEqual([]);
});
