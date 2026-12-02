// Reviewed adapter for the store description "Upload Custom Images" widget.
// Reads React-owned state of the native extra-asset uploader; never posts to Steam itself.
const [p, page, app, action, payload] = arguments;
const fail = s => { throw Error('Description media template mismatch: ' + s); };
const fixture = location.protocol === 'data:' && window.__descriptionMediaFixture === true;
if (window.g_AppId !== app || document.querySelector('input[type=password]')) fail('AppID or authentication');
if (!fixture && location.origin !== page.origin) fail('editor origin');
const path = fixture ? page.path_prefix + window.__descriptionMediaItem : location.pathname.replace(/\/$/, '');
const item = path.slice(page.path_prefix.length);
if (!path.startsWith(page.path_prefix) || !/^[0-9]+$/.test(item)) fail('editor item');

const one = (selector, root = document) => { const a = root.querySelectorAll(selector); if (a.length !== 1) fail(selector); return a[0]; };
const fiberOf = e => { const k = Object.keys(e).find(k => k.startsWith('__reactFiber$')); return k ? e[k] : null; };
const upTo = (f, key, limit = 40) => { for (let i = 0; f && i < limit; i++, f = f.return) if (f.memoizedProps && f.memoizedProps[key] !== undefined && f.memoizedProps[key] !== null) return f; return null; };
const widget = one(p.widget);
const zone = one(p.drop_zone, widget);
const zoneFiber = fiberOf(zone);
if (!zoneFiber) fail('drop zone owner');
const nav = upTo(zoneFiber, 'navID');
if (!nav || nav.memoizedProps.navID !== p.nav_id) fail('feature target');
const dropOwner = upTo(zoneFiber, 'onDropFiles');
const uploaderOwner = upTo(zoneFiber, 'imageUploader');
if (!dropOwner || !uploaderOwner) fail('native uploader owner');
const up = uploaderOwner.memoizedProps.imageUploader;
for (const m of p.uploader_methods) if (typeof up[m] !== 'function') fail('uploader method ' + m);
const urls = up.m_urls || {};
const endpoints = Object.keys(p.endpoints).sort();
if (JSON.stringify(Object.keys(urls).sort()) !== JSON.stringify(endpoints)) fail('endpoint set');
for (const k of endpoints) if (urls[k] !== page.origin + p.endpoint_prefix + p.endpoints[k] + '/' + item) fail('endpoint ' + k);

// The native file input is portaled into <body>; it must call this widget's drop handler.
const inputs = [...document.querySelectorAll(p.file_input)].filter(i => {
    const o = upTo(fiberOf(i), 'onDropFiles');
    return o && o.memoizedProps.onDropFiles === dropOwner.memoizedProps.onDropFiles;
});
if (inputs.length !== 1) fail('file input');
const input = inputs[0];
if (input.type !== 'file' || !input.multiple || input.accept !== p.input_accept || !input.form || input.form.style.display !== 'none') fail('file input semantics');

