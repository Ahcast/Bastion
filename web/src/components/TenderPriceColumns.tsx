import { useState } from 'react';
import type { PriceColumn } from '../tenders.js';

export const basicPriceKeys = ['descripcion', 'fecha_entrega', 'cantidad', 'unidad', 'precio_unitario'];
export const priceColumnOptions = [
  ['numero', 'Ítem'], ['descripcion', 'Descripción'], ['pais_origen', 'País de origen'],
  ['fecha_entrega', 'Entrega'], ['cantidad', 'Cantidad'], ['unidad', 'Unidad'],
  ['precio_unitario', 'Precio unitario'], ['transporte', 'Transporte'],
  ['subtotal', 'Subtotal'], ['isv', 'ISV'], ['total', 'Total por ítem'],
];

export function legacyPriceColumns(style: unknown): PriceColumn[] {
  const visible = new Set([...basicPriceKeys, 'numero', 'total']);
  if (style === 'bid' || style === 'jica') visible.add('pais_origen');
  if (style === 'bid') visible.add('transporte');
  return priceColumnOptions.map(([key, label]) => ({ key: key!, label: label!, visible: visible.has(key!) }));
}

export default function TenderPriceColumns({ columns, editable, busy, dirty, change, save }: {
  columns: PriceColumn[];
  editable: boolean;
  busy: boolean;
  dirty: boolean;
  change: (columns: PriceColumn[]) => void;
  save: () => Promise<boolean>;
}) {
  const [name, setName] = useState('');
  const keys = new Set(columns.map(column => column.key));
  const options = [...columns, ...priceColumnOptions.filter(([key]) => !keys.has(key!)).map(([key, label]) => ({ key: key!, label: label!, visible: false }))];
  const customCount = columns.filter(column => column.key.startsWith('custom_')).length;
  const update = (key: string, values: Partial<PriceColumn>) => change(options.map(column => column.key === key ? { ...column, ...values } : column));
  const move = (index: number, direction: -1 | 1) => {
    const target = index + direction;
    if (busy || !editable || target < 0 || target >= options.length) return;
    const reordered = [...options];
    [reordered[index], reordered[target]] = [reordered[target]!, reordered[index]!];
    change(reordered);
  };
  return <details className="quote-section">
    <summary>Columnas de la lista de precios</summary>
    <p>Esta configuración se aplica a todos los lotes del expediente y a su PDF. Ocultar columnas conserva sus valores. Si ocultas una columna básica, puedes completar sus datos desde «Datos básicos» de cada ítem.</p>
    <p>Usa ↑ y ↓ para cambiar el orden y pulsa «Guardar columnas del expediente». Las columnas visibles aparecerán en ese orden en la tabla, la vista previa y el PDF final.</p>
    {customCount > 12 && <p role="status">Esta configuración anterior conserva {customCount} columnas propias. Para guardar cambios debes reducirlas a 12 o menos. Quitar una columna conserva sus valores guardados, pero agregarla otra vez no los recupera automáticamente.</p>}
    <fieldset disabled={busy || !editable}>
      {options.map((column, index) => <div className="row price-column-row" key={column.key}>
        <label className="checkbox"><input type="checkbox" checked={column.visible} onChange={event => update(column.key, { visible: event.target.checked })} />{column.label}</label>
        <div className="actions fit column-order-controls" role="group" aria-label={`Orden de la columna ${column.label}`}>
          <button type="button" aria-label={`Subir columna ${column.label}`} title="Subir columna" disabled={index === 0} onClick={() => move(index, -1)}>↑</button>
          <button type="button" aria-label={`Bajar columna ${column.label}`} title="Bajar columna" disabled={index === options.length - 1} onClick={() => move(index, 1)}>↓</button>
        </div>
        {column.key.startsWith('custom_') && <>
          <input aria-label={`Nombre de columna ${column.label}`} value={column.label} maxLength={80} onChange={event => update(column.key, { label: event.target.value })} />
          <button type="button" onClick={() => { if (window.confirm(`¿Quitar la columna «${column.label}»? Sus valores guardados se conservan, pero agregarla de nuevo no los recupera automáticamente.`)) change(options.filter(value => value.key !== column.key)); }}>Eliminar columna {column.label}</button>
        </>}
      </div>)}
      <label>Nombre de la nueva columna<input value={name} maxLength={80} onChange={event => setName(event.target.value)} placeholder="Marca, modelo, garantía…" /></label>
      <div className="actions">
        <button type="button" disabled={!name.trim() || customCount >= 12} onClick={() => {
          change([...options, { key: `custom_${crypto.randomUUID().replaceAll('-', '')}`, label: name.trim(), visible: true }]);
          setName('');
        }}>Agregar columna</button>
        <button type="button" className="primary" disabled={!dirty} onClick={() => { void save(); }}>Guardar columnas del expediente</button>
      </div>
    </fieldset>
  </details>;
}
