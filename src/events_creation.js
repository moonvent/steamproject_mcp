// Reviewed local chooser navigation. This does not Save or publish an event.
const [p, app, step, mode] = arguments;
const c = p.creation_steps[step];
const fail = message => { throw Error(message); };
const fixture = location.protocol === 'data:' && window.__eventCreationFixture === app;
if (!c || (!fixture && (location.origin !== p.origin || location.pathname !== c.path.replace('{app}', String(app)) || location.search || location.hash)))
    fail('Wrong event creation page or AppID');
if (document.querySelector('input[type=password]')) fail('Authentication required');
const identities = [...document.querySelectorAll(c.identity.replaceAll('{app}', String(app)))].filter(e => e.getClientRects().length);
if (identities.length !== 1 || !identities[0].textContent.trim() || !document.body.innerText.includes(c.heading))
    fail('Missing event chooser identity');
const choices = [...document.querySelectorAll(c.selector)].filter(e => e.getClientRects().length &&
    [...e.querySelectorAll(c.label_selector)].some(label => label.textContent.trim() === c.label));
if (choices.length !== 1) fail('Expected one reviewed event choice');
const choice = choices[0];
const props = Object.keys(choice).filter(key => key.startsWith('__reactProps'));
if (props.length !== 1 || typeof choice[props[0]].onClick !== 'function' || choice[props[0]].onClick.toString() !== c.handler)
    fail('Changed event chooser handler');
if (mode !== 'identity' && mode !== 'select') fail('Unsupported event chooser operation');
if (mode === 'select') choice.click();
return {selected: mode === 'select' ? c.label : null, saved: false, publication_performed: false};
