// Synthetic description media widget with React-like fiber links (offline only).
window.g_AppId = 42;
window.__descriptionMediaFixture = true;
window.__descriptionMediaItem = '7';
const key = '__reactFiber$fixture';
const languages = [{ label: 'English', data: 0 }, { label: 'German', data: 1 }, { label: 'Russian', data: 8 }];
const select = document.createElement('select');
select.id = 'app_content_short_description__select';
for (const [value, text] of [['english', 'English'], ['german', 'German'], ['russian', 'Russian']]) select.add(new Option(text, value));
document.body.append(select);
const widget = document.createElement('div');
widget.dataset.featuretarget = 'storeadmin-app-extraassetslist';
document.body.append(widget);
const list = document.createElement('div');
const zone = document.createElement('div');
zone.className = 'DragAndDropContainer';
widget.append(list, zone);
const cdn = 'https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/42/extras/';
const images = {
    english: { encodings: [{ extension: 'mp4', url: cdn + 'a.mp4' }] },
    russian: { encodings: [{ extension: 'mp4', url: cdn + 'b.mp4' }] },
};
const nav = { memoizedProps: { navID: 'FeatureTarget_storeadmin-app-extraassetslist' }, return: null };
let rows = [];
const uploader = {
    m_urls: Object.fromEntries([
        ['strGetExtraAssets', 'ajaxgetextraassets'], ['strGetUploadUrlForAsset', 'ajaxgetuploadurlforasset'],
        ['strBeginConvert', 'ajaxbeginconvertassetasync'], ['strCheckConvertStatus', 'ajaxcheckconvertassetsstatus'],
        ['strCompleteConvert', 'ajaxtrytocompleteconvertasset'],
    ].map(([k, v]) => [k, 'https://partner.steamgames.com/admin/game/' + v + '/7'])),
    m_rgExistingAssetGroups: [{ baseFilename: 'clip', languages: [0, 8] }],
    m_rgImageSizes: [{ width: 640, height: 360 }],
    GetUploadImages() { return rows; },
    ClearImages() { rows = []; render(); },
    DeleteUploadImage() {},
    async AddImageForLanguage(file) {
        const m = file.name.match(/^(.*)_([a-z]+)\.(mp4|webm)$/);
        const lang = languages.find(l => m && l.label.toLowerCase() === m[2]);
        rows = [...rows, {
            file, filename: file.name, width: 640, height: 360, status: 'pending', message: '',
            language: lang ? lang.data : 0,
            GetCurrentImageOption: () => ({ groupName: m ? m[1] : file.name }),
            IsValidAssetType: () => ({ needsCrop: false, error: undefined, warnings: [] }),
        }];
        render();
        return true;
    },
    async UploadAllImages() {
        for (const r of rows) r.status = 'processing';
        setTimeout(() => {
            for (const r of rows) {
                r.status = 'success';
                images.german = { encodings: [{ extension: 'mp4', url: cdn + 'c.mp4' }] };
            }
            uploader.m_rgExistingAssetGroups = [{ baseFilename: 'clip', languages: [0, 1, 8] }];
            render();
        }, 200);
    },
};
window.__descriptionMediaUploader = uploader;
const onDropFiles = files => { for (const f of files) uploader.AddImageForLanguage(f); };
const owner = { memoizedProps: { imageUploader: uploader }, return: nav };
const drop = { memoizedProps: { onDropFiles }, return: owner };
const zoneFiber = { memoizedProps: { className: 'DragAndDropContainer' }, return: drop, child: null };
// The DOM node references a stale alternate fiber; the current tree holds the rows.
const staleZone = { memoizedProps: { className: 'DragAndDropContainer' }, return: drop, child: null, alternate: zoneFiber };
zoneFiber.alternate = staleZone;
zone[key] = staleZone;
const form = document.createElement('form');
form.style.display = 'none';
const input = document.createElement('input');
input.type = 'file';
input.multiple = true;
input.accept = 'image/png, image/jpeg, image/gif, image/webp';
input[key] = { memoizedProps: { type: 'file' }, return: { memoizedProps: { onDropFiles }, return: owner } };
input.addEventListener('change', () => { onDropFiles(input.files); input.value = ''; });
form.append(input);
document.body.append(form);
function render() {
    list.replaceChildren();
    const entry = document.createElement('div');
    entry.title = '{STEAM_APP_IMAGE}/extras/clip';
    entry[key] = { memoizedProps: { title: entry.title }, return: { memoizedProps: { extraAsset: { extra_asset_name: entry.title, images } }, return: nav } };
    list.append(entry);
    zone.replaceChildren();
    let previous = null;
    for (const row of rows) {
        const rowFiber = { memoizedProps: { asset: row }, return: zoneFiber, child: null, sibling: null };
        // Native dropdowns nest an inner component that repeats the outer props.
        const outer = { memoizedProps: { rgOptions: languages, selectedOption: row.language }, return: rowFiber, child: null, sibling: null };
        outer.child = { memoizedProps: { rgOptions: languages, selectedOption: row.language }, return: outer, child: null, sibling: null };
        rowFiber.child = outer;
        if (previous) previous.sibling = rowFiber; else zoneFiber.child = rowFiber;
        previous = rowFiber;
    }
    if (!rows.length) zoneFiber.child = null;
    if (rows.length) {
        const bar = document.createElement('div');
        for (const [label, fn] of [['Upload', () => uploader.UploadAllImages()], ['Clear', () => uploader.ClearImages()]]) {
            const b = document.createElement('button');
            b.type = 'button';
            b.textContent = label;
            b.onclick = fn;
            bar.append(b);
        }
        zone.append(bar);
    }
}
render();
