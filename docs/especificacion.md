# Croon: qué se construye

> Hasta la 0.1.9 la app se llamaba Cauce. Al abrirse, Croon mueve `%LOCALAPPDATA%\Cauce` a `%LOCALAPPDATA%\Croon` y cauce.db a croon.db; el instalador quita el programa anterior. Es lo único que queda con el nombre viejo.

## Decisiones

1. Suena el reproductor oficial music.youtube.com dentro de WebView2, con la sesión del usuario. Sin yt-dlp, sin URL de audio, sin llamadas propias a InnerTube, sin leer ni guardar cookies.
2. Rust con tao y wry. La interfaz de Croon es HTML local incluido en el ejecutable, en una segunda WebView2. GPUI se descarta: el motor web ya es necesario.
3. Marco de ventana normal de Windows.
4. Letra de LRCLIB, apagada por defecto (ajuste lyrics). Apagada no se consulta LRCLIB y la franja solo aparece para avisos. Solo se envían título, artista, álbum y duración.
5. Phonebox queda para el final; los atajos globales ya permiten controlarlo.

## Alcance

- Página oficial en el centro: buscar, biblioteca, mixes, anuncios y descargas tal como los dé YouTube.
- Un solo reproductor: con la sesión iniciada y sin anuncios, la página lleva el aspecto de Croon (web/bridge/vestido.css) y oculta su barra superior y su reproductor. YouTube Music reparte dos reproductores según la cuenta, ytmusic-player-bar y ytmusic-miniplayer, y el puente entiende los dos. Sus secciones y listas quedan a la izquierda.
- Croon inferior: letra que fluye, línea de tiempo, canción actual, calidad real y controles, incluidos No me gusta, menú de la canción, y cola con vídeo.
- Otras versiones (en vivo, vídeo, cover, remix), en la pantalla Letra.
- Identidad propia en Windows: ventana de croon.exe, controles multimedia a nombre de Croon.Reproductor y sonido que se puede capturar eligiendo croon.exe.
- Pantallas propias: Letra, Historial (local), Descargas (seguimiento de las que hace la página; su pestaña solo aparece si hay alguna) y Ajustes.
- Historial con búsqueda sin distinguir acentos ni mayúsculas, y lo más escuchado del mes (30 días) y de siempre.
- Retomar la última canción donde se quedó: al abrir se muestra, no arranca sola.
- Temporizador para dormir: 15, 30, 45, 60 o 90 minutos, o al terminar la canción. Con un anuncio, o si no se sabe, espera a que termine.
- Silenciar con un botón o la tecla M, nunca durante un anuncio.
- Temas de color (ajuste theme): Croon, el de siempre, y otros siete. Se eligen en Ajustes con una muestra y se aplican al momento, sin recargar, a la interfaz, la página, la barra de título y la ventana de inicio de sesión. Los nombres y colores salen solo de croon-core/src/theme.rs; sus pruebas exigen que todo se pueda leer.
- Inglés, por defecto, y español de Latinoamérica (ajuste language). Se elige arriba en Ajustes y se aplica al momento, sin recargar ni tocar la música. Todos los textos de la interfaz están en web/ui/idiomas.js, con las dos lenguas en cada clave; Rust traduce solo los suyos: menú junto al reloj, botones de la barra de tareas y cuadros de error. La página de YouTube Music conserva su idioma.
- Icono junto al reloj, opcional y apagado por defecto (ajuste tray): al cerrar la ventana, Croon sigue ahí. Clic lo abre; clic derecho da Mostrar Croon, Reproducir o pausar, Anterior, Siguiente y Salir.
- Canción en lugar de vídeo: con Premium se pide la versión canción, una vez por tema, con el propio botón de la página. Si un tema solo existe como vídeo, se ve su portada.
- Atajos globales configurables, que también se pueden quitar, con aviso si uno está ocupado.
- Una sola instancia, recuerda tamaño y posición, instalador por usuario.

