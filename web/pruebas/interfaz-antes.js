/* Se carga antes de app.js: un Rust simulado y medidores. */
window.enviados = [];
window.ipc = { postMessage: s => window.enviados.push(JSON.parse(s)) };
window.cuadros = 0;
window.requestAnimationFrame = () => ++window.cuadros;
window.cancelAnimationFrame = () => {};
window.ocultaSimulada = false;
Object.defineProperty(document, 'hidden', { get: () => window.ocultaSimulada });
window.menosMovimiento = false;
{
  const real = window.matchMedia.bind(window), oyentes = [];
  window.matchMedia = q => /reduced-motion/.test(q)
    ? { get matches() { return window.menosMovimiento; }, addEventListener: (n, f) => oyentes.push(f) } : real(q);
  window.cambiaMovimiento = v => { window.menosMovimiento = v; oyentes.forEach(f => f()); };
}
window.erroresPagina = [];
addEventListener('error', e => window.erroresPagina.push(e.message));
document.addEventListener('securitypolicyviolation', e => { if (!/^https?$/.test(e.blockedURI)) window.erroresPagina.push('CSP ' + e.violatedDirective + ' ' + e.blockedURI); });
