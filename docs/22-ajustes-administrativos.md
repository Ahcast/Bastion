# Ajustes administrativos: correcciones de la revisión integral

## Alcance — 2026-11-30

La revisión detectó pérdida de cambios al cerrar algunos formularios, listados administrativos limitados a su primera página y configuración SMTP que aceptaba una pareja incompatible de puerto y TLS. La corrección conserva la separación de Bluehost/AWS/MySQL y los permisos del Core.

## Formularios y navegación

El componente de diálogo registra los formularios que contiene. Cerrar mediante ×, Escape o fondo requiere decidir sobre sus cambios pendientes; durante el guardado se bloquea el cierre. Un guardado exitoso puede cerrar el formulario sin una confirmación adicional. Los selectores o confirmaciones sin cambios propios siguen cerrándose normalmente, aunque la pantalla de fondo tenga un borrador. Las confirmaciones anidadas tienen títulos accesibles únicos y la aplicación recupera su interacción al cerrarse el último diálogo.

Personas, Usuarios, Bitácora y Envíos tienen páginas accesibles mediante `pagina` en la URL. La navegación entre Bitácora y Envíos reinicia la página; Atrás/Adelante conserva la página correspondiente. Las respuestas actuales del Core no siempre incluyen `has_more`: en ese caso, una página completa permite avanzar y puede existir una última página vacía desde la que se puede regresar.

Usuarios permite buscar por nombre o correo, editar la Persona vinculada y el rol mediante el PATCH existente. No modifica correo, contraseña ni TOTP. Las protecciones del último administrador y la vinculación única de Persona siguen en el servidor. La invitación y la edición usan un selector de Personas con búsqueda y paginación, que conserva la selección al cambiar de página.

## SMTP

El formulario asocia 465 con TLS implícito y 587 con STARTTLS obligatorio. Envía un solo `PUT /api/v1/settings/smtp` con `{host, port, tls_mode}`; el servidor valida y guarda el bloque en una transacción. La lectura continúa usando los ajustes existentes del Core. Las credenciales permanecen en Mi cuenta y no cambian mediante esta operación. Ante un error se conservan los valores escritos para corregir o reintentar.

El contrato nativo Android sustituye las tres ediciones individuales por el mismo PUT atómico. Su formulario deriva TLS a partir del puerto; las versiones Preview anteriores deben actualizarse para inicializar o cambiar conjuntamente puerto/TLS. La distribución estable de Android continúa pendiente y este cambio no publica un APK estable.

## Columnas históricas de oferta económica

Las configuraciones guardadas con más de 12 columnas propias permanecen consultables y renderizables. El editor avisa del límite para una nueva escritura y permite quitar columnas hasta alcanzarlo, sin eliminar valores de los ítems automáticamente. Quitar una columna requiere confirmación; una columna nueva no recupera automáticamente los valores de la retirada. Una configuración corregida de 12 propias y las 11 estándar cabe dentro del límite total del servidor.

## Validación

Las regresiones locales usan componentes y rutas reales con API simulada. Comprueban los tres cierres de diálogo, conservación del borrador, bloqueo durante guardado, liberación del fondo tras confirmaciones anidadas, usuarios después de la primera página, selección de una Persona fuera de la primera página, PATCH limitado a Persona/rol, paginación de Bitácora/Envíos y una única escritura SMTP coherente con conservación del formulario ante fallo.

La publicación efectiva y su resultado de CI se registran por separado en `09-despliegue.md`. Las comprobaciones no crean cuentas ni datos de prueba en producción.
