import { useState } from 'react';
import { useRouteRecord, useRouteState, booleanRoute, pageRoute, findPagedRecord } from '../routing.js';
import { message } from '../api.js';
import { Dialog, Form, Heading, Loading, Notice, Table, useCore, useLoad } from '../ui.js';
import type { Field } from '../ui.js';
import type { PageResult, Role, UserRecord } from '../types.js';
import CorePagination from '../components/CorePagination.js';
import PersonSelector from '../components/PersonSelector.js';
export default function Users() {
  const { api, notify } = useCore();
  const [inviting, setInviting] = useRouteState('invitar', false, booleanRoute), [page, setPage] = useRouteState('pagina', 1, pageRoute);
  const [edit, setEdit] = useRouteRecord<UserRecord | null>('registro', null, (id, signal) => findPagedRecord<UserRecord>(api, '/api/v1/admin/users', id, signal));
  const [query, setQuery] = useState(''), [busy, setBusy] = useState(false);
  const result = useLoad(signal => api.request<PageResult<UserRecord>>(`/api/v1/admin/users?q=${encodeURIComponent(query)}&page=${page}&page_size=50`, { signal }), [query, page]);
  const act = async (id: number, enabled?: boolean) => { if (busy) return; setBusy(true); try { await api.request(`/api/v1/admin/users/${id}${enabled === undefined ? '/invitation' : ''}`, { method: enabled === undefined ? 'POST' : 'PATCH', body: enabled === undefined ? undefined : { enabled } }); result.reload(); } catch (error) { notify(message(error)); } finally { setBusy(false); } };
  return <><Heading title="Usuarios" description="Cuentas vinculadas a una Persona y un rol." action={<button className="primary" disabled={busy} onClick={() => setInviting(true)}>Invitar usuario</button>} />
    <Form fields={[{ name: 'q', label: 'Buscar por nombre o correo', maxLength: 100 }]} submit="Buscar" onSubmit={async values => { setPage(1); setQuery(values.q ?? ''); }} />
    <Notice>{result.error}</Notice>{result.data ? <><Table columns={['Persona', 'Correo', 'Rol', 'Estado', 'Acción']} rows={result.data.items.map(user => [user.person_name, user.email, user.role_name, user.status, <div className="actions"><button disabled={busy} onClick={() => setEdit(user)}>Editar persona y rol</button><button disabled={busy} onClick={() => void act(user.id, user.status === 'disabled')}>{user.status === 'disabled' ? 'Reactivar' : 'Desactivar'}</button>{user.status === 'invitation_pending' && <button disabled={busy} onClick={() => void act(user.id)}>Reenviar</button>}</div>])} /><CorePagination data={result.data} page={page} change={setPage} /></> : !result.error && <Loading />}
    {edit ? <UserEditor user={edit} close={() => setEdit(null)} done={() => { setEdit(null); result.reload(); }} /> : inviting && <UserEditor close={() => setInviting(false)} done={() => { setInviting(false); result.reload(); }} />}
  </>;
}
function UserEditor({ user, close, done }: { user?: UserRecord; close: () => void; done: () => void }) {
  const { api, notify } = useCore();
  const roles = useLoad(signal => api.request<Role[]>('/api/v1/admin/roles', { signal }));
  const fields: Field[] = [{ name: 'role_id', label: 'Rol', required: true, options: [{ value: '', label: 'Selecciona un rol' }, ...(roles.data ?? []).map(role => ({ value: role.id, label: role.name }))] }, ...(!user ? [{ name: 'email', label: 'Correo', type: 'email', required: true, maxLength: 254 }] : [])];
  return <Dialog title={user ? 'Editar persona y rol' : 'Invitar usuario'} close={close}><Notice>{roles.error}</Notice>{user && <p>{user.email}</p>}{roles.data ? <Form fields={fields} initial={user ? { role_id: user.role_id } : {}} submit={user ? 'Guardar cambios' : 'Crear y enviar'} onSubmit={async values => {
    const body = { person_id: Number(values.person_id), role_id: Number(values.role_id), ...(!user ? { email: values.email } : {}) };
    await api.request(user ? `/api/v1/admin/users/${user.id}` : '/api/v1/admin/users', { method: user ? 'PATCH' : 'POST', body });
    notify(user ? 'Persona y rol actualizados.' : 'Solicitud de invitación procesada. Revisa el estado del envío.'); done();
  }}><PersonSelector initial={user ? { id: user.person_id, full_name: user.person_name } : undefined} /></Form> : !roles.error && <Loading />}</Dialog>;
}
