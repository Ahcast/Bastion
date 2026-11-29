# Facturas: acciones completas del listado

## Decisiones confirmadas — 2026-10-27

El usuario solicita terminar las acciones del desplegable y confirma:

- El número SAR se asigna únicamente al **marcar como enviado**. Crear, convertir o clonar conserva un borrador sin número fiscal.
- El 2026-10-28 el usuario cambia la regla: Enviado admite edición. Pagado permanece sin edición; Enviado y Pagado no se eliminan. Solo se eliminan borradores sin pagos, conservando las relaciones de origen.
- Para instalar la migración 5 se autoriza reutilizar la credencial MySQL existente únicamente durante ese proceso, después de un respaldo privado verificado. No crear cuentas, cambiar privilegios ni persistir credenciales de migración en el servicio.

Se conserva el orden Ver, Editar, Marcar como enviado, Ingresar pago, Clonar, PDF, Nota de entrega, Emitir Recibo y Eliminar. Una acción se deshabilita por permisos, estado, saldo, pagos o configuración real; se retiran los bloqueos permanentes por implementación pendiente.

## Estados, numeración y pagos

Marcar como enviado es una confirmación explícita; no envía correo. En una transacción se asigna el siguiente número, se capturan empresa/SAR, se incrementa versión y se registra auditoría. Queda Enviado con saldo o Pagado si ya está liquidada. La numeración pertenece al servicio compartido del Core; Facturas no accede directamente a los settings. Para emitir se requieren empresa válida, cliente y al menos una línea, fecha límite vigente y rango interpretable. Son controles de aplicación, no una validación externa ante SAR ni una declaración de cumplimiento legal.

Formato técnico admitido: `NNN-NNN-NN-NNNNNNNN` para factura actual; rango completo con una cota superior o dos extremos del mismo prefijo, separados por texto/espacios. La fecha límite no puede ser anterior al día actual de Honduras ni a la fecha del documento. No hay números fiscales predeterminados. `core/global/company.sar.sequence` conserva la máxima secuencia utilizada por prefijo y la restricción única en Facturas evita duplicados. La reserva y el avance de `company.sar.current_invoice` se confirman juntos con la factura; un error no consume número. Ajustes no permite retroceder un prefijo utilizado y eliminar no recicla números.

Pago: importe decimal positivo, fecha (día de Honduras si se omite o es nula), método opcional de hasta 120 caracteres y referencia opcional de hasta 180, como `FacturasController::addPayment` observado. No se inventa un catálogo de métodos. No hay flotantes monetarios. Se rechazan importes mayores al saldo, se suman pagos y se actualizan pagado/saldo/estado/version/auditoría juntos. Los parciales conservan Enviado y saldo cero pasa a Pagado. Límite técnico nuevo: 200 pagos por factura, además de cuotas y tamaño de petición existentes.

Los borradores pueden guardar un pago inicial dentro de la misma transacción mediante `initial_payment`; los de contado exigen total cubierto al guardar. El campo no se persiste dentro del JSON editable ni permite reemplazar el historial. La vista previa de un borrador existente consulta su versión e historial en servidor. Se conservan fechas, descuentos, costos y la utilidad confirmada el 2026-10-26: venta − ISV − inversión total.

Al editar una factura Enviada se conserva su número SAR y las instantáneas de empresa y autorización, sus relaciones de origen y los pagos registrados. El total y saldo se recalculan sin permitir que el total sea inferior a lo pagado; saldo cero cambia el estado a Pagado. La fecha modificada no puede superar la fecha límite SAR capturada. La edición mantiene la autorización y control de versión y registra una auditoría propia. Los documentos se regeneran para la versión nueva.

## Clonar y eliminar

Clonar conserva los datos comerciales y del cliente como instantánea, actualiza fecha a Honduras, reinicia estado/pagos/saldo y omite número, datos fiscales emitidos y relaciones de origen. Como en Legacy, clonar contado crea un borrador sin pagos: exige pago total antes de guardar o emitir. No modifica la fuente ni consume numeración. Idempotencia por actor, clave y versión impide duplicar una clonación cuyo resultado se perdió.

