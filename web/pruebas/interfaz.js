/* Pruebas de web/ui dentro de un marco con tamaño exacto. */
(() => {
  const { prueba, espera, igual, cierto, corre } = Pruebas;
  const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)];
  const ID = 'abcdefghijk';
  const da = m => window.croon.receive(m);
  const base = { type: 'state', videoId: ID, title: 'Sal en los relojes', artist: 'Inés Valdarra', album: 'Marea baja', artUrl: '', duration: 200, position: 30,
    playing: false, volume: 60, muted: false, liked: false, ad: false, itag: 141, premiumFormats: true, signedIn: true, isVideo: false, path: '/watch' };
  const estado = x => da(Object.assign({}, base, x));
  const plan = p => da({ type: 'plan', plan: p });
  const letra = x => da(Object.assign({ type: 'lyrics', videoId: ID, kind: 'synced', lines: [[10, 'uno'], [20, 'dos'], [40, 'tres']], text: '' }, x));
  const ir = v => $('[data-ir=' + v + ']').click();
  const zonas = () => enviados.filter(m => m.type === 'layout'), zona = () => zonas().pop();
  const ordenes = () => enviados.filter(m => m.type === 'cmd');
  const limpia = () => { enviados.length = 0; };
  const tecla = (t, x) => (x && x.en || document.body).dispatchEvent(new KeyboardEvent('keydown', Object.assign({ key: t, code: t === ' ' ? 'Space' : t, bubbles: true, cancelable: true }, x)));
  const oculto = e => e.hidden || getComputedStyle(e).display === 'none';
  // Con --dump-dom puede no haber cuadros y el suceso resize no llega solo: se espera al tamaño y se avisa.
  const tamano = async (w, h) => {
    parent.postMessage({ tam: [w, h] }, '*');
    for (let i = 0; i < 100 && (innerWidth !== w || innerHeight !== h); i++) await espera(20);
    dispatchEvent(new Event('resize')); await espera(20);
  };
  const AJUSTES = { hotkeys: { toggle: 'Ctrl+Alt+F9', next: 'Ctrl+Alt+F10', prev: 'Ctrl+Alt+F8', volumeUp: 'Ctrl+Alt+F12', volumeDown: 'Ctrl+Alt+F11', like: 'Ctrl+Alt+F7' }, lyrics: true, tray: false, language: 'es' };
  const conAjustes = x => da({ type: 'settings', settings: Object.assign({}, AJUSTES, x), hotkeyErrors: [] });
  // La misma prueba en cada idioma: el inglés y el español no miden lo mismo.
  const enIdiomas = (n, f) => ['en', 'es'].forEach(language => prueba(n + ' [' + language + ']', async () => {
    AJUSTES.language = language; conAjustes(); igual(document.documentElement.lang.slice(0, 2), language);
    try { await f(language); } finally { AJUSTES.language = 'es'; conAjustes(); }
  }));
  const manda = tipo => enviados.filter(m => m.type === tipo);
  const boton = t => $$('#pantalla button').find(b => b.offsetWidth && b.textContent === t);
  const interruptor = t => $$('#pantalla [role=switch]').find(b => b.textContent.includes(t));

  prueba('al empezar avisa y reserva el sitio de la página', () => {
    igual(enviados.filter(m => m.type === 'ready').length, 1); cierto(zona().visible === true, 'visible'); cierto(zona().w > 400, 'ancho');
    igual($('#aviso').textContent, 'Opening YouTube Music', 'sin ajustes, en inglés'); igual(document.documentElement.lang, 'en');
  });

  prueba('la letra viene apagada y solo se enciende a mano', () => {
    const con = x => da({ type: 'settings', settings: Object.assign({}, AJUSTES, x), hotkeyErrors: [] });
    cierto(oculto($('#rio')), 'antes de tener ajustes'); con({ lyrics: undefined }); estado(); letra();
    cierto(oculto($('#rio')), 'sin elegir'); igual($$('#versos li').length, 0); const baja = zona().h;
    ir('letra'); cierto(/está apagada/.test($('#pantalla').textContent), 'pantalla'); ir('oficial'); limpia();
    $('#b-letra').click(); igual(enviados.filter(m => m.type === 'settings.set').pop().settings.lyrics, true); igual($('#b-letra').getAttribute('aria-pressed'), 'true');
    letra(); cierto(!oculto($('#rio')), 'encendida'); igual($$('#versos li').length, 3); cierto($('#versos li').offsetWidth > 0, 'medida'); cierto(zona().h < baja, 'la página cede la franja');
    $('#b-letra').click(); cierto(oculto($('#rio')), 'apagada'); igual(zona().h, baja);
    estado({ ad: true }); cierto(!$('#rio').hidden, 'un anuncio se avisa igual'); estado(); cierto(oculto($('#rio')), 'y se quita');
    da({ type: 'bridge', ok: false, reason: 'no-player' }); cierto(!oculto($('#rio')) && !oculto($('#reintentar')), 'un fallo también'); da({ type: 'bridge', ok: true, reason: null });
    con({}); letra();
  });

  prueba('la zona nunca pisa barra, pantalla ni croon, y respeta el mínimo', async () => {
    da({ type: 'settings', settings: AJUSTES, hotkeyErrors: [] }); estado(); letra();
    for (const [w, h] of [[1440, 900], [1100, 700], [900, 600]]) {
      await tamano(w, h); igual([innerWidth, innerHeight], [w, h], 'tamaño');
      for (const p of ['premium', 'free', 'unknown', 'signedOut']) for (const v of ['oficial', 'letra', 'historial', 'ajustes']) {
        plan(p); ir(v); await espera(5);
        const z = zona(), donde = [w, h, p, v].join(' ');
        if (z.visible) {
          for (const s of ['#barra', '#pantalla', '#croon']) {
            const e = $(s); if (oculto(e)) continue;
            const r = e.getBoundingClientRect();
            cierto(z.x >= r.right || z.x + z.w <= r.left || z.y >= r.bottom || z.y + z.h <= r.top, donde + ' pisa ' + s + ' ' + JSON.stringify(z));
          }
          cierto(z.x >= 0 && z.y >= 0 && z.x + z.w <= w && z.y + z.h <= h, donde + ' se sale');
          cierto(z.w >= 400 && z.h >= 300, donde + ' mide ' + z.w + 'x' + z.h);
        }
        igual(z.visible, p !== 'premium' || v === 'oficial', donde + ' visible');
      }
    }
    await tamano(1440, 900); ir('oficial'); plan('unknown');
  });

  prueba('la página solo se oculta con Premium confirmado, y vuelve si deja de estarlo o sale un anuncio', () => {
    ir('letra'); limpia();
    for (const p of ['free', 'signedOut', 'unknown', 'PREMIUM', null, 'gold']) plan(p);
    estado({ premiumFormats: true }); cierto(zonas().every(z => z.visible), 'sin confirmar');
    plan('premium'); igual(zona().visible, false, 'premium');
    estado({ ad: true }); igual(zona().visible, true, 'anuncio');
    estado(); igual(zona().visible, false); plan('unknown'); igual(zona().visible, true, 'vuelve'); ir('oficial');
  });

  prueba('un anuncio bloquea siguiente, anterior y saltar', () => {
    da({ type: 'history', items: [{ videoId: 'otraotraotr', title: 'x', artist: 'y', artUrl: '', playedAt: 1 }] });
    estado(); letra(); estado({ ad: true, playing: true }); limpia();
    igual($('#tiempo').textContent, 'Anuncio'); cierto($('#aviso').textContent.startsWith('Anuncio'), 'aviso');
    ['next', 'prev'].forEach(o => { const b = $('[data-orden=' + o + ']'); cierto(b.disabled, o); b.disabled = false; b.click(); });
    tecla('ArrowRight'); tecla('ArrowLeft'); tecla('End', { en: $('#linea') }); $('#versos button').click();
    const r = $('#linea').getBoundingClientRect();
    ['pointerdown', 'pointerup'].forEach(n => $('#linea').dispatchEvent(new PointerEvent(n, { clientX: r.left + 300, clientY: r.top + 5, button: 0, bubbles: true })));
    ir('letra'); $$('.letra button').forEach(b => b.click()); ir('historial'); $$('.lista button').forEach(b => { b.disabled = false; b.click(); });
    igual(ordenes().filter(o => o.cmd !== 'closeMenu'), [], 'órdenes'); igual($('#linea').getAttribute('aria-disabled'), 'true');
    ir('oficial'); estado(); cierto(!$('[data-orden=next]').disabled, 'vuelve');
  });

  prueba('si no se sabe si hay anuncio, no salta ni oculta la página, y lo dice', () => {
    da({ type: 'history', items: [{ videoId: 'otraotraotr', title: 'x', artist: 'y', artUrl: '', playedAt: 1 }] });
    plan('premium'); estado(); letra(); ir('letra'); igual(zona().visible, false);
    for (const ad of [null, undefined, 'no']) {
      estado({ ad, playing: true }); igual($('#centro').className, 'junto', 'visible con ' + ad); cierto(/no sabe si hay un anuncio/.test($('#aviso').textContent), 'aviso');
      cierto($('[data-orden=next]').disabled && $('[data-orden=prev]').disabled && !$('#b-play').disabled, 'mandos'); limpia();
      tecla('ArrowRight'); $$('.letra button').forEach(b => { b.disabled = false; b.click(); });
      ir('historial'); $$('.lista button').forEach(b => { cierto(b.disabled, 'historial'); b.disabled = false; b.click(); }); igual(ordenes(), []); ir('letra');
    }
    estado(); da({ type: 'bridge', ok: false, reason: 'no-player' }); igual(zona().visible, true, 'sin puente');
    da({ type: 'bridge', ok: true, reason: null }); igual(zona().visible, false, 'vuelve'); ir('oficial'); plan('unknown');
  });

  prueba('en un anuncio el volumen no baja de 1', async () => {
    const pone = async v => { limpia(); $('#volumen').value = v; $('#volumen').dispatchEvent(new Event('input')); await espera(120); return ordenes().map(o => o.value); };
    for (const ad of [true, null]) { estado({ ad }); igual(await pone(0), [1], 'con ' + ad); igual(await pone(20), [20]); }
    estado(); igual(await pone(0), [0], 'sin anuncio'); await espera(1000);
  });

  prueba('los textos hostiles se muestran como texto', () => {
    const malo = '<img src=x onerror="window.pwn=1"><script>window.pwn=1<\/script>';
    const id = 'hostilhosti';
    estado({ videoId: id, title: malo, artist: malo, album: malo }); letra({ videoId: id, lines: [[1, malo], [2, 'b']] });
    igual($('#titulo').textContent, malo); igual($('#artista').textContent, malo + ', ' + malo); igual($('#versos button').textContent, malo);
    ir('letra'); igual($('#pantalla h2').textContent, malo); igual($('.letra button').textContent, malo);
    letra({ videoId: id, kind: 'plain', lines: [], text: malo }); igual($('.letra p').textContent, malo);
    ir('historial'); da({ type: 'history', items: [{ videoId: id, title: malo, artist: malo, artUrl: 'javascript:alert(1)', playedAt: 1766000000 }] });
    igual($('.lista strong').textContent, malo); igual($$('#pantalla script, #pantalla img, #mandos script, #versos img').length, 0, 'elementos');
    ir('ajustes'); da({ type: 'settings', settings: { hotkeys: { toggle: '<b>x</b>' }, lyrics: true, language: 'es' }, hotkeyErrors: [] });
    igual($('#t-toggle').textContent, '<b>x</b>'); ir('oficial'); igual(window.pwn, undefined);
  });

  prueba('la portada solo se carga desde https', () => {
    for (const u of ['http://i.ytimg.com/a.jpg', 'javascript:1', 'data:image/png;base64,AA', '//x.com/a.jpg', 5, null]) { estado({ artUrl: u }); igual($('#arte-img').getAttribute('src'), null, String(u)); }
    estado({ artUrl: 'https://imagen.invalid/a.jpg' }); igual($('#arte-img').getAttribute('src'), 'https://imagen.invalid/a.jpg'); estado();
  });

  prueba('lo desconocido no se presenta como un dato', () => {
    plan('unknown');
    for (const itag of [null, undefined, 999, '141']) { estado({ itag }); cierto(oculto($('#calidad')), 'calidad con ' + itag); }
    estado({ itag: 774, bitrate: 261.4 }); igual($('#calidad').textContent, 'Alta, 261 kbps'); estado({ itag: 140, bitrate: 129.5 }); igual($('#calidad').textContent, 'Normal, 130 kbps');
    estado({ itag: 249, bitrate: null }); igual($('#calidad').textContent, 'Baja', 'sin cifra no se inventa');
    estado({ isVideo: null, liked: null, itag: null });
    cierto(oculto($('#tipo')), 'tipo'); igual(document.body.dataset.color, 'estudio'); cierto(!/estudio/i.test($('#app').innerText), 'texto');
    igual($('[data-orden=like]').getAttribute('aria-pressed'), null); igual($('#cuenta').textContent, 'Plan sin confirmar');
    igual($('[data-orden=shuffle]').getAttribute('aria-pressed'), null, 'aleatorio');
  });

  prueba('repetir y mezclar muestran su modo real', () => {
    const b = $('[data-orden=repeat]'), s = $('[data-orden=shuffle]');
    for (const [repeat, pulsado, nombre, icono] of [['off', 'false', 'Repetir', '#i-repite'], ['all', 'true', 'Repetir todo', '#i-repite'], ['one', 'true', 'Repetir esta canción', '#i-repite-una'],
      [null, null, 'Cambiar repetición', '#i-repite'], [undefined, null, 'Cambiar repetición', '#i-repite'], ['ALL', null, 'Cambiar repetición', '#i-repite'], [true, null, 'Cambiar repetición', '#i-repite']]) {
      estado({ repeat }); igual([b.getAttribute('aria-pressed'), b.getAttribute('aria-label'), $('#u-repite').getAttribute('href')], [pulsado, nombre, icono], String(repeat));
    }
    for (const [shuffle, pulsado] of [[true, 'true'], [false, 'false'], [null, null], [undefined, null], ['true', null]]) {
      estado({ shuffle }); igual([s.getAttribute('aria-pressed'), s.getAttribute('aria-label')], [pulsado, 'Mezclar la cola'], String(shuffle));
    }
    const fondo = () => { s.getAnimations().forEach(a => a.finish()); return getComputedStyle(s).backgroundColor; };
    estado({ shuffle: false }); const apagado = fondo(); estado({ shuffle: true }); cierto(fondo() !== apagado, 'se ve activado'); estado();
  });

  prueba('el tipo de versión sale de las marcas del título', () => {
    const c = (title, r, isVideo = false) => { estado({ title, isVideo }); igual(document.body.dataset.color, r, title); igual(oculto($('#tipo')), r === 'estudio', title); };
    c('Sal (En vivo)', 'vivo'); c('Sal [Live at Wembley]', 'vivo'); c('Sal - Live', 'vivo'); c('Sal (Tramontana Remix)', 'remix'); c('Sal - Cover', 'cover');
    c('Sal (Official Video)', 'video'); c('Sal', 'video', true); c('Sal (Live)', 'vivo', true);
    c('Live Forever', 'estudio'); c('Oasis - Live Forever', 'estudio'); c('Live and Let Die (Remastered)', 'estudio'); c('Cover Me', 'estudio'); c('Sal (feat. Ana)', 'estudio'); c('Oliver (Recovery)', 'estudio');
  });

  prueba('la letra tardía de otra canción se ignora', () => {
    estado({ videoId: 'nuevanuevan' }); letra({ lines: [[1, 'vieja']] });
    igual($$('#versos li').length, 0); igual($('#aviso').textContent, 'Buscando la letra');
    letra({ videoId: 'nuevanuevan', lines: [[1, 'buena']] }); igual($('#versos').textContent, 'buena');
    estado(); igual($$('#versos li').length, 0, 'al cambiar'); letra({ kind: 'none', lines: [] }); igual($('#aviso').textContent, 'No hay letra para esta canción.');
    letra({ kind: 'error', lines: [] }); igual($('#aviso').textContent, 'No se pudo buscar la letra.');
  });

  prueba('los mensajes mal formados se ignoran', () => {
    estado(); letra(); const antes = $('#app').innerText;
    for (const m of [null, undefined, 5, '', '{', '[]', 'null', [], {}, { type: 5 }, { type: '__proto__' }, { type: 'constructor' }, { type: 'toString' }, { type: 'raro' }, { type: 'plan' }, { type: 'bridge' },
      { type: 'bridge', ok: 'no' }, { type: 'lyrics' }, { type: 'lyrics', videoId: ID, kind: 'x' }, { type: 'history' }, { type: 'settings' }, { type: 'settings', settings: 'x' }]) da(m);
    igual($('#app').innerText, antes);
    da({ type: 'state', videoId: {}, title: [], duration: 'x', position: NaN, volume: null, itag: {} }); igual($('#titulo').textContent, 'Nada suena todavía');
    estado({ position: 1e99, duration: 200 }); letra({ lines: [null, 5, ['x', 'y'], [3, 5], [-1, 'n'], [Infinity, 'z'], [5, 'sí']] }); igual($$('#versos li').map(l => l.textContent), ['n', 'sí']);
    igual(erroresPagina, []);
  });

  prueba('buscar y otras versiones abren la búsqueda oficial', () => {
    estado({ title: 'Sal & mar (En vivo) (feat. Ana)' }); limpia();
    $('#q').value = ' ¿sal/#? '; $('#busca').requestSubmit();
    ir('letra'); const nombres = $$('.otras button').map(b => b.textContent); $$('.otras button')[2].click();
    igual(ordenes().map(o => [o.cmd, o.path]), [['open', '/search?q=' + encodeURIComponent('¿sal/#?')], ['open', '/search?q=' + encodeURIComponent('Sal & mar (feat. Ana) Inés Valdarra cover')]]);
    igual(nombres, ['En vivo', 'Video', 'Cover', 'Remix']); igual($('[aria-current=page]').dataset.ir, 'oficial', 'enseña los resultados'); $('#q').value = '';
  });

  prueba('teclado: espacio, flechas y Ctrl+K, salvo al escribir', () => {
    estado({ position: 30 }); limpia();
    tecla(' '); tecla('ArrowRight'); tecla('ArrowLeft');
    igual(ordenes().map(o => [o.cmd, Math.round(o.position || 0)]), [['toggle', 0], ['seek', 35], ['seek', 30]]);
    tecla('k', { code: 'KeyK', ctrlKey: true }); igual(document.activeElement.id, 'q'); limpia();
    ['ArrowLeft', 'ArrowRight', ' '].forEach(t => tecla(t, { en: $('#q') })); tecla(' ', { en: $('[data-orden=next]') }); igual(ordenes(), []); $('#q').blur();
    $('#q').focus(); ocultaSimulada = true; document.dispatchEvent(new Event('visibilitychange')); ocultaSimulada = false; cierto(document.activeElement !== $('#q'), 'al minimizar suelta el buscador');
  });

  prueba('pulsar una línea salta a su tiempo', async () => {
    estado(); letra(); limpia(); $$('#versos button')[2].click(); igual(ordenes(), [{ type: 'cmd', cmd: 'seek', position: 40 }]); igual($('#versos .va').textContent, 'tres');
    ir('letra'); $$('.letra button')[1].click(); igual(ordenes().pop().position, 20); igual($('.letra .va').textContent, 'dos'); ir('oficial'); await espera(1300);
  });

  prueba('la posición avanza sola solo mientras suena', async () => {
    const t = () => Number($('#linea').getAttribute('aria-valuenow'));
    estado({ position: 50 }); await espera(1700); tecla('F13'); da({ type: 'plan', plan: 'free' }); igual(t(), 50, 'en pausa');
    estado({ position: 50, playing: true }); await espera(1700); plan('free'); cierto(t() >= 51 && t() <= 52, 'sonando ' + t());
    await espera(9000); plan('free'); cierto(t() <= 54, 'sin noticias no inventa ' + t());
    estado({ position: 0, playing: true, ad: true }); await espera(1200); plan('free'); igual(t(), 0, 'anuncio');
  });

  prueba('la animación se para en pausa, oculta o sin movimiento', () => {
    const pide = () => { const a = cuadros; estado({ playing: false }); estado({ playing: true }); return cuadros > a; };
    da({ type: 'settings', settings: AJUSTES, hotkeyErrors: [] }); estado(); letra();
    cierto(pide(), 'sonando se mueve');
    let a = cuadros; estado({ playing: false }); igual(cuadros, a, 'pausa');
    ocultaSimulada = true; document.dispatchEvent(new Event('visibilitychange')); cierto(!pide(), 'oculta'); ocultaSimulada = false;
    cambiaMovimiento(true); cierto(!pide(), 'menos movimiento'); cambiaMovimiento(false);
    conAjustes({ river: false }); cierto(pide(), 'un ajuste antiguo ya no cuenta');
    conAjustes({ lyrics: false }); cierto(!pide(), 'apagada'); conAjustes(); estado({ playing: false });
  });

  prueba('las líneas del río no se montan unas sobre otras', () => {
    estado(); letra({ lines: [[1, 'una línea bastante larga para el río'], [1.2, 'otra'], [1.3, 'y otra más']] });
    const r = $$('#versos li').map(l => l.getBoundingClientRect()); cierto(r[0].width > 50, 'ancho');
    cierto(r[0].right < r[1].left && r[1].right < r[2].left, 'separadas');
  });

  prueba('si el puente falla lo dice y apaga los mandos', () => {
    estado({ playing: true }); da({ type: 'bridge', ok: false, reason: 'no-player' });
    cierto(/no puede leer el reproductor/.test($('#aviso').textContent), 'aviso'); cierto($$('#mandos [data-orden]').every(b => b.disabled), 'mandos'); igual(zona().visible, true);
    for (const [reason, dice] of [['noAnswer', 'La página no responde a Croon. Mientras tanto, usa la propia página.'], ['crashed', 'La página se cerró por un fallo y se está recargando.'], ['crashedAgain', 'La página falla una y otra vez.'],
      ['googleSignIn', 'Google está pidiendo que inicies sesión. Mientras tanto, usa la propia página.'], ['outside', 'La página está fuera de YouTube Music. Mientras tanto, usa la propia página.']]) { da({ type: 'bridge', ok: false, reason }); igual($('#aviso').textContent, dice, reason); }
    for (const reason of ['raro', 'La página <b>x</b>', '__proto__', '', null, 5]) { da({ type: 'bridge', ok: false, reason }); cierto(/^Croon no puede leer el reproductor/.test($('#aviso').textContent), 'motivo ' + reason); }
    da({ type: 'bridge', ok: false, reason: 'autoplay' }); cierto(/Falta un clic/.test($('#aviso').textContent), 'autoplay'); cierto(!$('#b-play').disabled, 'puede probar');
    const boton = $('#reintentar');
    cierto(oculto(boton), 'con autoplay no hace falta'); da({ type: 'bridge', ok: false, reason: 'loadFailed', away: false });
    igual(boton.textContent, 'Reintentar'); igual($('#aviso').textContent, 'No se pudo abrir YouTube Music.'); limpia(); boton.click(); igual(enviados.filter(m => m.type === 'page.open'), [{ type: 'page.open', auto: false }]);
    limpia(); ir('oficial'); igual(enviados.filter(m => m.type === 'page.open'), [], 'en la página de música el botón no recarga');
    limpia(); window.dispatchEvent(new Event('online')); igual(enviados.filter(m => m.type === 'page.open'), [{ type: 'page.open', auto: true }], 'vuelve la conexión');
    da({ type: 'bridge', ok: false, reason: 'outside', away: true }); igual(boton.textContent, 'Volver a YouTube Music');
    ir('letra'); limpia(); ir('oficial'); igual(enviados.filter(m => m.type === 'page.open'), [], 'primero la enseña');
    ir('oficial'); igual(enviados.filter(m => m.type === 'page.open'), [{ type: 'page.open', auto: false }], 'después la carga');
    da({ type: 'bridge', ok: true, reason: null }); cierto(oculto(boton), 'sin fallo no hay botón'); estado(); cierto(!/puede leer/.test($('#aviso').textContent), 'recupera');
  });

  prueba('sin sesión pide entrar en la página oficial', () => {
    plan('signedOut'); estado({ videoId: null, title: '', artist: '', signedIn: false });
    igual($('#cuenta').textContent, 'Iniciar sesión'); cierto(/Inicia sesión con el botón de arriba/.test($('#aviso').textContent)); cierto(!$('input[type=password]')); plan('free');
  });

  prueba('ajustes: atajos, conflictos, interruptor y borrado con confirmación', () => {
    da({ type: 'settings', settings: AJUSTES, hotkeyErrors: [{ action: 'next', reason: 'inUse' }, { action: 'like', reason: 'invalid' }, { action: 'toggle', reason: 'repeated' }, { action: 'volumeUp', reason: 'altGr' }, null, 'prev', { action: 'prev' }] }); ir('ajustes');
    cierto(/Otro programa/.test($('#m-next').textContent), 'conflicto'); cierto(oculto($('#m-prev')), 'sin conflicto');
    cierto(/no es válida/.test($('#m-like').textContent), 'no válida'); cierto(/otra acción de Croon/.test($('#m-toggle').textContent), 'repetida'); cierto(/AltGr/.test($('#m-volumeUp').textContent), 'AltGr'); limpia();
    const pulsa = x => tecla(x.key, Object.assign({ en: $('#t-next') }, x)), guardados = () => enviados.filter(m => m.type === 'settings.set');
    $('#t-next').click(); pulsa({ key: 'n', code: 'KeyN' }); igual(guardados().length, 0, 'sin modificador');
    pulsa({ key: 'F9', code: 'F9', ctrlKey: true, altKey: true }); igual(guardados().length, 0, 'repetido'); cierto(/Ya lo usas/.test($('#m-next').textContent));
    pulsa({ key: 'Escape', code: 'Escape' }); igual($('#t-next').textContent, 'Ctrl+Alt+F10', 'Esc');
    $('#t-next').click(); for (const code of ['KeyQ', 'Digit2']) { pulsa({ key: '@', code, ctrlKey: true, altKey: true }); igual(guardados().length, 0, 'AltGr'); cierto(/AltGr/.test($('#m-next').textContent), 'explica AltGr'); }
    pulsa({ key: 'ñ', code: 'KeyN', ctrlKey: true, altKey: true, shiftKey: true });
    igual(guardados().pop().settings.hotkeys, Object.assign({}, AJUSTES.hotkeys, { next: 'Ctrl+Alt+Shift+N' })); igual($('#t-next').textContent, 'Ctrl+Alt+Shift+N');
    igual($$('[role=switch]').filter(b => /letra/i.test(b.textContent)).length, 1, 'un solo interruptor de letra'); cierto(!('river' in guardados().pop().settings), 'sin river');
    const cancion = interruptor('Reproducir la canción'); igual(cancion.getAttribute('aria-checked'), 'true', 'canción por defecto'); cancion.click(); igual(guardados().pop().settings.songs, false);
    const bandeja = interruptor('junto al reloj'); igual(bandeja.getAttribute('aria-checked'), 'false', 'apagado por defecto'); bandeja.click(); igual(guardados().pop().settings.tray, true); igual(bandeja.getAttribute('aria-checked'), 'true');
    cierto(/clic derecho.*Salir/.test($('#pantalla').textContent), 'dice cómo salir'); igual($$('#pantalla ol').length, 0, 'sin pasos');
    const viste = interruptor('aspecto de Croon'); igual(viste.getAttribute('aria-checked'), 'true', 'aspecto por defecto'); viste.click(); igual(guardados().pop().settings.dress, false); igual(viste.getAttribute('aria-checked'), 'false');
    limpia();
    boton('Vaciar historial').click(); igual(enviados.filter(m => m.type === 'history.clear').length, 0, 'pide confirmar'); boton('Cancelar').click(); boton('Vaciar historial').click();
    boton('Borrar todo').click(); igual(enviados.filter(m => m.type === 'history.clear').length, 1); da({ type: 'history', items: [] }); cierto(/está vacío/.test($('#pantalla').textContent));
    limpia(); boton('Abrir ajustes de YouTube Music').click(); igual(ordenes().map(o => o.path), ['/settings']); ir('oficial');
  });

  prueba('el botón de descarga dice cómo está la canción, la descarga y la quita en dos pasos', async () => {
    const b = $('#b-baja'), con = (state, x) => estado({ download: state && Object.assign({ state, progress: 0.386, inList: false }, x) }), pide = () => { limpia(); b.click(); return ordenes().map(o => [o.cmd, o.on, o.id]); }, icono = () => $('#u-baja').getAttribute('href');
    con(null); cierto(oculto(b), 'sin dato'); con('raro'); cierto(oculto(b)); con('none'); cierto(!oculto(b)); igual([b.title, icono()], ['Descargar esta canción', '#i-bajar']); igual(pide(), [['download', true, ID]]);
    con('active'); igual(b.title, 'Descargando, 38 %. Presiona para cancelar'); igual(pide(), [['download', false, ID]]); con('paused'); igual(pide(), [['download', true, ID]]); con('failed'); igual(pide(), [['download', true, ID]]);
    con('done'); igual(icono(), '#i-bajada'); igual(pide(), [], 'primero pregunta'); igual([b.title, icono()], ['Presiona otra vez para quitar la descarga', '#i-quitar']); con('done'); igual(icono(), '#i-quitar', 'un estado nuevo no lo borra'); igual(pide(), [['download', false, ID]]);
    con('done'); igual(pide(), []); estado({ videoId: 'otracancion', download: { state: 'done', progress: 1 } }); igual(icono(), '#i-bajada', 'otra canción'); igual(pide(), []); con('done'); 
    con('done', { inList: true }); cierto(b.disabled, 'vino con una lista'); con('unavailable'); cierto(b.disabled); estado({ ad: true, download: { state: 'none' } }); cierto(oculto(b), 'anuncio'); estado();
  });

  prueba('no me gusta, menú, cola y cuenta: enseñan la página y mandan su orden', () => {
    plan('premium'); estado({ disliked: true, expanded: true }); limpia();
    igual($('[data-orden=dislike]').getAttribute('aria-pressed'), 'true'); igual($('[data-orden=expand]').getAttribute('aria-pressed'), 'true');
    for (const o of ['dislike', 'menu', 'expand']) $('[data-orden=' + o + ']').click();
    $('#cuenta').click(); igual(ordenes().map(o => o.cmd), ['dislike', 'menu', 'expand', 'account']);
    ir('letra'); limpia(); $('[data-orden=expand]').click(); igual(ordenes(), [], 'ya estaba abierta: basta con enseñarla'); igual(zona().visible, true);
    estado({ expanded: false }); ir('letra'); limpia(); $('[data-orden=expand]').click(); igual(ordenes().map(o => o.cmd), ['expand']);
    estado({ ad: true }); cierto(['dislike', 'menu', 'expand'].every(o => $('[data-orden=' + o + ']').disabled), 'anuncio');
    estado({ disliked: null }); igual($('[data-orden=dislike]').getAttribute('aria-pressed'), null); plan('unknown');
  });

  prueba('las descargas se siguen en su pantalla y en la barra', () => {
    const b = $('[data-ir=descargas]'), d = x => da(Object.assign({ type: 'downloads', total: 3, done: 1, failed: 0, progress: 0.459, items: [{ id: 'a', title: '<b>Uno</b>', artist: 'Ana', state: 'active', progress: 0.38 }, { id: 'b', title: 'Dos', artist: '', state: 'waiting', progress: 0 }, { state: 'raro' }] }, x));
    ir('descargas'); cierto(/No hay descargas/.test($('#pantalla').textContent), 'vacía'); d();
    igual(b.textContent, 'Descargas 45 %'); cierto(b.classList.contains('baja')); cierto(/1 de 3 canciones descargadas/.test($('#pantalla').textContent));
    igual($$('.descargas li').map(l => l.querySelector('.como').textContent), ['Descargando, 38 %', 'En espera']); igual($('.descargas strong').textContent, '<b>Uno</b>');
    d({ done: 3, progress: 1, items: [] }); igual(b.textContent, 'Descargas'); cierto(!b.classList.contains('baja'));
    limpia(); ir('oficial'); da({ type: 'showDownloads' }); igual($('[aria-current=page]').dataset.ir, 'descargas', 'desde el aviso de la página'); igual(ordenes().filter(o => o.cmd === 'open'), [], 'la página no se mueve');
    $('#ver-descargas').click(); igual(ordenes().filter(o => o.cmd === 'open').map(o => o.path), ['/library/downloads']); d({ total: 0, done: 0, items: [] }); ir('oficial');
  });

  prueba('al recargar la página se olvida la canción y se le deja sitio', () => {
    plan('premium'); estado(); ir('letra'); igual(zona().visible, false); da({ type: 'loading' }); igual(zona().visible, true); igual($('#titulo').textContent, 'Un momento'); estado(); ir('oficial'); plan('unknown');
  });

  prueba('nunca hay dos reproductores: durante un anuncio solo queda el de YouTube', () => {
    da({ type: 'bridge', ok: true, reason: null }); plan('free'); ir('oficial'); estado({ dressed: true }); cierto(!oculto($('#croon')), 'canción'); const alto = zona().h;
    estado({ ad: true, dressed: false }); cierto(oculto($('#croon')), 'anuncio'); cierto(zona().h > alto && zona().visible, 'la página gana el sitio');
    estado({ ad: null, dressed: false }); cierto(oculto($('#croon')), 'sin saberlo no parpadea');
    estado({ dressed: true }); cierto(!oculto($('#croon')), 'vuelve'); da({ type: 'loading' }); cierto(!oculto($('#croon')), 'al cargar');
    da({ type: 'mini', on: true }); estado({ ad: true }); cierto(!oculto($('#croon')), 'en mini hace falta para salir'); da({ type: 'mini', on: false }); estado(); plan('premium');
  });

  prueba('si el inicio de sesión no avanza, dice qué hacer', () => {
    da({ type: 'bridge', ok: false, away: true, reason: 'signInHint' }); igual($('#aviso').textContent, 'Si ya confirmaste y no avanza, vuelve a YouTube Music.');
    igual($('#reintentar').textContent, 'Volver a YouTube Music'); cierto(!oculto($('#reintentar'))); da({ type: 'bridge', ok: true, reason: null });
  });

  prueba('el aviso de que algo suena se quita solo', async () => {
    da({ type: 'busy' }); cierto(/espera a que termine/.test($('#aviso').textContent)); await espera(5200); cierto(!/espera a que termine/.test($('#aviso').textContent));
  });

  prueba('Ajustes dice la versión, y nada si no la sabe', () => {
    da({ type: 'settings', settings: AJUSTES, hotkeyErrors: [], version: '9.8.7' }); ir('ajustes'); igual($('#version').textContent, 'Croon, versión 9.8.7'); cierto(!oculto($('#version')));
    da({ type: 'settings', settings: AJUSTES, hotkeyErrors: [], version: '<b>' }); cierto(oculto($('#version'))); ir('oficial');
  });

  prueba('los temas se eligen con el mouse y el teclado, y cambian al momento', async () => {
    const NOMBRES = ['fondo', 'hondo', 'relieve', 'texto', 'suave', 'tinta', 'realce', 'barra', 'estudio', 'video', 'vivo', 'cover', 'remix', 'neutro'];
    const hace = (id, fondo, x) => Object.assign({ id, name: 'Tema ' + id, light: false, outlined: false, colors: Object.assign(Object.fromEntries(NOMBRES.map(n => [n, '#101010'])), { fondo }) }, x);
    const temas = [hace('uno', '#112233'), hace('dos', '#445566'), hace('tres', '#eeeeee', { light: true, outlined: true }), hace('rojo', 'red'), hace('url', 'url(x)'), hace('<b>', '#111111'), hace('sin', '#111111', { colors: null }), null, 7];
    const con = (theme, x) => da(Object.assign({ type: 'settings', settings: Object.assign({}, AJUSTES, { theme }), hotkeyErrors: [], themes: temas }, x));
    const v = n => getComputedStyle(document.documentElement).getPropertyValue(n).trim(), muestras = () => $$('.temas [role=radio]'), marcada = () => $$('.temas [aria-checked=true]').map(b => b.dataset.tema);
    const elegidos = () => manda('settings.set').map(m => m.settings.theme), color = () => { const c = $('#base'), d = c.getContext('2d').getImageData(0, c.height / 2 | 0, c.width, 1).data; for (let i = 0; i < d.length; i += 4) if (d[i + 3]) return [...d.slice(i, i + 3)]; };
    const antes = $('#barra').offsetHeight; con('dos'); ir('ajustes');
    igual(muestras().map(b => b.textContent), ['Tema uno', 'Tema dos', 'Tema tres'], 'los mal formados no salen'); igual(marcada(), ['dos']); igual(v('--fondo'), '#445566');
    igual(getComputedStyle(document.body).backgroundColor, 'rgb(68, 85, 102)'); igual(getComputedStyle($('.temas i')).backgroundColor, 'rgb(17, 34, 51)', 'muestra'); igual($('.temas').getAttribute('role'), 'radiogroup');
    limpia(); const uno = muestras()[0]; uno.click(); igual(elegidos(), ['uno']); igual([v('--fondo'), v('--borde')], ['#112233', 'transparent'], 'sin esperar'); igual(marcada(), ['uno']);
    con('dos'); igual(v('--fondo'), '#112233', 'una respuesta vieja no lo cambia'); await espera(1050); con('uno'); cierto(muestras()[0] === uno, 'no se vuelve a montar');
    uno.focus(); igual(muestras().map(b => b.tabIndex), [0, -1, -1]); limpia(); estado(); const t = (k) => tecla(k, { en: document.activeElement });
    t('ArrowLeft'); igual([marcada()[0], document.activeElement.dataset.tema], ['tres', 'tres'], 'da la vuelta'); igual([v('--borde'), getComputedStyle(document.documentElement).colorScheme], ['#101010', 'light']);
    t('ArrowDown'); t('ArrowRight'); t('End'); t('Home'); igual(elegidos(), ['tres', 'uno', 'dos', 'tres', 'uno']); igual(ordenes(), [], 'las flechas no mueven la canción'); igual(muestras().map(b => b.tabIndex), [0, -1, -1]);
    limpia(); uno.click(); igual(elegidos(), [], 'ya estaba'); await espera(1050); con('uno');
    temas[1].colors.tinta = '#ff0000'; con('dos'); igual(color().map(n => n > 128), [true, false, false], 'la línea de tiempo también cambia'); con('nadie'); igual(marcada(), ['uno'], 'desconocido');
    con('dos', { themes: 'x' }); igual(marcada(), ['dos'], 'sin lista vale la de antes'); igual($('#barra').offsetHeight, antes, 'la barra no crece');
    estado({ ad: true }); const z = JSON.stringify(zona()); con('tres'); igual(v('--fondo'), '#eeeeee', 'durante un anuncio'); igual(JSON.stringify(zona()), z, 'y la página ni se mueve'); estado();
    da({ type: 'mini', on: true }); await tamano(420, 134); con('dos'); igual(getComputedStyle(document.body).backgroundColor, 'rgb(68, 85, 102)', 'modo mini'); da({ type: 'mini', on: false }); await tamano(1440, 900);
    igual(window.pwn, undefined); document.documentElement.removeAttribute('style'); da({ type: 'settings', settings: AJUSTES, hotkeyErrors: [] }); ir('oficial');
  });

  prueba('los atajos callan mientras se elige uno', () => {
    ir('ajustes'); const oye = () => enviados.filter(m => m.type === 'hotkeys.listen').map(m => m.on); limpia();
    $('#t-next').click(); igual(oye(), [true]); tecla('Escape', { en: $('#t-next') }); igual(oye(), [true, false]); $('#t-next').click(); ir('oficial'); igual(oye(), [true, false, true, false]);
  });

  prueba('un clic fuera cierra el menú de la página, y los tres puntos dicen dónde están', () => {
    estado(); limpia(); $('#titulo').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true })); igual(ordenes().map(o => o.cmd), ['closeMenu']); limpia();
    const b = $('[data-orden=menu]'); b.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true })); b.click(); const o = ordenes(); igual(o.map(x => x.cmd), ['menu']); cierto(o[0].at > 0.05 && o[0].at < 0.5, 'sitio ' + o[0].at);
  });

  enIdiomas('la barra de arriba cabe en la ventana más pequeña', async () => {
    da({ type: 'downloads', total: 2, done: 1, failed: 0, progress: 0.5, items: [] }); await tamano(900, 600);
    const n = $('#nav').getBoundingClientRect(), q = $('#busca').getBoundingClientRect(), c = $('#cuenta').getBoundingClientRect();
    cierto(n.right <= q.left && q.width >= 120 && c.right <= 900, JSON.stringify([n.right, q.left, q.width, c.right])); await tamano(1440, 900); da({ type: 'downloads', total: 0, done: 0, failed: 0, progress: 0, items: [] });
  });

  enIdiomas('el modo mini solo enseña los mandos, y la página si hace falta', async () => {
    da({ type: 'settings', settings: Object.assign({}, AJUSTES, { lyrics: false, pin: true }), hotkeyErrors: [] }); da({ type: 'bridge', ok: true, reason: null }); plan('premium'); estado(); ir('ajustes'); limpia();
    $('#b-mini').click(); igual(enviados.filter(m => m.type === 'mini').map(m => m.on), [true]); cierto(!$('#app').classList.contains('chico'), 'manda Rust');
    da({ type: 'mini', on: true }); await tamano(420, 134); igual(zona().visible, false, 'sin página'); cierto(oculto($('#barra')) && oculto($('#pantalla')), 'solo mandos');
    const cabe = () => { const v = [...$$('#mandos button'), $('#arte'), $('#ficha'), $('#volumen'), $('#linea')].filter(e => e.offsetWidth);
      const rs = v.map(e => [e.id || e.dataset.orden, e.getBoundingClientRect()]);
      rs.forEach(([n, r]) => cierto(r.left >= 0 && r.top >= 0 && r.right <= innerWidth && r.bottom <= innerHeight, n + ' se sale ' + JSON.stringify(r)));
      rs.forEach(([n, r], i) => rs.slice(i + 1).forEach(([k, q]) => cierto(r.right <= q.left + 1 || q.right <= r.left + 1 || r.bottom <= q.top + 1 || q.bottom <= r.top + 1, n + ' pisa ' + k)));
      return rs.length; };
    estado({ title: 'Un título larguísimoooooooooooooooooooooooooooooooooooooooo', artist: 'Artistas que tampoco caben de ninguna manera en la ventana' }); igual(cabe(), 12); cierto(!oculto($('#b-mudo')) && $('#volumen').offsetWidth >= 50, 'silenciar y volumen');
    estado({ ad: true }); igual(zona().visible, true, 'el anuncio se ve'); await tamano(640, 680); const z = zona(); cierto(z.w >= 400 && z.h >= 300, JSON.stringify(z)); cierto(!oculto($('#rio')), 'aviso'); cabe();
    estado(); igual(zona().visible, false, 'vuelve'); plan('free'); igual(zona().visible, true, 'cuenta gratuita'); plan('premium');
    da({ type: 'settings', settings: Object.assign({}, AJUSTES, { lyrics: true, pin: true }), hotkeyErrors: [] }); letra(); await tamano(420, 180); cierto(!oculto($('#rio')), 'letra'); cabe();
    limpia(); $('#b-fija').click(); igual(enviados.filter(m => m.type === 'settings.set').pop().settings.pin, false); igual($('#b-fija').getAttribute('aria-pressed'), 'false');
    tecla('m', { code: 'KeyM', ctrlKey: true }); igual(enviados.filter(m => m.type === 'mini').map(m => m.on), [false]);
    da({ type: 'mini', on: false }); await tamano(1440, 900); cierto(!oculto($('#barra')) && !oculto($('#pantalla')), 'todo vuelve'); ir('oficial'); plan('unknown'); da({ type: 'settings', settings: AJUSTES, hotkeyErrors: [] });
  });

  prueba('la cola se despliega en el modo mini, salta y se recoge', async () => {
    const items = [...Array(30)].map((_, i) => ({ index: i + 5, id: 'cancioncan' + String.fromCharCode(97 + i % 26), title: i ? 'Tema ' + i : '<b>x</b>', artist: 'Ana', length: '3:34', artUrl: 'javascript:1' }));
    const pideCola = () => enviados.filter(m => m.type === 'queue').map(m => m.on), b = $('#b-cola'), filas = () => $$('#cola button');
    da({ type: 'settings', settings: Object.assign({}, AJUSTES, { lyrics: false }), hotkeyErrors: [] }); da({ type: 'bridge', ok: true, reason: null }); plan('premium'); estado();
    da({ type: 'queue', current: 15, items: [...items, null, { id: 'sinsitiosin' }, { index: 3 }] }); cierto(oculto(b) && oculto($('#cola')), 'en grande no está');
    da({ type: 'mini', on: true, queue: false, up: false }); await tamano(420, 134); limpia(); b.click(); igual(pideCola(), [true]); cierto(oculto($('#cola')), 'manda Rust');
    for (const up of [false, true]) {
      da({ type: 'mini', on: true, queue: true, up }); await tamano(420, 454); const c = $('#cola').getBoundingClientRect(), m = $('#croon').getBoundingClientRect();
      igual([c.height, m.height, up ? c.top : m.top], [320, 134, 0], 'sitio ' + up); igual(zona().visible, false);
    }
    igual(filas().length, 30); igual($('#cola strong').textContent, '<b>x</b>'); igual($$('#cola img').length, 0); igual(b.getAttribute('aria-expanded'), 'true');
    const va = $('#cola [aria-current]'), r = va.getBoundingClientRect(), c = $('#cola').getBoundingClientRect(); igual(va.dataset.sitio, '15'); cierto(r.top >= c.top && r.bottom <= c.bottom, 'la actual se ve');
    limpia(); va.click(); filas()[12].click(); igual(ordenes(), [{ type: 'cmd', cmd: 'jump', index: 17, id: items[12].id }]);
    const alto = $('#cola').scrollTop = 200; da({ type: 'queue', current: 15, items: items.slice(0, 29) }); igual([filas().length, $('#cola').scrollTop], [29, alto], 'no se mueve sola');
    estado({ ad: true }); cierto(oculto($('#cola')) && zona().visible, 'el anuncio se ve'); limpia(); b.click(); igual([pideCola(), ordenes()], [[], []]); estado(); cierto(!oculto($('#cola')), 'vuelve');
    estado({ ad: null }); limpia(); filas().forEach(f => { f.disabled = false; f.click(); }); igual(ordenes(), [], 'en la duda no salta'); estado();
    da({ type: 'queue', current: null, items: [] }); cierto(/vacía/.test($('#cola').textContent), 'vacía');
    limpia(); tecla('Escape'); b.click(); igual(pideCola(), [false, false]); da({ type: 'mini', on: true, queue: false, up: true }); cierto(oculto($('#cola')) && !$('#cola').children.length, 'recogida');
    plan('free'); limpia(); b.click(); igual([pideCola(), ordenes().map(o => o.cmd)], [[], ['expand']], 'con la página delante la abre ella');
    da({ type: 'mini', on: false, queue: false, up: false }); await tamano(1440, 900); plan('unknown'); da({ type: 'settings', settings: AJUSTES, hotkeyErrors: [] });
  });

  prueba('versiones nuevas: aviso, permiso, avance y fallos', async () => {
    const v = x => da(Object.assign({ type: 'update' }, x)), pide = () => enviados.filter(m => /^update/.test(m.type)).map(m => m.type), botones = () => $$('#version-nueva .acciones button');
    da({ type: 'settings', settings: AJUSTES, hotkeyErrors: [] }); ir('ajustes');
    v({ kind: 'off' }); cierto(oculto($('#nueva')) && oculto($('#version-nueva')), 'sin sitio donde buscar no se ve nada');
    v({ kind: 'idle' }); cierto(oculto($('#nueva')) && !oculto($('#version-nueva')), 'nada nuevo'); limpia(); botones()[0].click(); igual(pide(), ['update.check']);
    v({ kind: 'checking' }); igual(botones().length, 0); v({ kind: 'current' }); cierto(/más reciente/.test($('#version-nueva').textContent));
    ir('oficial'); v({ kind: 'available', version: '0.4.0', size: 2500000 }); cierto(!oculto($('#nueva')), 'se avisa arriba'); limpia();
    $('#nueva').click(); igual(pide(), [], 'el aviso solo lleva a Ajustes'); igual($('[aria-current=page]').dataset.ir, 'ajustes'); cierto(/0\.4\.0.*2\.5 MB/.test($('#version-nueva').textContent), $('#version-nueva').textContent);
    botones().forEach(b => b.click()); igual(pide(), ['update.install', 'update.notes']);
    v({ kind: 'downloading', version: '0.4.0', progress: 0.4 }); igual([botones().length, $('#version-nueva .bajada i').style.width], [0, '40%']);
    v({ kind: 'failed', version: '0.4.0', reason: 'notGenuine' }); cierto(/no es una versión auténtica/.test($('#version-nueva').textContent)); limpia(); botones()[0].click(); igual(pide(), ['update.install']);
    v({ kind: 'failed', version: null, reason: 'network' }); cierto(oculto($('#nueva'))); limpia(); botones()[0].click(); igual(pide(), ['update.check']);
    limpia(); $('#version-nueva .interruptor').click(); igual(enviados.filter(m => m.type === 'settings.set').pop().settings.updates, false);
    v({ kind: 'available', version: '<b>', size: 1 }); cierto(oculto($('#nueva')), 'versión rara');
    v({ kind: 'available', version: '10.20.30', size: 2500000 }); da({ type: 'downloads', total: 10, done: 1, failed: 0, progress: 0.15, items: [] });
    for (const w of [1440, 1100, 1020, 900]) { await tamano(w, 700); const b = $('#barra'); cierto(b.scrollWidth <= b.clientWidth, w + ' la barra se desborda'); cierto($('#q').offsetWidth > 60, w + ' buscador'); }
    await tamano(1440, 900); da({ type: 'downloads', total: 0, done: 0, failed: 0, progress: 0, items: [] }); v({ kind: 'idle' }); da({ type: 'settings', settings: AJUSTES, hotkeyErrors: [] }); ir('oficial');
  });

  prueba('silenciar: botón y tecla M, y nunca un anuncio', async () => {
    const b = $('#b-mudo'), pide = () => ordenes().filter(o => o.cmd === 'mute').map(o => o.on), icono = () => $('#u-vol').getAttribute('href'), m = x => tecla('m', Object.assign({ code: 'KeyM' }, x));
    const nombre = () => [b.getAttribute('aria-label'), b.getAttribute('aria-pressed'), icono()];
    ir('oficial'); estado(); igual(nombre(), ['Silenciar', 'false', '#i-volumen']); limpia(); b.click(); m(); igual(pide(), [true, true]);
    estado({ muted: true }); igual(nombre(), ['Quitar el silencio', 'true', '#i-mudo']); limpia(); b.click(); m(); igual(pide(), [false, false]);
    for (const ad of [true, null, undefined, 'no']) {
      estado({ ad, muted: false }); limpia(); cierto(b.disabled, 'con anuncio ' + ad); b.disabled = false; b.click(); m(); igual(pide(), [], 'orden con ' + ad);
      estado({ ad, muted: true }); limpia(); cierto(!b.disabled, 'se puede quitar con ' + ad); b.click(); m(); igual(pide(), [false, false]);
    }
    estado(); limpia(); ['ctrlKey', 'altKey', 'shiftKey', 'metaKey'].forEach(k => m({ [k]: true })); m({ repeat: true }); m({ en: $('#q') });
    ir('historial'); m({ en: $('#h-q') }); tecla(' ', { en: $('#h-q') }); igual(ordenes(), [], 'ni con modificadores ni al escribir'); ir('oficial');
    da({ type: 'mini', on: false }); da({ type: 'bridge', ok: false, reason: 'no-player' }); cierto(b.disabled, 'sin puente'); da({ type: 'bridge', ok: true, reason: null });
    da({ type: 'loading' }); cierto(b.disabled, 'sin estado'); limpia(); m(); igual(ordenes(), []); estado();
  });

  prueba('un atajo se quita con Retroceso, Suprimir o su botón', () => {
    const guardados = () => manda('settings.set').map(m => m.settings.hotkeys.next), oye = () => manda('hotkeys.listen').map(m => m.on), b = () => $('#t-next'), x = () => $('#x-next');
    for (const key of ['Backspace', 'Delete']) {
      conAjustes(); da({ type: 'settings', settings: AJUSTES, hotkeyErrors: [{ action: 'next', reason: 'inUse' }] }); ir('ajustes'); limpia(); cierto(!oculto(x()), 'botón a la vista');
      b().click(); tecla(key, { en: b() }); igual(guardados(), [''], key); igual(oye(), [true, false]); igual(b().textContent, 'Sin atajo'); cierto(oculto(x()) && oculto($('#m-next')), 'nada que quitar');
      limpia(); b().click(); tecla(key, { en: b() }); igual(guardados(), [], 'ya estaba vacío'); igual(oye(), [true, false]); ir('oficial');
    }
    conAjustes(); ir('ajustes'); limpia(); x().click(); igual(guardados(), ['']); igual(b().textContent, 'Sin atajo');
    conAjustes(); limpia(); b().click(); tecla('Delete', { en: b(), ctrlKey: true, shiftKey: true }); igual(guardados(), ['Ctrl+Shift+Delete'], 'con modificadores es un atajo');
    conAjustes(); limpia(); b().click(); tecla('Backspace', { en: b(), ctrlKey: true }); igual(guardados(), []); tecla('Escape', { en: b() }); igual(b().textContent, 'Ctrl+Alt+F10', 'Esc cancela'); ir('oficial');
  });

  prueba('temporizador para dormir: se elige, se ve arriba y se cancela', async () => {
    const pide = () => manda('sleep'), s = x => da(Object.assign({ type: 'sleep' }, x)), arriba = $('#dormir'), marcados = () => $$('#sueno [aria-pressed=true]').map(b => b.textContent);
    estado(); s({ kind: 'off' }); ir('ajustes'); cierto(oculto(arriba) && !$('#sueno-cancela').offsetWidth, 'apagado no se ve'); igual($$('#pantalla h3').slice(0, 2).map(e => e.textContent), ['Language / Idioma', 'Temporizador para dormir'], 'van primero');
    cierto(/anuncio, espera a que termine/.test($('#pantalla').textContent), 'avisa del anuncio'); limpia();
    igual($$('#sueno button').map(b => b.textContent), ['15 min', '30 min', '45 min', '60 min', '90 min', 'Al terminar la canción']); $$('#sueno button').forEach(b => b.click());
    igual(pide(), [15, 30, 45, 60, 90].map(minutes => ({ type: 'sleep', minutes })).concat({ type: 'sleep', song: true })); igual(marcados(), [], 'manda Rust');
    s({ kind: 'time', seconds: 1800 }); igual(marcados(), ['30 min']); igual($('#dormir-falta').textContent, '30 min'); cierto(/en 30 min/.test($('#sueno-falta').textContent));
    s({ kind: 'time', seconds: 1799 }); igual(marcados(), ['30 min'], 'el mismo');
    limpia(); $('#sueno-cancela').click(); igual(pide(), [{ type: 'sleep' }]); s({ kind: 'song' }); igual(marcados(), ['Al terminar la canción']); igual($('#dormir-falta').textContent, 'Fin de canción');
    s({ kind: 'time', seconds: 61 }); igual([$('#dormir-falta').textContent, marcados()], ['2 min', []]); limpia(); await espera(1500); igual($('#dormir-falta').textContent, '1 min', 'baja sola'); igual(pide(), [], 'sin preguntar');
    s({ kind: 'time', seconds: 0 }); igual($('#dormir-falta').textContent, '1 min'); estado({ ad: true }); igual($('#dormir-falta').textContent, 'Tras el anuncio'); estado();
    for (const m of [{}, { kind: 'raro' }, { kind: 'time' }, { kind: 'time', seconds: '60' }, { kind: 'time', seconds: NaN }]) s(m); igual($('#dormir-falta').textContent, '1 min', 'mal formados');
    ir('oficial'); arriba.click(); igual($('[aria-current=page]').dataset.ir, 'ajustes', 'lleva a Ajustes');
    da({ type: 'downloads', total: 10, done: 9, failed: 0, progress: 0.995, items: [] }); da({ type: 'update', kind: 'available', version: '10.20.30', size: 2500000 });
    for (const x of [{ kind: 'time', seconds: 5400 }, { kind: 'song' }]) for (const p of ['premium', 'unknown']) for (const w of [1440, 1181, 1100, 1020, 960, 900]) {
      s(x); plan(p); await tamano(w, 600); const b = $('#barra'), donde = [w, x.kind, p].join(' '); cierto(b.scrollWidth <= b.clientWidth, donde + ' la barra se desborda'); cierto($('#q').offsetWidth > 60, donde + ' buscador ' + $('#q').offsetWidth);
      const r = [...b.children].filter(e => e.offsetWidth).map(e => e.getBoundingClientRect()); r.slice(1).forEach((q, i) => cierto(q.left >= r[i].right - 1, donde + ' se pisan'));
    }
    await tamano(1440, 900); da({ type: 'downloads', total: 0, done: 0, failed: 0, progress: 0, items: [] }); da({ type: 'update', kind: 'idle' }); s({ kind: 'off' }); cierto(oculto(arriba), 'se va'); plan('unknown'); ir('oficial');
  });

  prueba('retomar la última canción: se ofrece, no suena sola y se pide una vez', async () => {
    const ultima = { videoId: 'ultimaultim', title: '<b>Vieja</b>', artist: 'Ana', artUrl: 'https://imagen.invalid/u.jpg', position: 83 }, l = item => da({ type: 'last', item }), b = $('#b-play'), vacio = x => estado(Object.assign({ videoId: null, title: '', artist: '', album: '', duration: 0, position: 0 }, x));
    const pide = () => manda('resume').length, resto = () => $$('#mandos [data-orden]').filter(x => x !== b).every(x => x.disabled);
    vacio(); l(null); cierto(b.disabled, 'nada que retomar'); igual($('#titulo').textContent, 'Nada suena todavía'); limpia();
    l(ultima); igual([$('#titulo').textContent, $('#artista').textContent, $('#tiempo').textContent, $('#arte-img').getAttribute('src')], ['<b>Vieja</b>', 'Ana', 'Desde 1:23', ultima.artUrl]);
    cierto(!b.disabled && resto(), 'solo reproducir'); igual(b.getAttribute('aria-label'), 'Reproducir desde 1:23'); igual(pide(), 0, 'no suena sola');
    b.click(); cierto(b.disabled, 'espera'); b.disabled = false; b.click(); tecla(' '); da({ type: 'loading' }); tecla(' '); vacio(); tecla(' '); igual([pide(), ordenes().filter(o => o.cmd === 'toggle')], [1, []], 'una sola vez');
    await espera(8200); cierto(!b.disabled, 'si no llega se puede repetir'); limpia(); tecla(' '); igual([pide(), ordenes()], [1, []], 'barra espaciadora');
    estado(); igual([$('#titulo').textContent, b.getAttribute('aria-label')], [base.title, 'Reproducir']); limpia(); b.click(); tecla(' '); igual([pide(), ordenes().map(o => o.cmd)], [0, ['toggle', 'toggle']], 'con canción, lo normal');
    l(ultima); igual($('#titulo').textContent, base.title, 'no tapa lo que suena');
    da({ type: 'loading' }); l(ultima); cierto(!b.disabled, 'mientras abre');
    for (const ad of [true, null]) { vacio({ ad }); cierto(b.getAttribute('aria-label') === 'Reproducir', 'anuncio ' + ad); limpia(); b.disabled = false; b.click(); igual(pide(), 0, 'con anuncio ' + ad); }
    vacio(); l({ videoId: '"><script>', title: 'x' }); igual($('#titulo').textContent, '<b>Vieja</b>', 'mal formado'); l({ videoId: 'ultimaultim', title: 5, artUrl: 'javascript:1', position: 'x' });
    igual([$('#titulo').textContent, $('#arte-img').getAttribute('src'), $('#tiempo').textContent], ['Sin título', null, 'Desde 0:00']);
    l(null); igual([$('#titulo').textContent, b.disabled, $('#tiempo').textContent], ['Nada suena todavía', true, ''], 'historial vaciado'); estado();
  });

  prueba('historial: busca, ordena e ignora respuestas viejas', async () => {
    const pide = () => manda('history.get').map(m => [m.q, m.order]), filas = () => $$('#pantalla .lista strong').map(e => e.textContent), datos = () => $$('#pantalla .lista .dato').map(e => e.textContent), malo = '<img src=x onerror="window.pwn=2">';
    const h = (titulos, x) => da(Object.assign({ type: 'history', items: titulos.map((title, i) => ({ videoId: 'historia' + (100 + i), title, artist: 'Ana', artUrl: 'http://x.com/a.jpg', playedAt: 1766000000, plays: i ? 1 : 12 })) }, x));
    const q = () => $('#h-q'), escribe = v => { q().value = v; q().dispatchEvent(new Event('input')); };
    estado(); limpia(); ir('historial'); igual(pide(), [['', 'recent']]); h(['Uno', 'Dos'], { q: '', order: 'recent' }); igual(filas(), ['Uno', 'Dos']); cierto(datos().every(d => d && !/ve[cz]/.test(d)), 'horas');
    limpia(); q().focus(); escribe('a'); await espera(50); escribe('ab'); await espera(50); escribe(' abc '); igual(pide(), [], 'espera'); await espera(260); igual(pide(), [['abc', 'recent']]);
    h(['Vieja'], { q: 'ab', order: 'recent' }); h(['Vieja'], { q: 'abc', order: 'ever' }); h(['Vieja']); h(['Vieja'], { q: {}, order: 5 }); igual(filas(), ['Uno', 'Dos'], 'viejas');
    const campo = q(); h([malo], { q: 'abc', order: 'recent' }); igual(filas(), [malo]); cierto(q() === campo && document.activeElement === campo && campo.value === ' abc ', 'conserva foco y texto'); igual($$('#pantalla img').length, 0); igual(window.pwn, undefined);
    h([], { q: 'abc', order: 'recent' }); cierto(/Ninguna canción coincide con «abc»/.test($('#pantalla').textContent) && !/Todavía no hay nada/.test($('#pantalla').textContent), 'sin resultados'); cierto(!oculto(q()), 'se puede corregir');
    limpia(); escribe(malo); await espera(260); h([], { q: malo, order: 'recent' }); cierto($('#pantalla').textContent.includes(malo) && !$('#pantalla img'), 'búsqueda hostil'); escribe(''); await espera(260);
    limpia(); boton('Más escuchado del mes').click(); igual(pide(), [['', 'month']]); igual($$('.opciones [aria-pressed=true]').map(b => b.textContent), ['Más escuchado del mes']);
    h(['A', 'B'], { q: '', order: 'month' }); igual(datos(), ['12 veces', '1 vez']); h([], { q: '', order: 'month' }); cierto(/últimos 30 días/.test($('#pantalla').textContent) && !oculto(q()), 'mes vacío');
    boton('Más escuchado').click(); igual(pide().pop(), ['', 'ever']); h(['A'], { q: '', order: 'ever' }); igual(datos(), ['12 veces']); limpia(); boton('Más escuchado').click(); igual(pide(), [], 'ya estaba');
    limpia(); estado({ videoId: 'otraotraotr' }); igual(pide(), [['', 'ever']], 'al cambiar de canción pide lo mismo');
    boton('Recientes').click(); h([]); cierto(/Todavía no hay nada/.test($('#pantalla').textContent) && !q().offsetWidth, 'vacío de verdad'); escribe('z'); ir('oficial'); limpia(); await espera(260); igual(pide(), [], 'al salir no pregunta'); estado();
  });

  prueba('la pestaña de descargas solo está si hace falta', () => {
    const b = $('[data-ir=descargas]'), d = total => da({ type: 'downloads', total, done: 0, failed: 0, progress: 0, items: [] });
    ir('oficial'); d(0); cierto(oculto(b), 'sin descargas'); d(2); cierto(!oculto(b), 'con descargas'); d(0); ir('ajustes'); boton('Ver descargas').click(); igual([$('[aria-current=page]').dataset.ir, oculto(b)], ['descargas', false], 'desde Ajustes'); ir('oficial'); cierto(oculto(b), 'al salir');
  });

  enIdiomas('la barra de abajo no se desborda con títulos largos', async () => {
    for (const w of [1900, 1601, 1440, 1280, 1181, 1180, 1000, 900]) for (const isVideo of [true, false]) {
      await tamano(w, 700); estado({ isVideo, bitrate: 261.4, duration: 5999, position: 4000, title: 'Un título larguísimoooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooo', artist: 'Una lista de artistas interminable que tampoco cabe en la barra' });
      const m = $('#mandos'); cierto(m.scrollWidth <= m.clientWidth, w + ' se desborda');
      const cajas = [...m.children].map(d => d.getBoundingClientRect()); cierto(cajas[0].right <= cajas[1].left + 1 && cajas[1].right <= cajas[2].left + 1, w + ' se pisan');
      const piezas = [...$$('#lectura > *'), ...$$('#mandos > div:last-child > :not(#lectura)')].filter(e => e.offsetWidth).map(e => e.getBoundingClientRect());
      piezas.forEach((r, i) => piezas.slice(i + 1).forEach(q => cierto(r.right <= q.left + 1 || r.bottom <= q.top + 1, w + ' datos montados')));
      cierto($('#lectura').scrollWidth <= $('#lectura').clientWidth, w + ' datos cortados');
      const entero = q => { const x = $('#tiempo'); cierto(x.scrollWidth <= x.clientWidth && x.getBoundingClientRect().left >= $('#lectura').getBoundingClientRect().left - 1, w + ' tiempo cortado ' + q); };
      estado({ isVideo, duration: 599, position: 400 }); entero('normal');
      estado({ videoId: null }); da({ type: 'last', item: { videoId: ID, title: 'x', artist: 'y', artUrl: null, position: 599 } }); entero('al retomar'); da({ type: 'last', item: null });
      const ultimo = $('[data-orden=menu]').getBoundingClientRect(); cierto(ultimo.right <= cajas[0].right + 1, w + ' botones cortados');
      cierto($('#volumen').getBoundingClientRect().right <= w, w + ' volumen');
    }
    await tamano(1440, 900); estado();
  });

  /* ---------- idiomas ---------- */

  const TEXTOS = Idiomas.textos, CLAVES = Object.keys(TEXTOS), formas = v => typeof v === 'string' ? [v] : Object.values(v);
  const molde = s => new RegExp('^' + s.split(/(\{\w+\})/).map(p => /^\{(n|p|hechas|fallos|mb|kbps)\}$/.test(p) ? '[\\d.,]+' : p[0] === '{' ? '.+' : p.replace(/[.*+?^$()|[\]\\{}]/g, '\\$&')).join('') + '$');
  const deIdioma = sitio => CLAVES.flatMap(k => formas(TEXTOS[k][sitio]).map(s => [k, s, molde(s)]));
  // Todo lo que se puede leer u oír, también lo que ahora está oculto.
  const legible = () => {
    const w = document.createTreeWalker($('#app'), NodeFilter.SHOW_TEXT), r = [];
    while (w.nextNode()) r.push(w.currentNode.data);
    $$('#app *').forEach(e => ['aria-label', 'title', 'placeholder', 'alt', 'aria-valuetext'].forEach(a => { if (e.hasAttribute(a)) r.push(e.getAttribute(a)); }));
    return r.map(s => s.trim()).filter(Boolean);
  };
  const conRed = si => { if (si) delete navigator.onLine; else Object.defineProperty(navigator, 'onLine', { value: false, configurable: true }); dispatchEvent(new Event(si ? 'online' : 'offline')); };
  const cancion = x => estado(Object.assign({ title: 'DATO uno', artist: 'DATO dos', album: 'DATO tres' }, x));
  const vacio = x => estado(Object.assign({ videoId: null, title: '', artist: '', album: '', duration: 0, position: 0 }, x));
  const puente = (reason, x) => da(Object.assign({ type: 'bridge', ok: !reason, reason: reason || null }, x));
  const MOTIVOS = ['autoplay', 'noAnswer', 'signInHint', 'loadFailed', 'crashed', 'crashedAgain', 'googleSignIn', 'outside', 'raro'];
  // Cada estado que cambia el aviso de la franja. Las funciones lo ponen; el último paso lo deja como estaba.
  const avisos = async mira => {
    const l = x => letra(Object.assign({ lines: [[1, 'DATO verso']] }, x));
    da({ type: 'loading' }); await mira('abriendo'); vacio(); await mira('nada'); plan('signedOut'); vacio({ signedIn: false }); await mira('sin sesión'); plan('unknown');
    vacio(); da({ type: 'last', item: { videoId: 'ultimaultim', title: 'DATO', artist: 'DATO', artUrl: null, position: 83 } }); await mira('retomar'); $('#b-play').click(); await mira('retomando'); da({ type: 'last', item: null });
    for (const signedIn of [true, false]) for (const p of ['premium', 'free', 'unknown', 'signedOut']) { plan(p); cancion({ signedIn }); await mira('plan ' + p); } plan('unknown');
    cancion({ videoId: 'sinletrasin' }); await mira('buscando'); cancion();
    for (const kind of ['none', 'error', 'plain', 'synced']) { l({ kind, text: 'DATO letra', lines: kind === 'synced' ? [[1, 'DATO verso']] : [] }); await mira('letra ' + kind); }
    for (const ad of [true, null]) { cancion({ ad }); await mira('anuncio ' + ad); } cancion(); l();
    for (const r of MOTIVOS) for (const away of [true, false]) { puente(r, { away }); await mira('puente ' + r); } puente();
    vacio(); puente('raro'); await mira('fallo sin canción'); puente(); cancion(); l();
    conRed(false); da({ type: 'loading' }); await mira('sin red'); cancion(); await mira('sin red y canción'); conRed(true); await mira('red');
    da({ type: 'busy' }); await mira('ocupado'); await espera(5100); l(); await mira('normal');
  };

  prueba('cada texto está en los dos idiomas y con los mismos datos', () => {
    const datos = v => [...new Set(formas(v).flatMap(s => s.match(/\{\w+\}/g) || []))].sort();
    CLAVES.forEach(k => {
      const par = TEXTOS[k]; igual(par.length, 2, k); par.forEach(v => { cierto(formas(v).length && formas(v).every(s => typeof s === 'string' && s.trim()), k + ' falta'); cierto(typeof v === 'string' || v.other, k + ' sin plural'); });
      igual(datos(par[0]), datos(par[1]), k); igual(typeof par[0], typeof par[1], k);
      if (!k.startsWith('idioma.')) cierto(!/[áéíóúñ¿¡«»]/i.test(formas(par[0]).join()), k + ' en español');
    });
    $$('[data-texto],[data-nombre],[data-rotulo]').forEach(e => ['texto', 'nombre', 'rotulo'].forEach(d => cierto(!(d in e.dataset) || Object.hasOwn(TEXTOS, e.dataset[d]), e.dataset[d])));
    for (const v of ['fr', 'EN', '', null, undefined, 5, {}, '__proto__', 'constructor']) igual(Idiomas.usa(v), 'en', String(v));
    igual(Idiomas.t('historial.sinCoincidir', { q: '<b>{q}$&{n}' }), 'No songs match “<b>{q}$&{n}”.'); igual([1, 2, 1234].map(n => Idiomas.t('historial.veces', { n })), ['1 play', '2 plays', '1,234 plays']);
    TEXTOS['prueba.falta'] = ['Only English', undefined]; Idiomas.usa('es'); igual(Idiomas.t('prueba.falta'), 'Only English', 'lo que falta cae al inglés'); delete TEXTOS['prueba.falta'];
  });

  prueba('el idioma se elige con el mouse y el teclado, al momento y sin tocar la música', async () => {
    conAjustes({ language: undefined }); igual(document.documentElement.lang, 'en', 'sin elegir'); conAjustes({ language: 'xx' }); igual(document.documentElement.lang, 'en', 'desconocido');
    const op = v => $('#idioma-' + v), marcada = () => $$('#idioma [aria-checked=true]').map(b => b.textContent), elegidos = () => manda('settings.set').map(m => m.settings.language), nav = () => $('[data-ir=ajustes]').textContent;
    plan('premium'); estado({ playing: true, position: 30 }); letra(); ir('ajustes'); await espera(30); const verso = $('#versos li'), z = JSON.stringify(zona());
    igual($$('#idioma button').map(b => [b.textContent, b.getAttribute('role'), b.tabIndex]), [['English', 'radio', 0], ['Español', 'radio', -1]]); igual([$('#idioma').getAttribute('role'), $('#n-idioma').textContent, nav()], ['radiogroup', 'Language / Idioma', 'Settings']);
    boton('Clear history').click(); $('#pantalla').scrollTop = 60; limpia(); op('es').click();
    igual([elegidos(), marcada(), nav(), document.documentElement.lang, $('#q').placeholder, $('#pantalla').scrollTop], [['es'], ['Español'], 'Ajustes', 'es-419', 'Buscar en YouTube Music', 60]); cierto(boton('Borrar todo'), 'la pregunta sigue');
    igual(enviados.filter(m => m.type !== 'settings.set'), [], 'ni órdenes, ni recarga, ni la página se mueve'); igual(JSON.stringify(zona() || JSON.parse(z)), z); cierto($('#versos li') === verso, 'la letra no se monta otra vez'); cierto(Number($('#linea').getAttribute('aria-valuenow')) >= 30, 'posición');
    conAjustes({ language: 'en' }); igual(nav(), 'Ajustes', 'una respuesta vieja no lo cambia'); await espera(1050); conAjustes({ language: 'es' }); limpia(); op('es').click(); igual(elegidos(), [], 'ya estaba');
    op('es').focus(); const t = k => tecla(k, { en: document.activeElement });
    for (const [k, v] of [['ArrowRight', 'en'], ['ArrowLeft', 'es'], ['Home', 'en'], ['End', 'es'], ['ArrowDown', 'en'], ['ArrowUp', 'es']]) { t(k); igual([document.activeElement.id, marcada()], ['idioma-' + v, [v === 'en' ? 'English' : 'Español']], k); }
    igual(elegidos(), ['en', 'es', 'en', 'es', 'en', 'es']); igual(ordenes(), [], 'las flechas no mueven la canción'); await espera(1050);
    estado(); plan('unknown'); conAjustes(); ir('oficial');
  });

  enIdiomas('en ningún estado queda un texto en otro idioma, sin traducir o sin usar', async language => {
    const sitio = language === 'en' ? 0 : 1, propios = deIdioma(sitio), iguales = new Set(propios.map(x => x[1])), ajenos = deIdioma(1 - sitio).filter(x => !iguales.has(x[1])), vistas = new Set(), leidos = new Set();
    const mira = donde => legible().forEach(s => {
      if (leidos.has(s)) return;
      const mios = propios.filter(x => x[2].test(s)); mios.forEach(x => vistas.add(x[0]));
      // Los que se ven dentro de otro: «Baja, 50 kbps», «Descargando, 30 %», y la segunda frase de la calidad.
      propios.filter(x => s.startsWith(x[1] + ', ') || s.endsWith('. ' + x[1])).forEach(x => vistas.add(x[0]));
      if (/^DATO/.test(s) || /^[\d:.\/\s]+$/.test(s) || /^(Ctrl|Alt|Shift)[+ ]/.test(s) || s === 'Croon') return;
      const otro = ajenos.find(x => x[2].test(s)); cierto(!otro || mios.some(x => x[1] === s), donde + ', en otro idioma: ' + s);
      cierto(mios.length, donde + ', fuera de idiomas.js: ' + s); if (language === 'en') cierto(!/[áéíóúñ¿¡«»]/i.test(s) || s === 'Español', donde + ', en español: ' + s); leidos.add(s);
    });
    const COLORES = ['fondo', 'hondo', 'relieve', 'texto', 'suave', 'tinta', 'realce', 'barra', 'estudio', 'video', 'vivo', 'cover', 'remix', 'neutro'];
    const themes = ['croon', 'mezclilla', 'vino', 'cemento', 'vela', 'nube', 'limonada', 'nitido'].map(id => ({ id, name: 'SIN TRADUCIR ' + id, colors: Object.fromEntries(COLORES.map((c, i) => [c, i % 2 ? '#ffffff' : '#101010'])) }));
    const ajusta = (x, m) => da(Object.assign({ type: 'settings', settings: Object.assign({}, AJUSTES, x), hotkeyErrors: [], themes, version: '9.8.7' }, m));
    ajusta(); cancion(); letra({ lines: [[1, 'DATO verso']] }); da({ type: 'queue', current: null, items: [] }); mira('inicio'); await avisos(mira);
    for (const v of ['letra', 'historial', 'descargas', 'ajustes']) { ir(v); mira(v); if (v === 'letra') await avisos(mira); }
    ir('oficial'); vacio(); puente('raro'); ir('letra'); mira('letra con fallo'); puente();
    cancion({ title: '' }); mira('sin título'); ajusta({ lyrics: false }); mira('letra apagada'); ajusta();
    for (const x of [{ title: 'DATO (Live)' }, { title: 'DATO (Cover)' }, { title: 'DATO (Remix)' }, { isVideo: true }, { itag: 140 }, { itag: 249, bitrate: 50 }, { muted: true }, { playing: true }, { repeat: 'off' }, { repeat: 'all' }, { repeat: 'one' }, ...['none', 'unavailable', 'waiting', 'active', 'paused', 'failed', 'done'].map(state => ({ download: { state, progress: 0.3 } })), { download: { state: 'done', progress: 1, inList: true } }]) { cancion(x); mira(JSON.stringify(x)); }
    cancion({ download: { state: 'done', progress: 1 } }); $('#b-baja').click(); mira('quitar la descarga'); cancion(); ir('historial');
    const h = (items, x) => da(Object.assign({ type: 'history', items }, x)), hoy = Date.now() / 1000, fila = (playedAt, plays) => ({ videoId: 'historiauno', title: '', artist: 'DATO', playedAt, plays });
    h([fila(hoy, 1), fila(hoy - 86400, 1)]); mira('historial'); h([]); mira('historial vacío'); const q = $('#h-q'), escribe = async v => { q.value = v; q.dispatchEvent(new Event('input')); await espera(260); };
    await escribe('zz'); h([], { q: 'zz', order: 'recent' }); mira('sin resultados'); $$('.filtros .opciones button')[1].click(); h([], { q: 'zz', order: 'month' }); mira('sin resultados del mes'); await escribe(''); h([], { q: '', order: 'month' }); mira('mes vacío'); h([fila(1, 1), fila(1, 12)], { q: '', order: 'month' }); mira('veces');
    $$('.filtros .opciones button')[0].click(); h([fila(1, 1)], { q: '', order: 'recent' }); const fecha = $('.lista time').textContent; igual(/^[A-Z][a-z]{2} \d+, \d{4}$/.test(fecha), language === 'en', fecha); ir('descargas');
    const items = ['active', 'waiting', 'paused', 'failed', 'done'].map(state => ({ title: '', artist: 'DATO', state, progress: 0.3 }));
    for (const x of [{ total: 1, done: 1 }, { total: 1, done: 0, failed: 1 }, { total: 9, done: 1 }, { total: 9, done: 1, failed: 2 }]) { da(Object.assign({ type: 'downloads', failed: 0, progress: 0.4, items }, x)); mira('descargas ' + JSON.stringify(x)); }
    da({ type: 'downloads', total: 0, done: 0, failed: 0, progress: 0, items: [] }); ir('ajustes');
    cambiaMovimiento(true); ajusta({ dress: false }, { hotkeyErrors: ['inUse', 'invalid', 'repeated', 'altGr'].map((reason, i) => ({ action: ['toggle', 'next', 'prev', 'like'][i], reason })) }); mira('fallos de atajos'); cambiaMovimiento(false); ajusta({ hotkeys: Object.assign({}, AJUSTES.hotkeys, { like: '' }) });
    $('#t-next').click(); mira('eligiendo atajo'); const k = x => { tecla(x.key || 'x', Object.assign({ en: $('#t-next') }, x)); mira('queja ' + JSON.stringify(x)); };
    k({ code: 'KeyA', metaKey: true }); k({ code: 'Comma' }); k({ code: 'KeyA' }); k({ code: 'KeyA', ctrlKey: true, altKey: true }); k({ code: 'F4', altKey: true }); k({ code: 'F9', ctrlKey: true, altKey: true }); k({ key: 'Escape', code: 'Escape' });
    for (const x of [{ kind: 'song' }, { kind: 'time', seconds: 1800 }, { kind: 'time', seconds: 0 }]) { da(Object.assign({ type: 'sleep' }, x)); mira('temporizador'); } cancion({ ad: true }); mira('temporizador con anuncio'); cancion(); da({ type: 'sleep', kind: 'off' });
    for (const x of [{ kind: 'idle' }, { kind: 'checking' }, { kind: 'current' }, { kind: 'available', version: '9.9.9' }, { kind: 'available', version: '9.9.9', size: 2500000 }, { kind: 'downloading', version: '9.9.9' }, { kind: 'closing', version: '9.9.9' },
      ...['network', 'notGenuine', 'disk', 'installer'].map(reason => ({ kind: 'failed', version: '9.9.9', reason }))]) { da(Object.assign({ type: 'update' }, x)); mira('versión ' + x.kind); } da({ type: 'update', kind: 'idle' });
    const vacia = () => $$('#pantalla .acciones').pop().querySelector('button'); vacia().click(); mira('vaciar'); vacia().click(); mira('vaciando'); h([]); mira('vaciado'); ir('oficial'); ir('ajustes'); vacia().click(); vacia().click(); ir('historial'); mira('cargando el historial'); h([]);
    plan('premium'); puente(); da({ type: 'mini', on: true, queue: true, up: false }); da({ type: 'queue', current: 1, items: [{ index: 1, id: 'cancioncana', title: '', artist: 'DATO', length: '3:34' }] }); mira('cola'); da({ type: 'queue', current: null, items: [] }); mira('cola vacía'); da({ type: 'mini', on: false }); mira('fin');
    // «Cargando tus ajustes» solo se ve antes del primer mensaje de Rust, pero está siempre en el documento.
    igual(CLAVES.filter(c => !vistas.has(c) && !c.startsWith('otras.busca.')), [], 'claves que nunca se ven');
    ir('letra'); limpia(); $$('.otras button').forEach(b => b.click()); const busca = ordenes().filter(o => o.cmd === 'open').map(o => decodeURIComponent(o.path.split('=')[1]).split('DATO dos ')[1]); igual(busca, ['vivo', 'video', 'cover', 'remix'].map(c => TEXTOS['otras.busca.' + c][sitio]));
    document.documentElement.removeAttribute('style'); plan('unknown'); ir('oficial'); estado();
  });

  enIdiomas('todo cabe a 1440 y a 900, y los avisos también en mini', async () => {
    da({ type: 'update', kind: 'available', version: '10.20.30', size: 2500000 }); da({ type: 'sleep', kind: 'song' }); const items = ['active', 'waiting', 'paused', 'failed', 'done'].map(state => ({ title: 'DATO', artist: 'DATO', state, progress: 0.3 }));
    da({ type: 'downloads', total: 10, done: 9, failed: 0, progress: 0.995, items }); puente(); cancion();
    const cabeAviso = donde => { const a = $('#aviso'); if (oculto($('#rio')) || !a.offsetWidth) return; cierto(a.scrollHeight <= a.clientHeight && a.scrollWidth <= a.clientWidth, donde + ' no cabe: ' + a.textContent);
      $$('#rio > button').filter(b => b.offsetWidth).forEach(b => cierto(a.getBoundingClientRect().right <= b.getBoundingClientRect().left, donde + ' pisa el botón: ' + a.textContent)); };
    for (const w of [1440, 1181, 1100, 1020, 960, 900]) {
      await tamano(w, 600);
      for (const kind of ['song', 'time']) for (const p of ['premium', 'free', 'unknown', 'signedOut']) {
        da({ type: 'sleep', kind, seconds: 5400 }); plan(p); const b = $('#barra'), r = [...b.children].filter(e => e.offsetWidth).map(e => e.getBoundingClientRect()), donde = [w, kind, p].join(' ');
        cierto(b.scrollWidth <= b.clientWidth, donde + ' la barra se desborda'); cierto($('#q').offsetWidth > 60, donde + ' buscador ' + $('#q').offsetWidth); r.slice(1).forEach((x, i) => cierto(x.left >= r[i].right - 1, donde + ' se pisan'));
      }
    }
    for (const w of [1440, 900]) for (const p of ['premium', 'free']) {
      await tamano(w, 700); plan(p);
      for (const v of ['letra', 'historial', 'descargas', 'ajustes']) {
        ir(v); if (v === 'historial') da({ type: 'history', items: [{ videoId: 'historiauno', title: 'DATO', artist: 'DATO', playedAt: Date.now() / 1000 - 86400, plays: 1 }] });
        const c = $('#pantalla'), donde = [w, p, v].join(' '), borde = c.getBoundingClientRect(); cierto(c.scrollWidth <= c.clientWidth, donde + ' se desborda');
        $$('#pantalla button, #pantalla h2, #pantalla h3').filter(e => e.offsetWidth).forEach(e => { const r = e.getBoundingClientRect(); cierto(e.scrollWidth <= e.clientWidth + 1 && r.right <= borde.right && r.left >= borde.left, donde + ' cortado: ' + e.textContent); });
      }
      ir('oficial'); await avisos(d => cabeAviso([w, p, d].join(' ')));
    }
    da({ type: 'mini', on: true }); await avisos(async d => { const chica = $('#centro').className !== 'junto' && zona().visible === false; await tamano(chica ? 420 : 640, chica ? 180 : 680); cabeAviso('mini ' + d); });
    da({ type: 'mini', on: false }); await tamano(1440, 900); da({ type: 'downloads', total: 0, done: 0, failed: 0, progress: 0, items: [] }); da({ type: 'update', kind: 'idle' }); da({ type: 'sleep', kind: 'off' }); plan('unknown'); estado();
  });

  prueba('todo mando tiene nombre y no hubo errores', () => {
    $$('button,input,[role=slider]').forEach(e => cierto(e.getAttribute('aria-label') || e.getAttribute('aria-labelledby') || e.textContent.trim(), e.outerHTML.slice(0, 80)));
    igual(erroresPagina, []);
  });

  corre(t => parent.postMessage({ fin: t }, '*'));
})();
