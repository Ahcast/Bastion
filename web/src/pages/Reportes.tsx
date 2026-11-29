import { useRouteState, enumRoute } from '../routing.js';
import { useState } from 'react';
import type { FormEvent } from 'react';
import { message, type ApiClient } from '../api.js';
import { reportCan } from '../navigation.js';
import { dashboardDate } from '../dashboard.js';
import { Heading, Loading, Notice, Table, useCore, useLoad } from '../ui.js';
import type { Access } from '../types.js';

type ReportKind = 'ordenes' | 'facturas' | 'gastos';
type ReportTab = { id: ReportKind; label: string };
const TABS: ReportTab[] = [
  { id: 'ordenes', label: 'Órdenes de compra' },
  { id: 'facturas', label: 'Facturas' },
  { id: 'gastos', label: 'Gastos' },
];
type ReportRow = OrderRow | InvoiceRow | ExpenseRow;
interface ReportPage<T> { items: T[]; page: number; page_size: number; has_more: boolean }
interface OrderRow { id: number; n_orders: string; n_bill: string; client_name: string; order_date: string; status: string; subtotal: string; isv: string; total: string; products_investment: string; other_expenses: string; investment_total: string; profit: string }
interface OrderTotals { records: number; subtotal: string; isv: string; total: string; products_investment: string; other_expenses: string; investment_total: string; profit: string }
interface InvoiceAmounts { subtotal: string; discounts: string; isv_15: string; isv_18: string; total: string; paid_total: string; balance: string }
interface InvoiceRow extends InvoiceAmounts { id: number; invoice_number?: string | null; client_name: string; order_number: string; invoice_date: string; status: string }
interface InvoiceTotals extends InvoiceAmounts { records: number }
interface ExpenseRow { id: number; invoice_number: string; expense_date: string; provider: string; currency: string; taxable_amount: string; exempt_amount: string; isv_15: string; total: string }
interface ExpenseTotals { currency: string; records: number; taxable_amount: string; exempt_amount: string; isv_15: string; total: string }
interface PendingItem { order_id: number; n_orders: string; order_date: string; client_name: string; order_status: string; line_number: number; description: string; supplier_name: string; quantity: number }
interface PendingPage extends ReportPage<PendingItem> { records: number; units: number }
interface OrderReport extends ReportPage<OrderRow> { totals: OrderTotals; status_totals: (OrderTotals & { status: string })[]; pending: PendingPage }
interface InvoiceReport extends ReportPage<InvoiceRow> { totals: InvoiceTotals; status_totals: (InvoiceTotals & { status: string })[] }
interface ExpenseReport extends ReportPage<ExpenseRow> { totals: ExpenseTotals[]; monthly_totals: (ExpenseTotals & { month: string })[] }

async function loadReport(api: ApiClient, kind: ReportKind, query: string, signal: AbortSignal) {
  const path = `/api/v1/reportes/${kind}?${query}`;
  switch (kind) {
    case 'ordenes': return { kind, query, ...await api.request<OrderReport>(path, { signal }) };
    case 'facturas': return { kind, query, ...await api.request<InvoiceReport>(path, { signal }) };
    case 'gastos': return { kind, query, ...await api.request<ExpenseReport>(path, { signal }) };
  }
}

function today(): string {
  const date = new Date();
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
}
function firstOfMonth(value: string) { return `${value.slice(0, 7)}-01`; }
function queryFor(kind: ReportKind, from: string, to: string, page: number, pageSize: number, status: string, search: string, pendingPage = 1) {
  const query = new URLSearchParams({ date_from: from, date_to: to, page: String(page), page_size: String(pageSize) });
  if ((kind === 'ordenes' || kind === 'facturas') && status) query.set('status', status);
  if (search) query.set('search', search);
  if (kind === 'ordenes' && pendingPage > 1) query.set('pending_page', String(pendingPage));
  return query.toString();
}
function numberOfDays(from: string, to: string) {
  return (Date.parse(`${to}T00:00:00Z`) - Date.parse(`${from}T00:00:00Z`)) / 86_400_000;
}
function money(value: string, currency = 'HNL') {
  if (!/^-?\d{1,30}(\.\d{1,2})?$/.test(value)) return '—';
  const negative = value.startsWith('-');
  const [whole, fraction = ''] = (negative ? value.slice(1) : value).split('.');
  const amount = BigInt(whole!) * 100n + BigInt(fraction.padEnd(2, '0'));
  return `${currency} ${negative ? '-' : ''}${(amount / 100n).toString().replace(/\B(?=(\d{3})+(?!\d))/g, ',')}.${(amount % 100n).toString().padStart(2, '0')}`;
}
function stats(entries: [string, string][]) {
  return <div className="report-stats">{entries.map(([label, value]) => <div key={label}><span>{label}</span><strong>{value}</strong></div>)}</div>;
}
function availableTabs(access: Access) { return TABS.filter(tab => reportCan(access, tab.id)); }

