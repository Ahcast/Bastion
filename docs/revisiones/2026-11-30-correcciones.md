# Correcciones de la auditoría del 2026-11-30

El propietario autoriza corregir los errores, probar en entornos aislados, actualizar documentación, publicar en main y desplegar. El [informe original](2026-11-30-auditoria.txt) conserva la evidencia previa. No se modifica la separación frontend Bluehost / backend AWS / MySQL Bluehost. No se crean cuentas ni datos comerciales de prueba en producción.

## Cambios preparados

| Hallazgo | Corrección | Validación requerida |
|---|---|---|
| A01 | Invalidación transaccional de credenciales restauradas, incluidos grants/tokens OAuth, enlaces de cuenta, desafíos, enrolamientos y códigos de recuperación; cancelación de correo con enlaces invalidados. | Esquema real y credenciales sintéticas en MySQL 5.7 aislado; conserva documentos y revocaciones anteriores. |
| A02 | Invalidar generaciones antiguas al desactivar/reactivar y enrolar; limpiar credenciales y enlaces pendientes. | Regresión de activación/reactivación aislada. |
| A03 | Rechazar eliminación de plantillas usadas por expedientes enviados. | Eliminación rechazada sin modificar copia, versión ni descarga del PDF enviado. |
| A04 | Recuperación del administrador inicial mediante SMTP propio configurado. | Flujo bootstrap aislado; sin enviar correo real. |
| A05 | Guarda de cierre en formularios modales y bloqueo durante guardado. | Cierre, descarte, mantener cambios y diálogo anidado. |
| A06 | PUT SMTP único y atómico, validación puerto/TLS en servidor e interfaz. | Pares incompatibles y escrituras parciales rechazados; solo administrador. |
| A07 | Paginación de Personas, Usuarios, Bitácora y Envíos; selector de persona con búsqueda/paginación. | Acceso a páginas posteriores y conservación de selección. |
| A08 | Reconciliar PDF huérfanos solo con exclusión de coordinador y comprobación de trabajador inactivo. | Broker ocupado/inactivo/error y flujo PDF aislado. |
| A09 | Límite servidor de doce columnas propias, manteniendo límites totales/visibles. | Configuraciones inválidas rechazadas antes de guardar. |

Los contratos de cambio de correo y recuperación administrativa de TOTP, módulos futuros y distribución Android estable no se declaran implementados por esta corrección. La edición Persona/rol aprovecha el PATCH existente.

## Operación

- O01: recarga systemd realizada y verificada sobre siete unidades; mismos estados y PID, NeedDaemonReload=no. Respaldo privado de definiciones y comprobantes en `/var/lib/bastion-deploy/audit-fixes-20261130/systemd/`.
- O02: índice APT actualizado; simulación propone 48 actualizaciones, sin paquetes eliminados ni nuevos. Instalación/reinicio aún no realizados al preparar este registro.
- O03: MySQL administrado por Bluehost permanece en 5.7.44-48; no se sustituye unilateralmente el motor ni se presume el soporte del proveedor.
- O04/O05/O06: observaciones de latencia, cobertura de fuentes y políticas externas requieren evidencia específica; no se confunden con fallos funcionales corregidos.

## Publicación

Pendiente de CI y despliegue. El cierre registrará revisión, resultados, hashes, respaldo, configuración preservada y límites restantes.
