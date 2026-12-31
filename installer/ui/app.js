const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (selector) => document.querySelector(selector);

/** What to do about each problem the program reports. {} is replaced by the details. */
const PROBLEMS = {
  address: '"{}" is not an address. The screen is normally at 169.254.1.0.',
  'no-cable': 'This computer sees no cable connection. Plug the ENET cable in at both ends and switch the ignition on.',
  'no-answer': 'Nothing answers at {}. Switch the ignition on, wait a minute and connect again. On a Mac, the app you started this from (Terminal, for example) must also be allowed in System Settings, Privacy & Security, Local Network.',
  closed: 'The screen answers, but SSH is switched off there. Open it the way you did for CarPlay, then connect again.',
  ssh: 'SSH answered, but the connection failed: {}',
  password: 'The car refused this password for root. If it was the saved one, type the new one.',
  safe: 'This computer\'s password safe did not answer: {}. Type the password instead.',
  lost: 'The connection to the car broke: {}. If this happened during an install, connect and check: the version before is still complete.',
  busy: 'The car is still busy with the last step. Close the dashboards first if they are open.',
  refused: 'The car stopped: {}. The version it had is still there.',
  'wrong-file': 'This is not a program for the car: {}',
  damaged: 'The download is damaged and was thrown away. Try again.',
  offline: 'GitHub cannot be reached. Versions already on this computer still work.',
  disk: 'A file on this computer cannot be read or written: {}',
  pictures: 'That folder does not hold the car pictures this program needs: {}',
  'nothing-there': 'There is no version in the car yet. Try or install one on the left.',
  restart: 'The car\'s screen refused to restart: {}',
  ended: 'The dashboards stopped with an error. The lines below say why.',
  internal: 'This should not happen: {}',
};
const WHY = {
  'none-yet': 'No versions are published yet. Until then, use a file from this computer.',
  offline: 'GitHub cannot be reached, so only versions on this computer are listed.',
  'too-often': 'GitHub was asked too often. Try again in an hour.',
};

const MENU = {
  none: 'No entry',
  ready: 'BMW Dashboards, in Media/Radio',
  restart: 'The entry appears when the car\'s screen starts again.',
  leftover: 'The entry goes away when the car\'s screen starts again.',
  off: 'The entry switched itself off, because the screen ended soon after its last five starts. Installing again switches it on.',
};

let look = null; // what the car said last, null when not connected
let versions = [];
let file = null; // a program picked from this computer
let own = null; // folder with pictures of the person's car
let job = null; // what is going on: { row, text }
let running = false;
let showing = null; // ends when the dashboards are closed

function say(text, good = false) {
  $('#message').hidden = !text;
  $('#message').classList.toggle('good', good);
  $('#message p').textContent = text ?? '';
}
const explain = (e) => (PROBLEMS[e?.code] ?? PROBLEMS.internal).replace('{}', e?.detail ?? e);

/** Only one thing at a time; every problem ends up in the message bar. */
async function during(what, work) {
  if (job) return;
  job = what;
  say('');
  draw();
  try {
    return await work();
  } catch (e) {
    say(explain(e));
    if (e?.code === 'lost') { look = null; invoke('disconnect'); }
  } finally {
    job = null;
    draw();
  }
}

function ask(title, text, yes, no = 'Cancel') {
  $('#t-ask').textContent = title;
  $('#ask-text').textContent = text;
  $('dialog button[value=yes]').textContent = yes;
  $('dialog button[value=no]').textContent = no;
  const box = $('dialog');
  box.returnValue = 'no';
  box.showModal();
  return new Promise((done) => box.addEventListener('close', () => done(box.returnValue === 'yes'), { once: true }));
}

function element(tag, text = '', props = {}) {
  return Object.assign(document.createElement(tag), { textContent: text }, props);
}