- Modo mini: ventana de 420 × 134 (180 con letra), encima de las demás si se quiere. Con la página a la vista, 640 × 680: con menos, YouTube encoge su vídeo hasta ocultar el anuncio.
- Cola en el modo mini: se despliega 320 px hacia donde quepa sin mover los mandos. Con la página a la vista la enseña la propia página.
- Al salir del modo mini, 1280 × 800 centrada y nunca mayor que el 92 % de la pantalla; no se recupera el tamaño anterior.
- Los cambios entre normal, mini y cola se animan en 280 ms, también con las animaciones de Windows apagadas: lo pidió el dueño. Un anuncio se enseña en el acto.
- Anterior, reproducir y siguiente en la vista previa de la barra de tareas.
- Al volver de minimizada, el teclado pasa a la interfaz.
- El clic derecho en la página solo ofrece editar texto. Actualizar cortaría la música o un anuncio.

Fuera: cola propia, capítulos, sincronización.

## Reglas que no se rompen

- No se tapa, oculta, silencia, acelera ni salta un anuncio. Durante un anuncio se desactivan siguiente, anterior, saltar, la cola, cambiar de canción y recargar. El volumen se puede cambiar, pero Croon nunca lo baja de 1. Tampoco se puede silenciar; quitar el silencio, sí.
- Si no se sabe si hay un anuncio, se actúa como si lo hubiera.
- Croon no recarga la página por su cuenta mientras suena algo.
- Durante un anuncio se aparta el reproductor de Croon y queda solo el de YouTube, salvo en modo mini.
- Con sesión la última vez, la página nace ya con el aspecto de Croon, antes de su primer dibujo; {type:"hello"} del puente lo confirma en cada carga.
- Con la ventana minimizada, la página deja de dibujarse solo si la cuenta es Premium confirmada y no hay anuncio.
- Al volver de iniciar sesión: si Google pasa por una dirección de regreso y en 8 segundos no se llega a YouTube Music, o si acaba en la portada de YouTube, Croon va directamente. Mientras se escribe la contraseña no se toca nada; a los 25 segundos solo se explica qué hacer.
- Con la página oculta se pide a WebView2 el nivel bajo de memoria; a la vista, el normal.
- Nada se dibuja sobre la página oficial. Su aspecto solo cambia con la sesión iniciada, de pago o no, y sin anuncios. El puente lo retira por sí mismo si aparece un anuncio, si no se sabe o si faltan piezas de la página.
- Un tema solo cambia colores: no oculta, tapa ni mueve nada de la página. Durante un anuncio cambia lo de alrededor, nunca el anuncio ni sus botones.
- El sonido sale de un proceso hijo directo de croon.exe (sin AudioServiceOutOfProcess): Windows no busca más abajo al capturar el sonido de un programa.
- La página solo puede ocultarse cuando la cuenta es Premium confirmada. Dudoso equivale a gratuita. En ese caso la página se ve siempre, con al menos 400 × 300 px.
- Premium se confirma solo si la respuesta del reproductor trae el formato 141 o 774. Una vez confirmado, o recordado de la última vez, una canción sin esos formatos no lo quita. Se pierde al cerrar sesión, al aparecer un anuncio o tras tres canciones distintas seguidas con premiumFormats:false (las que no traen el dato ni cuentan ni interrumpen la serie). Si la página dice que la cuenta está suscrita (IS_SUBSCRIBER) y aún no hay canción, basta para Premium; si dice que no, lo recordado no cuenta. Tras un anuncio hacen falta tres canciones distintas con formato alto. También se vuelve a comprobar si la página sale de YouTube Music o cambia la huella de la cuenta, que no se guarda ni llega a la interfaz; entonces se olvidan también las descargas. Una cuenta sin confirmar nunca cuenta como Premium.
- No se cambia el identificador del navegador ni se desactiva ninguna protección de Google o de WebView2.
- Nunca se registran cookies, URL de audio, correo ni contraseñas.
- La interfaz dice la verdad: sin letra lo indica; sin dato de calidad no muestra ninguno.
- Si el puente falla, la página oficial sigue funcionando y Croon lo avisa.

