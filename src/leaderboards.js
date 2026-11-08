// Reviewed native leaderboard forms. Player score records are outside this adapter.
const [p, app, mode, definition] = arguments;
const fail = text => { throw Error('Leaderboard template mismatch: ' + text); };
const one = (root, selector) => {
    const es = root.querySelectorAll(selector);
    if (es.length !== 1) fail('ambiguous or missing ' + selector);
    return es[0];
};
const root = one(document,p.root);
if (!one(document,p.identity).textContent.trim().endsWith('(' + app + ')')
    || document.querySelector('input[type=password]')) fail('AppID or authentication');
const normalize = s => s.replace(/[ \t]+$/gm,'').trim();
if (typeof window.SubmitCreateLeaderboard !== 'function'
    || normalize(window.SubmitCreateLeaderboard.toString()) !== normalize(p.source)) fail('creation handler');
const action = 'https://partner.steamgames.com' + p.action.replace('{app}',String(app));
const formFields = (form, create) => {
    if (form.tagName !== 'FORM' || form.method.toUpperCase() !== 'POST' || form.action !== action) fail('form destination');
    const hidden = Array.from(form.querySelectorAll('input[type=hidden]'));
    if (hidden.length !== 2 || one(form,'input[name=sessionid]').type !== 'hidden'
        || !one(form,'input[name=sessionid]').value || one(form,'input[name=name]').type !== 'hidden'
        || (create && one(form,'input[name=name]').value !== '')) fail('native identity bindings');
    if (form.elements.length !== Object.keys(p.fields).length + 2) fail('unexpected form fields');
    const fields = {};
    for (const [name, spec] of Object.entries(p.fields)) {
        const e = one(form,'[name="' + name + '"]');
        if (e.type !== spec.kind || e.disabled || e.readOnly || e.form !== form
            || (spec.kind === 'text' && e.tagName !== 'INPUT')
            || (spec.kind === 'select-one' && (e.tagName !== 'SELECT'
                || JSON.stringify(Array.from(e.options,o=>o.value+':'+o.text.trim())) !== JSON.stringify(spec.options)))) fail('field ' + name);
        fields[name] = e;
    }
    one(form,'.leaderboard_update_error');
    return fields;
};
const create = one(root,p.create_form), fields = formFields(create,true), button = one(create,p.submit);
if (button.tagName !== 'A' || button.textContent.trim() !== 'Create' || button.getAttribute('href') !== p.submit_href) fail('Create control');
const read = form => {
    const fs = formFields(form,false);
    const values = Object.fromEntries(Object.entries(fs).map(([n,e])=>[n,e.value]));
    for (const key of ['limitglobaltopentries','limitrangearounduser']) {
        if (!/^(-?\d+)$/.test(values[key]) || !Number.isSafeInteger(Number(values[key]))) fail('numeric limit');
        values[key] = Number(values[key]);
    }
    if (btoa(values.newName) !== one(form,'input[name=name]').value) fail('row name binding');
    const match = /^leaderboard_(\d+)_edit_form$/.exec(form.id);
    if (!match) fail('row identity');
    return {id:match[1],definition:values};
};
const forms = Array.from(root.querySelectorAll(p.rows));
const cards = Array.from(root.querySelectorAll(p.card));
if (cards.length !== forms.length || cards.some(c=>c.querySelectorAll(p.rows).length !== 1)) fail('record coverage');
const empty = Array.from(root.childNodes).some(n=>n.nodeType === Node.TEXT_NODE && n.textContent.trim() === p.empty_text);
if ((!forms.length && !empty) || (forms.length && empty)) fail('missing or conflicting empty state');
const rows = forms.map(read);
if (new Set(rows.map(r=>r.id)).size !== rows.length || new Set(rows.map(r=>r.definition.newName)).size !== rows.length) fail('duplicate records');
if (mode === 'read') return {app_id:app,leaderboards:rows,scope:'Leaderboard configuration; no player scores or publication status'};
if (mode !== 'fill' && mode !== 'observe') fail('unsupported action');
if (mode === 'fill') {
    if (rows.some(r=>r.definition.newName === definition.newName)) fail('name already exists');
    for (const [name,e] of Object.entries(fields)) {
        if (!Object.hasOwn(definition,name)) fail('missing setting ' + name);
        e.value = String(definition[name]);
        e.dispatchEvent(new Event('input',{bubbles:true}));
        e.dispatchEvent(new Event('change',{bubbles:true}));
        if (e.value !== String(definition[name])) fail('fill readback ' + name);
    }
    return Object.fromEntries(Object.entries(fields).map(([n,e])=>[n,e.value]));
}
window.__steamprojectLeaderboardAck = null;
window.jQuery(document).off('ajaxComplete.steamprojectLeaderboard').on('ajaxComplete.steamprojectLeaderboard',(event,xhr,options)=>{
    if (new URL(options.url,location.href).href !== action || options.type.toUpperCase() !== 'POST') return;
    let response = {};
    try { response = xhr.responseJSON || JSON.parse(xhr.responseText); } catch (_) {}
    window.__steamprojectLeaderboardAck = {ok:xhr.status >= 200 && xhr.status < 300,
        success:response.success === true || response.success === 1};
});
return true;
