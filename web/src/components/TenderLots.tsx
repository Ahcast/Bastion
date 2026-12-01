import { useRouteState, pageRoute } from '../routing.js';
import { useEffect, useRef, useState } from 'react';
import TenderPriceColumns, { basicPriceKeys, legacyPriceColumns } from './TenderPriceColumns.js';
import type { PriceColumn } from '../tenders.js';
import TenderEconomicPreview from './TenderEconomicPreview.js';
import { message } from '../api.js';
import { Loading, Notice, useCore, useLoad } from '../ui.js';
import { useUnsavedChanges } from '../navigationGuard.js';
import { changesDdpPricing } from '../tenders.js';
import type { Expedient } from '../tenders.js';

type Item = { descripcion: string; pais_origen: string; fecha_entrega: string; cantidad: string; unidad: string; transporte: string; precio_unitario: string; extras?: Record<string, string> };
type Lot = { numero: number; items: Item[]; tamano_tabla?: string; total: string; version: number };
const emptyItem = (): Item => ({ descripcion: '', pais_origen: '', fecha_entrega: '', cantidad: '', unidad: '', transporte: '0.00', precio_unitario: '' });

export default function TenderLots({ record, latest = () => record, onDraftInfo, editable, saved }: { record: Expedient; latest?: () => Expedient; onDraftInfo?: (value: {numero:number; items:number; tamano_tabla?:string}[]) => void; editable: boolean; saved: (value: Expedient) => void }) {
  const { api } = useCore();
  const initialColumns = () => record.price_columns ?? legacyPriceColumns(record.variables?.find(v => v.key === 'stylo')?.value);
  const [columns, setColumns] = useState<PriceColumn[]>(initialColumns);
  const columnsBaseline = useRef(JSON.stringify(initialColumns()));
  const [columnsBusy, setColumnsBusy] = useState(false);
  const columnsDirty = JSON.stringify(columns) !== columnsBaseline.current;
  useEffect(() => {
    if (!columnsDirty) {
      const incoming = initialColumns();
      columnsBaseline.current = JSON.stringify(incoming);
      setColumns(incoming);
    }
  }, [record.price_columns, record.variables]);
  const saveColumns = async () => {
    if (JSON.stringify(columns) === columnsBaseline.current) return true;
    setColumnsBusy(true);
    setError('');
    try {
      if (columns.some(column => !column.label.trim())) throw new Error('Completa el nombre de las columnas.');
      if (columns.filter(column => column.key.startsWith('custom_')).length > 12) throw new Error('La configuración anterior tiene más de 12 columnas propias. Quita las columnas que no necesites antes de guardar una nueva configuración.');
      if (!columns.some(column => column.visible)) throw new Error('Selecciona al menos una columna para la lista de precios.');
      if (columns.filter(column => column.visible).length > 16) throw new Error('Puedes mostrar hasta 16 columnas a la vez.');
      const updated = await api.request<Expedient>(`/api/v1/licitaciones/${record.id}/columnas-precios`, { method: 'PUT', ifMatch: latest().version, body: { columns } });
      columnsBaseline.current = JSON.stringify(columns);
      saved(updated);
      return true;
    } catch (reason) {
      setError(message(reason));
      return false;
    } finally {
      setColumnsBusy(false);
    }
  };
  useUnsavedChanges(columnsDirty, columnsBusy, saveColumns, 35);
  const visibleColumns = columns.filter(column => column.visible);
  const hiddenBasics = columns.filter(column => !column.visible && basicPriceKeys.includes(column.key));
  const count = Number(record.variables?.find(v => v.key === 'lotes')?.value ?? 0);
  const style = record.variables?.find(v => v.key === 'stylo')?.value;
  const [number, setNumber] = useRouteState('lote', 1, pageRoute), [drafts, setDrafts] = useState<Record<number, Item[]>>({}), [busy, setBusy] = useState(false), [error, setError] = useState('');
  const [sizes, setSizes] = useState<Record<number, string>>({});
  const baseline = useRef<Record<number, string>>({});
  const sizeBaseline = useRef<Record<number, string>>({});
  const draftsRef = useRef(drafts); draftsRef.current = drafts;
  const sizesRef = useRef(sizes); sizesRef.current = sizes;
  const items = drafts[number] ?? [];
  const setItems = (update: Item[] | ((current: Item[]) => Item[])) => setDrafts(current => ({ ...current, [number]: typeof update === 'function' ? update(current[number] ?? []) : update }));
  const valid = Number.isSafeInteger(count) && count > 0 && count <= 1000 && (style === 'bid' || style === 'std' || style === 'jica');
  const savedCount = Number(latest().variables?.find(v => v.key === 'lotes')?.value ?? 0);
  const savedStyle = latest().variables?.find(v => v.key === 'stylo')?.value;
  const pricingStyle = useRef(savedStyle);
  useEffect(() => { if (changesDdpPricing(pricingStyle.current,savedStyle)) { draftsRef.current = {}; setDrafts({}); baseline.current = {}; } pricingStyle.current = savedStyle; }, [savedStyle]);
  const configChanged = count !== savedCount || style !== savedStyle;
  const result = useLoad(signal => valid && number <= savedCount ? api.request<Lot>(`/api/v1/licitaciones/${record.id}/lotes/${number}`, { signal }) : Promise.resolve(null), [record.id, number, record.version, valid, savedCount]);
  useEffect(() => { if (result.data) { const lot = result.data; const previous = baseline.current[lot.numero]; if (previous === undefined) { baseline.current[lot.numero] = JSON.stringify(lot.items); if (draftsRef.current[lot.numero] === undefined) setDrafts(current => ({ ...current, [lot.numero]: structuredClone(lot.items) })); } else if (JSON.stringify(draftsRef.current[lot.numero] ?? []) === previous) { baseline.current[lot.numero] = JSON.stringify(lot.items); setDrafts(current => ({ ...current, [lot.numero]: structuredClone(lot.items) })); } const previousSize = sizeBaseline.current[lot.numero]; const nextSize = lot.tamano_tabla ?? '7'; if (previousSize === undefined || sizesRef.current[lot.numero] === previousSize) { sizeBaseline.current[lot.numero] = nextSize; setSizes(current => ({ ...current, [lot.numero]: nextSize })); } } }, [result.data]);
  useEffect(() => { if (Number.isSafeInteger(count) && count > 0 && number > count) setNumber(1); }, [count, number]);
  const dirty = Object.entries(drafts).some(([n, value]) => JSON.stringify(value) !== (baseline.current[Number(n)] ?? '[]')) || Object.entries(sizes).some(([n,value]) => value !== (sizeBaseline.current[Number(n)] ?? '7'));
  useEffect(() => { onDraftInfo?.([...new Set([...Object.keys(drafts), ...Object.keys(sizes)])].filter(n => JSON.stringify(drafts[Number(n)] ?? []) !== (baseline.current[Number(n)] ?? '[]') || (sizes[Number(n)] ?? '7') !== (sizeBaseline.current[Number(n)] ?? '7')).map(n => ({ numero:Number(n), items:(drafts[Number(n)] ?? []).length, tamano_tabla:sizes[Number(n)] ?? '7' }))); }, [drafts, sizes, onDraftInfo]);
  const save = async () => {
    if (!await saveColumns()) return false;
    setBusy(true);
    setError('');
    try {
      const current = latest();
      const maximum = Number(current.variables?.find(variable => variable.key === 'lotes')?.value ?? 0);
      const currentStyle = current.variables?.find(variable => variable.key === 'stylo')?.value;
      const resetPricing = changesDdpPricing(pricingStyle.current, currentStyle);
      const currentDrafts = resetPricing ? {} : draftsRef.current;
      const declaredKeys = new Set((current.price_columns ?? columns).map(column => column.key));
      const kept: Record<number, Item[]> = {};
      const keptSizes: Record<number, string> = {};
      for (const key of new Set([...Object.keys(currentDrafts), ...Object.keys(sizesRef.current)])) {
        const lotNumber = Number(key);
        if (lotNumber > maximum) {
          delete baseline.current[lotNumber];
          delete sizeBaseline.current[lotNumber];
          continue;
        }
        const value = currentDrafts[lotNumber] ?? [];
        const normalized = value.map(item => {
          const {extras, ...fields} = item;
          const entries = Object.entries(extras ?? {}).filter(([extraKey]) => declaredKeys.has(extraKey));
          return {
            ...fields,
            transporte: currentStyle === 'bid' ? item.transporte : '0.00',
            ...(entries.length ? {extras: Object.fromEntries(entries)} : {}),
          };
        });
        const size = sizesRef.current[lotNumber] ?? '7';
        if (!/^\d+(?:\.\d{1,2})?$/.test(size) || Number(size) < 1 || Number(size) > 100) {
          throw new Error(`El tamaño del lote ${key} debe ser un número entre 1 y 100 pt.`);
        }
        kept[lotNumber] = normalized;
        keptSizes[lotNumber] = size;
        if (JSON.stringify(normalized) === (baseline.current[lotNumber] ?? '[]') && size === (sizeBaseline.current[lotNumber] ?? '7')) continue;
        const updated = await api.request<Expedient>(`/api/v1/licitaciones/${record.id}/lotes/${key}`, {
          method: 'PUT', ifMatch: latest().version, body: {items: normalized, tamano_tabla: size},
        });
        baseline.current[lotNumber] = JSON.stringify(normalized);
        sizeBaseline.current[lotNumber] = size;
        saved(updated);
      }
      pricingStyle.current = currentStyle;
      setDrafts(kept);
      setSizes(keptSizes);
      return true;
    } catch (reason) {
      setError(message(reason));
      return false;
    } finally {
      setBusy(false);
    }
  };
  useUnsavedChanges(dirty, busy, save, 40);
  if (!valid) return <p>Define la cantidad de lotes y el estilo en la pestaña Variables para preparar la oferta.</p>;
  if (changesDdpPricing(savedStyle,style)) return <p>Guarda el cambio de estilo en Variables antes de ingresar los precios DDP. Se solicitará confirmación para descartar los ítems anteriores.</p>;
  const change = (index: number, key: keyof Item, value: string) => setItems(current => current.map((item, i) => i === index ? { ...item, [key]: value } : item));
  return <section className="quote-section"><div className="quote-section-heading"><h3>Oferta por lote</h3><label>Lote<select value={number} disabled={busy} onChange={event => setNumber(Number(event.target.value))}>{Array.from({ length: count }, (_, i) => <option value={i + 1} key={i + 1}>Lote {i + 1}</option>)}</select></label></div>
    <TenderPriceColumns columns={columns} editable={editable} busy={busy || columnsBusy} dirty={columnsDirty} change={setColumns} save={saveColumns} />
    {editable && <TenderEconomicPreview latest={latest} />}
    <Notice>{error || result.error}</Notice>{number <= savedCount && result.data?.numero !== number && !result.error && <Loading />}
    {(result.data?.numero === number || number > savedCount) && <form onSubmit={event => { event.preventDefault(); if (editable && !busy && !configChanged) void save(); }}>
      <fieldset disabled={busy || !editable}><label>Tamaño de letra de la tabla (pt)<input type="number" min="1" max="100" step="0.01" required value={sizes[number] ?? '7'} onChange={event => setSizes(current => ({ ...current, [number]: event.target.value }))} /></label><div className="quote-items-wrap"><table className="quote-items-table">
        <thead><tr>{visibleColumns.map(column => <th key={column.key}>{column.key === 'precio_unitario' && style === 'jica' ? 'Precio unitario DDP' : column.label}</th>)}<th>Acción</th></tr></thead>
        <tbody>{items.map((item, index) => <tr key={index}>
          {visibleColumns.map(column => {
            const key = column.key;
            if (key === 'numero') return <td key={key}><div className="quote-item-total"><span>{column.label}</span><strong>{index + 1}</strong></div></td>;
            if (['subtotal', 'isv', 'total'].includes(key)) return <td key={key}><div className="quote-item-total"><span>{column.label}</span><strong>{calculatedAmount(item, key, style)}</strong></div></td>;
            if (key.startsWith('custom_')) return <td key={key}><label><span>{column.label}</span><textarea aria-label={`${column.label} del ítem ${index + 1}`} maxLength={2000} value={item.extras?.[key] ?? ''} onChange={event => {
              const value = event.target.value;
              setItems(current => current.map((row, i) => i === index ? { ...row, extras: { ...row.extras, [key]: value } } : row));
            }} /></label></td>;
            const field = key as Exclude<keyof Item, 'extras'>;
            const update = (value: string) => change(index, field, value);
            return <td key={key} className={key === 'descripcion' ? 'quote-item-description' : undefined}><label><span>{key === 'precio_unitario' && style === 'jica' ? 'Precio unitario DDP' : column.label}</span>{key === 'descripcion' ? <textarea value={item.descripcion} onChange={event => update(event.target.value)} /> : <input readOnly={key === 'transporte' && style !== 'bid'} value={key === 'transporte' && style !== 'bid' ? '0.00' : item[field]} inputMode={['cantidad', 'precio_unitario', 'transporte'].includes(key) ? 'decimal' : 'text'} onChange={event => update(event.target.value)} />}</label></td>;
          })}
          <td><button type="button" onClick={() => setItems(current => current.filter((_, i) => i !== index))}>Quitar</button>
            {hiddenBasics.length > 0 && <details><summary>Datos básicos</summary>{hiddenBasics.map(column => {
              const field = column.key as Exclude<keyof Item, 'extras'>;
              return <label key={field}>{column.label}{field === 'descripcion'
                ? <textarea aria-label={`${column.label} oculto del ítem ${index + 1}`} value={item.descripcion} onChange={event => change(index, field, event.target.value)} />
                : <input inputMode={['cantidad', 'precio_unitario'].includes(field) ? 'decimal' : 'text'} aria-label={`${column.label} oculto del ítem ${index + 1}`} value={item[field]} onChange={event => change(index, field, event.target.value)} />}</label>;
            })}</details>}
          </td>
        </tr>)}</tbody>
      </table></div>
      <div className="actions"><button type="button" onClick={() => setItems(current => [...current,emptyItem()])}>Añadir ítem</button><button className="primary" type="submit" disabled={!dirty || configChanged}>{busy ? 'Guardando…' : 'Guardar lote'}</button></div>{configChanged && <p>Usa «Guardar expediente» para guardar el estilo, la cantidad de lotes y los ítems juntos.</p>}<p>Puedes guardar la oferta incompleta y continuar luego. El PDF requiere completar los datos de los productos.</p><p>Total provisional guardado del lote: L {result.data?.numero === number ? result.data.total : '0.00'} · {style === 'jica' ? 'DDP: incluye ISV y transporte' : 'ISV 15 %'}</p></fieldset></form>}
  </section>;
}

function calculatedAmount(item: Item, key: string, style: unknown): string {
  const scaled = (value: string, places: number) => {
    if (!new RegExp(`^\\d+(?:\\.\\d{1,${places}})?$`).test(value)) throw new Error('Número incompleto');
    const [whole, fraction = ''] = value.split('.');
    return BigInt(whole!) * 10n ** BigInt(places) + BigInt(fraction.padEnd(places, '0'));
  };
  try {
    const scale = 10n ** 12n;
    const base = scaled(item.cantidad, 12) * scaled(item.precio_unitario, 2);
    const round = (value: bigint, divisor: bigint) => (value + divisor / 2n) / divisor;
    const gross = round(base, scale);
    let cents = round(base, scale);
    if (key === 'isv') cents = style === 'jica' ? gross - round(gross * 100n, 115n) : round(base * 15n, scale * 100n);
    if (key === 'total') cents = style === 'jica' ? gross : round(base * 115n, scale * 100n) + (style === 'bid' ? scaled(item.transporte, 2) : 0n);
    return `${cents / 100n}.${String(cents % 100n).padStart(2, '0')}`;
  } catch {
    return '—';
  }
}
