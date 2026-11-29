# Acciones de órdenes de compra

Paridad verificada contra los controladores locales de CastilloIT: clonar conserva cliente, destino, fecha, productos y gastos; agrega el sufijo -COPIA-HHMMSS (máximo 50 caracteres), reinicia productos a Pendiente y limpia factura, entrega y archivos. La copia es independiente y no hereda el origen de cotización.

Documentos conserva un archivo privado por producto, máximo 10 MiB. Ver/descargar requiere documentos.ver; cargar requiere editar; sustituir requiere también eliminar. Retirar requiere eliminar. Cada producto recibe una identidad interna estable; retirar una línea con archivo exige retirar antes su archivo. No se exponen claves S3 ni URLs públicas.

Convertir a factura conserva la instantánea comercial: cliente/RTN, número de orden, cantidades, precios de venta, costos, ISV 15% o exento y gastos. Crédito a 30 días y fecha actual de Honduras, como Legacy. Bastion crea un borrador vinculado, sin emisión ni número fiscal; por ello no escribe un número ficticio en n_bill ni marca Entregado. Requiere ver/editar en ambos módulos habilitados. Una orden tiene una sola conversión a factura; reintentos recuperan el borrador existente. La factura conserva su origen incluso después de editarse. Se rechazan precios con precisión que Facturas no puede conservar y diferencias de redondeo.

API: POST /api/v1/ordenes-compra/{id}/clone y /convert/invoice usan If-Match fuerte e Idempotency-Key (16–128 caracteres ASCII alfanuméricos, guion o guion bajo). Clonar devuelve la orden nueva; convertir devuelve target_module, target_id, order_id, order_version, reused. GET /{id}/documents devuelve items y order_version; POST /{id}/documents/{line_id} recibe filename/content_base64 con ambas cabeceras; GET /{id}/documents/{attachment_id}/content devuelve contenido base64; DELETE /{id}/documents/{attachment_id} usa If-Match. GET /document-readiness informa almacenamiento disponible. Tamaño HTTP máximo 14 MiB, cuatro operaciones de archivos simultáneas. Conflictos de versión: 412; clave reutilizada con otro contenido: 409. Autenticación, CSRF, límites y auditoría del core siguen vigentes.

Los objetos se cargan fuera de la transacción, con cola de limpieza durable previa. Cargas fallidas, reemplazos y retiros quedan en cola; el worker elimina objetos privados. La retención de versiones S3 depende de la política del bucket. El prefijo ordenes_compra/ requiere acceso del rol AWS antes de despliegue. Construir o publicar código no confirma despliegue.

Corrección autorizada el 2026-10-26: utilidad = total de venta − ISV − inversión total, en la orden y en su borrador de factura. Migraciones propias 4 corrigen el campo derivado profit de documentos y recibos existentes sin cambiar importes fuente, versiones, origen ni auditoría histórica. Los reportes y Excel consumen esa utilidad corregida.

## Publicación y despliegue verificados

El 2026-10-27 se desplegó 50efa7e, CI 40540732266 aprobado. Órdenes 4, Facturas 4 y document-flows 2 aplicadas; seis tablas nuevas vacías, utilidad de la orden existente corregida sin otros cambios de negocio. Se conservaron activaciones y permisos. Se verificaron respaldo, restauración temporal de 63 tablas, hashes del frontend, readiness 200 y protección anónima 401. La interfaz autenticada en producción no se ejercitó con datos sintéticos; las pruebas completas de acciones y migraciones pasaron en CI MySQL 5.7.

## Proveedor por producto y comentario compacto (2026-11-11)

Se integra id_supplier opcional por producto, observado en CastilloIT. supplier_name es una instantánea resuelta por el servidor mediante un puerto de Proveedores. Seleccionar o cambiar requiere catalogo/ver y Proveedores activo, además de editar la orden. Conservar la selección existente preserva la instantánea aunque el proveedor sea renombrado o archivado; clonar conserva la referencia histórica. Quitar limpia ambos campos. Órdenes antiguas sin referencia siguen siendo válidas. Los campos se guardan en los JSON propios, sin migración SQL.

Descripción, Proveedor y Comentario tienen columnas separadas. Ambos textos empiezan con una línea de alto y pueden ampliarse; se conservan textos y límites anteriores. El selector ofrece búsqueda paginada del catálogo, sin crear proveedores implícitos.

Despliegue verificado el 2026-11-11 desde e7b60e3 (CI 43156439314): selector del catálogo existente de Proveedores y comentario compacto publicados en AWS/Bluehost. Sin migraciones ni altas implícitas; respaldo de 106 tablas, 53 archivos frontend y 51 recursos HTTPS verificados. Véase docs/09-despliegue.md.

## Búsqueda por productos

El buscador de Órdenes y el filtro equivalente de reportes también revisan las descripciones de todos los productos. Admiten coincidencias parciales, sin distinguir mayúsculas; %, _ y ! se tratan literalmente. Cada orden aparece una sola vez, con filtros, paginación y permisos existentes. No se buscan comentarios, gastos ni otros campos del JSON. No requiere migración de datos ni cambios de esquema.