## Estructura

~~~text
Cargo.toml                 espacio de trabajo
crates/croon-core/         modelo, letras, historial, temporizador, ajustes, temas, premium. Sin web ni ventana
crates/croon-app/          ventana, dos WebView2, IPC, atajos, LRCLIB
web/ui/                    interfaz local: index.html, app.css, idiomas.js, app.js, fonts/
web/bridge/bridge.js       guion que lee y controla la página oficial
web/pruebas/               página simulada y pruebas con Edge sin ventana
~~~

Datos en %LOCALAPPDATA%\Croon: web\ (perfil de WebView2), croon.db, ajustes.json, registro.log (máximo 1 MB). Si croon.db está dañado se guarda como croon.db.FECHA.bak y se empieza otro; con cualquier otro error no se toca.

La última canción está en la tabla last de croon.db, de una sola fila (id 1): video_id, title, artist, art_url, position y list. No se guarda durante un anuncio ni si no se sabe si lo hay. Si le quedaban menos de 10 segundos, se retoma desde el principio. Sin lista conocida, sigue con la mezcla que YouTube Music hace de esa canción.

La letra se busca cuando los datos de la canción llevan 1,5 segundos sin cambiar, y su clave en la caché incluye la duración.

Dentro de Croon solo se abren music.youtube.com, el inicio de sesión y el consentimiento de Google, y las páginas /signin y /logout de www.youtube.com. El resto va al navegador. Las ventanas de inicio de sesión tienen los mismos filtros.

Si se cierra el proceso de una vista se recarga sola, tres veces en diez minutos como mucho.

## Contrato IPC

Todo es JSON con campo type o cmd. Tiempos en segundos. Un mensaje desconocido o mal formado se ignora.

### Puente a Rust: window.ipc.postMessage(JSON.stringify(m))

Rust solo acepta mensajes cuyo origen sea https://music.youtube.com.

~~~text
{type:"state", videoId, title, artist, album, artUrl, duration, position, playing,
 volume, muted, liked, disliked, expanded, dressed, repeat, shuffle, ad, itag, bitrate, premiumFormats, signedIn, subscriber, account, isVideo, path, list, download}
{type:"hello"}                              la página ha nacido
{type:"downloads", total, done, failed, progress, items:[{id, title, artist, state, progress}]}
{type:"queue", current, items:[{index, id, title, artist, length, artUrl}]}
{type:"search"}                             Ctrl+K con el foco en la página
{type:"showDownloads"}                      «Ver» en el aviso de una descarga: abre la lista de Croon
~~~

queue se lee del almacén de la página y solo se envía si cambia. index es el sitio en la cola entera; items lleva 200 como mucho, desde 50 antes de la actual.

ad es true, false o null. null significa que no se sabe: hay vídeo, pero no el reproductor que dice si es un anuncio.

bitrate es la media en kbps que YouTube declara para el formato que suena en esa canción (averageBitrate). Sin dato, null.

downloads se lee del almacén de la propia página (transfer, offlineVideoStreams y afines), sin peticiones, y solo se envía si algo cambia. state es "active", "waiting", "paused", "failed" o "done"; progress va de 0 a 1; items lleva 300 como mucho.

download es null o {state, progress, inList}: cómo está la descarga de la canción que suena. state es uno de los de arriba, "none" (sin descargar) o "unavailable" (YouTube no la deja descargar). inList: vino con una lista y no se puede quitar sola. Solo con Premium y sin anuncio. La orden {cmd:"download", on, id} la descarga, la reanuda o la quita, si id sigue siendo la que suena.

