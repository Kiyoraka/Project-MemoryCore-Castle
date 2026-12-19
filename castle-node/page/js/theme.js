// Sets the theme before the page is drawn, so there is no flash of another one. Not a module: it runs at once.
// The choice is kept in this browser only (localStorage), apart from the rig key.
// "castle" is the Castle theme this node was pointed at; its colours are kept from the last visit
// (castle-node.castle) so it can be worn before the node has answered. app.js refreshes them.
(function () {
  var THEMES = ['night', 'dawn', 'sakura', 'forest', 'castle'];
  var root = document.documentElement;
  var chosen = null;
  var castle = null;
  try {
    chosen = localStorage.getItem('castle-node.theme');
    castle = JSON.parse(localStorage.getItem('castle-node.castle') || 'null');
  } catch (e) { /* no storage: the default */ }
  var hasCastle = Boolean(castle && castle.vars && typeof castle.vars === 'object');
  if (chosen === null && hasCastle) chosen = 'castle';
  if (THEMES.indexOf(chosen) < 0 || (chosen === 'castle' && !hasCastle)) {
    chosen = window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches ? 'dawn' : 'night';
  }
  root.dataset.theme = chosen;
  if (chosen === 'castle') {
    for (var name in castle.vars) {
      if (/^--[a-z0-9-]+$/.test(name) && typeof castle.vars[name] === 'string') root.style.setProperty(name, castle.vars[name]);
    }
    if (castle.light) root.dataset.light = '';
  }
  window.castleNodeThemes = THEMES;
})();
