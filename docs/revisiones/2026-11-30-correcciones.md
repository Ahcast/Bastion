# Correcciones de la auditoría del 2026-11-30

El propietario autoriza corregir los errores, probar en entornos aislados, actualizar documentación, publicar en main y desplegar. El [informe original](2026-11-30-auditoria.txt) conserva la evidencia previa. No se modifica la separación frontend Bluehost / backend AWS / MySQL Bluehost. No se crean cuentas ni datos comerciales de prueba en producción.

## Correcciones verificadas

| Hallazgo | Corrección | Validación y alcance |
|---|---|---|
| A01 | Invalidación transaccional de credenciales restauradas, incluidos grants/tokens OAuth, enlaces de cuenta, desafíos, enrolamientos y códigos de recuperación; cancelación de correo con enlaces invalidados. | Pruebas MySQL aisladas aprobadas en CI para `79b1c29` y `444bc5a`: esquema real, revocación, reintento y rollback; conserva documentos y revocaciones anteriores. No se ejecutó una restauración de producción para esta corrección. |
| A02 | Invalidar generaciones antiguas al desactivar/reactivar y enrolar; limpiar credenciales y enlaces pendientes. | Regresión de activación/reactivación aislada. |
| A03 | Rechazar eliminación de plantillas usadas por expedientes enviados. | Eliminación rechazada sin modificar copia, versión ni descarga del PDF enviado. |
| A04 | Recuperación del administrador inicial mediante SMTP propio configurado. | Flujo bootstrap aislado; sin enviar correo real. |
| A05 | Guarda de cierre en formularios modales y bloqueo durante guardado; títulos accesibles únicos y liberación correcta del fondo al cerrar confirmaciones anidadas. | Regresiones de cierre por ×, Escape y fondo, conservación/descarte y escritura pendiente; QA aislada de la interfaz a 320, 390 y 1280 píxeles. |
| A06 | PUT SMTP único y atómico, validación puerto/TLS en servidor e interfaz; Android sustituye las tres operaciones parciales por el mismo contrato. | Regresiones de pares incompatibles, permisos, escritura conjunta y conservación del formulario ante error. Contrato y pruebas Android aprobados en CI para `79b1c29`; no se publica un APK estable. |
| A07 | Paginación de Personas, Usuarios, Bitácora y Envíos; selector de persona con búsqueda/paginación; edición Persona/rol mediante el PATCH existente. | Pruebas de páginas posteriores, conservación de selección y PATCH limitado a Persona/rol. |
| A08 | Reconciliar PDF huérfanos solo con exclusión de coordinador y comprobación de trabajador inactivo. | Broker ocupado/inactivo/error y flujo PDF aislado. |
| A09 | Límite servidor de doce columnas propias, manteniendo límites totales/visibles; lectura y renderizado compatibles con configuraciones históricas. | La interfaz avisa antes de una nueva escritura y permite reducir columnas con confirmación, sin borrar automáticamente valores de los ítems. Regresión de 19 columnas propias históricas reducidas a 12, con 23 columnas totales al guardar. |

Los contratos de cambio de correo y recuperación administrativa de TOTP, módulos futuros y distribución Android estable no se declaran implementados por esta corrección. La edición Persona/rol aprovecha el PATCH existente.

La consulta de diagnóstico agregada de A02 examinó dos cuentas y encontró cero códigos antiguos activos. No hizo falta modificar códigos históricos; la protección preventiva conserva sus pruebas de regresión.

## Validación disponible