La página de Descargas de YouTube Music mide un botón por cada fila y dibuja todas las canciones antes de quitarlas: con cientos se congela. El puente le ahorra esos dos trabajos (alivia, en bridge.js) sin cambiar lo que se ve.

repeat es "off", "all", "one" o null. shuffle es true, false o null, según el atributo shuffle-on de la barra de la página. path no lleva la consulta.
list es el identificador de la lista desde la que suena, según el reproductor o, si no lo da, la dirección de /watch. Solo letras, números, - y _, 100 como mucho; si no, "". Sirve para retomar la canción y no llega a la interfaz.
reason de bridge puede ser "no-player" o "autoplay"; este último significa que Windows pide pulsar reproducir en la página.

volume va de 0 a 100. liked, itag, premiumFormats, signedIn, isVideo y album admiten null, que significa desconocido. Se envía al cambiar algo y como mucho una vez por segundo para la posición.

~~~text
{type:"bridge", ok:true|false, reason}      una vez al arrancar y al perder o recuperar el control
~~~

### Rust a puente: window.__croon && window.__croon.cmd(objeto)

~~~text
{cmd:"toggle"|"play"|"pause"|"next"|"prev"|"like"|"dislike"|"menu"|"account"|"expand"|"shuffle"|"repeat"}
{cmd:"dress", on, css, font}                 solo de Rust; font es la tipografía en base64
{cmd:"colors", on, css}                      solo de Rust; solo colores, también durante un anuncio; con otro css cambia de tema
{cmd:"menu", at}   {cmd:"closeMenu"}         at: sitio del botón de Croon, de 0 a 1 del ancho; menu otra vez lo cierra
{cmd:"songs", on}                           solo de Rust: preferir la canción al vídeo
{cmd:"seek", position}   {cmd:"volume", value}   {cmd:"open", path}
{cmd:"mute", on:true|false}                 on:true solo actúa si es seguro que no hay anuncio; on:false, siempre
{cmd:"jump", index, id}                     pasar a una canción de la cola; si se movió, manda id
~~~

open navega dentro de la página: path empieza por "/", por ejemplo /search?q=..., /library o /settings. Si la navegación interna no responde, solo recarga cuando no suena nada; /settings siempre recarga, y la interfaz lo avisa antes.

Bajar el volumen no quita el silencio; subirlo sí.

### Interfaz a Rust: window.ipc.postMessage(JSON.stringify(m))

~~~text
{type:"ready"}
{type:"cmd", cmd, ...}                      los mismos comandos del puente
{type:"layout", x, y, w, h, visible}        zona de la página oficial, en píxeles CSS
{type:"cmd", cmd:"mute", on}                silenciar o quitar el silencio
{type:"history.get", q, order:"recent"|"month"|"ever"}   {type:"history.clear"}
{type:"resume"}                             seguir la última canción donde se quedó
{type:"sleep", minutes}   {type:"sleep", song:true}   {type:"sleep"}   a los minutos, al terminar la canción, o apagar
{type:"settings.set", settings}
{type:"update.check"}   {type:"update.install"}   {type:"update.notes"}
{type:"mini", on}                           entrar o salir del modo mini; Rust lo confirma con el mismo mensaje
{type:"queue", on}                          desplegar o recoger la cola del modo mini
{type:"hotkeys.listen", on}                 se está eligiendo un atajo: los globales callan
{type:"page.open", auto:true|false}         volver a cargar YouTube Music; auto: ha vuelto la conexión
~~~

Rust atiende page.open si la página falló al cargarse o está fuera de YouTube Music. Dentro, solo si no suena nada y no puede haber un anuncio; con auto, además, solo si el puente no funciona.
history.clear borra también las letras guardadas y la última canción, y compacta la base de datos.
En history.get, q es lo que se busca en título y artista. month son los últimos 30 días; un order ausente o desconocido equivale a recent.

Rust ignora visible:false si el plan no es "premium" y aplica el tamaño mínimo.

