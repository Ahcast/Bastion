export type FormSection = 'legal' | 'economica' | 'tecnica';
export function changesDdpPricing(before: unknown, after: unknown) { return before !== after && (before === 'jica' || after === 'jica'); }
export type VariableKind = 'text' | 'integer' | 'decimal' | 'date' | 'boolean';
export interface FormVariable { key: string; label: string; kind: VariableKind; required: boolean }
export interface FormDefinition { title: string; section: FormSection; variables: FormVariable[]; template_source_id?: number }
export interface GlobalVariable { key: string; label: string; kind: VariableKind; value: string | boolean | null }
export interface PublishedForm { id: number; revision: number; hash: string; definition: FormDefinition }
export type FormValues = Record<string, string | boolean>;
export interface FormCopy { id: number; source: PublishedForm; values: FormValues; legacy_values?: FormValues; missing_required: string[] }
export interface PriceColumn { key: string; label: string; visible: boolean }
export interface Expedient { id: number; name: string; version: number; state: string; forms: FormCopy[]; variables?: GlobalVariable[]; initial_forms?: string[]; price_columns?: PriceColumn[] | null }
export interface ExpedientSummary { id: number; name: string; version: number; state: string }
export interface TenderPage<T> { items: T[]; page: number; page_size: number; has_more: boolean }
export const sectionLabels: Record<FormSection, string> = { legal: 'Documentación legal', economica: 'Oferta económica', tecnica: 'Especificaciones técnicas' };
export const kindLabels: Record<VariableKind, string> = { text: 'Texto', integer: 'Entero', decimal: 'Decimal', date: 'Fecha', boolean: 'Sí / No' };

// Never parse decimal money with Number or inject schema values as HTML/code.
export function fieldValue(kind: VariableKind, value: string): string | boolean {
  return kind === 'boolean' && value !== '' ? value === 'true' : value;
}
export function missingLabels(copy: FormCopy): string[] {
  return copy.missing_required.map(key => copy.source.definition.variables.find(v => v.key === key)?.label ?? key);
}
