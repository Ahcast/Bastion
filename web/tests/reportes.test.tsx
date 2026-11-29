import { after, test } from 'node:test';
import assert from 'node:assert/strict';
import { ApiClient, ApiError } from '../src/api.js';
import { mainNavigation, reportCan, settingsSections } from '../src/navigation.js';
import type { Access } from '../src/types.js';
import { Window } from 'happy-dom';
import { CoreContext } from '../src/ui.js';
import Reportes from '../src/pages/Reportes.js';

test('reports require both active modules and the matching domain read scopes', () => {
  const access: Access = {
    is_system_administrator: false,
    modules: [{ module_id: 'reportes', display_name: 'Reportes' }, { module_id: 'gastos', display_name: 'Gastos' }],
    permissions: [{ module_id: 'reportes', scope_key: 'gastos', capability: 'ver' }, { module_id: 'gastos', scope_key: 'registros', capability: 'ver' }],
  };
  assert.equal(reportCan(access, 'gastos'), true);
  assert.equal(reportCan(access, 'ordenes'), false);
  assert.equal(mainNavigation(access).some(page => page.id === 'reportes'), true);
  assert.equal(settingsSections(access).some(page => page.id === 'reportes'), true);
  for (const context of [
    { ...access, modules: access.modules.slice(0,1) },
    { ...access, modules: access.modules.slice(1) },
    { ...access, permissions: access.permissions.slice(0,1) },
    { ...access, permissions: access.permissions.slice(1) },
  ]) {
    assert.equal(reportCan(context, 'gastos'), false);
    assert.equal(mainNavigation(context).some(page => page.id === 'reportes'), false);
  }
});

