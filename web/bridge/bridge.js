/* Puente de Croon: lee y controla la página oficial https://music.youtube.com.
   No hace peticiones de red y no envía URL de audio, cookies ni datos de la cuenta:
   de ella solo dice si hay sesión, si paga y una huella corta para notar que ha cambiado.
   Solo cambia el aspecto de la página si Rust lo pide y no hay ningún anuncio (vestido.css);
   si empieza uno, lo quita antes de que se dibuje.
   El estado de anuncio solo sirve para desactivar controles. */
(function () {
  'use strict';

  var ORIGEN = 'https://music.youtube.com';
  try {
    if (location.origin !== ORIGEN || window.top !== window.self || window.__croon) return;
  } catch (e) { return; }

  var ESPERA_REPRODUCTOR = 20000;   // ms sin reproductor antes de avisar
  var LISTA_ALTA = [141, 774];
  var MAX_LISTA = 300, MAX_COLA = 200;

  var video = null, reproductor = null, observadoLike = null, barra = null, marco = null;
  var inicio = Date.now();
  var puenteOk = null, puenteMotivo = null;
  var ultimaFirma = '', ultimoEnvio = 0, ultimaPos = -1;
  var NADA = { id: null, premium: null, esVideo: null, arte: '', medias: {} };
  var respuesta = NADA;
  var calidad = { id: null, itag: null, hasta: 0 };
  var metaVieja = null, idMeta = null;
  var pendiente = 0, vuelta = 0, intento = 0;
  var vestido = null, colores = null, coloresCss = null, fuente = null, quiereVestido = false, puesto = false, completa = false;
  var quiereCancion = false, probado = null, elegidoVideo = null, eleccion = 0;

  /* ---------- utilidades ---------- */

  function intenta(f, otro) {
    try { var v = f(); return v === undefined ? otro : v; } catch (e) { return otro; }
  }
  function llama(o, nombre, arg) {
    return intenta(function () {
      if (!o || typeof o[nombre] !== 'function') return null;
      return arg === undefined ? o[nombre]() : o[nombre](arg);
    }, null);
  }
  function tiene(o, nombre) {
    return intenta(function () { return !!o && typeof o[nombre] === 'function'; }, false);
  }
  function numero(v) { return typeof v === 'number' && isFinite(v) ? v : null; }
  function texto(v) { return typeof v === 'string' ? v.trim().slice(0, 500) : ''; }
  function busca(sel) { return intenta(function () { return document.querySelector(sel); }, null); }

  function envia(m) {
    intenta(function () { window.ipc.postMessage(JSON.stringify(m)); });
  }
  function avisa(ok, motivo) {
    if (puenteOk === ok && puenteMotivo === motivo) return;
    puenteOk = ok; puenteMotivo = motivo;
    envia({ type: 'bridge', ok: ok, reason: motivo });
  }

  /* ---------- lectura ---------- */

  // true, false o null si no se sabe. Solo con false se puede saltar, recargar o bajar a cero.
  function hayAnuncio() {
    if (!reproductor || !reproductor.isConnected) return video ? null : false;
    var clase = intenta(function () {
      return reproductor.classList.contains('ad-showing') || reproductor.classList.contains('ad-interrupting');
    }, null);
    if (clase || !tiene(reproductor, 'getPresentingPlayerType')) return clase;
    var tipo = llama(reproductor, 'getPresentingPlayerType');
    return tipo === 2 ? true : typeof tipo === 'number' ? false : null;
  }

  function suena() { return intenta(function () { return !!video && !video.paused && !video.ended; }, false); }

  function leeRespuesta(id) {
    if (!id) return NADA;
    if (respuesta.id === id) return respuesta;
    var r = llama(reproductor, 'getPlayerResponse');
    if (intenta(function () { return r.videoDetails.videoId; }, null) !== id) return NADA;
    var formatos = intenta(function () {
      return Array.prototype.map.call(r.streamingData.adaptiveFormats, function (f) { return Number(f.itag); });
    }, null);
    var tipo = intenta(function () { return r.videoDetails.musicVideoType; }, null);
    // La media de cada formato en esta canción concreta: es lo que de verdad ocupa el sonido.
    var medias = {};
    intenta(function () {
      Array.prototype.forEach.call(r.streamingData.adaptiveFormats, function (f) {
        var b = numero(f.averageBitrate) || numero(f.bitrate);
        if (b && !(f.itag in medias)) medias[f.itag] = Math.round(b / 100) / 10;
      });
    });
    var leida = {
      id: id, medias: medias,
      premium: formatos && formatos.length
        ? formatos.some(function (i) { return LISTA_ALTA.indexOf(i) >= 0; }) : null,
      esVideo: /_(OMV|UGC|OFFICIAL_SOURCE_MUSIC)$/.test(tipo) ? true
        : /_(ATV|PRIVATELY_OWNED_TRACK)$/.test(tipo) ? false : null,
      arte: mayorArte(intenta(function () { return r.videoDetails.thumbnail.thumbnails; }, null))
    };
    // Sin formatos la respuesta puede estar a medias: se vuelve a leer en la siguiente ocasión.
    if (leida.premium !== null) respuesta = leida;
    return leida;
  }

  // El formato que suena, solo si las estadísticas son de esta canción.
  function leeItag(id, anuncio) {
    if (!id || anuncio) return null;
    if (calidad.id === id && Date.now() < calidad.hasta) return calidad.itag;
    var s = llama(reproductor, 'getStatsForNerds');
    var suya = intenta(function () { return String(s.video_id_and_cpn).split('/')[0].trim(); }, '');
    var m = suya === id ? intenta(function () {
      return /(?:opus|mp4a|ec-3|ac-3)[^()\/]*\((\d+)[^)]*\)\s*$/.exec(String(s.codecs));
    }, null) : null;
    var itag = m ? Number(m[1]) : null;
    calidad = { id: id, itag: itag, hasta: Date.now() + (itag === null ? 900 : 5000) };
    return itag;
  }

  function mayorArte(lista) {
    var mejor = '', ancho = -1;
    intenta(function () {
      Array.prototype.forEach.call(lista, function (a) {
        var url = String(a.src || a.url || '');
        var w = Number(a.width) || parseInt(a.sizes, 10) || 0;
        if (/^https:\/\//.test(url) && w > ancho) { mejor = url; ancho = w; }
      });
    });
    return mejor;
  }

  // Los metadatos de la sesión llegan tarde al cambiar de canción, y durante un anuncio son los del anuncio.
  function leeMeta(id, titulo, autor, anuncio) {
    var m = intenta(function () { return navigator.mediaSession.metadata; }, null);
    if (anuncio) { metaVieja = m; return null; }
    if (id !== idMeta) { idMeta = id; metaVieja = m; }
    if (!m) return null;
    if (m !== metaVieja || !titulo) return m;
    var a = texto(m.artist);
    var mismo = texto(m.title) === titulo && a && autor && (a.indexOf(autor) >= 0 || autor.indexOf(a) >= 0);
    return mismo ? m : null;
  }

  // YouTube Music reparte dos barras según la cuenta: ytmusic-player-bar y, la nueva, ytmusic-miniplayer.
  // La nueva no lleva atributos con su estado: los botones dicen si están pulsados y el resto está en el almacén.
  var NUEVA = 'ytmusic-miniplayer ';
  function pulsado(sel) {
    var v = intenta(function () { return busca(NUEVA + sel).getAttribute('aria-pressed'); }, null);
    return v === 'true' ? true : v === 'false' ? false : null;
  }
  function modoCola(nombre) {
    return busca(NUEVA) ? intenta(function () { return almacen().getState().queue[nombre]; }, null) : null;
  }

  function leeNoGusta() {
    if (!observadoLike) return pulsado('dislike-button-view-model button');
    var s = intenta(function () { return observadoLike.getAttribute('like-status'); }, null);
    return s === 'DISLIKE' ? true : s === 'LIKE' || s === 'INDIFFERENT' ? false : null;
  }

  function leeGusta() {
    var e = observadoLike && observadoLike.isConnected ? observadoLike
      : busca('ytmusic-player-bar ytmusic-like-button-renderer');
    if (!e) return pulsado('like-button-view-model button');
    var s = intenta(function () { return e.getAttribute('like-status'); }, null);
    if (s === 'LIKE') return true;
    if (s === 'INDIFFERENT' || s === 'DISLIKE') return false;
    var b = intenta(function () { return e.querySelector('button[aria-pressed]').getAttribute('aria-pressed'); }, null);
    return b === 'true' ? true : b === 'false' ? false : null;
  }

  // La barra guarda el modo en un atributo que no depende del idioma.
  function leeRepite() {
    var modo = intenta(function () { return barra.getAttribute('repeat-mode'); }, null) || modoCola('repeatMode');
    return modo === 'NONE' ? 'off' : modo === 'ALL' ? 'all' : modo === 'ONE' ? 'one' : null;
  }

  // El atributo solo existe mientras está activada. Sin repeat-mode la barra aún se está montando y no se sabe.
  function leeAleatorio() {
    var v = modoCola('shuffleEnabled');
    if (typeof v === 'boolean') return v;
    return intenta(function () { return barra.hasAttribute('repeat-mode') ? barra.hasAttribute('shuffle-on') : null; }, null);
  }

  function leeSesion() {
    var v = intenta(function () { return window.ytcfg.get('LOGGED_IN'); }, null);
    if (typeof v === 'boolean') return v;
    return busca('ytmusic-nav-bar a.sign-in-link') ? false : null;
  }

  function leeSuscripcion() {
    var v = intenta(function () { return window.ytcfg.get('IS_SUBSCRIBER'); }, null);
    return typeof v === 'boolean' ? v : null;
  }

  // Una huella corta de la cuenta, para notar que ha cambiado. El identificador no sale de la página.
  function leeCuenta() {
    var v = leeSesion() ? intenta(function () { return window.ytcfg.get('DATASYNC_ID'); }, '') : '';
    if (typeof v !== 'string' || !v) return '';
    var h = 5381;
    for (var i = 0; i < v.length; i++) h = (h * 33 ^ v.charCodeAt(i)) >>> 0;
    return h.toString(36);
  }

  // La lista desde la que suena, para poder retomarla. Si el reproductor no la da, la de la dirección.
  function leeLista(datos) {
    var l = texto(datos.list);
    if (!l && location.pathname === '/watch') {
      l = texto(intenta(function () { return new URLSearchParams(location.search).get('list'); }, ''));
    }
    return /^[A-Za-z0-9_-]{1,100}$/.test(l) ? l : '';
  }

  function leeEstado() {
    var anuncio = hayAnuncio();
    var datos = llama(reproductor, 'getVideoData') || {};
    var id = texto(datos.video_id) || null;
    var titulo = texto(datos.title), autor = texto(datos.author);
    var r = leeRespuesta(id);
    var m = leeMeta(id, titulo, autor, anuncio !== false), itag = leeItag(id, anuncio !== false);
    var pos = numero(llama(reproductor, 'getCurrentTime'));
    var dur = numero(llama(reproductor, 'getDuration'));
    // Durante un anuncio el elemento de vídeo es el del anuncio: sus tiempos no valen.
    if (pos === null && anuncio === false) pos = numero(intenta(function () { return video.currentTime; }, null));
    if (!dur && anuncio === false) dur = numero(intenta(function () { return video.duration; }, null));
    var vol = numero(llama(reproductor, 'getVolume'));
    if (vol === null) vol = numero(intenta(function () { return video.volume * 100; }, null));
    var mudo = llama(reproductor, 'isMuted');
    if (typeof mudo !== 'boolean') mudo = intenta(function () { return !!video.muted; }, false);
    var album = m ? texto(m.album) : '';
    if (!album && id && anuncio === false) {
      album = texto(intenta(function () {
        return document.querySelector('ytmusic-player-bar .byline a[href*="browse/MPRE"]').textContent;
      }, ''));
    }
    return {
      type: 'state',
      videoId: id,
      title: (m && texto(m.title)) || titulo,
      artist: (m && texto(m.artist)) || autor,
      album: album || null,
      artUrl: (m && mayorArte(m.artwork)) || r.arte,
      duration: dur && dur > 0 ? dur : 0,
      position: pos && pos > 0 ? pos : 0,
      playing: suena(),
      volume: vol === null ? 0 : Math.round(Math.min(100, Math.max(0, vol))),
      muted: mudo,
      liked: id ? leeGusta() : null,
      disliked: id ? leeNoGusta() : null,
      expanded: !!busca('ytmusic-app-layout[player-page-open]'),
      dressed: puesto,
      repeat: leeRepite(),
      shuffle: leeAleatorio(),
      ad: anuncio,
      itag: itag,
      bitrate: itag !== null && r.medias[itag] || null,
      premiumFormats: r.premium,
      signedIn: leeSesion(),
      subscriber: leeSuscripcion(),
      account: leeCuenta(),
      isVideo: r.esVideo,
      download: anuncio === false && (r.premium === true || leeSuscripcion() === true) ? leeDescarga(id) : null,
      list: leeLista(datos),
      path: texto(location.pathname)      // sin la consulta: puede llevar lo que se buscó
    };
  }

  /* ---------- aspecto ---------- */

  // Sin alguna de estas piezas la página ha cambiado: es mejor dejarla como es.
  var PIEZAS = ['ytmusic-app-layout', 'ytmusic-nav-bar', 'ytmusic-player-bar, ytmusic-miniplayer', '#guide-wrapper, #mini-guide'];

  function ajustaVestido() {
    var enteras = PIEZAS.every(function (p) { return !!busca(p); });
    if (enteras) completa = true;
    // Mientras la página se monta aún no están todas: se viste ya, para que nunca se vea su aspecto original.
    var montando = !completa && Date.now() - inicio < ESPERA_REPRODUCTOR;
    var debe = quiereVestido && !!vestido && hayAnuncio() === false && (enteras || montando);
    var hojas = intenta(function () { return Array.prototype.slice.call(document.adoptedStyleSheets); }, null);
    if (!hojas) return;
    var esta = hojas.indexOf(vestido) >= 0;
    if (debe !== esta) intenta(function () {
      document.adoptedStyleSheets = debe ? hojas.concat([vestido]) : hojas.filter(function (h) { return h !== vestido; });
    });
    puesto = intenta(function () { return document.adoptedStyleSheets.indexOf(vestido) >= 0; }, false);
  }

  // Solo colores: no ocultan nada, así que se quedan también durante un anuncio.
  function colorea(o) {
    // Con otro tema cambia el contenido de la misma hoja: nunca hay dos, ni un momento sin ninguna.
    if (o.on === true && typeof o.css === 'string' && o.css !== coloresCss) intenta(function () {
      var h = colores || new CSSStyleSheet();
      h.replaceSync(o.css); colores = h; coloresCss = o.css;
    });
    if (!colores) return;
    intenta(function () {
      var otras = Array.prototype.slice.call(document.adoptedStyleSheets).filter(function (h) { return h !== colores; });
      document.adoptedStyleSheets = o.on === true ? [colores].concat(otras) : otras;
    });
  }

  function viste(o) {
    quiereVestido = o.on === true;
    if (quiereVestido && !vestido && typeof o.css === 'string') {
      vestido = intenta(function () { var h = new CSSStyleSheet(); h.replaceSync(o.css); return h; }, null);
    }
    if (quiereVestido && !fuente && typeof o.font === 'string') intenta(function () {
      var datos = Uint8Array.from(atob(o.font), function (c) { return c.charCodeAt(0); });
      fuente = new FontFace('Mona Sans Croon', datos, { weight: '200 900', stretch: '75% 125%' });
      document.fonts.add(fuente);
    });
    ajustaVestido();
  }

  function publica() {
    intenta(ajustaVestido);
    intenta(ajustaCancion);
    intenta(leeCola);
    if (puenteOk === null) return;      // la página aún se está abriendo
    var e = intenta(leeEstado, null);
    if (!e) return;
    var pos = e.position;
    e.position = 0;
    var firma = JSON.stringify(e);
    e.position = Math.round(pos * 1000) / 1000;
    var ahora = Date.now();
    var movida = Math.abs(pos - ultimaPos) > 0.05 && ahora - ultimoEnvio >= 950;
    if (firma === ultimaFirma && !movida) return;
    ultimaFirma = firma; ultimaPos = pos; ultimoEnvio = ahora;
    envia(e);
    if (e.playing && puenteMotivo === 'autoplay') avisa(true, null);
  }

  function pronto() {
    if (pendiente) return;
    pendiente = setTimeout(function () { pendiente = 0; conecta(); publica(); }, 60);
  }

  /* ---------- conexión ---------- */

  var SUCESOS = ['play', 'playing', 'pause', 'ended', 'seeked', 'volumechange', 'durationchange', 'loadedmetadata', 'emptied'];
  var mira = intenta(function () { return new MutationObserver(function () { intenta(ajustaVestido); pronto(); }); }, null);

  function alSaltar() { ultimoEnvio = 0; pronto(); }

  function conecta() {
    if (!reproductor || !reproductor.isConnected) {
      reproductor = busca('#movie_player');
      if (reproductor && mira) {
        intenta(function () { mira.observe(reproductor, { attributes: true, attributeFilter: ['class'] }); });
      }
    }
    if (!video || !video.isConnected) {
      var v = busca('#movie_player video') || busca('ytmusic-player video') || busca('video');
      if (v !== video) {
        video = v;
        if (v) SUCESOS.forEach(function (n) {
          intenta(function () { v.addEventListener(n, n === 'seeked' ? alSaltar : pronto); });
        });
        // Quien pausa en la propia página no quiere que Croon vuelva a intentarlo.
        if (v) intenta(function () { v.addEventListener('pause', function () { intento++; }); });
      }
    }
    if (!observadoLike || !observadoLike.isConnected) {
      observadoLike = busca('ytmusic-player-bar ytmusic-like-button-renderer');
      if (observadoLike && mira) {
        intenta(function () { mira.observe(observadoLike, { attributes: true, attributeFilter: ['like-status'] }); });
      }
    }
    if (!barra || !barra.isConnected) {
      barra = busca('ytmusic-player-bar, ytmusic-miniplayer');
      if (barra && mira) {
        intenta(function () { mira.observe(barra, { attributes: true, subtree: barra.localName === 'ytmusic-miniplayer', attributeFilter: ['repeat-mode', 'shuffle-on', 'aria-pressed', 'title'] }); });
      }
    }
    if (!marco || !marco.isConnected) {
      marco = busca('ytmusic-app-layout');
      if (marco && mira) {
        intenta(function () { mira.observe(marco, { attributes: true, attributeFilter: ['player-page-open'] }); });
      }
    }
    if (video || tiene(reproductor, 'getVideoData')) {
      if (puenteOk === null || puenteMotivo === 'no-player') avisa(true, null);
    } else if (puenteOk === true || Date.now() - inicio > ESPERA_REPRODUCTOR) {
      avisa(false, 'no-player');
    }
  }

  // Un solo temporizador. En pausa solo comprueba, cada cinco vueltas, que el reproductor siga ahí.
  function late() {
    vuelta++;
    intenta(leeDescargas); intenta(leeCola); intenta(marcaFilas); if (!alivios) intenta(alivia);
    if (!suena() && video && vuelta % 5) return;
    conecta();
    publica();
  }

  /* ---------- canción en lugar de vídeo ---------- */

  // Usa el interruptor «Canción / Vídeo» de la propia página, una vez por tema. Si alguien elige
  // el vídeo a mano, ese tema se queda en vídeo.
  function ajustaCancion() {
    var id = hayAnuncio() === false ? texto((llama(reproductor, 'getVideoData') || {}).video_id) || null : null;
    if (id && Date.now() - eleccion < 5000) elegidoVideo = id;
    var si = quiereCancion && !!id && elegidoVideo !== id;
    intenta(function () { document.documentElement.toggleAttribute('croon-cancion', si); });
    if (!si || probado === id) return;
    var t = busca('ytmusic-av-toggle');
    if (!t || t.getAttribute('playback-mode') !== 'OMV_PREFERRED') return;
    if (!t.hasAttribute('selected-queue-item-has-counterpart') && !t.hasAttribute('audio-only-playback-available')) return;
    probado = id;
    pulsa('ytmusic-av-toggle .song-button');
  }

  intenta(function () {
    document.addEventListener('click', function (e) {
      if (!e.isTrusted || !e.target.closest) return;
      if (e.target.closest('ytmusic-av-toggle .video-button')) { eleccion = Date.now(); pronto(); }
      if (e.target.closest('ytmusic-av-toggle .song-button')) { eleccion = 0; elegidoVideo = null; pronto(); }
    }, true);
  });

  /* ---------- descargas ---------- */

  // Las hace la propia página, que lleva la cuenta de cada una en su almacén. Aquí solo se lee.
  var CLASES = ['transfer', 'offlineVideoStreams', 'musicTrackDownloadMetadataEntity', 'offlineOrchestrationActionWrapperEntity', 'downloadStatusEntity', 'musicTrack',
    'musicPlaylistDownloadMetadataEntity', 'musicPlaylist'];
  var vistas = [], firmaDescargas = '', descargas = {}, enLista = {}, marcadas = false;
  var ESTADOS = { TRANSFER_STATE_COMPLETE: 'done', TRANSFER_STATE_FAILED: 'failed', TRANSFER_STATE_PAUSED_BY_USER: 'paused', TRANSFER_STATE_TRANSFERRING: 'active' };

  // La clave lleva dentro el identificador: 0x12, su longitud y el texto.
  function deClave(clave) {
    var b = intenta(function () { return atob(decodeURIComponent(clave).replace(/-/g, '+').replace(/_/g, '/')); }, '');
    return b.charCodeAt(0) === 0x12 ? b.substr(2, b.charCodeAt(1)) : '';
  }
  function idDeClave(clave) { var id = deClave(clave); return /^[\w-]{11}$/.test(id) ? id : null; }
  function almacen() {
    return intenta(function () {
      var s = document.querySelector('ytmusic-player-queue').queue.store;
      return s.getState ? s : s.store;
    }, null);
  }
  function entidades() { return intenta(function () { return almacen().getState().entities; }, null); }

  function leeDescargas() {
    var e = entidades();
    if (!e) return;
    var ahora = CLASES.map(function (c) { return e[c]; });
    if (ahora.every(function (c, i) { return c === vistas[i]; })) return;
    vistas = ahora;
    var todas = {}, borradas = {};
    function recorre(clase, f) {
      var mapa = e[clase] || {};
      Object.keys(mapa).forEach(function (clave) {
        var id = idDeClave(clave);
        if (id && mapa[clave]) intenta(function () { f(id, mapa[clave]); });
      });
    }
    function de(id) { return todas[id] || (todas[id] = { id: id, title: '', artist: '', state: 'waiting', progress: 0 }); }
    recorre('downloadStatusEntity', function (id, x) { if (x.downloadState === 'DOWNLOAD_STATE_USER_DELETED') borradas[id] = true; });
    recorre('musicTrackDownloadMetadataEntity', de);
    recorre('offlineOrchestrationActionWrapperEntity', function (id, x) {
      if (/TYPE_ADD/.test(JSON.stringify(x))) de(id);
    });
    recorre('transfer', function (id, x) { de(id).state = ESTADOS[x.transferState] || 'waiting'; });
    recorre('offlineVideoStreams', function (id, x) {
      if (!todas[id]) return;
      var hechos = 0, total = 0;
      (x.streamsProgress || []).forEach(function (s) { hechos += Number(s.numBytesDownloaded) || 0; total += Number(s.numTotalBytes) || 0; });
      todas[id].progress = total > 0 ? Math.min(1, hechos / total) : 0;
    });
    recorre('musicTrack', function (id, x) {
      if (!todas[id]) return;
      todas[id].title = texto(x.title); todas[id].artist = texto(x.artistNames);
    });
    var ORDEN = ['active', 'failed', 'paused', 'waiting', 'done'], suma = 0;
    var lista = Object.keys(todas).filter(function (id) { return !borradas[id]; }).map(function (id) {
      var d = todas[id];
      if (d.state === 'done') d.progress = 1;
      d.progress = Math.round(d.progress * 100) / 100;
      suma += d.progress;
      return d;
    });
    lista.sort(function (a, b) { return ORDEN.indexOf(a.state) - ORDEN.indexOf(b.state); });
    function cuantas(s) { return lista.filter(function (d) { return d.state === s; }).length; }
    // Lo que vino con una lista descargada se quita quitando la lista.
    enLista = {};
    Object.keys(e.musicPlaylistDownloadMetadataEntity || {}).forEach(function (clave) {
      var suya = deClave(clave);
      Object.keys(e.musicPlaylist || {}).forEach(function (k) {
        if (suya && deClave(k) === suya) intenta(function () { e.musicPlaylist[k].tracks.forEach(function (t) { var id = idDeClave(t); if (id) enLista[id] = true; }); });
      });
    });
    descargas = {};
    lista.forEach(function (d) { descargas[d.id] = d; });
    var m = { type: 'downloads', total: lista.length, done: cuantas('done'), failed: cuantas('failed'),
      progress: lista.length ? Math.round(suma / lista.length * 1000) / 1000 : 0, items: lista.slice(0, MAX_LISTA) };
    var firma = JSON.stringify(m);
    if (firma === firmaDescargas || (!firmaDescargas && !lista.length)) return;
    firmaDescargas = firma;
    envia(m); pronto();
  }

  // El «Ver» del aviso de una descarga cambia toda la página para enseñar su lista: se abre la de Croon, que
  // no la mueve de donde está. Se reconoce por su destino, no por el texto. Si algo no cuadra, sigue como siempre.
  intenta(function () {
    window.addEventListener('click', function (e) {
      var b = intenta(function () { return e.target.closest('yt-notification-action-renderer yt-button-renderer'); }, null);
      var a = intenta(function () { return b.data.navigationEndpoint.browseEndpoint.browseId; }, null);
      if (a !== 'FEmusic_offline' && a !== 'FEdownloads') return;
      e.preventDefault(); e.stopImmediatePropagation();
      llama(b.closest('tp-yt-paper-toast'), 'close');
      envia({ type: 'showDownloads' });
    }, true);
  });

  // La canción que suena: descargada, a medias, sin descargar, o de las que no se pueden.
  function leeDescarga(id) {
    var e = id && entidades();
    if (!e) return null;
    var d = descargas[id];
    if (d) return { state: d.state, progress: d.progress, inList: enLista[id] === true };
    var clave = encodeURIComponent(btoa('\x12' + String.fromCharCode(id.length + 2) + '\n' + String.fromCharCode(id.length) + id + ' \xf6\x01(\x01'));
    var puede = intenta(function () { return e.offlineabilityEntity[clave].addToOfflineButtonState; }, null);
    return { state: !puede || puede === 'ADD_TO_OFFLINE_BUTTON_STATE_ENABLED' ? 'none' : 'unavailable', progress: 0, inList: false };
  }

  // Lo hace la propia página con la opción «Descargar» de sus menús: aquí solo se le da la canción y se le pide.
  function pideDescarga(si, id) {
    if (typeof si !== 'boolean' || hayAnuncio() !== false || id !== texto((llama(reproductor, 'getVideoData') || {}).video_id)) return;
    intenta(leeDescargas);
    var d = leeDescarga(id), que = !d ? null : si ? { none: 'ACTION_ADD', failed: 'ACTION_RETRY', paused: 'ACTION_RESUME' }[d.state]
      : descargas[id] && !d.inList ? 'ACTION_REMOVE' : null;
    var sitio = busca('ytmusic-app');
    if (!que || !sitio) return;
    var f = document.createElement('ytmusic-menu-service-item-download-renderer'), c = f.polymerController || f.inst || f;
    if (!tiene(c, 'sendOfflineAction')) return;
    f.hidden = true;
    sitio.appendChild(f);
    intenta(function () {
      f.data = { serviceEndpoint: { offlineVideoEndpoint: { videoId: id, action: que } } };
      c.sendOfflineAction();
    });
    f.remove();
    setTimeout(function () { intenta(leeDescargas); pronto(); }, 300);
  }

  // Con cientos de descargas, la pantalla de Descargas de la página se congela varios segundos por dos descuidos suyos:
  // por cada fila mide un botón, aunque ese dato solo cuenta en los pódcast, y al entrar dibuja todas las canciones para
  // quitarlas enseguida. Se evita solo ese trabajo; lo que se ve es lo mismo.
  var alivios = 0;
  function metodo(etiqueta, nombre, cambia) {
    if (!window.customElements || !customElements.get(etiqueta)) return false;
    var f = document.createElement(etiqueta), hecho = false;
    [f.polymerController, f.inst, f].forEach(function (p) {
      for (; p && p !== HTMLElement.prototype; p = Object.getPrototypeOf(p)) {
        if (p === f || p === f.polymerController || p === f.inst) continue;
        if (!Object.prototype.hasOwnProperty.call(p, nombre) || typeof p[nombre] !== 'function' || hecho) continue;
        p[nombre] = cambia(p[nombre]); hecho = true;
      }
    });
    return hecho;
  }
  function alivia() {
    if (!customElements.get('ytmusic-responsive-list-item-renderer') || !customElements.get('ytmusic-offline-item-section-renderer')) return;
    alivios = 1;
    metodo('ytmusic-responsive-list-item-renderer', 'computeShouldAddPaddingToMenu', function (suyo) {
      return function (datos) {
        var podcast = intenta(function () { return JSON.stringify(datos.badges || []).indexOf('"RSS"') >= 0; }, true);
        return podcast ? suyo.apply(this, arguments) : true;
      };
    });
    // Empieza creyéndose otra pantalla, la de YouTube, hasta que le llega cuál es.
    metodo('ytmusic-offline-item-section-renderer', 'updateRenderableData', function (suyo) {
      return function () {
        var yo = this;
        intenta(function () {
          if (yo.browseId === 'FEdownloads') yo.browseId = intenta(function () { return yo.mainContentData.endpoint.data.browseId; }, '') || 'FEmusic_offline';
        });
        return suyo.apply(this, arguments);
      };
    });
  }

  /* ---------- cola ---------- */

  var colaVista = null, firmaCola = '';

  function leeAlmacenCola() {
    var q = intenta(function () { return almacen().getState().queue; }, null);
    return q && Array.isArray(q.items) ? q : null;
  }
  // Una canción con versión en vídeo viene envuelta junto a ella.
  function cancionDe(x) {
    return intenta(function () {
      var w = x.playlistPanelVideoWrapperRenderer;
      return (w ? w.primaryRenderer : x).playlistPanelVideoRenderer;
    }, null) || null;
  }
  function escrito(t) {
    return texto(intenta(function () { return t.runs.map(function (r) { return r.text; }).join(''); }, ''));
  }
  // La portada más pequeña que se vea bien en una fila.
  function menorArte(lista) {
    var mejor = '', ancho = Infinity;
    intenta(function () {
      lista.forEach(function (a) {
        if (/^https:\/\//.test(a.url) && a.width >= 60 && a.width < ancho) { mejor = a.url; ancho = a.width; }
      });
    });
    return mejor;
  }

  // El almacén no se modifica, se sustituye: si es el mismo objeto, nada ha cambiado.
  function leeCola() {
    var q = leeAlmacenCola();
    if (!q || q === colaVista) return;
    colaVista = q;
    var va = numero(q.selectedItemIndex), desde = Math.max(0, (va || 0) - 50), lista = [];
    q.items.slice(desde, desde + MAX_COLA).forEach(function (x, i) {
      var c = cancionDe(x), id = c && texto(c.videoId);
      if (id) lista.push({ index: desde + i, id: id, title: escrito(c.title), artist: escrito(c.shortBylineText), length: escrito(c.lengthText),
        artUrl: menorArte(intenta(function () { return c.thumbnail.thumbnails; }, [])) });
    });
    var m = { type: 'queue', current: va !== null && va >= 0 ? va : null, items: lista }, firma = JSON.stringify(m);
    if (firma === firmaCola || (!firmaCola && !lista.length)) return;
    firmaCola = firma;
    envia(m);
  }

  // La cola puede haber cambiado desde que se dibujó: manda el identificador, no el sitio.
  function saltaEnCola(sitio, id) {
    var q = leeAlmacenCola();
    if (!q || !texto(id)) return;
    function es(i) { var c = cancionDe(q.items[i]); return !!c && c.videoId === id; }
    var n = numero(sitio);
    if (n === null || !es(n)) n = q.items.findIndex(function (x, i) { return es(i); });
    if (n < 0 || n === q.selectedItemIndex) return;
    intenta(function () { almacen().dispatch({ type: 'SET_INDEX', payload: n }); });
  }

  // Marca las filas de las listas para que vestido.css dibuje su barra. La página reutiliza las filas.
  function marcaFilas() {
    var hay = puesto && Object.keys(descargas).length > 0;
    if ((!hay && !marcadas) || document.hidden) return;
    marcadas = hay;
    Array.prototype.forEach.call(document.querySelectorAll('ytmusic-responsive-list-item-renderer'), function (f) {
      var id = hay && intenta(function () { return f.data.playlistItemData.videoId; }, null), d = id && descargas[id];
      if (!d) { if (f.hasAttribute('croon-descarga')) f.removeAttribute('croon-descarga'); return; }
      if (f.getAttribute('croon-descarga') !== d.state) f.setAttribute('croon-descarga', d.state);
      f.setAttribute('croon-avance', Math.round(d.progress * 100) + '%');
    });
  }

  /* ---------- menús de la página ---------- */

  function menusAbiertos() {
    return intenta(function () {
      return Array.prototype.filter.call(document.querySelectorAll('ytmusic-popup-container tp-yt-iron-dropdown'), function (d) { return d.opened === true; });
    }, []);
  }
  function cierraMenus() { menusAbiertos().forEach(function (d) { llama(d, 'close'); }); }
  // El mismo botón que abre un menú lo cierra. De quién es el menú lo dice el botón al que está anclado.
  function alterna(duenno, abreMenu) {
    var suyo = menusAbiertos().some(function (d) { return intenta(function () { return !!d.positionTarget.closest(duenno); }, false); });
    cierraMenus();
    if (!suyo) abreMenu();
  }

  /* ---------- órdenes ---------- */

  function pulsa(sel) {
    var b = busca(sel);
    if (!b) return false;
    return intenta(function () { b.click(); return true; }, false);
  }

  function reproduce() {
    var este = ++intento;
    if (tiene(reproductor, 'playVideo')) llama(reproductor, 'playVideo');
    else if (video) return pruebaPlay(este);
    else { pulsa('ytmusic-player-bar #play-pause-button'); return; }
    // El reproductor no dice si el navegador rechazó la reproducción; se comprueba después.
    setTimeout(function () {
      if (este === intento && video && intenta(function () { return video.paused; }, false)) pruebaPlay(este);
    }, 1500);
  }

  function pruebaPlay(este) {
    intenta(function () {
      var p = video.play();
      if (p && p.then) {
        p.then(pronto, function (e) {
          if (este === intento && e && e.name === 'NotAllowedError') avisa(false, 'autoplay');
        });
      }
    });
  }

  function pausa() {
    intento++;
    if (tiene(reproductor, 'pauseVideo')) llama(reproductor, 'pauseVideo');
    else if (video) intenta(function () { video.pause(); });
  }

  // Convierte una ruta en el destino que entiende la navegación de la propia página, para no cortar la música.
  function destino(u) {
    var q = u.searchParams, p = u.pathname, m;
    if (p === '/search') return q.get('q') ? { searchEndpoint: { query: q.get('q') } } : null;
    if (p === '/watch') {
      if (!q.get('v') && !q.get('list')) return null;
      var w = {};
      if (q.get('v')) w.videoId = q.get('v');
      if (q.get('list')) w.playlistId = q.get('list');
      return { watchEndpoint: w };
    }
    if (p === '/playlist' && q.get('list')) return { browseEndpoint: { browseId: 'VL' + q.get('list').replace(/^VL/, '') } };
    if (p === '/') return { browseEndpoint: { browseId: 'FEmusic_home' } };
    if (p === '/explore') return { browseEndpoint: { browseId: 'FEmusic_explore' } };
    if (p === '/library/downloads') return { browseEndpoint: { browseId: 'FEmusic_offline' } };
    if (p === '/library') return { browseEndpoint: { browseId: 'FEmusic_library_landing' } };
    if ((m = /^\/(?:channel|browse)\/([\w-]+)$/.exec(p))) return { browseEndpoint: { browseId: m[1] } };
    return null;
  }

  function abre(ruta) {
    if (typeof ruta !== 'string' || ruta.length > 2000 || !/^\/(?!\/)/.test(ruta) || /[\\\x00-\x1f]/.test(ruta)) return;
    var u = intenta(function () { return new URL(ruta, ORIGEN); }, null);
    if (!u || u.origin !== ORIGEN) return;
    if (hayAnuncio() !== false && u.pathname === '/watch') return;   // cambiar de canción saltaría el anuncio
    var d = destino(u), app = d && busca('ytmusic-app');
    var antes = location.href;
    // Recargar corta lo que suena: nunca un anuncio, y la música solo si se ha pedido así.
    function carga(pedida) {
      if (hayAnuncio() !== false || (!pedida && suena())) return;
      intenta(function () { location.assign(u.pathname + u.search); });
    }
    if (!app) return carga(u.pathname === '/settings');  // la interfaz avisa de que se detiene la música
    intenta(function () {
      app.dispatchEvent(new CustomEvent('yt-navigate', { bubbles: true, composed: true, detail: { endpoint: d } }));
    });
    if (u.pathname === '/library/downloads') return;     // no existe como dirección: no se puede recargar
    setTimeout(function () {
      if (location.href === antes && location.pathname !== u.pathname) carga();
    }, 2500);
  }

  function orden(o) {
    if (!o || typeof o !== 'object') return;
    conecta();
    var n;
    switch (o.cmd) {
      case 'play': reproduce(); break;
      case 'pause':
        if (o.unlessAd && hayAnuncio() !== false) return;    // el temporizador espera a que termine
        pausa(); break;
      case 'toggle':
        if (intenta(function () { return video.paused; }, true)) reproduce(); else pausa();
        break;
      case 'next':
        if (hayAnuncio() !== false) return;
        if (tiene(reproductor, 'nextVideo')) llama(reproductor, 'nextVideo');
        else pulsa('ytmusic-player-bar .next-button') || pulsa(NUEVA + '.ytmusicPlayerControlsNextButton button');
        break;
      case 'prev':
        if (hayAnuncio() !== false) return;
        if (tiene(reproductor, 'previousVideo')) llama(reproductor, 'previousVideo');
        else pulsa('ytmusic-player-bar .previous-button') || pulsa(NUEVA + '.ytmusicPlayerControlsPreviousButton button');
        break;
      case 'seek':
        n = numero(o.position);
        if (n === null || hayAnuncio() !== false) return;
        n = Math.max(0, n);
        if (tiene(reproductor, 'seekTo')) intenta(function () { reproductor.seekTo(n, true); });
        else if (video) intenta(function () { video.currentTime = n; });
        break;
      case 'volume':
        n = numero(o.value);
        if (n === null) return;
        n = Math.round(Math.min(100, Math.max(0, n)));
        if (hayAnuncio() !== false) n = Math.max(1, n);    // un anuncio no se silencia
        // Bajar el volumen no quita el silencio; subirlo, sí.
        if (tiene(reproductor, 'setVolume')) {
          var sube = numero(llama(reproductor, 'getVolume'));
          sube = sube !== null && (n > sube || (n === 100 && sube >= 100));
          llama(reproductor, 'setVolume', n);
          if (sube && llama(reproductor, 'isMuted') === true) llama(reproductor, 'unMute');
        } else if (video) {
          intenta(function () { var antes = video.volume * 100; video.volume = n / 100; if (n > antes + 0.5) video.muted = false; });
        }
        break;
      case 'mute':
        if (typeof o.on !== 'boolean') return;
        if (o.on && hayAnuncio() !== false) return;        // un anuncio no se silencia; quitar el silencio, siempre
        if (tiene(reproductor, o.on ? 'mute' : 'unMute')) llama(reproductor, o.on ? 'mute' : 'unMute');
        else if (video) intenta(function () { video.muted = o.on; });
        break;
      case 'download': pideDescarga(o.on, o.id); break;
      case 'like':
        if (!pulsa('ytmusic-player-bar ytmusic-like-button-renderer #button-shape-like button')) {
          pulsa('ytmusic-player-bar ytmusic-like-button-renderer button[aria-pressed]') || pulsa(NUEVA + 'like-button-view-model button');
        }
        break;
      case 'dislike':
        if (hayAnuncio() !== false) return;      // puede pasar a la siguiente canción
        pulsa('ytmusic-player-bar ytmusic-like-button-renderer #button-shape-dislike button') || pulsa(NUEVA + 'dislike-button-view-model button');
        break;
      case 'menu':
        // Vestida, el botón de la página no se ve: se pone encima del de Croon para que el menú salga ahí.
        n = numero(o.at);
        if (n !== null) intenta(function () { document.documentElement.setAttribute('croon-menu', (n * 100).toFixed(2) + 'vw'); });
        alterna('ytmusic-player-bar, ytmusic-miniplayer', function () { pulsa('ytmusic-player-bar ytmusic-menu-renderer button') || pulsa(NUEVA + '.ytMusicMiniPlayerMenuButton button'); });
        break;
      case 'closeMenu': cierraMenus(); break;
      case 'expand':
        pulsa('ytmusic-player-bar .toggle-player-page-button button') || pulsa('ytmusic-player-bar .toggle-player-page-button') || pulsa(NUEVA);
        break;
      case 'account':
        alterna('ytmusic-nav-bar', function () {
          if (leeSesion() === false && pulsa('ytmusic-nav-bar a.sign-in-link')) return;
          pulsa('ytmusic-nav-bar ytmusic-settings-button button') || pulsa('ytmusic-nav-bar ytmusic-settings-button tp-yt-paper-icon-button') ||
          pulsa('ytmusic-nav-bar ytmusic-settings-button img') || pulsa('ytmusic-nav-bar #menu-button button');
        });
        break;
      case 'dress': viste(o); break;
      case 'colors': colorea(o); break;
      case 'songs': quiereCancion = o.on === true; probado = null; intenta(ajustaCancion); break;
      case 'shuffle': pulsa('ytmusic-player-bar .shuffle') || pulsa(NUEVA + '.ytmusicPlayerControlsShuffleButton button'); break;
      case 'repeat': pulsa('ytmusic-player-bar .repeat') || pulsa(NUEVA + '.ytmusicPlayerControlsRepeatButton button'); break;
      case 'open': abre(o.path); break;
      case 'jump':
        if (hayAnuncio() !== false) return;
        saltaEnCola(o.index, o.id);
        break;
    }
  }

  intenta(function () {
    Object.defineProperty(window, '__croon', {
      value: Object.freeze({ cmd: function (o) { intenta(function () { orden(o); }); pronto(); } })
    });
  });

  /* ---------- arranque ---------- */

  intenta(function () {
    window.addEventListener('keydown', function (e) {
      if (!e.isTrusted || !e.ctrlKey || e.altKey || e.shiftKey || e.code !== 'KeyK') return;
      e.preventDefault(); envia({ type: 'search' });
    }, true);
  });
  intenta(function () { navigation.addEventListener('currententrychange', pronto); });
  intenta(function () { document.addEventListener('DOMContentLoaded', pronto); });
  setInterval(function () { intenta(late); }, 1000);
  envia({ type: 'hello' });      // Rust responde con el aspecto antes de que la página se dibuje
  pronto();
})();