export default function Reportes() {
  const { api, access } = useCore();
  const tabs = availableTabs(access);
  const [kind, setKind] = useRouteState<ReportKind>('vista', () => tabs[0]?.id ?? 'ordenes', enumRoute<ReportKind>(['ordenes', 'facturas', 'gastos']));
  const initialToday = today();
  const [fromDraft, setFromDraft] = useState(firstOfMonth(initialToday));
  const [toDraft, setToDraft] = useState(initialToday);
  const [from, setFrom] = useState(firstOfMonth(initialToday));
  const [to, setTo] = useState(initialToday);
  const [statusDraft, setStatusDraft] = useState('');
  const [status, setStatus] = useState('');
  const [searchDraft, setSearchDraft] = useState('');
  const [search, setSearch] = useState('');
  const [page, setPage] = useState(1);
  const [pendingPage, setPendingPage] = useState(1);
  const [filterError, setFilterError] = useState('');
  const [exportError, setExportError] = useState('');
  const [exporting, setExporting] = useState(false);
  const tab = tabs.find(item => item.id === kind) ?? tabs[0];
  const requestKey = tab ? queryFor(tab.id, from, to, page, 25, status, search, pendingPage) : '';
  const visibleKind = tab?.id ?? kind;
  const result = useLoad(signal => tab ? loadReport(api, tab.id, requestKey, signal) : Promise.resolve(null), [api, tab?.id, requestKey]);

  const loaded = result.data;
  const data = loaded && loaded.kind === tab?.id && loaded.query === requestKey ? loaded : null;
  if (!tabs.length) return <Notice>No tienes acceso a reportes de los dominios disponibles.</Notice>;

  const apply = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setFilterError('');
    if (!fromDraft || !toDraft || fromDraft > toDraft) { setFilterError('Indica un rango de fechas válido.'); return; }
    if (numberOfDays(fromDraft, toDraft) > 365) { setFilterError('El rango máximo de consulta es de 366 días.'); return; }
    if (searchDraft.length > 200) { setFilterError('La búsqueda admite hasta 200 caracteres.'); return; }
    setFrom(fromDraft); setTo(toDraft); setStatus(statusDraft); setSearch(searchDraft.trim()); setPage(1); setPendingPage(1);
  };
  const exportReport = async () => {
    if (!tab || exporting) return;
    setExportError(''); setExporting(true);
    try {
      const query = queryFor(tab.id, from, to, 1, 1000, status, search);
      const blob = await api.download(`/api/v1/reportes/${tab.id}/export?${query}`);
      if (blob.type.split(';')[0] !== 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet') {
        throw new Error('El servidor no devolvió un libro Excel (.xlsx). Vuelve a intentar la exportación.');
      }
      const url = URL.createObjectURL(blob), link = document.createElement('a');
      link.href = url; link.download = `reporte-${tab.id}-${from}-${to}.xlsx`; document.body.append(link); link.click(); link.remove();
      setTimeout(() => URL.revokeObjectURL(url), 10_000);
    } catch (error) {
      setExportError(message(error));
    } finally { setExporting(false); }
  };
  const selectTab = (next: ReportKind) => {
    setKind(next); setPage(1); setPendingPage(1); setStatus(''); setStatusDraft(''); setExportError('');
  };

  return <><Heading title="Reportes" description="Consulta órdenes, facturas y gastos por fecha." action={<button disabled={!data || exporting} onClick={() => void exportReport()}>{exporting ? 'Preparando Excel…' : 'Exportar Excel'}</button>} />
    <nav className="report-tabs" aria-label="Tipo de reporte">{tabs.map(item => <button key={item.id} aria-pressed={visibleKind === item.id} onClick={() => selectTab(item.id)}>{item.label}</button>)}</nav>
    <form className="card report-filters" onSubmit={apply}>
      <label>Fecha inicio<input type="date" required value={fromDraft} onChange={event => setFromDraft(event.target.value)} /></label>
      <label>Fecha fin<input type="date" required value={toDraft} onChange={event => setToDraft(event.target.value)} /></label>
      <label>Búsqueda<input type="search" maxLength={200} value={searchDraft} onChange={event => setSearchDraft(event.target.value)} placeholder="Cliente, orden, factura o proveedor" /></label>
      {visibleKind === 'ordenes' && <label>Estado<select value={statusDraft} onChange={event => setStatusDraft(event.target.value)}><option value="">Todos</option><option value="Pendiente">Pendiente</option><option value="Listo">Listo</option><option value="Entregado">Entregado</option></select></label>}
      {visibleKind === 'facturas' && <label>Estado<select value={statusDraft} onChange={event => setStatusDraft(event.target.value)}><option value="">Todos</option><option value="Borrador">Borrador</option><option value="Enviado">Enviado</option><option value="Pagado">Pagado</option></select></label>}
      <button className="primary" type="submit">Consultar</button>
    </form>
    <Notice>{filterError || result.error || exportError}</Notice>
    <p className="report-note">Consulta hasta 366 días. Excel admite hasta 1,000 registros por hoja de detalle.</p>
    {data && <>
      <h2>Resumen del período</h2>
      {data.kind === 'ordenes' && <OrderSummary report={data} onPendingPage={setPendingPage} />}
      {data.kind === 'facturas' && <InvoiceSummary report={data} />}
      {data.kind === 'gastos' && <ExpenseSummary report={data} />}
      <h2>Detalle de {data.kind === 'ordenes' ? 'órdenes' : data.kind}</h2>
      {data.items.length ? <ReportTable kind={visibleKind} rows={data.items} /> : <div className="empty report-empty">No hay registros en el período seleccionado.</div>}
      <ReportPagination label="Paginación del reporte" page={data.page} hasMore={data.has_more} records={data.kind === 'gastos' ? data.totals.reduce((sum, item) => sum + item.records, 0) : data.totals.records} onPage={setPage} />
    </>}
    {!data && !result.error && <Loading />}
  </>;
}

