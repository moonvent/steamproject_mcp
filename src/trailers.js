// Read and validate the reviewed native editor without exposing credentials.
const [p, app, checkIdentity] = arguments;
const fail = message => { throw Error('Trailer template mismatch: ' + message); };
const one = (root, selector) => {
    const elements = root.querySelectorAll(selector);
    if (elements.length !== 1) fail(selector + ' is not unique');
    return elements[0];
};
const origin = 'https://partner.steamgames.com';
const item = location.pathname.split('/').pop();
if (checkIdentity && (location.origin !== origin || !/^\d+$/.test(item)
    || !location.pathname.startsWith('/admin/game/edit/') || window.g_AppId !== app)) fail('page identity');
if (document.querySelector('input[type=password]')) fail('password page');
const root = one(document, p.root), create = one(root, p.create_form), list = one(root, p.list);
const itemId = checkIdentity ? item : create.getAttribute('data-fixture-item');
const form = (f, path) => {
    if (f.tagName !== 'FORM' || f.method !== 'post' || f.action !== origin + path + itemId) fail('form destination');
    const token = one(f, 'input[name=sessionid]');
    if (token.type !== 'hidden' || !token.value) fail('native token control');
};
form(create, p.create_path);
const createName = one(create, 'input[name=name]'), createButton = one(create, 'button[type=submit]');
if (createName.type !== 'text' || createButton.textContent.trim() !== 'Create'
    || createButton.getAttribute('onclick') !== "return CreateMovieForApp( '#CreateMovieForm' );") fail('Create controls');
const normalize = text => text.replace(/[ \t]+$/gm, '').trim();
for (const [name, source] of Object.entries(p.sources)) {
    if (typeof window[name] !== 'function' || normalize(window[name].toString()) !== normalize(source)) fail('native handler ' + name);
}
const boolean = e => {
    if (e.type !== 'hidden' || !['', '0', '1', 'false', 'true', 'on'].includes(e.value)) fail('boolean semantics');
    return ['1', 'true', 'on'].includes(e.value);
};
const result = [], ids = new Set();
for (const card of list.querySelectorAll(p.card)) {
    const id = card.getAttribute('itemid');
    if (!/^\d+$/.test(id) || ids.has(id) || card.id !== 'movie_' + id || card.getAttribute('baseitemid') !== itemId) fail('card identity');
    ids.add(id);
    const f = one(card, 'form');
    form(f, p.save_path);
    if (f.getAttribute('onsubmit') !== 'return SetMovieData( this );') fail('Save handler');
    const hiddenId = one(f, 'input[name=movieItemID]');
    if (hiddenId.type !== 'hidden' || hiddenId.value !== id) fail('hidden trailer identity');
    const field = (name, type) => {
        const e = one(f, '[name="' + name + '"]');
        if ((type === 'select' ? e.tagName !== 'SELECT' : e.tagName !== 'INPUT' || e.type !== type) || e.disabled) fail('field ' + name);
        return e;
    };
    const name = field('app[name]', 'text'), category = field('app[movie][category]', 'select');
    const language = field('app[movie][language]', 'select'), base = field('app[movie][base_movie]', 'select');
    const categoryOptions = Object.fromEntries(Array.from(category.options, o => [o.value, o.text]));
    if (JSON.stringify(categoryOptions) !== JSON.stringify(p.categories)) fail('category options');
    const languageOptions = Array.from(language.options, o => o.value);
    if (JSON.stringify(languageOptions) !== JSON.stringify(p.languages)) fail('language options');
    if (name.getAttribute('onchange') !== `MovieNameChanged( ${id}, this )`) fail('name change handler');
    const flags = {};
    for (const [key, inputName, prefix, onchange] of [
        ['visible', 'app[visibility][visible]', 'visibility', `VisibilityCheckboxChanged(${id})`],
        ['highlighted', 'highlighted', 'highlight', ''],
        ['all_ages', 'all_ages', 'all_ages', '']
    ]) {
        const input = field(inputName, 'hidden'), anchor = one(card, '#checkbox_' + prefix + '_' + id);
        if (anchor.tagName !== 'A' || anchor.getAttribute('href') !== `javascript:ToggleCheckbox('checkbox_${prefix}_${id}');`
            || input.id !== `checkbox_${prefix}_${id}_input` || input.getAttribute('onchange') !== onchange) fail('checkbox handler');
        flags[key] = boolean(input);
    }
    const allowed = field('app[visibility][allowed_countries]', 'hidden').value;
    const restricted = field('app[visibility][restricted_countries]', 'hidden').value;
    const save = one(f, p.save);
    if (save.textContent.trim() !== 'Save' || save.getAttribute('onclick')) fail('Save control');
    const remove = one(f, p.delete);
    if (remove.tagName !== 'BUTTON' || remove.type !== 'submit' || remove.textContent.trim() !== 'X'
        || remove.getAttribute('onclick') !== 'return ConfirmDeleteTrailer( this );'
        || f.querySelector('[name=delete_trailer]')) fail('Delete control or pending deletion marker');
    const screenshot = one(card, p.thumbnail), videoDrop = one(card, p.video_drop), thumbnailDrop = one(card, p.thumbnail_drop);
    const registered = (target, handler) => {
        const events = window.$J?._data(target, 'events');
        return window.$J(target).data('drag_registered') === true
            && events?.drop?.length === 1 && events.drop[0].handler === window[handler];
    };
    if (!registered(videoDrop, 'OnMovieDrop') || !registered(thumbnailDrop, 'OnMovieScreenshotDrop')) fail('drop handlers');
    if (thumbnailDrop.textContent.trim() !== 'Drag 1920x1080px image here') fail('thumbnail semantics');
    const uploaded = one(card, '.movie_uploaded_ui'), upload = one(card, '.movie_upload_ui');
    const visible = e => e.getClientRects().length > 0;
    const preview = one(card, '.movie_preview');
    result.push({id, settings: {name: name.value, category: category.value, language: language.value, ...flags},
        base: base.value, allowed_countries: allowed, restricted_countries: restricted,
        thumbnail: screenshot.style.backgroundImage, preview: preview.getAttribute('href') || '',
        ready: visible(uploaded), upload_available: visible(upload) && visible(videoDrop),
        status: one(card, '.movie_upload_status').textContent.trim(),
        processing: one(card, '.movie_processing').classList.contains('processing'),
        error: one(card, '.movie_error').classList.contains('error')});
}
return {item_id: itemId, trailers: result, processing: one(root, '#movie_list_processing').classList.contains('processing')};
