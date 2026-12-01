# Respaldos y restauración de datos

El Core autoriza exclusivamente a administradores mediante sesión y CSRF existentes. La API delega en un controlador privado por socket Unix; los trabajos y su auditoría sobreviven a la petición web en SQLite. Configuración > Respaldos y restauración permite copia manual, historial, descarga temporal, subida por bloques, preparación y confirmación de recuperación.

## Datos

Cada ejecución produce un ZIP firmado con manifiesto, commit, inventario, tamaños y SHA-256. Incluye la base MySQL completa, SQLite y datos persistentes de Scout/control, branding local y objetos de cotizaciones/, colaboracion/, ordenes_compra/, facturas/ y licitaciones/. Las plantillas/documentos de usuario almacenados en esos prefijos están incluidos. No se enumera backups/; no se incluyen código, configuración de infraestructura, credenciales AWS/MySQL, cachés ni temporales. Un cambio futuro del catálogo de almacenamiento requiere actualizar el registro cerrado de prefijos y rutas.

El ZIP se valida en flujo antes de subirlo, con límites: 40 GiB de archivo recibido, 100 GiB expandidos, 20 GiB por entrada, 100.000 entradas y manifiesto de 4 MiB. Se rechazan rutas inseguras, duplicados, archivos especiales, compresión desproporcionada y respaldos anidados. La recuperación exige firma válida y el mismo commit del backend; para una copia antigua se despliega primero esa versión compatible.

## Programación y almacenamiento

Se reutiliza bastion-mysql-backup.timer a las 17:00 America/Tegucigalpa. Su servicio solicita la copia al controlador, espera el resultado y reintenta fallos cada 15 minutos. No hay otro temporizador de respaldo. Destino: bastion-prod-assets/backups/bastion-backup-AAAA-MM-DD-HHMMSS.zip. El prefijo backups/bastion-backup- queda reservado exclusivamente a los ZIP generados por Bastion. El ciclo de vida elimina las copias actuales a los 30 días y sus versiones no actuales después de un día adicional; S3 procesa estas acciones de forma asíncrona. Las reglas existentes se conservan; otros prefijos y los respaldos antiguos de MySQL no se eliminan por esta regla.

La clave de cifrado de datos de la aplicación se conserva fuera del ZIP en backups/recovery/<sha256>, con SSE-S3 y sin expiración automática. No es una credencial de infraestructura. Permite recuperar campos cifrados ante pérdida del servidor y verificar la firma del archivo. El ZIP y la clave requieren el acceso privado IAM al bucket; no se necesitan claves del disco del servidor perdido para descifrar SSE-S3. La cuenta AWS y sus mecanismos de recuperación deben conservarse independientemente. Compartir bucket con los originales no protege ante la pérdida total de ese bucket o de la cuenta.

## Consistencia y recuperación

Se bloquea Scout y se pausa el Core y los trabajadores de PDF durante la instantánea. Se rechazan tablas MySQL no transaccionales. SQLite usa su API de copia y S3 verifica la identidad de los objetos al descargarlos. La conexión de la interfaz puede interrumpirse durante mantenimiento; el trabajo continúa independientemente.

Una recuperación preparada muestra el alcance y caduca en una hora. La confirmación se vincula al administrador y al hash del ZIP. Se crea primero un punto de recuperación real. La importación MySQL usa modo binario para desactivar comandos locales del cliente; solo se aceptan archivos firmados por Bastion. Se restauran únicamente los espacios de datos admitidos, nunca instalación, código ni backups/. Se revocan sesiones, dispositivos confiables y grants OAuth; se consumen códigos OAuth, refresh tokens, desafíos OTP, enrolamientos y enlaces de cuenta, así como todos los códigos de recuperación TOTP de la copia. Se expiran access tokens y se cancelan los correos pendientes con enlaces invalidados. Se mantienen la contraseña y la semilla TOTP del respaldo: el usuario puede entrar con ellas, renovar sus códigos de recuperación mediante el cambio de autenticador y volver a autorizar sus conexiones MCP. La invalidación es transaccional, admite tablas opcionales ausentes en respaldos anteriores y debe terminar antes de reactivar servicios; un fallo conserva el mantenimiento. Si ocurre una modificación parcial se conserva mantenimiento y la auditoría; un administrador debe resolverla por SSH antes de reactivar servicios. La recuperación total destructiva de producción no se ensaya como verificación.

## Pérdida de Lightsail

1. Descargar el código de GitHub y desplegar el commit indicado por el manifiesto. Conservar el motor de recuperación corregido (invalidación de credenciales, 2026-11-30), aunque el backend de esa copia sea anterior; no reinstalar un motor antiguo vulnerable. Configurar servicios, MySQL y credenciales IAM fuera de Git.
2. Recuperar el ZIP desde S3 y configurar los directorios persistentes y la clave de aplicación desde backups/recovery/<key_id>. Mantener la aplicación detenida.
3. Detener el temporizador y el controlador antes de usar su CLI exclusiva: systemctl stop bastion-mysql-backup.timer bastion-backup-control.
4. Ejecutar como root: python3 /usr/local/libexec/bastion-backup/bastion_backup_controller.py --recover /ruta/archivo.zip --confirm RESTAURAR. Solo para una base nueva completamente vacía se permite añadir --fresh, sin punto previo de base de datos.
5. Revisar resultado y mantenimiento, iniciar los servicios autorizados y verificar integridad funcional antes de dar acceso. Iniciar sesión nuevamente.

