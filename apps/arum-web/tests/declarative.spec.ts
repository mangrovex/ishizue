import {test,expect,type Page} from '@playwright/test';
const base='/api/v1/tenants/1/companies/1';
const model='operations.request';
async function lab(page:Page,role:'seller'|'viewer'|'supervisor',leak=false){
 const field=(label:string,kind:string,writable:boolean,required=true)=>({label,kind,writable,required,default:null,min:null,max:null});
 const fields:Record<string,unknown>={title:field('Asunto','text',role==='seller'),units:field('Unidades','integer',role==='seller'),confirmed:{...field('Confirmada','boolean',false),default:false}};
 if(role!=='viewer')fields.cost_minor=field('Costo en centavos USD','money_minor',role==='seller');
 const keys=Object.keys(fields);const descriptor={label:'Solicitudes operativas',create:role==='seller',edit:role==='seller',fields,form:keys,list:keys,actions:role==='supervisor'?{confirm:{label:'Confirmar solicitud'}}:{}};
 let row={id:11,revision:0,data:{title:'Solicitud inicial',units:2,confirmed:false,...(role!=='viewer'||leak?{cost_minor:1200}:{})}};
 let writes:unknown[]=[];
 await page.route('**/api/v1/**',async route=>{
  const req=route.request(),p=new URL(req.url()).pathname;
  if(p===base+'/quotations')return route.fulfill({json:{items:[],next_after:null,role}});
  if(p===base+'/metadata/models')return route.fulfill({json:{generation:1,revision:1,models:['sales.quotation']}});
  if(p===base+'/applications')return route.fulfill({json:{version:1,menus:[{label:'Solicitudes operativas',model}],models:{[model]:descriptor}}});
  const path=base+'/applications/'+model+'/records';
  if(p===path&&req.method()==='POST'){const b=req.postDataJSON();writes.push(b);row={id:b.id,revision:0,data:{...b.data,confirmed:false}};return route.fulfill({status:201,json:row});}
  if(p===path)return route.fulfill({json:{items:[row],next_after:null}});
  if(p===path+'/'+row.id&&req.method()==='GET')return route.fulfill({json:row});
  if(p===path+'/'+row.id+'/actions/confirm'){writes.push(req.postDataJSON());row={...row,revision:1,data:{...row.data,confirmed:true}};return route.fulfill({json:row});}
  return route.fulfill({status:404,json:{}});
 });
 await page.goto('/tests/harness.html');await page.getByRole('button',{name:'Consultar empresa'}).click();await page.getByRole('button',{name:'Aplicaciones',exact:true}).click();await page.getByRole('button',{name:'Solicitudes operativas',exact:true}).click();return writes;
}
test('dynamic menu and form submit only writable fields',async({page})=>{
 const writes=await lab(page,'seller');await page.getByLabel('ID del registro').fill('22');await page.getByLabel('Asunto').fill('Nueva');await page.getByLabel('Unidades').fill('3');await page.getByLabel('Costo en centavos USD').fill('1234');
 await page.getByRole('button',{name:'Crear registro'}).click();await expect(page.getByRole('heading',{name:'Registro 22',exact:true})).toBeVisible();
 expect(writes).toEqual([{id:22,data:{title:'Nueva',units:3,cost_minor:1234}}]);
});
test('viewer sees neither restricted field nor mutation controls',async({page})=>{
 await lab(page,'viewer');await page.getByRole('button',{name:'Abrir registro 11'}).click();await expect(page.getByRole('heading',{name:'Registro 11',exact:true})).toBeVisible();await expect(page.getByText('Costo en centavos USD')).toHaveCount(0);await expect(page.getByRole('button',{name:'Crear registro'})).toHaveCount(0);
});
test('supervisor declarative action sends revision only',async({page})=>{
 const writes=await lab(page,'supervisor');await page.getByRole('button',{name:'Abrir registro 11'}).click();await page.getByRole('button',{name:'Confirmar solicitud'}).click();await expect(page.getByText('Revisión 1')).toBeVisible();expect(writes).toEqual([{expected_revision:0}]);
});
test('client fails closed if server sends unlisted confidential field',async({page})=>{
 await lab(page,'viewer',true);await expect(page.getByRole('alert')).toContainText('Respuesta incompatible');await expect(page.getByText('Solicitud inicial')).toHaveCount(0);
});
