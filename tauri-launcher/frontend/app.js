'use strict';
(() => {
  const $ = id => document.getElementById(id);
  const controls = ['play', 'browse', 'add', 'log'];
  let view = null;
  let selected = null;
  let busy = false;
  const bridge = () => window.__TAURI__;
  const invoke = (name, args) => {
    if (!bridge()?.core?.invoke) throw new Error('Tauri bridge is unavailable.');
    return bridge().core.invoke(name, args);
  };
  function message(text, error = false) {
    $('status').textContent = text;
    $('status').title = text;
    $('status').classList.toggle('error', error);
  }
  function setBusy(value) {
    busy = value;
    for (const id of controls) $(id).disabled = value;
    $('play').disabled = value || !view?.gameExe || Boolean(view?.installIssue) || (view?.compatibility?.issues?.length ?? 0) > 0;
    $('update-mod').disabled = value;
    $('remove-mod').disabled = value;
    $('log').disabled = value || !view?.gameExe;
    document.querySelectorAll('.check').forEach(el => { el.disabled = value || (el.dataset.available !== 'true' && !el.checked); });
  }
  function render() {
    if (!view) return;
    const mods = view.mods;
    if (!mods.some(mod => mod.id === selected)) selected = mods[0]?.id ?? null;
    const current = mods.find(mod => mod.id === selected);
    $('path').textContent = view.gameExe || 'No game selected';
    $('path').title = view.gameExe || '';
    const installIssue = view.installIssue || '';
    $('install-issue').textContent = installIssue;
    $('install-issue').hidden = !installIssue;
    document.querySelector('.window').classList.toggle('has-install-issue', Boolean(installIssue));
    const enabled = mods.filter(mod => mod.enabled).length;
    $('count').textContent = `${enabled} ${enabled === 1 ? 'mod' : 'mods'} enabled`;
    $('selected-mod').textContent = current?.name || 'Select a mod';
    $('plugin-name').textContent = current?.pluginName || '—';
    $('plugin-id').textContent = current?.id || '—';
    $('art').hidden = current?.id !== 'com.nobody221126.nobodyorderautomation';
    $('detail-actions').hidden = !current?.available;
    const issues = view.compatibility?.issues ?? [];
    const order = view.compatibility?.loadOrder ?? [];
    const global = $('compatibility');
    global.replaceChildren();
    const summary = document.createElement('strong');
    summary.textContent = issues.length ? `${issues.length} ${issues.length === 1 ? 'compatibility issue' : 'compatibility issues'} — Play blocked` : 'No issues found in mod metadata';
    summary.className = issues.length ? 'blockers' : '';
    global.append(summary);
    if (issues.length) {
      const list = document.createElement('ul');
      for (const issue of issues) { const item = document.createElement('li'); item.textContent = issue.message; list.append(item); }
      global.append(list);
    }
    $('play').setAttribute('aria-describedby', installIssue ? 'install-issue compatibility' : 'compatibility');
    $('play').title = installIssue || (issues.length ? 'Resolve the compatibility issues below before playing.' : '');
    const detail = $('detail-compat');
    detail.replaceChildren();
    detail.hidden = true;
    if (current?.available) {
      const relevant = issues.filter(issue => issue.modIds.includes(current.id));
      const relative = current.enabled ? order.filter(entry => (entry.beforeId === current.id || entry.afterId === current.id) && mods.some(mod => mod.id === entry.beforeId && mod.enabled && mod.available) && mods.some(mod => mod.id === entry.afterId && mod.enabled && mod.available)) : [];
      if (relevant.length) {
        const heading = document.createElement('h4'); heading.textContent = 'Compatibility'; detail.append(heading);
        const list = document.createElement('ul');
        for (const issue of relevant) { const item = document.createElement('li'); item.textContent = issue.message; list.append(item); }
        detail.append(list);
      }
      if (relative.length) {
        const title = document.createElement('h4'); title.textContent = 'Load order'; detail.append(title);
        const list = document.createElement('ul');
        for (const entry of relative) { const item = document.createElement('li'); item.textContent = entry.message; list.append(item); }
        detail.append(list);
      }
      detail.hidden = !detail.hasChildNodes();
    }
    const term = $('search').value.trim().toLocaleLowerCase();
    const filter = $('filter').value;
    const shown = mods.filter(mod => {
      const match = [mod.name, mod.pluginName, mod.id, mod.version].some(value => (value || '').toLocaleLowerCase().includes(term));
      return match && (filter === 'all' || (filter === 'unavailable' ? !mod.available : filter === 'enabled' ? mod.available && mod.enabled : mod.available && !mod.enabled));
    });
    const rows = $('rows');
    rows.replaceChildren();
    for (const mod of shown) {
      const row = document.createElement('div');
      row.className = 'row' + (mod.id === selected ? ' selected' : '');
      row.setAttribute('role', 'row');
      row.tabIndex = 0;
      row.setAttribute('aria-label', `${mod.name}, ${mod.version}, ${!mod.available ? 'Unavailable' : mod.enabled ? 'Enabled' : 'Disabled'}`);
      const check = document.createElement('input');
      check.type = 'checkbox'; check.className = 'check'; check.checked = mod.enabled;
      check.dataset.available = String(mod.available);
      check.disabled = busy || (!mod.available && !mod.enabled);
      check.setAttribute('aria-label', `Enable ${mod.name}`);
      check.addEventListener('click', event => event.stopPropagation());
      check.addEventListener('change', () => perform('set_enabled', { id: mod.id, enabled: check.checked }, 'Changes apply on next launch', mod.id));
      row.append(check);
      for (const [value, cls] of [[mod.name, ''], [mod.version, 'version'], [!mod.available ? 'Unavailable' : mod.enabled ? 'Enabled' : 'Disabled', 'state' + (mod.available && mod.enabled ? ' on' : '')]]) {
        const cell = document.createElement('span'); cell.setAttribute('role', 'cell'); cell.className = cls; cell.textContent = value; cell.title = value; row.append(cell);
      }
      const select = () => { selected = mod.id; render(); const newRow = [...$('rows').children].find(el => el.dataset.id === mod.id); newRow?.focus(); };
      row.dataset.id = mod.id;
      row.addEventListener('click', select);
      row.addEventListener('keydown', event => { if (event.target === row && (event.key === 'Enter' || event.key === ' ')) { event.preventDefault(); select(); } });
      rows.append(row);
    }
    $('empty').hidden = shown.length > 0;
    $('empty').textContent = mods.length ? 'No mods match your search or filter.' : 'No mods installed. Choose Add Mod… to import a package.';
    setBusy(busy);
  }
  async function perform(command, args, success, focusId) {
    if (busy) return;
    setBusy(true);
    try {
      const result = await invoke(command, args);
      if (['get_view', 'choose_game', 'import_package', 'set_enabled'].includes(command) && result != null) view = result;
      if (command === 'play') message(`Game launched (PID ${result}).`);
      else if (result === null && ['choose_game', 'import_package'].includes(command)) message('No changes made.');
      else message(success);
    } catch (error) {
      message(String(error), true);
    } finally {
      setBusy(false);
      render();
      if (focusId) [...$('rows').children].find(el => el.dataset.id === focusId)?.querySelector('input')?.focus();
    }
  }
  function confirmAction(title, description, acceptLabel) {
    const dialog = $('confirm-dialog');
    const previous = document.activeElement;
    $('confirm-title').textContent = title;
    $('confirm-message').textContent = description;
    $('confirm-accept').textContent = acceptLabel;
    return new Promise(resolve => {
      const done = accepted => {
        dialog.removeEventListener('cancel', cancel);
        $('confirm-cancel').removeEventListener('click', reject);
        $('confirm-accept').removeEventListener('click', accept);
        dialog.close();
        previous?.focus();
        resolve(accepted);
      };
      const cancel = event => { event.preventDefault(); done(false); };
      const reject = () => done(false);
      const accept = () => done(true);
      dialog.addEventListener('cancel', cancel);
      $('confirm-cancel').addEventListener('click', reject);
      $('confirm-accept').addEventListener('click', accept);
      dialog.showModal();
      $('confirm-cancel').focus();
    });
  }
  async function updateMod() {
    const mod = view?.mods.find(item => item.id === selected && item.available);
    if (busy || !mod) return;
    setBusy(true);
    let pending = false;
    try {
      message('Choose a DLL or ZIP package to preview the update.');
      const preview = await invoke('preview_update', { id: mod.id });
      if (preview === null) { message('Update canceled; no changes made.'); return; }
      pending = true;
      const apply = await confirmAction('Update mod?', `${preview.modName}\n${preview.oldVersion} → ${preview.newVersion}`, 'Update');
      pending = false; // finish_update clears the pending preview even if it fails.
      const result = await invoke('finish_update', { apply });
      if (result !== null) { view = result; message('Mod updated. Changes apply on next launch.'); }
      else message('Update canceled; no changes made.');
    } catch (error) {
      if (pending) {
        try { await invoke('finish_update', { apply: false }); }
        catch (discardError) { message(`Update failed: ${error}. Discard failed: ${discardError}`, true); return; }
      }
      message(`Update failed: ${error}`, true);
    } finally { setBusy(false); render(); if (!$('detail-actions').hidden) $('update-mod').focus(); }
  }
  async function removeMod() {
    const mod = view?.mods.find(item => item.id === selected && item.available);
    if (busy || !mod) return;
    setBusy(true);
    try {
      const confirmed = await confirmAction('Remove mod?', `Remove ${mod.name}? Mod configuration, game saves, and other mod selections will be preserved.`, 'Remove');
      if (!confirmed) { message('Removal canceled; no changes made.'); return; }
      view = await invoke('remove_mod', { id: mod.id });
      message('Mod removed. Changes apply on next launch.');
    } catch (error) {
      try { view = await invoke('get_view'); }
      catch { /* Keep the previous view if it cannot be refreshed. */ }
      message(String(error), true);
    }
    finally { setBusy(false); render(); if (view?.mods.some(item => item.id === mod.id && item.available)) $('remove-mod').focus(); else $('add').focus(); }
  }
  $('update-mod').addEventListener('click', updateMod);
  $('remove-mod').addEventListener('click', removeMod);
  $('browse').addEventListener('click', () => perform('choose_game', undefined, 'Game selected.'));
  $('add').addEventListener('click', () => perform('import_package', undefined, 'Mod imported.'));
  $('play').addEventListener('click', () => perform('play', undefined, 'Game launched.'));
  $('log').addEventListener('click', () => perform('open_log', undefined, 'Log opened.'));
  $('search').addEventListener('input', render);
  $('filter').addEventListener('change', render);
  for (const [id, method] of [['minimize', 'minimize'], ['maximize', 'toggleMaximize'], ['close', 'close']]) {
    $(id).addEventListener('click', async () => {
      try {
        const win = bridge()?.window?.getCurrentWindow();
        if (!win) throw new Error('Tauri window API is unavailable.');
        await win[method]();
      } catch (error) { message(String(error), true); }
    });
  }
  setBusy(true);
  setBusy(false);
  perform('get_view', undefined, 'Changes apply on next launch');
})();