function ReportPagination({ label, page, hasMore, records, onPage }: { label: string; page: number; hasMore: boolean; records: number; onPage: (page: number) => void }) {
  return <nav className="report-pagination" aria-label={label}>
    <button disabled={page <= 1} onClick={() => onPage(page - 1)}>Anterior</button>
    <span role="status">Página {page} · {records} registros</span>
    <button disabled={!hasMore} onClick={() => onPage(page + 1)}>Siguiente</button>
  </nav>;
}

function recordShare(records: number, total: number) {
  return (total ? records / total : 0).toLocaleString('es-HN', { style: 'percent', minimumFractionDigits: 1, maximumFractionDigits: 1 });
}

function OrderSummary({ report, onPendingPage }: { report: OrderReport; onPendingPage: (page: number) => void }) {
  const { totals, pending } = report;
  return <>
    {stats([
      ['Órdenes', String(totals.records)], ['Subtotal', money(totals.subtotal)], ['ISV', money(totals.isv)],
      ['Venta total', money(totals.total)], ['Inversión en productos', money(totals.products_investment)], ['Otros gastos', money(totals.other_expenses)],
      ['Inversión total', money(totals.investment_total)], ['Utilidad', money(totals.profit)],
    ])}
    <section className="report-section" aria-labelledby="order-status-heading">
      <h2 id="order-status-heading">Totales por estado</h2>
      <Table columns={['Estado', 'Órdenes', '% de las órdenes filtradas', 'Subtotal', 'ISV', 'Venta total', 'Inversión en productos', 'Otros gastos', 'Inversión total', 'Utilidad']}
        rows={(report.status_totals ?? []).map(row => [row.status, row.records, recordShare(row.records, totals.records), money(row.subtotal), money(row.isv), money(row.total), money(row.products_investment), money(row.other_expenses), money(row.investment_total), money(row.profit)])} />
    </section>
    {pending && <section className="report-section" aria-labelledby="pending-items-heading">
      <h2 id="pending-items-heading">Ítems pendientes de compra</h2>
      {pending.records ? <>
        <p className="report-note">{pending.records} líneas de producto · {pending.units} unidades pendientes</p>
        <Table columns={['N.º orden', 'Fecha', 'Cliente', 'Estado de la orden', 'Línea', 'Producto', 'Proveedor', 'Unidades pendientes']}
          rows={pending.items.map(row => [row.n_orders, dashboardDate(row.order_date), row.client_name, row.order_status, row.line_number, row.description, row.supplier_name || '—', row.quantity])} />
        <ReportPagination label="Paginación de ítems pendientes" page={pending.page} hasMore={pending.has_more} records={pending.records} onPage={onPendingPage} />
      </> : <p className="empty report-empty">No hay ítems pendientes de compra con estos filtros.</p>}
    </section>}
  </>;
}

