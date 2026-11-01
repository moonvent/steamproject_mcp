// Only dispatch through validated native handlers. Never send custom upload requests.
const [action, p, id, value] = arguments;
const root = document.querySelector(p.root);
const one = (parent, selector) => {
    const found = parent.querySelectorAll(selector);
    if (found.length !== 1) throw Error('Ambiguous trailer action control: ' + selector);
    return found[0];
};
if (action === 'observe') {
    window.__steamprojectTrailerAck = [];
    try { sessionStorage.removeItem('steamprojectTrailerAck'); } catch (_) {}
    window.$J(document).off('ajaxComplete.steamprojectTrailer').on('ajaxComplete.steamprojectTrailer', (event, xhr, options) => {
        const url = new URL(options.url, location.href);
        if (url.origin !== 'https://partner.steamgames.com' || !value.includes(url.pathname) || options.type.toUpperCase() !== 'POST') return;
        let data = null;
        try { data = xhr.responseJSON || JSON.parse(xhr.responseText); } catch (_) {}
        // Do not retain cloud credentials, native tokens, request bodies or raw responses.
        const validResponse = Boolean(data && typeof data === 'object' && !Array.isArray(data));
        if (!validResponse) data = {};
        window.__steamprojectTrailerAck.push({path: url.pathname, ok: xhr.status >= 200 && xhr.status < 300
            && validResponse && data.success !== false && data.success !== 0 && !data.error,
            success: data.success === true || data.success === 1, created: Boolean(data.itemid && data.html),
            screenshot: typeof data.screenshot === 'string' ? data.screenshot : null});
        // A native Save can reload the page. Preserve only the filtered acknowledgement.
        try { sessionStorage.setItem('steamprojectTrailerAck', JSON.stringify(window.__steamprojectTrailerAck)); } catch (_) {}
    });
    return true;
}
if (action === 'acks') {
    try { return JSON.parse(sessionStorage.getItem('steamprojectTrailerAck') || 'null') || window.__steamprojectTrailerAck || []; }
    catch (_) { return window.__steamprojectTrailerAck || []; }
}
if (action === 'unobserve') {
    window.$J(document).off('ajaxComplete.steamprojectTrailer');
    try { sessionStorage.removeItem('steamprojectTrailerAck'); } catch (_) {}
    delete window.__steamprojectTrailerAck;
    return true;
}
if (action === 'create-name') {
    const e = one(root, p.create_form + ' input[name=name]');
    e.value = value;
    e.dispatchEvent(new Event('input', {bubbles:true}));
    return e.value;
}
const card = one(root, '#movie_' + id);
if (card.getAttribute('itemid') !== id) throw Error('Trailer identity changed');
if (action === 'settings') {
    const set = (name, targetValue) => {
        const e = one(card, '[name="' + name + '"]');
        if (e.tagName === 'SELECT' && !Array.from(e.options).some(o => o.value === targetValue)) throw Error('Unknown option');
        e.value = targetValue;
        e.dispatchEvent(new Event('input', {bubbles:true}));
        e.dispatchEvent(new Event('change', {bubbles:true}));
    };
    set('app[name]', value.name);
    set('app[movie][category]', value.category);
    set('app[movie][language]', value.language);
    for (const [key, prefix] of [['visible','visibility'], ['highlighted','highlight'], ['all_ages','all_ages']]) {
        const checkbox = 'checkbox_' + prefix + '_' + id;
        if (window.GetFancyCheckboxState(checkbox) !== value[key]) {
            one(card, '#' + checkbox);
            // Invoke the reviewed javascript: link handler synchronously.
            window.ToggleCheckbox(checkbox);
        }
        if (window.GetFancyCheckboxState(checkbox) !== value[key]) throw Error('Checkbox readback mismatch');
    }
    return true;
}
if (action === 'drop-input') {
    if (document.getElementById('steamproject_trailer_file')) throw Error('File input already exists');
    const input = document.createElement('input');
    input.type = 'file'; input.id = 'steamproject_trailer_file';
    document.body.append(input);
    return true;
}
if (action === 'drop') {
    const input = one(document, '#steamproject_trailer_file');
    if (input.type !== 'file' || input.files.length !== 1 || input.files[0].name !== value.name || input.files[0].size !== value.bytes) throw Error('File selection mismatch');
    const target = one(card, value.thumbnail ? p.thumbnail_drop : p.video_drop);
    if (!target.getClientRects().length) throw Error('Drop target is not visible');
    const transfer = new DataTransfer(); transfer.items.add(input.files[0]);
    target.dispatchEvent(new DragEvent('drop', {bubbles:true, cancelable:true, dataTransfer:transfer}));
    input.remove();
    return true;
}
throw Error('Unsupported trailer action');