test('Excel downloads preserve cookies, browser fetch context, errors and authentication hooks', async () => {
  let expired = 0;
  const transport: typeof fetch = async function (this: unknown, _url, init) {
    assert.equal(this, undefined);
    assert.equal(init?.credentials, 'include');
    assert.equal(init?.cache, 'no-store');
    return new Response(new Uint8Array([0x50, 0x4b, 0x03, 0x04]), { headers: { 'Content-Type': 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet' } });
  };
  const api = new ApiClient('https://example.test', transport);
  const workbook = await api.download('/api/v1/reportes/gastos/export');
  assert.equal(workbook.type, 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet');
  assert.deepEqual(new Uint8Array(await workbook.arrayBuffer()), new Uint8Array([0x50, 0x4b, 0x03, 0x04]));
  const denied = new ApiClient('https://example.test', async () => Response.json({ title: 'Export Limit Reached', detail: 'Reduce el período.' }, { status: 413 }));
  await assert.rejects(denied.download('/export'), error => error instanceof ApiError && error.status === 413 && error.message === 'Reduce el período.');
  const stale = new ApiClient('https://example.test', async () => new Response(null, { status: 401 }));
  stale.hooks.unauthorized = () => { expired++; };
  await assert.rejects(stale.download('/export'), error => error instanceof ApiError && error.status === 401);
  assert.equal(expired, 1);
});

const window = new Window();
for (const name of ['document', 'HTMLElement', 'HTMLInputElement', 'Event', 'MouseEvent', 'navigator'] as const) {
  Object.defineProperty(globalThis, name, { configurable: true, value: window[name] });
}
Object.assign(globalThis, { window, IS_REACT_ACT_ENVIRONMENT: true });
const { act } = await import('react');
const { createRoot } = await import('react-dom/client');
after(() => window.happyDOM.abort());

test('switching report tabs waits for its own response and keeps decimal totals exact', async () => {
  const access: Access = {
    is_system_administrator: true,
    modules: ['reportes', 'ordenes_compra', 'facturas', 'gastos'].map(module_id => ({ module_id, display_name: module_id })),
    permissions: [],
  };
  let resolveExpense: ((response: Response) => void) | undefined;
  const api = new ApiClient('https://example.test', async url => {
    if (String(url).includes('/gastos?')) return new Promise<Response>(resolve => { resolveExpense = resolve; });
    if (String(url).includes('/facturas?')) {
      const totals = { records: 1, subtotal: '100.00', discounts: '20.00', isv_15: '12.00', isv_18: '0.00', total: '92.00', paid_total: '60.00', balance: '32.00' };
      return Response.json({ items: [], totals, status_totals: [{ status: 'Enviado', ...totals }], page: 1, page_size: 25, has_more: false });
    }
    return Response.json({ items: [], page: 1, page_size: 25, has_more: false, totals: {
      records: 1, total: '123456789012345.67', subtotal: '0.00', isv: '0.00',
      products_investment: '0.00', other_expenses: '0.00', investment_total: '0.00', profit: '0.00',
    } });
  });
  const host = document.createElement('div');
  document.body.append(host);
  const root = createRoot(host);
  await act(async () => {
    root.render(<CoreContext.Provider value={{ api, access, notify: () => {} }}><Reportes /></CoreContext.Provider>);
    await new Promise(resolve => setTimeout(resolve, 20));
  });
  assert.ok(host.textContent?.includes('HNL 123,456,789,012,345.67'));
  const tab = [...host.querySelectorAll<HTMLButtonElement>('.report-tabs button')].find(button => button.textContent === 'Gastos')!;
  await act(async () => { tab.click(); });
  assert.equal([...host.querySelectorAll<HTMLButtonElement>('button')].find(button => button.textContent === 'Exportar Excel')?.disabled, true);
  assert.ok(!host.textContent?.includes('123,456,789,012,345.67'));
  assert.ok(resolveExpense);
  await act(async () => {
    const totals = [
      { currency: 'HNL', records: 1, taxable_amount: '100.01', exempt_amount: '20.01', isv_15: '15.00', total: '135.02' },
      { currency: 'USD', records: 1, taxable_amount: '0.00', exempt_amount: '21.50', isv_15: '0.00', total: '21.50' },
    ];
    resolveExpense!(Response.json({ items: [], page: 1, page_size: 25, has_more: false, totals, monthly_totals: totals.map(row => ({ ...row, month: '2026-11' })) }));
  });
  const expenseTable = host.querySelector('[aria-labelledby="expense-month-heading"]')!;
  assert.equal(expenseTable.querySelectorAll('tbody tr').length, 2);
  assert.match(expenseTable.textContent!, /2026-11/);
  assert.match(expenseTable.textContent!, /HNL 135.02/);
  assert.match(expenseTable.textContent!, /USD 21.50/);
  await act(async () => { [...host.querySelectorAll<HTMLButtonElement>('.report-tabs button')].find(button => button.textContent === 'Facturas')!.click(); });
  const invoiceTable = host.querySelector('[aria-labelledby="invoice-status-heading"]')!;
  assert.match(invoiceTable.textContent!, /Enviado/);
  assert.equal(invoiceTable.querySelector('td[data-label="Descuentos"]')?.textContent, 'HNL 20.00');
  assert.equal(invoiceTable.querySelector('td[data-label="Pagado"]')?.textContent, 'HNL 60.00');
  assert.equal(invoiceTable.querySelector('td[data-label="Saldo"]')?.textContent, 'HNL 32.00');
  await act(async () => root.unmount());
  host.remove();
});

test('order subtotals and pending items use the whole filter and independent pagination; Excel uses the applied dates', async t => {
  const access: Access = {
    is_system_administrator: true,
    modules: ['reportes', 'ordenes_compra'].map(module_id => ({ module_id, display_name: module_id })),
    permissions: [],
  };
  const requests: URL[] = [];
  let exportType = 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet';
  const totals = { records: 4, subtotal: '400.00', isv: '60.00', total: '460.00', products_investment: '50.00', other_expenses: '0.00', investment_total: '50.00', profit: '350.00' };
  const api = new ApiClient('https://example.test', async rawUrl => {
    const url = new URL(String(rawUrl));
    requests.push(url);
    if (url.pathname.endsWith('/export')) return new Response(new Uint8Array([0x50, 0x4b]), { headers: { 'Content-Type': exportType } });
    const pendingPage = Number(url.searchParams.get('pending_page') ?? 1);
    return Response.json({
      totals, items: [], page: Number(url.searchParams.get('page')), page_size: 25, has_more: false,
      status_totals: [{ ...totals, status: 'Listo', records: 1 }, { ...totals, status: 'Pendiente', records: 3 }],
      pending: { records: 26, units: 84, page: pendingPage, page_size: 25, has_more: pendingPage === 1,
        items: [{ order_id: 1, n_orders: 'OC-1', order_date: '2026-11-12', client_name: 'Ejemplo', order_status: 'Pendiente', line_number: pendingPage === 1 ? 1 : 26,
          description: pendingPage === 1 ? 'Primer producto' : 'Último producto', supplier_name: 'Proveedor de prueba', quantity: 4 }] },
    });
  });
  const downloads: string[] = [];
  t.mock.method(window.HTMLAnchorElement.prototype, 'click', function (this: HTMLAnchorElement) { downloads.push(this.download); });
  const host = document.createElement('div');
  document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(<CoreContext.Provider value={{ api, access, notify: () => {} }}><Reportes /></CoreContext.Provider>); });
    const statusTable = host.querySelector('[aria-labelledby="order-status-heading"]')!;
    assert.match(statusTable.textContent!, /25[.,]0\s*%/);
    assert.match(statusTable.textContent!, /75[.,]0\s*%/);
    assert.match(host.textContent!, /26 líneas de producto · 84 unidades pendientes/);
    assert.match(host.textContent!, /Primer producto/);
    await act(async () => { host.querySelectorAll<HTMLButtonElement>('[aria-label="Paginación de ítems pendientes"] button')[1]!.click(); });
    assert.equal(requests.at(-1)?.searchParams.get('page'), '1');
    assert.equal(requests.at(-1)?.searchParams.get('pending_page'), '2');
    assert.match(host.textContent!, /Último producto/);
    const exportButton = Array.from(host.querySelectorAll<HTMLButtonElement>('button')).find(button => button.textContent === 'Exportar Excel')!;
    await act(async () => { exportButton.click(); });
    const exportParams = requests.at(-1)!.searchParams;
    assert.equal(exportParams.get('page'), '1');
    assert.equal(exportParams.has('pending_page'), false);
    assert.deepEqual(downloads, [`reporte-ordenes-${exportParams.get('date_from')}-${exportParams.get('date_to')}.xlsx`]);
    exportType = 'application/vnd.ms-excel';
    await act(async () => { exportButton.click(); });
    assert.equal(downloads.length, 1);
    assert.match(host.querySelector('[role=alert]')!.textContent!, /no devolvió un libro Excel/);
    await act(async () => { host.querySelector('form')!.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true })); });
    assert.match(host.textContent!, /Primer producto/);
    assert.equal(requests.at(-1)?.searchParams.has('pending_page'), false);
  } finally { await act(async () => root.unmount()); host.remove(); }
});
