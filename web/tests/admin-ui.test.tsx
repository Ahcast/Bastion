import { after, test } from 'node:test';
import assert from 'node:assert/strict';
import { Window } from 'happy-dom';
const window = new Window({ url: 'https://app.example.test/' });
for (const name of ['document', 'HTMLElement', 'HTMLInputElement', 'Event', 'MouseEvent', 'KeyboardEvent', 'FormData', 'navigator'] as const) Object.defineProperty(globalThis, name, { configurable: true, value: window[name] });
Object.assign(globalThis, { window, IS_REACT_ACT_ENVIRONMENT: true });
const { act, createElement: h } = await import('react');
const { createRoot } = await import('react-dom/client');
const { createMemoryRouter, RouterProvider } = await import('react-router');
const { NavigationGuardProvider } = await import('../src/navigationGuard.js');
const { RoutingProvider } = await import('../src/routing.js');
const { CoreContext } = await import('../src/ui.js');
const { ApiClient } = await import('../src/api.js');
const { default: People } = await import('../src/pages/People.js');
const { default: Users } = await import('../src/pages/Users.js');
const { default: Settings } = await import('../src/pages/Settings.js');
import type { ReactNode } from 'react';
const access = { is_system_administrator: true, modules: [], permissions: [] };
after(() => window.happyDOM.abort());
const rows = (n: number) => Array.from({ length: n }, (_, i) => ({ id: i + 1, full_name: `Persona ${i + 1}`, dni: '', country_code: 'HN', gender: '' }));
const page = (items: unknown[], number = 1, size = 50) => ({ items, page: number, page_size: size });
async function fixture(component: ReactNode, path: string, transport: typeof fetch) {
  const api = new ApiClient('https://example.test', transport);
  const router = createMemoryRouter([{ path: '*', element: h(NavigationGuardProvider, { children: h(RoutingProvider, { children: h(CoreContext.Provider, { value: { api, access, notify: () => {} }, children: component }) }) }) }], { initialEntries: [path] });
  const container = document.createElement('div'); container.id = 'app'; container.inert = false; document.body.append(container); const root = createRoot(container);
  await act(async () => root.render(h(RouterProvider, { router })));
  return { router, container, async close() { await act(async () => root.unmount()); router.dispose(); container.remove(); } };
}
const button = (text: string, scope: ParentNode = document) => { const b = [...scope.querySelectorAll('button')].find(x => x.textContent === text); assert.ok(b, text); return b; };
const click = async (text: string, scope: ParentNode = document) => act(async () => button(text, scope).click());
async function type(input: HTMLInputElement, value: string) { await act(async () => { Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value')!.set!.call(input, value); input.dispatchEvent(new Event('input', { bubbles: true })); }); }
async function select(input: HTMLSelectElement, value: string) { await act(async () => { input.value = value; input.dispatchEvent(new Event('change', { bubbles: true })); }); }

test('person modal protects dirty data for X, Escape and backdrop; nested confirmation releases inert', async () => {
  const f = await fixture(h(People), '/ajustes/personas/1', async () => Response.json(page(rows(1))));
  try {
    const modal = document.querySelector<HTMLElement>('.modal')!;
    await type(modal.querySelector<HTMLInputElement>('input[name=full_name]')!, 'Sin guardar');
    const before = new window.Event('beforeunload', { cancelable: true }); window.dispatchEvent(before); assert.ok(before.defaultPrevented);
    for (const action of [() => modal.querySelector<HTMLButtonElement>('[aria-label="Cerrar diálogo"]')!.click(), () => modal.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })), () => modal.parentElement!.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))]) {
      await act(async () => { action(); });
      assert.equal(document.querySelectorAll('[role=dialog]').length, 2);
      await click('Seguir editando');
      assert.equal(document.querySelectorAll('[role=dialog]').length, 1);
      assert.equal(modal.querySelector<HTMLInputElement>('input[name=full_name]')!.value, 'Sin guardar');
      assert.ok(f.container.inert);
    }
    await act(async () => modal.querySelector<HTMLButtonElement>('[aria-label="Cerrar diálogo"]')!.click());
    await click('Descartar y continuar');
    assert.equal(document.querySelectorAll('[role=dialog]').length, 0);
    assert.equal(f.container.inert, false);
    assert.equal(f.router.state.location.pathname, '/ajustes/personas');
  } finally { await f.close(); }
});

test('person modal cannot close while its save is pending; successful save closes without confirmation', async () => {
  let complete!: () => void;
  const f = await fixture(h(People), '/ajustes/personas/1', async (_url, init) => init?.method === 'PATCH' ? new Promise<Response>(resolve => { complete = () => resolve(new Response(null, { status: 204 })); }) : Response.json(page(rows(1))));
  try {
    const modal = document.querySelector<HTMLElement>('.modal')!;
    await type(modal.querySelector<HTMLInputElement>('input[name=full_name]')!, 'Guardado');
    await act(async () => modal.querySelector('form')!.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true })));
    await act(async () => modal.querySelector<HTMLButtonElement>('[aria-label="Cerrar diálogo"]')!.click());
    assert.equal(document.querySelectorAll('[role=dialog]').length, 1);
    assert.ok(modal.querySelector<HTMLFieldSetElement>('fieldset')!.disabled);
    await act(async () => complete());
    assert.equal(document.querySelectorAll('[role=dialog]').length, 0); assert.equal(f.container.inert, false);
  } finally { await f.close(); }
});

