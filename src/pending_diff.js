// Whitelisted extraction from the native technical diff, preserving text exactly.
const [p, app, mode] = arguments;
const fail = text => { throw Error('Pending diff template mismatch: ' + text); };
const one = selector => {
    const found = document.querySelectorAll(selector);
    if (found.length !== 1) fail(selector + ' is not unique');
    return found[0];
};
if (!one(p.identity).textContent.trim().endsWith('(' + app + ')')
    || one(p.heading).textContent.trim() !== p.heading_text
    || document.querySelector('input[type=password]')) fail('page identity');
const root = one(p.root), button = one(p.button), output = one(p.output);
if (!root.contains(button) || !root.contains(output) || button.tagName !== 'A'
    || button.textContent.trim() !== p.button_text || button.getAttribute('href') !== 'javascript:void(0);'
    || button.getAttribute('onclick') !== p.handler.replace('{app}', String(app))) fail('View Diffs control');
if (window.g_szBaseURL !== 'https://partner.steamgames.com') fail('request origin');
const normalize = text => text.replace(/[ \t]+$/gm, '').trim();
for (const [name, source] of Object.entries(p.sources)) {
    if (typeof window[name] !== 'function' || normalize(window[name].toString()) !== normalize(source)) fail('native ' + name);
}
if (mode === 'controls') return true;
if (mode !== 'read') fail('unsupported action');
if (!output.childNodes.length) return null; // Loading is distinct from an empty diff.
if (output.querySelectorAll(':scope > pre').length !== 1 || output.childNodes.length !== 1) fail('result structure');
const pre = output.querySelector(':scope > pre');
if (pre.attributes.length) fail('unexpected result attributes');
if (!pre.textContent.trim()) fail('empty result without native no-changes marker');
const runs = [];
const add = (kind, text) => { if (text) runs.push({kind, text}); };
function walk(node) {
    if (node.nodeType === Node.TEXT_NODE) { add('context', node.textContent); return; }
    if (node.nodeType !== Node.ELEMENT_NODE) fail('unsupported diff node');
    const attrs = Array.from(node.attributes, a => a.name);
    if (node.tagName === 'BR' && attrs.length === 0) { add('context', '\n'); return; }
    if (node.tagName === 'INS' || node.tagName === 'DEL') {
        const kind = node.tagName === 'INS' ? 'added' : 'removed';
        if (node.className !== (kind === 'added' ? 'diff_insert' : 'diff_delete')
            || attrs.some(a => a !== 'class') || node.children.length) fail('change markup');
        add(kind, node.textContent); return;
    }
    if (node.tagName !== 'SPAN' || attrs.some(a => !['class','title'].includes(a))) fail('unexpected diff element');
    if (node.className === 'diff_equal_elided') {
        if (node.textContent !== '...' || node.children.length) fail('elided context');
        add('omitted_context', node.textContent); return;
    }
    if (node.className || (node.hasAttribute('title') && !/^i=\d+$/.test(node.title))) fail('context semantics');
    for (const child of node.childNodes) walk(child);
}
for (const child of pre.childNodes) walk(child);
const text = runs.map(r => r.text).join('');
const changed = runs.filter(r => ['added','removed'].includes(r.kind));
if (text.trim() === p.no_changes) {
    if (changed.length) fail('conflicting no-changes result');
    return {app_id:app, scope:p.scope, status:'no_changes', sections:[], text, runs, source_html:output.innerHTML};
}
const headings = Array.from(text.matchAll(/=== Changes to "([^"\r\n]+)" section \(Revision (\d+) vs (\d+) \)===/g));
if (changed.length && !headings.length) fail('changes without section identity');
const sections = headings.map((match, i) => {
    const start = match.index, end = headings[i + 1]?.index ?? text.length;
    const sectionRuns = [];
    let offset = 0;
    for (const run of runs) {
        const from = Math.max(start, offset), to = Math.min(end, offset + run.text.length);
        if (from < to) sectionRuns.push({kind:run.kind, text:run.text.slice(from - offset, to - offset)});
        offset += run.text.length;
    }
    return {name:match[1], from_revision:Number(match[2]), to_revision:Number(match[3]), runs:sectionRuns,
        removed:sectionRuns.filter(r => r.kind === 'removed').map(r => r.text),
        added:sectionRuns.filter(r => r.kind === 'added').map(r => r.text),
        context_elided:sectionRuns.some(r => r.kind === 'omitted_context')};
});
if (new Set(sections.map(s => s.name)).size !== sections.length) fail('duplicate sections');
if (changed.length !== sections.reduce((n,s) => n + s.added.length + s.removed.length,0)) fail('unassigned changes');
if (!headings.length && !/^App section "[^"\r\n]+" has uncommitted changes\./.test(text)) fail('unrecognized result');
return {app_id:app, scope:p.scope, status:changed.length ? 'changes' : 'pending_without_text_changes', sections, text, runs,
    context_elided:runs.some(r => r.kind === 'omitted_context'), source_html:output.innerHTML};