function draw() {
  const on = !!look;
  const healthy = on && look.checks.every((c) => c.state === 'good');
  $('#status').textContent = job?.text ?? (on ? 'Connected' : 'Not connected');
  $('#status').classList.toggle('on', on && !job);
  $('#disconnect').hidden = $('#restart').hidden = $('#checks').hidden = !on;
  $('#connect').hidden = on;
  $('#checks ul').replaceChildren(...(look?.checks ?? []).map((c) => {
    const li = element('li', '', { className: c.state });
    li.append(element('span', c.name), element('span', c.says));
    return li;
  }));

  for (const e of document.querySelectorAll('.car')) e.hidden = !on;
  $('#installed').textContent = look?.installed ?? 'Nothing yet';
  $('#previous').textContent = look?.previous ?? 'Nothing';
  $('#pictures').textContent = own ? `Yours, from ${own}` : look?.pictures ? 'Yours, already in the car' : 'Those built into the version';
  $('#menu').textContent = MENU[look?.menu] ?? '';
  $('#restart').classList.toggle('main', ['restart', 'leftover'].includes(look?.menu));
  $('#go-back').hidden = !look?.previous;
  $('#remove').hidden = !(look?.installed || look?.previous);

  const rows = versions.map((v) => ({ name: v.version, version: v.version, notes: v.notes, info: [v.date, v.test && 'test version', v.here && 'on this computer'].filter(Boolean).join(', ') }));
  if (file) rows.unshift({ name: file.split(/[\\/]/).pop(), file, info: 'your file' });
  const newest = versions.find((v) => !v.test)?.version;
  $('#list').replaceChildren(...rows.map((r) => {
    const li = element('li'), name = element('span');
    const current = r.version && r.version === look?.installed;
    name.append(element('b', r.name), element('small', current ? 'in the car now' : r.info));
    const word = current ? 'Install again' : look?.installed && r.version === newest ? 'Update' : 'Install';
    li.append(
      name,
      element('button', 'Try first', { disabled: !healthy || !!job, onclick: () => put(r, false) }),
      element('button', word, { disabled: !healthy || !!job, className: current ? '' : 'main', onclick: () => put(r, true) }),
    );
    const notes = r.notes?.replace(/\**Full Changelog\**:.*/, '').trim();
    if (notes) li.append(element('p', notes));
    if (job?.row === r.name) li.append(element('progress', '', { max: 1 }));
    return li;
  }));

  const there = look?.temporary ?? look?.installed;
  $('#what-shows').textContent = !on ? 'Connect first.'
    : look.temporary ? `Shows version ${look.temporary}, which is only in the car's memory: it is gone after the screen restarts.`
    : look.installed ? `Shows the installed version ${look.installed}.`
    : 'Try or install a version first.';
  const live = $('#try form').elements.values.value === 'live';
  $('#gateway').hidden = $('#read').hidden = !live;
  for (const b of [$('#show'), $('#test'), $('#read')]) b.disabled = !there || !!job;
  for (const b of [$('#connect button'), $('#again'), $('#disconnect'), $('#forget'), $('#choose'), $('#refresh'), $('#choose-pictures'), $('#go-back'), $('#remove')]) b.disabled = !!job;
  $('#restart').disabled = !!job && !running; // it closes open dashboards first
  $('#notes').disabled = !on || !!job;
  $('#control').disabled = !running;
}

/** Whether the password of the car at the typed address is kept on this computer. Only the program sees the password. */
async function known() {
  const saved = await invoke('saved');
  const { address, password } = $('#connect form').elements;
  if (saved && !known.asked) address.value = saved.replace(/:22$/, '');
  known.asked = true;
  const yes = !!saved && saved.replace(/:22$/, '') === address.value.trim().replace(/:22$/, '');
  password.placeholder = yes ? '•••••••• (saved)' : '';
  $('#forget').hidden = !yes;
  $('#kept').textContent = yes ? 'The password is kept in this computer\'s own password safe.' : 'Once it works, the password is kept in this computer\'s own password safe.';
}

async function connect(form, trust) {
  const problem = await during({ text: 'Connecting' }, async () => {
    try {
      look = await invoke('connect', { address: form.address.value, password: form.password.value, trust });
      form.password.value = '';
      await known();
    } catch (e) {
      if (e?.code !== 'other-key') throw e;
      return e;
    }
  });
  if (problem && await ask('This is not the car you connected to before', `Its key is now ${problem.detail}.\nThat is normal after its software was reinstalled, or with another car. If neither is true, cancel and check what is plugged in: the password would go to it.`, 'Trust it')) await connect(form, problem.detail);
}

const lookAgain = async () => { look = await invoke('look'); };

async function put(row, install) {
  if (install && !await ask(`Install ${row.name}?`, 'Before you start:\n• The car is parked, in P.\n• The ignition stays on and the battery is charged.\n• The cable stays in until this is done.\n\nIf the car has a version already, it is kept, so you can go back to it. No BMW file is changed; iDrive gets a new entry, "BMW Dashboards" in Media/Radio.', 'Install')) return;
  const done = await during({ row: row.name, text: install ? 'Installing, leave the cable in' : 'Copying to the car\'s memory' }, async () => {
    if (row.version) {
      await invoke('download', { version: row.version });
      versions = versions.map((v) => (v.version === row.version ? { ...v, here: true } : v));
    }
    const result = await invoke('put', { version: row.version, file: row.file, install });
    await lookAgain();
    say(install ? `Done: ${result}. After a restart of the car's screen the dashboards open from Media/Radio, "BMW Dashboards".` : 'Copied. Use "Show" to see it on the car\'s screen.', true);
    return true;
  });
  if (done && install) await restart('Installed. Restart the car\'s screen now?', 'Later');
}

