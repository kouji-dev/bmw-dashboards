// The car, simulated: idle uses the values logged on 2026-12-28 (car-log.md, section 2);
// every other situation is sample data. Only values read from this car may be added here.
(self.DS = self.DS || []).push(function (ds) {
  const still = matchMedia('(prefers-reduced-motion: reduce)');
  const IDLE = { rpm: 768, speed: 0, oil: 102, coolant: 96, fuel: 60, battery: 13.9, boost: -0.7, torque: 18, use: 0.8, intake: 67, rail: 134, odometer: 45686 };
  const NONE = Object.fromEntries(Object.keys(IDLE).map((k) => [k, null]));
  const DASHBOARDS = ['home', 'drive', 'engine', 'warmup'];
  // BMW's driving.mode values (car-log.md, section 3); anything unknown looks like Comfort
  const FROM_BMW = { 2: 'comfort', 3: 'comfort', 9: 'comfort', 4: 'sport', 5: 'sport', 7: 'eco', 8: 'eco' };
  const situation = ds.persisted('car:situation', 'idle'), mode = ds.persisted('car:mode', 'comfort'), held = ds.persisted('car:speed', 90);
  const focus = ds.signal(0), t = ds.signal(0), last = ds.signal('home'), lights = ds.signal(false), effects = ds.persisted('car:effects', true);
  const minutes = ds.computed(() => (situation.value === 'cold' ? Math.min(15, 1.5 + t.value * 6 / 60) : 15));

  // the gearbox of each mode: Sport holds the gears, Eco shifts early. KMH = km/h per 1000 rpm in each gear (sample)
  const KMH = [8, 14, 22, 31, 40, 48, 57], SHIFT = { eco: [2300, 1700], comfort: [3700, 2300], sport: [6150, 4000] }, RUN = { eco: [84, 5.5], comfort: [120, 4.5], sport: [178, 4] };
  function engine(speed, pull) {
    const g = KMH.findIndex((k) => speed / k * 1000 < SHIFT[mode.value][pull ? 0 : 1]), i = g < 0 ? 6 : g;
    return { ...IDLE, speed, rpm: Math.max(900, speed / KMH[i] * 1000), intake: 34, oil: 104, coolant: 98 };
  }
  // 24 s loop: pull away through the gears, cruise, slow down
  function drive(s) {
    const p = s % 24, [top, tau] = RUN[mode.value], peak = top * (1 - Math.exp(-12 / tau)), pull = p < 12, cruise = p >= 12 && p < 18, hard = { eco: .45, comfort: .75, sport: 1 }[mode.value];
    const speed = pull ? top * (1 - Math.exp(-p / tau)) : cruise ? peak : peak * (1 - (p - 18) / 6), c = engine(speed, pull);
    return { ...c, boost: pull ? 1.2 * hard : cruise ? 0.1 : -0.7, torque: pull ? 285 * hard : cruise ? 70 : 0, use: pull ? 30 * hard : cruise ? .055 * speed : 0, rail: pull ? 205 : 140 };
  }
  // the speed held on the test bench: just enough engine to keep it
  function hold(speed) {
    if (!speed) return IDLE;
    const load = Math.pow(speed / 200, 2);
    return { ...engine(speed, false), boost: -.6 + 1.5 * load, torque: 25 + 240 * load, use: speed / 100 * (4.4 + 9 * load), rail: 140 + 60 * load };
  }
  const car = ds.computed(() => {
    const s = situation.value, c = ds.use('curve');
    if (s === 'lost') return NONE;
    if (s === 'drive') return drive(t.value);
    if (s === 'hold') return hold(held.value);
    if (s === 'hot') return { ...drive(14), coolant: 118, oil: 126 };
    if (s === 'cold' && c) return { ...IDLE, rpm: 1150, oil: c.oil(minutes.value), coolant: c.coolant(minutes.value), intake: 9 };
    return { ...IDLE, rpm: 768 + Math.round(Math.sin(t.value * 1.7) * 5) };
  });
  const notice = ds.computed(() => (situation.value === 'hot' ? 'hot' : situation.value === 'lost' ? 'lost' : null));
  // the red zone: from 3000 rpm with oil at 20 °C or less to 6500 at 80 °C (proposal)
  const limit = ds.computed(() => { const o = car.value.oil; return o == null ? 6500 : 3000 + Math.min(1, Math.max(0, (o - 20) / 60)) * 3500; });
  // the home screen's one line: the first thing that needs attention
  const health = ds.computed(() => {
    const m = ds.use('metrics'), c = car.value;
    if (situation.value === 'lost') return ['No data from the engine.', 'Trying to reconnect.'];
    if (m) for (const id of ['coolant', 'oil', 'battery', 'fuel']) if (m.bad(m.M[id], c[id])) return [m.M[id].label + (c[id] >= (m.M[id].high ?? Infinity) ? ' is too hot.' : ' is low.'), 'Ease off and check it.', 'warn'];
    if (c.oil < 80) return ['Engine is cold.', 'Keep the revs low for now.'];
    return ['Ready to drive.', 'Oil, coolant, battery and fuel are fine.', 'fine'];
  });
  const menu = ds.computed(() => {
    const warm = car.value.oil == null ? 'No data' : car.value.oil >= 80 ? 'Oil is warm' : 'Oil is cold';
    return [
      { name: 'Home', note: 'Your X1', go: 'home' }, { name: 'Drive', note: 'Speed and revs', go: 'drive' }, { name: 'Engine', note: 'Boost and torque', go: 'engine' }, { name: 'Warm-up', note: warm, go: 'warmup' },
      { name: 'Effects', note: effects.value ? 'On' : 'Off', act() { effects.value = !effects.value; } },
      { name: 'iDrive', note: 'Close my apps', go: 'idrive' },
    ];
  });

  const here = () => location.hash.slice(1) || 'home';
  const go = (id) => { if (!document.getElementById(id)) return; if (DASHBOARDS.includes(id)) last.value = id; location.hash = id; };
  ds.provide('app', {
    car, situation, mode, health, focus, paint: '#1560b0',                 // Misano Blue Metallic, approximate
    modes: [['eco', 'Eco Pro'], ['comfort', 'Comfort'], ['sport', 'Sport']], modeFromBmw(n) { mode.value = FROM_BMW[n] ?? 'comfort'; },
    minutes, notice, limit, menu, effects, open: go,
    lights,                                                                // only the look of the 3D car: the real lights cannot be read yet
    situations: [['idle', 'Idle'], ['drive', 'Driving'], ['cold', 'Cold start'], ['hot', 'Too hot'], ['lost', 'No data'], ['reverse', 'Reversing']],
    setSituation(s) { t.value = 0; situation.value = s; if (s === 'reverse') go('reverse'); else if (here() === 'reverse') go(last.value); },
    holdSpeed(n) { held.value = n; if (situation.peek() !== 'hold') { situation.value = 'hold'; if (here() === 'reverse') go(last.value); } },
    turn(d) {
      const h = here(), n = DASHBOARDS.length;
      if (h === 'menu') focus.value = Math.min(menu.value.length - 1, Math.max(0, focus.value + d));
      else if (DASHBOARDS.includes(h)) go(DASHBOARDS[(DASHBOARDS.indexOf(h) + d + n) % n]);
    },
    press() {
      const h = here();
      if (h === 'idrive') go(last.value);
      else if (h === 'menu') { const it = menu.value[focus.value]; it.act ? it.act() : go(it.go); }
      else if (DASHBOARDS.includes(h)) { last.value = h; focus.value = DASHBOARDS.indexOf(h); go('menu'); }
    },
    back() { const h = here(); if (h === 'menu') go(last.value); else if (DASHBOARDS.includes(h)) { last.value = h; go('idrive'); } },
  });
  ds.effect(() => { document.documentElement.dataset.theme = mode.value; });
  // ten updates a second; with reduced motion the values hold still
  setInterval(() => { if (!still.matches && !document.hidden) t.value = t.value + 0.1; }, 100);
});
