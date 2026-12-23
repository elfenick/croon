/* Los textos de la interfaz en sus dos idiomas. Se carga antes de app.js, que los pide con window.Idiomas.
   Cada clave lleva [inglés, español]; un texto con plural es { one, other }. Entre llaves, los datos.
   Devuelve siempre texto, nunca HTML: los datos pueden traer cualquier cosa y han de entrar con textContent. */
(() => {
  'use strict';

  const LENGUAS = {
    en: { sitio: 0, documento: 'en', formato: 'en-US', hora: { hour: 'numeric', minute: '2-digit' } },
    es: { sitio: 1, documento: 'es-419', formato: 'es-MX', hora: { hour: '2-digit', minute: '2-digit' } }
  };

  const TEXTOS = {
    /* pantallas y barra de arriba */
    'nav.nombre': ['Screens', 'Pantallas'],
    'nav.oficial': ['Music', 'Música'],
    'nav.letra': ['Lyrics', 'Letra'],
    'nav.historial': ['History', 'Historial'],
    'nav.descargas': ['Downloads', 'Descargas'],
    'nav.descargasAvance': ['Downloads {p}%', 'Descargas {p} %'],
    'nav.ajustes': ['Settings', 'Ajustes'],
    'busca.campo': ['Search YouTube Music', 'Buscar en YouTube Music'],
    'cuenta.sinConexion': ['Offline', 'Sin conexión'],
    'cuenta.premium': ['Premium', 'Premium'],
    'cuenta.entrar': ['Sign in', 'Iniciar sesión'],
    'cuenta.gratuita': ['Free account', 'Cuenta gratuita'],
    'cuenta.abriendo': ['Opening', 'Abriendo'],
    'cuenta.sinConfirmar': ['Plan not confirmed', 'Plan sin confirmar'],
    'cuenta.entrarEn': ['Sign in to YouTube Music', 'Iniciar sesión en YouTube Music'],
    'cuenta.menu': ['Open your account menu', 'Abrir el menú de tu cuenta'],

    /* lo que suena */
    'pagina.abriendo': ['Opening YouTube Music', 'Abriendo YouTube Music'],
    'pagina.sinConexion': ['No internet connection. YouTube Music will show up here once you’re back online.', 'Sin conexión a internet. YouTube Music aparecerá aquí cuando vuelva.'],
    'suena.nombre': ['Player', 'Reproductor'],
    'suena.sinTitulo': ['Untitled', 'Sin título'],
    'suena.unMomento': ['One moment', 'Un momento'],
    'suena.sinSesion': ['Not signed in', 'Sin sesión iniciada'],
    'suena.sinDatos': ['No song info', 'Sin datos de la canción'],
    'suena.nada': ['Nothing playing yet', 'Nada suena todavía'],
    'tipo.video': ['Video', 'Video'],
    'tipo.vivo': ['Live', 'En vivo'],
    'tipo.cover': ['Cover', 'Cover'],
    'tipo.remix': ['Remix', 'Remix'],
    'calidad.alta': ['High', 'Alta'],
    'calidad.normal': ['Normal', 'Normal'],
    'calidad.baja': ['Low', 'Baja'],
    'calidad.conCifra': ['{calidad}, {kbps} kbps', '{calidad}, {kbps} kbps'],
    'calidad.detalle': ['Playing now: {codec}, YouTube format {itag}.', 'Lo que suena ahora: {codec}, formato {itag} de YouTube.'],
    'calidad.media': ['The figure is this song’s average.', 'La cifra es la media de esta canción.'],
    'tiempo.nombre': ['Position in the song', 'Posición en la canción'],
    'tiempo.de': ['{pos} of {total}', '{pos} de {total}'],
    'tiempo.desde': ['From {pos}', 'Desde {pos}'],
    'tiempo.anuncio': ['Ad', 'Anuncio'],
    'tiempo.sinCancion': ['No song', 'Sin canción'],

    /* mandos */
    'mando.reproducir': ['Play', 'Reproducir'],
    'mando.reproducirDesde': ['Play from {pos}', 'Reproducir desde {pos}'],
    'mando.pausar': ['Pause', 'Pausar'],
    'mando.abriendo': ['Opening the song', 'Abriendo la canción'],
    'mando.anterior': ['Previous', 'Anterior'],
    'mando.siguiente': ['Next', 'Siguiente'],
    'mando.gusta': ['Like', 'Me gusta'],
    'mando.noGusta': ['Dislike', 'No me gusta'],
    'baja.none': ['Download this song', 'Descargar esta canción'],
    'baja.unavailable': ['This song can’t be downloaded', 'Esta canción no se puede descargar'],
    'baja.waiting': ['Waiting to download. Press to cancel', 'En espera para descargar. Presiona para cancelar'],
    'baja.active': ['Downloading, {p}%. Press to cancel', 'Descargando, {p} %. Presiona para cancelar'],
    'baja.paused': ['Download paused at {p}%. Press to resume', 'Descarga en pausa, {p} %. Presiona para seguir'],
    'baja.failed': ['The download failed. Press to try again', 'La descarga falló. Presiona para volver a intentar'],
    'baja.done': ['Downloaded. Press to remove it', 'Descargada. Presiona para quitarla'],
    'baja.quitar': ['Press again to remove the download', 'Presiona otra vez para quitar la descarga'],
    'baja.lista': ['Downloaded with a playlist or album. To remove it, remove the whole list', 'Descargada con una playlist o un álbum. Para quitarla, quita la lista completa'],
    'mando.menu': ['More song options', 'Más opciones de la canción'],
    'mando.mezclar': ['Shuffle the queue', 'Mezclar la cola'],
    'mando.repite': ['Change repeat mode', 'Cambiar repetición'],
    'mando.repite.off': ['Repeat', 'Repetir'],
    'mando.repite.all': ['Repeat all', 'Repetir todo'],
    'mando.repite.one': ['Repeat this song', 'Repetir esta canción'],
    'mando.colaVideo': ['Queue and video', 'Cola y video'],
    'mando.volumen': ['Volume', 'Volumen'],
    'mando.silenciar': ['Mute', 'Silenciar'],
    'mando.conSonido': ['Unmute', 'Quitar el silencio'],
    'mando.anuncioSuena': ['Ads can’t be muted', 'Un anuncio no se puede silenciar'],
    'mando.conTecla': ['{nombre} ({tecla})', '{nombre} ({tecla})'],
    'mando.mini': ['Mini player', 'Modo mini'],
    'mando.normal': ['Back to full size', 'Volver al tamaño normal'],
    'mando.fija': ['Always on top', 'Siempre encima'],
    'cola.nombre': ['Queue', 'Cola'],
    'cola.ver': ['Show queue', 'Ver la cola'],
    'cola.quitar': ['Hide queue', 'Quitar la cola'],
    'cola.vacia': ['The queue is empty.', 'La cola está vacía.'],

    /* avisos de la franja */
    'aviso.ocupado': ['Something is playing. Wait until it ends.', 'Está sonando algo: espera a que termine.'],
    'aviso.anuncio': ['Ad. Previous, next and the timeline come back when it ends.', 'Anuncio. Anterior, siguiente y la línea de tiempo vuelven cuando termine.'],
    'aviso.duda': ['Croon can’t tell if this is an ad, so it won’t skip anything for now.', 'Croon no sabe si hay un anuncio, así que por ahora no salta nada.'],
    'aviso.sinConexion': ['No internet connection. Check your network to keep listening.', 'Sin conexión a internet. Comprueba la red para seguir escuchando.'],
    'aviso.retomar': ['Press play to pick up where you left off.', 'Presiona reproducir para seguir donde te quedaste.'],
    'aviso.tarda': ['YouTube Music is taking a while to respond.', 'YouTube Music tarda en responder.'],
    'aviso.entrar': ['Sign in with the button at the top right.', 'Inicia sesión con el botón de arriba a la derecha.'],
    'aviso.elige': ['Pick a song in YouTube Music and its lyrics will roll by here.', 'Elige una canción en YouTube Music y su letra pasará por aquí.'],
    'aviso.reintentar': ['Try again', 'Reintentar'],
    'aviso.volver': ['Back to YouTube Music', 'Volver a YouTube Music'],

    /* por qué no se puede usar la página: la clave es el código que manda Rust o el puente */
    'puente.autoplay': ['One click to go: press play on the YouTube Music page.', 'Falta un clic para que suene: presiona reproducir en la página de YouTube Music.'],
    'puente.noAnswer': ['The page isn’t responding to Croon. For now, use the page itself.', 'La página no responde a Croon. Mientras tanto, usa la propia página.'],
    'puente.signInHint': ['If you’ve already confirmed and nothing happens, go back to YouTube Music.', 'Si ya confirmaste y no avanza, vuelve a YouTube Music.'],
    'puente.loadFailed': ['Couldn’t open YouTube Music.', 'No se pudo abrir YouTube Music.'],
    'puente.crashed': ['The page crashed and is reloading.', 'La página se cerró por un fallo y se está recargando.'],
    'puente.crashedAgain': ['The page keeps crashing.', 'La página falla una y otra vez.'],
    'puente.googleSignIn': ['Google is asking you to sign in. For now, use the page itself.', 'Google está pidiendo que inicies sesión. Mientras tanto, usa la propia página.'],
    'puente.outside': ['The page is outside YouTube Music. For now, use the page itself.', 'La página está fuera de YouTube Music. Mientras tanto, usa la propia página.'],
    'puente.otro': ['Croon can’t read the player. The YouTube Music page still works, so use its buttons.', 'Croon no puede leer el reproductor. La página de YouTube Music sigue funcionando: usa sus botones.'],

    /* letra */
    'letra.mostrar': ['Show lyrics', 'Mostrar la letra'],
    'letra.quitar': ['Hide lyrics', 'Quitar la letra'],
    'letra.leer': ['Read the lyrics', 'Leer la letra'],
    'letra.buscando': ['Looking for lyrics', 'Buscando la letra'],
    'letra.noHay': ['No lyrics for this song.', 'No hay letra para esta canción.'],
    'letra.noHayEn': ['LRCLIB, the open catalog Croon uses, has no lyrics for this song.', 'No hay letra para esta canción en LRCLIB, el catálogo abierto que usa Croon.'],
    'letra.error': ['Couldn’t look up the lyrics.', 'No se pudo buscar la letra.'],
    'letra.errorLuego': ['Couldn’t look up the lyrics. Croon will try again next time the song plays.', 'No se pudo buscar la letra. Se intentará de nuevo la próxima vez que suene.'],
    'letra.sinTiempos': ['There are lyrics, but they aren’t timed, so they can’t follow the song.', 'Hay letra, pero sin tiempos: no puede seguir la canción.'],
    'letra.noAvanza': ['These lyrics aren’t timed, so they don’t scroll on their own.', 'Esta letra no trae tiempos, así que no avanza sola.'],
    'letra.apagada': ['Lyrics are off. Turn them on and Croon looks them up on LRCLIB and shows them here and in the strip below.', 'La letra está apagada. Si la enciendes, Croon la busca en LRCLIB y la muestra aquí y en la franja de abajo.'],
    'letra.noLee': ['Croon can’t tell what’s playing.', 'Croon no puede leer qué suena.'],
    'letra.cuandoSuene': ['When a song plays, its lyrics will be here.', 'Cuando suene una canción, aquí estará su letra.'],
    'otras.titulo': ['Find other versions', 'Buscar otras versiones'],
    // Lo que se escribe en el buscador de YouTube Music detrás del título y del artista.
    'otras.busca.vivo': ['live', 'en vivo'],
    'otras.busca.video': ['official video', 'video oficial'],
    'otras.busca.cover': ['cover', 'cover'],
    'otras.busca.remix': ['remix', 'remix'],

    /* historial */
    'historial.sobre': ['What you’ve played with Croon. It’s only saved on this computer.', 'Lo que has escuchado con Croon. Se guarda solo en esta computadora.'],
    'historial.busca': ['Search history', 'Buscar en el historial'],
    'historial.orden': ['Which songs to show', 'Qué canciones ver'],
    'historial.orden.recent': ['Recent', 'Recientes'],
    'historial.orden.month': ['Most played this month', 'Más escuchado del mes'],
    'historial.orden.ever': ['Most played', 'Más escuchado'],
    'historial.cargando': ['Loading history', 'Cargando el historial'],
    'historial.sinCoincidir': ['No songs match “{q}”.', 'Ninguna canción coincide con «{q}».'],
    'historial.sinCoincidirMes': ['No songs match “{q}” in the last 30 days.', 'Ninguna canción coincide con «{q}» en los últimos 30 días.'],
    'historial.mesVacio': ['You haven’t played anything with Croon in the last 30 days.', 'No has escuchado nada con Croon en los últimos 30 días.'],
    'historial.vacio': ['Nothing here yet. Songs you play with Croon are saved here, only on this computer.', 'Todavía no hay nada. Las canciones que escuches con Croon se guardan aquí, solo en esta computadora.'],
    'historial.veces': [{ one: '{n} play', other: '{n} plays' }, { one: '{n} vez', other: '{n} veces' }],
    'historial.hoy': ['Today, {hora}', 'Hoy, {hora}'],
    'historial.ayer': ['Yesterday, {hora}', 'Ayer, {hora}'],

    /* descargas */
    'descargas.ver': ['View downloads', 'Ver descargas'],
    'descargas.verEn': ['View downloads in YouTube Music', 'Ver descargas en YouTube Music'],
    'descargas.vacio': ['No downloads on this computer. Open the menu of a song, album or playlist and choose Download, then follow its progress here.', 'No hay descargas en esta computadora. Abre el menú de una canción, un álbum o una playlist y elige Descargar: aquí verás cómo avanza.'],
    'descargas.sobre': ['Downloads belong to YouTube Music: they need Premium and only play inside Croon.', 'Las descargas son de YouTube Music: hace falta Premium y solo suenan dentro de Croon.'],
    // n: el total. Los fallos van aparte porque casi nunca los hay.
    'descargas.resumen': [{ one: '{hechas} of {n} song downloaded.', other: '{hechas} of {n} songs downloaded.' }, { one: '{hechas} de {n} canción descargada.', other: '{hechas} de {n} canciones descargadas.' }],
    'descargas.resumenFallos': [{ one: '{hechas} of {n} song downloaded, {fallos} failed.', other: '{hechas} of {n} songs downloaded, {fallos} failed.' }, { one: '{hechas} de {n} canción descargada, {fallos} sin poder descargarse.', other: '{hechas} de {n} canciones descargadas, {fallos} sin poder descargarse.' }],
    'descargas.sinTitulo': ['Untitled song', 'Canción sin título'],
    'descargas.active': ['Downloading', 'Descargando'],
    'descargas.waiting': ['Waiting', 'En espera'],
    'descargas.paused': ['Paused', 'En pausa'],
    'descargas.failed': ['Failed', 'No se pudo'],
    'descargas.done': ['Downloaded', 'Descargada'],
    'descargas.conAvance': ['{estado}, {p}%', '{estado}, {p} %'],
    'descargas.mas': ['And {n} more.', 'Y {n} más.'],

    /* ajustes */
    'ajustes.version': ['Croon, version {version}', 'Croon, versión {version}'],
    'ajustes.cargando': ['Loading your settings', 'Cargando tus ajustes'],
    'ajustes.cancelar': ['Cancel', 'Cancelar'],
    // Igual en los dos: quien no entienda el idioma puesto ha de poder encontrarlo.
    'idioma.titulo': ['Language / Idioma', 'Language / Idioma'],
    'idioma.en': ['English', 'English'],
    'idioma.es': ['Español', 'Español'],

    'sueno.titulo': ['Sleep timer', 'Temporizador para dormir'],
    'sueno.sobre': ['Music pauses on its own. If an ad is playing at that moment, it waits until the ad ends.', 'La música se pausa sola. Si en ese momento hay un anuncio, espera a que termine.'],
    'sueno.grupo': ['When to pause the music', 'Cuándo pausar la música'],
    'sueno.minutos': ['{n} min', '{n} min'],
    'sueno.alTerminar': ['When the song ends', 'Al terminar la canción'],
    'sueno.cancelar': ['Cancel the sleep timer', 'Cancelar el temporizador'],
    'sueno.nombre': ['Sleep timer: {falta}', 'Temporizador para dormir: {falta}'],
    'sueno.finCancion': ['End of song', 'Fin de canción'],
    'sueno.trasAnuncio': ['After the ad', 'Tras el anuncio'],
    'sueno.pausaCancion': ['Music pauses when the song ends.', 'La música se pausa al terminar la canción.'],
    'sueno.pausaMinutos': ['Music pauses in {n} min.', 'La música se pausa en {n} min.'],
    'sueno.pausaAnuncio': ['Music pauses when the ad ends.', 'La música se pausa al terminar el anuncio.'],
    'sueno.pausaYa': ['Music is about to pause.', 'La música se pausa enseguida.'],

    'tema.titulo': ['Theme', 'Tema'],
    'tema.sobre': ['Also changes the colors of YouTube Music.', 'Cambia también los colores de YouTube Music.'],
    'tema.sinAspecto': ['YouTube Music keeps its own colors because its Croon look is off.', 'YouTube Music conserva sus propios colores, porque su aspecto de Croon está apagado.'],
    // Por el id de croon-core/src/theme.rs. Uno que no esté aquí sale con el nombre que mande Rust.
    'tema.croon': ['Croon', 'Croon'],
    'tema.mezclilla': ['Denim', 'Mezclilla'],
    'tema.vino': ['Wine', 'Vino'],
    'tema.cemento': ['Concrete', 'Cemento'],
    'tema.vela': ['Candle', 'Vela'],
    'tema.nube': ['Cloud', 'Nube'],
    'tema.limonada': ['Lemonade', 'Limonada'],
    'tema.nitido': ['High contrast', 'Nítido'],

    'nueva.titulo': ['Updates', 'Actualizaciones'],
    'nueva.avisar': ['Tell me when there’s a new version', 'Avisarme cuando haya una versión nueva'],
    'nueva.sobre': ['Croon checks GitHub once a day. It sends nothing about your account or what you listen to.', 'Croon lo consulta en GitHub una vez al día. No envía nada de tu cuenta ni de lo que escuchas.'],
    'nueva.boton': ['Update', 'Actualizar'],
    'nueva.disponible': ['Croon {version} is available', 'Croon {version} está disponible'],
    'nueva.explica': ['Croon {version} is available. The music stops, and Croon closes for a few seconds and reopens. You stay signed in and keep your settings.', 'Croon {version} está disponible. La música se detiene, Croon se cierra unos segundos y se vuelve a abrir. Tu sesión y tus ajustes se conservan.'],
    'nueva.explicaTamano': ['Croon {version} is available ({mb} MB). The music stops, and Croon closes for a few seconds and reopens. You stay signed in and keep your settings.', 'Croon {version} está disponible ({mb} MB). La música se detiene, Croon se cierra unos segundos y se vuelve a abrir. Tu sesión y tus ajustes se conservan.'],
    'nueva.descargando': ['Downloading Croon {version}', 'Descargando Croon {version}'],
    'nueva.instalando': ['Installing Croon {version}. It will open on its own.', 'Instalando Croon {version}. Se abrirá solo.'],
    'nueva.buscando': ['Checking for a new version', 'Buscando una versión nueva'],
    'nueva.alDia': ['You have the latest version.', 'Tienes la versión más reciente.'],
    'nueva.instalar': ['Update now', 'Actualizar ahora'],
    'nueva.cambios': ['See what’s new', 'Ver qué cambia'],
    'nueva.otraVez': ['Try again', 'Intentar de nuevo'],
    'nueva.buscar': ['Check for a new version', 'Buscar una versión nueva'],
    'nueva.falla.network': ['Couldn’t connect to GitHub. Check your connection and try again.', 'No se pudo conectar con GitHub. Revisa tu conexión e inténtalo de nuevo.'],
    'nueva.falla.notGenuine': ['What arrived isn’t a genuine version of Croon, so it wasn’t used.', 'Lo que llegó no es una versión auténtica de Croon, así que no se usó.'],
    'nueva.falla.disk': ['Couldn’t save the download. Check that there’s space left on the disk.', 'No se pudo guardar la descarga. Revisa si queda espacio en el disco.'],
    'nueva.falla.installer': ['Windows didn’t let the installer open.', 'Windows no dejó abrir el instalador.'],

    'atajo.titulo': ['Keyboard shortcuts', 'Atajos de teclado'],
    'atajo.sobre': ['They work even when Croon isn’t in front. Click a shortcut and press the new keys. Esc leaves it as it was; Backspace or Delete removes it.', 'Funcionan aunque Croon no esté delante. Haz clic en un atajo y presiona las teclas nuevas. Esc lo deja como estaba; Retroceso o Supr lo quita.'],
    'atajo.toggle': ['Play or pause', 'Reproducir o pausar'],
    'atajo.next': ['Next', 'Siguiente'],
    'atajo.prev': ['Previous', 'Anterior'],
    'atajo.volumeUp': ['Volume up', 'Subir volumen'],
    'atajo.volumeDown': ['Volume down', 'Bajar volumen'],
    'atajo.like': ['Like', 'Me gusta'],
    'atajo.quitar': ['Remove', 'Quitar'],
    'atajo.quitarEl': ['Remove shortcut: {accion}', 'Quitar el atajo: {accion}'],
    'atajo.presiona': ['Press the keys', 'Presiona las teclas'],
    'atajo.ninguno': ['No shortcut', 'Sin atajo'],
    'atajo.nadaOcurre': ['If nothing happens, those keys are already taken.', 'Si no ocurre nada, esas teclas ya están ocupadas.'],
    'atajo.yaUsado': ['You already use it for: {accion}.', 'Ya lo usas para: {accion}.'],
    'atajo.teclaWindows': ['Windows reserves the Windows key. Try Ctrl and Alt.', 'Windows se reserva la tecla Windows. Prueba con Ctrl y Alt.'],
    'atajo.noSirve': ['That key won’t work. Use letters, numbers, arrows or F1 to F24.', 'Esa tecla no sirve. Usa letras, números, flechas o F1 a F24.'],
    'atajo.faltanTeclas': ['Add Ctrl and Shift so it doesn’t clash with other programs.', 'Agrega Ctrl y Shift, para no chocar con otros programas.'],
    'atajo.altF4': ['Alt and F4 closes windows. Choose another.', 'Alt y F4 cierra ventanas. Elige otro.'],
    'atajo.falla.inUse': ['Another program already uses this shortcut. Choose another.', 'Otro programa ya usa este atajo. Elige otro.'],
    'atajo.falla.invalid': ['This combination isn’t valid. Choose another.', 'Esta combinación no es válida. Elige otra.'],
    'atajo.falla.repeated': ['Another Croon action already uses it. Choose another.', 'Ya la usa otra acción de Croon. Elige otra.'],
    'atajo.falla.altGr': ['Ctrl and Alt together act as AltGr: with that key you couldn’t type symbols like @. Add Shift or use F1 to F24.', 'Ctrl y Alt juntas son AltGr: con esa tecla no podrías escribir símbolos como @. Agrega Shift o usa F1 a F24.'],

    'ajustes.menosAnimacion': ['Windows is set to show fewer animations, so lyrics move line by line.', 'Windows pide menos animaciones, así que la letra cambia línea a línea.'],
    'cancion.titulo': ['Song or video', 'Canción o video'],
    'cancion.preferir': ['Play the song instead of the video', 'Reproducir la canción en lugar del video'],
    'cancion.sobre': ['Premium only. If a track only exists as a video, you hear the video’s audio.', 'Solo con Premium. Si un tema solo existe como video, suena el audio del video.'],
    'aspecto.titulo': ['Music page look', 'Aspecto de la música'],
    'aspecto.poner': ['Give YouTube Music the Croon look', 'YouTube Music con el aspecto de Croon'],
    'aspecto.sobre': ['During an ad you also see the YouTube Music player. Turn this off if YouTube changes its page and something looks out of place.', 'Durante un anuncio se ve también el reproductor de YouTube Music. Apágalo si YouTube cambia su página y algo se ve descolocado.'],
    'audio.titulo': ['Audio quality', 'Calidad de audio'],
    'audio.sobre': ['Choose it under Playback, with Premium. Opening it stops the music.', 'Se elige en Reproducción, con Premium. Al abrir, la música se detiene.'],
    'audio.abrir': ['Open YouTube Music settings', 'Abrir ajustes de YouTube Music'],
    'cerrar.titulo': ['When you close the window', 'Al cerrar la ventana'],
    'cerrar.seguir': ['Keep running next to the clock', 'Al cerrar, seguir junto al reloj'],
    'cerrar.sobre': ['The music keeps playing. To quit, right-click the Croon icon next to the clock and choose Quit.', 'La música sigue. Para salir, haz clic derecho en el icono de Croon junto al reloj y elige Salir.'],
    'vaciar.boton': ['Clear history', 'Vaciar historial'],
    'vaciar.pregunta': ['Clear your history and saved lyrics? This can’t be undone.', '¿Borrar el historial y las letras guardadas? No se puede deshacer.'],
    'vaciar.si': ['Clear all', 'Borrar todo'],
    'vaciar.espera': ['Clearing history', 'Borrando el historial'],
    'vaciar.hecho': ['History is empty.', 'El historial está vacío.']
  };

  let idioma = 'en', lengua = LENGUAS.en, plural = new Intl.PluralRules(lengua.formato);

  // Pone el idioma y devuelve el que queda: uno desconocido es inglés.
  function usa(v) {
    idioma = typeof v === 'string' && Object.hasOwn(LENGUAS, v) ? v : 'en';
    lengua = LENGUAS[idioma]; plural = new Intl.PluralRules(lengua.formato);
    return idioma;
  }
  const numero = (n, opciones) => n.toLocaleString(lengua.formato, opciones);

  // El texto de una clave. Si falta en un idioma sale en inglés; si no existe, el respaldo o la propia clave.
  // El plural lo decide datos.n. Un dato que sea número se escribe con el formato del idioma.
  function t(clave, datos, respaldo) {
    const par = Object.hasOwn(TEXTOS, clave) ? TEXTOS[clave] : null;
    let s = par && (par[lengua.sitio] || par[0]);
    if (!s) return respaldo === undefined ? clave : respaldo;
    if (typeof s === 'object') s = s[plural.select(datos ? datos.n : NaN)] || s.other;
    // De una sola pasada: lo que traiga un dato no se vuelve a mirar.
    return datos ? s.replace(/\{(\w+)\}/g, (todo, d) => !Object.hasOwn(datos, d) ? todo : typeof datos[d] === 'number' ? numero(datos[d]) : String(datos[d])) : s;
  }

  window.Idiomas = Object.freeze({
    t, usa, numero,
    actual: () => idioma,
    documento: () => lengua.documento,
    hora: f => f.toLocaleTimeString(lengua.formato, lengua.hora),
    dia: (f, conAnio) => f.toLocaleDateString(lengua.formato, { day: 'numeric', month: 'short', year: conAnio ? 'numeric' : undefined }),
    textos: TEXTOS        // solo para las pruebas
  });
})();