Eliminar exige permiso `eliminar`, versión y confirmación. Se archiva el borrador y se excluye de detalle, búsqueda, Inicio y Reportes. No se borran la fila de origen ni los vínculos de conversión; no se permite volver a convertir un mismo origen por haber quitado su factura del listado. Los documentos privados derivados quedan en una cola de limpieza reintentable. No se añade Anulada ni se revierte contador; esta decisión sustituye el comportamiento observado de `FacturasController::destroy`.

## PDF, nota de entrega y recibo

Se usa Typst mediante `DocumentService`, almacenamiento S3 privado y prefijo `facturas/`. El módulo conserva metadatos de versión, tipo, SHA-256 y tamaño. Las descargas requieren `ver`, sesión y módulo activo, incluso después del trabajo de almacenamiento. Las tres acciones usan POST con CSRF y la versión consultada; no requieren `editar` por generar un documento.

- PDF de factura: líneas de venta, descuentos, bases/ISV, pagado/saldo y datos SAR de la instantánea emitida. Un borrador se identifica como **Proforma**, con estado Proforma.
- Nota de entrega: cliente, referencia, número/fecha, descripción, cantidad y notas públicas; sin precios, costos ni impuestos.
- Recibo: únicamente para facturas emitidas, con o sin pagos registrados. Usa el texto solicitado por el usuario con cliente, total, número de factura y total en letras; no incluye tabla de pagos, estado ni totales desglosados. Generarlo no registra pagos, cambia el estado o asigna numeración SAR, ni inventa un correlativo fiscal de recibos.

Factura y nota usan el logo compartido del Core, sin firma/sello añadidos. No se exponen notas privadas, costos, inversión ni utilidad. El texto recibido se trata como datos de JSON, no como código Typst. Se cachea por versión, contenido, plantilla y recursos de marca; cada render tiene clave propia y el archivo huérfano se limpia sin borrar el de otro generador. Los borrados de objetos siguen la política existente del servicio privado; la retención de versiones S3 sigue el pendiente operativo común.

## Persistencia, concurrencia y alcance

Migración propia 5: columnas de número/instantáneas/archivo lógico; tablas `facturas_payments`, `facturas_command_receipts`, `facturas_documents` y `facturas_document_deletions`. No modifica precios, totales, utilidad, versiones ni orígenes de los borradores existentes. Las migraciones 1–4 permanecen inalteradas. `bastion-server migrate-facturas` aplica exclusivamente el ledger de Facturas; no migra otros módulos ni activa ninguno.

Comandos requieren `If-Match` fuerte y `Idempotency-Key` vinculada al actor y contenido; lectura/edición antigua responde 412 y otro contenido con la misma clave 409. Las respuestas ambiguas conservan clave y datos en el navegador. El evento de dominio no contiene notas, datos fiscales ni referencias de pago innecesarias. La administración del Core y los permisos separados `ver`/`editar`/`eliminar` permanecen vigentes. Reportes e Inicio reconocen Enviado/Pagado, pagos y saldos y excluyen borradores archivados. Ver [OpenAPI](facturas.openapi.yaml).

La revisión estática del controlador Legacy confirmó pagos, clonación, numeración y comportamiento de borrado; las decisiones del usuario anteriores prevalecen sobre las diferencias identificadas. No se implementan correo de facturas, anulación/reembolsos, migración Legacy, origen de adjudicación de Licitaciones ni MCP, que no son las acciones solicitadas y requieren sus contratos propios.

## Validación

Pruebas de dominio/HTTP existentes, prueba de integración nueva con MySQL 5.7 aislado y transporte S3 sintético (sin cuentas ni datos reales), y frontend con permisos, menú, confirmación y reintentos. La prueba de acciones cubre emisión concurrente, idempotencia, pagos parciales/finales/sobrepagos, clonación, contado, conservación de origen al eliminar, estados inmutables, fecha vencida, snapshots y los tres PDF reales con Typst. CI debe terminar correctamente antes de desplegar.