async function change(command, title, text, yes) {
  if (!await ask(title, text, yes)) return;
  const done = await during({ text: 'Changing the car, leave the cable in' }, async () => {
    const result = await invoke(command);
    await lookAgain();
    say(`Done: ${result}.`, true);
    return true;
  });
  if (done) await restart('Done. Restart the car\'s screen now?', 'Later');
}

async function open(what) {
  const f = $('#try form').elements;
  if (!await ask('Is the car parked?', 'The dashboards cover the whole screen, the reversing camera too. Leave the car in P until they are closed.', 'It is parked')) return;
  $('#lines').textContent = '';
  running = what === 'show';
  showing = during({ text: { show: 'Dashboards are on the car\'s screen', read: 'Reading live values', 'screen-test': 'Testing the screen, about 20 seconds' }[what] }, () =>
    invoke('open', { what, screen: f.screen.value, mode: f.mode.value, values: f.values.value, gateway: f.gateway.value, seconds: Number(f.seconds.value) })
      .finally(() => { running = false; }));
  await showing;
}

/** iDrive reads its menu only when the screen starts. */
async function restart(title, no) {
  if (!await ask(title, 'The screen stays black for up to 4 minutes: no reversing camera, no phone, no navigation. Leave the car in P with the ignition on until it is back. Then connect here again.', 'Restart now', no)) return;
  if (running) {
    invoke('knob', { word: 'close' });
    await showing;
  }
  await during({ text: 'Restarting the car\'s screen' }, async () => {
    await invoke('restart');
    look = null;
    say('The car\'s screen restarts, which takes up to 4 minutes. Then you can connect again.', true);
  });
}

async function find() {
  const answer = await invoke('versions');
  versions = answer.list;
  $('#why').textContent = WHY[answer.why] ?? '';
}

$('#connect form').addEventListener('submit', (e) => { e.preventDefault(); connect(e.target.elements); });
$('#connect form').elements.address.addEventListener('input', known);
$('#forget').onclick = () => during({ text: 'Forgetting the password' }, async () => { await invoke('forget'); await known(); });
$('#disconnect').onclick = () => during({ text: 'Disconnecting' }, async () => { await invoke('disconnect'); look = null; });
$('#again').onclick = () => during({ text: 'Checking' }, lookAgain);
$('#refresh').onclick = () => during({ text: 'Looking for updates' }, find);
$('#choose').onclick = () => during({ text: 'Choosing a file' }, async () => { file = await invoke('choose_program') ?? file; });
$('#choose-pictures').onclick = () => during({ text: 'Choosing pictures' }, async () => { own = await invoke('choose_pictures'); });
$('#go-back').onclick = () => change('go_back', `Go back to ${look.previous}?`, 'The two versions change places, so you can return the same way. Leave the car parked and the cable in.', 'Go back');
$('#remove').onclick = () => change('remove', 'Remove the dashboards from the car?', 'Both versions and your pictures in the car are deleted. The car is then as it was before the first install; the entry in the iDrive menu goes when its screen starts again.', 'Remove');
$('#restart').onclick = () => restart('Restart the car\'s screen?');
$('#notes').onclick = () => during({ text: 'Reading' }, async () => {
  $('#lines').textContent = await invoke('notes');
});
$('#try form').addEventListener('submit', (e) => { e.preventDefault(); open('show'); });
$('#try form').addEventListener('change', (e) => { if (running && e.target.name === 'mode') invoke('knob', { word: e.target.value }); draw(); });
$('#test').onclick = () => open('screen-test');
$('#read').onclick = () => open('read');
$('#control').onclick = (e) => { const word = e.target.dataset.word; if (word) invoke('knob', { word }); };
$('#message button').onclick = () => say('');

listen('progress', (e) => { const bar = $('progress'); if (bar) bar.value = e.payload; });
listen('line', (e) => { const box = $('#lines'); box.append(`${e.payload}\n`); box.scrollTop = box.scrollHeight; });

draw();
await known();
await during({ text: 'Looking for updates' }, async () => { own = await invoke('pictures'); await find(); });