function InvoiceSummary({ report }: { report: InvoiceReport }) {
  const { totals } = report;
  return <>
    {stats([['Facturas', String(totals.records)], ['Subtotal', money(totals.subtotal)], ['Descuentos', money(totals.discounts)],
      ['ISV 15 %', money(totals.isv_15)], ['ISV 18 %', money(totals.isv_18)], ['Venta total', money(totals.total)],
      ['Pagado', money(totals.paid_total)], ['Saldo', money(totals.balance)]])}
    <section className="report-section" aria-labelledby="invoice-status-heading">
      <h2 id="invoice-status-heading">Totales por estado</h2>
      <Table columns={['Estado', 'Facturas', '% de las facturas filtradas', 'Subtotal', 'Descuentos', 'ISV 15 %', 'ISV 18 %', 'Venta total', 'Pagado', 'Saldo']}
        rows={(report.status_totals ?? []).map(row => [row.status, row.records, recordShare(row.records, totals.records), money(row.subtotal), money(row.discounts), money(row.isv_15), money(row.isv_18), money(row.total), money(row.paid_total), money(row.balance)])} />
    </section>
  </>;
}

function ExpenseSummary({ report }: { report: ExpenseReport }) {
  const { totals, monthly_totals } = report;
  return <>
    <div className="report-stats">{totals.length ? totals.map(item => <div className="report-currency" key={item.currency}><span>{item.currency} · {item.records} registros</span><strong>{money(item.total, item.currency)}</strong><small>Gravado {money(item.taxable_amount, item.currency)} · Exento {money(item.exempt_amount, item.currency)} · ISV {money(item.isv_15, item.currency)}</small></div>) : <div><span>Gastos</span><strong>0</strong></div>}</div>
    <section className="report-section" aria-labelledby="expense-month-heading">
      <h2 id="expense-month-heading">Subtotales por mes y moneda</h2>
      <Table columns={['Mes', 'Moneda', 'Gastos', 'Base gravada', 'Base exenta', 'ISV 15 %', 'Total']}
        rows={(monthly_totals ?? []).map(row => [row.month, row.currency, row.records, money(row.taxable_amount, row.currency), money(row.exempt_amount, row.currency), money(row.isv_15, row.currency), money(row.total, row.currency)])} />
    </section>
  </>;
}
function ReportTable({ kind, rows }: { kind: ReportKind; rows: ReportRow[] }) {
  if (kind === 'ordenes') {
    return <Table columns={['N.º orden', 'N.º factura', 'Cliente', 'Fecha', 'Estado', 'Subtotal HNL', 'ISV HNL', 'Total HNL', 'Inversión productos HNL', 'Otros gastos HNL', 'Inversión total HNL', 'Utilidad HNL']} rows={(rows as OrderRow[]).map(row => [row.n_orders, row.n_bill || '—', row.client_name, dashboardDate(row.order_date), row.status, money(row.subtotal), money(row.isv), money(row.total), money(row.products_investment), money(row.other_expenses), money(row.investment_total), money(row.profit)])} />;
  }
  if (kind === 'facturas') {
    return <Table columns={['Factura', 'Cliente', 'N.º orden', 'Fecha', 'Estado', 'Subtotal', 'Descuentos', 'ISV 15 %', 'ISV 18 %', 'Venta', 'Pagado', 'Saldo']} rows={(rows as InvoiceRow[]).map(row => [row.invoice_number ?? `Borrador ${row.id}`, row.client_name, row.order_number, dashboardDate(row.invoice_date), row.status, money(row.subtotal), money(row.discounts), money(row.isv_15), money(row.isv_18), money(row.total), money(row.paid_total), money(row.balance)])} />;
  }
  return <Table columns={['Factura', 'Fecha', 'Proveedor', 'Moneda', 'Base gravada', 'Base exenta', 'ISV 15%', 'Total']} rows={(rows as ExpenseRow[]).map(row => [row.invoice_number, dashboardDate(row.expense_date), row.provider, row.currency, money(row.taxable_amount, row.currency), money(row.exempt_amount, row.currency), money(row.isv_15, row.currency), money(row.total, row.currency)])} />;
}