Despliegue verificado el 2026-11-11 desde `654b724eae859eed887150181880ac70bda707d3` en AWS y Bluehost, con CI 43158351672 aprobado. Regresiones MySQL 5.7 verifican coincidencias parciales, caracteres literales, filtros, paginación sin duplicados y consistencia con reportes. Véase docs/09-despliegue.md.

## Filtros persistentes (solicitud del 2026-11-16)

El listado combina búsqueda, nombre parcial del cliente, fecha desde/hasta inclusivas y estado. Órdenes conserva además sus límites de importe. Aplicar filtros reinicia la página; Limpiar filtros restaura el listado completo. La API aplica todas las condiciones antes de paginar, con validación del rango y estados propios de cada módulo, sin migraciones.

Cada listado conserva por separado los filtros aplicados y la página en sessionStorage, por usuario y pestaña. Se restauran al volver de un documento, cambiar de módulo o recargar durante la sesión. Los cambios de campos sin aplicar no sustituyen la selección guardada. Cerrar sesión o perder la autenticación limpia esta memoria; si el navegador bloquea almacenamiento, se conserva únicamente mientras el listado permanece montado. Es una mejora solicitada, no una regla inferida de CastilloIT.

Despliegue de filtros verificado el 2026-11-16: backend `0f34a85` y frontend `f3afc6a` (descendiente que conserva el cambio), ambos con CI aprobado. Recuperación de filtros y página comprobada en las pruebas del frontend; condiciones combinadas e inclusivas verificadas en MySQL 5.7. Sin migraciones; rutas públicas y artifacts verificados. Véase docs/09-despliegue.md.

## Ancho del listado y desplazamiento interno — 2026-11-28

El límite compartido de 1600 px del contenedor principal dejaba espacio sin aprovechar en monitores anchos. Solo cuando contiene el listado de Órdenes, ese contenedor usa todo el ancho de la columna principal, conservando su padding y el espacio del menú lateral. El editor y los demás módulos conservan sus límites anteriores.

La tabla conserva sus siete columnas y encabezados también en móvil, con un ancho mínimo de 900 px y desplazamiento horizontal dentro de su contenedor. Se anula únicamente para este listado la conversión compartida a tarjetas. No se oculta el desbordamiento de la página para disimular problemas de ancho. Acciones conserva su portal al body y su reposicionamiento al desplazar la tabla.

La prueba Chromium `web/qa/order-table.cjs` usa respuestas sintéticas locales, mide el ancho del documento, contenedor y tabla y comprueba que Acciones esté fuera del contenedor y dentro del viewport. Requiere un frontend construido, playwright-core disponible en NODE_PATH y Chrome instalado (QA_CHROME permite indicar su ubicación). Cubre de 320 a 2560 px, menú lateral abierto y contraído, navegación móvil y desplazamiento horizontal, con capturas y mediciones en .tools/order-table-width/qa.

Despliegue del ajuste de ancho verificado el 2026-11-28 en Bluehost desde `08d94ea`: 15 disposiciones Chromium entre 320 y 2560 px, menú lateral abierto/contraído y Acciones visible tras desplazar la tabla. Pasaron las 199 pruebas del frontend y su job de CI. Se verificaron respaldo, archivos y HTTPS. El workflow general conserva un fallo por el aviso previo RustSec de url 2.5.8; no se publicó backend ni se alteró la auditoría. Véase docs/09-despliegue.md.

## Adaptación a la columna principal y texto sin superposición — 2026-11-28

La regla compartida de Cotizaciones aplicaba white-space:nowrap al cliente (tercera columna de Órdenes). El cliente conservaba además un máximo de ancho y sus textos podían invadir la fecha aunque el contenedor no desbordara la página. Se restablece el salto de línea del cliente y las referencias, incluidos textos largos sin espacios, sin truncar ni ocultar información.

La tabla reduce su mínimo a 680 px, adapta las celdas al ancho real de su contenedor mediante una consulta de contenedor y mantiene el desplazamiento interno por debajo de ese mínimo. Los botones de filtro ocupan su propia fila. Esto permite que con 1024 px y lateral abierto la tabla se ajuste a los 712 px disponibles, sin desplazamiento innecesario. Se conservan las siete columnas y el portal de Acciones.

La prueba Chromium se amplía a 25 disposiciones en 15 anchos. Incluye clientes/referencias largos con y sin espacios; mide los rectángulos de cada fragmento de texto para detectar invasión de celdas vecinas, exige que la tabla quepa cuando el área disponible alcanza el mínimo y comprueba desplazamiento, menú lateral y Acciones.

Despliegue de la corrección de texto y adaptación verificado el 2026-11-28 desde `ea7f96b` en AWS y Bluehost: 25 disposiciones Chromium sobre el artifact oficial, textos largos sin invadir otras celdas y menú abierto probado expresamente. La tabla de 1024 px con lateral abierto se ajusta a los 712 px disponibles. CI Core, auditoría Rust y Android aprobados; url 2.5.9 y worker actualizado en producción. Se conserva el menú automático de la publicación concurrente y se cierra el aviso pendiente anterior. Véase docs/09-despliegue.md.
