/* Interfaz de Croon. Habla con Rust por window.ipc y window.croon.receive (contrato en docs/especificacion.md).
   Todo texto que viene de fuera entra con textContent, nunca como HTML. */
(() => {
  'use strict';

  const $ = id => document.getElementById(id);
  const app = $('app'), rio = $('rio'), versos = $('versos'), linea = $('linea'), pantalla = $('pantalla');
  const PASO = 5;
  // Los textos salen de idiomas.js: aquí solo hay claves. di('clave', {datos}) da el del idioma puesto.
  const di = Idiomas.t;
  const CALIDADES = { 141: ['alta', 'AAC'], 774: ['alta', 'Opus'], 140: ['normal', 'AAC'], 251: ['normal', 'Opus'],
    139: ['baja', 'AAC'], 599: ['baja', 'AAC'], 249: ['baja', 'Opus'], 250: ['baja', 'Opus'], 600: ['baja', 'Opus'] };
  const COMO = ['active', 'waiting', 'paused', 'failed', 'done'];
  const BAJAS = ['none', 'unavailable', 'waiting', 'active', 'paused', 'failed', 'done'];
  const ACCIONES = ['toggle', 'next', 'prev', 'volumeUp', 'volumeDown', 'like'];
  const FALLOS = ['inUse', 'invalid', 'repeated', 'altGr'];
  const NO_ACTUALIZA = ['network', 'notGenuine', 'disk', 'installer'];
  const ORDENES = ['recent', 'month', 'ever'];
  const MINUTOS = [15, 30, 45, 60, 90];
  const COLORES = ['fondo', 'hondo', 'relieve', 'texto', 'suave', 'tinta', 'realce', 'barra', 'estudio', 'video', 'vivo', 'cover', 'remix', 'neutro'];
  const quieto = matchMedia('(prefers-reduced-motion: reduce)');

  let estado = null, plan = 'unknown', puente = null, letra = null, historial = null, ajustes = null, fallosTeclas = {}, bajadas = null, atento = false, ocupado = 0, mini = false, soloYouTube = false, version = '', nueva = { kind: 'off' };
  let cola = { current: null, items: [] }, colaAbierta = false, colaArriba = false, colaPintada = null;
  let vista = 'oficial', lento = false;
  let reloj = { pos: 0, t: 0 }, saltoHasta = 0, saltoA = 0, volumenHasta = 0;
  let nodos = [], activa = -1, cuadro = 0, tic = 0, zonaEnviada = '', ultimaRueda = 0, arrastre = null;
  let oyendo = null, ajustesDom = null, dudaDesde = 0;
  // Lo que se pide del historial y lo que responde a la lista que hay a la vista.
  let pedido = { q: '', order: 'recent' }, mostrado = pedido, historialDom = null, buscaPend = 0;
  let ultima = null, retomando = 0, sueno = { kind: 'off' }, suenoTic = 0;
  let temas = [], temasTexto = '', temaPuesto = null, temaElegido = '', temaHasta = 0;
  let idiomaPuesto = 'en', idiomaElegido = '', idiomaHasta = 0;

  /* ---------- utilidades ---------- */

  function envia(m) { try { window.ipc.postMessage(JSON.stringify(m)); } catch (e) { /* sin Rust */ } }
  const ahora = () => performance.now();
  const num = (v, min, max) => typeof v === 'number' && Number.isFinite(v) ? Math.min(max, Math.max(min, v)) : null;
  const txt = (v, max = 500) => typeof v === 'string' ? v.slice(0, max).trim() : '';
  const bool = v => typeof v === 'boolean' ? v : null;
  const esObjeto = v => !!v && typeof v === 'object' && !Array.isArray(v);
  const idValido = v => typeof v === 'string' && /^[\w-]{5,40}$/.test(v) ? v : null;
  function urlArte(v) {
    if (typeof v !== 'string' || v.length > 2000) return '';
    try { const u = new URL(v); return u.protocol === 'https:' ? u.href : ''; } catch (e) { return ''; }
  }
  function pon(e, t) { if (e.textContent !== t) e.textContent = t; }
  function el(tipo, clase, t) {
    const e = document.createElement(tipo);
    if (clase) e.className = clase;
    if (t != null) e.textContent = t;
    if (tipo === 'button') e.type = 'button';
    return e;
  }
  function hora(s) {
    s = Math.max(0, Math.floor(s));
    const h = Math.floor(s / 3600), m = Math.floor(s % 3600 / 60), x = String(s % 60).padStart(2, '0');
    return h ? h + ':' + String(m).padStart(2, '0') + ':' + x : m + ':' + x;
  }

  /* ---------- tipo de versión ---------- */

  const VIVO = /\b(en vivo|en directo|unplugged)\b|\blive\b(?=\s*($|[\d,\/|]|(at|in|from|on|session|sessions|version|acoustic|performance|video|recording|concert|show|tour|edit)\b))/i;
  const REMIX = /\b(remix|rmx)\b/i, COVER = /\bcover\b|\bversión de\b/i, VIDEO = /\b(official|oficial|music|lyric)\b.*\bvideo\b|\bv[ií]deo(clip)?\b/i;

  // Solo cuentan las marcas entre paréntesis o corchetes, o tras un guion separado.
  function marcas(titulo) {
    const trozos = [];
    titulo.replace(/[(\[]([^()\[\]]*)[)\]]/g, (_, t) => { trozos.push(t); return ''; });
    const cola = titulo.replace(/[(\[][^()\[\]]*[)\]]/g, '').split(/ [-–—] /).slice(1);
    // Tras un guion puede venir el título entero («Grupo - Live Forever»): ahí la marca ha de abrir o cerrar.
    cola.forEach(t => { if (/^(live|en vivo|en directo|unplugged)\b|(remix|cover|en vivo|en directo|unplugged)\s*$/i.test(t.trim())) trozos.push(t); });
    return trozos;
  }
  function tipoDe(e) {
    const m = marcas(e.title);
    if (m.some(t => REMIX.test(t))) return 'remix';
    if (m.some(t => COVER.test(t))) return 'cover';
    if (m.some(t => VIVO.test(t))) return 'vivo';
    if (e.isVideo === true || m.some(t => VIDEO.test(t))) return 'video';
    return null;
  }
  function tituloBase(t) {
    const marca = s => REMIX.test(s) || COVER.test(s) || VIVO.test(s) || VIDEO.test(s);
    let b = t.replace(/\s*[(\[]([^()\[\]]*)[)\]]/g, (todo, s) => marca(s) ? '' : todo);
    b = b.replace(/ [-–—] ([^-–—]*)$/, (todo, s) => marcas('x - ' + s).length ? '' : todo).trim();
    return b || t;
  }

  /* ---------- modo ---------- */

  const sinSesion = () => plan === 'signedOut' || (!!estado && estado.signedIn === false);
  function modo() {
    if (puente && !puente.ok && puente.reason !== 'autoplay') return 'fallo';
    if (!estado) return 'abriendo';
    if (estado.ad) return 'anuncio';
    if (!estado.videoId) return sinSesion() ? 'sinsesion' : 'nada';
    if (estado.ad === null) return 'duda';
    return 'cancion';
  }
  // Si no se sabe si hay un anuncio, se actúa como si lo hubiera.
  const puedeHaberAnuncio = () => !!estado && estado.ad !== false;
  // Apagada mientras no se encienda: ni franja, ni búsqueda, ni tramos en la línea de tiempo.
  const quiereLetra = () => !!ajustes && ajustes.lyrics === true;
  const conLetra = () => quiereLetra() && letra && estado && letra.videoId === estado.videoId ? letra : null;
  // La canción de la última vez, mientras no haya otra en el reproductor.
  const porRetomar = () => ultima && !(estado && estado.videoId) && !puedeHaberAnuncio() && modo() !== 'fallo' ? ultima : null;
  const puedeSaltar = () => modo() === 'cancion' && estado.duration > 0;

  function posicion() {
    if (!estado) return 0;
    if (!estado.playing || estado.ad || modo() === 'fallo') return reloj.pos;
    // Sin noticias del puente la posición no se inventa más de cuatro segundos.
    const p = reloj.pos + Math.min(4, (ahora() - reloj.t) / 1000);
    return estado.duration > 0 ? Math.min(p, estado.duration) : p;
  }

  /* ---------- mensajes de Rust ---------- */

  const recibe = {
    state(m) {
      const n = {
        videoId: idValido(m.videoId), title: txt(m.title), artist: txt(m.artist), album: txt(m.album), artUrl: urlArte(m.artUrl),
        duration: num(m.duration, 0, 1e6) || 0, position: num(m.position, 0, 1e6) || 0, playing: m.playing === true,
        volume: num(m.volume, 0, 100), muted: m.muted === true, liked: bool(m.liked), disliked: bool(m.disliked), expanded: m.expanded === true, repeat: ['off', 'all', 'one'].includes(m.repeat) ? m.repeat : null, shuffle: bool(m.shuffle), ad: bool(m.ad),
        itag: Number.isInteger(m.itag) ? m.itag : null, bitrate: num(m.bitrate, 1, 1e4), signedIn: bool(m.signedIn), isVideo: bool(m.isVideo),
        download: esObjeto(m.download) && BAJAS.includes(m.download.state) ? { state: m.download.state, progress: num(m.download.progress, 0, 1) || 0, inList: m.download.inList === true } : null
      };
      const antes = estado, previa = posicion(), t = ahora();
      const misma = !!antes && antes.videoId === n.videoId;
      const enSalto = misma && t < saltoHasta && Math.abs(n.position - saltoA) > 2;
      estado = n;
      if (n.videoId) { ultima = null; clearTimeout(retomando); retomando = 0; }
      if (enSalto) { /* aún llega la posición de antes del salto */ }
      else if (misma && antes.playing && n.playing && Math.abs(previa - n.position) < 0.35) {
        reloj = { pos: previa + (n.position - previa) * 0.2, t };        // corrige sin tirones
      } else reloj = { pos: n.position, t };
      if (!misma) {
        saltoHasta = 0; arrastre = null;
        if (vista === 'historial') pideHistorial();
      }
      pinta();
      if (!misma || antes.duration !== n.duration) montaLetra();
      else if (vista === 'letra' && ['title', 'artist', 'album', 'artUrl'].some(c => antes[c] !== n[c])) { montaPantallaLetra(); sigueLetra(true); }
    },
    loading() { estado = null; saltoHasta = 0; arrastre = null; reloj = { pos: 0, t: ahora() }; montaLetra(); pinta(); },
    busy() { clearTimeout(ocupado); ocupado = setTimeout(() => { ocupado = 0; pinta(); }, 5000); pinta(); },
    mini(m) {
      if (typeof m.on !== 'boolean') return;
      const cambia = m.on !== mini;
      colaAbierta = m.on && m.queue === true; colaArriba = m.up === true;
      if (!cambia) { pinta(); return; }
      mini = m.on; app.classList.toggle('chico', mini);
      pintaMini(); pinta(); mide(); dibuja(); aparece();
    },
    queue(m) {
      if (!Array.isArray(m.items)) return;
      cola = { current: Number.isInteger(m.current) ? m.current : null, items: m.items.filter(esObjeto).slice(0, 200).map(i => ({
        index: Number.isInteger(i.index) && i.index >= 0 ? i.index : null, id: idValido(i.id), title: txt(i.title), artist: txt(i.artist), length: txt(i.length, 12), artUrl: urlArte(i.artUrl)
      })).filter(i => i.id && i.index !== null) };
      montaCola();
    },
    search() { if (mini) alternaMini(); $('q').focus(); $('q').select(); },
    showDownloads() { if (mini) alternaMini(); ve('descargas'); const b = $('ver-descargas'); if (b) b.focus({ preventScroll: true }); },
    downloads(m) {
      if (!Array.isArray(m.items)) return;
      bajadas = { total: num(m.total, 0, 1e6) || 0, done: num(m.done, 0, 1e6) || 0, failed: num(m.failed, 0, 1e6) || 0, progress: num(m.progress, 0, 1) || 0,
        items: m.items.filter(esObjeto).slice(0, 300).filter(i => COMO.includes(i.state)).map(i => ({ title: txt(i.title), artist: txt(i.artist), state: i.state, progress: num(i.progress, 0, 1) || 0 })) };
      pintaDescargas();
      if (vista === 'descargas') montaDescargas();
    },
    last(m) {
      const i = esObjeto(m.item) ? m.item : null, id = i && idValido(i.videoId);
      if (m.item !== null && !id) return;
      ultima = id ? { title: txt(i.title), artist: txt(i.artist), artUrl: urlArte(i.artUrl), position: num(i.position, 0, 1e6) || 0 } : null;
      clearTimeout(retomando); retomando = 0;
      pinta();
    },
    sleep(m) {
      const s = num(m.seconds, 0, 86400);
      if (!['off', 'time', 'song'].includes(m.kind) || (m.kind === 'time' && s === null)) return;
      if (m.kind !== 'time') sueno = { kind: m.kind };
      else {
        // Rust dice lo que falta, no lo que se eligió: se sabe cuando la cuenta empieza.
        const hasta = ahora() + s * 1000, sigue = sueno.kind === 'time' && Math.abs(sueno.hasta - hasta) < 5000;
        sueno = { kind: 'time', hasta, minutos: sigue ? sueno.minutos : MINUTOS.find(n => Math.abs(n * 60 - s) < 3) || 0 };
      }
      pintaSueno();
    },
    plan(m) {
      if (!['premium', 'free', 'unknown', 'signedOut'].includes(m.plan)) return;
      plan = m.plan; pinta();
    },
    bridge(m) {
      if (typeof m.ok !== 'boolean') return;
      const p = posicion();
      puente = { ok: m.ok, reason: txt(m.reason, 60), fuera: m.away === true };
      reloj = { pos: p, t: ahora() };
      pinta();
    },
    lyrics(m) {
      if (!estado || !estado.videoId || m.videoId !== estado.videoId) return;
      if (!['synced', 'plain', 'none', 'error'].includes(m.kind)) return;
      let kind = m.kind, lines = [];
      const text = typeof m.text === 'string' ? m.text.slice(0, 60000) : '';
      if (kind === 'synced') {
        lines = (Array.isArray(m.lines) ? m.lines : [])
          .filter(l => Array.isArray(l) && num(l[0], 0, 1e6) !== null && typeof l[1] === 'string')
          .slice(0, 3000).map(l => [Math.max(0, l[0]), l[1].slice(0, 400).trim()]).sort((a, b) => a[0] - b[0]);
        if (!lines.some(l => l[1])) kind = text.trim() ? 'plain' : 'none';
      }
      if (kind === 'plain' && !text.trim()) kind = 'none';
      letra = { videoId: m.videoId, kind, lines, text };
      montaLetra(); pinta();
    },
    history(m) {
      if (!Array.isArray(m.items)) return;
      const q = m.q == null ? '' : m.q, order = m.order == null ? 'recent' : m.order;
      if (q !== pedido.q || order !== pedido.order) return;      // respuesta a algo que ya no se pide
      mostrado = { q, order };
      historial = m.items.filter(esObjeto).slice(0, 1000).map(i => ({
        videoId: idValido(i.videoId), title: txt(i.title), artist: txt(i.artist), artUrl: urlArte(i.artUrl), playedAt: num(i.playedAt, 0, 1e14), plays: Number.isInteger(i.plays) ? num(i.plays, 1, 1e9) : null
      })).filter(i => i.videoId);
      if (vista === 'historial') pintaHistorial();
      actualizaAjustes();
    },
    update(m) {
      if (!['off', 'idle', 'checking', 'current', 'available', 'downloading', 'closing', 'failed'].includes(m.kind)) return;
      nueva = { kind: m.kind, version: /^\d[\d.]{0,20}$/.test(m.version) ? m.version : '', size: num(m.size, 1, 1e9) || 0, progress: num(m.progress, 0, 1) || 0,
        reason: NO_ACTUALIZA.includes(m.reason) ? m.reason : 'network' };
      pintaNueva(); montaNueva();
    },
    settings(m) {
      if (!esObjeto(m.settings)) return;
      const antes = quiereLetra();
      version = /^\d[\w.-]{0,20}$/.test(m.version) ? m.version : '';
      ajustes = JSON.parse(JSON.stringify(m.settings));
      if (!esObjeto(ajustes.hotkeys)) ajustes.hotkeys = {};
      // Al pasar deprisa de un tema a otro, la respuesta al anterior llega tarde.
      if (ahora() < temaHasta) ajustes.theme = temaElegido;
      if (ahora() < idiomaHasta) ajustes.language = idiomaElegido;
      leeTemas(m.themes); ponTema();
      fallosTeclas = {};
      if (Array.isArray(m.hotkeyErrors)) m.hotkeyErrors.filter(esObjeto).forEach(f => {
        if (typeof f.action === 'string' && FALLOS.includes(f.reason)) fallosTeclas[f.action] = f.reason;
      });
      ponIdioma(ajustes.language);
      if (quiereLetra() !== antes) montaLetra();
      actualizaAjustes(); pinta();
    }
  };

  window.croon = Object.freeze({
    receive(m) {
      try {
        if (typeof m === 'string') m = JSON.parse(m);
        if (esObjeto(m) && typeof m.type === 'string' && Object.hasOwn(recibe, m.type)) recibe[m.type](m);
      } catch (e) { /* mal formado: se ignora */ }
    }
  });

  /* ---------- órdenes ---------- */

  function manda(cmd, extra) {
    if (['next', 'prev', 'seek', 'jump'].includes(cmd) && modo() !== 'cancion') return;
    envia(Object.assign({ type: 'cmd', cmd }, extra));
  }
  // Un anuncio no se silencia; quitar el silencio, siempre.
  const puedeSilenciar = () => !!estado && modo() !== 'fallo' && (estado.muted || !puedeHaberAnuncio());
  function silencia() { if (puedeSilenciar()) manda('mute', { on: !estado.muted }); }
  function reproduce() {
    if (!porRetomar()) return manda('toggle');
    if (retomando) return;
    retomando = setTimeout(() => { retomando = 0; pinta(); }, 8000);
    envia({ type: 'resume' }); pinta();
  }
  function salta(s) {
    if (!puedeSaltar()) return;
    s = Math.min(Math.max(0, s), Math.max(0, estado.duration - 0.5));
    reloj = { pos: s, t: ahora() }; saltoA = s; saltoHasta = ahora() + 1200;
    manda('seek', { position: Math.round(s * 100) / 100 });
    avanza();
  }
  function buscaEn(q) {
    q = q.trim();
    if (!q) return;
    manda('open', { path: '/search?q=' + encodeURIComponent(q) });
    ve('oficial');
  }

  /* ---------- pintar ---------- */

  function pinta() {
    const m = modo(), e = estado, hay = !!e && !!e.videoId, conectado = navigator.onLine !== false;
    const tipo = hay ? tipoDe(e) : null, vieja = porRetomar();
    document.body.dataset.color = m === 'anuncio' || m === 'fallo' ? 'neutro' : tipo || 'estudio';

    pon($('cuenta'), di('cuenta.' + (!conectado ? 'sinConexion' : plan === 'premium' ? 'premium' : sinSesion() ? 'entrar'
      : plan === 'free' ? 'gratuita' : m === 'abriendo' ? 'abriendo' : 'sinConfirmar')));
    // El menú de la cuenta es el de la propia página, que lo abre arriba a la derecha.
    const cuenta = $('cuenta'); cuenta.disabled = !e || m === 'fallo' || !conectado;
    cuenta.title = cuenta.disabled ? '' : di(sinSesion() ? 'cuenta.entrarEn' : 'cuenta.menu');

    // Lo que suena
    pon($('titulo'), hay || vieja ? (hay ? e : vieja).title || di('suena.sinTitulo')
      : di('suena.' + (m === 'abriendo' ? 'unMomento' : m === 'sinsesion' ? 'sinSesion' : m === 'fallo' ? 'sinDatos' : 'nada')));
    pon($('artista'), hay ? [e.artist, e.album].filter(Boolean).join(', ') : vieja ? vieja.artist : '');
    $('titulo').title = hay ? e.title : vieja ? vieja.title : ''; $('artista').title = $('artista').textContent;
    $('tipo').hidden = !tipo; pon($('tipo'), tipo ? di('tipo.' + tipo) : '');
    const cal = hay && !e.ad && Object.hasOwn(CALIDADES, e.itag) ? CALIDADES[e.itag] : null;
    $('calidad').hidden = !cal; pon($('calidad'), !cal ? '' : e.bitrate ? di('calidad.conCifra', { calidad: di('calidad.' + cal[0]), kbps: String(Math.round(e.bitrate)) }) : di('calidad.' + cal[0]));
    $('calidad').title = cal ? di('calidad.detalle', { codec: cal[1], itag: String(e.itag) }) + (e.bitrate ? ' ' + di('calidad.media') : '') : '';
    const arte = $('arte'), img = $('arte-img'), url = hay ? e.artUrl : vieja ? vieja.artUrl : '';
    if ((img.getAttribute('src') || '') !== url) {
      arte.classList.remove('con-imagen'); img.hidden = true;
      if (url) img.src = url; else img.removeAttribute('src');
    }

    // Croon
    const mando = m === 'cancion', l = conLetra();
    document.querySelectorAll('#mandos [data-orden]').forEach(b => {
      const o = b.dataset.orden;
      b.disabled = o === 'toggle' ? !(mando || m === 'anuncio' || m === 'duda' || (vieja && !retomando && conectado)) : !mando;
    });
    const suena = !!e && e.playing && m !== 'fallo' && !vieja;
    const nombre = suena ? di('mando.pausar') : vieja && retomando ? di('mando.abriendo') : vieja && vieja.position >= 1 ? di('mando.reproducirDesde', { pos: hora(vieja.position) }) : di('mando.reproducir');
    $('u-play').setAttribute('href', suena ? '#i-pausa' : '#i-play');
    $('b-play').setAttribute('aria-label', nombre); $('b-play').title = nombre;
    const gusta = document.querySelector('[data-orden=like]');
    if (hay && e.liked !== null) gusta.setAttribute('aria-pressed', String(e.liked)); else gusta.removeAttribute('aria-pressed');
    pintaBaja(hay && mando ? e.download : null);
    const noGusta = document.querySelector('[data-orden=dislike]'), abre = document.querySelector('[data-orden=expand]');
    if (hay && e.disliked !== null) noGusta.setAttribute('aria-pressed', String(e.disliked)); else noGusta.removeAttribute('aria-pressed');
    abre.setAttribute('aria-pressed', String(!!e && e.expanded && vista === 'oficial'));
    const repite = document.querySelector('[data-orden=repeat]'), r = e ? e.repeat : null;
    const nombreRepite = di(r ? 'mando.repite.' + r : 'mando.repite');
    repite.setAttribute('aria-label', nombreRepite); repite.title = nombreRepite;
    if (r) repite.setAttribute('aria-pressed', String(r !== 'off')); else repite.removeAttribute('aria-pressed');
    $('u-repite').setAttribute('href', r === 'one' ? '#i-repite-una' : '#i-repite');
    const mezcla = document.querySelector('[data-orden=shuffle]');
    if (e && e.shuffle !== null) mezcla.setAttribute('aria-pressed', String(e.shuffle)); else mezcla.removeAttribute('aria-pressed');
    const vol = $('volumen');
    vol.disabled = !e || m === 'fallo' || e.volume === null;
    if (e && e.volume !== null && ahora() > volumenHasta) vol.value = e.volume;
    const mudo = !!e && e.muted, bMudo = $('b-mudo'), nombreMudo = di(mudo ? 'mando.conSonido' : 'mando.silenciar');
    $('u-vol').setAttribute('href', mudo ? '#i-mudo' : e && e.volume === 0 ? '#i-sin-volumen' : '#i-volumen');
    bMudo.disabled = !puedeSilenciar(); bMudo.setAttribute('aria-pressed', String(mudo));
    bMudo.setAttribute('aria-label', nombreMudo); bMudo.title = !mudo && puedeHaberAnuncio() ? di('mando.anuncioSuena') : di('mando.conTecla', { nombre: nombreMudo, tecla: 'M' });

    let aviso = '', leer = false;
    if (m !== 'duda') dudaDesde = 0;
    else if (!dudaDesde) { dudaDesde = ahora(); setTimeout(pinta, 2100); }
    if (ocupado) aviso = 'aviso.ocupado';
    else if (m === 'fallo') aviso = 'puente.' + puente.reason;
    else if (puente && !puente.ok) aviso = 'puente.autoplay';
    else if (m === 'anuncio') aviso = 'aviso.anuncio';
    else if (m === 'duda') aviso = 'aviso.duda';
    else if (!conectado && !suena) aviso = 'aviso.sinConexion';
    else if (vieja && m !== 'sinsesion') aviso = retomando ? 'mando.abriendo' : 'aviso.retomar';
    else if (m === 'abriendo') aviso = lento ? 'aviso.tarda' : 'pagina.abriendo';
    else if (m === 'sinsesion') aviso = 'aviso.entrar';
    else if (m === 'nada') aviso = 'aviso.elige';
    else if (!l) aviso = 'letra.buscando';
    else if (l.kind === 'none') aviso = 'letra.noHay';
    else if (l.kind === 'error') aviso = 'letra.error';
    else if (l.kind === 'plain') { aviso = 'letra.sinTiempos'; leer = vista !== 'letra'; }
    // El motivo de un fallo es un código de Rust o del puente; el que no se conozca tiene su propio aviso.
    if (aviso) aviso = di(aviso, null, di('puente.otro'));
    pon($('aviso'), aviso);
    $('leer').hidden = !leer;
    $('reintentar').hidden = m !== 'fallo'; pon($('reintentar'), di(puente && puente.fuera ? 'aviso.volver' : 'aviso.reintentar'));
    versos.classList.toggle('fuera', !!aviso);
    rio.classList.toggle('fluye', !aviso);
    // Sin letra, la franja solo sale para avisar de algo que hay que saber.
    const importa = m === 'fallo' || m === 'anuncio' || m === 'sinsesion' || (!!puente && !puente.ok) || (!conectado && !suena)
      || (m === 'abriendo' && lento) || (m === 'duda' && ahora() - dudaDesde > 2000);
    const franja = quiereLetra() || (importa && !(mini && oculta())), cambia = rio.hidden === franja;
    rio.hidden = !franja;
    const bLetra = $('b-letra'), nombreLetra = di(quiereLetra() ? 'letra.quitar' : 'letra.mostrar');
    bLetra.disabled = !ajustes; bLetra.setAttribute('aria-pressed', String(quiereLetra()));
    bLetra.setAttribute('aria-label', nombreLetra); bLetra.title = nombreLetra;
    if (cambia && franja) mide();
    $('b-fija').disabled = !ajustes; $('b-fija').setAttribute('aria-pressed', String(!ajustes || ajustes.pin !== false));

    pon($('hueco'), !conectado ? di('pagina.sinConexion') : m === 'abriendo' ? di('pagina.abriendo') : '');

    // Durante un anuncio la página enseña su propio reproductor: el de Croon se aparta para que no haya
    // dos. Si por un momento no se sabe, se queda como estaba.
    if (!estado || estado.ad === false || mini) soloYouTube = false;
    else if (estado.ad === true) soloYouTube = !estado.dressed && !!puente && puente.ok;
    $('croon').hidden = soloYouTube;

    linea.setAttribute('aria-disabled', String(!puedeSaltar()));
    pintaVista(); pintaSueno(); avanza(); marcha();
  }

  // La página oficial solo deja su sitio con Premium confirmado, sin anuncio y con el puente en marcha.
  const oculta = () => (mini || vista !== 'oficial') && plan === 'premium' && !!estado && !puedeHaberAnuncio() && modo() !== 'fallo' && !!puente && puente.ok;

  function pintaVista() {
    document.querySelectorAll('#nav button').forEach(b => {
      if (b.dataset.ir === vista) b.setAttribute('aria-current', 'page'); else b.removeAttribute('aria-current');
    });
    const abierta = vista !== 'oficial' && !mini, sola = oculta();
    $('centro').className = abierta ? (sola ? 'sola' : 'junto') : '';
    pantalla.hidden = !abierta;
    // Con la página delante la cola la enseña ella: dos no caben.
    const conCola = mini && colaAbierta && sola, bCola = $('b-cola'), nombreCola = di(conCola ? 'cola.quitar' : 'cola.ver');
    app.classList.toggle('con-cola', conCola); app.classList.toggle('arriba', conCola && colaArriba);
    $('cola').hidden = !conCola;
    bCola.disabled = modo() !== 'cancion' && !conCola; bCola.setAttribute('aria-expanded', String(conCola));
    bCola.setAttribute('aria-label', nombreCola); bCola.title = nombreCola;
    montaCola();
    // Lo que depende del anuncio dentro de las pantallas
    const anuncio = puedeHaberAnuncio();
    app.querySelectorAll('[data-sin-anuncio]').forEach(x => { x.disabled = anuncio; });
    zona(false);
  }

  function zona(forzar) {
    const visible = !oculta(), c = $('centro').getBoundingClientRect();
    const r = visible ? $('oficial').getBoundingClientRect() : c;
    const x = Math.ceil(Math.max(r.left, c.left)), y = Math.ceil(Math.max(r.top, c.top));
    const w = Math.max(0, Math.floor(Math.min(r.right, innerWidth)) - x), h = Math.max(0, Math.floor(Math.min(r.bottom, c.bottom)) - y);
    const clave = [x, y, w, h, visible].join();
    if (!forzar && clave === zonaEnviada) return;
    zonaEnviada = clave;
    envia({ type: 'layout', x, y, w, h, visible });
  }

  /* ---------- la franja ---------- */

  function montaLetra() {
    const l = conLetra(), lineas = l && l.kind === 'synced' ? l.lines : [];
    versos.textContent = ''; nodos = []; activa = -1;
    lineas.forEach(([t, s]) => {
      let li = null;
      if (s) {
        const b = el('button', '', s);
        b.tabIndex = -1; b.addEventListener('click', () => salta(t));
        li = el('li'); li.append(b); versos.append(li);
      }
      nodos.push({ t, li, x: 0, w: 0 });
    });
    mide();
    if (vista === 'letra') montaPantallaLetra();
    dibuja(); avanza(); marcha();
  }
  function mide() {
    versos.classList.add('midiendo');
    const anchos = nodos.map(n => n.li ? n.li.offsetWidth : 60);
    let x = 0;
    nodos.forEach((n, i) => { n.x = x; n.w = anchos[i]; if (n.li) n.li.style.left = x + 'px'; x += anchos[i] + 48; });
    versos.classList.remove('midiendo');
  }
  function lineaEn(s) {
    let a = 0, b = nodos.length;
    while (a < b) { const c = (a + b) >> 1; if (nodos[c].t <= s) a = c + 1; else b = c; }
    return a - 1;
  }
  // Cada línea toca la marca justo cuando empieza; entre dos líneas el río avanza a ritmo constante.
  function corriente(s, i) {
    if (i < 0) { const n = nodos[0]; return seMueve() ? -Math.min(260, n.t * 50) * (1 - s / Math.max(n.t, 0.01)) : 0; }
    const n = nodos[i], sig = nodos[i + 1];
    if (!seMueve()) return n.x;
    const fin = sig ? sig.t : Math.max(estado.duration, n.t + 1), hasta = sig ? sig.x : n.x + n.w;
    return n.x + (hasta - n.x) * Math.min(1, (s - n.t) / Math.max(0.01, fin - n.t));
  }
  const seMueve = () => !quieto.matches;

  function avanza() {
    const m = modo(), s = arrastre !== null ? arrastre : posicion(), d = estado ? estado.duration : 0;
    const t = m === 'anuncio' ? di('tiempo.anuncio') : m === 'cancion' ? (d ? hora(s) + ' / ' + hora(d) : hora(s)) : porRetomar() ? di('tiempo.desde', { pos: hora(ultima.position) }) : '';
    pon($('tiempo'), t);
    const f = m === 'cancion' && d ? Math.min(1, s / d) : 0;
    const p = f.toFixed(4);
    linea.classList.toggle('viva', m === 'cancion' && d > 0);
    if (linea.dataset.p !== p) {
      linea.dataset.p = p;
      linea.style.setProperty('--p', (f * 100).toFixed(2) + '%');
    }
    const seg = String(Math.floor(f ? s : 0));
    if (linea.getAttribute('aria-valuenow') !== seg || linea.dataset.d !== String(d)) {
      linea.dataset.d = String(d);
      linea.setAttribute('aria-valuemax', String(Math.floor(d))); linea.setAttribute('aria-valuenow', seg);
      linea.setAttribute('aria-valuetext', m === 'cancion' && d ? di('tiempo.de', { pos: hora(s), total: hora(d) }) : di(m === 'anuncio' ? 'tiempo.anuncio' : 'tiempo.sinCancion'));
    }
    if (!nodos.length || m !== 'cancion') return;
    const i = lineaEn(s);
    if (!versos.classList.contains('fuera')) versos.style.transform = 'translate3d(' + (rio.clientWidth * 0.28 - corriente(s, i)).toFixed(1) + 'px,0,0)';
    if (i !== activa) {
      if (nodos[activa] && nodos[activa].li) nodos[activa].li.classList.remove('va');
      if (nodos[i] && nodos[i].li) nodos[i].li.classList.add('va');
      activa = i; sigueLetra(false);
    }
  }

  // Cuadros solo si algo se mueve; si no, medio segundo basta para el tiempo. En pausa u oculta, nada.
  function marcha() {
    const vivo = !document.hidden && modo() === 'cancion' && estado.playing;
    const fluido = vivo && !versos.classList.contains('fuera') && nodos.length > 0 && seMueve();
    if (fluido && !cuadro) cuadro = requestAnimationFrame(paso);
    if (!fluido && cuadro) { cancelAnimationFrame(cuadro); cuadro = 0; }
    if (vivo && !fluido && !tic) tic = setInterval(avanza, 500);
    if ((!vivo || fluido) && tic) { clearInterval(tic); tic = 0; }
  }
  function paso() { cuadro = requestAnimationFrame(paso); avanza(); }

  // La línea de tiempo es una voz: se ensancha donde la letra se canta y se afina donde no hay texto.
  function tramos() {
    const d = estado ? estado.duration : 0;
    if (!d || !nodos.length || modo() === 'fallo') return null;
    const ns = nodos.filter(n => n.t < d), saltos = ns.slice(1).map((n, i) => n.t - ns[i].t).sort((a, b) => a - b);
    const medio = saltos.length ? saltos[saltos.length >> 1] : 5;
    return ns.filter(n => n.li).map(n => {
      const sig = ns[ns.indexOf(n) + 1];
      return [n.t / d, Math.min(1, (sig ? sig.t : n.t + medio) / d), n.li.textContent.length];
    });
  }
  // Medio grosor de la voz en cada píxel, de 0 a 1: más ancha cuanto más texto se canta por segundo.
  // Tres medias móviles seguidas dejan una curva sin picos. Sin letra no hay forma que enseñar.
  function voz(n, ts) {
    let v = new Float32Array(n + 1);
    if (!ts) return v;
    const ritmo = ts.map(([a0, a1, letras]) => letras / Math.max(0.002, a1 - a0));
    const tope = ritmo.slice().sort((a, b) => a - b)[Math.floor(ritmo.length * 0.85)] || 1;
    ts.forEach(([a0, a1], i) => v.fill(0.4 + 0.6 * Math.min(1, ritmo[i] / tope), Math.round(a0 * n), Math.max(Math.round(a0 * n) + 1, Math.round(a1 * n))));
    const radio = Math.max(4, Math.round(n * 0.009));
    for (let vez = 0; vez < 3; vez++) {
      const s = new Float32Array(n + 1);
      let suma = 0;
      for (let x = -radio; x <= n; x++) {
        if (x + radio <= n) suma += v[x + radio];
        if (x - radio - 1 >= 0) suma -= v[x - radio - 1];
        if (x >= 0) s[x] = suma / (2 * radio + 1);
      }
      v = s;
    }
    const alto = Math.max(...v) || 1;
    return v.map(x => Math.pow(Math.max(0, x) / alto, 3));
  }
  function dibuja() {
    const w = linea.clientWidth, h = linea.clientHeight, ts = tramos();
    if (!w || !h) return;
    // Al doble de lo que se ve: al reducirlo, el navegador suaviza los bordes.
    const r = (devicePixelRatio || 1) * 2, n = Math.ceil(w), v = voz(n, ts), fino = ts ? 1.1 : 1.7, crece = h / 2 - 3.5 - fino;
    const forma = new Path2D(), g = x => fino + crece * v[x], paso = 3;
    forma.moveTo(0, h / 2 - g(0));
    for (let x = paso; x < n; x += paso) forma.lineTo(x, h / 2 - g(x));
    forma.lineTo(w, h / 2 - g(n)); forma.lineTo(w, h / 2 + g(n));
    for (let x = n - n % paso; x >= 0; x -= paso) forma.lineTo(x, h / 2 + g(x));
    forma.closePath();
    const tinta = getComputedStyle(document.documentElement).getPropertyValue('--tinta').trim();
    [['base', 0.26, 0], ['hecho', 1, 0.3]].forEach(([id, cuerpo, halo]) => {
      const c = $(id); c.width = Math.round(w * r); c.height = Math.round(h * r);
      const l = c.getContext('2d');
      if (!l) return;
      l.scale(r, r); l.fillStyle = tinta;
      if (halo) { l.globalAlpha = halo; l.filter = 'blur(' + 2.5 * r + 'px)'; l.fill(forma); l.filter = 'none'; }
      l.globalAlpha = cuerpo; l.fill(forma);
    });
  }

  /* ---------- pantallas ---------- */

  function ve(v) {
    if (vista === v) return;
    vista = v; oyendo = null; ajustesDom = null; historialDom = null; clearTimeout(buscaPend); pantalla.textContent = ''; pantalla.scrollTop = 0;
    if (v === 'historial') {
      if (mostrado.q) historial = null;
      pedido = { q: '', order: pedido.order }; pideHistorial();
    }
    montaPantalla();
    avisaOido(); pintaDescargas();
    pinta(); dibuja();
  }

  function montaPantalla() {
    pantalla.setAttribute('aria-label', vista === 'oficial' ? '' : di('nav.' + vista));
    if (vista === 'letra') montaPantallaLetra();
    if (vista === 'historial') montaHistorial();
    if (vista === 'descargas') montaDescargas();
    if (vista === 'ajustes') montaAjustes();
  }

  function montaPantallaLetra() {
    pantalla.textContent = '';
    const m = modo(), l = conLetra(), hay = estado && estado.videoId;
    const dos = el('div', 'dos'), cancion = el('div', 'cancion'), texto = el('div');
    if (hay && estado.artUrl) {
      const obra = el('img', 'obra'); obra.alt = '';
      obra.addEventListener('error', () => obra.remove()); obra.src = estado.artUrl; cancion.append(obra);
    }
    cancion.append(el('h2', '', hay ? estado.title || di('suena.sinTitulo') : di('nav.letra')));
    if (hay && estado.artist) cancion.append(el('p', 'suave', estado.artist));
    if (hay && estado.album) cancion.append(el('p', 'album', estado.album));
    if (hay) cancion.append(otrasVersiones());
    dos.append(cancion, texto); pantalla.append(dos);
    if (!quiereLetra()) {
      const fila = el('div', 'acciones'), b = el('button', 'fuerte', di('letra.mostrar'));
      b.disabled = !ajustes; b.addEventListener('click', alternaLetra); fila.append(b);
      texto.append(el('p', '', di('letra.apagada')), fila);
    } else if (l && l.kind === 'synced') {
      const caja = el('div', 'letra');
      l.lines.forEach(([t, s], i) => {
        if (!s) return;
        const b = el('button', '', s);
        b.dataset.i = i; b.dataset.sinAnuncio = '';
        b.addEventListener('click', () => { ultimaRueda = 0; salta(t); });
        caja.append(b);
      });
      texto.append(caja);
      sigueLetra(true);
    } else if (l && l.kind === 'plain') {
      const caja = el('div', 'letra');
      l.text.split(/\r?\n/).slice(0, 3000).forEach(s => caja.append(el('p', '', s)));
      texto.append(el('p', 'suave', di('letra.noAvanza')), caja);
    } else {
      texto.append(el('p', '', di('letra.' + (!hay ? (m === 'fallo' ? 'noLee' : 'cuandoSuene') : !l ? 'buscando' : l.kind === 'error' ? 'errorLuego' : 'noHayEn'))));
    }
  }
  function otrasVersiones() {
    const caja = el('section', 'otras'), de = [tituloBase(estado.title), estado.artist];
    caja.append(el('h3', '', di('otras.titulo')));
    ['vivo', 'video', 'cover', 'remix'].forEach(tipo => {
      const b = el('button', 'k-' + tipo); b.append(el('i'), di('tipo.' + tipo));
      b.addEventListener('click', () => buscaEn(de.concat(di('otras.busca.' + tipo)).filter(Boolean).join(' ')));
      caja.append(b);
    });
    return caja;
  }
  function sigueLetra(forzar) {
    if (vista !== 'letra') return;
    const va = pantalla.querySelector('.va');
    if (va) { va.classList.remove('va'); va.removeAttribute('aria-current'); }
    const b = pantalla.querySelector('[data-i="' + activa + '"]');
    if (!b) return;
    b.classList.add('va'); b.setAttribute('aria-current', 'true');
    if (forzar || ahora() - ultimaRueda > 5000 || !ultimaRueda) {
      const r = b.getBoundingClientRect(), p = pantalla.getBoundingClientRect();
      pantalla.scrollTop += r.top - p.top - p.height * 0.38;
    }
  }

  function cuando(v) {
    if (!v) return '';
    const f = new Date(v > 1e11 ? v : v * 1000), hoy = new Date();
    if (isNaN(f)) return '';
    const dia = x => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
    const dias = Math.round((dia(hoy) - dia(f)) / 864e5), h = Idiomas.hora(f);
    if (dias === 0) return di('historial.hoy', { hora: h });
    if (dias === 1) return di('historial.ayer', { hora: h });
    return Idiomas.dia(f, f.getFullYear() !== hoy.getFullYear());
  }
  function pideHistorial() { envia({ type: 'history.get', q: pedido.q, order: pedido.order }); }
  const veces = n => n === null ? '' : di('historial.veces', { n });
  // El campo y las opciones se montan una vez; al llegar resultados solo cambia la lista.
  function montaHistorial() {
    const d = historialDom = { orden: {} };
    d.sobre = el('p', 'suave', di('historial.sobre'));
    d.mandos = el('div', 'filtros');
    const caja = el('div', 'campo'), lupa = $('busca').querySelector('svg').cloneNode(true), q = d.q = el('input'), grupo = el('div', 'opciones');
    q.id = 'h-q'; q.type = 'text'; q.maxLength = 200; q.autocomplete = 'off'; q.spellcheck = false;
    q.value = pedido.q; q.placeholder = di('historial.busca'); q.setAttribute('aria-label', q.placeholder);
    q.addEventListener('input', () => {
      clearTimeout(buscaPend);
      buscaPend = setTimeout(() => { if (q.value.trim() !== pedido.q) { pedido = { q: q.value.trim(), order: pedido.order }; pideHistorial(); } }, 200);
    });
    grupo.setAttribute('role', 'group'); grupo.setAttribute('aria-label', di('historial.orden'));
    ORDENES.forEach(o => {
      const b = d.orden[o] = el('button', '', di('historial.orden.' + o));
      b.addEventListener('click', () => {
        if (pedido.order === o) return;
        clearTimeout(buscaPend);
        pedido = { q: q.value.trim(), order: o }; pideHistorial(); pintaHistorial();
      });
      grupo.append(b);
    });
    caja.append(lupa, q); d.mandos.append(caja, grupo);
    d.nota = el('p'); d.nota.setAttribute('role', 'status'); d.lista = el('div');
    pantalla.append(el('h2', '', di('nav.historial')), d.sobre, d.mandos, d.nota, d.lista);
    pintaHistorial();
  }
  function pintaHistorial() {
    const d = historialDom, nada = !!historial && !historial.length, mes = mostrado.order === 'month';
    if (!d) return;
    ORDENES.forEach(o => d.orden[o].setAttribute('aria-pressed', String(o === pedido.order)));
    d.sobre.hidden = d.mandos.hidden = nada && !mostrado.q && !mes;
    pon(d.nota, !historial ? di('historial.cargando') : !nada ? ''
      : mostrado.q ? di(mes ? 'historial.sinCoincidirMes' : 'historial.sinCoincidir', { q: mostrado.q }) : di(mes ? 'historial.mesVacio' : 'historial.vacio'));
    d.nota.hidden = !d.nota.textContent; d.lista.textContent = '';
    if (!historial || nada) return;
    const ul = el('ul', 'lista');
    historial.forEach(i => {
      const b = el('button'), mini = el('span', 'mini'), t = el('span'), f = mostrado.order === 'recent' ? el('time', 'dato', cuando(i.playedAt)) : el('span', 'dato', veces(i.plays));
      b.dataset.sinAnuncio = ''; b.disabled = puedeHaberAnuncio();
      mini.append($('arte').querySelector('svg').cloneNode(true));
      if (i.artUrl) {
        const g = el('img'); g.alt = ''; g.loading = 'lazy';
        g.addEventListener('error', () => g.remove()); g.src = i.artUrl; mini.append(g);
      }
      t.append(el('strong', '', i.title || di('suena.sinTitulo')), el('small', '', i.artist));
      b.append(mini, t, f);
      b.addEventListener('click', () => { if (!puedeHaberAnuncio()) manda('open', { path: '/watch?v=' + encodeURIComponent(i.videoId) }); });
      const li = el('li'); li.append(b); ul.append(li);
    });
    d.lista.append(ul);
  }

  /* ---------- descargas ---------- */

  // El botón de la canción que suena. Quitarla pide presionar dos veces.
  let quitando = null, quitaPend = 0;
  function pintaBaja(d) {
    const b = $('b-baja');
    b.hidden = !d;
    if (!d) b.title = di('baja.none'), b.setAttribute('aria-label', b.title);
    if (!d || quitando !== estado.videoId || d.state !== 'done' || d.inList) { quitando = null; clearTimeout(quitaPend); }
    if (!d) return;
    const como = d.inList && d.state === 'done' ? 'lista' : quitando ? 'quitar' : d.state, p = Math.floor(d.progress * 100), nombre = di('baja.' + como, { p });
    b.dataset.como = como === 'lista' ? 'done' : como; b.style.setProperty('--p', p + '%');
    b.disabled = como === 'lista' || como === 'unavailable';
    b.setAttribute('aria-label', nombre); b.title = nombre;
    $('u-baja').setAttribute('href', como === 'quitar' ? '#i-quitar' : d.state === 'done' ? '#i-bajada' : '#i-bajar');
  }
  function alternaBaja() {
    const d = estado && estado.download;
    if (!d) return;
    const si = ['none', 'paused', 'failed'].includes(d.state);
    if (!si && d.inList) return;
    if (d.state === 'done' && !quitando) {
      quitando = estado.videoId; pintaBaja(d);
      quitaPend = setTimeout(() => { quitando = null; pinta(); }, 4000);
      return;
    }
    quitando = null; clearTimeout(quitaPend);
    manda('download', { on: si, id: estado.videoId });
  }

  const bajando = () => !!bajadas && bajadas.done + bajadas.failed < bajadas.total;
  function pintaDescargas() {
    const b = document.querySelector('[data-ir=descargas]'), p = bajadas ? Math.floor(bajadas.progress * 100) : 0;
    b.hidden = !(bajadas && bajadas.total > 0) && vista !== 'descargas';
    b.classList.toggle('baja', bajando()); b.style.setProperty('--p', p + '%');
    pon(b, bajando() ? di('nav.descargasAvance', { p }) : di('nav.descargas'));
  }
  function barra(p) { const b = el('div', 'bajada'), i = el('i'); i.style.width = Math.round(p * 100) + '%'; b.append(i); return b; }
  function montaDescargas() {
    const alto = pantalla.scrollTop, foco = pantalla.contains(document.activeElement) && document.activeElement.id;
    pantalla.textContent = '';
    pantalla.append(el('h2', '', di('nav.descargas')));
    const d = bajadas, acciones = el('div', 'acciones'), ver = el('button', 'linea', di('descargas.verEn'));
    ver.id = 'ver-descargas';
    ver.addEventListener('click', () => { manda('open', { path: '/library/downloads' }); ve('oficial'); }); acciones.append(ver);
    if (!d || !d.total) {
      pantalla.append(el('p', '', di('descargas.vacio')),
        el('p', 'suave', di('descargas.sobre')), acciones);
    } else {
      pantalla.append(el('p', '', di(d.failed ? 'descargas.resumenFallos' : 'descargas.resumen', { hechas: d.done, n: d.total, fallos: d.failed })), barra(d.progress), acciones);
      const ul = el('ul', 'descargas');
      d.items.forEach(i => {
        const li = el('li'), t = el('div'), como = di('descargas.' + i.state), enCurso = i.state === 'active' || i.state === 'paused'; li.dataset.como = i.state;
        t.append(el('strong', '', i.title || di('descargas.sinTitulo'))); if (i.artist) t.append(el('small', '', i.artist));
        li.append(t, el('span', 'como', enCurso ? di('descargas.conAvance', { estado: como, p: Math.round(i.progress * 100) }) : como));
        if (enCurso) li.append(barra(i.progress));
        ul.append(li);
      });
      pantalla.append(ul);
      if (d.items.length < d.total) pantalla.append(el('p', 'suave', di('descargas.mas', { n: d.total - d.items.length })));
    }
    pantalla.scrollTop = alto; if (foco === 'ver-descargas') ver.focus();
  }

  /* ---------- tema ---------- */

  // Los temas los define Rust (croon-core/src/theme.rs). Uno mal formado no se ofrece.
  function leeTemas(v) {
    const texto = Array.isArray(v) ? JSON.stringify(v) : temasTexto;
    if (texto === temasTexto) return;
    temasTexto = texto;
    temas = v.filter(t => esObjeto(t) && typeof t.id === 'string' && /^[a-z]{2,20}$/.test(t.id) && txt(t.name, 30) && esObjeto(t.colors)
      && COLORES.every(c => typeof t.colors[c] === 'string' && /^#[\da-f]{6}$/i.test(t.colors[c])));
  }
  const temaActual = () => temas.find(t => t.id === ajustes.theme) || temas[0];
  function ponTema() {
    const t = ajustes && temaActual();
    if (!t || t === temaPuesto) return;
    temaPuesto = t;
    const raiz = document.documentElement.style;
    COLORES.forEach(c => raiz.setProperty('--' + c, t.colors[c]));
    raiz.setProperty('--borde', t.outlined === true ? t.colors.suave : 'transparent');
    raiz.colorScheme = t.light === true ? 'light' : 'dark';
    dibuja();
  }
  function eligeTema(id) {
    if (!ajustes || temaActual().id === id) return;
    ajustes.theme = temaElegido = id; temaHasta = ahora() + 1000;
    ponTema(); guarda();
  }
  function pintaTemas() {
    const d = ajustesDom;
    if (d.temasDe !== temas) {
      d.temasDe = temas; d.temas.textContent = '';
      d.muestras = temas.map(t => {
        const b = el('button'), i = el('i'); i.setAttribute('aria-hidden', 'true'); i.append(el('b'));
        ['fondo', 'hondo', 'texto', 'estudio'].forEach(c => i.style.setProperty('--m-' + c, t.colors[c]));
        b.setAttribute('role', 'radio'); b.dataset.tema = t.id; b.append(i, el('span', '', di('tema.' + t.id, null, txt(t.name, 30))));
        b.addEventListener('click', () => eligeTema(t.id));
        d.temas.append(b); return b;
      });
    }
    const actual = temas.length ? temaActual().id : '';
    d.muestras.forEach(b => { const es = b.dataset.tema === actual; b.setAttribute('aria-checked', String(es)); b.tabIndex = es ? 0 : -1; });
    pon(d.temaNota, di(ajustes.dress === false ? 'tema.sinAspecto' : 'tema.sobre'));
  }
  // Temas e idioma, como cualquier grupo de opciones: las flechas pasan de una a otra y la eligen.
  function mueveOpcion(e) {
    const b = e.target.closest && e.target.closest('[role=radio]');
    if (!b) return false;
    const m = [...b.parentNode.children], i = m.indexOf(b), n = m.length;
    const a = { ArrowRight: i + 1, ArrowDown: i + 1, ArrowLeft: i - 1, ArrowUp: i - 1, Home: 0, End: n - 1 }[e.key];
    if (a === undefined) return false;
    e.preventDefault();
    const otro = m[(a + n) % n];
    otro.focus();
    if (otro.dataset.tema) eligeTema(otro.dataset.tema); else eligeIdioma(otro.dataset.idioma);
    return true;
  }

  /* ---------- idioma ---------- */

  // Lo que index.html trae escrito: el texto, el nombre para lectores de pantalla, o el nombre y su aviso al pasar el mouse.
  function traduceFijos() {
    document.querySelectorAll('[data-texto]').forEach(e => pon(e, di(e.dataset.texto)));
    document.querySelectorAll('[data-nombre]').forEach(e => e.setAttribute('aria-label', di(e.dataset.nombre)));
    document.querySelectorAll('[data-rotulo]').forEach(e => { e.title = di(e.dataset.rotulo); e.setAttribute('aria-label', e.title); });
    $('q').placeholder = di('busca.campo');
    pintaMini(); pintaNueva(); pintaDescargas();
  }
  // Solo cambia textos: ni la página, ni la canción, ni su posición se enteran.
  function ponIdioma(v) {
    if (Idiomas.usa(v) === idiomaPuesto) return;
    idiomaPuesto = Idiomas.actual(); document.documentElement.lang = Idiomas.documento();
    const alto = pantalla.scrollTop, foco = pantalla.contains(document.activeElement) ? document.activeElement.id : '', paso = ajustesDom && ajustesDom.paso;
    traduceFijos(); delete linea.dataset.d;
    oyendo = null; ajustesDom = null; historialDom = null; pantalla.textContent = ''; montaPantalla();
    if (paso) vaciar(paso);
    pantalla.scrollTop = alto; colaPintada = null; pinta();
    if (foco && $(foco)) $(foco).focus({ preventScroll: true });
  }
  function eligeIdioma(v) {
    if (!ajustes || v === idiomaPuesto) return;
    ajustes.language = idiomaElegido = v; idiomaHasta = ahora() + 1000;
    ponIdioma(v); guarda();
  }

  /* ---------- ajustes ---------- */

  // Mientras se elige una combinación, los atajos de siempre no deben actuar.
  function avisaOido() {
    if (atento === !!oyendo) return;
    atento = !!oyendo; envia({ type: 'hotkeys.listen', on: atento });
  }

  function montaAjustes() {
    const d = ajustesDom = { teclas: {} };
    pantalla.append(el('h2', '', di('nav.ajustes')));
    d.version = el('p', 'suave'); d.version.id = 'version'; pantalla.append(d.version);
    d.carga = el('p', 'suave', di('ajustes.cargando'));
    d.cuerpo = el('div');
    pantalla.append(d.carga, d.cuerpo);

    const nIdioma = el('h3', '', di('idioma.titulo')), idiomas = el('div', 'opciones'); nIdioma.id = 'n-idioma'; idiomas.id = 'idioma';
    idiomas.setAttribute('role', 'radiogroup'); idiomas.setAttribute('aria-labelledby', nIdioma.id);
    ['en', 'es'].forEach(v => {
      const b = el('button', '', di('idioma.' + v)), es = v === idiomaPuesto;
      b.id = 'idioma-' + v; b.lang = v; b.dataset.idioma = v; b.tabIndex = es ? 0 : -1;
      b.setAttribute('role', 'radio'); b.setAttribute('aria-checked', String(es));
      b.addEventListener('click', () => eligeIdioma(v)); idiomas.append(b);
    });
    d.cuerpo.append(nIdioma, idiomas);

    d.cuerpo.append(el('h3', '', di('sueno.titulo')), el('p', 'suave', di('sueno.sobre')));
    const grupo = el('div', 'opciones'); grupo.id = 'sueno'; grupo.setAttribute('role', 'group'); grupo.setAttribute('aria-label', di('sueno.grupo'));
    d.sueno = MINUTOS.map(n => [n, di('sueno.minutos', { n }), { minutes: n }]).concat([['song', di('sueno.alTerminar'), { song: true }]]).map(([clave, nombre, orden]) => {
      const b = el('button', '', nombre);
      b.addEventListener('click', () => envia(Object.assign({ type: 'sleep' }, orden)));
      grupo.append(b); return [clave, b];
    });
    d.suenoFila = el('div', 'acciones'); d.suenoFalta = el('span'); d.suenoFalta.id = 'sueno-falta';
    const cancela = el('button', 'linea', di('ajustes.cancelar')); cancela.id = 'sueno-cancela'; cancela.setAttribute('aria-label', di('sueno.cancelar'));
    cancela.addEventListener('click', () => envia({ type: 'sleep' }));
    d.suenoFila.append(d.suenoFalta, cancela); d.cuerpo.append(grupo, d.suenoFila); pintaSueno();

    const nTema = el('h3', '', di('tema.titulo')); nTema.id = 'n-tema';
    d.temas = el('div', 'temas'); d.temas.setAttribute('role', 'radiogroup'); d.temas.setAttribute('aria-labelledby', nTema.id);
    d.muestras = []; d.temaNota = el('p', 'suave');
    d.cuerpo.append(nTema, d.temas, d.temaNota);

    // La versión y lo que se puede hacer con ella.
    d.nueva = el('div'); d.nueva.id = 'version-nueva';
    d.nuevaTexto = el('p'); d.nuevaTexto.setAttribute('role', 'status'); d.nuevaBarra = barra(0); d.nuevaAcciones = el('div', 'acciones');
    d.avisa = el('button', 'interruptor'); d.avisa.setAttribute('role', 'switch');
    d.avisa.append(el('i'), di('nueva.avisar'));
    d.avisa.addEventListener('click', () => { if (ajustes) { ajustes.updates = ajustes.updates === false; guarda(); } });
    d.nueva.append(el('h3', '', di('nueva.titulo')), d.nuevaTexto, d.nuevaBarra, d.nuevaAcciones, d.avisa,
      el('p', 'suave', di('nueva.sobre')));
    d.cuerpo.append(d.nueva); montaNueva();

    d.cuerpo.append(el('h3', '', di('atajo.titulo')),
      el('p', 'suave', di('atajo.sobre')));
    const ul = el('ul', 'teclas');
    ACCIONES.forEach(a => {
      const nombre = di('atajo.' + a), li = el('li'), n = el('span', '', nombre), b = el('button'), mal = el('span', 'mal');
      n.id = 'n-' + a; b.id = 't-' + a; mal.id = 'm-' + a; mal.setAttribute('role', 'status');
      b.setAttribute('aria-labelledby', n.id + ' ' + b.id); b.setAttribute('aria-describedby', mal.id);
      b.addEventListener('click', () => { oyendo = oyendo === a ? null : a; d.queja = null; actualizaAjustes(); if (oyendo) b.focus(); });
      b.addEventListener('blur', () => { if (oyendo === a) { oyendo = null; actualizaAjustes(); } });
      const quita = el('button', 'quita', di('atajo.quitar')); quita.id = 'x-' + a; quita.setAttribute('aria-label', di('atajo.quitarEl', { accion: nombre }));
      quita.addEventListener('click', e => { quitaAtajo(a); if (!e.detail) b.focus(); });
      li.append(n, quita, b, mal); ul.append(li); d.teclas[a] = { b, mal, quita };
    });
    d.cuerpo.append(ul);

    d.cuerpo.append(el('h3', '', di('nav.letra')));
    d.letra = el('button', 'interruptor'); d.letra.setAttribute('role', 'switch');
    d.letra.append(el('i'), di('letra.mostrar'));
    d.letra.addEventListener('click', alternaLetra);
    d.cuerpo.append(d.letra);
    d.nota = el('p', 'suave', di('ajustes.menosAnimacion'));
    d.cuerpo.append(d.nota);

    d.cuerpo.append(el('h3', '', di('cancion.titulo')));
    d.cancion = el('button', 'interruptor'); d.cancion.setAttribute('role', 'switch');
    d.cancion.append(el('i'), di('cancion.preferir'));
    d.cancion.addEventListener('click', () => { if (ajustes) { ajustes.songs = ajustes.songs === false; guarda(); } });
    d.cuerpo.append(d.cancion, el('p', 'suave', di('cancion.sobre')));

    d.cuerpo.append(el('h3', '', di('aspecto.titulo')));
    d.viste = el('button', 'interruptor'); d.viste.setAttribute('role', 'switch');
    d.viste.append(el('i'), di('aspecto.poner'));
    d.viste.addEventListener('click', () => { if (ajustes) { ajustes.dress = ajustes.dress === false; guarda(); } });
    d.cuerpo.append(d.viste, el('p', 'suave', di('aspecto.sobre')));

    d.cuerpo.append(el('h3', '', di('audio.titulo')), el('p', 'suave', di('audio.sobre')));
    const calidad = el('button', 'linea', di('audio.abrir'));
    calidad.dataset.sinAnuncio = '';
    calidad.addEventListener('click', () => { manda('open', { path: '/settings' }); ve('oficial'); });
    const fila = el('div', 'acciones'); fila.append(calidad);
    d.cuerpo.append(fila);

    d.cuerpo.append(el('h3', '', di('cerrar.titulo')));
    d.bandeja = el('button', 'interruptor'); d.bandeja.setAttribute('role', 'switch');
    d.bandeja.append(el('i'), di('cerrar.seguir'));
    d.bandeja.addEventListener('click', () => { if (ajustes) { ajustes.tray = ajustes.tray !== true; guarda(); } });
    d.cuerpo.append(d.bandeja, el('p', 'suave', di('cerrar.sobre')));

    d.cuerpo.append(el('h3', '', di('nav.descargas')));
    const bajadasFila = el('div', 'acciones'), verBajadas = el('button', 'linea', di('descargas.ver'));
    verBajadas.addEventListener('click', () => ve('descargas')); bajadasFila.append(verBajadas); d.cuerpo.append(bajadasFila);

    d.cuerpo.append(el('h3', '', di('nav.historial')));
    d.vaciar = el('div', 'acciones'); d.vaciar.setAttribute('role', 'status'); d.cuerpo.append(d.vaciar);
    vaciar('inicio');
    actualizaAjustes();
  }
  function pintaMini() {
    const b = $('b-mini'), nombre = di(mini ? 'mando.normal' : 'mando.mini');
    b.setAttribute('aria-label', nombre); b.title = di('mando.conTecla', { nombre, tecla: 'Ctrl+M' }); $('u-mini').setAttribute('href', mini ? '#i-grande' : '#i-mini');
  }
  function pintaNueva() {
    const b = $('nueva');
    b.hidden = !nueva.version; pon(b, di('nueva.boton')); b.title = nueva.version ? di('nueva.disponible', { version: nueva.version }) : '';
  }
  function montaNueva() {
    const d = ajustesDom, n = nueva, k = n.kind;
    if (!d || !d.nueva) return;
    d.nueva.hidden = k === 'off';
    const { version } = n, mb = n.size ? Idiomas.numero(n.size / 1e6, { maximumFractionDigits: 1 }) : '';
    pon(d.nuevaTexto, k === 'available' ? di(mb ? 'nueva.explicaTamano' : 'nueva.explica', { version, mb })
      : k === 'downloading' ? di('nueva.descargando', { version }) : k === 'closing' ? di('nueva.instalando', { version })
      : k === 'checking' ? di('nueva.buscando') : k === 'current' ? di('nueva.alDia') : k === 'failed' ? di('nueva.falla.' + n.reason) : '');
    d.nuevaTexto.hidden = !d.nuevaTexto.textContent;
    d.nuevaBarra.hidden = k !== 'downloading'; d.nuevaBarra.firstChild.style.width = Math.round(n.progress * 100) + '%';
    if (d.nuevaPaso === k + n.version) return;
    d.nuevaPaso = k + n.version;
    const foco = d.nuevaAcciones.contains(document.activeElement), pone = (clase, texto, tipo) => {
      const b = el('button', clase, texto); b.addEventListener('click', () => envia({ type: tipo })); d.nuevaAcciones.append(b);
    };
    d.nuevaAcciones.textContent = '';
    if (k === 'available') { pone('fuerte', di('nueva.instalar'), 'update.install'); pone('linea', di('nueva.cambios'), 'update.notes'); }
    else if (k === 'failed' && n.version) pone('linea', di('nueva.otraVez'), 'update.install');
    else if (['idle', 'current', 'failed'].includes(k)) pone('linea', di('nueva.buscar'), 'update.check');
    if (foco && d.nuevaAcciones.firstChild) d.nuevaAcciones.firstChild.focus();
  }
  function vaciar(paso) {
    const c = ajustesDom.vaciar, d = ajustesDom;
    c.textContent = ''; d.paso = paso;
    if (paso === 'pregunta') {
      const si = el('button', 'fuerte', di('vaciar.si')), no = el('button', 'linea', di('ajustes.cancelar'));
      si.addEventListener('click', () => { envia({ type: 'history.clear' }); pedido = { q: '', order: 'recent' }; pideHistorial(); historial = null; vaciar('espera'); });
      no.addEventListener('click', () => { vaciar('inicio'); c.querySelector('button').focus(); });
      c.append(el('span', '', di('vaciar.pregunta')), si, no); no.focus();
    } else if (paso === 'espera') c.append(el('span', '', di('vaciar.espera')));
    else if (paso === 'hecho') c.append(el('span', '', di('vaciar.hecho')));
    else {
      const b = el('button', 'linea', di('vaciar.boton'));
      b.addEventListener('click', () => vaciar('pregunta')); c.append(b);
    }
  }
  function actualizaAjustes() {
    avisaOido();
    const d = ajustesDom;
    if (!d) return;
    pon(d.version, version ? di('ajustes.version', { version }) : ''); d.version.hidden = !version;
    d.carga.hidden = !!ajustes; d.cuerpo.hidden = !ajustes;
    if (d.paso === 'espera' && historial) vaciar(historial.length ? 'inicio' : 'hecho');
    if (!ajustes) return;
    ACCIONES.forEach(a => {
      const { b, mal, quita } = d.teclas[a], oye = oyendo === a;
      b.classList.toggle('oye', oye); quita.hidden = !txt(ajustes.hotkeys[a], 60);
      pon(b, oye ? di('atajo.presiona') : txt(ajustes.hotkeys[a], 60) || di('atajo.ninguno'));
      const queja = d.queja && d.queja[0] === a ? d.queja[1] : !oye && fallosTeclas[a] ? di('atajo.falla.' + fallosTeclas[a]) : '';
      pon(mal, queja || (oye ? di('atajo.nadaOcurre') : '')); mal.hidden = !mal.textContent; mal.classList.toggle('pista', !queja);
    });
    pintaTemas();
    d.avisa.setAttribute('aria-checked', String(ajustes.updates !== false));
    d.letra.setAttribute('aria-checked', String(quiereLetra()));
    d.bandeja.setAttribute('aria-checked', String(ajustes.tray === true));
    d.cancion.setAttribute('aria-checked', String(ajustes.songs !== false));
    d.viste.setAttribute('aria-checked', String(ajustes.dress !== false));
    d.nota.hidden = !quieto.matches || !quiereLetra();
  }
  function alternaLetra() {
    if (!ajustes) return;
    ajustes.lyrics = !quiereLetra(); guarda(); montaLetra();
  }
  function guarda() { envia({ type: 'settings.set', settings: ajustes }); actualizaAjustes(); pinta(); }

  function quitaAtajo(a) {
    oyendo = null; ajustesDom.queja = null;
    if (!ajustes.hotkeys[a]) return actualizaAjustes();
    ajustes.hotkeys[a] = ''; delete fallosTeclas[a];
    guarda();
  }

  // Nombre de la tecla según su posición física, igual en cualquier idioma de teclado.
  function tecla(code) {
    let m;
    if ((m = /^Key([A-Z])$/.exec(code)) || (m = /^Digit(\d)$/.exec(code))) return m[1];
    if (/^F([1-9]|1\d|2[0-4])$/.test(code)) return code;
    return { ArrowUp: 'Up', ArrowDown: 'Down', ArrowLeft: 'Left', ArrowRight: 'Right', Space: 'Space', Home: 'Home', End: 'End',
      PageUp: 'PageUp', PageDown: 'PageDown', Insert: 'Insert', Delete: 'Delete' }[code] || null;
  }
  function oyeTecla(e) {
    e.preventDefault(); e.stopPropagation();
    if (e.repeat) return;
    const a = oyendo, queja = t => { ajustesDom.queja = [a, t]; actualizaAjustes(); };
    if (e.key === 'Escape') { oyendo = null; ajustesDom.queja = null; actualizaAjustes(); return; }
    if (['Control', 'Alt', 'AltGraph', 'Shift', 'Meta'].includes(e.key)) return;
    const k = tecla(e.code), mods = [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift'].filter(Boolean);
    if ((e.key === 'Backspace' || e.key === 'Delete') && !mods.length && !e.metaKey) return quitaAtajo(a);
    if (e.metaKey) return queja(di('atajo.teclaWindows'));
    if (!k) return queja(di('atajo.noSirve'));
    if (mods.length < (/^F\d/.test(k) ? 1 : 2)) return queja(di('atajo.faltanTeclas'));
    if (e.ctrlKey && e.altKey && !e.shiftKey && /^[A-Z\d]$/.test(k)) return queja(di('atajo.falla.altGr'));
    if (k === 'F4' && e.altKey) return queja(di('atajo.altF4'));
    const combo = mods.concat(k).join('+');
    const otra = ACCIONES.find(x => x !== a && String(ajustes.hotkeys[x]).toLowerCase() === combo.toLowerCase());
    if (otra) return queja(di('atajo.yaUsado', { accion: di('atajo.' + otra).toLowerCase() }));
    oyendo = null; ajustesDom.queja = null;
    if (ajustes.hotkeys[a] === combo) return actualizaAjustes();
    ajustes.hotkeys[a] = combo; delete fallosTeclas[a];
    guarda();
  }

  /* ---------- temporizador para dormir ---------- */

  // Se vuelve a pintar justo cuando cambia el minuto.
  function pintaSueno() {
    clearTimeout(suenoTic); suenoTic = 0;
    const s = sueno, falta = s.kind === 'time' ? Math.max(0, s.hasta - ahora()) : 0, minutos = Math.ceil(falta / 60000);
    if (falta) suenoTic = setTimeout(pintaSueno, falta - (minutos - 1) * 60000 + 20);
    const corto = s.kind === 'song' ? di('sueno.finCancion') : !minutos && puedeHaberAnuncio() ? di('sueno.trasAnuncio') : di('sueno.minutos', { n: minutos || 1 });
    const largo = s.kind === 'song' ? di('sueno.pausaCancion') : minutos ? di('sueno.pausaMinutos', { n: minutos }) : di(puedeHaberAnuncio() ? 'sueno.pausaAnuncio' : 'sueno.pausaYa');
    const b = $('dormir'), activo = s.kind !== 'off', d = ajustesDom;
    b.hidden = !activo; pon($('dormir-falta'), activo ? corto : '');
    b.title = activo ? largo : ''; b.setAttribute('aria-label', di('sueno.nombre', { falta: corto }));
    if (!d || !d.suenoFila) return;
    d.sueno.forEach(([clave, x]) => x.setAttribute('aria-pressed', String(clave === (s.kind === 'time' ? s.minutos : s.kind))));
    if (!activo && d.suenoFila.contains(document.activeElement)) d.sueno[0][1].focus();
    d.suenoFila.hidden = !activo; pon(d.suenoFalta, activo ? largo : '');
  }
  $('dormir').addEventListener('click', () => { ve('ajustes'); pantalla.scrollTop = 0; });

  /* ---------- modo mini ---------- */

  // Rust cambia la ventana y lo confirma con su mensaje «mini».
  function alternaMini() { envia({ type: 'mini', on: !mini }); }
  $('b-mini').addEventListener('click', alternaMini);
  $('nueva').addEventListener('click', () => { ve('ajustes'); ajustesDom.nueva.scrollIntoView({ block: 'nearest' }); });

  // La ventana cambia de tamaño de verdad; mientras, lo de dentro entra poco a poco. Al crecer
  // espera un poco más, hasta que las piezas caben en su sitio.
  // Como el de la ventana, este movimiento no depende del ajuste de animaciones de Windows.
  function aparece() {
    if (document.hidden) return;
    ['barra', 'centro', 'croon'].forEach(id => $(id).animate(
      mini ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0 }, { opacity: 0, offset: 0.3 }, { opacity: 1 }], { duration: mini ? 240 : 320, easing: 'ease-out' }));
  }

  function alternaCola() {
    if (oculta()) envia({ type: 'queue', on: !colaAbierta }); else manda('expand');
  }
  $('b-cola').addEventListener('click', alternaCola);

  // Solo se dibuja desplegada, y si algo ha cambiado.
  function montaCola() {
    const caja = $('cola');
    if (caja.hidden) { if (colaPintada) { caja.textContent = ''; colaPintada = null; } return; }
    if (colaPintada === cola) return;
    const primera = !colaPintada, cambia = primera || colaPintada.current !== cola.current, alto = caja.scrollTop;
    const foco = caja.contains(document.activeElement) ? document.activeElement.dataset.sitio : null;
    colaPintada = cola; caja.textContent = '';
    if (!cola.items.length) { caja.append(el('p', '', di('cola.vacia'))); return; }
    const ul = el('ul'); let actual = null;
    cola.items.forEach(i => {
      const li = el('li'), b = el('button'), arte = el('span', 'mini'), t = el('span');
      b.dataset.sinAnuncio = ''; b.dataset.sitio = i.index; b.disabled = puedeHaberAnuncio();
      arte.append($('arte').querySelector('svg').cloneNode(true));
      if (i.artUrl) {
        const g = el('img'); g.alt = ''; g.loading = 'lazy';
        g.addEventListener('error', () => g.remove()); g.src = i.artUrl; arte.append(g);
      }
      t.append(el('strong', '', i.title || di('suena.sinTitulo')), el('small', '', i.artist));
      b.append(arte, t, el('time', '', i.length));
      if (i.index === cola.current) { b.setAttribute('aria-current', 'true'); actual = li; }
      else b.addEventListener('click', () => manda('jump', { index: i.index, id: i.id }));
      li.append(b); ul.append(li);
    });
    caja.append(ul);
    // Al abrirla o cambiar de canción, la actual queda arriba, con una anterior a la vista.
    if (cambia && actual) caja.scrollTop = actual.offsetTop - ul.offsetTop - actual.offsetHeight; else caja.scrollTop = alto;
    if (foco !== null) { const b = caja.querySelector('[data-sitio="' + foco + '"]'); if (b) b.focus({ preventScroll: true }); }
  }
  $('b-fija').addEventListener('click', () => { if (ajustes) { ajustes.pin = ajustes.pin === false; guarda(); } });

  /* ---------- sucesos ---------- */

  $('nav').addEventListener('click', e => { const b = e.target.closest('[data-ir]'); if (!b) return;
    // Con la página ya delante pero en otro sitio, su botón la devuelve a YouTube Music.
    if (b.dataset.ir === 'oficial' && vista === 'oficial' && puente && puente.fuera) abrePagina(false);
    ve(b.dataset.ir);
  });
  $('busca').addEventListener('submit', e => { e.preventDefault(); buscaEn($('q').value); });
  $('leer').addEventListener('click', () => ve('letra'));
  const abrePagina = auto => envia({ type: 'page.open', auto });
  $('reintentar').addEventListener('click', () => { abrePagina(false); ve('oficial'); });
  $('mandos').addEventListener('click', e => {
    const b = e.target.closest('[data-orden]'), o = b && b.dataset.orden;
    if (!b || b.disabled) return;
    // El menú y la cola los abre la página: antes hay que tenerla delante.
    const estaba = vista === 'oficial';
    if (o === 'menu' || o === 'expand') ve('oficial');
    if (o === 'expand' && !estaba && estado.expanded) return;
    if (o === 'menu') {
      const r = b.getBoundingClientRect(), z = $('oficial').getBoundingClientRect();
      return manda('menu', { at: Math.min(1, Math.max(0, (r.left + r.width / 2 - z.left) / z.width)) });
    }
    if (o === 'toggle') reproduce(); else if (o === 'download') alternaBaja(); else manda(o);
  });
  $('b-mudo').addEventListener('click', silencia);
  // La página no se entera de los clics de aquí: su menú abierto hay que cerrarlo a mano.
  window.addEventListener('pointerdown', e => {
    if (vista === 'oficial' && !e.target.closest('[data-orden=menu],#cuenta')) manda('closeMenu');
  }, true);
  $('b-letra').addEventListener('click', alternaLetra);
  $('cuenta').addEventListener('click', () => { ve('oficial'); manda('account'); });

  let volPend = 0;
  $('volumen').addEventListener('input', () => {
    volumenHasta = ahora() + 900;
    if (puedeHaberAnuncio() && Number($('volumen').value) < 1) $('volumen').value = 1;      // un anuncio no se silencia
    if (!volPend) volPend = setTimeout(() => { volPend = 0; manda('volume', { value: Number($('volumen').value) }); }, 60);
  });

  const enLinea = e => { const r = linea.getBoundingClientRect(); return Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) * estado.duration; };
  linea.addEventListener('pointerdown', e => {
    if (e.button !== 0 || !puedeSaltar()) return;
    try { linea.setPointerCapture(e.pointerId); } catch (x) { /* puntero sintético */ }
    arrastre = enLinea(e); avanza();
  });
  linea.addEventListener('pointermove', e => { if (arrastre !== null) { arrastre = enLinea(e); avanza(); } });
  linea.addEventListener('pointerup', () => { if (arrastre !== null) { const s = arrastre; arrastre = null; salta(s); } });
  linea.addEventListener('pointercancel', () => { arrastre = null; avanza(); });

  ['wheel', 'pointerdown', 'keydown'].forEach(n => pantalla.addEventListener(n, () => { ultimaRueda = ahora(); }, { passive: true }));

  $('arte-img').addEventListener('load', () => { $('arte-img').hidden = false; $('arte').classList.add('con-imagen'); });
  $('arte-img').addEventListener('error', () => { $('arte-img').hidden = true; $('arte').classList.remove('con-imagen'); });

  // Tras un clic de mouse el foco no se queda en el botón: así la barra espaciadora sigue siendo pausa.
  document.addEventListener('click', e => { const b = e.detail > 0 && e.target.closest('button'); if (b && !oyendo) (b.isConnected ? b : document.activeElement).blur(); });

  window.addEventListener('keydown', e => {
    if (oyendo && ajustesDom) return oyeTecla(e);
    if (e.ctrlKey && !e.altKey && !e.shiftKey && e.code === 'KeyM') { e.preventDefault(); if (!e.repeat) alternaMini(); return; }
    if (e.ctrlKey && !e.altKey && !e.shiftKey && e.code === 'KeyK') { e.preventDefault(); if (mini) alternaMini(); $('q').focus(); $('q').select(); return; }
    if (e.target.matches && e.target.matches('input:not([type=range])')) { if (e.key === 'Escape') e.target.blur(); return; }
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    if (mueveOpcion(e)) return;
    if (e.key === 'Escape') { if ($('cola').hidden) manda('closeMenu'); else alternaCola(); return; }
    if (e.code === 'Space') {
      if (e.target.closest && e.target.closest('button')) return;
      e.preventDefault();
      if (!e.repeat && !$('b-play').disabled) reproduce();
    } else if (e.code === 'KeyM' && !e.shiftKey) { if (!e.repeat) silencia();
    } else if ((e.key === 'ArrowLeft' || e.key === 'ArrowRight') && e.target !== $('volumen')) {
      e.preventDefault(); salta(posicion() + (e.key === 'ArrowLeft' ? -PASO : PASO));
    } else if (e.target === linea && (e.key === 'Home' || e.key === 'End')) {
      e.preventDefault(); salta(e.key === 'Home' ? 0 : estado ? estado.duration : 0);
    }
  }, true);

  const recoloca = () => { pintaVista(); mide(); dibuja(); avanza(); };
  window.addEventListener('resize', recoloca);
  try { new ResizeObserver(() => zona(false)).observe($('oficial')); } catch (e) { /* basta con resize */ }
  // Al pasar a una pantalla con otra escala los píxeles CSS pueden no cambiar, pero los reales sí.
  (function escala() {
    matchMedia('(resolution: ' + devicePixelRatio + 'dppx)').addEventListener('change', () => { recoloca(); zona(true); escala(); }, { once: true });
  })();
  document.addEventListener('visibilitychange', () => {
    // Al volver de minimizada, la barra espaciadora es pausa aunque antes se estuviera buscando algo.
    if (document.hidden && document.activeElement) document.activeElement.blur();
    pintaSueno(); avanza(); marcha();
  });
  window.addEventListener('online', () => { abrePagina(true); pinta(); });
  window.addEventListener('offline', pinta);
  quieto.addEventListener('change', () => { actualizaAjustes(); avanza(); marcha(); });
  if (document.fonts && document.fonts.ready) document.fonts.ready.then(() => { mide(); avanza(); });
  setTimeout(() => { lento = true; if (!estado) pinta(); }, 25000);

  // Rust deja en lang el idioma guardado: así nada se ve antes en otro.
  ponIdioma(document.documentElement.lang.split('-')[0]);
  document.documentElement.classList.add('traducida');
  pinta(); dibuja();
  envia({ type: 'ready' });
  zona(true);
})();