No se almacenan contraseñas, claves IAM ni secretos de infraestructura en GitHub o en el ZIP. Los permisos IAM deben limitarse a los prefijos usados. No se crean cuentas ni registros de negocio de prueba.

Los commits marcados [backup-release] ejecutan compilación Linux, formato, tipos, build web y análisis estático, sin crear fixtures, cuentas o datos de prueba. Los demás commits conservan la suite habitual.


## Publicación verificada del 2026-10-30

Código instalado en AWS y Bluehost: `879342c5c76a78fb65c13e2ac8ee82a2f57f964f`. [Compilación Linux](https://github.com/Ahcast/Bastion/actions/runs/41160804555) y [verificación del frontend y formato](https://github.com/Ahcast/Bastion/actions/runs/41160804605) correctas, sin fixtures de usuarios. Paquetes, procedencia y manifiestos verificados; 45 recursos públicos cotejados por HTTPS. Readiness 200 y endpoint de respaldos sin sesión 401. Se preservaron configuración, módulos, datos de negocio y assets anteriores; sin migraciones de dominio.

El servicio permanente creó `backups/bastion-backup-2026-10-30-204701.zip`: 40.493.747 bytes, una exportación MySQL, diez archivos locales (incluidas las SQLite de Scout/control) y cuarenta objetos operativos S3. Se validaron inventario, checksums, firma y preparación tanto desde S3 como mediante recepción por bloques del ZIP real. El archivo y la clave de recuperación rechazaron acceso anónimo (403). Las preparaciones, subidas, cachés y paquetes temporales se retiraron. No se ejecutó la restauración destructiva ni se crearon cuentas o registros de negocio de prueba.

El temporizador existente inicia a las 17:00 America/Tegucigalpa. Se configuró el ciclo de vida del prefijo reservado de ZIP a 30 días y un día adicional para versiones no actuales; los demás prefijos y las claves de recuperación quedan fuera de esas reglas. La primera copia automática por horario queda pendiente de su hora programada; la ejecución manual del mismo servicio terminó correctamente.

## Validación del 2026-11-06

Se verificó en AWS la copia programada `backups/bastion-backup-2026-11-06-170131.zip` (73.194.318 bytes). Coincidieron su SHA-256, el inventario, los hashes de las entradas y la firma comprobada con la clave independiente de S3. Contiene la exportación MySQL, 10 archivos locales y 83 objetos S3. La copia corresponde al backend `1e64d1c5f82ac49ce170c3c3108148c1074eccac`.

En MySQL 5.7.44 portátil, aislado y sin conexiones TCP, se exportó y restauró una base ficticia de 87 tablas con factura, cotización y orden. Se ensayaron los tres cambios de esquema de Adjudicaciones → Facturas. Tras revertirlos, una nueva exportación coincidió byte por byte. Se detuvo el proceso temporal. No se exportaron datos reales fuera de AWS ni se importó el respaldo real; la recuperación completa sigue sin ensayar.

## Recuperación integral aislada verificada — 2026-11-20

La recuperación completa de datos que seguía pendiente el 6 de noviembre se ensayó con el respaldo real `backups/bastion-backup-2026-11-20-105759.zip`: 80,006,485 bytes, SHA-256 `84278edb5d13fcf5b558d7f2264db1b5dd329521aa53c52a419e0c22165b9871`. El ZIP y la clave independiente se recuperaron desde S3 dentro de AWS; se verificaron firma, inventario y hashes.

El motor instalado restauró 112 tablas en MySQL 5.7.44 nuevo, 10 archivos locales y 104 objetos mediante una API S3 temporal aislada. Se cotejaron esquemas y todas las filas contra una importación de referencia, admitiendo sólo la revocación esperada de sesiones/dispositivos. Se comprobaron hashes de objetos/archivos, integridad de dos SQLite, recuperación de clave y descifrado de cinco valores. El backend original arrancó sobre la copia; el backend actualizado también pasó lectura/cálculo de 41 documentos, PDF y controles de acceso.

No se escribió contra MySQL/S3 productivos durante la restauración. El ensayo no repone infraestructura AWS ni sobrescribe el bucket real: valida el motor de datos usando protocolo S3 en Moto dentro de namespaces sin red externa y chroot sin credenciales productivas. Duración del ensayo preparado: 197.7 segundos; no incluye provisionamiento ni descarga. Todos los datos y servicios temporales se retiraron. [Método, comprobantes y límites](21-cierre-operativo-produccion.md).

Para una pérdida real de servidor se mantiene el procedimiento anterior: instalar el commit del manifiesto, recuperar configuración de infraestructura por el canal del operador, preparar base vacía y almacenamiento privado, restaurar y verificar antes de habilitar acceso. Nunca usar la base productiva para repetir este ensayo.