Revisión local de los tres PDF mediante Typst y Poppler, con texto hostil literal y datos sintéticos. Las pruebas locales sin variables MySQL no comprueban persistencia real; la evidencia operativa de CI y despliegue se registra después de verificarla. No se crean facturas, pagos o números de prueba en producción.

## Publicación verificada del 2026-10-27

Código `e5c8d9f3734b85be136e5804dfca6101ea3a5990`, con [Core checks aprobado](https://github.com/Ahcast/Bastion/actions/runs/40587735942) y Scout aprobado. Pasaron las 128 pruebas frontend, compilación y pruebas Rust, y la integración aislada de acciones con MySQL 5.7, Typst y transporte privado sintético. Los tres PDF también se compilaron y revisaron visualmente de forma local. Se conservaron los cambios concurrentes de Licitaciones.

AWS y Bluehost ejecutan los artifacts verificados de ese commit. Antes de `migrate-facturas`, se verificó el respaldo privado y su restauración en 77 tablas temporales, comparando todas las filas sin reemplazar las tablas originales. La migración 5 llevó el total a 81 tablas; las cuatro nuevas quedaron vacías. Se cotejaron todos los campos anteriores de la factura existente, sus importes, utilidad, versión y origen, y los esquemas/datos de las otras tablas. Se conservaron configuración y activaciones. No se consumieron números SAR ni se crearon facturas o pagos de prueba. La credencial MySQL autorizada se usó sólo en el proceso migrador, sin cuentas o privilegios nuevos ni `MYSQL_MIGRATOR_*` persistente.

Bluehost verificó 45 archivos en disco y 43 hashes públicos por HTTPS; conserva `config.js`, ambos `.htaccess` y assets anteriores. Las rutas SPA Facturas/Cotizaciones/Licitaciones respondieron correctamente. Readiness respondió 200; Facturas, disponibilidad documental, documentos y Reportes sin sesión respondieron 401. El recorrido completo con una sesión de usuario real sigue pendiente; no se emitió la factura existente para simularlo.

La prueba real del prefijo `facturas/` confirmó escritura y lectura; el borrado normal permite ocultar el objeto mediante marcador. AWS deniega `ListBucketVersions` y `DeleteObjectVersion` en ese prefijo y la identidad no puede administrar IAM. La purga física de versiones antiguas sigue pendiente, como en la política común documentada; no bloquea emisión, pagos, documentos ni archivo lógico de borradores. Se solicitó al usuario agregar únicamente esos permisos sobre `facturas/*`. Quedaron versiones de archivos de comprobación con texto sintético no financiero pendientes de esa limpieza; no contienen facturas ni datos de clientes.

Respaldo AWS privado: `/var/backups/bastion/before-facturas-actions-20261027T214110Z`. Respaldo frontend privado: `/home4/pzvswzmy/.config/bastion/backups/before-facturas-actions-20261027T214429Z.tar.gz`; los registros de release de ambos hosts conservan procedencia y recuperación. No restaurar MySQL sobre operaciones nuevas sin una revisión previa.

## Cierre de permisos S3 — 2026-10-27

Tras la actualización IAM confirmada por el usuario, la comprobación con la identidad restringida del servicio verificó escritura, lectura con hash, cifrado AES256, versionado, acceso anónimo 403, enumeración y eliminación permanente de versiones y marcadores de objetos sintéticos bajo `facturas/`. La prueba nueva retiró sus tres versiones/marcadores; después se retiraron los cuatro remanentes de las comprobaciones anteriores y se confirmó que ambos prefijos de prueba quedaron vacíos. Queda cerrado el pendiente de permisos y limpieza indicado en el registro anterior. No se modificaron facturas, pagos, numeración SAR ni configuración del servicio; no hizo falta reiniciar o desplegar de nuevo. Esto verifica la capacidad de purga de S3; el worker de documentos conserva su comportamiento de borrado normal y la política común de retención de versiones.

## Recibo sin pago previo — 2026-10-27

Por indicación del usuario, Emitir Recibo funciona sin ingresar un pago previo. Se retiró el requisito del menú y del backend. El PDF se titula «Recibo», muestra «Sin pagos registrados» cuando corresponde y conserva importes, total pagado y saldo reales; emitirlo no cambia la factura ni registra pagos o numeración SAR. Se revisaron visualmente ambos PDF, con y sin pagos, y la prueba de integración comprueba que generar el recibo sin pagos conserva íntegra la ficha de la factura.

El commit `204f90e0eba8444da6d3605af533d860207eeee1` aprobó [CI](https://github.com/Ahcast/Bastion/actions/runs/40621961030), incluidas pruebas frontend, Rust, MySQL 5.7 y documentos. Sus artifacts se desplegaron en AWS y Bluehost con respaldos privados. No se aplicaron migraciones; se cotejaron facturas/pagos, ledger y activaciones, sin cambios. Frontend: 47 archivos verificados y 45 hashes públicos HTTPS, conservando configuración y assets anteriores. Readiness 200 y rutas privadas sin sesión 401. No se generaron recibos comerciales ni pagos de prueba en producción.

## Emisión SAR y presentación — 2026-10-28

El rango SAR configurado puede contener espacios junto a los guiones de un número; se eliminan solo para su validación, sin alterar los valores fiscales guardados ni relajar la comprobación de prefijo, rango, fecha o correlativo. La proforma compacta sus totales a la izquierda. El recibo requiere factura emitida y usa el total en letras y el texto acordado, sin depender de pagos registrados. Este corte actualiza la presentación histórica indicada arriba.

### Despliegue verificado — 2026-10-28

El error de emisión del borrador se identificó mediante inspección de solo lectura: el segundo extremo del rango SAR contenía un espacio inmediatamente después de un guion, que el intérprete anterior separaba como un tercer fragmento. Sin cambiar la configuración, el rango normalizado conserva prefijos coincidentes y el siguiente número está dentro de los límites; fecha SAR vigente y borrador con cliente e ítem. No se intentó emitir una factura real ni se consumió numeración durante esta comprobación.

El commit `cac1fa4b27ba040b760710c37fd90420a720b27a` pasó [CI](https://github.com/Ahcast/Bastion/actions/runs/40677322367), incluidas las pruebas de emisión con espacios, recibo bloqueado en borrador, recibo emitido sin exigir pago y conversión de importes a letras. Los PDF de proforma y recibo se revisaron visualmente con datos sintéticos. AWS y Bluehost ejecutan el artifact verificado: sin migraciones, con respaldos privados, facturas/pagos/activaciones preservados; frontend de 47 archivos y 45 hashes públicos, readiness 200 y rutas privadas sin sesión 401. La emisión real queda para que el usuario la efectúe.

## Edición de facturas enviadas — despliegue 2026-10-28

A petición del usuario, las facturas Enviadas se pueden editar con permiso de edición; las Pagadas siguen bloqueadas. La actualización conserva numeración SAR, instantáneas fiscales y de empresa, relaciones y pagos, comprueba la versión y evita un total menor a lo pagado. Un saldo cero cambia el estado a Pagado. Se mantiene la restricción de eliminar únicamente borradores sin pagos.

El commit `ae475e8e9272b84977c2cd2b733d62c0c4883b3c` pasó [CI](https://github.com/Ahcast/Bastion/actions/runs/40679375678), con pruebas de edición sin pagos, edición con pago parcial, conservación de número e instantáneas, rechazo de total inferior a lo pagado, conflicto de versión y bloqueo de Pagado. AWS y Bluehost ejecutan los artifacts verificados: respaldos privados, sin migraciones, facturas/pagos/activaciones preservados, 47 archivos frontend, 45 hashes públicos, readiness 200 y rutas privadas sin sesión 401. No se editaron facturas reales durante la verificación.

## Diseño de factura y proforma — 2026-10-28

Por indicación del usuario, el título del PDF de borrador es «Factura Proforma» y conserva «Estado: Proforma». En ambos PDF el bloque compacto de totales se sitúa a la derecha de la página, con etiquetas e importes alineados a la izquierda. Esta indicación sustituye la ubicación anterior del bloque a la izquierda.

La plantilla se desplegó en AWS en el commit `07c18775ae3b271702255fecf4ec9f55801e4b8b`, tras [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/40682083139) y revisión visual de factura y proforma con datos sintéticos. Respaldo privado previo; sin migraciones ni modificación de facturas o pagos. El ejecutable activo contiene la plantilla nueva y readiness HTTPS responde 200; documento sin sesión responde 401. Bluehost conserva la interfaz vigente al no cambiar el frontend.

## Nombre de los documentos PDF

La factura usa su número SAR con extensión .pdf. La nota de entrega usa nota-entrega- seguida de ese número y el recibo usa recibo- seguido del mismo número. Antes de emitir, el identificador es proforma- seguido del ID del borrador. Las acciones PDF, Nota de entrega y Emitir Recibo abren una respuesta privada de la API con Content-Disposition inline; no se añaden acciones de descarga. El servidor conserva las reglas de estado, el permiso ver y la versión esperada.

## Búsqueda por descripción de ítems — 2026-11-11

El buscador de Facturas acepta coincidencias parciales en la descripción de cualquiera de sus ítems, además de buscar por cliente, número de factura y referencia de orden. La misma regla se aplica a las filas y los totales de Reportes. La comparación de descripciones no distingue mayúsculas y trata `%`, `_` y `!` como caracteres literales; no consulta notas ni otros campos privados y una factura aparece una sola vez aunque coincidan varios ítems. La consulta examina las descripciones en el JSON existente; no añade índices ni cambia el esquema.

El commit `3d5182cfe064a04831440d1aa8f5cf84c85a561c` se desplegó en AWS y Bluehost con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/43161131064). Las pruebas MySQL 5.7 cubrieron modelos parciales, caracteres literales, privacidad, paginación, facturas archivadas y consistencia de Reportes; una consulta sintética de solo lectura verificó la expresión en el MySQL publicado. Se preservaron la publicación concurrente de MCP, sus accesos, la configuración y los estados de los módulos. Respaldo privado verificado de 106 tablas; sin migraciones ni registros comerciales sintéticos. Frontend: 53 archivos instalados, 50 hashes públicos, configuración pública verificada, readiness 200 y rutas privadas sin sesión 401. No se ejecutó una búsqueda autenticada con datos reales durante la verificación.

## Presentación del recibo — 2026-11-13

A solicitud del usuario, el PDF de recibo muestra el logo disponible y los datos de empresa en el encabezado; «Recibo de Pago», destinatario y número de factura a la izquierda; fecha de factura e importe total a la derecha. Debajo aparecen el texto del recibo con valores de la factura, el total en letras en mayúsculas y, al pie, líneas para firma autorizada y fecha. La fecha de firma se deja en blanco para completarla; no se añade una firma automática. La emisión continúa limitada a facturas emitidas y no crea pagos.

Se desplegó en AWS el commit `bca33b6dfe97c23fe6353838e7def05f4fe470ae`, con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/43479091746). Se revisaron PDF sintéticos con y sin logo, nombres largos y el PDF de factura sin cambios; no se utilizaron los datos de ejemplo de la imagen. Respaldo privado verificado de 106 tablas, sin migraciones, con configuración y activaciones conservadas. El ejecutable activo contiene la plantilla y readiness HTTPS respondió 200; la ruta privada sin sesión respondió 401. No se generó un recibo comercial de prueba en producción. El frontend no requirió cambios.

## Filtros persistentes (solicitud del 2026-11-16)

El listado combina búsqueda, nombre parcial del cliente, fecha desde/hasta inclusivas y estado. Órdenes conserva además sus límites de importe. Aplicar filtros reinicia la página; Limpiar filtros restaura el listado completo. La API aplica todas las condiciones antes de paginar, con validación del rango y estados propios de cada módulo, sin migraciones.

Cada listado conserva por separado los filtros aplicados y la página en sessionStorage, por usuario y pestaña. Se restauran al volver de un documento, cambiar de módulo o recargar durante la sesión. Los cambios de campos sin aplicar no sustituyen la selección guardada. Cerrar sesión o perder la autenticación limpia esta memoria; si el navegador bloquea almacenamiento, se conserva únicamente mientras el listado permanece montado. Es una mejora solicitada, no una regla inferida de CastilloIT.

Despliegue de filtros verificado el 2026-11-16: backend `0f34a85` y frontend `f3afc6a` (descendiente que conserva el cambio), ambos con CI aprobado. Recuperación de filtros y página comprobada en las pruebas del frontend; condiciones combinadas e inclusivas verificadas en MySQL 5.7. Sin migraciones; rutas públicas y artifacts verificados. Véase docs/09-despliegue.md.

## Encabezado compacto de documentos — 2026-11-29

Por solicitud del usuario, Factura, Factura Proforma y Nota de entrega muestran los datos de empresa en un único párrafo con espacios normalizados: los saltos de línea guardados en la dirección no crean filas adicionales. El texto se ajusta al ancho disponible; las palabras o referencias largas pueden dividirse sin desbordar. El logo es más pequeño, número y fecha comparten fila y los datos del cliente y las condiciones ocupan menos espacio. Se retira el estado del PDF de estos tres documentos, sustituyendo la indicación anterior de «Estado: Proforma».

Se compactan el espacio antes de los ítems, el alto de sus filas, las notas y la presentación del bloque fiscal; se conservan campos, totales e información SAR. El recibo conserva su diseño. La plantilla participa en la identidad del documento almacenado: abrir de nuevo el PDF utiliza la presentación actual sin cambiar el número, el estado ni la versión de la factura.

Las columnas numéricas ajustan su ancho al contenido y el espacio restante corresponde a Descripción. Cantidad, Precio unitario y Descuento dejan de ocupar cada una una fracción fija del ancho. En Nota de entrega, Cantidad también se ajusta al contenido. Los encabezados de las columnas usan 8 pt y los valores conservan 9 pt; los importes grandes pueden ampliar su columna para mantenerse legibles.

Despliegue del diseño compacto verificado el 2026-11-29: backend `535400d1a67925b14433026c1a7ba57c7fcecb43`, con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/46233710135), PDF sintéticos revisados y plantilla cotejada dentro del ejecutable activo. En el ejemplo de referencia, Descripción ocupa el 61,9 % de la factura y el 91,8 % de la nota de entrega. Respaldo privado de 112 tablas, sin migraciones y con esquema/configuración/activaciones preservados; readiness 200 y rutas privadas 401. Bluehost conserva su versión. Detalle y hashes en docs/09-despliegue.md.

## Distribución ordenada e importes alineados — 2026-11-29

La solicitud posterior reorganiza el PDF con título, número y fecha en tres columnas de una fila y cliente/RTN en una segunda banda. La tabla sigue la referencia aportada: Cantidad, Descripción, Precio unitario, Descuento e Importe; conserva anchos numéricos ajustados al contenido y el espacio restante para Descripción. Cantidades, precios, descuentos e importes se alinean a la derecha de su columna.

En Factura y Factura Proforma, términos, tipo/valor del descuento, referencia, orden de compra exenta, constancia de registro y registro SAG pasan a una tabla inferior izquierda, a la misma altura que los totales de la derecha. Las etiquetas y valores están separados y los importes del resumen y del descuento se alinean a la derecha. El bloque se conserva junto al cambiar de página. Nota de entrega usa la misma cabecera y orden Cantidad/Descripción; su referencia se muestra después de los ítems. El total tabular del recibo también se alinea a la derecha; su texto narrativo se conserva.

Esta distribución quedó publicada en AWS como `421e95bd25c0662d868d138f355e03446b35f189`, con [CI aprobado](https://github.com/Ahcast/Bastion/actions/runs/46235843568), revisión visual y medición de los bordes derechos de importes de distintas longitudes en el PDF generado. Se verificó la plantilla dentro del ejecutable activo, el respaldo privado de 112 tablas y la conservación de esquema/configuración/activaciones. Readiness 200 y vistas privadas 401; Bluehost conserva su versión. Evidencia de despliegue y hashes en docs/09-despliegue.md.