### Rust a interfaz: window.croon.receive(objeto)

~~~text
{type:"state", ...}                         el último estado del puente
{type:"plan", plan:"premium"|"free"|"unknown"|"signedOut"}
{type:"bridge", ok, reason, away}           reason: un código; away: la página está fuera de YouTube Music
{type:"lyrics", videoId, kind:"synced"|"plain"|"none"|"error", lines:[[segundos,"texto"]], text}
{type:"downloads", ...}   {type:"search"}   {type:"showDownloads"}    los del puente
{type:"mini", on, queue, up}                el modo en que está la ventana; queue: cola desplegada; up: hacia arriba
{type:"queue", ...}                         la del puente
{type:"loading"}                            la página se carga de nuevo: se olvida el último estado
{type:"busy"}                               page.open rechazado: algo suena
{type:"history", items:[{videoId,title,artist,artUrl,playedAt,plays}], q, order}   q y order: los de la petición
{type:"last", item:null|{videoId,title,artist,artUrl,position}}   la canción que se puede retomar
{type:"sleep", kind:"off"|"time"|"song", seconds}   seconds: lo que falta, solo con "time"
{type:"update", kind:"off"|"idle"|"checking"|"current"|"available"|"downloading"|"closing"|"failed", version, size, progress, reason}
{type:"settings", version, settings, hotkeyErrors:[{action, reason:"invalid"|"altGr"|"repeated"|"inUse"}],
 themes:[{id, name, light, outlined, colors:{fondo, hondo, relieve, texto, suave, tinta, realce, barra, estudio, video, vivo, cover, remix, neutro}}]}
~~~

reason de bridge es siempre un código que la interfaz traduce: los dos del puente, "no-player" y "autoplay", y los de Rust: "noAnswer" (la página no responde a Croon), "signInHint" (ya se confirmó y no avanza), "loadFailed" (no se pudo abrir YouTube Music), "crashed" (se cerró por un fallo y se recarga), "crashedAgain" (falla una y otra vez), "googleSignIn" (Google pide iniciar sesión) y "outside" (está fuera de YouTube Music). "no-player" y cualquier código desconocido se explican igual: Croon no puede leer el reproductor.

reason de hotkeyErrors: invalid no es una combinación válida; altGr es Ctrl+Alt con una letra, número o signo, que impediría escribir símbolos como @ en todo Windows; repeated ya la usa otra acción de Croon; inUse la tiene otro programa.
Con la ventana minimizada Rust no envía nada a la interfaz; al restaurarla envía otra vez lo último de todo.

settings:

~~~json
{"hotkeys":{"toggle":"Ctrl+Alt+F9","next":"Ctrl+Alt+F10","prev":"Ctrl+Alt+F8","volumeUp":"Ctrl+Alt+F12","volumeDown":"Ctrl+Alt+F11","like":"Ctrl+Alt+F7"},"lyrics":false,"songs":true,"dress":true,"pin":true,"updates":true,"tray":false,"theme":"croon","language":"en"}
~~~

Un atajo vacío ("") queda quitado. tray: al cerrar la ventana, seguir junto al reloj. theme: el id de un tema; uno desconocido equivale a "croon". language: "en" o "es"; cualquier otro valor equivale a "en". Al abrir, Rust lo deja puesto en el atributo lang de index.html ("en" o "es-419"), para que nada se vea antes en otro idioma. Los nombres de los temas se traducen por su id; name es el respaldo. Al abrir, la interfaz lo recibe ya puesto en tema.css, que no es un archivo: lo escribe Rust. La letra tiene un solo interruptor, lyrics.

## Entregable

1. cargo test --workspace y las pruebas web pasan.
2. La app abre la página oficial real sin sesión y muestra la interfaz.
3. Un instalador por usuario instala, abre y desinstala.
4. Guía breve en español: LEEME.md, con lo que el dueño debe comprobar con su cuenta.
