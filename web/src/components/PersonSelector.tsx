import { useState } from 'react';
import { Loading, Notice, useCore, useLoad } from '../ui.js';
import type { PageResult, Person } from '../types.js';
import CorePagination from './CorePagination.js';

export default function PersonSelector({ initial }: { initial?: Pick<Person, 'id' | 'full_name'> }) {
  const { api } = useCore();
  const [selected, setSelected] = useState(initial ?? null), [search, setSearch] = useState(''), [query, setQuery] = useState(''), [page, setPage] = useState(1);
  const result = useLoad(signal => api.request<PageResult<Person>>(`/api/v1/persons?q=${encodeURIComponent(query)}&page=${page}&page_size=20`, { signal }), [query, page]);
  const choices = result.data?.items ?? [];
  const options = selected && !choices.some(person => person.id === selected.id) ? [selected, ...choices] : choices;
  return <section aria-label="Seleccionar persona" className="stack">
    <label>Buscar persona<input type="search" maxLength={100} value={search} onChange={event => setSearch(event.target.value)} onKeyDown={event => { if (event.key === 'Enter') { event.preventDefault(); setPage(1); setQuery(search.trim()); } }} /></label>
    <button type="button" onClick={() => { setPage(1); setQuery(search.trim()); }}>Buscar persona</button>
    <Notice>{result.error}</Notice>
    {!result.data && !result.error && <Loading />}
    <label>Persona<select name="person_id" required value={selected?.id ?? ''} onChange={event => setSelected(options.find(person => String(person.id) === event.target.value) ?? null)}><option value="">Selecciona una persona</option>{options.map(person => <option key={person.id} value={person.id}>{person.full_name}</option>)}</select></label>
    <CorePagination data={result.data} page={page} change={setPage} />
  </section>;
}
