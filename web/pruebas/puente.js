/* Pruebas de web/bridge/bridge.js contra una página oficial simulada.
   La simulación copia los nombres vistos en music.youtube.com el 21 de diciembre de 2026. */
(() => {
  const { prueba, espera, igual, cierto, corre } = Pruebas;
  const escena = document.getElementById('escena');
  const CAMPOS = ['type', 'videoId', 'title', 'artist', 'album', 'artUrl', 'duration', 'position', 'playing', 'volume', 'muted',
    'liked', 'disliked', 'expanded', 'dressed', 'repeat', 'shuffle', 'ad', 'itag', 'premiumFormats', 'signedIn', 'subscriber', 'account', 'isVideo', 'bitrate', 'path', 'list', 'download'];
  const URL_AUDIO = 'https://rr1.googlevideo.com/videoplayback?sig=SECRETO';

  function monta(op = {}) {
    const p = Object.assign({ id: 'abcdefghijk', titulo: 'Sal en los relojes', autor: 'Inés Valdarra', itags: [140, 251], tipo: 'MUSIC_VIDEO_TYPE_ATV',
      pos: 10, dur: 200, vol: 60, mudo: false, anuncio: false, pausado: true, codecs: 'av01 (396) / opus (251)', idStats: null }, op.p);
    const llamadas = [], mensajes = [], navegado = [], asignado = [];
    escena.innerHTML = op.vacia ? '<p>Sin reproductor</p>' : '<ytmusic-app><div id="movie_player" class="html5-video-player"></div><ytmusic-player-bar>' +
      '<yt-icon-button class="previous-button"></yt-icon-button><yt-icon-button class="next-button"></yt-icon-button><yt-icon-button class="shuffle"></yt-icon-button>' +
      '<yt-icon-button class="repeat"></yt-icon-button><ytmusic-like-button-renderer like-status="INDIFFERENT"><button aria-pressed="false"></button></ytmusic-like-button-renderer>' +
      '</ytmusic-player-bar></ytmusic-app>';
    const mp = escena.querySelector('#movie_player');
    let v = null;
    if (mp) {
      v = document.createElement('video');
      Object.defineProperties(v, {
        paused: { get: () => p.pausado }, ended: { get: () => false }, duration: { get: () => p.anuncio ? 15 : p.dur },
        currentTime: { get: () => p.anuncio ? 3 : p.pos, set: x => { llamadas.push('video.currentTime=' + x); p.pos = x; } },
        play: { value: () => { llamadas.push('video.play'); if (p.rechaza) return Promise.reject(new DOMException('no', 'NotAllowedError')); p.pausado = false; return Promise.resolve(); } },
        pause: { value: () => { llamadas.push('video.pause'); p.pausado = true; } }
      });
      mp.append(v);
      if (p.anuncio) mp.classList.add('ad-showing');
      const apunta = (n, f) => { mp[n] = (...a) => { llamadas.push(n + (a.length ? ':' + a.join() : '')); return f && f(...a); }; };
      if (!op.sinMetodos) {
        Object.assign(mp, {
          getVideoData: () => ({ video_id: p.id, title: p.titulo, author: p.autor, list: p.lista, cpn: 'SECRETO' }),
          getPresentingPlayerType: () => p.anuncio ? 2 : 1,
          getCurrentTime: () => p.anuncio ? 0 : p.pos, getDuration: () => p.dur, getVolume: () => p.vol, isMuted: () => p.mudo,
          getStatsForNerds: () => ({ video_id_and_cpn: (p.idStats || p.id) + ' / SECRETO', codecs: p.codecs }),
          getPlayerResponse: () => ({
            videoDetails: { videoId: p.id, musicVideoType: p.tipo, thumbnail: { thumbnails: [{ url: 'https://i.ytimg.com/a.jpg', width: 60 }, { url: 'https://i.ytimg.com/b.jpg', width: 544 }] } },
            streamingData: p.itags ? { serverAbrStreamingUrl: URL_AUDIO, adaptiveFormats: p.itags.map(i => ({ itag: i, url: URL_AUDIO, averageBitrate: i * 1000 + 499 })) } : undefined
          })
        });
        apunta('playVideo', () => { if (!p.rechaza) { p.pausado = false; v.dispatchEvent(new Event('play')); } });
        apunta('pauseVideo', () => { p.pausado = true; v.dispatchEvent(new Event('pause')); });
        apunta('nextVideo'); apunta('previousVideo'); apunta('seekTo', s => { p.pos = s; v.dispatchEvent(new Event('seeked')); });
        apunta('setVolume', x => { p.vol = x; }); apunta('mute', () => { p.mudo = true; }); apunta('unMute', () => { p.mudo = false; });
      }
      if (op.revienta) for (const n of Object.keys(mp)) mp[n] = () => { throw new Error('roto'); };
      escena.querySelector('ytmusic-app').addEventListener('yt-navigate', e => {
        navegado.push(e.detail.endpoint);
        if (!op.navegaMal) lugar.href = 'https://music.youtube.com/nuevo';
      });
      escena.querySelectorAll('yt-icon-button,button').forEach(b => b.addEventListener('click', () => llamadas.push('clic:' + (b.className || 'like'))));
    }
    try { navigator.mediaSession.metadata = op.meta === null ? null : new MediaMetadata(op.meta || { title: p.titulo, artist: p.autor, album: 'Marea baja' }); } catch (e) { /* sin sesión */ }
    const lugar = Object.assign({ origin: 'https://music.youtube.com', pathname: '/watch', search: '?v=abcdefghijk', href: 'https://music.youtube.com/watch?v=abcdefghijk',
      assign: r => asignado.push(r) }, op.lugar);
    const w = { ipc: { postMessage: s => mensajes.push(JSON.parse(s)) }, ytcfg: { get: k => ({ LOGGED_IN: op.sesion, IS_SUBSCRIBER: op.paga, DATASYNC_ID: op.cuenta, DELEGATED_SESSION_ID: 'SECRETO' })[k] } };
    const oyentes = {}; w.addEventListener = (n, f) => { oyentes[n] = f; };
    w.self = w; w.top = op.enMarco ? {} : w;
    const html = escena.innerHTML;
    window.cargaPuente(w, lugar, { addEventListener() {} });
    return { p, w, oyentes, mp, v, llamadas, mensajes, navegado, asignado, lugar, html, orden: (cmd, x) => w.__croon.cmd(Object.assign({ cmd }, x)),
      estado: () => mensajes.filter(m => m.type === 'state').pop(), puentes: () => mensajes.filter(m => m.type === 'bridge').map(m => [m.ok, m.reason]) };
  }

  prueba('no hace nada en otro origen ni dentro de un marco', async () => {
    for (const op of [{ lugar: { origin: 'https://accounts.google.com' } }, { lugar: { origin: 'https://www.youtube.com' } }, { enMarco: true }]) {
      const e = monta(op); await espera(1500);
      igual(e.mensajes.length, 0, 'mensajes'); igual(typeof e.w.__croon, 'undefined', '__croon');
    }
  });

  prueba('envía el estado completo, con los campos del contrato', async () => {
    const e = monta({ sesion: true }); await espera(1200);
    igual(e.puentes(), [[true, null]], 'aviso de arranque');
    const s = e.estado();
    igual(Object.keys(s).sort(), CAMPOS.slice().sort(), 'campos');
    igual([s.videoId, s.title, s.artist, s.album, s.artUrl, s.duration, s.position, s.playing, s.volume, s.liked, s.ad, s.itag, s.premiumFormats, s.signedIn, s.isVideo, s.path],
      ['abcdefghijk', 'Sal en los relojes', 'Inés Valdarra', 'Marea baja', 'https://i.ytimg.com/b.jpg', 200, 10, false, 60, false, false, 251, false, true, false, '/watch'], 'valores');
  });

  prueba('ningún mensaje lleva URL de audio ni datos de sesión', async () => {
    const e = monta({ sesion: true, p: { itags: [141, 251], pausado: false } }); await espera(3000);
    e.orden('next'); e.orden('open', { path: '/search?q=x' }); await espera(500);
    const todo = JSON.stringify(e.mensajes);
    cierto(e.mensajes.length > 1, 'hay mensajes');
    cierto(!/googlevideo|videoplayback|SECRETO|cpn|sig=/i.test(todo), todo);
  });

  prueba('Premium solo se deduce de los formatos 141 o 774', async () => {
    for (const [itags, r] of [[[140, 251], false], [[141], true], [[251, 774], true], [null, null], [[], null]]) {
      const e = monta({ p: { itags } }); await espera(200); igual(e.estado().premiumFormats, r, JSON.stringify(itags));
    }
  });

  prueba('distingue las cuentas sin decir cuál es ni dar su identificador', async () => {
    const lee = async op => { const e = monta(op); await espera(200); cierto(!JSON.stringify(e.mensajes).includes('10987654321'), 'identificador'); const s = e.estado(); return [s.subscriber, s.account]; };
    const a = await lee({ sesion: true, paga: true, cuenta: '10987654321||' }), otra = await lee({ sesion: true, paga: true, cuenta: '10987654321||' });
    const b = await lee({ sesion: true, paga: false, cuenta: '10987654322||' });
    igual(a, otra); igual([a[0], b[0]], [true, false]); cierto(a[1] && b[1] && a[1] !== b[1], 'huellas');
    igual(await lee({ sesion: false, cuenta: '10987654321||' }), [null, '']); igual(await lee({ sesion: true }), [null, '']);
  });

  prueba('el formato que suena solo se da si es de esta canción', async () => {
    let e = monta({ p: { idStats: 'otroVideo01' } }); await espera(200); igual(e.estado().itag, null, 'de otra');
    e = monta({ p: { codecs: '' } }); await espera(200); igual(e.estado().itag, null, 'sin dato');
    e = monta({ p: { codecs: 'mp4a.40.2 (141)' } }); await espera(200); igual(e.estado().itag, 141, 'solo audio');
  });

  prueba('durante un anuncio rechaza siguiente, anterior, saltar y cambiar de canción', async () => {
    const e = monta({ p: { anuncio: true, pausado: false }, meta: { title: 'Compra ya', artist: 'Marca' } }); await espera(200);
    const s = e.estado();
    igual([s.ad, s.title, s.artist, s.itag, s.position, s.duration], [true, 'Sal en los relojes', 'Inés Valdarra', null, 0, 200], 'estado');
    e.orden('next'); e.orden('prev'); e.orden('seek', { position: 50 }); e.orden('open', { path: '/watch?v=zzzzzzzzzzz' }); e.orden('open', { path: '/settings' });
    await espera(3500);
    igual(e.llamadas, [], 'llamadas al reproductor'); igual(e.navegado, [], 'navegación'); igual(e.asignado, [], 'recargas');
    e.orden('toggle'); igual(e.llamadas, ['pauseVideo'], 'la pausa sí funciona');
  });

  prueba('sin saber si hay anuncio lo dice y no salta, no recarga ni silencia', async () => {
    const e = monta({ p: { pausado: false } }); await espera(200);
    const suelto = document.createElement('ytmusic-player'); suelto.append(e.v); escena.append(suelto); e.mp.remove(); await espera(1500);
    igual(e.estado().ad, null, 'desconocido'); e.llamadas.length = 0;
    e.orden('next'); e.orden('prev'); e.orden('seek', { position: 50 }); e.orden('open', { path: '/watch?v=zzzzzzzzzzz' }); e.orden('open', { path: '/settings' });
    await espera(3500); igual([e.llamadas, e.navegado, e.asignado], [[], [], []]);
  });

  prueba('durante un anuncio el volumen cambia, pero nunca llega a cero', async () => {
    const e = monta({ p: { anuncio: true, pausado: false } }); await espera(200);
    e.orden('volume', { value: 30 }); e.orden('volume', { value: 0 }); e.orden('volume', { value: 0.3 });
    igual(e.llamadas, ['setVolume:30', 'setVolume:1', 'setVolume:1']);
  });

  prueba('solo subir el volumen quita el silencio', async () => {
    const e = monta({ p: { mudo: true, vol: 60 } }); await espera(200);
    e.orden('volume', { value: 40 }); e.orden('volume', { value: 40 }); igual(e.llamadas, ['setVolume:40', 'setVolume:40'], 'bajar');
    e.orden('volume', { value: 45 }); igual(e.llamadas.slice(2), ['setVolume:45', 'unMute'], 'subir');
  });

  prueba('silencia solo si es seguro que no hay anuncio, y lo quita siempre', async () => {
    let e = monta(); await espera(200);
    e.orden('mute', { on: true }); igual(e.llamadas, ['mute']); await espera(200); igual([e.estado().muted, e.estado().volume], [true, 60], 'silenciado');
    e.orden('mute', { on: false }); igual(e.llamadas, ['mute', 'unMute']); await espera(200); igual(e.estado().muted, false, 'con sonido');
    e.llamadas.length = 0; for (const on of [undefined, null, 1, 0, 'true', '', {}]) e.orden('mute', { on }); igual(e.llamadas, [], 'no es sí ni no');
    e.orden('mute', { on: true }); e.orden('volume', { value: 70 }); igual(e.llamadas, ['mute', 'setVolume:70', 'unMute'], 'subir el volumen lo quita');
    e = monta({ p: { anuncio: true, mudo: true, pausado: false } }); await espera(200);
    e.orden('mute', { on: true }); igual(e.llamadas, [], 'anuncio'); igual(e.v.muted, false, 'tampoco el vídeo');
    e.orden('mute', { on: false }); igual(e.llamadas, ['unMute'], 'quitarlo durante el anuncio'); await espera(200); igual([e.estado().ad, e.estado().muted], [true, false]);
  });

  prueba('con la duda no silencia, y sin métodos usa el vídeo', async () => {
    let e = monta({ p: { pausado: false } }); await espera(200);
    const suelto = document.createElement('ytmusic-player'); suelto.append(e.v); escena.append(suelto); e.mp.remove(); await espera(1500);
    igual(e.estado().ad, null, 'desconocido'); e.llamadas.length = 0;
    e.orden('mute', { on: true }); igual([e.llamadas, e.v.muted], [[], false], 'duda');
    e.v.muted = true; e.orden('mute', { on: false }); igual(e.v.muted, false, 'quitarlo con la duda');
    e = monta({ sinMetodos: true }); await espera(200);
    e.orden('mute', { on: true }); igual(e.v.muted, true, 'vídeo'); await espera(200); igual(e.estado().muted, true);
    e.mp.classList.add('ad-showing'); e.orden('mute', { on: false }); igual(e.v.muted, false, 'quitarlo');
    e.orden('mute', { on: true }); igual(e.v.muted, false, 'anuncio sin métodos');
  });

  prueba('dice desde qué lista suena, solo si es un identificador', async () => {
    const lee = async (lista, lugar) => { const e = monta({ p: { lista }, lugar }); await espera(200); return e.estado().list; };
    const en = (search, pathname = '/watch') => ({ pathname, search });
    igual(await lee('RDAMVM_ab-9'), 'RDAMVM_ab-9'); igual(await lee('a'.repeat(100)), 'a'.repeat(100), 'cien');
    for (const mala of ['a'.repeat(101), 'PL 1', 'PL&v=x', 'PLñ', '../x']) igual(await lee(mala, en('?v=x&list=PLbuena')), '', mala);
    igual(await lee(undefined), '', 'sin lista'); igual(await lee(7), '', 'no es texto');
    igual(await lee(undefined, en('?v=abcdefghijk&list=PLotra_1')), 'PLotra_1', 'de la dirección'); igual(await lee('', en('?list=PLotra_1')), 'PLotra_1', 'vacía');
    igual(await lee(undefined, en('?list=PL%2F1')), '', 'dirección mala'); igual(await lee(undefined, en('?list=PLotra_1', '/playlist')), '', 'fuera de /watch');
  });

  prueba('nunca recarga sola mientras suena', async () => {
    const e = monta({ navegaMal: true, p: { pausado: false } }); await espera(100);
    e.orden('open', { path: '/library' }); await espera(3500); igual(e.navegado.length, 1); igual(e.asignado, [], 'sonando');
    e.p.pausado = true; e.orden('open', { path: '/library' }); await espera(3000); igual(e.asignado, ['/library'], 'en pausa');
  });

  prueba('nota el principio y el final de un anuncio sin tocar nada', async () => {
    const e = monta({ p: { pausado: false } }); await espera(200);
    e.p.anuncio = true; e.mp.classList.add('ad-showing'); await espera(200); igual(e.estado().ad, true, 'empieza');
    e.p.anuncio = false; e.mp.classList.remove('ad-showing'); await espera(200); igual(e.estado().ad, false, 'acaba');
    igual(e.llamadas, [], 'llamadas');
  });

  prueba('los metadatos atrasados no se atribuyen a la canción nueva', async () => {
    const e = monta(); await espera(200);
    Object.assign(e.p, { id: 'nuevaCancio', titulo: 'Sal en los relojes', autor: 'Los Nortes' }); e.v.dispatchEvent(new Event('loadedmetadata')); await espera(200);
    igual([e.estado().videoId, e.estado().artist, e.estado().album], ['nuevaCancio', 'Los Nortes', null]);
    navigator.mediaSession.metadata = new MediaMetadata({ title: 'Sal en los relojes', artist: 'Los Nortes', album: 'Versiones' });
    e.v.dispatchEvent(new Event('playing')); await espera(200); igual(e.estado().album, 'Versiones');
  });

  prueba('sobrevive a una página sin reproductor y lo avisa', async () => {
    const e = monta({ vacia: true, meta: null });
    for (const c of ['toggle', 'play', 'pause', 'next', 'prev', 'like', 'shuffle', 'repeat']) e.orden(c);
    e.orden('seek', { position: 3 }); e.orden('volume', { value: 5 }); e.orden(undefined); e.w.__croon.cmd(null); e.w.__croon.cmd('x');
    await espera(23000);
    igual(e.puentes(), [[false, 'no-player']]); igual(e.estado().videoId, null); igual(e.estado().premiumFormats, null);
  });

  prueba('si todo lo que lee falla, da null y no lanza', async () => {
    const fallos = []; const oye = x => fallos.push(x.message); addEventListener('error', oye);
    const e = monta({ revienta: true, meta: null, sesion: undefined }); await espera(1500);
    const s = e.estado();
    igual([s.videoId, s.itag, s.premiumFormats, s.signedIn, s.isVideo, s.album], [null, null, null, null, null, null]);
    ['next', 'prev', 'toggle'].forEach(c => e.orden(c)); await espera(200);
    removeEventListener('error', oye); igual(fallos, [], 'errores');
  });

  prueba('open solo acepta rutas propias y usa la navegación de la página', async () => {
    const e = monta(); await espera(100);
    for (const path of ['//evil.com', 'https://evil.com', '/\\evil.com', 'javascript:alert(1)', '', null, 5, 'search', '/\t/evil.com']) e.orden('open', { path });
    await espera(3000); igual([e.navegado, e.asignado], [[], []], 'rechazadas');
    e.orden('open', { path: '/search?q=' + encodeURIComponent('sal & mar #1') }); await espera(3000);
    igual(e.navegado, [{ searchEndpoint: { query: 'sal & mar #1' } }]); igual(e.asignado, [], 'sin recargar');
    e.orden('open', { path: '/settings' }); igual(e.asignado, ['/settings']);
  });

  prueba('si la navegación interna no responde, recarga la ruta', async () => {
    const e = monta({ navegaMal: true }); await espera(100);
    e.orden('open', { path: '/library' }); await espera(3000); igual(e.asignado, ['/library']);
  });

  prueba('avisa cuando el navegador rechaza la reproducción, y cuando se arregla', async () => {
    const e = monta({ p: { rechaza: true } }); await espera(200);
    e.orden('play'); await espera(2000); igual(e.puentes(), [[true, null], [false, 'autoplay']]);
    e.p.rechaza = false; e.p.pausado = false; e.v.dispatchEvent(new Event('playing')); await espera(200);
    igual(e.puentes().pop(), [true, null]);
  });

  prueba('usa métodos del reproductor y, si faltan, los botones', async () => {
    let e = monta(); await espera(100);
    e.orden('next'); e.orden('prev'); e.orden('seek', { position: 42 }); e.orden('volume', { value: 250 }); e.orden('seek', { position: 'x' });
    igual(e.llamadas, ['nextVideo', 'previousVideo', 'seekTo:42,true', 'setVolume:100']);
    e.llamadas.length = 0; ['like', 'shuffle', 'repeat'].forEach(c => e.orden(c)); igual(e.llamadas, ['clic:like', 'clic:shuffle', 'clic:repeat']);
    e = monta({ sinMetodos: true }); await espera(100);
    e.orden('next'); e.orden('prev'); e.orden('seek', { position: 7 }); igual(e.llamadas, ['clic:next-button', 'clic:previous-button', 'video.currentTime=7']);
  });

  prueba('lee el modo de repetición del atributo, y null si no lo conoce', async () => {
    const e = monta(), b = escena.querySelector('ytmusic-player-bar'); await espera(200); igual(e.estado().repeat, null, 'sin atributo');
    for (const [v, r] of [['NONE', 'off'], ['ALL', 'all'], ['ONE', 'one'], ['RARO', null]]) { b.setAttribute('repeat-mode', v); await espera(200); igual(e.estado().repeat, r, v); }
  });

  prueba('lee si la reproducción aleatoria está activada, y null si la barra aún no dice nada', async () => {
    const e = monta(), b = escena.querySelector('ytmusic-player-bar'); await espera(200); igual(e.estado().shuffle, null, 'sin barra lista');
    b.setAttribute('repeat-mode', 'NONE'); await espera(200); igual(e.estado().shuffle, false, 'desactivada');
    b.setAttribute('shuffle-on', ''); await espera(200); igual(e.estado().shuffle, true, 'activada');
    b.removeAttribute('shuffle-on'); await espera(200); igual(e.estado().shuffle, false, 'otra vez desactivada');
  });

  prueba('como mucho un mensaje por segundo al sonar, y ninguno en pausa', async () => {
    const e = monta({ p: { pausado: false } });
    const reloj = setInterval(() => { if (!e.p.pausado) e.p.pos += 0.1; }, 100);
    await espera(1500); const a = e.mensajes.length; await espera(5000);
    const n = e.mensajes.length - a; cierto(n >= 3 && n <= 6, 'mensajes en 5 s: ' + n);
    e.orden('pause'); await espera(500); const b = e.mensajes.length; await espera(10000);
    clearInterval(reloj); igual(e.mensajes.length - b, 0, 'en pausa');
  });

  prueba('el aspecto de Croon se pone solo sin anuncios y se quita en cuanto sale uno', async () => {
    const e = monta(), hojas = document.adoptedStyleSheets.length; const puestas = () => document.adoptedStyleSheets.length - hojas;
    const css = 'ytmusic-player-bar { opacity: 0 }'; await espera(100);
    igual(e.mensajes[0], { type: 'hello' }, 'lo primero es saludar');
    e.orden('dress', { on: true, css }); igual(puestas(), 1, 'se viste mientras la página se monta');
    const app = escena.querySelector('ytmusic-app'); ['ytmusic-app-layout', 'ytmusic-nav-bar'].forEach(n => app.append(document.createElement(n)));
    const guia = document.createElement('div'); guia.id = 'guide-wrapper'; app.append(guia);
    e.orden('dress', { on: true, css }); igual(puestas(), 1, 'puesto'); await espera(200); igual(e.estado().dressed, true);
    e.p.anuncio = true; e.mp.classList.add('ad-showing'); await Promise.resolve(); await Promise.resolve(); igual(puestas(), 0, 'en el acto'); await espera(200); igual([puestas(), e.estado().dressed, e.estado().ad], [0, false, true], 'anuncio');
    e.p.anuncio = false; e.mp.classList.remove('ad-showing'); await espera(200); igual(puestas(), 1, 'vuelve');
    guia.remove(); e.v.dispatchEvent(new Event('playing')); await espera(200); igual(puestas(), 0, 'cambió la página'); app.append(guia);
    e.orden('dress', { on: false }); igual(puestas(), 0, 'apagado');
    e.orden('colors', { on: true, css: 'body { color: red }' }); igual(puestas(), 1, 'colores'); e.orden('dress', { on: true, css }); igual(puestas(), 2);
    e.p.anuncio = true; e.mp.classList.add('ad-showing'); await espera(200); igual(puestas(), 1, 'en el anuncio quedan solo los colores'); e.p.anuncio = false; e.mp.classList.remove('ad-showing'); await espera(200); igual(puestas(), 2);
    e.orden('colors', { on: true }); igual(puestas(), 2, 'no se repiten');
    const color = () => getComputedStyle(document.body).color, hoja = document.adoptedStyleSheets.slice(); igual(color(), 'rgb(255, 0, 0)');
    e.orden('colors', { on: true, css: 'body { color: blue }' }); igual([puestas(), color()], [2, 'rgb(0, 0, 255)'], 'otro tema, las mismas hojas'); cierto(document.adoptedStyleSheets.every((h, i) => h === hoja[i]), 'sin quitar ninguna');
    e.p.anuncio = true; e.mp.classList.add('ad-showing'); await espera(200); e.orden('colors', { on: true, css: 'body { color: lime }' }); igual([puestas(), color()], [1, 'rgb(0, 255, 0)'], 'también en un anuncio'); igual(e.llamadas, [], 'sin tocar el anuncio');
    e.p.anuncio = false; e.mp.classList.remove('ad-showing'); await espera(200); igual(puestas(), 2);
     e.orden('dress', { on: false }); e.orden('colors', { on: false }); igual(puestas(), 0);
    const f = monta({ sesion: false }); await espera(100); f.orden('dress', { on: true, css }); igual(puestas(), 1, 'también sin sesión'); f.orden('dress', { on: false });
    const g = monta(); await espera(100); g.orden('dress', { on: true, css }); igual(puestas(), 1); await espera(22000); igual(puestas(), 0, 'las piezas no llegaron'); igual(e.llamadas, [], 'no toca el reproductor');
  });

  prueba('con la barra nueva de YouTube Music tampoco hay dos reproductores, y los mandos funcionan', async () => {
    const e = monta(), css = 'ytmusic-miniplayer { opacity: 0 }'; escena.querySelector('ytmusic-player-bar').remove();
    const app = escena.querySelector('ytmusic-app'), boton = (clase, dentro) => '<div class="' + clase + '">' + (dentro || '<button aria-pressed="false"></button>') + '</div>';
    app.insertAdjacentHTML('beforeend', '<ytmusic-app-layout></ytmusic-app-layout><ytmusic-nav-bar></ytmusic-nav-bar><div id="guide-wrapper"></div><ytmusic-miniplayer>' +
      boton('ytmusicPlayerControlsShuffleButton') + boton('ytmusicPlayerControlsRepeatButton') + boton('ytMusicMiniPlayerMenuButton') +
      '<like-button-view-model><button aria-pressed="false"></button></like-button-view-model><dislike-button-view-model><button aria-pressed="false"></button></dislike-button-view-model></ytmusic-miniplayer>' +
      '<ytmusic-player-queue></ytmusic-player-queue><ytmusic-popup-container><tp-yt-iron-dropdown></tp-yt-iron-dropdown></ytmusic-popup-container>');
    let q = { items: [], repeatMode: 'NONE', shuffleEnabled: false }; escena.querySelector('ytmusic-player-queue').queue = { store: { store: { getState: () => ({ entities: {}, queue: q }) } } };
    const mini = escena.querySelector('ytmusic-miniplayer'), de = s => mini.querySelector(s + ' button'), hechos = [];
    const puestas = () => document.adoptedStyleSheets.filter(h => h.cssRules[0].selectorText === 'ytmusic-miniplayer').length;      // el puente de otra prueba también puede vestirse
    mini.addEventListener('click', x => hechos.push(x.target === mini ? 'ampliar' : x.target.parentElement.className || x.target.parentElement.localName));
    e.orden('dress', { on: true, css }); await espera(22000); igual(puestas(), 1, 'sigue vestida pasados los 20 s');
    const lee = () => { const s = e.estado(); return [s.dressed, s.liked, s.disliked, s.repeat, s.shuffle]; }; igual(lee(), [true, false, false, 'off', false]);
    q = Object.assign({}, q, { repeatMode: 'ONE', shuffleEnabled: true }); de('like-button-view-model').setAttribute('aria-pressed', 'true'); await espera(200); igual(lee(), [true, true, false, 'one', true], 'se entera en pausa');
    de('like-button-view-model').setAttribute('aria-pressed', 'false'); de('dislike-button-view-model').setAttribute('aria-pressed', 'true'); await espera(200); igual(lee().slice(1, 3), [false, true]);
    ['like', 'dislike', 'shuffle', 'repeat', 'expand'].forEach(c => e.orden(c)); igual(hechos, ['like-button-view-model', 'dislike-button-view-model', 'ytmusicPlayerControlsShuffleButton', 'ytmusicPlayerControlsRepeatButton', 'ampliar']);
    const d = escena.querySelector('tp-yt-iron-dropdown'), b = de('.ytMusicMiniPlayerMenuButton'); d.close = () => { d.opened = false; }; b.addEventListener('click', () => { d.opened = true; d.positionTarget = b; });
    e.orden('menu', { at: 0.25 }); igual(d.opened, true, 'menú'); e.orden('menu', { at: 0.25 }); igual(d.opened, false, 'se cierra');
    e.p.anuncio = true; e.mp.classList.add('ad-showing'); await espera(200); igual(puestas(), 0, 'anuncio'); hechos.length = 0; e.orden('dislike'); igual(hechos, []);
    e.p.anuncio = false; e.mp.classList.remove('ad-showing'); await espera(200); igual(puestas(), 1, 'vuelve'); e.orden('dress', { on: false });
  });

  prueba('en un anuncio no se puede marcar «No me gusta»', async () => {
    const e = monta({ p: { anuncio: true } }), caja = document.createElement('div'), b = document.createElement('button');
    caja.id = 'button-shape-dislike'; caja.append(b); escena.querySelector('ytmusic-like-button-renderer').append(caja);
    let n = 0; b.addEventListener('click', () => n++); await espera(100); e.orden('dislike'); igual(n, 0);
    e.p.anuncio = false; e.mp.classList.remove('ad-showing'); e.orden('dislike'); igual(n, 1);
  });

  prueba('da la media real del formato que suena, y nada si no la sabe', async () => {
    let e = monta(); await espera(200); igual([e.estado().itag, e.estado().bitrate], [251, 251.5]);
    e = monta({ p: { codecs: 'opus (251, drc)' } }); await espera(200); igual(e.estado().itag, 251, 'con volumen estable');
    e = monta({ p: { itags: [140] } }); await espera(200); igual(e.estado().bitrate, null, 'formato sin media');
  });

  prueba('el menú se abre y se cierra con el mismo botón', async () => {
    const e = monta(); await espera(100);
    escena.insertAdjacentHTML('beforeend', '<ytmusic-popup-container><tp-yt-iron-dropdown></tp-yt-iron-dropdown></ytmusic-popup-container>');
    const barra = escena.querySelector('ytmusic-player-bar'), d = escena.querySelector('tp-yt-iron-dropdown');
    barra.insertAdjacentHTML('beforeend', '<ytmusic-menu-renderer><button></button></ytmusic-menu-renderer>');
    const b = barra.querySelector('ytmusic-menu-renderer button'); let abre = 0;
    d.close = () => { d.opened = false; }; b.addEventListener('click', () => { abre++; d.opened = true; d.positionTarget = b; });
    e.orden('menu', { at: 0.25 }); igual([abre, d.opened], [1, true]); igual(document.documentElement.getAttribute('croon-menu'), '25.00vw');
    e.orden('menu', { at: 0.25 }); igual([abre, d.opened], [1, false], 'se cierra');
    e.orden('menu'); e.orden('closeMenu'); igual([abre, d.opened], [2, false], 'clic en otro sitio');
    d.opened = true; d.positionTarget = document.body; e.orden('menu'); igual([abre, d.opened], [3, true], 'el de otra fila se cambia por el suyo');
  });

  prueba('prefiere la canción una vez por tema, solo si se pide y sin anuncios', async () => {
    const pon = () => { escena.insertAdjacentHTML('beforeend', '<ytmusic-av-toggle playback-mode="OMV_PREFERRED" audio-only-playback-available><button class="song-button"></button></ytmusic-av-toggle>');
      const c = { n: 0 }; escena.querySelector('.song-button').addEventListener('click', () => c.n++); return c; };
    let e = monta(), c = pon(); await espera(100); igual(c.n, 0, 'sin pedirlo');
    e.orden('songs', { on: true }); cierto(document.documentElement.hasAttribute('croon-cancion'), 'marca'); await espera(1300); igual(c.n, 1, 'una vez');
    e.p.id = 'zzzzzzzzzzz'; await espera(200); e.orden('like'); await espera(200); igual(c.n, 2, 'otro tema');
    e.orden('songs', { on: false }); cierto(!document.documentElement.hasAttribute('croon-cancion'), 'apagado');
    e = monta({ p: { anuncio: true } }); c = pon(); await espera(100); e.orden('songs', { on: true }); await espera(200);
    igual(c.n, 0, 'anuncio'); cierto(!document.documentElement.hasAttribute('croon-cancion'), 'el anuncio se ve');
  });

  prueba('cuenta las descargas de la página sin inventar nada', async () => {
    const clave = id => encodeURIComponent(btoa('\x12' + String.fromCharCode(id.length) + id + ' \x01(\x01'));
    const A = 'aaaaaaaaaaa', B = 'bbbbbbbbbbb', C = 'ccccccccccc', D = 'ddddddddddd';
    const e = monta(); escena.insertAdjacentHTML('beforeend', '<ytmusic-player-queue></ytmusic-player-queue>');
    let ent = {}; escena.querySelector('ytmusic-player-queue').queue = { store: { store: { getState: () => ({ entities: ent }) } } };
    const llegan = () => e.mensajes.filter(m => m.type === 'downloads'); await espera(1200); igual(llegan().length, 0, 'sin descargas no dice nada');
    const media = (h, t) => ({ streamsProgress: [{ numBytesDownloaded: String(h), numTotalBytes: String(t) }] });
    ent = { musicTrackDownloadMetadataEntity: { [clave(A)]: {}, [clave(B)]: {}, [clave(C)]: {}, [clave(D)]: {} },
      musicTrack: { [clave(A)]: { title: 'Uno', artistNames: 'Ana' } }, transfer: { [clave(A)]: { transferState: 'TRANSFER_STATE_TRANSFERRING' }, [clave(B)]: { transferState: 'TRANSFER_STATE_COMPLETE' }, [clave(D)]: { transferState: 'TRANSFER_STATE_COMPLETE' } },
      offlineVideoStreams: { [clave(A)]: media(40, 100) }, downloadStatusEntity: { [clave(D)]: { downloadState: 'DOWNLOAD_STATE_USER_DELETED' } } };
    await espera(6000); const m = llegan().pop();
    igual([m.total, m.done, m.failed, m.progress], [3, 1, 0, 0.467]); igual(m.items.map(i => [i.id, i.state, i.progress]), [[A, 'active', 0.4], [C, 'waiting', 0], [B, 'done', 1]]); igual([m.items[0].title, m.items[0].artist], ['Uno', 'Ana']);
    const n = llegan().length; await espera(1500); igual(llegan().length, n, 'sin cambios no repite');
  });

  prueba('dice si la canción está descargada y le pide a la página descargarla o quitarla', async () => {
    const clave = (id, t = '\x78') => encodeURIComponent(btoa('\x12' + String.fromCharCode(id.length) + id + ' ' + t + '(\x01')), ID = 'abcdefghijk';
    const e = monta({ paga: true, p: { pausado: false } }); escena.insertAdjacentHTML('beforeend', '<ytmusic-player-queue></ytmusic-player-queue>');
    let ent = {}; escena.querySelector('ytmusic-player-queue').queue = { store: { store: { getState: () => ({ entities: ent }) } } };
    const hechos = [], crea = document.createElement; let dentro = null;
    document.createElement = function (n) { const f = crea.apply(document, arguments); if (n === 'ytmusic-menu-service-item-download-renderer') f.sendOfflineAction = () => { dentro = !!f.closest('ytmusic-app'); const o = f.data.serviceEndpoint.offlineVideoEndpoint; hechos.push([o.videoId, o.action]); }; return f; };
    try {
      const pide = (on, id = ID) => { hechos.length = 0; e.orden('download', { on, id }); return hechos.slice(); }, como = async () => { await espera(2200); const d = e.estado().download; return d && [d.state, d.progress, d.inList]; };
      const pone = (transferState, x) => { ent = Object.assign({ musicTrackDownloadMetadataEntity: { [clave(ID)]: {} }, transfer: { [clave(ID)]: { transferState } }, offlineVideoStreams: { [clave(ID)]: { streamsProgress: [{ numBytesDownloaded: '1', numTotalBytes: '4' }] } } }, x); };
      igual(await como(), ['none', 0, false]); igual(pide(true), [[ID, 'ACTION_ADD']]); cierto(dentro, 'dentro de la app'); cierto(!escena.querySelector('ytmusic-menu-service-item-download-renderer'), 'no deja nada'); igual(pide(false), []); igual(pide(true, 'otracancion'), [], 'otra canción'); igual(pide('si'), []);
      pone('TRANSFER_STATE_TRANSFERRING'); igual(await como(), ['active', 0.25, false]); igual(pide(true), []); igual(pide(false), [[ID, 'ACTION_REMOVE']]);
      pone('TRANSFER_STATE_FAILED'); igual(pide(true), [[ID, 'ACTION_RETRY']]); pone('TRANSFER_STATE_PAUSED_BY_USER'); igual(pide(true), [[ID, 'ACTION_RESUME']]);
      pone('TRANSFER_STATE_COMPLETE'); igual(await como(), ['done', 1, false]); igual(pide(false), [[ID, 'ACTION_REMOVE']]);
      pone('TRANSFER_STATE_COMPLETE', { musicPlaylistDownloadMetadataEntity: { [clave('PLlista')]: {} }, musicPlaylist: { [clave('PLlista', '\x18')]: { tracks: [clave(ID, '\x1c')] } } }); igual(await como(), ['done', 1, true]); igual(pide(false), [], 'vino con una lista');
      ent = { offlineabilityEntity: { [encodeURIComponent(btoa('\x12\x0d\n\x0b' + ID + ' \xf6\x01(\x01'))]: { addToOfflineButtonState: 'ADD_TO_OFFLINE_BUTTON_STATE_DISABLED' } } }; igual(await como(), ['unavailable', 0, false]); igual(pide(true), []);
      ent = {}; e.p.anuncio = true; e.mp.classList.add('ad-showing'); igual(pide(true), [], 'anuncio'); igual(await como(), null, 'anuncio');
    } finally { delete document.createElement; }
    const g = monta({ paga: false }); escena.insertAdjacentHTML('beforeend', '<ytmusic-player-queue></ytmusic-player-queue>'); escena.querySelector('ytmusic-player-queue').queue = { store: { store: { getState: () => ({ entities: {} }) } } }; await espera(1200); igual(g.estado().download, null, 'sin Premium');
  });

  prueba('«Ver» en el aviso de una descarga abre la lista de Croon, y los demás avisos siguen igual', async () => {
    const e = monta(); escena.insertAdjacentHTML('beforeend', '<yt-notification-action-renderer><tp-yt-paper-toast><yt-button-renderer><button><span>View</span></button></yt-button-renderer></tp-yt-paper-toast></yt-notification-action-renderer><yt-button-renderer id="suelto"><button></button></yt-button-renderer>');
    const b = escena.querySelector('yt-notification-action-renderer yt-button-renderer'), suelto = escena.querySelector('#suelto'); let cerrados = 0;
    escena.querySelector('tp-yt-paper-toast').close = () => { cerrados++; };
    const a = id => ({ navigationEndpoint: { browseEndpoint: { browseId: id } } }), pide = () => e.mensajes.filter(m => m.type === 'showDownloads').length;
    const clic = target => { let frenado = 0; e.oyentes.click({ target, preventDefault() { frenado++; }, stopImmediatePropagation() { frenado++; } }); return frenado; };
    b.data = a('FEmusic_offline'); igual([clic(b.querySelector('span')), pide(), cerrados], [2, 1, 1]);
    b.data = a('FEmusic_home'); igual([clic(b.querySelector('span')), pide()], [0, 1], 'otro destino'); b.data = null; igual([clic(b), pide()], [0, 1], 'sin datos');
    suelto.data = a('FEmusic_offline'); igual([clic(suelto.firstChild), pide(), clic(document), cerrados], [0, 1, 0, 1], 'fuera de un aviso');
  });

  prueba('cuenta la cola y salta en ella, nunca durante un anuncio', async () => {
    const t = s => ({ runs: [{ text: s }] }), foto = w => ({ url: 'https://i.ytimg.com/' + w + '.jpg', width: w });
    const c = (id, n) => ({ playlistPanelVideoRenderer: { videoId: id, title: t(n), shortBylineText: { runs: [{ text: 'Ana' }, { text: ' y ' }, { text: 'Leo' }] }, lengthText: t('3:34'), thumbnail: { thumbnails: [foto(40), foto(400), foto(120)] }, navigationEndpoint: { params: 'SECRETO' } } });
    const e = monta({ p: { pausado: false } }), hechos = [], llegan = () => e.mensajes.filter(m => m.type === 'queue'); escena.insertAdjacentHTML('beforeend', '<ytmusic-player-queue></ytmusic-player-queue>');
    let q = { items: [], selectedItemIndex: -1 }; escena.querySelector('ytmusic-player-queue').queue = { store: { store: { getState: () => ({ entities: {}, queue: q }), dispatch: a => hechos.push(a) } } };
    await espera(1200); igual(llegan().length, 0, 'vacía no dice nada');
    q = { selectedItemIndex: 0, items: [c('aaaaaaaaaaa', 'Uno'), { otraCosa: {} }, { playlistPanelVideoWrapperRenderer: { primaryRenderer: c('bbbbbbbbbbb', 'Dos'), counterpart: [] } }, c('aaaaaaaaaaa', 'Uno')] };
    await espera(1200); const m = llegan().pop(); igual([m.current, m.items.map(i => [i.index, i.id, i.title])], [0, [[0, 'aaaaaaaaaaa', 'Uno'], [2, 'bbbbbbbbbbb', 'Dos'], [3, 'aaaaaaaaaaa', 'Uno']]]);
    igual([m.items[0].artist, m.items[0].length, m.items[0].artUrl], ['Ana y Leo', '3:34', 'https://i.ytimg.com/120.jpg']); cierto(!JSON.stringify(m).includes('SECRETO'));
    q = Object.assign({}, q); await espera(1200); igual(llegan().length, 1, 'sin cambios no repite');
    const salta = (index, id) => { hechos.length = 0; e.orden('jump', { index, id }); return hechos.map(a => [a.type, a.payload]); };
    igual(salta(3, 'aaaaaaaaaaa'), [['SET_INDEX', 3]], 'repetida: manda el sitio'); igual(salta(1, 'bbbbbbbbbbb'), [['SET_INDEX', 2]], 'se movió'); igual(salta(0, 'aaaaaaaaaaa'), [], 'ya suena'); igual(salta(2, 'zzzzzzzzzzz'), [], 'ya no está'); igual(salta(2), [], 'sin identificador');
    e.p.anuncio = true; e.mp.classList.add('ad-showing'); igual(salta(2, 'bbbbbbbbbbb'), [], 'anuncio');
  });

  prueba('sin que se lo pidan no cambia la página', async () => {
    const e = monta({ p: { pausado: false } }); const estilos = document.styleSheets.length;
    await espera(3000); igual(escena.innerHTML, e.html); igual(document.styleSheets.length, estilos);
  });

  corre(t => { document.getElementById('resultado').textContent = t; });
})();