const languageLabels = () => {
    const s = one(p.language_select);
    if (s.tagName !== 'SELECT') fail('language select');
    return Object.fromEntries([...s.options].map(o => [o.value, o.text.trim()]));
};
const assets = () => [...widget.querySelectorAll('[title]')].filter(e => e.title.startsWith(p.asset_prefix)).map(e => {
    const owner = upTo(fiberOf(e), 'extraAsset', 4);
    const a = owner && owner.memoizedProps.extraAsset;
    if (!a || a.extra_asset_name !== e.title || !a.images || typeof a.images !== 'object') fail('asset entry');
    const images = {};
    for (const [lang, v] of Object.entries(a.images)) {
        if (!/^[a-z_]+$/.test(lang) || !v || !Array.isArray(v.encodings)) fail('asset language');
        images[lang] = v.encodings.map(x => {
            if (typeof x.extension !== 'string' || typeof x.url !== 'string') fail('asset encoding');
            return { extension: x.extension, url: x.url };
        });
    }
    return { name: e.title.slice(p.asset_prefix.length), reference: e.title, images };
});
const groups = () => (up.m_rgExistingAssetGroups || []).map((g, i) => ({
    name: g.baseFilename, languages: [...g.languages],
    size: up.m_rgImageSizes && up.m_rgImageSizes[i] ? { width: up.m_rgImageSizes[i].width, height: up.m_rgImageSizes[i].height } : null,
}));
// Each queued row renders a native language dropdown: options carry numeric language IDs.
// A DOM node may reference either the current or the alternate React fiber, so both
// trees are searched; within one tree an asset owns exactly one outer dropdown.
const dropdowns = () => {
    const out = new Map();
    const visit = (f, seen) => {
        for (let c = f.child; c; c = c.sibling) {
            const props = c.memoizedProps;
            if (props && Array.isArray(props.rgOptions) && typeof props.selectedOption === 'number'
                && props.rgOptions.length > 0 && props.rgOptions.every(o => typeof o.data === 'number' && typeof o.label === 'string')) {
                // The outermost dropdown component owns the selection; inner fibers repeat its props.
                const row = upTo(c, 'asset', 12);
                if (row) {
                    const asset = row.memoizedProps.asset;
                    if (seen.has(asset)) fail('duplicate language dropdown');
                    seen.add(asset);
                    if (!out.has(asset)) out.set(asset, []);
                    out.get(asset).push(props);
                    continue;
                }
            }
            visit(c, seen);
        }
    };
    for (const tree of [zoneFiber, zoneFiber.alternate]) if (tree) visit(tree, new Set());
    return out;
};
const text = v => typeof v === 'string' ? v : (v ? 'native error element' : '');
const queue = () => {
    const menus = dropdowns();
    return up.GetUploadImages().map(x => {
        const option = x.GetCurrentImageOption();
        const menu = (menus.get(x) || []).find(m => m.selectedOption === x.language);
        const chosen = menu && menu.rgOptions.find(o => o.data === menu.selectedOption);
        let check = null;
        try { check = x.IsValidAssetType(undefined, undefined); } catch (e) { check = { error: String(e) }; }
        return {
            filename: x.filename, size: x.file && x.file.size, width: x.width, height: x.height,
            status: x.status, message: text(x.message), language_id: x.language,
            language_label: chosen && menu.selectedOption === x.language ? chosen.label : null,
            group: option ? option.groupName : null,
            error: check && check.error ? text(check.error) : null,
            needs_crop: !!(check && check.needsCrop),
            warnings: check && Array.isArray(check.warnings) ? check.warnings.map(text) : [],
        };
    });
};
const buttons = label => [...zone.querySelectorAll('button')].filter(b => b.textContent.trim() === label);
const consistent = () => {
    const a = assets(), g = groups();
    return a.length === g.length && g.every(x => {
        const m = a.find(v => v.name === x.name);
        return m && Object.keys(m.images).length === x.languages.length;
    });
};

if (action === 'read') return { item_id: item, assets: assets(), groups: groups(), consistent: consistent(), queue: queue(), languages: languageLabels() };
if (action === 'input') { if (up.GetUploadImages().length) fail('native upload queue is not empty'); return input; }
if (action === 'queue') return queue();
if (action === 'count') return up.GetUploadImages().length;
if (action === 'clear') {
    if (!up.GetUploadImages().length) return { cleared: 0 };
    const b = buttons(p.clear_text);
    if (b.length !== 1 || b[0].disabled) fail('Clear button');
    const n = up.GetUploadImages().length;
    b[0].click();
    return { cleared: n };
}
if (action === 'upload') {
    const rows = up.GetUploadImages();
    if (rows.length !== payload.count || rows.some(x => x.status !== 'pending')) fail('queue changed before Upload');
    const b = buttons(p.upload_text);
    const c = buttons(p.clear_text);
    if (b.length !== 1 || c.length !== 1 || b[0].disabled || b[0].parentElement !== c[0].parentElement) fail('Upload button');
    b[0].click();
    return { clicked: true };
}
fail('unknown action');
