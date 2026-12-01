# Documentación del nuevo CastilloIT

- 2026-11-18: navegación web publicada en Bluehost desde `3896f00`, con CI aprobado, respaldo privado y comprobación en Chrome de módulos, enlaces directos, recarga y Atrás/Adelante. [Evidencia y alcance del despliegue](09-despliegue.md#rutas-web-publicadas--2026-11-18-honduras). El parche de correo en GitHub aún requiere publicación del backend AWS.

- 2026-11-18: por instrucción del propietario, se integra navegación por rutas en todos los módulos y secciones web con React Router: Atrás/Adelante, enlaces directos, permisos existentes y aviso de cambios sin guardar. Se conserva frontend estático Bluehost y API Rust AWS. Contrato, rutas y pruebas en [Navegación web](14-navegacion-web.md); publicación efectiva se registra en despliegue.

- 2026-11-17: entregado APK nativo Android 0.2.0 desde `b4b16f3`, con todos los módulos y conexión directa a la API. Android APK, Core checks y Scout aprobados; nueve pruebas por emulador Android 7/15/16, arranque sin navegador y HTTPS real. Corregida la confianza TLS en Android 7 mediante raíz oficial limitada a la API. Firma, BUILD y hashes cotejados. Ver [entrega y límites](09-despliegue.md#android-nativo-020--2026-11-17-honduras).

- 2026-11-17: el propietario aclara que Android debe ser una aplicación nativa, conectada directamente a la API, con todos los módulos. Se reemplaza TWA/Custom Tabs por Android Views y transporte HTTPS de primera parte. No se cambia la separación Bluehost/AWS/MySQL ni las reglas del servidor. Implementación y validación en [Android](13-android.md); los resultados de CI y entrega se registran por separado en despliegue.

- 2026-11-16: corregido en Android 0.1.1 el cierre de 0.1.0 por ausencia de `ManageDataLauncherActivity`. APK instalado y comprobado en emuladores Android 15/16: acceso real, reapertura y aviso sin navegador. Firma y hashes verificados. Desinstalar la Preview anterior por cambio de firma temporal. Ver [diagnóstico](13-android.md) y [entrega](09-despliegue.md).

- 2026-11-16: APK Android Preview instalable generado desde `bb5d2f2`, con firma y SHA-256 verificados, CI aprobado y 23 estados de diseño comprobados. Los ajustes para celulares se publicaron en Bluehost con respaldo y 53 recursos HTTPS cotejados. Conserva backend AWS y MySQL. Firma estable, asociación de dominio y pruebas en teléfono físico siguen pendientes. Ver [Android](13-android.md) y [evidencia de despliegue](09-despliegue.md).

- 2026-11-10 (Honduras): desplegadas en AWS las mejoras de seguridad y rendimiento del backend `e27376a677004b2e138324ac44bc9be5f6e5d2bc` y Cotizaciones 5. Respaldo completo con restauración verificada de 105 tablas; datos, orden de cotizaciones y activaciones conservados. HTTPS y consultas autenticadas de los módulos comprobados; frontend conservado. Véase la evidencia y los límites de verificación en [despliegue](09-despliegue.md).

- 2026-11-10: la regresión MySQL detectó que las alertas de Procesos necesitan conservar exclusión mutua para deduplicar correos; se mantiene también en la persistencia de PDF. La auditoría de dependencias comprueba el grafo de dependencias activas antes de aceptar la excepción temporal de SQLite opcional documentada en `08-seguridad-y-permisos.md`.

- 2026-11-10 (Honduras): mejoras de seguridad y rendimiento autorizadas tras revisión: Tokio corregido, revocación de recuperaciones pendientes al cambiar contraseña, admisión del login por IP y Argon2 fuera del runtime asíncrono, lecturas concurrentes con coordinación de activación, autorización consolidada e índice de fechas de Cotizaciones. Se conservan AWS/Bluehost/MySQL, permisos y reglas comerciales. Ver `08-seguridad-y-permisos.md`, `03-arquitectura-rust.md` y la preparación de publicación en `09-despliegue.md`.

- 2026-11-01 (Honduras): MCP y OAuth habilitados en AWS y frontend en Bluehost con backend y frontend `1b27ef1e575a50d04ee9fa1eefa5435e74b39228`; respaldo y restauración de prueba verificados. La primera versión consulta cotizaciones, facturas y órdenes de compra. Queda pendiente una prueba con usuario y cliente real. Ver `06-mcp.md` y `09-despliegue.md`.

- 2026-10-27: el usuario solicita permitir `.typ`, `.png` y `.jpeg` en Colaboración. `.png` y `.jpeg` ya estaban en la política predeterminada; se conserva su validación MIME. Se añade `.typ` como texto plano (`text/plain`), sujeto a los controles existentes contra scripts, HTML activo y ejecutables. No habilita ejecución de Typst ni añade funciones de plantillas de Licitaciones. Ver `modulos/colaboracion-y-archivos.md` y `modulos/colaboracion-implementacion.md`.

Este paquete convierte el análisis de la aplicación actual y las decisiones acordadas en una especificación para desarrollar la nueva aplicación en Rust.

Licitaciones: decisión posterior del usuario de definir valores globales en la pestaña Variables y emplear `#variables.nombre` en las plantillas. [Contrato y límites de Typst](modulos/licitaciones-variables-globales.md).

El 2026-10-28 se solicita ampliar Licitaciones a 100 MB por archivo y 1 GB por expediente, usar referencias para nuevos archivos de Colaboración y asociar plantillas Typst y variables a formularios. Se conservan las copias anteriores y la separación de infraestructura; ver [contrato](modulos/licitaciones-archivos.md#ampliación-solicitada-el-2026-10-28).

Licitaciones, ampliación autorizada el 2026-10-27: nombre editable y copias privadas de PDF/imágenes desde PC o Colaboración, conservando AWS/Bluehost/MySQL. [Contratos y publicación verificada](modulos/licitaciones-archivos-despliegue.md). No incorpora formularios precargados ni cierra PDF final, lotes/ítems o adjudicación.

## Documentos

La pestaña Licitación amplía Procesos con todas las fichas vigentes del escáner,
prioridad JICA/BID/UCP y correo para nuevas coincidencias.
[Contrato, comportamiento y preparación operativa](modulos/procesos-lista-corta.md).

| Archivo | Propósito |
|---|---|
| `00-vision-y-alcance.md` | Objetivo, límites y resultados esperados. |
| `01-aplicacion-actual-y-paridad.md` | Informe fuente: inventario de módulos, pantallas, campos, botones, flujos, API y hallazgos del sistema actual. |
| `02-core-y-ajustes.md` | Responsabilidades del core y ajustes centrales con aportaciones de cada módulo. |
| `03-arquitectura-rust.md` | Principios y estructura técnica objetivo. |
| `04-contrato-de-modulos.md` | Contrato para conectar módulos al core. |
| `05-api.md` | Reglas del contrato HTTP del core y módulos. |
| `06-mcp.md` | Registro y ejecución segura de herramientas MCP. |
| `07-datos-y-reglas.md` | Modelo de dominio, persistencia y reglas conocidas. |
| `08-seguridad-y-permisos.md` | Identidad, permisos, datos, archivos y controles para IA. |
| `09-despliegue.md` | Bluehost, AWS, MySQL, ambientes y conectividad. |
| `10-criterios-de-aceptacion.md` | Cómo revisar paridad y completar la implementación. |
| `12-direccion-visual.md` | Referencia visual elegida y sistema de diseño a derivar de ella. |
| `13-panel-inicio.md` | Inicio del Core, cinco áreas, navegación plegable y adaptación móvil. |
| `14-permisos-por-rol.md` | Matriz visual de permisos por rol, compatibilidad, conservación y autorización. |
| `adr/ADR-0002-frontend-react.md` | React + TypeScript + Vite y build estático para Bluehost. |
| `adr/ADR-0001-stack-inicial.md` | Decisión técnica del primer corte del Core. |
| `modulos/README.md` | Catálogo Legacy y ampliaciones nuevas identificadas por estado. |
| `modulos/licitaciones.md` | Arquitectura de Licitaciones, compatibilidad verificada y decisiones pendientes. |
| `modulos/licitaciones-infraestructura.md` | Primer corte local, contratos implementados, pruebas y pendientes operativos. |
| `modulos/licitaciones.openapi.yaml` | API de expedientes vacíos, esquemas publicados y valores de copias. |
| `modulos/licitaciones-propuesta-v1.2.md` | Documento fuente aportado para Licitaciones; se conserva sin cambios. |
| `modulos/_plantilla-modulo.md` | Plantilla común de especificación por módulo. |

Cada módulo del catálogo tendrá una ficha individual dentro de `modulos/`.

## Criterio de certeza

- **Confirmado en informe:** aparece en rutas, scripts o controladores analizados.
- **Por verificar:** el código compilado o estático no aclara la presentación o regla completa.
- **Pendiente de decisión:** requisito nuevo que debe definirse antes de implementarlo.

El informe se obtuvo de una copia de frontend Angular compilado y backend Laravel. No se validaron pantallas en una sesión activa ni se dispuso del esquema completo de producción. No interpretar los pendientes como ausencia de funcionalidad.

## Registro de decisiones

- 2026-11-11. El usuario solicita alta autónoma y mantenimiento seguro de clientes MCP. La entrada OAuth permite llegar a la revisión sin aprobación previa, pero no concede tokens. Después de login se verifican CIMD/retorno y aprobación administrativa, seguida del consentimiento individual. Se añaden conexiones activas propias y desconexión confirmada, con auditoría y errores seguros. Se mantiene el perfil CIMD público, PKCE S256, origen/CSRF y permisos Core. Ver `06-mcp.md`.

- 2026-11-11. El usuario retira «Mis solicitudes» de Clientes MCP. El historial de solicitudes, aprobaciones y rechazos permanece en la bitácora; Ajustes conserva el formulario de solicitud, los clientes autorizados y la cola administrativa pendiente. El frontend deja de consultar el historial personal.

- 2026-11-11. El usuario autoriza programación de correo de Cotizaciones desde MCP con confirmación humana, pruebas, push y despliegue. El agente prepara una propuesta inmutable y el usuario la revisa/confirma en Bastion mediante sesión y CSRF. Se reutilizan correo, PDF, adjuntos, permisos e idempotencia del módulo. Migración Core 12 para propuestas cifradas vinculadas a actor/grant y vencimiento de 15 minutos. Ver `06-mcp.md`. El estado de despliegue se verifica al instalar los artifacts.

- 2026-11-01: se solicita editar y eliminar clientes MCP desde Ajustes. La eliminación desactiva al cliente y revoca sus autorizaciones, sin borrar el historial; ver `06-mcp.md`.

- 2026-11-01: el usuario autoriza consultas MCP de Licitaciones y creación y edición de borradores. Para órdenes, autoriza usar Pendiente como etapa inicial, sin productos comprados ni entregas. Los alcances de escritura son independientes y requieren aprobación y consentimiento; ver `06-mcp.md`.

- 2026-10-28: el usuario autoriza editar facturas Enviadas; Pagado continúa sin edición y solo se eliminan borradores sin pagos. Se conserva número SAR, pagos y datos fiscales capturados. Ver `modulos/facturas-acciones.md`.
- 2026-10-27: el usuario confirma número SAR solo al marcar como enviado y la regla inicial de inmutabilidad, posteriormente modificada el 2026-10-28. Se completan las acciones de Facturas con pagos, clonación y documentos privados. Autoriza reutilizar la credencial MySQL existente únicamente para la migración 5, con respaldo previo, sin cuentas/privilegios nuevos ni credenciales persistentes. Ver `modulos/facturas-acciones.md`.

- 2026-10-27: el usuario fija para Licitaciones 20 MB por archivo de entrada y acepta 500 MB como tope técnico del expediente completo y del PDF final, por separado, cuando sea necesario acotarlos. El PDF final no está sujeto al límite individual de entrada; se mantiene el requisito de más de 100 páginas y no se fija máximo de páginas. Se documenta MB decimal y validación de bytes reales. Los topes no cambian la política global de Colaboración: requieren adaptar y verificar renderer/almacenamiento/transporte, cuyos límites actuales son menores. Presupuestos de memoria/tiempo/concurrencia y contabilización del historial siguen pendientes. Ver [límites de Licitaciones](modulos/licitaciones.md).

- 2026-10-27: el usuario aclara que una licitación puede superar las 100 páginas. Se incorpora esa capacidad a la ficha y aceptación con índice automático/foliado completo; no se aprueba un máximo de 100 páginas ni otro tope definitivo. Los límites pendientes son peso por archivo/expediente/PDF, píxeles, tiempo/memoria y concurrencia, a dimensionar con muestras reales y mediciones. Ver [capacidad y PDF](modulos/licitaciones.md).

- 2026-10-27: el usuario completa las reglas de Licitaciones: incorporará formularios legales y formatos económicos uno por uno a la biblioteca; el Administrador del sistema aprueba/publica las plantillas y el usuario solo edita valores de variables. Crear el único borrador de factura vinculado requiere adjudicación registrada. Todo el PDF se folia, incluidas portada e índice, con índice automático. Solo se permite eliminar el expediente/oferta en Borrador; Enviada no se elimina. Se actualizan ficha, contratos y aceptación; los detalles de cada plantilla, límites técnicos, demás transiciones y correcciones posteriores conservan su definición pendiente. Esta regla de borrado es de Licitaciones y no cambia la política global de Facturas. Ver [decisiones vigentes](modulos/licitaciones.md).

- 2026-10-27: a solicitud del usuario se revisa `BASTION_Licitaciones_Lineamientos_Arquitectura.md` v1.2 contra `origin/main` (`17b95a0`) y se incorpora Licitaciones como ampliación documental nueva, sin atribuirle paridad Legacy ni disponibilidad. La ficha identifica las extensiones pendientes de Colaboración (plantillas/versiones/variables), PDF (paquetes aprobados/ensamblado/foliado) y Facturas (puerto de adjudicación → borrador). Se recomienda reutilizar `document-flows`; no se aprueban campos, cuotas, fórmulas, multitenencia ni ejecución de `.typ` subidos. El usuario confirma copias visibles solo dentro del expediente, ausencia de requisito de conservar firmas digitales y un único borrador por adjudicación. Formularios, cálculos, permisos/settings, límites y demás preguntas conservan estado pendiente. Se preserva la propuesta fuente, infraestructura actual y aplazamiento de MCP. No implica implementación, migración, despliegue o activación. Ver [revisión y decisiones](modulos/licitaciones.md).

- 2026-10-25: el usuario autoriza completar y activar el registro general de Gastos únicamente para el Administrador del sistema. El cotejo de ExpensesComponent/GastosController confirma HNL, factura de 50 caracteres, registro compartido, resumen filtrado, secuencia de redondeo y borrado lógico. Se corrigen edición y persistencia con migración 2, se añade cálculo previo en Rust y pruebas propias en MySQL 5.7 aislado. El código `a7757d3` pasó CI `40169034037` y los artifacts se verificaron en staging privado AWS/Bluehost; la instalación de la migración 2 y la activación aún están pendientes. Los pendientes de integración e histórico se conservan. Ver `modulos/gastos-implementacion.md`.

- 2026-10-24: a solicitud del usuario inicia el primer corte local de Gastos: registro general, persistencia propia, API y pantalla. HNL, cálculo/redondeo, permisos y límites técnicos se identifican como decisiones provisionales; la asociación con órdenes/facturas, migración Legacy, MCP y paridad visual siguen pendientes. Ver `modulos/gastos-implementacion.md`.

- 2026-10-24: Se confirma ejecución manual del pipeline completo de Scout desde Ajustes > Procesos a cualquier hora, en segundo plano, con autorización, auditoría y protección contra concurrencia. Ver [contrato](modulos/procesos-scout-manual.md).

- 2026-10-23: Ajustes SAR desplegados en AWS/Bluehost desde `a85bca73` tras CI exitoso, respaldo y verificación HTTPS. Sin migraciones ni datos fiscales de ejemplo; configuración y módulos existentes conservados. Disponible para ingresar rango, fecha límite, factura actual y texto SAR en Ajustes de Facturas o Core > Empresa y SAR. Ver `17-empresa-sar.md`.

- 2026-10-23: el usuario solicita completar la numeración SAR. Se agregan rango autorizado, fecha límite, factura actual y texto SAR en Ajustes > Facturas y Core > Empresa y SAR, con configuración global única, administración exclusiva, estado calculado en Rust y control de edición simultánea. No emite ni consume numeración. Ver `17-empresa-sar.md`.

- 2026-10-23: el usuario autoriza habilitar conversiones desde Cotizaciones. El servicio interno document-flows coordina transacciones entre los contratos propietarios de Cotizaciones, Órdenes y Facturas. No es un módulo de navegación. Factura única por origen y borrador a crédito 30 días según Legacy; Órdenes pide número/destino y rechaza incompatibilidades sin perder datos. Ver modulos/cotizaciones-conversiones.md.

- 2026-10-23: Facturas desplegado en AWS/Bluehost desde `f6c5a1d` tras CI exitoso, respaldo privado y migración propia 1. Se verifican salud HTTPS, 35 archivos públicos y preservación de 43 tablas existentes. Disponible sin activar; ítems sin tracking ni comentarios. Ver `modulos/facturas-implementacion.md`.

- 2026-10-23: corrección solicitada de Procesos → Cotización: una línea por ítem analizado de Scout con su cantidad, en lugar de filas originales que agrupan varios productos. No usar descripción ni items_fuente como línea genérica. Se conserva el aviso no bloqueante. El usuario indica continuar la publicación; ver `modulos/procesos-cotizacion.md`.

- 2026-10-23: Facturas adopta los lineamientos de frontend de Cotizaciones: listado compacto, buscador único de cliente manual/catálogo, generales, ítems en tabla adaptable y notas/totales separados. El servidor valida la selección y conserva la instantánea del cliente. Se mantiene el menú de nueve acciones y el alcance de borradores sin emisión fiscal. El usuario autoriza subir este corte al repositorio; ver `modulos/facturas-implementacion.md`.

- 2026-10-23: el usuario confirma para Facturas un botón desplegable por fila con Ver, Editar, Marcar como enviado, Ingresar pago, Clonar, PDF, Nota de entrega, Emitir Recibo y Eliminar, en ese orden. El corte actual conecta Ver/Editar y muestra las demás opciones deshabilitadas hasta implementar sus casos de uso; no se amplían permisos ni se dan por definidas reglas pendientes. Ver `modulos/facturas-implementacion.md`.

- 2026-10-22: a solicitud del usuario comienza Facturas con un corte local de borradores sin emisión ni numeración fiscal. Listado/editor, cálculo comercial puro reutilizado de Cotizaciones, inversión/gastos, permisos y auditoría del Core, idempotencia y control de versión. Las reglas aún pendientes de pagos, numeración, envío y corrección no se presumen resueltas. Se incorpora desactivado y sin ajustes editables; no se declara completo ni desplegado. Ver `modulos/facturas-implementacion.md` y `modulos/facturas.openapi.yaml`.

- 2026-10-23: el usuario solicita Convertir a cotización desde Procesos: entidad como cliente manual, expediente como referencia e ítems con cantidades originales de Scout. Abre un borrador en el editor y usa el guardado normal. Recordatorio informativo inline, sin confirmación ni bloqueo, con enlace al original. Cantidades no verificables quedan vacías y no se inventan. Ver `modulos/procesos-cotizacion.md`.

- 2026-10-23: el usuario solicita adjuntar varios archivos en Cotizaciones y abrir PDF en el navegador sin descarga automática. Se implementa almacenamiento privado mediante el Core, control de revisiones y adjuntos incluidos en correo según Legacy; límites técnicos documentados en modulos/cotizaciones-acciones.md. No cambia la separación de despliegue.

- 2026-10-23: el usuario aporta el logo de Castillo IT para cotizaciones, facturas y notas de entrega. Firma/sello se aplican a cotizaciones en la parte inferior izquierda, a la altura de subtotales/totales. Los recursos originales son privados y compartidos por el Core; no se publican en GitHub ni en Bluehost. Ver `15-identidad-documental.md`; las plantillas PDF de los módulos pendientes conservan su estado de implementación.

- 2026-10-22: el usuario confirma incorporación incremental de Scout aunque el rastreo o análisis del ciclo queden parciales. Se valida una publicación atómica finalizada con SHA-256 y total completo; solo se incorporan filas con extracción completa, análisis confirmado y hash vigente. Pendientes, errores y extracciones incompletas se difieren sin borrar ni sobrescribir históricos, marcas o notas. La interfaz informa filas diferidas; un fallo de autenticación de IA sigue necesitando corrección y no se interpreta como análisis exitoso.

- 2026-10-22: Ajustes > Procesos muestra como información de solo lectura los reportes main/scout/combiner/clasificador de Scout, última ejecución, estado por etapa, contadores y análisis IA. Usa consulta/ver del módulo activo, consulta cada 60 segundos y no ejecuta scripts ni importaciones. Archivos y campos acotados, sin JSON crudo ni excepciones/configuración. Sustituye la ficha estática dentro del Core; ver `modulos/procesos-implementacion.md`.

- 2026-10-22: el usuario confirma menú por cotización con Ver, Editar, Marcar como enviado, conversiones, Aprobar, Clonar, PDF, correo y Eliminar. Ambas conversiones quedan visibles y deshabilitadas hasta desarrollar sus módulos. PDF usa el diseño Legacy como referencia para Typst y correo conserva destinatarios/copias/mensaje y programación. Empresa, compilación PDF, almacenamiento privado y SMTP siguen como servicios del Core. Implementación y condiciones de habilitación: `modulos/cotizaciones-acciones.md`.

- 2026-10-22: por autorización del usuario se publica el primer corte técnico de Cotizaciones en GitHub y luego AWS/Bluehost. El código `78743be` pasó CI con MySQL 5.7, se respaldaron base/frontend y se aplicaron dos migraciones. Cotizaciones queda disponible pero sin activar; Procesos y sus 835 registros se conservaron. Ver la evidencia y pendientes en `modulos/cotizaciones-implementacion.md`.

- 2026-10-22: corrección de Procesos: mostrar solo recepción estrictamente futura por fecha y hora exactas; conservar vencidos en el histórico. Estadísticas globales de la importación independientes de filtros y vencimiento. Nuevos por semana usa la primera incorporación en Bastion mediante inserted/created_at de recibos confirmados, no primera detección de Scout. Ver `modulos/procesos-implementacion.md`.

- 2026-10-22: se coteja la copia Legacy indicada por el usuario para Cotizaciones. Se corrigen defaults a 30 días/ISV15, vigencia 0..3650, longitudes y contacto del usuario creador. Se implementan contador COT, lista de estados y cálculo decimal con la secuencia de redondeo del backend. La vista previa invoca Rust para coincidir con el guardado; no se redistribuyen residuos ni se incorporan controles de exoneración ausentes en la UI activa. Ver `modulos/cotizaciones-paridad.md`; validación contable y despliegue siguen pendientes.

- 2026-10-22: comienza el corte local de borradores. Registro `cotizaciones`, ledger de migraciones propio, DTO decimales y escritura transaccional con auditoría, idempotencia y concurrencia. Se amplía la allowlist a IDs separados por comas. La paridad comercial y settings siguen pendientes; ver `modulos/cotizaciones-implementacion.md`. No se despliega ni migra la base remota.

- 2026-10-22: Procesos adopta detalle expandido dentro de la fila según la referencia HTML del usuario, estadísticas de nuevos por semana y entregas de tres días en hora de Honduras, y filtros compactos con entidad no municipal, búsqueda de contenido fuente/expediente, orden de recepción/puntuación y checks. Las estadísticas usan todos los resultados filtrados; se deriva primera detección en UTC para agregación. No se añaden permisos ni settings. Ver `modulos/procesos-implementacion.md` y su OpenAPI.

- 2026-10-22: el usuario confirma que el botón Actualizar de Procesos incorpora el maestro local de Scout y después recarga la consulta. Se elimina Importar CSV y la recepción de archivos por HTTP; Exportar CSV conserva su comportamiento. La nueva operación POST de actualización no recibe rutas ni CSV, requiere sesión, CSRF y `procesos/importacion/editar`, verifica el manifiesto y audita al usuario que la solicita. La recepción periódica opcional conserva su identidad técnica independiente.

- 2026-10-22: se confirma entrega local de Scout y Bastion en el mismo servidor, desde `/var/lib/bastion-scout/maestro.csv` y su `main.json`. Un trabajador del backend verifica finalización, SHA-256 y cantidad de filas, y reutiliza el importador transaccional con identidad interna del Core limitada a `procesos/importacion/editar`. No se expone un endpoint nuevo ni se usan cuentas humanas o credenciales de red. Se admite el formato actual `resumen`/ítems numerados conservando compatibilidad con la entrega anterior. Ver `modulos/procesos-entrega-local.md`.

- 2026-10-21: el usuario confirma que Personas, Usuarios, Roles y permisos y Mi cuenta pertenecen a Ajustes. El menú principal conserva Inicio, los módulos habilitados y un único acceso Ajustes. Mi cuenta está disponible para cada usuario autenticado; Personas conserva sus permisos y Usuarios/Roles/Core siguen reservados al Administrador. La ubicación no modifica la autorización del API.

- 2026-10-21: el usuario confirma conservar todos los procesos y dejar la depuración pendiente. Ajustes > Procesos presenta la fuente Scout, la conservación total y el alcance compartido de marcas/notas como política informativa del primer corte; no se agregan controles editables ni borrado automático. Una política configurable o una acción de purga requiere definición posterior.

- 2026-10-21: el usuario confirma marcas De interés y notas compartidas por todos los usuarios del módulo Procesos. Se persisten separadas del CSV de Scout, se conservan al importar y se editan con control de versión para evitar sobrescrituras entre usuarios.

- 2026-10-21: primer corte de Procesos separado en `crates/modules/procesos`, con migraciones y ledger `_procesos_migrations` propios. `migrate` aplica primero Core y después Procesos; `serve` solo sincroniza disponibilidad y no crea tablas. La allowlist `BASTION_ALLOWED_MODULES` queda vacía por defecto; permite `procesos` después de sus migraciones, y el administrador controla su activación. Los endpoints vuelven a comprobar disponibilidad y permisos y se bloquean al desactivar sin borrar datos. La entrada manual usa el cliente CSRF común; MCP y recepción automática esperan sus contratos de identidad.

- 2026-10-21: comienza Procesos como primer módulo de negocio, con publicación y validación primero en GitHub. El usuario confirma como entrada el CSV maestro de `bastion-scout` después de su análisis IA; el contrato se verifica en su repositorio y se documenta en `modulos/procesos-implementacion.md`. El CSV del crawler anterior no define el nuevo importador. Settings, alcance de marcas/notas y purga siguen pendientes de definición explícita.

- 2026-10-21: frontend y API instalados en el ambiente de pruebas con HTTPS y MySQL TLS verificado. Las notas de operación, IPs, cuentas y rutas reales se conservan localmente fuera del repositorio público.

- 2026-10-21: el usuario confirma React + TypeScript estricto y Vite para el frontend del Core y módulos. Se compila como archivos estáticos para Bluehost, con Node únicamente en desarrollo/CI. Se mantiene Rust en AWS y MySQL en Bluehost. Se migra con paridad funcional y visual, carga por pantallas y cliente API/CSRF común; primero documentación, después GitHub validado y finalmente Bluehost. La decisión y sus límites se registran en `adr/ADR-0002-frontend-react.md`.

- 2026-10-21: se corrige el enrolamiento TOTP del frontend para mostrar QR SVG generado localmente, además de la clave manual. Se incluye `qrcode-generator` 2.0.4 bajo MIT en `web/vendor/`; la URI y la clave no se envían a servicios QR externos. El mismo componente visual se reutiliza en el cambio de autenticador, cuyo endpoint sigue pendiente de implementación. Se verifica la decodificación exacta de tres URI de prueba con un lector independiente y la alternativa manual ante fallo del generador. La corrección de archivos estáticos se publica en Bluehost con respaldo previo.


- 2026-10-21: se confirma por SSH de solo lectura que Lightsail usa Ubuntu 24.04.4, arquitectura x86_64 y glibc 2.39. El pipeline genera el ejecutable de release en Ubuntu 24.04 para `x86_64-unknown-linux-gnu`, después de formato y pruebas, con dependencias fijadas por `Cargo.lock`. Publica un artifact con procedencia y SHA-256; esta etapa prepara el paquete sin instalar ni iniciar servicios en Lightsail.

- 2026-10-21: el usuario confirma `bastion.castilloit.net` y una instancia AWS Lightsail para las pruebas; MySQL permanece en Bluehost. Solicita por ahora únicamente publicar el código existente en `https://github.com/Ahcast/Bastion/`, directamente en `main`, sin crear ramas de desarrollo ni desplegar servicios. El workspace Rust se publica en la raíz y el frontend en `web/`. La compilación y validación de conectividad/despliegue siguen pendientes.

- La aplicación se organiza en un core y módulos conectables.
- El core conserva sus funciones y aloja una sección central `Ajustes`.
- `Ajustes` incluye `Mi cuenta`, con perfil, credenciales SMTP personales, seguridad, dispositivos confiables y sesiones del usuario autenticado; el acceso actual al perfil se conserva.
- El Core inicial no agrega preferencias de apariencia por usuario; `Mi cuenta` cubre perfil, seguridad, sesiones y credenciales para enviar correo.
- En `Ajustes`, Empresa/SAR y el endpoint/puerto/TLS del servidor SMTP son configuración global del Core y exclusivos del Administrador. Cada usuario configura solo su correo y contraseña SMTP para autenticarse en ese servidor. Los envíos programados usan las credenciales del usuario que los programa.
- Cada módulo registra allí su propia sección de settings; declara el alcance de sus valores (global, empresa o usuario) y los permisos `ver`/`editar`.
- Todos los ajustes del Core son exclusivos del Administrador del sistema; los módulos definen permisos para sus propias secciones de settings.
- Los ajustes de módulo usan permisos `ver`/`editar` por rol, módulo y alcance; los roles nuevos comienzan sin acceso y el Administrador del sistema conserva acceso total.
- Los settings de Core y módulos se almacenan en una tabla común por módulo/alcance/clave/versión, con JSON validado por Rust y secretos cifrados.
- El core aloja la infraestructura común de API y MCP; cada módulo aporta sus operaciones/capacidades.
- La IA interactiva del primer release usa identidad delegada del usuario conectado, respeta sus permisos y queda auditada bajo ese usuario; las cuentas de servicio quedan para automatizaciones futuras.
- La IA usa OAuth Authorization Code + PKCE, alcances mínimos y revocación de aplicaciones conectadas desde `Ajustes > Mi cuenta`.
- El Administrador del sistema aprueba qué clientes IA pueden iniciar conexiones OAuth y define el máximo de alcances por cliente; después cada usuario consiente alcances dentro de ese máximo y sus propios permisos. Un usuario puede solicitar ampliarlo; si se aprueba, debe volver a consentir los nuevos alcances. El usuario puede solicitar habilitar un cliente no autorizado, pero no obtiene conexión hasta la aprobación del Administrador y el consentimiento individual. La solicitud queda en la cola de Ajustes y genera un correo para todos los Administradores activos, enviado al servidor SMTP global con las credenciales del Administrador activo designado en Ajustes; no hay credencial transaccional compartida. Si un aviso falla, se conserva en Ajustes, muestra el error y permite reintentar. Si una solicitud se aprueba, el usuario ve Aprobada en Ajustes y recibe correo para completar OAuth y autorizar sus alcances; no obtiene acceso hasta dar su consentimiento. Si se rechaza, ve el estado, recibe correo y puede solicitarlo de nuevo más adelante. La aprobación administrativa no concede acceso a datos y cualquier ampliación de alcances requiere nuevo consentimiento. Si el Administrador retira la aprobación de un cliente, se revocan inmediatamente todas sus conexiones, grants y tokens de usuario. Si quita un alcance de su máximo, revoca solo los grants y tokens afectados y exige que sus usuarios vuelvan a consentir para reconectar.
- El primer release busca admitir cualquier cliente que cumpla el perfil MCP/OAuth definido, con autorización previa del Administrador y validación de interoperabilidad; no se fija una lista de marcas. CIMD es el registro principal; DCR solo se usa si una integración validada necesita compatibilidad heredada. Los cambios de ficha CIMD bloquean nuevas conexiones hasta revisión y aprobación administrativa.
- MCP remoto se publica desde AWS mediante Streamable HTTP sobre HTTPS.
- MCP opera sin estado de protocolo; cada llamada se autentica y autoriza, mientras que los grants OAuth se administran y revocan por separado.
- Sus access tokens duran 15 minutos; los refresh tokens son rotatorios, duran hasta 15 días y exigen nueva autorización con TOTP al vencer; desactivación, cambio de contraseña y revocación manual invalidan la conexión.
- La API se especifica primero en OpenAPI; `/api/v1` es el prefijo propuesto. Adopta errores RFC 9457, paginación acotada, autorización por objeto/campo, idempotencia para operaciones con efectos repetibles y `ETag`/`If-Match` para evitar sobrescrituras. La interfaz usa sesión por cookie segura en el host del API; los clientes externos/IA usan identidades separadas con alcance mínimo. Rutas y cuotas concretas se completan por operación en `05-api.md`.
- Los PDFs se generarán con Typst mediante un servicio compartido del core; los módulos aportan los datos y documentos de su dominio. La integración y gestión de plantillas se definirán antes de implementar.
- Despliegue acordado: frontend Bluehost, backend/API/MCP AWS, base MySQL Bluehost.
- Decisión técnica del primer corte Core: workspace Cargo con `crates/core`, `crates/api`, `crates/mcp` y `apps/server`; `tokio` + `axum` + `tower-http` para el servidor HTTP y `sqlx` MySQL con TLS `VerifyIdentity`. CORS acepta un único origen exacto configurado, el cuerpo HTTP general se limita a 1 MiB y el pool MySQL se mantiene acotado. MCP y los flujos de autenticación no se consideran implementados en este corte; se añadirán según sus contratos antes de exponer operaciones de usuario.
- Bluehost usa MySQL 5.7; el Core inicial y sus migraciones deben ser compatibles con esta versión. Se puede usar el tipo nativo `JSON` para settings con validación de contenido en Rust. Confirmar la versión de mantenimiento exacta, TLS y acceso remoto del plan. MySQL 5.7 está en Sustaining Support de Oracle desde octubre de 2023; revisar con Bluehost la ruta de actualización antes de producción.
- PDFs generados con Typst y adjuntos se guardan en almacenamiento privado de objetos en AWS; acceso público deshabilitado y autorización comprobada por el Core. No caducan mientras exista el registro asociado; al borrar el registro con permiso, confirmación y auditoría, se eliminan sus archivos. Servicio y respaldo quedan por definir técnicamente.
- Protección perimetral propuesta: Cloudflare Free como DNS/proxy/WAF para `bastion.castilloit.net` y `api.bastion.castilloit.net`; MySQL sigue directo entre AWS y Bluehost y requiere su propio control de IP/TLS. Las limitaciones del plan se documentan en `09-despliegue.md`.
- Salida SMTP: el Administrador configura un servidor global; el usuario no controla el host/puerto/TLS ni puede enviar overrides. El backend conecta únicamente al host global configurado, valida/pinea su IP pública y TLS, y bloquea redes internas y metadatos; AWS restringe el egreso SMTP a los puertos aprobados y a CIDR estables cuando existan. Esto elimina la selección de destino desde una cuenta de usuario y reduce el riesgo residual por error o compromiso administrativo.
- Lineamientos de seguridad de prioridad alta acordados para el core: límites por operación y cuenta, límites perimetrales con Cloudflare Free más cuotas del backend, permisos por operación/objeto para UI/API/MCP, conexión AWS–MySQL restringida y verificada, y controles de sesión/CSRF. El detalle normativo está en `08-seguridad-y-permisos.md` y se refleja en arquitectura, contratos y criterios de aceptación.
- Estrategia de lanzamiento: desplegar y probar el Core solo en servidores; después incorporar y validar un módulo por release. Se confirma un backend Rust común y habilitación de módulos por ambiente; el mismo artefacto se ejecuta con Core solo o con los módulos habilitados. Artefactos independientes o carga dinámica quedan fuera del primer release.
- Habilitación de módulos: despliegue limita qué módulos están disponibles en cada ambiente; el Administrador del sistema activa o desactiva los permitidos desde `Ajustes > Core > Módulos`. Se valida inclusión, allowlist y migraciones; los cambios quedan auditados y desactivar conserva datos.
- Seguridad de acceso acordada: TOTP en app autenticadora al iniciar sesión desde equipo nuevo/no reconocido o IP nueva/no reconocida, y cada 15 días aunque `Mantenerme loggeado` conserve abierta la sesión. Tras validar TOTP se renueva la confianza por hasta otros 15 días. La IP se registra como señal de riesgo/auditoría.
- El usuario puede cambiar su TOTP desde Mi cuenta con contraseña y TOTP vigentes; se verifica el nuevo enrolamiento, se regeneran los códigos de recuperación y se revocan sesiones/dispositivos. No puede desactivar TOTP.
- Sesiones y cuenta: sesión normal expira tras 24 horas de inactividad; `Mantenerme loggeado` no tiene expiración por inactividad ni absoluta, pero exige TOTP cada 15 días. El usuario puede ver y revocar dispositivos de confianza; las IP se conservan 30 días. La recuperación de TOTP usa códigos de recuperación de un solo uso.
- Usuarios y roles del Core: un usuario tiene un rol; solo el Administrador del sistema gestiona usuarios, roles y permisos. Core inicia con ese rol y los roles personalizados empiezan sin permisos. Usuarios nuevos reciben una invitación de un solo uso por correo que vence en 24 horas.
- El backend impide eliminar, desactivar o quitar el rol al último Administrador del sistema activo.
- Historial de acceso/IP: 30 días. Bitácora de acciones administrativas y de negocio: 1 año; su vencimiento no elimina los registros de negocio.
- El Administrador del sistema consulta eventos de auditoría en `Ajustes > Core > Bitácora`, de solo lectura y con filtros por fecha, actor, módulo, acción y resultado.
- Zona horaria del sistema: `America/Tegucigalpa` para presentación y tareas programadas; las marcas de tiempo se guardan en UTC y no hay selección por usuario.
- El rol Administrador del sistema tiene permisos completos sobre Core y todos los módulos habilitados.
- El rol Administrador del sistema no puede eliminarse, renombrarse ni perder permisos desde la interfaz.
- El Administrador debe asignar un rol antes de enviar la invitación a un usuario.
- Cada usuario debe vincularse a una Persona existente y cada Persona puede vincularse a una sola cuenta; el backend y MySQL garantizan la relación uno a uno.
- El Administrador puede reasignar la Persona de una cuenta en cualquier estado solo a una Persona libre; cada cambio queda auditado.
- Desactivar una cuenta bloquea nuevos accesos y revoca inmediatamente sesiones y dispositivos confiables; la reactivación requiere autenticación normal con TOTP según corresponda.
- La observación al desactivar o reactivar es opcional; ambas acciones se auditan.
- Las cuentas se conservan y se desactivan; no se eliminan definitivamente desde la aplicación.
- La Persona permanece vinculada a la cuenta desactivada y solo se libera mediante una reasignación auditada a una Persona libre.
- Desactivar una cuenta con invitación pendiente invalida el enlace; al reactivarla se emite una invitación nueva.
- Contraseñas: mínimo 8 caracteres, sin reglas obligatorias de combinación ni vencimiento periódico; cambio por solicitud o alerta. La recuperación usa enlace de un solo uso al correo registrado. Invitaciones y recuperación usan el servidor SMTP global con las credenciales personales del administrador que creó la cuenta.
- El correo nuevo de acceso debe confirmarse antes de sustituir al actual; hasta entonces se conserva el correo vigente para acceso y recuperación.
- El cambio de correo propio desde Mi cuenta requiere revalidar contraseña y TOTP antes de iniciar la confirmación.
- Cambiar el correo de otra cuenta requiere que el Administrador revalide contraseña y TOTP y que el usuario destinatario confirme la dirección nueva.
- Al completar el cambio, se avisa al correo anterior mediante un mensaje de seguridad sin enlaces de acción.
- Protección de acceso por fallos: tras 3 fallos consecutivos se notifica al administrador y se aplican pausas progresivas que duplican su duración (30, 60, 120 minutos...) hasta 24 horas; un inicio correcto reinicia el contador. El bloqueo automático no es indefinido.
- Las alertas de bloqueo se envían a todos los Administradores del sistema activos: una por incidente al activarse el primer bloqueo, con una nueva alerta si transcurren 24 horas sin incidentes.
- Si se introducen 3 códigos TOTP incorrectos, se invalida ese desafío y se vuelve al login; los límites TOTP por cuenta/IP son independientes del bloqueo progresivo de contraseña.
- El desafío TOTP posterior a la contraseña vence a los 5 minutos.
- Los intentos TOTP se limitan a 10 fallos por cuenta o 30 por IP en 15 minutos; alcanzar cualquiera activa pausa de 15 minutos en ese alcance, aparte del bloqueo de contraseña.
- La activación de cada cuenta exige configurar TOTP y guardar los códigos de recuperación antes de acceder a módulos.
- Si se pierden el autenticador y todos los códigos de recuperación, un Administrador puede restablecer TOTP tras verificar identidad; el usuario debe enrolarse de nuevo antes de acceder.
- Esa verificación administrativa se realiza presencialmente en la oficina y se registra quién la hizo y cuándo.
- La primera cuenta se crea con un asistente web de configuración protegido por código secreto temporal; el asistente se desactiva después de crear el primer Administrador del sistema.
- El enlace de recuperación de contraseña es de un solo uso y vence en una hora.
- Cualquier cambio o recuperación de contraseña revoca todas las sesiones y dispositivos confiables; se requiere iniciar sesión de nuevo con TOTP.
- En `Ajustes > Mi cuenta > Sesiones`, el usuario ve sus sesiones activas, identifica la actual y puede revocarlas; se permiten hasta dos simultáneas.
- Cada sesión muestra dispositivo/navegador, IP, fecha de inicio, última actividad y si es la sesión actual.
- Se permiten hasta dos sesiones activas por usuario (PC y móvil). Un tercer acceso, sólo después de completar contraseña y el segundo factor requerido, reemplaza atómicamente la sesión más antigua por fecha de inicio e ID; la otra permanece activa. Las sesiones vencidas no ocupan cupo. La sesión reemplazada recibe aviso al siguiente intento de uso.
- El usuario puede consultar su historial de accesos de los últimos 30 días, con fecha, IP, dispositivo y resultado.
- Tras un acceso exitoso desde un dispositivo nuevo se intenta enviar aviso al correo registrado con las credenciales SMTP del usuario; si no están configuradas o falla el envío, se registra y no bloquea el acceso.
- Si falla SMTP al enviar invitaciones o recuperaciones, el Core muestra el error y permite reintentar cuando se corrijan las credenciales del administrador creador o la configuración SMTP global; no utiliza otra cuenta como respaldo.
- Si falla una invitación inicial, se conserva el usuario en estado `Invitación pendiente`; sus 24 horas de validez empiezan cuando un reenvío logra entregarse.
- Diseño recomendado de confianza del dispositivo: token aleatorio revocable en cookie protegida, almacenando su hash en el servidor; una huella de navegador convencional no se usa como único mecanismo de confianza.
- Tras completar TOTP, el dispositivo se registra automáticamente como confiable por hasta 15 días; el usuario recibe aviso y puede revocar la confianza desde Ajustes.
- Personas: únicamente el nombre completo es obligatorio; DNI, país y género son opcionales y se validan si se proporcionan. El DNI es único cuando se informa.
- Matriz de permisos confirmada: `ver`, `editar` (incluye crear, actualizar y comandos de dominio no destructivos) y `eliminar`. El backend aplica el mismo permiso por operación y objeto en UI, API y MCP.
- 2026-10-22: se corrige la lectura del identificador opcional de roles personalizados al cargar el catálogo tras iniciar sesión y al administrar usuarios. Un valor SQL nulo identifica un rol personalizado válido; no concede administración. Se comprueban contraseña, TOTP, dispositivo confiable, catálogo sin permisos, asignación explícita y desactivación en MySQL 5.7 de pruebas.
- Facturas: estados `Borrador`, `Enviado` y `Pagado`; un pago parcial conserva `Enviado` y saldo cero determina `Pagado`. La condición exacta de envío y la corrección posterior siguen pendientes.
- Credenciales: contraseñas con Argon2id; tokens aleatorios opacos guardados solo como hashes; semillas TOTP y contraseñas SMTP personales cifradas con cifrado autenticado y claves protegidas/rotables mediante AWS KMS. Códigos de recuperación se consumen una sola vez; refresh tokens OAuth rotan y detectan replay. Los parámetros completos están en `08-seguridad-y-permisos.md`.
- Roles y Pantallas: el backend valida todas las entradas y relaciones, con nombres normalizados/únicos, límites explícitos y restricciones en MySQL para evitar duplicados concurrentes; no se confía en validación del frontend.
- El catálogo de módulos de primera etapa se deriva de `01-aplicacion-actual-y-paridad.md`.

- 2026-10-22: el usuario confirma sustituir el editor JSON de permisos por una matriz visual con columnas Ver, Crear y editar (una sola casilla del permiso existente editar) y Eliminar independiente; se conserva el contrato, los permisos adicionales y la administración exclusiva del Administrador del sistema. Ver 14-permisos-por-rol.md.

- 2026-10-22: primera versión de Clientes cotejada con formulario/controlador Legacy: siete campos, búsqueda, catálogo paginado, alta con merge y edición con versión. Permisos y auditoría del Core. El usuario autoriza publicar sin ajustes editables y con su sección en Ajustes indicando el pendiente. Ver modulos/clientes-implementacion.md. No se migra el catálogo Legacy ni se habilita borrado/MCP.

- 2026-10-22: Clientes publicado en GitHub y desplegado en AWS/Bluehost desde `c86e8142763bea59adcad7dfb442daa4e96a3526`, tras CI exitoso (46 pruebas Rust y 42 frontend), artifacts verificados y respaldos privados. Migración propia aplicada; datos y módulos existentes conservados. Clientes queda disponible, desactivado hasta su activación administrativa. Salud HTTPS y hashes públicos comprobados; ver evidencia y límites en `modulos/clientes-implementacion.md`.

- 2026-10-23: Inicio consume resúmenes reales de Procesos y Cotizaciones por sus permisos existentes. Mes/Año/Todo, Actualizar, recepciones vigentes, estados e importes registrados; calendario de Honduras, errores parciales y presentación móvil. Core comparte contrato/calendario y cada módulo conserva sus consultas. No requiere migración. Ver [16-dashboard-modulos.md](16-dashboard-modulos.md).

- 2026-10-23: continúa Órdenes de compra con listado/filtros, editor y cálculo cotejado del Legacy. El usuario confirma agregar el catálogo de destinos en Ajustes > Órdenes de compra; alta/renombrado como ampliación autorizada, propiedad del dominio de Órdenes y permisos destinos/ver/editar. Registro ordenes_compra desactivado, migraciones propias, idempotencia, versiones y auditoría; cliente manual como instantánea. Archivos, proveedores, clonación, eliminación, conversiones y MCP siguen pendientes. Publicado en GitHub y desplegado en AWS/Bluehost desde 59a8057 con CI exitoso, respaldo y migración propia verificados; disponible sin activar. No se migran datos Legacy. Ver modulos/ordenes-de-compra-implementacion.md y su OpenAPI.
- 2026-10-23: el usuario confirma que los ítems de Facturas no llevan tracking ni comentarios. Se retiran del editor y del contrato; los borradores anteriores siguen siendo legibles y estos campos se omiten al responder y guardar. Ver modulos/facturas-implementacion.md.

- 2026-10-24: Colaboración incorpora archivos de empresa/personas, búsqueda, vista previa/descarga, política editable y papelera configurable. El usuario acuerda 50 MiB, formatos ofimáticos/imágenes/ZIP, MIME real y bloqueo de scripts/ejecutables. Publicado y desplegado desde `14b1bf6` con ambos workflows exitosos, migración aditiva y datos existentes verificados. Permanece fuera de la allowlist y desactivado: falta conceder `ListBucketVersions` acotado a S3 y completar la validación del bucket/proxy antes de activar. Ver `modulos/colaboracion-implementacion.md`.
- 2026-10-24: El usuario confirma que Colaboración será el Drive de la empresa y tendrá su propio prefijo raíz `colaboracion/` dentro del bucket compartido del Core, con ramas de empresa y personas. La implementación ya genera claves bajo esos prefijos; se registra el alcance aquí y en la ficha del módulo.
- 2026-10-24: se completa el primer corte de Proveedores y se publica el código `2ef93c5` (workflow `40151489770`, CI exitoso) en GitHub, AWS y Bluehost. Migración 1 aplicada con respaldo privado; las 53 tablas previas y la activación de otros módulos se preservaron. Cuatro tablas nuevas vacías, readiness 200. Se incluye en `BASTION_ALLOWED_MODULES`, disponible pero `enabled=0`; sin importación Legacy. Bluehost verifica 40 archivos y conserva `config.js`, `.htaccess` y assets anteriores. Ver `modulos/proveedores-implementacion.md`.

- 2026-10-26: el usuario autoriza expresamente desplegar Gastos usando el acceso MySQL existente, igual que en Facturas y Cotizaciones. Para este despliegue se permite reutilizar la credencial del operador únicamente en el proceso puntual de migrate, con respaldo privado previo y comparación de los datos existentes. No se crean cuentas ni se cambian privilegios, y MYSQL_MIGRATOR_* no se persiste en el servicio. Esta excepción operativa no cierra el pendiente general de separar la credencial de ejecución de la credencial de migraciones.

- 2026-10-26: se instalaron los artifacts de `a7757d3` (CI exitoso `40169034037`) en AWS y Bluehost. La versión previa inmediata era `d5e7ac5`, incluida en este release. Se verificaron respaldo privado de MySQL y frontend, conservación de las 61 tablas existentes y sus datos, y conservación de la activación de los demás módulos. Migraciones de Gastos 1 y 2 correctas; `deleted_at` incorporado, `gastos` permitido en el ambiente y disponible con `enabled=0`, pendiente de activación desde Ajustes por un Administrador. Readiness HTTPS 200, API anónima 401, 41 archivos frontend verificados en disco y 39 recursos públicos comprobados por HTTPS (se excluyen los dos .htaccess). Cero registros de gastos y cero permisos del módulo para otros roles; no se importaron datos Legacy ni se crearon registros de negocio sintéticos. Se preservaron config.js, .htaccess y assets anteriores para caché. Se utilizó el acceso MySQL existente autorizado por el usuario sólo para el proceso puntual de migración, sin crear cuentas, cambiar privilegios ni persistir variables de migrador.

- 2026-10-26: El 2026-10-26 se permitió y activó Colaboración sobre la release vigente `a7757d3`, con respaldo privado de configuración y las 61 tablas, sin modificar binarios, esquema ni estados de los otros ocho módulos. La identidad del backend pasó escritura/lectura con integridad, AES256, rechazo anónimo 403 y eliminación de dos versiones y un marcador del objeto sintético exacto bajo `colaboracion/empresa/`, sin residuos. Se añadió `colaboracion` a la allowlist, se verificó la migración ya instalada y se registró la activación operativa con actor de sistema en auditoría. Estado final `1/1/1`; salud HTTPS 200, frontend y chunk de Colaboración verificados y API anónima 401. Se conserva el pendiente de prueba integral autenticada y de carga máxima por el proxy. Ver `modulos/colaboracion-implementacion.md`.

- 2026-10-26: se reconcilia la copia local con `origin/main`, conservando un respaldo recuperable del historial y archivos previos. Los módulos y correcciones ya publicados se toman de la versión vigente; Reportes se reincorpora como cambio acotado. Se corrige el estado obsoleto de `AGENTS.md` y se documenta sincronización y respaldo antes de publicar. No cambia la arquitectura Bluehost/AWS/MySQL.

- 2026-10-26: Inicio incorpora resúmenes de Órdenes de compra, Facturas y Gastos junto con Procesos y Cotizaciones. Cada módulo aplica su permiso de lectura y calcula los datos en su propio servicio. Gastos conserva totales por moneda; Facturas limita el resumen a borradores existentes. No requiere migraciones ni agrega reglas de negocio.


- 2026-10-26: Reportes publicado desde `02c1d89` y desplegado en producción con autorización del usuario, CI exitoso `40430689605` y artifacts verificados. Migración propia 1 aplicada; las 61 tablas previas conservan datos y esquema y el total pasa a 63. Backend AWS y frontend Bluehost verificados por HTTPS; los demás módulos y permisos se preservan. Disponible con `enabled=0`, pendiente de activación administrativa. Se autoriza reutilización puntual del acceso MySQL existente sólo en `migrate`, sin persistir variables de migrador ni cambiar privilegios. Se conservan respaldos privados y pendientes de paridad. Ver [alcance y evidencia](modulos/reportes-implementacion.md) y [despliegue](09-despliegue.md).

- 2026-10-26: acciones de Órdenes: clonación y archivo privado por producto según Legacy; conversión a borrador vinculado de Facturas, sin emisión fiscal. Véase [alcance y contrato](modulos/ordenes-de-compra-acciones.md).

- 2026-10-26: el usuario corrige la utilidad: total de venta menos ISV menos inversión total (productos y gastos). Se aplica a Órdenes y Facturas, incluida su conversión; las migraciones propias 4 corrigen sólo la utilidad derivada de documentos y recibos existentes.

- 2026-10-27: despliegue verificado de 50efa7e en AWS/Bluehost: acciones de Órdenes y utilidad sin ISV, ensayo de restauración de 63 tablas, migraciones 4/4/2 y conservación de datos y estados. Véase docs/09-despliegue.md.

- 2026-10-27: el usuario autoriza desarrollar Licitaciones como infraestructura y rechaza campos/formularios iniciales: los incorporará según se necesiten. Se implementan crate/registro/migraciones propios, API, expediente vacío, biblioteca de esquemas de captura en Colaboración con publicación exclusiva del Administrador, copias independientes y edición de valores tipados. No hay reglas económicas ni recursos precargados. Esquemas publicados no son código Typst aprobado; archivos, lotes/ítems, PDF, adjudicación/Facturas y settings editables siguen pendientes. No se modifican hosts, IAM ni activación. Ver [alcance implementado](modulos/licitaciones-infraestructura.md) y [OpenAPI](modulos/licitaciones.openapi.yaml).

- 2026-10-27: a solicitud del usuario se publica y despliega en AWS la infraestructura de Licitaciones desde 0d951d5, con CI aprobado, artefacto verificado y restauración de prueba de 69 tablas. Se conservan sus datos y estados; ocho tablas nuevas, total 77. Disponible y desactivado, sin formularios ni datos de negocio sintéticos. Frontend Bluehost pendiente de publicación independiente. Ver [despliegue verificado](modulos/licitaciones-despliegue.md).

- 2026-10-28: para la composición de Licitaciones se prepara un proceso Rust separado, sin red y sin credenciales, con raíz privada y límites de recursos por trabajo. La instantánea de autorización sigue a cargo de la API; QPDF, Typst y el inspector se ejecutarán dentro del aislamiento. Es trabajo de desarrollo, sin servicio instalado ni despliegue; falta integrar y verificar el aislamiento completo. Ver [primeros formularios](modulos/licitaciones-primeros-formularios.md).

- 2026-10-28: lotes BID/STD, variables y orden del expediente se desplegaron desde df7ed34, con CI, respaldo y migración 6 verificados. Generación PDF y conexión del trabajador aislado siguen pendientes. El almacenamiento temporal para un expediente de 1 GB debe estar en disco, no en la partición temporal de /run; véase docs/09-despliegue.md.

- 2026-10-28: el usuario amplía el límite independiente del PDF final de Licitaciones a 1.000.000.000 bytes; el almacenamiento y la generación de ese tamaño siguen pendientes de implementación y verificación.

- 2026-10-29: la integración del PDF de Licitaciones se prepara como cola persistente con versión del expediente, trabajador aislado y socket local autenticado por credenciales del sistema. El almacenamiento privado existente conserva el resultado; la descarga verifica tamaño, huella, versión y permisos de referencias. Los dos formularios legales iniciales se seleccionan por expediente. El despliegue y la verificación integral siguen pendientes.

- 2026-10-29: `d6e82df` despliega la cola y el trabajador de PDF de Licitaciones en AWS y el frontend en Bluehost, con CI integral aprobado, respaldo, restauración de prueba de 85 tablas y migración 7. El backend y los servicios aislados están activos y los recursos públicos se verificaron por HTTPS. Quedan pendientes la prueba autenticada del flujo real y la medición cercana al límite de 1 GB. Ver [despliegue](09-despliegue.md).


- 2026-11-01: para el perímetro de salida MCP se prepara una tabla nftables independiente por UID, porque UFW está deshabilitado en AWS. Se conserva la política general del firewall y se verifican bloqueo, conectividad permitida y reversión en una red aislada. Véase [MCP](06-mcp.md).

## Respaldo integral de datos

El Core centraliza la administración de copias y recuperación mediante un trabajador privado persistente en AWS. Se conserva frontend Bluehost y MySQL Bluehost. Véase [alcance, recuperación y límites](18-respaldo-mysql.md).

- 2026-11-06: se define el flujo de adjudicación parcial de Licitaciones a un único borrador revisado de Facturas. El usuario selecciona ítems/cantidades, elige cliente de catálogo y captura precios e impuestos. Los propietarios conservan sus contratos y document-flows coordina la operación atómica. Véase [adjudicaciones](modulos/licitaciones-adjudicaciones.md).

## Historial del sistema anterior

El 2026-11-06 el usuario confirma que el traslado de datos históricos del sistema anterior a Bastion queda pendiente. El cierre operativo actual usa los datos de Bastion. Los cambios de esquema para funciones nuevas se evalúan por separado y no importan ese historial.

## Bajas y telemetría confirmadas el 2026-11-09

Clientes y proveedores se archivan y salen del catálogo activo. Los vínculos y las instantáneas de documentos existentes se conservan. Órdenes de compra permite archivar únicamente registros pendientes sin factura, entrega ni archivos. Las bajas requieren permiso eliminar, versión vigente y auditoría. La consulta operativa de solicitudes continúa en el journal de Lightsail.

## Nombres de PDF — 2026-11-11

Las descargas de Cotizaciones usan su número; las de Facturas, su número fiscal; las de Licitaciones, el nombre del expediente. Nota de entrega y recibo añaden su tipo al número de factura. Los borradores sin número fiscal usan `proforma-<id>`. El Core normaliza los nombres para archivos y la API conserva Unicode en la descarga de expedientes. Véanse las fichas de [Cotizaciones](modulos/cotizaciones-acciones.md), [Facturas](modulos/facturas-acciones.md) y [Licitaciones](modulos/licitaciones.md). Por corrección del usuario, las acciones existentes abren el PDF privado con nombre mediante Content-Disposition inline; se retiran los botones de descarga añadidos. Esta entrega sustituye el Blob de las vistas generadas y reutiliza el almacenamiento existente.

El ajuste quedó activo en AWS y Bluehost con la revisión `5b744a3a1dc2e7eb8cee0bed2c67098d7018d471`, con CI aprobado y verificación de hashes del ejecutable y de 47 archivos públicos. La evidencia y los límites de comprobación se registran en [Despliegue](09-despliegue.md).

- 2026-11-11: Órdenes incorpora selección de proveedor por producto mediante el catálogo de Proveedores y puerto de dominio; comentario compacto en columna independiente, compatible con órdenes anteriores y sin migración de esquema.

## Base contable simple — 2026-11-16

Marco autoriza iniciar Contabilidad con catálogo, períodos, asientos y balance en HNL para una operación de poco volumen. Gastos, Facturas y Órdenes exponen puertos de lectura autorizados; Contabilidad prepara propuestas revisables y conserva la versión del origen. El Core mantiene registro, identidad, activación y auditoría. No se amplía MCP. El inventario físico, fichas de activos y cálculo de planilla quedan como etapas posteriores sencillas; las cuentas correspondientes ya forman parte de la plantilla. Véase [alcance, controles y límites](modulos/contabilidad.md).


El primer corte de Contabilidad quedó publicado y activo el 2026-11-16 con `ca7e3d1`: 64 cuentas, período `2026-11` abierto y ningún saldo inventado; acceso inicial sólo para Administrador del sistema. [Evidencia y límites](09-despliegue.md#contabilidad-publicada-y-activa--2026-11-16-honduras).

## Dos sesiones simultáneas — 2026-11-16

Decisión autorizada: ampliar el límite a dos para PC y móvil. El bloqueo transaccional del usuario serializa los accesos; un tercer acceso completo reemplaza la sesión más antigua. Se mantienen expiración, CSRF por sesión, TOTP, revocación individual y global por acciones de seguridad. La revalidación TOTP sólo renueva el dispositivo identificado por su cookie e IP. No requiere migraciones ni cambios de frontend. La verificación de seguridad usa bases desechables de CI, sin cuentas ni registros de prueba en producción.

## Decisión de navegación — 2026-11-20

A solicitud del propietario, se habilita abrir módulos y secciones de Ajustes en pestañas independientes mediante enlaces HTML reales. Se mantienen rutas, permisos, sesión y guardas de salida. Ver [trabajo en varias pestañas](14-navegacion-web.md#trabajo-en-varias-pestañas--2026-11-20).

Publicado en Bluehost el 2026-11-20 con `71d210c`: enlaces nativos del menú, Ajustes e Inicio, 199 pruebas frontend aprobadas y apertura simultánea de Cotizaciones/Facturas verificada en Chrome. [Comprobante y respaldo](09-despliegue.md#navegación-en-varias-pestañas-publicada--2026-11-20-honduras).

## Cierre operativo del alcance publicado — 2026-11-20

Por autorización de Marco se actualizó el backend a `71d210c`, se comprobó correo autenticado con recepción confirmada y se ensayó recuperación integral real en aislamiento. Se verificaron 112 tablas, 104 objetos, 10 archivos locales y 41 documentos comerciales con sus cálculos; controles de CSRF/permisos y PDF aprobados. No se crearon cuentas ni datos de prueba en producción y se retiró el entorno temporal. La migración histórica permanece pendiente por decisión del propietario. [Estado vigente, alcance y evidencia](21-cierre-operativo-produccion.md).

## Menú lateral automático — 2026-11-28

El menú inicia oculto en computadora y celular y se cierra al seleccionar un módulo. El botón ☰ permite abrirlo nuevamente. Se conservan permisos, guardas de cambios sin guardar y enlaces en nuevas pestañas. Ver [comportamiento del menú](14-navegacion-web.md#menú-lateral-automático--2026-11-28).


## Inicio: facturas con saldo pendiente — 2026-11-29

A solicitud del propietario se sustituye el indicador obsoleto «Borradores de factura». El conteo anterior incluía todos los estados y estaba mal rotulado. El resumen ahora considera únicamente facturas emitidas no eliminadas con saldo mayor que cero, respetando fecha/período y permisos. Presenta saldo por cobrar y número fiscal. [Contrato del dashboard](16-dashboard-modulos.md). No requiere migraciones ni modifica facturas o pagos.


## Inicio: foco en facturas emitidas — 2026-11-29

Ajuste confirmado por el propietario: la tarjeta principal cuenta facturas emitidas (Enviado y Pagado), incluidas las liquidadas. Debajo conserva importes, saldo pendiente, estados, gráfico de monto facturado y tabla reciente. Sustituye la decisión inmediatamente anterior de mostrar sólo facturas con saldo. Período, permisos y exclusión de borradores/eliminadas se mantienen. [Contrato vigente](16-dashboard-modulos.md).


## Orden de columnas de oferta económica — 2026-11-29

El propietario solicita reordenar columnas y conservar ese orden en el PDF. El editor añade controles ↑/↓ accesibles, también táctiles. El orden se guarda en la lista existente de columnas del expediente y lo usan todos los lotes, la vista previa y el PDF final. No cambia la arquitectura, el formato persistido ni los permisos. [Reglas de columnas](modulos/licitaciones.md#columnas-de-listas-de-precios-por-expediente).


## Correcciones de auditoría — 2026-11-30

Por instrucción del propietario se corrigen primero las credenciales recuperadas/reactivadas y la conservación de expedientes enviados, después los defectos funcionales de la auditoría. Las pruebas usan fixtures y bases aisladas; no crean cuentas ni documentos de prueba en producción. Se conserva la arquitectura AWS/Bluehost/MySQL y la migración histórica sigue pospuesta. El estado por hallazgo, validación y publicación se registra en [seguimiento de auditoría](revisiones/2026-11-30-correcciones.md). Construir o probar no equivale a desplegar.