test('users paginate beyond fifty and edit only person and role using a paged person selector', async () => {
  const requests: string[] = [], writes: unknown[] = [];
  const record = { id: 51, person_id: 151, person_name: 'Persona actual', role_id: 1, role_name: 'Ventas', email: 'qa@example.invalid', status: 'active' };
  const f = await fixture(h(Users), '/ajustes/usuarios', async (url, init = {}) => {
    const u = new URL(String(url)); requests.push(u.pathname + u.search);
    if (init.method === 'PATCH') { writes.push(JSON.parse(String(init.body))); return Response.json(record); }
    if (u.pathname === '/api/v1/admin/users') return Response.json(page(u.searchParams.get('page') === '2' ? [record] : rows(50).map(p => ({ ...record, id: p.id })), Number(u.searchParams.get('page'))));
    if (u.pathname === '/api/v1/admin/roles') return Response.json([{ id: 1, name: 'Ventas' }, { id: 2, name: 'Compras' }]);
    if (u.pathname === '/api/v1/persons') return Response.json(page(u.searchParams.get('page') === '2' ? [{ ...rows(1)[0], id: 101, full_name: 'Persona posterior' }] : rows(20), Number(u.searchParams.get('page')), 20));
    throw Error('Unexpected endpoint ' + u.pathname);
  });
  try {
    await click('Siguiente'); assert.ok(document.body.textContent!.includes('Persona actual'));
    await click('Editar persona y rol'); const modal = document.querySelector<HTMLElement>('.modal')!;
    assert.equal(modal.querySelector<HTMLSelectElement>('select[name=person_id]')!.value, '151');
    await click('Siguiente', modal);
    assert.equal(modal.querySelector<HTMLSelectElement>('select[name=person_id]')!.value, '151', 'Paging must retain current person');
    await select(modal.querySelector<HTMLSelectElement>('select[name=person_id]')!, '101');
    await select(modal.querySelector<HTMLSelectElement>('select[name=role_id]')!, '2');
    await act(async () => modal.querySelector('form')!.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true })));
    assert.deepEqual(writes, [{ person_id: 101, role_id: 2 }]); assert.equal(document.querySelectorAll('[role=dialog]').length, 0);
    assert.ok(requests.includes('/api/v1/admin/users?q=&page=2&page_size=50'));
    assert.ok(requests.includes('/api/v1/persons?q=&page=2&page_size=20'));
  } finally { await f.close(); }
});

test('SMTP submits a coherent block once, preserving values after errors', async () => {
  const writes: { path: string; body: unknown }[] = [];
  const f = await fixture(h(Settings, { section: 'core', select: () => {} }), '/ajustes/core/smtp', async (url, init = {}) => {
    if (init.method === 'PUT') { writes.push({ path: new URL(String(url)).pathname, body: JSON.parse(String(init.body)) }); return writes.length === 1 ? Response.json({ detail: 'Fallo simulado' }, { status: 503 }) : new Response(null, { status: 204 }); }
    return Response.json([{ setting_key: 'smtp.host', value_json: 'mail.example.test' }, { setting_key: 'smtp.port', value_json: 465 }, { setting_key: 'smtp.tls_mode', value_json: 'implicit_tls' }]);
  });
  try {
    const host = document.querySelector<HTMLInputElement>('input[name=host]')!, port = document.querySelector<HTMLSelectElement>('select[name=port]')!;
    await type(host, 'smtp.example.test'); await select(port, '587');
    assert.equal(document.querySelector('select[name=tls]'), null);
    const submit = async () => act(async () => document.querySelector('form')!.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true })));
    await submit(); assert.equal(host.value, 'smtp.example.test'); assert.equal(port.value, '587'); assert.ok(document.body.textContent!.includes('Fallo simulado'));
    await submit();
    assert.deepEqual(writes, [1, 2].map(() => ({ path: '/api/v1/settings/smtp', body: { host: 'smtp.example.test', port: 587, tls_mode: 'starttls_required' } })));
  } finally { await f.close(); }
});

test('audit and mail paginate, and changing section resets its page', async () => {
  const requests: string[] = [];
  const f = await fixture(h(Settings, { section: 'core', select: () => {} }), '/ajustes/core/audit', async url => {
    const u = new URL(String(url)); requests.push(u.pathname + u.search);
    return Response.json(page(Array.from({ length: u.searchParams.get('page') === '1' ? 50 : 1 }, (_, id) => ({ id, created_at: '2026-11-30', action: 'read', delivery_status: 'sent', target_type: 'user', result: 'ok' })), Number(u.searchParams.get('page'))));
  });
  try {
    await click('Siguiente'); assert.ok(requests.includes('/api/v1/settings/audit?page=2&page_size=50'));
    await click('Envíos'); assert.ok(requests.includes('/api/v1/settings/mail-outbox?page=1&page_size=50'));
    await click('Siguiente'); assert.ok(requests.includes('/api/v1/settings/mail-outbox?page=2&page_size=50'));
  } finally { await f.close(); }
});