- TypeScript y 212 pruebas frontend aprobadas. La QA de Chrome aislado a 320, 390 y 1280 píxeles verificó edición, confirmaciones, conservación de cambios, descarte y recuperación de la interacción sin desbordamiento.
- En CI para `79b1c29` aprobaron Android y MCP. Los ensayos de invalidación de credenciales restauradas con MySQL aislado aprobaron tanto para `79b1c29` como para `444bc5a`.
- La revisión `5d5ce6d` integra `70563b7` y `444bc5a` y corrige el tratamiento del origen opcional en la vista previa de Licitaciones. [Core checks 46580845294](https://github.com/Ahcast/Bastion/actions/runs/46580845294) terminó aprobado: formato, auditoría Rust, frontend, compilación, credenciales restauradas contra esquema real, workspace, integraciones MySQL de adjuntos/órdenes/facturas/licitaciones y PDF aislado.
- La caché de entidades descrita en O04 pasó sus pruebas de expiración, invalidación por importación y autorización. No se presenta como una medición de mejora global de rendimiento.

En A08, un trabajo huérfano puede quedar disponible para reintento al comprobar la exclusión del coordinador y la inactividad del trabajador. Si estaba subiendo a S3, la limpieza conserva una ventana de 15 minutos para no borrar un archivo mientras termina una transferencia anterior. Un broker ocupado, inaccesible o antiguo no se interpreta como inactivo. El alcance de exclusión es el único host de API acordado; no se declara compatibilidad automática con varias instancias.

## Operación

- O01: recarga systemd realizada y verificada sobre siete unidades; mismos estados y PID, NeedDaemonReload=no. Respaldo privado de definiciones y comprobantes en `/var/lib/bastion-deploy/audit-fixes-20261130/systemd/`.
- O02: se instalaron 48 actualizaciones, sin eliminar paquetes; APT terminó con código de salida 0. Después del reinicio se verificó el kernel `7.0.0-1018-aws`, readiness HTTPS 200 y todas las unidades operativas revisadas activas. Este mantenimiento del sistema operativo no acredita el despliegue de las correcciones de aplicación.
- O03: MySQL administrado por Bluehost permanece en 5.7.44-48; no se sustituye unilateralmente el motor ni se presume el soporte del proveedor.
- O04: caché del catálogo de entidades de Procesos implementada con vigencia de 30 segundos y validación aprobada. Conserva la consulta, colación y filtros; comprueba permisos en cada solicitud y detecta importaciones de otra instancia. No se atribuye una mejora medida de latencia en producción.
- O05: revisión del último trabajo Licitaciones (30 de noviembre, 18:06:06 Honduras) confirmó estado parcial, cuatro páginas, 51 vigentes y un pendiente. Ambos manifiestos y journal coinciden. `SuccessExitStatus=2 75` representa una finalización controlada, no cobertura completa; la API conserva el estado y la pantalla ya avisa «Extracción parcial». No se detectó ocultación que requiera corregir código ni se reejecutó Scout. La disponibilidad de las fuentes externas sigue siendo una dependencia operativa.
- O06: siguen pendientes de evidencia las reglas de Lightsail y las políticas de bloqueo público, cifrado y replicación de S3; la identidad disponible recibió AccessDenied al inspeccionarlas. No se presume que estén mal configuradas ni se altera la política externa de respaldo del propietario. Versionado y lifecycle a 30 días sí fueron comprobados. Las unidades históricas fallidas ya no aparecen después del mantenimiento; API continúa escuchando en loopback.

## Publicación

AWS y Bluehost publicaron `5d5ce6d126935ecead4b9c44278b67e7c0528dce` el 30 de noviembre de 2026, Honduras. Se preservó la publicación concurrente de la vista previa de ofertas y se verificó independientemente que incluía las correcciones de esta auditoría. El motor de restauración se actualizó después con el mismo fuente aprobado; se reinició únicamente su controlador, sin repetir el reinicio del API.

- Backend activo SHA-256 `5f8918a7aeeefc1af3350d0780f6f7119eedf6a05855fb2e258e9c7e69c031f0`; paquete `2494b7123f4a753e711b037bcd58590db1f790cf998500c69760f8d5cc24743b`. BUILD, todos los archivos de la entrega y el ejecutable de `/proc/<pid>/exe` coinciden con CI.
- Motor de respaldos SHA-256 `cf4c87ef6a8a79eae2d89c1124855ca908165097fa58efaf03de304efdb6bae7`; launcher PDF `ed4dd57974410a4dff3c2548a4c694514e94e37eaf63f37f957a7bf3d9e8eedd`. Controlador activo, socket privado y respuesta del protocolo comprobados; timer automático reactivado. La instalación excluye trabajos de respaldo concurrentes y conserva los helpers anteriores para reversión.
- Frontend paquete SHA-256 `1b67b83cbb5d0dd5a5d497da7be848593c53f8abf10fcbe39b0461879b3f8661`; se verificaron 54 recursos públicos y tres rutas SPA. Configuración de API, Apache/CSP y assets anteriores preservados. Respaldo Bluehost de 7 475 741 bytes, SHA-256 `fe776dce3e39228b41b25c1024f9299ff131a0e786817dfe95ae8b03c61a3a32`.
- Respaldo real previo en S3: `backups/bastion-backup-2026-11-30-225339.zip`, 65 896 284 bytes, SHA-256 `0ad3e91135bd42eac9f84f50f3832b59e66008ad42b0d9e333da9b0d0cb9543c`. Firma, checksums e inventario verificados; la descarga temporal se retiró. Se conserva también respaldo privado de configuración previo al mantenimiento del sistema.
- Readiness local y HTTPS 200 con MySQL; rutas privadas sin sesión 401; siete unidades operativas activas, sin recargas ni reinicio pendientes. Dieciséis hashes del esquema, índices, registros de migraciones y catálogo de módulos coincidieron antes/después. Sin DDL, cambios de activación ni datos de prueba en producción.

Los comprobantes privados están en `/var/lib/bastion-deploy/audit-fixes-20261130/` y `/var/lib/bastion-deploy/audit-helpers-5d5ce6d12693/`; las versiones y respaldos anteriores se conservan. Se corrigieron también los campos obsoletos del recibo de backend para reflejar su ejecutable real y su predecesor `c1b1b3c`.

Quedan fuera del cierre funcional A01–A09 el soporte/actualización del MySQL administrado y la evidencia de perímetro/replicación que requiere permisos externos (O03/O06), incluida la revisión de HSTS del dominio y su padre. Los módulos futuros y la migración histórica continúan según su alcance acordado; no se declaran terminados por esta auditoría.
