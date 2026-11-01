// Native build-review form inspection and explicitly requested attestations.
const [p, app, mode, value] = arguments;
const fail = text => { throw Error('Build review template mismatch: ' + text); };
const one = (root, selector) => {
    const es = root.querySelectorAll(selector);
    if (es.length !== 1) fail(selector + ' is not unique');
    return es[0];
};
const root = one(document, p.root), identity = one(document, p.identity);
if (!identity.innerText.trim().split('\n')[0].trim().endsWith('(' + app + ')')
    || document.querySelector('input[type=password]')) fail('AppID or authentication');
const steps = Array.from(root.querySelectorAll(p.step)).filter(e =>
    Array.from(e.querySelectorAll('.content > .title')).some(t => t.textContent.trim() === p.step_title));
if (steps.length !== 1) fail('Game Build section');
const step = steps[0], dialog = one(document,p.dialog), notes = one(dialog,p.notes), submit = one(dialog,p.submit);
if (one(dialog,'h2.title_text').textContent.trim() !== p.heading
    || notes.tagName !== 'TEXTAREA' || notes.disabled || notes.readOnly
    || submit.tagName !== 'BUTTON' || submit.type !== 'submit' || submit.textContent.trim() !== p.submit_text
    || submit.getAttribute('onclick') !== 'MarkBuildReadyForReview()') fail('modal semantics');
if (typeof window.g_sessionID !== 'string' || !/^[a-zA-Z0-9]+$/.test(window.g_sessionID)) fail('native session binding');
const normalize = text => text.replace(/[ \t]+$/gm,'').trim();
for (const [name,source] of Object.entries(p.sources)) {
    const expected = source.replaceAll('{app}',String(app)).replaceAll('{sessionid}',window.g_sessionID);
    if (typeof window[name] !== 'function' || normalize(window[name].toString()) !== normalize(expected)) fail('native handler ' + name);
}
const assertions = {};
if (dialog.querySelectorAll('input.confirm_build_ready_checkbox').length !== Object.keys(p.assertions).length) fail('extra or missing attestations');
for (const [key, a] of Object.entries(p.assertions)) {
    const e = one(dialog,a.selector), label = one(dialog,'label[for="' + e.id + '"]');
    if (e.tagName !== 'INPUT' || e.type !== 'checkbox' || e.disabled
        || !e.classList.contains('confirm_build_ready_checkbox')
        || e.getAttribute('onchange') !== 'UpdateBuildReadySubmitState();'
        || label.textContent.trim() !== a.label) fail('attestation ' + key);
    const details = e.closest('.checkboxRow')?.nextElementSibling;
    if (!details?.classList.contains('checkboxDetails')) fail('attestation details');
    assertions[key] = {label:a.label, checked:e.checked, details:details.textContent.trim(),
        items:Array.from(details.querySelectorAll('.feature_tag'), e=>e.textContent.trim())};
}
const openers = Array.from(document.querySelectorAll(p.opener));
if (openers.length > 1) fail('ambiguous modal opener');
if (openers.length && (!step.contains(openers[0]) || openers[0].tagName !== 'A'
    || openers[0].textContent.trim() !== p.opener_text || openers[0].getAttribute('href') !== '#'
    || openers[0].getAttribute('onclick') !== p.opener_handler)) fail('modal opener');
const queued = Array.from(step.querySelectorAll('p.inprogress > span')).filter(e=>e.textContent.trim() === p.queue_text);
if (queued.length > 1 || (queued.length && openers.length)) fail('conflicting review state');
const status = queued.length ? 'in_review' : openers.length ? 'ready_to_submit' : 'unsupported';
if (mode === 'observe') {
    window.__steamprojectBuildReviewAck = null;
    try { sessionStorage.removeItem('steamprojectBuildReviewAck'); } catch (_) {}
    window.$J(document).off('ajaxComplete.steamprojectBuildReview').on('ajaxComplete.steamprojectBuildReview', (event,xhr,options) => {
        const u = new URL(options.url,location.href);
        if (u.origin !== 'https://partner.steamgames.com' || u.pathname !== p.submit_path.replace('{app}',String(app))
            || options.type.toUpperCase() !== 'POST') return;
        let response = {};
        try { response = xhr.responseJSON || JSON.parse(xhr.responseText); } catch (_) {}
        const ack = {ok:xhr.status >= 200 && xhr.status < 300, success:response?.success === 1 || response?.success === true};
        window.__steamprojectBuildReviewAck = ack;
        try { sessionStorage.setItem('steamprojectBuildReviewAck',JSON.stringify(ack)); } catch (_) {}
    });
    return true;
}
if (mode === 'fill') {
    if (status !== 'ready_to_submit' || !dialog.getClientRects().length) fail('review is unavailable or modal is closed');
    for (const [key,a] of Object.entries(p.assertions)) {
        if (value.attestations[key] !== true) fail('missing explicit attestation ' + key);
        const e = one(dialog,a.selector);
        if (!e.checked) e.click();
        if (!e.checked) fail('checkbox readback');
    }
    notes.value = value.notes;
    notes.dispatchEvent(new Event('input',{bubbles:true}));
    notes.dispatchEvent(new Event('change',{bubbles:true}));
    if (notes.value !== value.notes || submit.disabled || !window.BAllBuildReadyCheckboxesChecked()) fail('fill readback');
    return true;
}
if (mode !== 'read') fail('unsupported action');
const dates = Array.from(step.querySelectorAll('p.request_date'));
if (dates.length > 1) fail('submission date');
return {app_id:app,status,state_text:step.textContent.trim(),submitted_on:dates[0]?.textContent.trim() ?? null,
    assertions,features:assertions.all_listed_features_implemented.items,
    languages:assertions.all_promised_languages_present.items,modal_open:dialog.getClientRects().length > 0};
