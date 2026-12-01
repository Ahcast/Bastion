# Despliegue del Core

## Android nativo 0.2.0 — 2026-11-17, Honduras

Por aclaración expresa del propietario, se reemplazó el contenedor TWA por una aplicación Java/Android Views conectada directamente a la API. El commit entregable es `b4b16f378553249a4538470c4fde02868ae02df5`. Incluye pantallas de todos los módulos del catálogo y Ajustes, sesión/TOTP, formularios nativos, partidas, cálculos del servidor, archivos y visor PDF. La navegación respeta el catálogo de acceso; la autorización final sigue en el Core. No se instala ningún cambio en Bluehost, AWS ni MySQL.

[Android APK aprobado](https://github.com/Ahcast/Bastion/actions/runs/44202854570): compilación, lint, firma, contratos reproducibles y pruebas del mismo APK en Android 7/API 24, Android 15/API 35 y Android 16/API 36. En los tres se deshabilitó Chrome, se comprobaron arranque/reapertura con controles Android propios y ausencia de WebView, y se ensayó pantalla de 320 dp con fuente al 130 %. Cada emulador aprobó nueve pruebas: acceso/TOTP, todos los módulos, escritura de cliente, formularios de documentos y contabilidad, permisos, CSRF/idempotencia/cifrado, cotización desde proceso, confirmación de respaldos y visor PDF, además de la conexión anónima HTTPS real. Las operaciones autenticadas usan fixtures; no se inició sesión con una cuenta real ni se modificaron datos comerciales en producción. Se cotejaron los ZIP de evidencia y se revisaron capturas de acceso, módulos y PDF.

La prueba HTTPS detectó la ausencia de ISRG Root X1 en Android 7. Se incorporó el certificado público oficial, con huella verificada, sólo para el dominio exacto de la API; se mantienen comprobaciones de cadena, vigencia y nombre. El ensayo real pasó después en las tres versiones. Ver [procedencia del certificado](../android/CERTIFICATES.md).

El APK `bastion-0.2.0-preview.apk` pesa 88 944 bytes; SHA-256 `38416ef8058782bc8c85d7e73347292672d75ea803c54502a71c56c08f568196`. ZIP oficial `db3bf6aa60f516cc4bcb2624349b86abef27fa306b614c9eaf2483a04f21ca99`; certificado de desarrollo SHA-256 `3d4c74be83b6d658eec672ba9a297be0e038e4af485c159b840c3a0c474f29ee`. Firma APK v2, versión `0.2.0-preview`/3, paquete `net.castilloit.bastion.preview`, mínimo 24 y target 36. Se cotejaron BUILD y todos los checksums antes de copiar el instalable a `output/android/`. Los DEX contienen la Activity y formularios nativos, sin WebView ni Browser Helper.

[Core checks del mismo commit aprobado](https://github.com/Ahcast/Bastion/actions/runs/44202854575): formato, seguridad de dependencias Rust, frontend/autenticación, pruebas del workspace, integraciones aisladas y compilación del ejecutable. Scout aprobado. Se conservaron los cambios locales ajenos y el respaldo previo a la sustitución del contenedor.

Para instalar, desinstalar la Preview anterior si su firma difiere. Los datos comerciales permanecen en el servidor. Requiere Internet; carga móvil hasta 20 MiB, sin borradores persistidos al terminar el proceso Android. No se probó el teléfono físico ni una sesión real del propietario. No se publicó en Google Play; firma permanente pendiente para distribución estable. El release sin firmar y el APK de instrumentación no son la entrega instalable. Ver [alcance Android](13-android.md).

## Android 0.1.1: cierre al abrir corregido — 2026-11-16

La primera Preview se cerraba antes de mostrar una pantalla. El [ensayo de reproducción](https://github.com/Ahcast/Bastion/actions/runs/43937719377) instaló 0.1.0 en Android 15 y capturó `IllegalArgumentException`: Browser Helper intentaba activar `ManageDataLauncherActivity`, ausente del manifiesto. Esto confirma un fallo del APK que la compilación y la verificación de firma anteriores no detectaron.

La corrección `c39b739938135cfb321832dbe503fc0d6ef7da94` declara esa actividad privada y su URL fija, y aumenta versión a `0.1.1-preview`/2. [Android APK aprobado](https://github.com/Ahcast/Bastion/actions/runs/43938747354): compilación, lint, firma, diseño móvil y pruebas de ejecución en emuladores Android 15/API 35 y Android 16/API 36. En ambos se instaló el mismo APK entregable, se observó la pantalla real «Iniciar sesión», se comprobó reapertura y se deshabilitó temporalmente Chrome para comprobar un mensaje visible sin cierre. Se revisaron capturas, resultados y logs sin excepciones. No se ingresaron credenciales ni se crearon registros en producción.

El APK `bastion-0.1.1-preview.apk` pesa 4 848 897 bytes, SHA-256 `5d88a2b2e3e741e76d41694dc955aa9282e8dbe369b9ed0bcdbdd3166ab23ddf`. ZIP oficial `3777388973c84ad1eeefb960658deba2569651f92e7bab704cd0e39607bdee2c`; certificado de desarrollo SHA-256 `faf1e2126adf9667d055da4d53e3dac04abe08f34bce44394d41a75e8d8e7c75`, firma APK v2 verificada. Se cotejaron localmente ZIP, APK y BUILD. La clave temporal cambió: desinstalar la Preview 0.1.0 antes de instalar 0.1.1. Los datos de negocio permanecen en el servidor.

Esta reparación sólo cambia Android y su QA. No se vuelve a desplegar Bluehost, AWS ni MySQL. La validación en emuladores no equivale a probar el teléfono físico del usuario; firma permanente y Digital Asset Links siguen pendientes para distribución estable.

## Android: APK Preview y frontend móvil publicados — 2026-11-16, Honduras

Se publicó `bb5d2f2d7d2e1b4393ee6b9742c7ccd4f1456c1c` sobre `0046bfb`, conservando la actualización de dos sesiones por usuario. Pasaron [Android APK](https://github.com/Ahcast/Bastion/actions/runs/43933782305), [Core checks](https://github.com/Ahcast/Bastion/actions/runs/43933781541) y Scout. Java 17/Gradle 8.13 en CI generaron el APK Preview, lint Android y un release sin firmar. Chromium verificó 23 estados sintéticos de acceso, navegación y formulario en cinco anchos, tanto localmente como en CI. Se conservó el trabajo local ajeno y un respaldo recuperable previo.

El archivo instalable `bastion-0.1.0-preview.apk` pesa 4 848 801 bytes. SHA-256 `9f7a71c95b1c526cae0f35f8ec6a376435d1fc2512eb3cc6bcf4ee88c1c99c35`; ZIP oficial `7365515a8e3deacbb60d11405a5297f29c6133c0fde04a89b09120770e68d2af`. `apksigner` verificó firma APK v2 con certificado de desarrollo SHA-256 `a469304e21926675ca52413d6cda4427c3066c69d0ade38db76282e60d1bd6f7`. El paquete es `net.castilloit.bastion.preview`, versión `0.1.0-preview`, mínimo API 24 y target 36. Se cotejaron localmente ZIP, APK, BUILD y metadatos. El release sin firmar no se presenta como instalable.

Se instaló el frontend del mismo commit en Bluehost después de CI aprobado, con respaldo privado SHA-256 `c71d92a1428d06116ddb686335910e76f55b76ff48e25cfe6ba919f1be18e781` y cotejo de sus archivos de restauración. Se preservaron `config.js`, reglas Apache y assets anteriores; se instalaron/verificaron 55 archivos y se cotejaron 53 recursos públicos por HTTPS. El ZIP frontend es `7f80dc03e9a96a3c639b5c19eb65d4df7dbb7f7d24bbad7dfe59764305fcfeb6` y su tar `7633b2b02e20265c880f6e9490abdf28ebb41dfc284aaefb9962e9730789cfd2`. Readiness respondió 200. No se cambió backend, MySQL, activaciones ni sesiones reales.

La entrega requiere Internet y un navegador compatible. No se instaló en teléfono físico ni se publicó en Google Play. La firma permanente y Digital Asset Links siguen pendientes para distribución estable; Preview conserva la barra del navegador. Ver [requisitos y límites](13-android.md).

## Seguridad y rendimiento: despliegue verificado del 2026-11-10

El 2026-11-10, a las 23:37 de Honduras (2026-11-11 05:37 UTC), se activó en AWS el backend `e27376a677004b2e138324ac44bc9be5f6e5d2bc`, sobre `d121e80b5236188501384c14b28018c879a36430`, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/42964090945), MCP MySQL y Scout exitosos. Se comprobaron el ZIP de GitHub, el paquete, BUILD, el manifiesto y el ejecutable del proceso activo. SHA-256 del ZIP: `0af5fa23d84960c1739a16e91d4af79d300cb1c3868bbb343c1d4cbff44986d7`. El frontend Bluehost conserva su versión anterior, compatible; se verificaron BUILD y la configuración pública sin reemplazarlos.

Se aplicó únicamente **Cotizaciones 5**. Antes se ensayaron migración y reversión sobre una copia temporal con las 19 cotizaciones. Durante la pausa de la API se generó un respaldo completo de MySQL y se restauraron sus datos en 105 tablas temporales, comparándolos con el original. El respaldo definitivo contiene 14 017 536 bytes, SHA-256 `598ebc678ea581b3fe0b2eeb6c4899030924563dfc682c3e9341d7c6cfdb28a9`; permanece privado en AWS junto con la configuración, la versión anterior y la evidencia de restauración. Se verificaron los checksums de todos los registros de migración, la igualdad de los campos comerciales anteriores, las fechas derivadas, el índice fecha/ID, el orden de las cotizaciones y los estados de los módulos. La credencial existente se suministró al migrador puntual; no se persistieron variables `MYSQL_MIGRATOR_*` en el servicio.

Un intento inicial que alcanzó la migración revirtió el índice y su registro por un error del script de comprobación de arranque, y restableció el backend anterior con readiness 200. Tras corregir el script se repitió el respaldo y la restauración; el despliegue definitivo terminó con código 0 y una pausa de API de 255,68 segundos. No se detectaron cambios en los datos comerciales durante esas operaciones. La reversión conserva el procedimiento de retirar exclusivamente la columna derivada y su índice, restaurar el registro de migraciones anterior y volver al backend previo, siempre con la API detenida y comprobando antes la integridad de los datos.

La verificación posterior confirmó readiness HTTPS 200, CORS/CSRF y nueve rutas protegidas con 401 sin sesión. Una pestaña independiente reutilizó la sesión existente para consultar Inicio, Procesos, listado/detalle/resumen de Cotizaciones, Órdenes, Facturas, Reportes, Clientes, Proveedores, Gastos, Licitaciones y Colaboración: todas cargaron y la consola no registró errores. La pestaña con el expediente abierto del usuario no se modificó. Los servicios de API, respaldo, Scout, protección de salida MCP y socket de PDF están activos, sin errores nuevos del backend en la ventana revisada. No se ejercitaron cambios de contraseña/TOTP, envíos de correo, conversiones ni escrituras comerciales en producción; esos flujos están cubiertos por la CI del commit instalado. No se atribuye todavía una mejora porcentual de latencia a este despliegue.

## Preparación de seguridad y rendimiento — 2026-11-10

El cambio actualiza Tokio, autenticación, autorización y bloqueos de lectura. Incluye la migración **Cotizaciones 5**, que añade `quote_date_search` generada e índice `cotizaciones_date_id`. No modifica datos comerciales, estados de módulos, numeración, permisos ni configuración del frontend.

Antes de instalar el backend: verificar CI y hashes del commit, respaldar MySQL y comprobar restauración, aplicar únicamente la migración pendiente con identidad de migración y verificar la columna derivada contra `data_json`. Añadir una columna almacenada puede reconstruir la tabla en MySQL 5.7: planificar la pausa según tamaño y probar primero sobre una copia. Conservar el backend anterior; el esquema añadido es compatible con sus consultas, pero su comprobación estricta de migraciones requiere un procedimiento de reversión ensayado para mantener la disponibilidad del módulo. No retirar el índice/columna durante uso concurrente.

Validar acceso, recuperación, TOTP, lecturas concurrentes, desactivación, edición/versiones, conversiones y reportes. Medir p50/p95 y esperas SQL con datos de prueba representativos, sin realizar pruebas de carga sobre producción. El frontend no necesita cambios. Esta sección registra preparación de código; no acredita instalación ni ejecución de migraciones en AWS/Bluehost.

## Arquitectura acordada

- Frontend React + TypeScript estricto y Vite, compilado como archivos estáticos para Bluehost (ADR-0002).
- Backend/API/MCP Rust en AWS Lightsail, detrás de HTTPS y un reverse proxy. El backend escucha en loopback o red privada.
- MySQL en Bluehost, conexión directa desde la salida autorizada de AWS, con TLS y validación de identidad del certificado.
- Cloudflare Free es el borde previsto; su configuración y restricciones del origen siguen pendientes de validación. El ambiente de pruebas actual llega directamente a Caddy.

Las IPs, cuentas, nombres de bases, rutas reales, credenciales y respaldos operativos se conservan fuera del repositorio público. Los archivos de este repositorio usan configuración pública o ejemplos sin secretos.

## Frontend React en Bluehost

El código fuente está en `web/src/`; los archivos públicos en `web/public/`. Configurar `web/public/config.js` únicamente con el origen público HTTPS del API. Mantener fuentes locales y licencias. Node se usa en desarrollo y CI; Bluehost sirve archivos y no ejecuta un proceso Node.

Dentro de `web/`, ejecutar:

```sh
npm ci --ignore-scripts
npm run typecheck
npm test
npm run build
```

Publicar únicamente el contenido de `web/dist/`. No subir fuentes, tests, `node_modules`, archivos de entorno, dumps ni credenciales. El frontend conserva los flujos existentes y no implementa por sí mismo endpoints pendientes del Core.

## GitHub y publicación

Trabajar directamente en `main`, sin ramas de desarrollo. El workflow `Core checks` verifica frontend y Rust. El frontend usa Node y dependencias fijadas por `package-lock.json`; Rust usa el toolchain del repositorio y `Cargo.lock` con `--locked`.

GitHub genera los artifacts `bastion-web-static` y `bastion-server-linux-x86_64`, con procedencia y SHA-256; se conservan 30 días. El paquete del backend se compila en Ubuntu 24.04 para Linux x86_64. Construir artifacts no ejecuta migraciones ni despliega servicios.

Orden de publicación: actualizar documentos y código, publicar en GitHub, esperar verificaciones, descargar el artifact de ese commit, verificar ZIP/tar/archivos y después instalarlo en el hosting. Conservar respaldo privado antes de reemplazar la versión activa y mantener una reversión disponible.

Para el frontend, instalar assets antes de cambiar atómicamente el HTML. Conservar las cabeceras y el fallback SPA del `.htaccess` principal. Revalidar `index.html` y `config.js`; los JS/CSS con hash reciben caché inmutable mediante `assets/.htaccess`. Retirar los scripts de la implementación anterior a respaldo privado, fuera del directorio público. Preservar los assets con hash anteriores mientras puedan usarlos clientes con HTML en caché. Verificar por HTTPS los hashes y que las rutas SPA, fuentes, QR y carga de pantallas funcionen sin errores.

## API, cookies y proxy

Configurar CORS con el origen HTTPS exacto del frontend y permitir credenciales únicamente para ese origen. Toda mutación web exige origen exacto y CSRF; las operaciones sobre sesiones conservan su vinculación en servidor. No almacenar credenciales en almacenamiento web ni insertar secretos en variables Vite.

Con Caddy directo, seguir `deploy/Caddyfile.example`: sobrescribir `X-Forwarded-For` con la IP del peer, eliminar cabeceras alternativas y configurar en el backend únicamente los CIDR reales del proxy. Recorrer la cadena de derecha a izquierda; no confiar en cabeceras aportadas directamente por clientes ni en redes generales. Si se añade Cloudflare u otro proxy, validar la cadena antes de habilitarla. Mantener HTTPS y no exponer el puerto interno del backend.

Para MCP/OAuth, el ejemplo de Caddy elimina los parámetros de consulta completos y cabeceras sensibles de sus logs de acceso y de error, incluidas las redirecciones con códigos. Antes de instalarlo, validar el archivo con la versión real de Caddy y verificar con valores sintéticos que los logs de acceso, errores, CDN y cualquier proxy adicional no conserven códigos, estado, cookies ni tokens. El ejemplo se validó con la versión instalada de Caddy y pruebas temporales en loopback comprobaron que códigos, cookies, cabeceras y redirecciones sintéticos no aparecen en los logs de acceso ni de error. La configuración activa de Caddy incorpora la redacción validada en el despliegue MCP del 2026-11-01.
El servicio del backend debe usar una cuenta restringida, secretos entregados por el gestor del ambiente y permisos mínimos. No imprimir secretos en logs, comandos ni respuestas. No mezclar credenciales de migración con las del proceso normal. Las actualizaciones de frontend y backend son independientes; no reiniciar ni migrar el backend cuando solo cambia el frontend.

## MySQL, correo y archivos

La compatibilidad inicial es MySQL 5.7; las migraciones existentes se verificaron en el ambiente de pruebas. Revisar con Bluehost la actualización a una versión con mantenimiento vigente antes de producción. Mantener cuenta de ejecución con privilegios mínimos y otra credencial para migraciones, lista de IP de salida autorizada, pool acotado y certificado/hostname verificados. No degradar TLS para resolver conectividad.

Respaldar antes de migrar y ensayar restauración. El comando `check-db` verifica TLS y `SELECT 1` sin crear tablas; `migrate` aplica migraciones con su credencial exclusiva. La retención de seguridad y auditoría sigue `08-seguridad-y-permisos.md`.

SMTP usa configuración global autorizada y credenciales personales cifradas. TLS es obligatorio; resolver y fijar IPs públicas válidas, rechazar destinos internos/reservados y restringir egreso según la política del Core. PDFs y adjuntos privados requieren almacenamiento privado, autorización por descarga y respaldo; no se publican junto al frontend.

## Proveedores: incorporación verificada

El 2026-10-24 se publicó el commit de código `2ef93c5` (workflow `40151489770`, CI exitoso) y se desplegaron sus artifacts verificados en AWS y Bluehost. En AWS se respaldó MySQL, se aplicó la migración propia 1 y se preservaron las 53 tablas previas y la activación de los demás módulos. Las cuatro tablas de Proveedores están vacías y readiness responde 200. Se agregó `proveedores` a `BASTION_ALLOWED_MODULES`; el registro queda disponible con `enabled=0`, pendiente de activación administrativa. No se importaron datos Legacy.

Bluehost publica 40 archivos verificados desde el mismo commit. Se conservaron `config.js` y `.htaccess`, se mantuvieron assets anteriores para cachés y se creó un respaldo privado. Ver [alcance, evidencia y pendientes](modulos/proveedores-implementacion.md).
## Estado y verificaciones pendientes

El ambiente de pruebas tiene frontend, backend HTTPS y conectividad MySQL TLS comprobados. Esto no constituye aprobación de producción ni cierra los criterios funcionales. Faltan pruebas integrales con usuarios, funciones pendientes del Core, configuración y validación de Cloudflare, privilegios mínimos de MySQL, separación de ambientes, almacenamiento privado, restauraciones, observabilidad, límites y objetivos operativos. Mantener cada pendiente explícito y no crear datos o estadísticas ficticias para aparentar implementación.

## Órdenes de compra: incorporación verificada

El corte local incorpora migraciones propias con `migrate` y sincroniza disponibilidad al arrancar, sin DDL en `serve`. Requiere `ordenes_compra` en `BASTION_ALLOWED_MODULES`, migraciones exactas y habilitación administrativa; destinos se carga explícitamente desde Ajustes. CI prepara bases MySQL 5.7 aisladas para servicio/HTTP. El 2026-10-23 se publicaron en GitHub y se instalaron en AWS/Bluehost los artifacts verificados de 59a8057 tras CI exitoso y respaldo privado; migración 1 aplicada. El módulo permanece desactivado y los módulos existentes se conservan. Se mantiene Bluehost/AWS/MySQL. Ver `modulos/ordenes-de-compra-implementacion.md`.

## Facturas: incorporación verificada

El 2026-10-23 se instalaron en AWS y Bluehost los artifacts verificados de `f6c5a1d` (workflow 40038962819), después de respaldo privado. Se aplicó la migración propia 1 y se comprobó que las 43 tablas existentes y la activación de los módulos previos se conservaron. Facturas queda disponible en el ambiente y desactivado hasta su activación administrativa. Salud HTTPS 200, acceso sin sesión 401 y 35 archivos públicos verificados. Ver `modulos/facturas-implementacion.md` para alcance y límites.

## Colaboración

El release incluye la migración propia del módulo y el detector `file`/libmagic en la imagen. Antes de activarlo en AWS, verificar su migración, el IAM limitado a `colaboracion/*`, versionado/Object Lock del bucket, carga MIME y timeout del proxy. La activación requiere una comprobación administrativa. Pasos, estado vigente y límites en `modulos/colaboracion-implementacion.md`.

El 2026-10-24 se publicó el commit `14b1bf6` con `Core checks` y `Scout control checks` exitosos, y se desplegaron sus artifacts verificados en AWS/Bluehost. Se aplicó la migración `202610230001`, se respaldó la base y se cotejaron las 50 tablas previas; salud pública 200 y 36 hashes de assets correctos. En ese corte, Colaboración quedó fuera de `BASTION_ALLOWED_MODULES` y desactivado porque la identidad del servicio no podía enumerar versiones del prefijo S3. La activación y la prueba real se completaron el 2026-10-26, según el registro siguiente.

## Gastos: preparación de activación

El usuario autoriza activar el registro general sólo para el Administrador del sistema. El estado inicial comprobado por SSH ejecuta `ca383c7` en AWS/Bluehost, con migración 1 aplicada, readiness 200 y Gastos desactivado/fuera de allowlist. Las correcciones de paridad y edición añaden migración 2 (borrado lógico), cálculo previo y resumen filtrado. Esperar CI de ese commit, verificar el artifact, respaldar MySQL/frontend, aplicar `migrate`, agregar `gastos` a `BASTION_ALLOWED_MODULES` y publicar en ambos hosts. Activar mediante el Core sólo tras verificar; no conceder acceso a otros roles ni importar registros Legacy. Ver [alcance y evidencia](modulos/gastos-implementacion.md).

El código `a7757d3` pasó CI (`40169034037`) y ambos artifacts están verificados en staging privado (servidor: 5 archivos; web: 41). El 2026-10-26 las correcciones reemplazaron la versión activa y se completaron migración 2 y allowlist; permanece pendiente únicamente la activación administrativa. El registro de gastos está vacío y no hay grants a roles no administradores. No se crearon datos de negocio sintéticos.

- 2026-10-26: el usuario autoriza expresamente desplegar Gastos usando el acceso MySQL existente, igual que en Facturas y Cotizaciones. Para este despliegue se permite reutilizar la credencial del operador únicamente en el proceso puntual de migrate, con respaldo privado previo y comparación de los datos existentes. No se crean cuentas ni se cambian privilegios, y MYSQL_MIGRATOR_* no se persiste en el servicio. Esta excepción operativa no cierra el pendiente general de separar la credencial de ejecución de la credencial de migraciones.

El 2026-10-26 se instalaron los artifacts de `a7757d3` (CI exitoso `40169034037`) en AWS y Bluehost. La versión previa inmediata era `d5e7ac5`, incluida en este release. Se verificaron respaldo privado de MySQL y frontend, conservación de las 61 tablas existentes y sus datos, y conservación de la activación de los demás módulos. Migraciones de Gastos 1 y 2 correctas; `deleted_at` incorporado, `gastos` permitido en el ambiente y disponible con `enabled=0`, pendiente de activación desde Ajustes por un Administrador. Readiness HTTPS 200, API anónima 401, 41 archivos frontend verificados en disco y 39 recursos públicos comprobados por HTTPS (se excluyen los dos .htaccess). Cero registros de gastos y cero permisos del módulo para otros roles; no se importaron datos Legacy ni se crearon registros de negocio sintéticos. Se preservaron config.js, .htaccess y assets anteriores para caché. Se utilizó el acceso MySQL existente autorizado por el usuario sólo para el proceso puntual de migración, sin crear cuentas, cambiar privilegios ni persistir variables de migrador.


## Colaboración: activación verificada

El 2026-10-26 se permitió y activó Colaboración sobre la release vigente `a7757d3`, con respaldo privado de configuración y las 61 tablas, sin modificar binarios, esquema ni estados de los otros ocho módulos. La identidad del backend pasó escritura/lectura con integridad, AES256, rechazo anónimo 403 y eliminación de dos versiones y un marcador del objeto sintético exacto bajo `colaboracion/empresa/`, sin residuos. Se añadió `colaboracion` a la allowlist, se verificó la migración ya instalada y se registró la activación operativa con actor de sistema en auditoría. Estado final `1/1/1`; salud HTTPS 200, frontend y chunk de Colaboración verificados y API anónima 401. Se conserva el pendiente de prueba integral autenticada y de carga máxima por el proxy. Ver `modulos/colaboracion-implementacion.md`.

## Mantenimiento del repositorio antes de publicar

Sincronizar las referencias de `origin/main` antes de implementar o preparar un release. Revisar divergencias y equivalencia de commits con `git cherry`; conservar un respaldo recuperable del historial y de los archivos locales antes de reconciliar. Las copias antiguas de módulos ya publicados se comparan con su historial para incorporar sólo los cambios nuevos sobre la versión vigente. Los respaldos operativos quedan fuera de Git y no se suben con el código.

## Licitaciones: infraestructura local sin despliegue

El 2026-10-27 comienza la [infraestructura local](modulos/licitaciones-infraestructura.md), autorizada sin campos ni formularios precargados. `migrate` incorpora `_licitaciones_migrations` con versión 1 y la nueva migración `202610270001` de Colaboración para esquemas publicados. El arranque verifica checksums y registra Licitaciones inicialmente deshabilitado. No se cambia la allowlist de ningún host; `licitaciones` requiere inclusión explícita y activación administrativa independiente tras respaldo, CI y migraciones verificadas. La entrega de metadatos no requiere cambiar IAM/S3/Typst. No instala archivos ni plantillas ejecutables ni modifica el origen Facturas. Los límites de 20 MB por entrada y 500 MB independientes por expediente/PDF están en validadores puros; transporte binario, capacidad superior a 100 páginas y presupuestos operativos siguen pendientes de implementación y medición. No acredita despliegue.

## Reportes: despliegue en producción verificado

El módulo añade su migración de cuota y consultas dentro de Órdenes, Facturas y Gastos. Para desplegar, usar artifacts del mismo commit con CI exitoso, respaldar MySQL y frontend, ejecutar `migrate` con la identidad de migración autorizada, agregar `reportes` a `BASTION_ALLOWED_MODULES` y verificar salud y estados. La activación administrativa y los permisos por dominio se revisan por separado. Mantener frontend en Bluehost y backend en AWS. Ver [alcance y estado](modulos/reportes-implementacion.md).


El 2026-10-26, con autorización del usuario para producción, se instalaron en AWS y Bluehost los artifacts del commit `02c1d89`, después de completar [Core checks](https://github.com/Ahcast/Bastion/actions/runs/40430689605) y Scout control checks. Se verificaron ZIP, tar, procedencia del commit y hashes de archivos antes de publicar. Se conservaron respaldos privados de MySQL, configuración y frontend, además de la versión anterior para reversión.

La migración propia 1 añadió `_reportes_migrations` y `reportes_actor_limits`: el esquema y los datos de las 61 tablas previas se cotejaron sin diferencias inmediatamente antes y después de migrar. El total pasó a 63 tablas. Se conservaron la activación de los demás módulos y los permisos existentes; no se importaron datos Legacy ni se crearon registros de negocio sintéticos.

Reportes está incluido en el release y permitido en el ambiente, con estado `1/1/0`: disponible y desactivado, pendiente de activación administrativa desde Ajustes. No se añadieron permisos a roles. Cada reporte requiere su permiso de Reportes y la lectura del dominio fuente.

El frontend verificó los 43 archivos del paquete en disco y 41 recursos públicos por HTTPS contra sus hashes. Se preservaron `config.js`, ambos `.htaccess` y los assets anteriores para cachés. La ruta SPA respondió 200, readiness HTTPS respondió 200 y los tres endpoints de Reportes sin sesión respondieron 401.

El usuario autorizó reutilizar la credencial MySQL existente sólo durante el proceso puntual de `migrate` de Reportes. No se crearon cuentas, no se cambiaron privilegios y `MYSQL_MIGRATOR_*` no se persistió en la configuración ni en el proceso del servicio. Esta excepción no cierra el pendiente general de separar las identidades de ejecución y migración.

## Órdenes de compra: autorización de migraciones

El 2026-10-27 el usuario autoriza usar la credencial MySQL existente para completar las acciones de Órdenes y la corrección de utilidad. Se permite reutilizarla únicamente en el proceso puntual de migrate, con respaldo privado previo y verificación de datos. No crear cuentas, modificar privilegios ni persistir MYSQL_MIGRATOR_* en el servicio. Esta excepción operativa no cierra el pendiente de separar identidades. Utilidad autorizada: total de venta menos ISV menos inversión total, incluidos productos y gastos.

## Órdenes: acciones y utilidad desplegadas

El 2026-10-27 se instalaron en AWS y Bluehost los artifacts del commit 50efa7ebda634fb1c7dcd7d8baa26179522be9ca, con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/40540732266). Se habilitan técnicamente clonación, archivos privados por producto y conversión única a borrador de factura, sin emisión fiscal. La utilidad en Órdenes y Facturas es total de venta menos ISV menos inversión total.

Se verificó el respaldo privado y se ensayó su restauración íntegra en 63 tablas temporales, comparando todas sus filas con las originales. El ensayo usa hexadecimal para campos binarios y UTC para timestamps; las tablas temporales se retiraron sin sustituir datos de producción. Las migraciones propias de Órdenes y Facturas quedaron en 4 y document-flows en 2; el total de tablas pasó de 63 a 69. Las seis nuevas tablas quedaron vacías, sin datos de negocio sintéticos.

La comparación comprobó que sólo se corrigió profit en la orden existente; no había borradores de factura ni recibos anteriores que corregir. Se conservaron precios, impuestos, inversión, versiones, origen, permisos, configuración y estados de todos los módulos. Se usó la credencial MySQL autorizada sólo para migrate; MYSQL_MIGRATOR_* no quedó en el archivo de entorno ni en el proceso del servicio.

Frontend: 44 archivos verificados en disco y 42 recursos por HTTPS, conservando config.js, ambos .htaccess y assets previos. SPA y readiness respondieron 200; Órdenes, documentos, disponibilidad de archivos, Facturas y Reportes sin sesión respondieron 401. Los artifacts y respaldos conservan reversión privada. La prueba integral de interfaz autenticada en producción queda pendiente; los flujos de dominio, HTTP, permisos, archivos y migraciones pasaron CI con MySQL 5.7.


## Licitaciones: backend desplegado en AWS

El 2026-10-27 se instaló el backend de 0d951d5 con CI aprobado, artefacto verificado, respaldo privado y restauración ensayada de las 69 tablas previas. Migraciones de Licitaciones 1 y Colaboración 202610270001; total de 77 tablas y conservación de datos y estados de los demás módulos. Licitaciones queda disponible y desactivado (1/1/0). Readiness HTTPS 200 y rutas privadas anónimas 401. El frontend Bluehost no se publicó en esta operación. Ver [evidencia, recuperación y pendientes](modulos/licitaciones-despliegue.md).


## Facturas: autorización de migración 5

El usuario autoriza el 2026-10-27 reutilizar la credencial MySQL existente únicamente para la migración 5 de Facturas, después de respaldo privado verificado. Usar el comando acotado `migrate-facturas`; no migrar otros módulos, crear cuentas, cambiar privilegios ni persistir `MYSQL_MIGRATOR_*` en el servicio. El runtime de documentos necesita acceso al prefijo privado `facturas/` en el bucket existente. Mantener las activaciones y configuración existentes; no generar documentos comerciales sintéticos ni consumir números SAR durante la verificación. Ver `modulos/facturas-acciones.md`.

## Facturas: acciones desplegadas

El 2026-10-27 se instalaron en AWS y Bluehost los artifacts verificados de `e5c8d9f`, después de [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/40587735942). Respaldo privado y restauración ensayada de 77 tablas antes de aplicar exclusivamente Facturas 5; total posterior 81 tablas. Se preservaron la factura existente, todos sus campos anteriores, otras tablas, configuración y activaciones. Sin números SAR ni operaciones financieras de prueba; credencial migradora temporal conforme a la autorización. Frontend: 45 archivos verificados y 43 hashes públicos, configuración y assets anteriores conservados. Readiness 200 y rutas privadas anónimas 401. Emisión, pagos, clonación, PDF/entrega/recibo y archivo lógico están desplegados; la purga de versiones S3 requiere los permisos mínimos pendientes del prefijo `facturas/`. Ver [evidencia, respaldos y límites](modulos/facturas-acciones.md#publicación-verificada-del-2026-10-27).

## Facturas: permisos S3 verificados

El 2026-10-27, después de que el usuario agregó los permisos acotados a `facturas/*`, se verificaron con la identidad del servicio la enumeración y eliminación permanente de versiones, escritura/lectura con hash, cifrado AES256 y acceso anónimo 403. Se eliminaron todos los remanentes sintéticos de ambas comprobaciones y se confirmó que los prefijos de prueba quedaron vacíos. Se cierra el pendiente IAM registrado arriba; sin cambios en datos financieros, numeración, credenciales, activaciones o binarios. Ver [cierre y alcance](modulos/facturas-acciones.md#cierre-de-permisos-s3--2026-10-27).

## Facturas: recibo independiente del pago previo

El 2026-10-27 se desplegó en AWS y Bluehost `204f90e`, con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/40621961030): Emitir Recibo ya no requiere pagos registrados. El documento refleja el saldo real y no registra pagos ni cambia la factura. Actualización de código sin migraciones, con respaldos privados y comprobación de facturas, pagos y activaciones. Se verificaron 47 archivos del frontend y 45 hashes públicos; configuración y assets anteriores conservados, readiness 200 y rutas privadas anónimas 401. Ver [regla y validación](modulos/facturas-acciones.md#recibo-sin-pago-previo--2026-10-27).

## Facturas: campos comerciales y fiscales

El 2026-10-27 se desplegó en AWS y Bluehost `c6d2124`, con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/40623822103). Se muestran en el editor los tres números fiscales ya almacenados, y el PDF de factura incluye esos números, términos y descuento. El editor informa que cualquiera de los tres números aplica la exoneración existente a todos los ítems. Se preservaron facturas, pagos y activaciones, sin migraciones; respaldos privados y verificación de 47 archivos locales, 45 hashes públicos, readiness 200 y rutas privadas anónimas 401. Ver [alcance y pruebas](modulos/facturas.md#campos-comerciales-y-fiscales--2026-10-27).


El 2026-10-28 se desplegó en AWS el backend `43e65be2ec16b712b310abd3a47f683715149bc2` tras [Core checks](https://github.com/Ahcast/Bastion/actions/runs/40624114593) y Scout control checks exitosos. La extensión `.typ` se valida como `text/plain`; `.png` y `.jpeg` siguen habilitadas por defecto. Se verificaron procedencia y hashes del artifact, release previa preservada, comparación sin cambios del registro de módulos, ledger de migraciones y `files.policy`, readiness HTTPS 200 y endpoint anónimo de ajustes 401. No se aplicaron migraciones ni se cambió la configuración/activación. La política persistida no tenía fila y aplica defaults. No se hizo carga autenticada de archivo en producción.

## Facturas: corrección SAR, proforma y recibo

El 2026-10-28 se desplegó en AWS y Bluehost `cac1fa4`, con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/40677322367). El rango SAR admite espacios alrededor de sus guiones sin alterar la configuración y mantiene las validaciones de secuencia, prefijo, límites y fecha. El PDF de borrador se presenta como Proforma con totales compactos a la izquierda; el recibo requiere factura emitida y usa el texto y total en letras solicitados, sin registrar pagos. Respaldo privado previo, sin migraciones ni consumo de números SAR; 47 archivos frontend, 45 hashes públicos, readiness 200 y rutas privadas anónimas 401. No se emitió una factura real durante la verificación. Ver [detalle y diagnóstico](modulos/facturas-acciones.md#emisión-sar-y-presentación--2026-10-28).

## Facturas: edición de enviadas

El 2026-10-28 se desplegó en AWS y Bluehost `ae475e8`, con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/40679375678). Las facturas Enviadas admiten edición; conservan número SAR, pagos y snapshots, y su saldo se recalcula sin permitir un total inferior a lo pagado. Pagado continúa sin edición y se mantienen las reglas de eliminación. Sin migraciones, con respaldos privados y verificación de datos/activaciones, 47 archivos frontend, 45 hashes públicos y readiness 200. Ver [evidencia](modulos/facturas-acciones.md#edición-de-facturas-enviadas--despliegue-2026-10-28).

## Facturas: ajuste visual de PDF

El 2026-10-28 se desplegó en AWS `07c1877`, con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/40682083139): totales compactos en el lado derecho con contenido alineado a la izquierda y título «Factura Proforma». Revisión visual de ambos PDF sintéticos, respaldo previo, sin migraciones; datos y activaciones preservados, readiness HTTPS 200 y documentos privados anónimos 401. El frontend no requirió cambios. Ver [detalle](modulos/facturas-acciones.md#diseño-de-factura-y-proforma--2026-10-28).

El 2026-10-28 se publicaron y desplegaron los lotes y el orden de Licitaciones desde df7ed34c8e04c040ac3330e06c6bd8aa5b22c78a. El workflow 40814759068 terminó correctamente; los artefactos se verificaron antes de instalarlos. AWS conservó las 84 tablas anteriores, verificó una restauración de prueba y aplicó la migración 6 (85 tablas), sin cambiar los expedientes existentes ni la activación de módulos. Bluehost publicó el frontend con respaldo y configuración preservada; se verificaron 45 archivos, las rutas HTTPS y los controles de autenticación. La generación del PDF, las plantillas originales, su servicio aislado y el almacenamiento temporal de gran tamaño siguen pendientes. El trabajador todavía no se instaló ni activó.

### Preparación del PDF de Licitaciones

Antes de habilitar el PDF: verificar CI y hashes del commit, respaldar la base y la versión activa, aplicar únicamente la migración de Licitaciones, instalar worker, conversor, socket y recuperación con propietarios y permisos restringidos, preparar el directorio de trabajo y el punto de montaje al arranque, y activar el ajuste del servicio. El backend debe conservar `NoNewPrivileges` y usar el socket local autenticado; el trabajador no recibe credenciales ni red. Publicar el frontend solo con la API compatible. La activación y los controles posteriores deben registrarse con evidencia; los ejemplos de `deploy/bastion-tender-*` no equivalen a una instalación.

El 2026-10-29 se desplegó el PDF de Licitaciones desde `d6e82df`, con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/40986354983) y artefactos verificados. Antes de migrar se respaldó la base y se comprobó la restauración de las 85 tablas existentes; la migración 7 añadió una tabla, preservando el estado de los módulos. Licitaciones permanece incluido, permitido y habilitado (`1/1/1`). El backend responde readiness 200, conserva `NoNewPrivileges` y tiene activos el socket y el temporizador de recuperación. Bluehost publicó el frontend con respaldo, configuración preservada y 45 recursos verificados por HTTPS. La prueba integral de CI generó y descargó un PDF con TIFF multipágina; también se verificó la composición aislada con los formularios originales. Quedan pendientes una prueba autenticada del flujo real y una medición de archivos cercanos al límite de 1 GB.


## Respaldo integral de datos

El Core centraliza la administración de copias y recuperación mediante un trabajador privado persistente en AWS. Se conserva frontend Bluehost y MySQL Bluehost. Véase [alcance, recuperación y límites](18-respaldo-mysql.md).

## Colaboración: vista previa PDF corregida

El 2026-11-01 se publicó en GitHub y Bluehost el commit [fe13c90](https://github.com/Ahcast/Bastion/commit/fe13c90c7274f6aef5039b7e26a19cb8437d3345), con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/41351824281). La vista de PDF deja de usar un iframe con sandbox que bloqueaba el visor integrado del navegador. Reserva una pestaña durante el gesto del usuario, separa `opener`, valida MIME/tamaño/firma PDF antes de mostrarlo y revoca el URL temporal al cerrar o al vencer el plazo. No se relajó CSP ni se publicaron documentos privados.

Bluehost activó el artifact estático del commit después de verificar SHA-256, `BUILD.txt` y sus 48 archivos del manifiesto. Se creó un respaldo privado previo (SHA-256 `5f87d38b65484e44ec735fae23709d59404cbfef625214ecb739ddb3a3bf4e67`); se conservaron `config.js`, los dos `.htaccess` y assets con hash previos. Cinco recursos HTTPS respondieron 200: SPA, `BUILD.txt`, `config.js`, ruta `/colaboracion` y el chunk actualizado del módulo. No hubo cambios en AWS, API, datos, permisos, allowlist ni activación.

## Licitaciones: tamaño de tabla por lote

El 2026-11-01 se desplegaron el backend `3337fc2a4856` y el frontend `25f068945b93`, con las compilaciones de GitHub Actions `41367839449` y `41367860221` aprobadas y los paquetes verificados. La migración 10 agregó el tamaño de tabla a cada lote; los cinco lotes existentes quedaron en 7 pt. Antes de migrar se respaldó la base y se verificó la restauración de 87 tablas. La API y la ruta web respondieron por HTTPS; no se hizo una prueba autenticada en un expediente real.

## Colaboración: edición de títulos y publicación de formatos

El 2026-11-03 se publicó el commit e1e502723b22ca73d0074ac5db2702eaf289e98f, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/41609726208): frontend, formato, compilación y pruebas. La integración conserva además los cambios publicados del selector de archivos de Licitaciones. La edición de título modifica únicamente metadatos, requiere permiso editar en la carpeta del archivo y queda auditada; el objeto y su clave S3 no cambian. El backend acepta .typ como texto UTF-8 normalizado a text/plain, además de los formatos de imagen ya permitidos.

Los artifacts del mismo commit se verificaron y desplegaron en AWS y Bluehost. AWS usa actualización sólo de código: no se ejecutaron migraciones ni se cambiaron IAM, configuración, datos o estado del registro. Readiness respondió 200, el manifiesto instalado coincidió, la migración de Colaboración siguió en 202610230001, y el registro permaneció 1/1/1. Bluehost publicó los 49 archivos del paquete; se conservaron config.js, .htaccess, assets/.htaccess y los assets antiguos. Se creó respaldo privado del sitio (SHA-256 2796348c3333064ed486e33399c0eb3d50471f27caa07d5bd6cde991867e6661). La verificación HTTPS confirmó cuatro recursos de Colaboración con hash correcto, la ruta SPA /colaboracion, readiness 200 y API sin sesión 401.

La causa conocida de rechazo MIME para algunos .typ con #import era una clasificación errónea de libmagic como Objective-C; el backend actual normaliza archivos de texto UTF-8 al MIME text/plain. El mensaje genérico de carga reportado para dj-derechosautor.typ no se pudo correlacionar con una solicitud autenticada, por lo que queda pendiente validar la carga de ese archivo concreto con el usuario; no se hizo una carga de prueba en producción.

## Cotizaciones: descripciones contenidas en PDF

El 2026-11-03 se desplegó únicamente en AWS el backend `a214a751b1ce877d2d1d7922d6822ca6153346b7`, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/41708769364). Concepto conserva el ancho ampliado; las columnas numéricas tienen anchos acotados y los códigos o enlaces largos admiten saltos dentro de la descripción, sin modificar los datos almacenados. La reproducción visual comparó un código sin espacios que desbordaba con su versión corregida, descripciones extensas, enlaces y paginación.

Se verificaron ZIP, paquete, BUILD.txt y manifiesto del artifact antes de instalarlo; SHA-256 del ZIP `5d1a88d737f4022e80b10ddb0f6cda12d5ca507025af953f001ba87786aeb64d`. Respaldo privado MySQL completo y comprobado (9 943 373 bytes, SHA-256 `9718f93dfd93cda0e8b7dcb6cdc5a801bf9260eae2174b118845c9e3087fdd87`), configuración y release anterior conservadas para reversión. Se cotejaron los hashes de los datos/cálculos de cotizaciones, su ledger y el registro de módulos antes y después. Sin migraciones, cambios de configuración ni activaciones. El proceso activo contiene la plantilla corregida; readiness HTTPS 200 y PDF anónimo 401. Se conservaron los cambios activos de las PR #35 y #36; Bluehost y el worker de Licitaciones no requirieron publicación. No se generaron cotizaciones sintéticas en producción.

## Licitaciones: JICA y desglose de ISV incluido

El 2026-11-04 se fusionó la [PR #39](https://github.com/Ahcast/Bastion/pull/39) en `3ccb391010d352363f17261a376a43273892ffd7`, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/41813285427). AWS y Bluehost activaron los artifacts del commit de integración probado `971519f38301763f6ea9e88160d1c1be33343650`, cuyo árbol coincide con la fusión. Se verificaron los hashes ZIP de GitHub, paquetes, BUILD y manifiestos. Sin migraciones, cambios de IAM, configuración ni activaciones de módulos. La versión anterior del backend permanece disponible para reversión; Bluehost creó y comprobó un respaldo privado del sitio (SHA-256 `34126fda1835d181e8677f85319e9b5724fdfddf94ab60d2630bdd36105c306b`).

JICA permite destino global DDP, país de origen y precio unitario con ISV y transporte incluidos. La presentación muestra el total de la oferta en cifras y letras, bienes = total / 1,15 redondeado a centavos e impuestos = total menos bienes. El cambio hacia o desde JICA requiere confirmar el descarte de ítems. Se conserva tamaño de tabla por lote, inicialmente 7 pt. Las dos plantillas privadas aprobadas se instalaron sin publicar su contenido en Git. La compilación y revisión visual de presentación (dos páginas) y lista de precios (una página) con datos sintéticos verificaron total 250,00, bienes 217,39 e impuestos 32,61. CI comprobó también la vista previa JICA por el trabajador aislado. No se modificaron expedientes reales.

La comprobación posterior verificó 47 hashes públicos, tres rutas SPA, readiness HTTPS 200 y siete rutas privadas con respuesta anónima 401. Se conservaron config.js y reglas Apache. El worker instalado permanece en SHA-256 `175e358a0688a5e64501fe3293afe3b41c7e023c3e71af633ea57fbc4b173fa4`, con la numeración elevada de la PR #38. También se verificó que continúa instalada la lista STD con empresa y fecha. Queda pendiente la validación del usuario sobre un expediente real.


## Autenticación por petición: optimización desplegada

El 2026-11-04 se instaló en AWS `d6a697593e9246d696bd7139132d16dfe6bfccfc`, después de [Core checks](https://github.com/Ahcast/Bastion/actions/runs/41871641000), MCP MySQL checks y Scout control checks exitosos. Se verificaron el SHA-256 del artifact ZIP, del tar y del ejecutable, junto con la procedencia del commit. La versión previa se conserva para reversión.

La consulta de sesión incorpora el nombre de la persona y la API reutiliza la identidad únicamente dentro de la misma petición vinculada a su token. En rutas con autenticación repetida entre filtro y controlador, como el detalle de Cotizaciones, esa parte pasa de seis operaciones SQL a dos. No se almacena autorización entre peticiones ni se modifican cuotas, CSRF, permisos o reglas de dominio. No cambia la arquitectura ni se ejecutan migraciones; el frontend Bluehost y los servicios de Scout, documentos y respaldos se conservan.

La verificación posterior confirmó readiness HTTPS 200, rutas privadas anónimas 401, identidad falsificada 401 y mutación sin CSRF 403. Se retiró el directorio temporal de instalación; no se crearon cuentas ni registros comerciales de prueba en producción. Las pruebas locales cubrieron cinco casos de aislamiento de identidad y tres regresiones de cookies, origen y CSRF; CI ejecutó las suites de integración con bases desechables. La reducción de consultas está verificada por el flujo de código y las pruebas; falta una medición autenticada de extremo a extremo de los botones concretos para cuantificar la mejora percibida.

## Licitaciones: registrar una oferta enviada

El 2026-11-05 se publicó la [PR #40](https://github.com/Ahcast/Bastion/pull/40) en AWS y Bluehost con los paquetes verificados de `933f44110f760ef7e115bde6496c17846fe0e037`. El árbol coincide con la fusión `5f26e7c3bd00db30ab19ea3c448dfc537902cf00`. La [validación de GitHub](https://github.com/Ahcast/Bastion/actions/runs/41977280464) comprobó la transición con versión vigente, el bloqueo de edición y eliminación, y la descarga del PDF después de marcar como enviada.

Se conservó la versión anterior del backend y se verificó un respaldo del sitio. La actualización fue de código y no requirió migraciones. Readiness respondió 200, se cotejaron 47 hashes públicos y la nueva acción rechazó una solicitud anónima con 403. La prueba integral utilizó un expediente sintético.

## Cotizaciones: envíos programados y campos decimales

El 2026-11-06 se publicaron en AWS y Bluehost los paquetes verificados de `fd77345e908b95ebbbd1fd263c3ea6e4134cc5bd` tras [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/42341148347). El estado del listado muestra el próximo envío pendiente en hora de Honduras. Los campos decimales rechazan caracteres inválidos y el descuento por ítem tiene opciones visibles HNL y %. Las 164 pruebas de frontend y las suites Rust/MySQL pasaron; el navegador confirmó ambos controles sobre una cotización sintética local.

Se verificaron los respaldos privados de MySQL (SHA-256 `1ad4c555fe604538ce8c10b8680983825be22e1991fc608bd5a799095202b07c`) y del sitio (SHA-256 `9b7b442333e9f197b3b4e1d0f09e9c9a2cfbe2b63098b10f5213ad43df8dfa12`). Se conservaron los datos de cotizaciones, las activaciones, el registro de migraciones, el `config.js` operativo con su opción de MCP, las reglas de Apache y los recursos previos. No se ejecutaron migraciones ni se enviaron correos de prueba en producción. API readiness 200, acceso anónimo 401, ruta Cotizaciones 200 y 47 recursos públicos verificados por HTTPS.

## Cambio de autenticador TOTP: despliegue del 2026-11-10

Se activó en AWS y Bluehost el commit `d121e80b5236188501384c14b28018c879a36430`, sobre la versión anterior `4206409839fabbbc7cf6f0cbe027a027e2fbbcf7`, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/42728668810), MCP MySQL checks y Scout control checks exitosos. El frontend ya ofrecía cambiar el autenticador, pero la API publicada devolvía 404. El backend actualizado incorpora el inicio y la confirmación del cambio; exige contraseña y TOTP actuales, verifica el nuevo autenticador y al completar regenera los códigos de recuperación y revoca accesos.

Se verificaron los ZIP de GitHub, los paquetes y sus manifiestos antes de publicar. SHA-256 del ZIP del backend: `356a0926b8facdad0fdf8070d361233a8c331db05d1513acb771d7331881bf56`; frontend: `b8d632b0e63afd59ab2cf9b797a8217171a2a36c3776d6767033f32878cfe6a0`. El paquete incluye también las correcciones de correo, validación Office y bajas de ese commit. Se aplicaron únicamente las migraciones pendientes Clientes 2, Proveedores 2 y Órdenes de compra 5, que añaden `archived_at` inicialmente nulo. Se conservó un respaldo privado de MySQL y se ensayó su restauración mediante tablas temporales; las 105 tablas, sus datos anteriores y los estados de activación se comprobaron antes y después. La credencial de migración se suministró sólo al proceso puntual, sin persistirla en el servicio.

La versión anterior del backend y la configuración se conservaron para reversión. Bluehost respaldó los archivos reemplazados y preservó `config.js`, ambas reglas `.htaccess` y los assets previos. Se comprobaron 46 archivos por HTTPS, la configuración pública conservada y readiness 200. Ambos POST de TOTP responden 401 a solicitudes sin sesión con origen y CSRF válidos; ya no devuelven 404. No se cambió el autenticador ni se crearon cuentas de prueba en producción: la confirmación completa con el autenticador del usuario queda como verificación interactiva pendiente. No se actualizó el servicio independiente de Scout ni los trabajadores de documentos o respaldos.

## Programación de correo desde MCP, 2026-11-11

AWS y Bluehost activaron los artifacts de `5b744a3a1dc2e7eb8cee0bed2c67098d7018d471` después de [Core checks](https://github.com/Ahcast/Bastion/actions/runs/43067923750), [MCP MySQL checks](https://github.com/Ahcast/Bastion/actions/runs/43067923738) y Scout control checks exitosos. `cotizaciones.preparar_envio` crea una propuesta cifrada vinculada a actor, grant, cotización y revisión. El usuario revisa y confirma el envío en Bastion mediante sesión, origen y CSRF. `cotizaciones.consultar_envio` devuelve el estado real del trabajo. Se reutilizan los alcances de lectura y escritura de Cotizaciones.

Se verificaron los ZIP de GitHub, los paquetes y sus manifiestos. Backend ZIP SHA-256 `a895787af50b4065cdf577940620bc94ae5a5a837201c18dba3a8c2b9c6ff814`; frontend ZIP SHA-256 `21b30ff323845673d1341a9fdd2d69931708648812a432e1a9c300a083b2ad75`. Antes de migrar se respaldó MySQL y se verificó la restauración de las 105 tablas mediante tablas temporales. La migración Core 12 agregó únicamente `mcp_quote_email_confirmations`; la comparación posterior preservó datos, esquemas previos y estados de los módulos. La credencial del proceso de migración se mantuvo fuera del entorno persistido del servicio. Se conserva la versión anterior para reversión.

Bluehost respaldó el sitio, instaló los 49 archivos verificados y conservó configuración, reglas Apache y assets anteriores. La verificación HTTPS comprobó BUILD, HTML, ruta de confirmación y componente de pantalla contra los hashes del artifact. Readiness 200, proceso activo con hash coincidente y confirmación anónima bloqueada con 403. Las pruebas con PDF y almacenamiento sintéticos comprobaron encolado posterior a la aprobación, rechazo, expiración, otra cuenta, CSRF, revocación y recuperación de recibos sin duplicar el correo. La entrega SMTP real requiere un envío que confirme el usuario. Al verificar la instalación, el cliente habilitado tenía escritura de Cotizaciones aprobada, pero no existía un grant vigente con ese alcance; la prueba interactiva del agente requiere nueva autorización OAuth.

## Nombres de descarga de PDF, 2026-11-11

El cambio de nombres se publicó en main y quedó activo en AWS y Bluehost dentro de la revisión `5b744a3a1dc2e7eb8cee0bed2c67098d7018d471`, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/43067923750). También pasó la [validación aislada del ajuste PDF](https://github.com/Ahcast/Bastion/actions/runs/43068038394), cuya fuente fue la etiqueta `pdf-names-20261111`. Las descargas usan número de cotización, número fiscal o nombre de expediente, con normalización compartida de caracteres incompatibles. Nota de entrega y recibo conservan su tipo antes del número; un borrador sin número usa `proforma-<id>.pdf`. Los listados de Cotizaciones y Facturas ofrecen descargas explícitas, además de la vista previa.

Se verificaron los ZIP, paquetes, BUILD y manifiestos de la revisión integrada, el hash del proceso activo en Lightsail y 47 archivos públicos por HTTPS. Readiness respondió 200 y las rutas de documentos sin sesión respondieron 401. La configuración pública se conservó y los servicios de respaldo, Scout y composición siguieron activos. Las pruebas de CI comprobaron documentos de Facturas, composición integral de Licitaciones, normalización de nombres y encabezado Unicode; las 172 pruebas de frontend pasaron. El cambio de nombres no requiere migración; la migración Core 12 corresponde a la publicación MCP descrita arriba. La descarga física desde una sesión real de navegador queda pendiente de comprobación interactiva.

## Cotizaciones: descuento compacto

El 2026-11-11 se publicó únicamente el frontend de `f2bd8cb6aab21cd333706b840cbd8997cc71ed78` en Bluehost, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/43072729259). El valor del descuento y el dropdown HNL/% ocupan una sola línea, también en la disposición adaptable. Se comprobó visualmente la selección y pasaron las 174 pruebas del frontend, la compilación y CI. Los cálculos y validaciones del descuento se conservan.

Se verificaron el artifact y los 50 archivos instalados; se creó un respaldo privado del sitio (4 475 907 bytes). Se preservaron config.js, las reglas de Apache y los assets anteriores. La ruta Cotizaciones respondió 200 y se cotejaron 48 recursos públicos por HTTPS. No fue necesario publicar AWS ni cambiar datos, permisos o configuración.

## Favicon de Bastion — 2026-11-11

El frontend de `f0d0b89a4a755a82a3b5f0cb9deca0558a2f5ecd` incorpora una fortaleza clara sobre el fondo oscuro del panel. El HTML enlaza el SVG vectorial, el ICO de 16/32/48 px y el PNG de 180 px para accesos directos móviles. Pasaron las 174 pruebas, tipos y compilación de producción en la [verificación de frontend de GitHub](https://github.com/Ahcast/Bastion/actions/runs/43155997151/job/130975940889).

Se verificaron el ZIP, el paquete, BUILD y sus 53 archivos antes de instalar en Bluehost. SHA-256 del ZIP: `d34363dc9eacc417bfa52cd4ce15160dcfb4634dad0a2ce2a7596cbeb1426a8c`. Se creó y cotejó un respaldo privado del sitio de 4 589 925 bytes, preservando configuración, reglas Apache y assets anteriores. La verificación HTTPS comprobó 51 recursos, los tres iconos y sus enlaces en el HTML; SVG y PNG se sirven con los tipos MIME correspondientes. Se retiraron el instalador y el paquete de transferencia temporales. AWS y la base de datos conservaron su versión.

## Órdenes: proveedor por producto y comentario compacto

El 2026-11-11 se desplegó `e7b60e34989a9516ab940f59bd4b9476e7fd0fa5` en AWS y Bluehost, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/43156439314), MCP MySQL y Scout correctos. El selector consulta el catálogo del módulo Proveedores existente y guarda su identificador y nombre canónico por producto. Cambiar la selección comprueba el permiso de lectura del catálogo; conservar la referencia mantiene su instantánea histórica. Comentario ocupa una columna propia con altura inicial de una línea, ampliable, alineada con la descripción y el resto de campos.

Pasaron las 175 pruebas del frontend y las regresiones MySQL 5.7 de selección, permisos, nombre canónico, proveedor renombrado, catálogo deshabilitado, clonación y referencias inexistentes. Se comprobó visualmente el diseño con datos sintéticos locales. La ejecución local de un binario de integración fue bloqueada por Control de aplicaciones de Windows; esas pruebas se ejecutaron correctamente en CI Linux.

Se verificaron artifacts, manifiestos y un respaldo privado de las 106 tablas. No se ejecutaron migraciones; los esquemas, ledgers, configuración y estados de módulos se conservaron. Bluehost instaló 53 archivos y se comprobaron 51 recursos públicos por HTTPS; favicon, config.js, reglas Apache y assets anteriores preservados. SPA y readiness 200; Órdenes y catálogo de Proveedores sin sesión 401. No se crearon proveedores ni registros de negocio de prueba en producción.

## Órdenes: búsqueda por descripción de productos

El 2026-11-11 se desplegó `654b724eae859eed887150181880ac70bda707d3` en AWS y Bluehost, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/43158351672). El buscador y el filtro equivalente de reportes revisan las descripciones de todos los productos, además de los campos de cabecera existentes. Admiten coincidencias parciales sin distinguir mayúsculas y tratan %, _ y ! literalmente. Cada orden aparece una sola vez antes de aplicar la paginación.

Pasaron tipos, pruebas del frontend y las regresiones MySQL 5.7 en CI: coincidencias por modelo parcial, caracteres literales, exclusión de comentarios y tracking, filtros, paginación sin duplicados y consistencia con reportes. Una consulta de solo lectura comprobó la compatibilidad de la expresión JSON en el MySQL publicado sin crear registros.

Se verificaron artifacts, manifiestos y un respaldo privado de 106 tablas antes de sustituir el backend. No se ejecutaron migraciones; los esquemas, ledgers, configuración y estados de módulos se conservaron. Bluehost instaló 53 archivos y se cotejaron 51 recursos públicos por HTTPS, preservando favicon, config.js, reglas Apache y assets anteriores. SPA y readiness respondieron 200; Órdenes y catálogo de Proveedores sin sesión, 401.

## Alta y mantenimiento de clientes MCP — 2026-11-11, Honduras

Se publicó en AWS y Bluehost `3baba2a1a347ef38353f39a23c3b21b7d369e144`, que integra la corrección `df59fe3` y conserva la publicación simultánea de PDF. Pasaron [Core checks](https://github.com/Ahcast/Bastion/actions/runs/43160612343) y [MCP MySQL checks](https://github.com/Ahcast/Bastion/actions/runs/43160612201), incluidas 179 pruebas de frontend, MySQL 5.7, consentimiento, aislamiento/revocación, integridad de metadatos y el SDK MCP oficial. Los binarios de prueba locales compilaron, pero Windows bloqueó ejecutarlos; la ejecución válida se realizó en CI Linux.

El alta de un cliente compatible llega ahora a la revisión de Bastion aunque aún no tenga aprobación administrativa. Después de iniciar sesión se verifican identidad y retorno, se solicita aprobación si hace falta y el usuario consiente por separado. Ajustes muestra conexiones activas propias, aviso de permisos adicionales y desconexión confirmada. Se retiró «Mis solicitudes» de la interfaz; el historial permanece en auditoría. Ver el flujo y el perfil compatible en `06-mcp.md`.

Se verificaron ZIP, paquetes, BUILD y manifiestos antes de instalar. ZIP backend SHA-256 `c4190686094351d3d395efd6806892d501b73f7e4080578522a7cae8962d1361`; ZIP frontend `be83b72a91134acf2b0cd157135d062f243061a15f22bc622314747e6668800b`. El proceso activo coincide con el binario `cb73611052d1e74bf0a7272250c1988952e474679b2aede02b6aa959f2ada346`. Se conservaron respaldos privados de código/configuración y del sitio, configuración existente y assets anteriores. La instalación no ejecutó SQL ni migraciones y no cambió activaciones.

Un primer control detectó una publicación simultánea y se detuvo antes de modificar el servicio. El primer intento de activación posterior falló porque el umask privado dejó el directorio del release en 0700, inaccesible al usuario del servicio; los reinicios agotaron el límite de systemd y la API respondió temporalmente 502. Se recuperó la versión anterior con readiness 200. El instalador se corrigió para aplicar 0755 explícito al directorio, comprobar lectura/ejecución con el usuario real antes del cambio y restablecer el límite de reinicios también al revertir. El intento definitivo terminó con código 0 y la configuración conservada.

La comprobación posterior confirmó readiness 200, MCP anónimo 401 con descubrimiento, conexiones anónimas 403, entrega de una solicitud sintética válida al frontend fijo con 303, CORS del frontend, modo 0755 y hash del proceso activo. API, Caddy y protección de salida MCP están activos, sin errores críticos nuevos en la ventana revisada. Se cotejaron 50 archivos públicos por HTTPS, incluidos los componentes de consentimiento y clientes. La solicitud sintética no registró clientes ni creó grants. No se crearon clientes QA ni registros comerciales en producción. La nueva autorización interactiva real de Grok queda pendiente de comprobación por el usuario; las pruebas de SDK y OAuth aisladas no sustituyen esa evidencia.

## Facturas: búsqueda por descripción de ítems

El 2026-11-11 se desplegó en AWS y Bluehost `3d5182c`, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/43161131064). Facturas y su reporte buscan coincidencias parciales en la descripción de cualquier ítem, con `%`, `_` y `!` literales, sin duplicar resultados ni buscar en notas privadas. Se preservaron la actualización concurrente de MCP, su protección y la configuración; respaldo privado verificado de 106 tablas, sin migraciones. Se instalaron 53 archivos de frontend y comprobaron 50 hashes públicos, la configuración, readiness 200 y rutas privadas anónimas 401. Ver [detalle y validación](modulos/facturas-acciones.md#búsqueda-por-descripción-de-ítems--2026-11-11).

## PDF nativo con nombre y retiro de descargas añadidas — 2026-11-11, Honduras

Se publicó e instaló en AWS y Bluehost `f89fe585e2351598c65bbf5d89f94fd15692e18e`, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/43159373258): 177 pruebas de frontend, formato, auditoría de dependencias e integración Rust/MySQL. Las acciones existentes PDF, Nota de entrega, Emitir Recibo y Vista previa económica navegan a una respuesta privada `application/pdf` con `Content-Disposition: inline`, nombre seguro y variante UTF-8. Se retiraron las cuatro acciones de descarga que se habían añadido a Cotizaciones y Facturas. Las rutas conservan sesión, permisos, versión, límites y validación de referencias; las respuestas JSON anteriores siguen disponibles. El visor reutiliza el generador, la caché S3 y la limpieza temporal existentes, sin guardar una copia persistente adicional.

Se verificaron ZIP, tar, BUILD, manifiestos y proceso activo. ZIP backend SHA-256 `365514beafcd41a564832699cb3d3ba90508980360d9110dcb427dc80c80f04f`; frontend `c2281be08dc5ee7417c6545c3b3ea4f98f2f3aa9f9a987ef665200c29122e4cd`. Se conservó el backend anterior y se cotejó un respaldo privado del sitio de 4 824 720 bytes. Bluehost instaló 53 archivos y se comprobaron 51 recursos públicos por HTTPS, preservando configuración, favicon, Apache y assets previos. Readiness respondió 200 y las nuevas rutas sin sesión respondieron 401. Se retiraron los instaladores y paquetes temporales. La publicación no ejecutó migraciones ni cambió políticas S3.

Chrome abrió una cotización existente desde la acción PDF, con su número en el visor y una URL HTTPS de la API en lugar de Blob; se comprobó el menú sin las descargas añadidas. La verificación del diálogo Guardar como quedó pendiente: el control de Windows se detuvo por no poder identificar con certeza la URL del navegador. No se confirmó un guardado durante la comprobación. Las publicaciones posteriores que integran este commit conservan el ajuste.

## Facturas: diseño del recibo de pago

El 2026-11-13 se desplegó en AWS `bca33b6`, con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/43479091746). El recibo adopta la disposición indicada por el usuario, con datos de la factura, encabezado de empresa y líneas de firma y fecha. Se verificaron visualmente ejemplos sintéticos, se preservaron la configuración y activaciones, y se realizó respaldo privado de 106 tablas sin migraciones. Readiness HTTPS respondió 200 y la ruta privada del recibo sin sesión 401; Bluehost conservó su versión. Ver [alcance y validación](modulos/facturas-acciones.md#presentación-del-recibo--2026-11-13).

## Cotizaciones: PDF de Colaboración en el correo

El 2026-11-13 se desplegó `8be90c48d7228f8385d4970dc8fa36070abef04c` en AWS y Bluehost después de [Core checks](https://github.com/Ahcast/Bastion/actions/runs/43482012062), auditoría de dependencias, Scout control y MCP MySQL exitosos. El preparador ofrece un botón pequeño con selección múltiple por casillas, búsqueda y paginación; sólo muestra PDF legibles y permite retirarlos antes de enviar. La selección pertenece al trabajo de correo cifrado y no cambia la cotización ni sus adjuntos guardados. Se conservan los límites conjuntos de 10 adjuntos adicionales y 20 MiB.

La integración usa el contrato interno de Colaboración para metadatos y snapshots autorizados. Comprueba permisos al encolar y antes de SMTP, además de disponibilidad, tamaño, firma PDF e integridad. Los trabajos anteriores conservan compatibilidad. Pasaron 181 pruebas frontend y las suites Rust/MySQL; las pruebas aisladas verificaron selección entre páginas, rechazo de tipos/tamaños inválidos, acceso denegado y bloqueo del envío si se retira un original. La revisión visual no pudo realizarse porque esta sesión no disponía de navegador local; no se enviaron correos ni se crearon archivos de negocio sintéticos en producción.

Se verificaron ZIP, tar, BUILD.txt y hashes de ambos artifacts. Respaldo privado MySQL: 14 989 258 bytes, SHA-256 `505e9bb253cfa7f5bff5a66cc30b2c110c9aae3cde3fad09dc53b5c8c195ab7e`; respaldo del sitio: 5 152 168 bytes, SHA-256 `2f0778ebcef8d6f794a9a72a960c1a711c5e9880478fe881500692fc829f1f8d`. Datos de cotizaciones, migraciones y activaciones preservados, sin migraciones ni cambios IAM/configuración. Bluehost conserva config.js con MCP, reglas de Apache y assets anteriores; 53 archivos instalados y 51 recursos HTTPS verificados. Readiness 200 y acceso anónimo a Cotizaciones/Colaboración 401; ruta web Cotizaciones 200.

## Órdenes y Facturas: filtros persistentes — 2026-11-16

La solicitud de filtrar por cliente, fechas y estado y conservar la selección al regresar se implementó en `0f34a851fb56f8e4b63289248308352f5cf334a2`, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/43824682318), MCP MySQL y Scout correctos. Ambos listados aplican las condiciones en SQL antes de paginar; las fechas son inclusivas. Órdenes conserva también sus límites de importe. La interfaz separa los campos en edición de los filtros aplicados, conserva filtros y página por usuario, módulo y pestaña durante la sesión, y permite limpiarlos. Cerrar sesión o perder la autenticación limpia la memoria.

Pasaron las 182 pruebas locales del frontend, tipos y compilación. Las regresiones nuevas comprueban aplicación explícita, recuperación al cambiar de módulo, página, separación por usuario y limpieza; MySQL 5.7 verifica filtros combinados, límites inclusivos y exclusión por cliente, fecha y estado. CI compiló Rust, ejecutó pruebas del workspace y las integraciones. Control de aplicaciones de Windows bloqueó los ejecutables locales de compilación Rust; se detuvo ese árbol temporal y la validación efectiva se completó en CI Linux.

AWS ejecuta `0f34a85`, con hash del proceso activo cotejado contra el artifact oficial. Se verificó un respaldo privado de 106 tablas; no hubo migraciones y se conservaron ledgers, configuración y activaciones. La instalación de Bluehost detectó una publicación concurrente y se detuvo antes de modificar archivos: el frontend ya ejecutaba `f3afc6ab5cbddad64566e7f74a4d0e69aca63ff7`, descendiente de `0f34a85`, con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/43825742592). Se comprobó que los archivos de filtros son idénticos y se conservó esa publicación, que incorpora también los ajustes de Procesos.

Se verificaron los artifacts y manifiestos de ambas versiones. El manifiesto instalado del frontend difiere del oficial únicamente por config.js preservado, con su hash conocido. Desde una conexión externa se cotejaron 51 recursos públicos HTTPS con el paquete oficial; ambas rutas SPA respondieron 200, readiness 200 y las APIs de Órdenes y Facturas sin sesión 401. La consulta desde el propio hosting recibe además el script de analítica de Cloudflare; esa transformación no aparece en el HTML instalado ni alteró los hashes externos. Se retiraron los paquetes temporales transferidos por esta tarea. No se crearon documentos comerciales de prueba en producción.

## Contabilidad: preparación del primer corte — 2026-11-16

El código incorpora la migración aislada `bastion-server migrate-contabilidad`, que crea únicamente las tablas y el catálogo de Contabilidad. Antes de ejecutarla, verificar respaldo privado y estado de migraciones; usar el operador existente de MySQL. Añadir `contabilidad` a `BASTION_ALLOWED_MODULES` conservando los otros módulos. El arranque comprueba checksums y registra el módulo desactivado. La activación pertenece al Core y no habilita roles personalizados. Compilar o aprobar CI no equivale a desplegar ni activar; registrar la evidencia de publicación por separado.


## Contabilidad publicada y activa — 2026-11-16, Honduras

Se instaló `ca7e3d17b85a31ace20f59aa547d88c2f9c6a635` en AWS y Bluehost con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/43828391232): 187 pruebas frontend, compilación, formato, auditoría de dependencias y regresiones Rust/MySQL 5.7. La integración comprueba cuentas, permisos, versiones, idempotencia, cierre/reapertura, reversos, balance y propuestas de Gastos, Facturas emitidas y Órdenes recibidas. El test de Órdenes respeta la semántica Legacy: `sale_price` contiene costo; Contabilidad consume `investment_total` del propietario. MCP y Scout conservaron sus comprobaciones aprobadas.

Se verificaron ZIP, tar, BUILD y manifiestos. El respaldo privado contiene 16 293 507 bytes, SHA-256 `79b590e7aebb18036122abe7b66c8d53764123d085025060f0eabdbd5aa5c355`. Se restauraron sus 106 tablas en tablas temporales y se cotejaron sus datos. La migración aislada añadió seis tablas, incluido su ledger, y 64 cuentas; los esquemas y datos anteriores permanecieron iguales. Sólo se añadió Contabilidad a la allowlist. No se persistieron credenciales de migración ni se crearon usuarios MySQL.

El primer intento se detuvo antes de migrar y repuso el backend anterior porque el verificador no reconocía los INSERT de Cotizaciones con lista explícita de columnas. El respaldo contenía sus 19 registros. Se corrigieron el lector de restauración y las huellas de datos para aceptar ambos formatos; la comprobación específica dio igualdad y el segundo despliegue completó la comparación de las 106 tablas. El servicio se detuvo durante las comprobaciones transaccionales y se verificó readiness al arrancar.

Bluehost instaló 55 archivos y conservó config.js y reglas Apache. Se verificaron 53 recursos públicos por HTTPS. ZIP backend SHA-256 `a5a1df5dd86a48c8341a9f1b4282b5df992cae59c3ea97a9499c0842685ac7d4`; ZIP frontend `940ced0bfa81cbb181336c82ae1e47eacb5e078e3ef9367de27b87d4ddfc8f76`. Las consultas HTTPS desde AWS encontraron un fallo de negociación TLS; la comprobación local del servicio y la comprobación HTTPS desde la conexión externa pasaron, sin desactivar validación de certificados: readiness 200 y rutas privadas anónimas 401.

La activación se realizó mediante la sesión administrativa existente y el flujo auditado del Core. No hay permisos concedidos a roles personalizados. La revisión del navegador confirmó catálogo, diario vacío, fuentes de Gastos/Facturas/Órdenes, formulario con guardado bloqueado sin líneas válidas y balance en cero. Quedó abierto `2026-11`; se comprobaron cero asientos y cero líneas. No se guardaron documentos contables sintéticos ni saldos de apertura inventados. Las fichas simples de inventario, activos y planilla siguen como etapas posteriores.


## Dos sesiones por usuario: despliegue verificado — 2026-11-16

Se instaló en Lightsail el backend `4d6e7a00c031acf4d8fe3a615fd78313316d4375`, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/43836538435), MCP MySQL y Scout exitosos. Permite dos sesiones simultáneas; un tercer acceso autenticado reemplaza atómicamente la más antigua. Las sesiones vencidas no ocupan cupo y la revalidación TOTP sólo renueva el dispositivo presentado por cookie e IP. No requiere migraciones ni cambios de frontend; Bluehost conserva su publicación existente.

Las pruebas de MySQL 5.7 verificaron PC/móvil simultáneos, CSRF independiente, ingresos concurrentes, tercer ingreso, intentos fallidos sin revocación, sesiones expiradas, acceso por código de recuperación, cierre individual/global, cambio de contraseña, cambio de TOTP y desactivación de la cuenta. También comprobaron que la revalidación de un equipo no renueva la confianza del otro. Las pruebas y cuentas sintéticas se ejecutaron únicamente en bases desechables de CI.

Se verificaron el ZIP (`cf7ec4ba1457833a4ee51a7f510cb2872d3ae09e3a48a965a4fa72685d2635ad`), el paquete, BUILD, manifiesto y ejecutable activo (`6e69ecfb857998ce268560fc7c80616614d9b32e41a77f1f4949dba6e86e8210`). Readiness respondió 200; sesiones, perfil y dispositivos respondieron 401 sin autenticación, con CORS para el origen exacto. API, respaldos, Scout, salida MCP y socket de PDF siguieron activos, sin errores del backend en la ventana revisada. Se conservó `ca7e3d17b85a31ace20f59aa547d88c2f9c6a635` para reversión y se retiraron los instaladores temporales. No se crearon cuentas ni registros de prueba en producción, ni se cerraron sesiones reales para ensayar el flujo.

## Requisito de rutas SPA — 2026-11-18

La navegación web usa rutas de módulos, secciones y registros. Bluehost conserva su fallback existente a `index.html` para rutas que no sean archivos/directorios; los assets tienen referencias absolutas. Al publicar se deben conservar `config.js`, `.htaccess` y CSP, verificar el hash del paquete CI y respaldar la versión anterior. Comprobar por HTTPS rutas anidadas y sus recursos además de `/`; un HTTP 200 por sí solo no acredita que el módulo esté autorizado o funcionando. Ver [rutas y prueba manual](14-navegacion-web.md).

## Rutas web publicadas — 2026-11-18 (Honduras)

- Frontend activo: `3896f0032244a3446ac35c77d04cbea6bee7b0ee`, publicado a las 09:07 en Bluehost. Incluye navegación `ce32f91` y corrección de historial `9b14738`; el último commit incorpora el parche de dependencias de correo en el repositorio.
- [Core checks 44330334149](https://github.com/Ahcast/Bastion/actions/runs/44330334149): frontend (197 pruebas), formato, auditoría Rust, compilación y pruebas completas aprobados. MCP/MySQL y Scout también aprobaron. Auditoría npm de producción: cero vulnerabilidades.
- Artifact web `14439086424`, ZIP SHA-256 `7adf056680920108892344419f1e8bab26ee99654303a6db20c010f735cffb8a`; paquete tar.gz SHA-256 `fb11075a570671f6d68278608acf8cd62b04c74c8a83f858f03ef9f50cb37ac4`. Se verificaron BUILD y los 55 archivos del paquete; 53 recursos públicos cotejados por HTTPS y 13 rutas anidadas con el mismo index del despliegue.
- Versión anterior `bb5d2f2d7d2e1b4393ee6b9742c7ccd4f1456c1c` respaldada fuera del directorio público: `~/.config/bastion/backups/before-web-routes-20261118T150706Z.tar.gz`, 5,657,280 bytes, SHA-256 `e06029aca8a9a5680591425d4bda8ca44e6207563ccc875bdcd8fd0a4d4d2360`. Contenido del respaldo cotejado antes de reemplazar el index. Comprobante privado `~/.config/bastion/release.json`.
- Conservados `config.js`, `.htaccess`, CSP y assets anteriores. Los instaladores y paquetes temporales se retiran después de verificar; se conserva la entrega activa y el respaldo privado.
- Chrome, con una sesión existente: navegación a todos los módulos y Ajustes; cotización existente en modo consulta con Atrás → listado, Adelante → documento y recarga; Mi cuenta → Seguridad → Roles con historial correcto; expediente existente → Variables con enlace persistente y recarga. Sin errores de consola observados. No se crearon cuentas, registros ni documentos de prueba en producción.
- Las pruebas de denegación de permisos, cambios sin guardar y cancelación de cargas se ejecutaron en fixtures aislados. No se alteraron permisos ni documentos reales para comprobar esos casos.
- Este despliegue cambia el frontend Bluehost. El parche `lettre 0.11.24` está en GitHub y pasó CI; **su activación en el backend AWS queda pendiente de un despliegue del backend**. No se reinició AWS ni se aplicaron migraciones de base de datos.

Contrato y ejemplos: [Navegación web](14-navegacion-web.md).

## Navegación en varias pestañas publicada — 2026-11-20 (Honduras)

- Frontend activo en Bluehost: `71d210c44926d906287eefe78a69a85e8246efc9`, publicado a las 08:17. Menú principal, secciones de Ajustes y accesos a módulos desde Inicio usan enlaces nativos; el clic normal conserva navegación SPA y guardas.
- [Core checks 44751212082](https://github.com/Ahcast/Bastion/actions/runs/44751212082): frontend aprobado con 199 pruebas, compilación y auditoría npm sin vulnerabilidades. Las regresiones incluyen modificadores, botón central, destinos y aviso de cambios sin guardar. Formato y auditoría Rust aprobados.
- Artifact web `14635830912`: ZIP SHA-256 `2ff5c0490e11e2522efa9aa226e1969c4d7e718769d2a6c6ec4aa7f9ca0aaddc`; paquete tar.gz SHA-256 `94aea2b7d951a94d7359b370fe491d67526bab032bf1841a827737911a06c16d`. BUILD y 55 archivos verificados; 53 recursos públicos cotejados por HTTPS.
- Respaldo privado anterior: `~/.config/bastion/backups/before-new-tabs-20261120T141704Z.tar.gz`, 5,829,518 bytes, SHA-256 `a064390ca38e9cfd69ca3c514b51e9c6e1dbefd1e67e3d84332312379aa76114`. Contenido cotejado antes de reemplazar el index. Conservados config.js, reglas Apache, CSP y assets anteriores. Instaladores temporales retirados; entrega activa y respaldo conservados.
- Chrome con una sesión existente: clic normal a Cotizaciones y Ctrl+clic a Facturas; ambas pestañas cargaron sus respectivos módulos, conservando la original en Cotizaciones y sin nuevo ingreso. No se crearon cuentas ni registros de prueba en producción.
- Esta publicación modifica únicamente el frontend Bluehost. No cambia permisos, límite de sesiones, API ni MySQL; no se reinició AWS ni se aplicaron migraciones. La publicación pendiente del parche de correo del backend conserva el estado registrado el 2026-11-18.

## Backend actualizado y recuperación ensayada — 2026-11-20

Se publicó `71d210c44926d906287eefe78a69a85e8246efc9` en Lightsail a las 11:03 de Honduras, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/44751212082). Queda activado el parche de correo `lettre 0.11.24` / `email-encoding 0.4.3` que estaba pendiente el 18 de noviembre. No hubo migraciones ni cambios de configuración o arquitectura. Bluehost ya tenía el frontend de ese commit.

Se verificó el ejecutable del proceso activo, readiness HTTPS/MySQL 200, cuatro rutas privadas anónimas 401 y CORS para el origen exacto. Continúan activos API, respaldos, Scout, protección de salida MCP y socket PDF. Se conservaron la versión anterior y el respaldo integral de 80,006,485 bytes generado antes de publicar.

La recuperación de ese respaldo real pasó en un entorno aislado: 112 tablas y sus datos/esquemas, 10 archivos locales, dos SQLite íntegras y 104 objetos por API S3 local. Clave recuperada desde S3, descifrado comprobado, sesiones/dispositivos de la copia revocados y backend recuperado disponible. El candidato nuevo leyó 41 registros y recalculó sus importes sin diferencias; generó PDF de cotización/factura y rechazó solicitudes sin CSRF o permisos. El destinatario autorizado confirmó recepción en Recibidos del único mensaje SMTP de comprobación.

No se crearon cuentas ni datos de prueba en producción. Se retiraron de AWS todos los procesos, copias de datos, MySQL, S3 temporal e instaladores del ensayo. Se conservan únicamente versiones, respaldo y comprobantes privados. [Evidencia, hashes, alcance y límites del cierre operativo](21-cierre-operativo-produccion.md).

## Recuperación del escáner de licitaciones — 2026-11-22

Publicado primero en [Scout `e84241e`](https://github.com/Ahcast/bastion-scout/commit/e84241e84120fb04c817c7ab143b882f4aed4ec5)
e instalado en AWS tras 67 pruebas locales y [Scout checks aprobados](https://github.com/Ahcast/bastion-scout/actions/runs/44998223225).
Excluye las contrataciones directas incluidas por HonduCompras en su búsqueda agrupada
y termina el recorrido al llegar a una página enteramente vencida, con fechas legibles
y orden descendente continuo. [Condición y límite del corte](modulos/procesos-lista-corta.md#recuperación-del-escáner--2026-11-22).

La entrega activa es `/opt/bastion-scout/releases/licitaciones-e84241e84120`;
paquete SHA-256 `07019d0db663671179b37cff9983eac8bfd20172b44fa53e98e9d4c7f35e93ad`.
Se conservaron SQLite íntegra, JSON/CSV, entrega anterior y servicio en un respaldo privado
antes del cambio. Se corrigió el permiso del directorio nuevo tras el primer arranque
fallido y se comprobó el acceso con el usuario operativo. El siguiente recorrido real,
de 01:29:23 a 01:31:26 de Honduras, terminó con código 0: 4 páginas, 42 vigentes,
3 coincidencias BID/UCP/JICA y cero pendientes; 42 puntuaciones reutilizadas sin llamadas nuevas a IA.

Chrome recibió la nueva fecha de extracción y dejó de mostrar el aviso de cobertura parcial.
Se mantienen el temporizador de 13:05 a 18:05, bloqueo común, perfil privado de Licitación,
configuración y pipeline de Compra Menor. Esta recuperación modifica únicamente el escáner;
no requiere despliegue de frontend, reinicio de API ni migraciones.

## Órdenes: tabla a todo el ancho y desplazamiento interno — 2026-11-28

Se publicó únicamente en Bluehost el frontend `08d94ead2dac64cb28371cd91be8653f128a9b44`, sobre `71d210c44926d906287eefe78a69a85e8246efc9`. La limitación venía de max-width:1600px en .content y de la conversión global de tablas a tarjetas en móvil. El CSS de Órdenes amplía su contenedor padre cuando contiene el listado, conserva padding y espacio del menú lateral y mantiene siete columnas y encabezados con desplazamiento horizontal interno. El editor y los demás módulos conservan su disposición.

Pasaron tipos, las 199 pruebas locales del frontend, compilación y [frontend-auth de CI](https://github.com/Ahcast/Bastion/actions/runs/46227706852/job/141236376174); formato también aprobado. Chromium verificó 15 disposiciones en diez anchos, de 320 a 2560 px, tanto sobre la compilación local como sobre el artifact oficial. Se midieron columna principal, contenido, tabla y ancho del documento, con menú lateral abierto/contraído, navegación móvil y Acciones abierto tras desplazar horizontalmente la tabla. El menú permanece en el portal al body y dentro del viewport. En 2560 px con lateral abierto, el contenido pasó de 1600 a 2312 px y la tabla ocupa 2248 px descontando padding. En 320 px el contenedor mide 296 px y el documento sigue midiendo 320 px.

El workflow global no se considera aprobado: [rust-dependency-security](https://github.com/Ahcast/Bastion/actions/runs/46227706852/job/141236375978) rechazó RUSTSEC-2026-0592 para url 2.5.8, ya presente en Cargo.lock antes de este cambio. No se modificó ni exceptuó la auditoría. Esta publicación está limitada al artifact estático cuyo job de frontend fue aprobado; no se instaló el backend ni se cambiaron dependencias Rust, MySQL, configuración o activaciones. El aviso de la dependencia Rust queda pendiente de atención propia.

ZIP, paquete, BUILD y manifiestos del frontend verificados antes de instalar. Se creó y cotejó un respaldo privado de 6 002 904 bytes, SHA-256 `3701643cd5e7c524b96c329d48a4c2bc968ab3be2ff248c020a6a4e776129f5e`. Se conservaron config.js, reglas Apache/CSP, iconos y assets anteriores. Se comprobaron 55 archivos instalados y 53 recursos públicos por HTTPS; Órdenes y Facturas respondieron 200 como SPA y readiness 200. Se retiró el paquete de transferencia temporal. No se crearon documentos comerciales de prueba en producción.

## Menú lateral automático publicado — 2026-11-28 (Honduras)

Frontend `ef06f747e2856089ebdbff52def4a8d39d965abf` activo en Bluehost a las 23:30. El menú inicia oculto en escritorio y celular; seleccionar un módulo lo vuelve a ocultar y el botón ☰ permite abrirlo. Se conservan las guardas de cambios sin guardar, permisos y enlaces en otras pestañas. Incluye los ajustes concurrentes de la tabla de órdenes presentes en `3e13213`.

[Core checks 46228765142](https://github.com/Ahcast/Bastion/actions/runs/46228765142) aprobados: 200 pruebas frontend, compilación, auditorías y pruebas de Rust. Revisión local con respuestas simuladas: 24 vistas de navegación/formularios y 25 estados de la tabla de órdenes en 15 anchos; la verificación móvil de CI también aprobó. El guion de órdenes se adapta al menú inicialmente oculto para seguir verificando ambos estados.

Artifact web `15297006768`: ZIP SHA-256 `f9f93301dc08ee68734a7944d633c88151e7f6cee8a949ad6775d554599eab3e`; tar.gz `be799d151f1e8133a6b59944630ce81e349d6c350fdfb9b5e95b662c360dd666`. Se verificaron 55 archivos instalados, 53 recursos públicos por HTTPS y tres rutas anidadas. Respaldo privado anterior verificado: 6,174,595 bytes, SHA-256 `46896add6a8ae2294d4c20d778845ce36da864cac618fa39cb832112603ddbcb`. Conservados config.js, reglas Apache y assets anteriores. Paquete temporal retirado.

Esta publicación modifica únicamente el frontend. No reinicia AWS ni instala los cambios de dependencias del backend incluidos en el historial de GitHub; tampoco modifica MySQL ni crea datos de prueba en producción.
## Órdenes: textos adaptables y aviso RustSec resuelto — 2026-11-28

Se desplegó `ea7f96b83babd620366b2c08cedcbef6b452e6c3` en AWS y Bluehost. Integra la corrección funcional `3e13213` y conserva la navegación con menú automático de `ef06f74`. [Core checks](https://github.com/Ahcast/Bastion/actions/runs/46229297474), [Android](https://github.com/Ahcast/Bastion/actions/runs/46229297527) y [Scout](https://github.com/Ahcast/Bastion/actions/runs/46229297464) terminaron aprobados. MCP MySQL aprobó para la misma corrección Rust en [la fuente 3e13213](https://github.com/Ahcast/Bastion/actions/runs/46228716232); los commits posteriores modifican navegación y pruebas web. El selector obsoleto de la prueba móvil quedó corregido en la integración de navegación, sin retirar verificaciones.

La adaptación anterior medía el ancho del documento pero no la invasión del texto entre celdas. La causa era white-space:nowrap heredado sobre el cliente y las referencias. Ahora saltan de línea, incluso sin espacios, dentro de sus propias celdas; la tabla se adapta al ancho de la columna principal y reserva desplazamiento interno por debajo de 680 px. Los filtros colocan sus botones en una fila propia. Se verificaron 25 disposiciones Chromium entre 320 y 2560 px con datos sintéticos largos, menú lateral abierto/contraído, geometría de cada fragmento de texto y Acciones dentro del viewport. Se repitieron sobre el artifact oficial. La misma prueba detecta el fallo en la entrega anterior. Pasaron 199 pruebas del frontend y 24 comprobaciones de navegación móvil integrada.

El aviso pendiente RUSTSEC-2026-0592 queda resuelto: url se exige desde 2.5.9, con lockfile actualizado a esa versión y form_urlencoded 1.2.3. La auditoría Rust aprobó sin excepciones nuevas. El log de CI confirma que pasó la regresión de 10 000 niveles blob en un hilo con pila de 256 KiB, conservando también el origen HTTPS de un blob simple. No se desactivó ni debilitó el verificador de dependencias. Esto cierra el pendiente registrado en la publicación anterior.

AWS conserva un respaldo privado verificado de 112 tablas, configuración y worker previo; SHA-256 del dump `85cee71f9018d91477ec2c78694c4c3b7db6eeb359c30c05024ab9ab2d4abf36`. No hubo migraciones: tablas, ledgers, configuración y activaciones se conservaron. Se cotejaron contra CI el ejecutable del proceso activo, su Cargo.lock y el worker PDF actualizado. El worker sigue rechazando la ejecución fuera de su aislamiento y el socket continúa activo. La versión previa del backend era `71d210c`; ambas sustituciones disponen de reversión al respaldo.

Bluehost conserva un respaldo privado de la publicación concurrente `ef06f74`, de 6 344 656 bytes, SHA-256 `a8e1e766eb603c19e49c01b2fdf2b17e8c2a31a84f00393c3332551904f6e388`. Se comprobaron ZIP, paquetes, BUILD, manifiestos y 55 archivos instalados; config.js, Apache/CSP, iconos y assets anteriores preservados. Se cotejaron 53 recursos públicos HTTPS; Órdenes y Facturas SPA 200, readiness 200 y ambas APIs sin sesión 401. Se retiraron las transferencias temporales, conservando entregas y respaldos. No se crearon documentos comerciales, cuentas ni correos de prueba en producción.

## Licitaciones: columnas de precios por expediente — 2026-11-28, Honduras

Se fusionó la [PR #41](https://github.com/Ahcast/Bastion/pull/41). La configuración se comparte entre todos los lotes y permite columnas de texto propias y visibilidad de las columnas estándar, incluidas las cinco básicas. Los datos básicos ocultos se completan desde el detalle del ítem. Se conserva el valor de una columna al ocultarla. Los expedientes nuevos parten de las cinco básicas y los anteriores mantienen su formato hasta guardar una configuración.

AWS activó el backend `8f33279fa1347dcc426e83b1036b588682e0bac3`, validado por [Core checks 46229489381](https://github.com/Ahcast/Bastion/actions/runs/46229489381). Bluehost activó el frontend `b6f5447ad14b7440e0535c0d5d64a1134ff3bc40`, validado por [Core checks 46230267551](https://github.com/Ahcast/Bastion/actions/runs/46230267551). Ambos workflows finalizaron correctamente. Se cotejaron los fuentes de producción de cada componente contra main. La integración conserva las publicaciones concurrentes de Órdenes, menú lateral y la corrección de url 2.5.9.

Antes de la migración 12 se generó un respaldo MySQL privado de 4 979 594 bytes, SHA-256 `d477635373480c3cac87c2d295beb5054b68577806623dfaa2d96b6c56598d6a`. Se restauraron sus 112 tablas en MySQL 5.7.44 aislado y sin red, y se cotejaron los datos de Licitaciones y el registro de módulos. La migración añadió únicamente price_columns_json. Las filas existentes conservaron sus datos y configuración previa. Se verificaron también las activaciones después del reinicio. Se retiraron el motor temporal, el instalador y los datos restaurados.

La validación cubrió controles de edición, columnas ocultas, valores literales seguros en Typst, permisos y versiones. CI generó la vista previa y el PDF final con una columna propia y una básica oculta. La revisión visual de seis PDF sintéticos verificó BID, STD y JICA con columnas propias y ocultas. Los cálculos coincidieron con las plantillas instaladas. No se editaron expedientes reales para probar la función.

Se verificaron 55 archivos frontend instalados y 53 hashes públicos, tres rutas SPA y readiness HTTPS 200. Las rutas privadas respondieron 401 y los cambios anónimos de estado y columnas fueron rechazados con 403. Bluehost conservó configuración, reglas Apache y assets anteriores, con respaldo comprobado SHA-256 `277bc075ddda49fb06e38a844fe6747a8fc6f273c7661f5d37de127511ba05b8`. Se conservó el trabajador PDF actualizado por el despliegue de seguridad, SHA-256 `0d2a34663dff077f8c2ea65878f374290ef13f1042c1ae062c65bef69a8680ea`. Comprobantes en `/var/lib/bastion-deploy/price-columns-8f33279fa134/` y registro activo en `/etc/bastion/release.json`.

### Ajuste de edición y cierre — 2026-11-29, Honduras

Bluehost actualizó el frontend a `6303f6cbe80289dceb0a59512b3243c57b11e3ef`: los datos básicos ocultos conservan descripciones de varias líneas y los campos de las filas muestran sus etiquetas en pantallas pequeñas. Las once pruebas de lotes y TypeScript aprobaron; todos los jobs de [Core checks 46231311563](https://github.com/Ahcast/Bastion/actions/runs/46231311563) aprobaron. Se comprobaron de nuevo 55 archivos instalados, 53 hashes públicos HTTPS, tres rutas SPA, readiness y rechazo de accesos anónimos. Se preservaron config.js, Apache y assets anteriores. Respaldo Bluehost SHA-256 `0b8a004b6a45591f1b500dd29fc1f29dd26668999d0101fdbdfa676fd01076a6`.

El backend permanece en `8f33279fa1347dcc426e83b1036b588682e0bac3`, con migración 12 y worker PDF verificados. Los registros privados de despliegue reflejan el frontend actualizado. Se regeneró el contrato nativo a partir de la nueva operación y sus esquemas: generación reproducible y pruebas de contrato locales aprobadas. En [Android 46231838414](https://github.com/Ahcast/Bastion/actions/runs/46231838414) aprobaron compilación, lint, cobertura de contratos y disposición móvil; la matriz de arranque seguía en ejecución al registrar este cierre. No se cambió ni distribuyó la aplicación nativa.

## Licitaciones: guardar oferta economica incompleta - 2026-11-29, Honduras

Se publico y desplego `44bec9e569e052bf9e1dc0f4f34efd7076664e20` en AWS y Bluehost, con [Core checks aprobados](https://github.com/Ahcast/Bastion/actions/runs/46232219980). Guardar lote y Guardar expediente conservan los campos vacios para continuar despues. El total es provisional y se calcula sobre una copia de los datos; los vacios persistidos no se sustituyen por ceros. Se mantienen los limites de texto, numeros y fuente. La preparacion de Typst y la vista previa siguen exigiendo los datos completos.

Pasaron doce pruebas del editor, TypeScript, pruebas Rust de borradores BID/STD/JICA, rechazo de numeros invalidos e integracion MySQL que guarda y reabre un lote incompleto sin perder los vacios. CI aprobo tambien las integraciones existentes y el PDF aislado. No se modificaron expedientes reales para probar el cambio ni se aplicaron migraciones.

Se verificaron ZIP, tar, manifiestos y ejecutable del proceso activo. Paquete backend SHA-256 `296a4b7b965ef569c653e5c28473b62d7f1812e9ad6b108d51065c7f80c13dbe`; frontend `527dab4706cb79c1e107d14edc5595e762b5c0aa3689774afa559ab9fc3e23da`. Se preservaron el backend previo, el worker PDF, la configuracion y las activaciones. Bluehost conserva respaldo de 6 676 665 bytes, SHA-256 `313329399bdc61c69e27b308d446884401c776611c6f6c2a3f46e58f3813e6a3`, junto con config.js, Apache y assets anteriores. Se comprobaron 55 archivos instalados y 53 hashes publicos HTTPS, tres rutas SPA, readiness 200 y rechazo de accesos anonimos. Comprobantes privados en `/var/lib/bastion-deploy/incomplete-economic-offer-44bec9e569e0/`; registro activo actualizado.

## Facturas: encabezados y columnas compactos — 2026-11-29, Honduras

AWS activó `535400d1a67925b14433026c1a7ba57c7fcecb43` a las 00:39 de Honduras, sobre `44bec9e569e052bf9e1dc0f4f34efd7076664e20`, con [Core checks 46233710135 aprobados](https://github.com/Ahcast/Bastion/actions/runs/46233710135). Factura, Factura Proforma y Nota de entrega usan un párrafo continuo para los datos de empresa, sin saltos de línea guardados ni estado visible; logo y metadatos ocupan menos espacio. Las columnas numéricas se ajustan al contenido y dejan el espacio restante a Descripción. Los valores conservan 9 pt y los encabezados de columna usan 8 pt. El recibo conserva su diseño.

Se compilaron y revisaron PDF sintéticos con y sin logo, dirección multilínea, textos y referencias largos, importes grandes y varias páginas. No hubo desbordamientos; se conservaron encabezados de tabla repetidos y texto del recibo. En el caso de referencia, Descripción pasó de 42,9 % a 61,9 % del ancho de Factura y de 80,0 % a 91,8 % en Nota de entrega. La tabla empieza aproximadamente 183 pt y 152 pt antes, respectivamente. El ejemplo de doce ítems pasó de dos páginas a una; el de 65 ítems, de cuatro a dos.

ZIP backend SHA-256 `16320600a25c56fbf4e3e3c508fad9f74ad3044c0b72713ec364a5120d40a231`, ejecutable activo `9503f2c4d8725bb94af4eb5302713e4f6d00f4d49186e4282d4baa3504ad8f6e`. BUILD, manifiestos, proceso y plantilla incorporada verificados; plantilla SHA-256 `c8a533b3a246819a98da221f548871bdbec91e7099ab0db3b9f53641af57dcb8`. Respaldo privado de las 112 tablas en `/var/backups/bastion/before-invoice-header-20261129T063751Z`, SHA-256 `99ca61d858ded091b16579c5db0b117fa92c2879bfca85c3a629e946b7d5d430`. Sin migraciones: se cotejaron esquema, registros de migración, configuración y activaciones antes y después. No se crearon ni editaron documentos comerciales de prueba en producción.

Bluehost conserva `44bec9e569e052bf9e1dc0f4f34efd7076664e20`, config.js y reglas Apache; esta publicación instala únicamente el backend e incluye el arreglo concurrente de saldo pendiente de Inicio presente en `323f0fd`. Readiness HTTPS 200 y listado/PDF de factura, nota de entrega y recibo sin sesión 401. La identidad del PDF incluye la plantilla: al abrirlo de nuevo se genera la presentación actual sin modificar los datos o la numeración fiscal.

## Reportes en Excel y pendientes de compra · 2026-11-29

AWS y Bluehost publicaron `5cb0827`. Se verificaron el ejecutable activo, los 53 recursos públicos, la ruta de Reportes (200), la salud del backend (200) y el rechazo de consultas y exportaciones sin sesión (401). Los respaldos de la versión previa quedaron en los hosts. Este cambio se instaló sin migraciones. La apertura de los tres archivos XLSX y sus valores se comprobaron con un lector independiente en las pruebas HTTP de MySQL 5.7. [Core checks](https://github.com/Ahcast/Bastion/actions/runs/46233932133).


## Inicio: facturas con saldo pendiente — 2026-11-29, Honduras

Corrección `323f0fd`: la etiqueta «Borradores» presentaba antes todas las facturas no eliminadas del período. El resumen ahora cuenta únicamente facturas Enviado con saldo mayor que cero y muestra saldo por cobrar, total original, número fiscal, cliente y fecha. Contador, gráfico y tabla comparten el filtro; Mes/Año/Todo se aplican a la fecha de factura. No modifica documentos, pagos, permisos ni esquema.

[Core checks 46233568313](https://github.com/Ahcast/Bastion/actions/runs/46233568313) aprobó la compilación, auditorías y pruebas, incluidas emisión, pago parcial/completo, eliminación lógica, períodos y permisos en MySQL aislado. Pasaron las seis pruebas de dashboard web y Android/QA móvil. La consulta de producción fue sólo de lectura y confirmó 15 facturas del mes, cero borradores y 15 con saldo pendiente; no se crearon cuentas ni documentos de prueba.

El backend concurrente `535400d` incorporó la corrección y se verificó su proceso activo. Se publicó el frontend oficial de ese mismo commit, con respaldo privado verificado y conservación de config.js, Apache y assets anteriores: ZIP SHA-256 `94652b210fab6bef008c0805e201aca74ba87cae3240f00f7e9c66a7aa436481`, tar.gz `5a4f4df932a1ad61f4f538dc1871a773edf982d55c99fd8b644e919eb0461caf`; 55 archivos instalados, 53 hashes públicos y tres rutas SPA comprobadas. La publicación posterior de Reportes dejó AWS y Bluehost en `5cb0827bc64c60d8661535a83fedd5a4f9eba421`, con [CI aprobada](https://github.com/Ahcast/Bastion/actions/runs/46233932133). Se cotejaron las funciones de dashboard y el frontend con la corrección probada y se verificaron nuevamente sus recursos públicos.

Readiness HTTPS respondió 200, el dashboard sin sesión 401 y permanecieron activos API, respaldos, Scout y socket PDF. Se verificaron firma y checksums del respaldo S3 de 65,050,780 bytes del 28 de noviembre, SHA-256 `0979a6b3d66df07de55c66a855948608b3bb79db41e0fc836fb139931a1c528b`. La transferencia de backend descartada y la copia temporal del respaldo se retiraron de AWS. No fue necesario otro reinicio para este trabajo después del despliegue concurrente.

## Facturas: estructura ordenada y dinero a la derecha — 2026-11-29, Honduras

AWS activó `421e95bd25c0662d868d138f355e03446b35f189` a las 01:09 de Honduras, sobre `5cb0827bc64c60d8661535a83fedd5a4f9eba421`, con [Core checks 46235843568 aprobados](https://github.com/Ahcast/Bastion/actions/runs/46235843568). Factura y Proforma muestran título/número/fecha en tres columnas y cliente/RTN en una banda independiente. La tabla sigue el orden de la referencia: Cantidad, Descripción, Precio unitario, Descuento e Importe. Términos, descuentos, referencia y registros fiscales se ubican abajo a la izquierda, junto a los totales de la derecha; ambos bloques permanecen juntos al cambiar de página. La Nota de entrega usa la cabecera común, Cantidad/Descripción y referencia después de los ítems. Los campos monetarios de tabla/resumen y el total tabular del recibo se alinean a la derecha; los textos narrativos conservan su disposición.

PDF sintéticos revisados con/sin logo, proforma, entrega, recibo, referencias largas, cantidades grandes y varias páginas. Se verificaron márgenes, continuidad de ítems y encabezados repetidos. Una prueba sobre el PDF renderizado usó precios 12.34, 100.00 y 1234567.89, descuentos de distintas longitudes e importes correspondientes: sus bordes derechos coinciden por columna con tolerancia menor a 0,2 pt. Los once importes del resumen comparten el mismo borde derecho y el bloque de términos inicia a la misma altura. No se generaron ni editaron registros comerciales de prueba en producción.

ZIP backend SHA-256 `de88503e5e1a740ed58c7011832e1733e52e98c4b221c7dfe33447b47a37ff4f`; ejecutable activo `c56ff6585c90a7a657d4e2be92ebbc0cfe8a4a5ce0378166600285662edf7388`; plantilla incorporada `e7503fb34221f3ccf5aa5bac640c763ae8d10ce826ab4734ee72268dc6666f88`. BUILD, manifiestos y proceso activo cotejados. Respaldo privado de 112 tablas en `/var/backups/bastion/before-invoice-structure-20261129T070813Z`, SHA-256 `9ab6431c39427d0571fb4d144bcab4876b61415cfc6b8251626fabe2e5cbba9c`. Sin migraciones; esquema, registros de migración, configuración y activaciones cotejados antes/después. Se preserva el worker PDF existente.

Bluehost conserva `5cb0827bc64c60d8661535a83fedd5a4f9eba421`, config.js y reglas Apache. Readiness HTTPS 200; listado y vistas PDF de factura, entrega y recibo sin sesión 401. El cambio afecta únicamente la presentación: conserva importes, numeración y reglas de negocio. La identidad de caché incorpora la plantilla; abrir nuevamente el PDF recupera la presentación nueva.


## Inicio centrado en facturas emitidas — 2026-11-29, Honduras

Decisión corregida por el propietario: la tarjeta principal muestra **Facturas emitidas**, incluidas las Enviado y Pagado, y excluye borradores y eliminadas. Debajo conserva total facturado, saldo pendiente, estados, gráfico de monto facturado y tabla reciente con número fiscal. El pago completo deja la factura visible con saldo cero. Se mantienen los períodos Mes/Año/Todo, las autorizaciones y el diseño del panel.

AWS y Bluehost activaron `c1b1b3c5a4407e6d31d900abb452486dbf8b436f` con [Core checks 46236303874 aprobados](https://github.com/Ahcast/Bastion/actions/runs/46236303874). Pasaron las seis pruebas del dashboard, TypeScript, compilación, auditorías y pruebas MySQL de emisión, pagos parciales/completos, eliminación lógica, períodos y permisos. Esta decisión sustituye el filtro exclusivo de saldo pendiente de la publicación inmediatamente anterior.

Ejecutable activo SHA-256 `8f64aaf424107e9ab41a4ba439bb03ecb121edb17c5878d4c51b79e9de0be871`, paquete backend `0e16288508e7772dc2ac7fd9da329197b1de01ce8ad516f539907d57a47b062e`; frontend `31e892129959b4e9585e1f0a2037801b127b0b9e88bfa2d60e8bfe218aa98ee4`. Se verificaron manifiestos, 55 archivos frontend instalados, 53 recursos públicos y tres rutas SPA. Readiness HTTPS 200 y dashboard anónimo 401; servicios de API, respaldos, Scout y PDF activos.

Se conservan backend previo `421e95b`, configuración, activaciones y respaldo S3 ya verificado. Bluehost conserva config.js, reglas Apache, assets anteriores y respaldo privado de 7,158,028 bytes, SHA-256 `d35a6dd2549ce0cc576c55028de9eb05ce2563b6785a1b6370746a74a523dc54`. Transferencias temporales retiradas. No hubo migraciones, cambios de facturas/pagos ni datos de prueba en producción.


## Orden de columnas de oferta económica — 2026-11-29, Honduras

Bluehost activó `7d86f48c5ad410bc05f210eeb38f432e5a57f9ce` a las 12:29 de Honduras, con [Core checks 46294627502 aprobados](https://github.com/Ahcast/Bastion/actions/runs/46294627502). En Licitaciones → Oferta económica → Columnas de la lista de precios, los botones ↑/↓ cambian el orden. «Guardar columnas del expediente» lo conserva para todos los lotes, la vista previa económica y el PDF final. Las columnas ocultas conservan su posición y los datos siguen asociados a su identificador. Se mantienen permisos, versiones y protección de cambios pendientes.

Aprobaron las 14 pruebas del editor de lotes, TypeScript y compilación frontend. Las nuevas comprobaciones cubren guardar/reabrir, cambiar de lote, ocultar/mostrar, límites y bloqueo sin edición o durante el guardado. La prueba PDF aislada comprueba el orden después de persistirlo tanto en la vista previa como en el documento final. Se revisó la tabla renderizada con datos sintéticos en BID, STD y JICA. Chrome aislado verificó guardar/reabrir y ausencia de desbordamiento a 320, 390, 640, 641, 768, 820 y 1280 píxeles. Los botones tienen objetivos táctiles mínimos de 44 × 44 píxeles. No se crearon ni editaron datos comerciales de prueba en producción.

Paquete frontend SHA-256 `0c33563a711aef1896d6dfd2388ae8a0cbf40984a4163b4c02227d8fb2b9305a`; ZIP de CI `df453645dc46999b677c2ad0aa1cfdb165cbf2e2280c46926c8e77addab87f85`. Se comprobaron 55 archivos instalados, 53 recursos públicos HTTPS y tres rutas SPA, incluida la oferta económica. Readiness devolvió 200 con MySQL disponible. Se preservaron config.js, reglas Apache y assets anteriores. Respaldo privado de 7 310 669 bytes, SHA-256 `52c77c3f9cf0a0eb12f5e91836182cdea6b5a1007afc7364e53ed73eaf166119`. Se retiraron los paquetes de transferencia y la preparación intermedia no activada.

El backend permanece en `c1b1b3c5a4407e6d31d900abb452486dbf8b436f`: su API y generador PDF ya respetan el orden guardado. Este cambio no necesitó reinicios ni migraciones.

## Vista previa económica con datos pendientes — 2026-11-30, Honduras

AWS y Bluehost activaron `5d5ce6d126935ecead4b9c44278b67e7c0528dce`, con [Core checks 46580845294 aprobados](https://github.com/Ahcast/Bastion/actions/runs/46580845294). La causa del 400 era la preparación estricta de fecha, descripción general, entrega y precio en una oferta incompleta. Ahora la vista previa usa una copia temporal, muestra Pendiente y un aviso BORRADOR en cada página. Los importes se consideran provisionales. Los vacíos persistidos se conservan y el PDF final mantiene la validación estricta. Las vistas completas conservan su presentación, incluidos los países de origen opcionales vacíos.

Pasaron las quince pruebas del editor, TypeScript, las pruebas Rust para BID/STD/JICA, las integraciones MySQL y el renderizado aislado de la vista previa y el PDF final. La regresión reproduce veinticinco ítems sin entrega ni precio y fecha/descripción ausentes; comprueba el PDF, la conservación de los vacíos y el rechazo de las fuentes finales incompletas. Se revisaron visualmente datos sintéticos con las plantillas privadas instaladas, sin modificar expedientes comerciales.

Se verificaron ZIP, paquetes, manifiestos y ejecutable activo. Backend tar SHA-256 `2494b7123f4a753e711b037bcd58590db1f790cf998500c69760f8d5cc24743b`; frontend `1b67b83cbb5d0dd5a5d497da7be848593c53f8abf10fcbe39b0461879b3f8661`. Antes del backend se instaló el launcher compatible con consultas de estado, SHA-256 `ed4dd57974410a4dff3c2548a4c694514e94e37eaf63f37f957a7bf3d9e8eedd`; respondió idle como usuario de la aplicación. Se verificó la propiedad y modo 0600 del bloqueo de coordinación. Se preservaron el trabajador PDF `0d2a34663…`, plantillas, configuración, activaciones, esquema de 112 tablas y doce migraciones de Licitaciones. No se ejecutaron migraciones ni operaciones S3 de prueba. El motor del controlador de respaldos no forma parte de esta publicación.

Bluehost preservó config.js, reglas Apache y assets anteriores, con respaldo privado de 7 475 741 bytes, SHA-256 `fe776dce3e39228b41b25c1024f9299ff131a0e786817dfe95ae8b03c61a3a32`. Se cotejaron 56 archivos instalados y 54 hashes públicos HTTPS, tres rutas SPA, readiness 200 y rechazo de acceso anónimo. Comprobantes y versiones anteriores en `/var/lib/bastion-deploy/preview-fix-5d5ce6d/`, releases privados y registro activo `/etc/bastion/release.json`.

## Correcciones de auditoría y mantenimiento — 2026-11-30, Honduras

La entrega `5d5ce6d126935ecead4b9c44278b67e7c0528dce` publicada en AWS y Bluehost incluye A01–A09 y la caché de entidades de Procesos. Se completó la instalación del motor de restauración del mismo fuente, SHA-256 `cf4c87ef6a8a79eae2d89c1124855ca908165097fa58efaf03de304efdb6bae7`, con reinicio del controlador de respaldos y conservación del API ya publicado. El launcher PDF coincide con el fuente nuevo y el trabajador existente se conserva. Se verificaron controlador, socket, timer diario, helpers y ejecutable activo SHA-256 `5f8918a7aeeefc1af3350d0780f6f7119eedf6a05855fb2e258e9c7e69c031f0`. El recibo activo se corrigió para reflejar ese digest y el backend previo real `c1b1b3c`.

Core checks aprobó pruebas de credenciales restauradas en MySQL aislado, autenticación, configuración SMTP, documentos, adjuntos y PDF; el frontend tiene 212 regresiones aprobadas y revisión en Chrome a 320/390/1280 px. No hubo cuentas, documentos ni correos de prueba en producción. Readiness local/HTTPS 200, rutas privadas 401 y siete servicios/timers revisados activos. Dieciséis hashes del esquema, índices, migraciones y activaciones coincidieron antes/después, sin DDL. El detalle y los límites están en [el cierre de auditoría](revisiones/2026-11-30-correcciones.md).

Antes del mantenimiento se completó y verificó el respaldo S3 de 65 896 284 bytes, SHA-256 `0ad3e91135bd42eac9f84f50f3832b59e66008ad42b0d9e333da9b0d0cb9543c`. Se reconciliaron las definiciones systemd, se instalaron 48 actualizaciones y se reinició el host al kernel `7.0.0-1018-aws`, sin reinicio pendiente ni unidades fallidas. Se preservan configuración, versiones y respaldos para reversión; comprobantes privados en `/var/lib/bastion-deploy/audit-fixes-20261130/` y `/var/lib/bastion-deploy/audit-helpers-5d5ce6d12693/`.

## Subtotal del listado de Facturas — 2026-11-30, Honduras

AWS y Bluehost activaron `b61b42c746fd9491c0e5a38765e38383056f4d3c` con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/46582192508). El listado muestra el subtotal guardado en HNL antes del total y del saldo. Factura / referencia y Fecha se ajustan al contenido. Ítems mide 42 px con su margen en la muestra de escritorio. Chromium validó seis anchos entre 320 y 1.600 px. Las 212 pruebas del frontend y la integración MySQL aprobaron la comprobación del subtotal frente al total.

El despliegue verificó el ejecutable activo, el respaldo privado de 112 tablas y la conservación del esquema, migraciones, configuración y módulos. Bluehost cotejó 56 archivos instalados, 53 recursos HTTPS y las rutas Inicio y Facturas. Disponibilidad del API 200 y rutas privadas sin sesión 401. Respaldo MySQL SHA-256 `7c03196ab31b121bbe368a768a7c85f7bd96fa7fdfcf1459b0b84b36b8109bf6` y respaldo de Bluehost SHA-256 `fc8e2cb1c73c3668ccf70ff137ffd6bcca3e94fc7d14a34d8ddcaa519bcb646a`.
