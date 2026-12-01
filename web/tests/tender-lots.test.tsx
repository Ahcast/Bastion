import { after, test } from 'node:test';
import assert from 'node:assert/strict';
import { Window } from 'happy-dom';
import { ApiClient } from '../src/api.js';
import { CoreContext } from '../src/ui.js';
import { NavigationGuardProvider, useUnsavedChanges } from '../src/navigationGuard.js';
import TenderEconomicPreview from '../src/components/TenderEconomicPreview.js';
import TenderLots from '../src/components/TenderLots.js';
import TenderPriceColumns, { legacyPriceColumns } from '../src/components/TenderPriceColumns.js';
import TenderPdfOrder from '../src/components/TenderPdfOrder.js';
import Licitaciones from '../src/pages/Licitaciones.js';
import type { Access } from '../src/types.js';
import type { Expedient } from '../src/tenders.js';

const window = new Window();
for (const name of ['document', 'HTMLElement', 'HTMLInputElement', 'HTMLTextAreaElement', 'Event', 'MouseEvent', 'navigator'] as const) Object.defineProperty(globalThis, name, { configurable:true, value:window[name] });
Object.assign(globalThis, { window, IS_REACT_ACT_ENVIRONMENT:true });
const { act } = await import('react'); const { createRoot } = await import('react-dom/client');

test('economic preview saves drafts first and requests only economic PDF with the new version', async () => {
  let version = 1;
  const writes: RequestInit[] = [];
  const api = new ApiClient('https://example.test', async (url, init = {}) => {
    writes.push(init);
    throw new Error(`Unexpected fetch: ${url}`);
  });
  function Draft() { useUnsavedChanges(true, false, async () => { version = 2; return true; }); return null; }
  const open = window.open;
  const target = { closed:false, opener:{} as unknown, document:{title:'',body:{textContent:''}}, location:{href:'about:blank',replace(value:string){this.href=value;}}, close(){this.closed=true;} };
  window.open = (() => target) as unknown as typeof window.open;
  const container = document.createElement('div'); document.body.append(container); const root = createRoot(container);
  try {
    await act(async () => root.render(<NavigationGuardProvider><CoreContext.Provider value={{api, access, notify:()=>{}}}><Draft /><TenderEconomicPreview latest={() => ({...record,version})} /></CoreContext.Provider></NavigationGuardProvider>));
    await act(async () => container.querySelector('button')!.click());
    assert.equal(writes.length, 0);
    assert.equal(target.opener, null);
    assert.equal(target.location.href, 'https://example.test/api/v1/licitaciones/7/oferta-economica/preview/vista?version=2');
  } finally { window.open = open; await act(async () => root.unmount()); container.remove(); }
});
after(() => window.happyDOM.abort());
const access: Access = { is_system_administrator:true, modules:[], permissions:[] };
const record: Expedient = { id: 7, name:'', version:1, state:'borrador', forms:[], variables:[{key:'lotes', label:'Lotes', kind:'integer', value:'2'}, {key:'stylo', label:'Estilo', kind:'text', value:'bid'}] };
const item = {descripcion:'Equipo', pais_origen:'China', fecha_entrega:'30 días', cantidad:'2.5', unidad:'und', transporte:'10.00', precio_unitario:'100.00'};

