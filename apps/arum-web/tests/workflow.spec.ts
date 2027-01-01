import {test,expect,type Page} from '@playwright/test';
const base='/api/v1/tenants/1/companies/1',model='operations.request';
async function lab(page:Page,role:'seller'|'supervisor'|'viewer',mode:'review'|'approval'|'overdue'='review'){
 const states=[{id:'review',label:'Revisión inicial',terminal:false},{id:'approval',label:'Segunda aprobación',terminal:false},{id:'approved',label:'Aprobada',terminal:true}];
 const edges=[{from:'review',to:'approval',label:'Validar revisión'},{from:'approval',to:'approved',label:'Aprobar solicitud'}];
 let instance={model,id:42,state:mode==='review'?'review':'approval',label:mode==='review'?'Revisión inicial':'Segunda aprobación',revision:mode==='review'?0:1,record_revision:mode==='review'?1:2,task_role:'supervisor' as string|null,due_epoch:2000000000 as number|null,overdue:mode==='overdue',actions:role==='supervisor'&&mode==='review'?[{id:'review_ok',label:'Validar revisión'}]:role==='supervisor'&&mode==='overdue'?[{id:'escalate',label:'Escalar por plazo vencido'}]:[] as {id:string;label:string}[]};
 const writes:unknown[]=[];let started=role!=='seller';
 await page.route('**/api/v1/**',async route=>{
   const req=route.request(),url=new URL(req.url()),p=url.pathname;
   if(p===base+'/quotations')return route.fulfill({json:{items:[],next_after:null,role}});
   if(p===base+'/metadata/models')return route.fulfill({json:{generation:1,revision:1,models:['sales.quotation']}});
   if(p===base+'/workflows')return route.fulfill({json:{items:[{model,label:'Aprobación operativa',can_start:role==='seller',states,edges}]}});
   const path=base+'/workflows/'+model;
   if(p===path+'/tasks')return route.fulfill({json:{items:role==='supervisor'&&started&&(url.searchParams.get('overdue_only')!=='true'||instance.overdue)?[instance]:[],next_after:null}});
   if(p===base+'/applications')return route.fulfill({json:{version:1,menus:[],models:{[model]:{
    label:'Solicitud operativa',create:false,edit:false,fields:{title:{label:'Asunto',kind:'text',required:true,writable:false,default:null,min:null,max:null}},
    form:['title'],list:['title'],actions:{}
   }}}});
   if(p===base+'/applications/'+model+'/records/42')return route.fulfill({json:{id:42,revision:instance.record_revision,data:{title:'Solicitud visible'}}});
   if(p===path+'/instances/42'&&req.method()==='POST'){writes.push(req.postDataJSON());started=true;return route.fulfill({status:201,json:instance});}
   if(p===path+'/instances/42')return route.fulfill({json:instance});
   if(p===path+'/instances/42/transitions/review_ok'){writes.push(req.postDataJSON());instance={...instance,state:'approval',label:'Segunda aprobación',revision:1,record_revision:2,actions:[]};return route.fulfill({json:instance});}
   if(p===path+'/instances/42/transitions/escalate'){writes.push(req.postDataJSON());instance={...instance,state:'approval',label:'Aprobación escalada',revision:2,record_revision:3,overdue:false,actions:[]};return route.fulfill({json:instance});}
   return route.fulfill({status:404,json:{}});
 });
 await page.goto('/tests/harness.html');await page.getByRole('button',{name:'Consultar empresa'}).click();await page.getByRole('button',{name:'Procesos',exact:true}).click();await page.getByRole('button',{name:'Aprobación operativa'}).click();return writes;
}
test('seller starts a workflow with record revision',async({page})=>{
 const writes=await lab(page,'seller');await page.getByLabel('ID del proceso (registro)').fill('42');await page.getByRole('button',{name:'Iniciar proceso'}).click();await expect(page.getByRole('heading',{name:'Proceso 42'})).toBeVisible();expect(writes).toEqual([{expected_revision:0}]);
});
test('reviewer submits revision and second approval is not offered',async({page})=>{
 const writes=await lab(page,'supervisor');await page.getByRole('button',{name:'Abrir tarea 42'}).click();await page.getByRole('button',{name:'Validar revisión'}).click();await expect(page.getByText('Revisión del flujo 1 · Registro 2')).toBeVisible();await expect(page.getByRole('button',{name:'Aprobar solicitud'})).toHaveCount(0);expect(writes).toEqual([{expected_revision:0}]);
});
test('overdue task shows escalation offered by server',async({page})=>{
 const writes=await lab(page,'supervisor','overdue');await page.getByRole('button',{name:'Abrir tarea 42'}).click();await expect(page.getByText(/Plazo vencido ·/)).toBeVisible();await page.getByRole('button',{name:'Escalar por plazo vencido'}).click();await expect(page.getByText('Revisión del flujo 2 · Registro 3')).toBeVisible();expect(writes).toEqual([{expected_revision:1}]);
});
test('viewer does not receive start or role tasks',async({page})=>{
 await lab(page,'viewer');await expect(page.getByText('No hay tareas para tu rol.')).toBeVisible();await expect(page.getByRole('button',{name:'Iniciar proceso'})).toHaveCount(0);
});

test('inbox requests overdue filtering and opens projected source fields',async({page})=>{
 await lab(page,'supervisor');
 const task=page.getByRole('button',{name:'Abrir tarea 42'});
 await expect(task).toBeVisible();
 const filter=page.getByRole('checkbox',{name:'Solo vencidas'});
 const filtered=page.waitForRequest(request=>new URL(request.url()).searchParams.get('overdue_only')==='true');
 await filter.check();
 await filtered;
 await expect(page.getByText('No hay tareas vencidas para tu rol.')).toBeVisible();
 await filter.uncheck();
 await task.click();
 await page.getByRole('button',{name:'Ver registro original'}).click();
 await expect(page.getByRole('region',{name:'Registro original'})).toContainText('Solicitud visible');
 await expect(page.getByRole('region',{name:'Registro original'})).toContainText('Asunto');
});

test('a stale task clears approval controls',async({page})=>{
 await lab(page,'supervisor');
 await page.route('**/transitions/review_ok',route=>route.fulfill({status:409,json:{}}));
 await page.getByRole('button',{name:'Abrir tarea 42'}).click();
 await page.getByRole('button',{name:'Validar revisión'}).click();
 await expect(page.getByRole('alert')).toContainText('Conflicto');
 await expect(page.getByRole('button',{name:'Validar revisión'})).toHaveCount(0);
});
