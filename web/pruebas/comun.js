/* Utilidades de las pruebas. Los resultados acaban en #resultado de la página principal. */
window.Pruebas = (() => {
  const casos = [], lineas = [];
  const espera = ms => new Promise(r => setTimeout(r, ms));
  const igual = (a, b, q) => { if (JSON.stringify(a) !== JSON.stringify(b)) throw new Error((q || 'valor') + ': ' + JSON.stringify(a) + ', se esperaba ' + JSON.stringify(b)); };
  const cierto = (v, q) => { if (!v) throw new Error(q || 'no se cumple'); };
  async function corre(alAcabar) {
    for (const [n, f] of casos) {
      try { await f(); lineas.push('BIEN ' + n); }
      catch (e) { lineas.push('MAL ' + n + ' | ' + (e && e.message || e)); }
    }
    lineas.push('FIN ' + casos.length);
    alAcabar(lineas.join('\n'));
  }
  return { prueba: (n, f) => casos.push([n, f]), espera, igual, cierto, corre };
})();