test('column order saves with its version, survives reopening and applies to every lot without moving item values', async () => {
  let current: Expedient = { ...record, price_columns: [{ key: 'custom_marca', label: 'Marca', visible: true }, ...legacyPriceColumns('bid')] };
  const writes: RequestInit[] = [];
  const api = new ApiClient('https://example.test', async (url, init = {}) => {
    const path = new URL(String(url)).pathname;
    if (init.method === 'PUT') {
      assert.ok(path.endsWith('/columnas-precios'));
      assert.equal(new Headers(init.headers).get('If-Match'), '"1"');
      writes.push(init);
      current = { ...current, version: 2, price_columns: JSON.parse(String(init.body)).columns };
      return Response.json(current);
    }
    return Response.json({ numero: Number(path.split('/').at(-1)), items: [{ ...item, extras: { custom_marca: 'Acme' } }], total: '297.50', version: current.version });
  });
  const container = document.createElement('div'); document.body.append(container); let root = createRoot(container);
  const render = async () => act(async () => root.render(<NavigationGuardProvider><CoreContext.Provider value={{ api, access, notify: () => {} }}><TenderLots record={current} latest={() => current} editable saved={value => { current = value; }} /></CoreContext.Provider></NavigationGuardProvider>));
  const headings = () => [...container.querySelectorAll('thead th')].map(th => th.textContent);
  const move = async (name: string) => act(async () => container.querySelector<HTMLButtonElement>(`button[aria-label="${name}"]`)!.click());
  try {
    await render();
    assert.equal(container.querySelector<HTMLButtonElement>('button[aria-label="Subir columna Marca"]')!.disabled, true);
    await move('Bajar columna Marca');
    assert.deepEqual(headings().slice(0, 3), ['Ítem', 'Marca', 'Descripción']);
    await move('Subir columna Marca');
    assert.deepEqual(headings().slice(0, 3), ['Marca', 'Ítem', 'Descripción']);
    // Hidden columns also keep their position when they become visible again.
    const checkbox = [...container.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')].find(input => input.parentElement?.textContent === 'Marca')!;
    await act(async () => checkbox.click());
    assert.equal(headings()[0], 'Ítem');
    await act(async () => checkbox.click());
    assert.equal(headings()[0], 'Marca');
    await move('Bajar columna Marca');
    await act(async () => [...container.querySelectorAll('button')].find(button => button.textContent === 'Guardar columnas del expediente')!.click());
    assert.equal(writes.length, 1);
    assert.deepEqual(current.price_columns!.slice(0, 3).map(c => c.key), ['numero', 'custom_marca', 'descripcion']);
    await act(async () => root.unmount()); root = createRoot(container); await render();
    assert.deepEqual(headings().slice(0, 3), ['Ítem', 'Marca', 'Descripción']);
    const lot = container.querySelector('select')!;
    await act(async () => { lot.value = '2'; lot.dispatchEvent(new Event('change', { bubbles: true })); });
    assert.deepEqual(headings().slice(0, 3), ['Ítem', 'Marca', 'Descripción']);
    assert.equal(container.querySelector<HTMLTextAreaElement>('textarea[aria-label="Marca del ítem 1"]')!.value, 'Acme');
    assert.equal(container.querySelector<HTMLTextAreaElement>('.quote-item-description textarea')!.value, item.descripcion);
    assert.equal(writes.length, 1, 'Reordering must not write lot items');
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('column movement is bounded and unavailable without edit access or during saving', async () => {
  const container = document.createElement('div'); document.body.append(container); const root = createRoot(container);
  let changes = 0;
  try {
    for (const [editable, busy] of [[true, false], [false, false], [true, true]]) {
      await act(async () => root.render(<TenderPriceColumns columns={legacyPriceColumns('bid')} editable={editable!} busy={busy!} dirty={false} change={() => { changes++; }} save={async () => true} />));
      const first = container.querySelector<HTMLButtonElement>('button[aria-label="Subir columna Ítem"]')!;
      const last = container.querySelector<HTMLButtonElement>('button[aria-label="Bajar columna Total por ítem"]')!;
      assert.ok(first.disabled && last.disabled);
      await act(async () => { first.click(); last.click(); });
      if (!editable || busy) {
        assert.ok(container.querySelector('fieldset')!.disabled);
        await act(async () => container.querySelector<HTMLButtonElement>('button[aria-label="Bajar columna Ítem"]')!.click());
      }
    }
    assert.equal(changes, 0);
  } finally { await act(async () => root.unmount()); container.remove(); }
});

test('incomplete economic items save and reopen with their empty fields intact', async () => {
  let stored: unknown[] = [];
  const writes: RequestInit[] = [];
  const api = new ApiClient('https://example.test', async (_url, init = {}) => {
    if (init.method === 'PUT') { writes.push(init); stored = JSON.parse(String(init.body)).items; return Response.json({...record,version:2}); }
    return Response.json({numero:1,items:stored,total:'0.00',version:1});
  });
  const container=document.createElement('div');document.body.append(container);let root=createRoot(container);
  const render = async () => act(async()=>root.render(<NavigationGuardProvider><CoreContext.Provider value={{api,access,notify:()=>{}}}><TenderLots record={record} editable saved={()=>{}} /></CoreContext.Provider></NavigationGuardProvider>));
  try {
    await render();
    await act(async()=>container.querySelector<HTMLButtonElement>('form .actions button[type=button]')!.click());
    assert.equal(container.querySelectorAll('tbody [required]').length,0);
    await act(async()=>container.querySelector('form')!.dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));
    assert.equal(writes.length,1);
    assert.deepEqual(stored,[{descripcion:'',pais_origen:'',fecha_entrega:'',cantidad:'',unidad:'',transporte:'0.00',precio_unitario:''}]);
    await act(async()=>root.unmount()); root=createRoot(container); await render();
    assert.equal(container.querySelectorAll('tbody tr').length,1);
    assert.equal(container.querySelector<HTMLTextAreaElement>('tbody textarea')!.value,'');
    assert.ok(container.textContent?.includes('Total provisional'));
  } finally {await act(async()=>root.unmount());container.remove();}
});

test('custom columns belong to the expediente and retain item values when hidden', async () => {
  let current = record;
  const writes: {path:string; body:Record<string,unknown>}[] = [];
  const api = new ApiClient('https://example.test', async (url, init = {}) => {
    const path = new URL(String(url)).pathname;
    if (init.method === 'PUT') {
      const body = JSON.parse(String(init.body));
      writes.push({path, body});
      current = {...current, version: current.version + 1, ...(path.endsWith('columnas-precios') ? {price_columns:body.columns} : {})};
      return Response.json(current);
    }
    return Response.json({numero:Number(path.split('/').at(-1)),items:[{...item,descripcion:'Equipo\nAccesorios',extras:{custom_deleted:'Obsoleto'}}],total:'297.50',version:current.version});
  });
  const container = document.createElement('div'); document.body.append(container); const root = createRoot(container);
  const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value')!.set!;
  try {
    await act(async () => root.render(<NavigationGuardProvider><CoreContext.Provider value={{api,access,notify:()=>{}}}><TenderLots record={record} latest={()=>current} editable saved={value=>{current=value;}} /></CoreContext.Provider></NavigationGuardProvider>));
    const description = [...container.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')].find(input=>input.parentElement?.textContent==='Descripción')!;
    assert.equal(description.disabled, false);
    await act(async () => description.click());
    assert.ok(![...container.querySelectorAll('th')].some(header=>header.textContent==='Descripción'));
    assert.equal(container.querySelector<HTMLInputElement>('textarea[aria-label="Descripción oculto del ítem 1"]')!.value,'Equipo\nAccesorios');
    const name = [...container.querySelectorAll<HTMLInputElement>('input')].find(input=>input.placeholder==='Marca, modelo, garantía…')!;
    await act(async () => {setter.call(name,'Marca');name.dispatchEvent(new Event('input',{bubbles:true}));});
    await act(async () => [...container.querySelectorAll('button')].find(button=>button.textContent==='Agregar columna')!.click());
    const custom = container.querySelector<HTMLTextAreaElement>('textarea[aria-label="Marca del ítem 1"]')!;
    await act(async () => {Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value')!.set!.call(custom,'Acme');custom.dispatchEvent(new Event('input',{bubbles:true}));});
    await act(async () => container.querySelector('form')!.dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));
    assert.ok(writes[0]!.path.endsWith('/columnas-precios'));
    const column = (writes[0]!.body.columns as {key:string;label:string}[]).find(value=>value.label==='Marca')!;
    assert.equal(((writes[1]!.body.items as {extras:Record<string,string>}[])[0]!.extras)[column.key],'Acme');
    assert.deepEqual(Object.keys((writes[1]!.body.items as {extras:Record<string,string>}[])[0]!.extras),[column.key]);
    const checkbox = [...container.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')].find(input=>input.parentElement?.textContent==='Marca')!;
    await act(async () => checkbox.click());
    assert.equal(container.querySelector('textarea[aria-label="Marca del ítem 1"]'),null);
    await act(async () => checkbox.click());
    assert.equal(container.querySelector<HTMLTextAreaElement>('textarea[aria-label="Marca del ítem 1"]')!.value,'Acme');
  } finally {await act(async()=>root.unmount());container.remove();}
});

test('JICA edits DDP prices and origin without a second transport or tax charge', async () => {
  const jica = {...record, variables:record.variables!.map(v=>v.key==='stylo'?{...v,value:'jica'}:v)};
  const row={...item,transporte:'0.00'}; const writes:RequestInit[]=[];
  const api=new ApiClient('https://example.test',async (_url,init={})=>{if(init.method==='PUT'){writes.push(init);return Response.json({...jica,version:2});}return Response.json({numero:1,items:[row,row],total:'500.00',version:1});});
  const container=document.createElement('div');document.body.append(container);const root=createRoot(container);
  try {
    await act(async()=>root.render(<NavigationGuardProvider><CoreContext.Provider value={{api,access,notify:()=>{}}}><TenderLots record={jica} editable saved={()=>{}} /></CoreContext.Provider></NavigationGuardProvider>));
    const headings=[...container.querySelectorAll('th')].map(h=>h.textContent);
    assert.ok(headings.includes('País de origen'));assert.ok(headings.includes('Precio unitario DDP'));assert.ok(!headings.includes('Transporte'));
    assert.ok(container.textContent?.includes('DDP: incluye ISV y transporte'));
    await act(async()=>[...container.querySelectorAll('button')].find(b=>b.textContent==='Quitar')!.click());
    await act(async()=>container.querySelector('form')!.dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));
    assert.deepEqual(JSON.parse(String(writes[0]!.body)),{items:[row],tamano_tabla:'7'});
  } finally {await act(async()=>root.unmount());container.remove();}
});
test('lot editor shows BID fields, lists all lots and sends one versioned lot', async () => {
  const writes: RequestInit[] = [];
  const api = new ApiClient('https://example.test', async (_url, init={}) => { if (init.method === 'PUT') { writes.push(init); return Response.json({...record,version:2}); } return Response.json({numero:1,items:[item,item],total:'595.00',version:1}); });
  const container=document.createElement('div');document.body.append(container);const root=createRoot(container);
  try {
    await act(async()=>root.render(<NavigationGuardProvider><CoreContext.Provider value={{api,access,notify:()=>{}}}><TenderLots record={record} editable saved={()=>{}} /></CoreContext.Provider></NavigationGuardProvider>));
    assert.equal(container.querySelectorAll('select option').length,2);
    assert.ok(container.textContent?.includes('País de origen')); assert.ok(container.textContent?.includes('Transporte'));
    await act(async()=>[...container.querySelectorAll('button')].find(b=>b.textContent==='Quitar')!.click());
    assert.equal(container.querySelectorAll('tbody tr').length,1); assert.equal(container.querySelector('tbody tr td strong')?.textContent,'1');
    await act(async()=>container.querySelector('form')!.dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));
    assert.deepEqual(JSON.parse(String(writes[0]!.body)), {items:[item],tamano_tabla:'7'}); assert.equal(new Headers(writes[0]!.headers).get('if-match'),'"1"');
  } finally { await act(async()=>root.unmount());container.remove(); }
});
test('PDF order can be changed with accessible controls and saved', async () => {
  const writes: RequestInit[]=[];
  const api=new ApiClient('https://example.test',async (_url,init={})=>{if(init.method==='PUT'){writes.push(init);return Response.json({...record,version:2});}return Response.json({version:1,items:[{key:'oferta',label:'Carta'}, {key:'lote:1',label:'Lote 1'}]});});
  const container=document.createElement('div');document.body.append(container);const root=createRoot(container);
  try {
    await act(async()=>root.render(<NavigationGuardProvider><CoreContext.Provider value={{api,access,notify:()=>{}}}><TenderPdfOrder record={record} editable saved={()=>{}} /></CoreContext.Provider></NavigationGuardProvider>));
    await act(async()=>container.querySelector<HTMLButtonElement>('button[aria-label="Subir Lote 1"]')!.click());
    const title=container.querySelector<HTMLInputElement>('input[aria-label="Título del documento 1"]')!;
    const setter=Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value')!.set!;
    await act(async()=>{setter.call(title,'Lote de equipos');title.dispatchEvent(new Event('input',{bubbles:true}));});
    await act(async()=>[...container.querySelectorAll('button')].find(b=>b.textContent==='Guardar orden y títulos')!.click());
    assert.deepEqual(JSON.parse(String(writes[0]!.body)),{items:['lote:1','oferta'],titles:{'lote:1':'Lote de equipos',oferta:'Carta'}});
  } finally { await act(async()=>root.unmount());container.remove(); }
});
test('lot drafts survive changing the selected lot', async () => {
  const api = new ApiClient('https://example.test', async url => { const number = Number(new URL(String(url)).pathname.split('/').at(-1)); return Response.json({numero:number, items:[], total:'0.00', version:1}); });
  const container=document.createElement('div'); document.body.append(container); const root=createRoot(container);
  try {
    await act(async()=>root.render(<NavigationGuardProvider><CoreContext.Provider value={{api,access,notify:()=>{}}}><TenderLots record={record} editable saved={()=>{}} /></CoreContext.Provider></NavigationGuardProvider>));
    await act(async()=>[...container.querySelectorAll('button')].find(b=>b.textContent==='Añadir ítem')!.click());
    const description=container.querySelector('textarea')!; const setter=Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value')!.set!;
    await act(async()=>{setter.call(description,'Equipo');description.dispatchEvent(new Event('input',{bubbles:true}));});
    const select=container.querySelector('select')!;
    await act(async()=>{select.value='2';select.dispatchEvent(new Event('change',{bubbles:true}));});
    await act(async()=>{select.value='1';select.dispatchEvent(new Event('change',{bubbles:true}));});
    assert.equal(container.querySelector('textarea')?.value,'Equipo');
  } finally { await act(async()=>root.unmount()); container.remove(); }
});
test('table font size is kept separately for each lot and saved in points', async () => {
  const writes: {lot:number; body:{tamano_tabla:string}}[] = [];
  const api = new ApiClient('https://example.test', async (url,init={}) => {
    const lot=Number(new URL(String(url)).pathname.split('/').at(-1));
    if(init.method==='PUT'){writes.push({lot,body:JSON.parse(String(init.body))});return Response.json({...record,version:2});}
    return Response.json({numero:lot,items:[],tamano_tabla:'7',total:'0.00',version:1});
  });
  const container=document.createElement('div'); document.body.append(container); const root=createRoot(container);
  try {
    await act(async()=>root.render(<NavigationGuardProvider><CoreContext.Provider value={{api,access,notify:()=>{}}}><TenderLots record={record} editable saved={()=>{}} /></CoreContext.Provider></NavigationGuardProvider>));
    const setter=Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value')!.set!;
    const size=()=>container.querySelector<HTMLInputElement>('input[type="number"]')!;
    await act(async()=>{setter.call(size(),'8.5');size().dispatchEvent(new Event('input',{bubbles:true}));});
    const select=container.querySelector('select')!; await act(async()=>{select.value='2';select.dispatchEvent(new Event('change',{bubbles:true}));});
    assert.equal(size().value,'7');
    await act(async()=>{setter.call(size(),'9');size().dispatchEvent(new Event('input',{bubbles:true}));});
    await act(async()=>{select.value='1';select.dispatchEvent(new Event('change',{bubbles:true}));});
    assert.equal(size().value,'8.5');
    await act(async()=>container.querySelector('form')!.dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));
    assert.deepEqual(writes.map(x=>[x.lot,x.body.tamano_tabla]),[[1,'8.5'],[2,'9']]);
  } finally { await act(async()=>root.unmount()); container.remove(); }
});
test('a newly selected lot cannot be edited with the previous lot response', async () => {
  let finish: ((value:Response)=>void) | undefined;
  const api = new ApiClient('https://example.test', async url => { const number=Number(new URL(String(url)).pathname.split('/').at(-1)); if(number===2) return new Promise<Response>(resolve=>{finish=resolve;}); return Response.json({numero:1,items:[],total:'0.00',version:1}); });
  const container=document.createElement('div'); document.body.append(container); const root=createRoot(container);
  try {
    await act(async()=>root.render(<NavigationGuardProvider><CoreContext.Provider value={{api,access,notify:()=>{}}}><TenderLots record={record} editable saved={()=>{}} /></CoreContext.Provider></NavigationGuardProvider>));
    const select=container.querySelector('select')!;
    await act(async()=>{select.value='2';select.dispatchEvent(new Event('change',{bubbles:true}));});
    assert.ok(![...container.querySelectorAll('button')].some(button=>button.textContent==='Añadir ítem'));
    await act(async()=>{finish!(Response.json({numero:2,items:[],total:'0.00',version:1}));});
    assert.ok([...container.querySelectorAll('button')].some(button=>button.textContent==='Añadir ítem'));
  } finally { await act(async()=>root.unmount());container.remove(); }
});
test('lot-only save is blocked while style or lot count is a draft', async () => {
  const api = new ApiClient('https://example.test', async () => Response.json({numero:1,items:[],total:'0.00',version:1}));
  const draft = { ...record, variables: record.variables!.map(v => v.key === 'stylo' ? {...v,value:'std'} : v) };
  const container=document.createElement('div'); document.body.append(container); const root=createRoot(container);
  try {
    await act(async()=>root.render(<NavigationGuardProvider><CoreContext.Provider value={{api,access,notify:()=>{}}}><TenderLots record={draft} latest={()=>record} editable saved={()=>{}} /></CoreContext.Provider></NavigationGuardProvider>));
    await act(async()=>[...container.querySelectorAll('button')].find(b=>b.textContent==='Añadir ítem')!.click());
    assert.equal([...container.querySelectorAll('button')].find(b=>b.textContent==='Guardar lote')?.disabled,true);
    assert.ok(container.textContent?.includes('Guardar expediente'));
  } finally { await act(async()=>root.unmount());container.remove(); }
});
test('reducing lots asks for confirmation and identifies the data to discard', async () => {
  const writes: RequestInit[] = [];
  const api = new ApiClient('https://example.test', async (url,init={}) => {
    const path = new URL(String(url)).pathname;
    if (init.method === 'PUT') { writes.push(init); return Response.json({...record,version:2}); }
    if (path.endsWith('/lotes')) return Response.json([{numero:2,items:3}]);
    if (path === '/api/v1/licitaciones') return Response.json({items:[record],page:1,page_size:25,has_more:false});
    return Response.json(record);
  });
  const granted:Access = {...access,modules:[{module_id:'licitaciones',display_name:'Licitaciones'}],permissions:[{module_id:'licitaciones',scope_key:'expedientes',capability:'ver'},{module_id:'licitaciones',scope_key:'expedientes',capability:'editar'}]};
  const container=document.createElement('div');document.body.append(container);const root=createRoot(container);
  const click=async(text:string,scope:ParentNode=container)=>{const button=[...scope.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(button,text);await act(async()=>button.click());};
  try {
    await act(async()=>root.render(<NavigationGuardProvider><CoreContext.Provider value={{api,access:granted,notify:()=>{}}}><Licitaciones /></CoreContext.Provider></NavigationGuardProvider>));
    await click('Abrir expediente'); await click('Variables');
    const row=[...container.querySelectorAll('fieldset.document-variable')].find(x=>x.querySelector<HTMLInputElement>('input')?.value==='lotes')!;
    const input=[...row.querySelectorAll<HTMLInputElement>('input')].find(x=>x.parentElement?.textContent?.startsWith('Valor'))!;
    const setter=Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value')!.set!;
    await act(async()=>{setter.call(input,'1');input.dispatchEvent(new Event('input',{bubbles:true}));});
    await act(async()=>container.querySelector('form.document-values')!.dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));
    const dialog=document.body.querySelector('[role="dialog"]')!;assert.ok(dialog.textContent?.includes('Lote 2: 3 ítem'));assert.equal(writes.length,0);
    await click('Confirmar descarte y guardar',dialog);
    assert.equal(JSON.parse(String(writes[0]!.body)).confirm_discard,true);
  } finally { await act(async()=>root.unmount());container.remove(); }
});

test('marking a tender as sent requires confirmation and switches the workspace to read only', async () => {
  const writes: RequestInit[] = [];
  const api = new ApiClient('https://example.test', async (url, init = {}) => {
    const path = new URL(String(url)).pathname;
    if (path.endsWith('/marcar-enviada')) {
      writes.push(init);
      return Response.json({ ...record, version: 2, state: 'enviada' });
    }
    if (path === '/api/v1/licitaciones') return Response.json({ items: [record], page: 1, page_size: 25, has_more: false });
    return Response.json(record);
  });
  const granted: Access = { ...access, modules: [{ module_id: 'licitaciones', display_name: 'Licitaciones' }], permissions: ['ver', 'editar', 'eliminar'].map(capability => ({ module_id: 'licitaciones', scope_key: 'expedientes', capability })) };
  const container = document.createElement('div');
  document.body.append(container);
  const root = createRoot(container);
  const button = (label: string, scope: ParentNode = container) => [...scope.querySelectorAll('button')].find(b => b.textContent === label);
  try {
    await act(async () => root.render(<NavigationGuardProvider><CoreContext.Provider value={{ api, access: granted, notify: () => {} }}><Licitaciones /></CoreContext.Provider></NavigationGuardProvider>));
    await act(async () => button('Abrir expediente')!.click());
    await act(async () => button('Marcar como enviada')!.click());
    assert.equal(writes.length, 0);
    const dialog = document.body.querySelector('[role="dialog"]')!;
    await act(async () => button('Confirmar estado Enviada', dialog)!.click());
    assert.equal(writes.length, 1);
    assert.equal(new Headers(writes[0]!.headers).get('if-match'), '"1"');
    assert.match(container.textContent ?? '', /Enviada · Versión 2/);
    assert.equal(button('Marcar como enviada'), undefined);
    assert.equal(button('Eliminar borrador'), undefined);
    assert.equal(button('Guardar expediente'), undefined);
  } finally {
    await act(async () => root.unmount());
    container.remove();
  }
});

test('historical excess custom columns stay visible until explicitly reduced, then save within server limits', async () => {
  let current: Expedient = { ...record, price_columns: [
    ...['descripcion', 'fecha_entrega', 'cantidad', 'unidad', 'precio_unitario'].map(key => ({ key, label: key, visible: true })),
    ...Array.from({ length: 19 }, (_, index) => ({ key: `custom_old_${index}`, label: `Anterior ${index}`, visible: false })),
  ] };
  const writes: { columns: { key: string }[] }[] = [];
  const api = new ApiClient('https://example.test', async (url, init = {}) => {
    if (init.method === 'PUT') {
      assert.ok(String(url).endsWith('/columnas-precios'));
      const data = JSON.parse(String(init.body)); writes.push(data); current = { ...current, version: 2, price_columns: data.columns }; return Response.json(current);
    }
    return Response.json({ numero: 1, items: [{ ...item, extras: { custom_old_0: 'Conservado' } }], total: '297.50', version: 1 });
  });
  const container = document.createElement('div'); document.body.append(container); const root = createRoot(container);
  const dialogWindow = window as unknown as { confirm: (message?: string) => boolean };
  const confirm = dialogWindow.confirm; dialogWindow.confirm = () => true;
  const click = async (label: string) => act(async () => [...container.querySelectorAll('button')].find(b => b.textContent === label)!.click());
  try {
    await act(async () => root.render(<NavigationGuardProvider><CoreContext.Provider value={{ api, access, notify: () => {} }}><TenderLots record={current} latest={() => current} editable saved={value => { current = value; }} /></CoreContext.Provider></NavigationGuardProvider>));
    assert.ok(container.textContent!.includes('conserva 19 columnas propias'));
    await act(async () => container.querySelector<HTMLButtonElement>('button[aria-label="Bajar columna descripcion"]')!.click());
    await click('Guardar columnas del expediente');
    assert.equal(writes.length, 0); assert.ok(container.textContent!.includes('más de 12 columnas propias'));
    dialogWindow.confirm = () => false; await click('Eliminar columna Anterior 0');
    assert.ok([...container.querySelectorAll('button')].some(b => b.textContent === 'Eliminar columna Anterior 0'));
    dialogWindow.confirm = () => true;
    for (let index = 0; index < 7; index++) await click(`Eliminar columna Anterior ${index}`);
    await click('Guardar columnas del expediente');
    assert.equal(writes.length, 1); assert.equal(writes[0]!.columns.length, 23);
    assert.equal(writes[0]!.columns.filter(c => c.key.startsWith('custom_')).length, 12);
  } finally { dialogWindow.confirm = confirm; await act(async () => root.unmount()); container.remove(); }
});
