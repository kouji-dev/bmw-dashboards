/* components/bundle.js — the whole design system in one classic script: the kit, then every component (its markup,
   behaviour and shadow-root CSS together). No imports, no network: it runs the same on disk and on a Claude Design
   canvas, where the system is installed as ds/<folder>/components/bundle.js.
   1. @preact/signals-core 1.14.4 (MIT, Preact Team, https://github.com/preactjs/signals). To upgrade, replace the
      next line with the new dist/signals-core.min.js (UMD, global preactSignalsCore). */
!function(i,t){"object"==typeof exports&&"undefined"!=typeof module?t(exports):"function"==typeof define&&define.amd?define(["exports"],t):t((i||self).preactSignalsCore={})}(this,function(i){var t=Symbol.for("preact-signals");function n(){if(!(e>1)){var i,t=!1;!function(){var i=d;d=void 0;while(void 0!==i){var t=i.S;if(t.v===i.v)for(var n=t.t;void 0!==n;n=n.x)if(n.i===i.i)n.i=t.i;i=i.o}}();while(void 0!==s){var n=s;s=void 0;v++;while(void 0!==n){var r=n.u;n.u=void 0;n.f&=-3;if(!(8&n.f)&&w(n))try{n.c()}catch(n){if(!t){i=n;t=!0}}n=r}}v=0;e--;if(t)throw i}else e--}function r(i){if(e>0)return i();c=++u;e++;try{return i()}finally{n()}}var o,f=void 0;function h(i){var t=f,n=o;f=void 0;o=void 0;try{return i()}finally{f=t;o=n}}var s=void 0,e=0,v=0,u=0,c=0,d=void 0,a=0;function l(i){if(void 0!==f){var t=i.n;if(void 0===t||t.t!==f){t={i:0,S:i,p:f.s,n:void 0,t:f,e:void 0,x:void 0,r:t};if(void 0!==f.s)f.s.n=t;f.s=t;i.n=t;if(32&f.f)i.S(t);return t}else if(-1===t.i){t.i=0;if(void 0!==t.n){t.n.p=t.p;if(void 0!==t.p)t.p.n=t.n;t.p=f.s;t.n=void 0;f.s.n=t;f.s=t}return t}}}function y(i,t){this.v=i;this.i=0;this.n=void 0;this.t=void 0;this.l=0;this.W=null==t?void 0:t.watched;this.Z=null==t?void 0:t.unwatched;this.name=null==t?void 0:t.name}y.prototype.brand=t;y.prototype.h=function(){return!0};y.prototype.S=function(i){var t=this,n=this.t;if(n!==i&&void 0===i.e){i.x=n;this.t=i;if(void 0!==n)n.e=i;else h(function(){var i;null==(i=t.W)||i.call(t)})}};y.prototype.U=function(i){var t=this;if(void 0!==this.t){var n=i.e,r=i.x;if(void 0!==n){n.x=r;i.e=void 0}if(void 0!==r){r.e=n;i.x=void 0}if(i===this.t){this.t=r;if(void 0===r)h(function(){var i;null==(i=t.Z)||i.call(t)})}}};y.prototype.subscribe=function(i){var t=this;return j(function(){var n=t.value;h(function(){return i(n)})},{name:"sub"})};y.prototype.valueOf=function(){return this.value};y.prototype.toString=function(){return this.value+""};y.prototype.toJSON=function(){return this.value};y.prototype.peek=function(){var i=this;return h(function(){return i.value})};Object.defineProperty(y.prototype,"value",{get:function(){var i=l(this);if(void 0!==i)i.i=this.i;return this.v},set:function(i){if(i!==this.v){if(v>100)throw new Error("Cycle detected");!function(i){if(0!==e&&0===v)if(i.l!==c){i.l=c;d={S:i,v:i.v,i:i.i,o:d}}}(this);this.v=i;this.i++;a++;e++;try{for(var t=this.t;void 0!==t;t=t.x)t.t.N()}finally{n()}}}});function w(i){for(var t=i.s;void 0!==t;t=t.n)if(t.S.i!==t.i||!t.S.h()||t.S.i!==t.i)return!0;return!1}function p(i){for(var t=i.s;void 0!==t;t=t.n){var n=t.S.n;if(void 0!==n)t.r=n;t.S.n=t;t.i=-1;if(void 0===t.n){i.s=t;break}}}function b(i){var t=i.s,n=void 0;while(void 0!==t){var r=t.p;if(-1===t.i){t.S.U(t);if(void 0!==r)r.n=t.n;if(void 0!==t.n)t.n.p=r}else n=t;t.S.n=t.r;if(void 0!==t.r)t.r=void 0;t=r}i.s=n}function _(i,t){y.call(this,void 0,t);this.x=i;this.s=void 0;this.g=a-1;this.f=4}_.prototype=new y;_.prototype.h=function(){this.f&=-3;if(1&this.f)return!1;if(32==(36&this.f))return!0;this.f&=-5;if(this.g===a)return!0;this.g=a;this.f|=1;if(this.i>0&&!w(this)){this.f&=-2;return!0}var i=f;try{p(this);f=this;var t=this.x();if(16&this.f||this.v!==t||0===this.i){this.v=t;this.f&=-17;this.i++}}catch(i){this.v=i;this.f|=16;this.i++}f=i;b(this);this.f&=-2;return!0};_.prototype.S=function(i){if(void 0===this.t){this.f|=36;for(var t=this.s;void 0!==t;t=t.n)t.S.S(t)}y.prototype.S.call(this,i)};_.prototype.U=function(i){if(void 0!==this.t){y.prototype.U.call(this,i);if(void 0===this.t){this.f&=-33;for(var t=this.s;void 0!==t;t=t.n)t.S.U(t)}}};_.prototype.N=function(){if(!(2&this.f)){this.f|=6;for(var i=this.t;void 0!==i;i=i.x)i.t.N()}};Object.defineProperty(_.prototype,"value",{get:function(){if(1&this.f)throw new Error("Cycle detected");var i=l(this);this.h();if(void 0!==i)i.i=this.i;if(16&this.f)throw this.v;return this.v}});function g(i){var t=i.m;i.m=void 0;if("function"==typeof t){e++;var r=f;f=void 0;try{t()}catch(t){i.f&=-2;i.f|=8;x(i);throw t}finally{f=r;n()}}}function x(i){for(var t=i.s;void 0!==t;t=t.n)t.S.U(t);i.x=void 0;i.s=void 0;g(i)}function m(i){if(f!==this)throw new Error("Out-of-order effect");b(this);f=i;this.f&=-2;if(8&this.f)x(this);n()}function S(i,t){this.x=i;this.m=void 0;this.s=void 0;this.u=void 0;this.f=32;this.name=null==t?void 0:t.name;if(o)o.push(this)}S.prototype.c=function(){var i=this.S();try{if(8&this.f)return;if(void 0===this.x)return;var t=this.x();if("function"==typeof t)this.m=t}finally{i()}};S.prototype.S=function(){if(1&this.f)throw new Error("Cycle detected");this.f|=1;this.f&=-9;g(this);p(this);e++;var i=f;f=this;return m.bind(this,i)};S.prototype.N=function(){if(!(2&this.f)){this.f|=2;this.u=s;s=this}};S.prototype.d=function(){this.f|=8;if(!(1&this.f))x(this)};S.prototype.dispose=function(){this.d()};function j(i,t){var n=new S(i,t);try{n.c()}catch(i){n.d();throw i}var r=n.d.bind(n);r[Symbol.dispose]=r;return r}function E(i){return function(){var t=arguments,n=this;return r(function(){return h(function(){return i.apply(n,[].slice.call(t))})})}}function T(){var i=o;o=[];return function(){var t=o;if(o&&i)i=i.concat(o);o=i;return t}}var C=function(i){for(var t in i){var n=i[t];if("function"==typeof n)i[t]=E(n);else if("object"==typeof n&&null!==n&&!("brand"in n))C(n)}};i.Computed=_;i.Effect=S;i.Signal=y;i.action=E;i.batch=r;i.computed=function(i,t){return new _(i,t)};i.createModel=function(i){return function(){var t,n,r=T();try{n=i.apply(void 0,[].slice.call(arguments))}catch(i){o=void 0;throw i}finally{t=r()}C(n);n[Symbol.dispose]=E(function(){if(t)for(var i=0;i<t.length;i++)t[i].dispose();t=void 0});return n}};i.effect=j;i.signal=function(i,t){return new y(i,t)};i.untracked=h});

/* ─────────────────────────────────────────────────────────────────────────────────────────────────────────────
   2. The kit — the one runtime every component and page uses, in design/ on disk and on a Claude Design canvas.

   Load order doesn't matter: on the canvas, head scripts may run in any order, so every other file (an app's
   shared/store.js) registers through the queue:   (self.DS = self.DS || []).push(function (ds) { … });
   ───────────────────────────────────────────────────────────────────────────────────────────────────────────── */
(function (g) {
  'use strict';
  if (g.DS && g.DS.ready) return;                         // already loaded on this page
  var S = g.preactSignalsCore;
  var ESC = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
  var RAW = '__ds_raw';

  // A component's shadow-root CSS, written beside its class in this file: page styles (bundle.css) don't reach
  // inside a shadow root, tokens (custom properties) do. One sheet per component, shared by every instance.
  // Used as a tag, ds.css`…`, so backslashes in CSS (content: '\2192') stay as written.
  function css(strings) {
    var sheet = new CSSStyleSheet();
    sheet.replaceSync(typeof strings === 'string' ? strings : String.raw.apply(String, arguments));
    return sheet;
  }

  // A React component that renders a custom element, so a canvas page can also place it with
  // <x-import component-from-global-scope="Ns.Button" variant="ghost">. Props become attributes
  // (camelCase → kebab-case, true → present, false/null → absent); children pass through.
  function react(tag) {
    return function (props) {
      var a = {};
      for (var k in props) {
        var v = props[k];
        if (k === 'children' || v == null || v === false || typeof v === 'function') continue;
        a[k.replace(/[A-Z]/g, function (c) { return '-' + c.toLowerCase(); })] = v === true ? '' : v;
      }
      return g.React.createElement(tag, a, props.children);
    };
  }

  function raw(markup) { var o = {}; o[RAW] = String(markup); return o; }
  function part(v) {
    if (v == null || v === false) return '';
    if (Array.isArray(v)) return v.map(part).join('');
    if (typeof v === 'object' && RAW in v) return v[RAW];
    return String(v).replace(/[&<>"']/g, function (c) { return ESC[c]; });
  }
  function html(strings) {
    var out = '';
    for (var i = 0; i < strings.length; i++) out += strings[i] + (i + 1 < arguments.length ? part(arguments[i + 1]) : '');
    return raw(out);
  }

  // Shared state by name: ds.provide('app', {...}) in store.js, ds.use('app') in a component's render().
  // use() is reactive, so a component rendered before the store loaded re-renders when it arrives.
  var registry = S.signal({});
  // peek(): never subscribe whoever is rendering to the registry just because it provided something.
  function provide(name, value) { var next = Object.assign({}, registry.peek()); next[name] = value; registry.value = next; return value; }
  function use(name) { return registry.value[name]; }

  // A signal saved in sessionStorage, so the next page sees it. On the canvas every artboard stays loaded, so a
  // change made in one artboard also reaches the others live, through the storage event.
  function persisted(key, initial) {
    var id = 'ds:' + key, start = initial;
    try { var saved = sessionStorage.getItem(id); if (saved !== null) start = JSON.parse(saved); } catch (e) { /* storage blocked */ }
    var s = S.signal(start);
    S.effect(function () { try { sessionStorage.setItem(id, JSON.stringify(s.value)); } catch (e) { /* storage blocked */ } });
    g.addEventListener('storage', function (e) {
      if (e.key !== id || e.newValue === null) return;
      try { if (e.storageArea === sessionStorage) s.value = JSON.parse(e.newValue); } catch (err) { /* ignore a bad value */ }
    });
    return s;
  }

  class Base extends HTMLElement {
    static styles = [];
    static attributes = [];
    static get observedAttributes() { return this.attributes; }
    constructor() {
      super();
      this._attrs = S.signal({});
      this.attachShadow({ mode: 'open' }).adoptedStyleSheets = this.constructor.styles.slice();
    }
    attr(name) { var v = this._attrs.value[name]; return v === undefined ? null : v; }
    flag(name) { return this.attr(name) !== null; }
    // peek(): a child created inside a parent's render must not subscribe the parent to the child's attributes.
    attributeChangedCallback(name, _old, value) { var n = Object.assign({}, this._attrs.peek()); n[name] = value; this._attrs.value = n; }
    connectedCallback() {
      var seed = {}, self = this;
      this.constructor.attributes.forEach(function (a) { seed[a] = self.getAttribute(a); });
      this._attrs.value = seed;
      this._stop = S.effect(function () {
        var out = self.render();
        self.shadowRoot.innerHTML = out && typeof out === 'object' && RAW in out ? out[RAW] : String(out == null ? '' : out);
        if (self.rendered) self.rendered();
      });
    }
    disconnectedCallback() { if (this._stop) this._stop(); this._stop = null; }
    render() { return html(['<slot></slot>']); }
    emit(type, detail) { this.dispatchEvent(new CustomEvent(type, { detail: detail, bubbles: true, composed: true })); }
    $(selector) { return this.shadowRoot.querySelector(selector); }
  }
  // The design system's global (design-system.json's namespace), set once at the top of bundle.js with
  // ds.expose('Shop'): window.Shop.ds is the kit, and every element defined becomes window.Shop.<PascalName>
  // (ds-date-picker → Shop.DatePicker), a React component for <x-import> on a canvas.
  var ns = null;
  function expose(name) { ns = g[name] = Object.assign(g[name] || {}, { ds: ds }); }
  function define(tag, cls) {
    if (!customElements.get(tag)) customElements.define(tag, cls);
    if (ns) ns[tag.replace(/^[a-z0-9]+-/, '').replace(/(^|-)([a-z0-9])/g, function (_, d, c) { return c.toUpperCase(); })] = react(tag);
  }

  // One global, DS: before this file runs it is the queue other files push to; from here on it is the kit, and
  // push() runs a callback at once. So (self.DS = self.DS || []).push(function (ds) { … }) works in any order.
  var queue = Array.isArray(g.DS) ? g.DS : [];
  var ds = Object.assign({}, S, { ready: true, css: css, html: html, raw: raw, provide: provide, use: use,
    persisted: persisted, react: react, expose: expose, Base: Base, define: define, push: function (fn) { fn(ds); } });
  g.DS = ds;
  queue.forEach(function (fn) { fn(ds); });
})(self);

/* ─── 3. The components. ds.expose names the global: window.Cockpit.Button, …, for <x-import> on a canvas. ─── */
DS.expose('Cockpit');

// <ds-button variant="primary|ghost" disabled> — the reference component: copy its shape for every new one.
(self.DS = self.DS || []).push(function (ds) {
  class Button extends ds.Base {
    static styles = [ds.css`
      :host { display: inline-flex; }
      :host([disabled]) { pointer-events: none; }

      button {
        display: inline-flex;
        align-items: center;
        gap: var(--sp-2);
        min-height: 44px;
        padding: 0 var(--sp-4);
        border: 1px solid transparent;
        border-radius: var(--r-md);
        font: 600 14px/1 var(--font-ui);
        cursor: pointer;
        transition: filter .15s var(--ease), background .15s var(--ease), border-color .15s var(--ease);
      }

      .primary { background: var(--accent); color: var(--on-accent); }
      .primary:hover { text-decoration: underline; }
      .ghost { background: transparent; color: var(--ink); border-color: var(--line); }
      :host([pressed]) .ghost { background: var(--ink); color: var(--bg); border-color: var(--ink); }
      .ghost:hover { border-color: var(--ink-3); }
      button:disabled { opacity: .45; cursor: not-allowed; }
      button:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
    `];
    static attributes = ['variant', 'disabled'];

    render() {
      const variant = this.attr('variant') ?? 'primary';
      return ds.html`<button part="button" class="${variant}" ${this.flag('disabled') ? 'disabled' : ''}><slot></slot></button>`;
    }
  }
  ds.define('ds-button', Button);
});

// <ds-screens index=""> — shows one of its child <section id="…" data-title="…"> at a time, the one named by the
// URL hash (#profile), else the first. A hash naming an element inside a section (#install) shows that section
// and scrolls to the element, so in-page anchors keep working. The sections stay plain page markup, so the canvas can select and edit
// them. With `index`, a left column lists every section and the shown one scrolls on the right: an app's
// components page. Without it, the page's own links (<a href="#profile">) switch screens: an app's screens.
(self.DS = self.DS || []).push(function (ds) {
  const hash = ds.signal(location.hash.slice(1));
  addEventListener('hashchange', () => { hash.value = location.hash.slice(1); });

  class Screens extends ds.Base {
    static styles = [ds.css`
      :host { display: block; height: 100dvh; }
      :host([index]) { display: grid; grid-template-columns: 220px 1fr; }
      nav { display: flex; flex-direction: column; gap: 2px; padding: var(--sp-4); border-right: 1px solid var(--line); background: var(--panel); overflow: auto; }
      nav a { padding: var(--sp-1) var(--sp-3); border-radius: var(--r-sm); color: var(--ink-2); font: 500 13px/1.6 var(--font-ui); text-decoration: none; }
      nav a:hover { color: var(--ink); background: var(--panel-2); }
      nav a[aria-current='page'] { color: var(--ink); background: var(--panel-2); }
      nav a:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
      .content { height: 100%; overflow: auto; }
      @media (max-width: 640px) {
        :host([index]) { grid-template-columns: 1fr; grid-template-rows: auto 1fr; }
        nav { flex-direction: row; overflow-x: auto; border-right: 0; border-bottom: 1px solid var(--line); }
      }
    `];
    static attributes = ['index'];

    connectedCallback() {
      // the sections are parsed after the element upgrades, and a canvas edit can add or remove one
      this._kids = this._kids ?? ds.signal(0);
      this._watch = new MutationObserver(() => { this._kids.value++; });
      this._watch.observe(this, { childList: true });
      super.connectedCallback();
    }
    disconnectedCallback() { this._watch.disconnect(); super.disconnectedCallback(); }

    render() {
      this._kids.value;                                  // re-render when the sections change
      const all = [...this.children].filter((el) => el.localName === 'section' && el.id);
      const h = hash.value;
      let shown = all.find((s) => s.id === h);
      this._target = null;
      if (!shown && h) {
        const el = this.querySelector('#' + CSS.escape(h));
        shown = el && all.find((s) => s.contains(el));
        if (shown) this._target = el;
      }
      shown = shown ?? all[0];
      all.forEach((s) => { s.hidden = s !== shown; });
      const nav = this.flag('index')
        ? ds.html`<nav aria-label="Sections">${all.map((s) => ds.html`<a href="#${s.id}" aria-current="${s === shown ? 'page' : 'false'}">${s.dataset.title ?? s.id}</a>`)}</nav>`
        : '';
      return ds.html`${nav}<div class="content" part="content"><slot></slot></div>`;
    }

    rendered() {
      if (this._target) this._target.scrollIntoView({ block: 'start' });
      else this.$('.content').scrollTop = 0;
    }
  }
  ds.define('ds-screens', Screens);
});

// Every value the dashboards show: range drawn, normal range, and the point where it becomes a warning.
// The normal and warning limits are proposals, not BMW figures.
(self.DS = self.DS || []).push(function (ds) {
  const M = {
    rpm:     { label: 'Engine speed', unit: 'rpm', min: 0, max: 7000, step: 1000, minor: 250, div: 1000 },
    boost:   { label: 'Boost', unit: 'bar', min: -1, max: 1.5, step: 0.5, minor: 0.1, div: 1, dp: 1 },
    speed:   { label: 'Speed', unit: 'km/h', min: 0, max: 240 },
    oil:     { label: 'Oil', unit: '°C', min: 0, max: 150, ok: [80, 120], high: 130 },
    coolant: { label: 'Coolant', unit: '°C', min: 0, max: 150, ok: [80, 110], high: 115 },
    fuel:    { label: 'Fuel', unit: '%', min: 0, max: 100, ok: [15, 100], low: 8 },
    battery: { label: 'Battery', unit: 'V', min: 10, max: 16, ok: [12.2, 15], low: 11.8, dp: 1 },
    torque:  { label: 'Torque', unit: 'Nm', min: 0, max: 350 },
    use:     { label: 'Fuel use', unit: 'l/h', min: 0, max: 40, dp: 1 },
    intake:  { label: 'Intake air', unit: '°C', min: 0, max: 100, ok: [0, 70] },
    rail:    { label: 'Fuel pressure', unit: 'bar', min: 0, max: 250 },
  };
  // value="" shows a missing value, value="96" a fixed one; without it the live value from the store
  const read = (el, id) => {
    const fixed = el.attr('value');
    if (fixed !== null) return fixed === '' ? null : Number(fixed);
    const app = ds.use('app');
    return app ? app.car.value[id] ?? null : null;
  };
  const text = (m, v) => (v == null ? '–' : v.toFixed(m.dp ?? 0).replace('-', '−'));
  const bad = (m, v) => v != null && ((m.high != null && v >= m.high) || (m.low != null && v <= m.low));
  ds.provide('metrics', { M, text, bad });

  // <ds-scale metric="rpm|boost" value limit compact> — the scale across the whole screen, needle on top.
  class Scale extends ds.Base {
    static styles = [ds.css`
      :host { display: block; }
      svg { display: block; width: 100%; height: auto; font: 500 38px/1 var(--font-ui); }
      .empty { fill: var(--panel-2); } .swept { fill: var(--accent); } .zone { fill: url(#stripes); } .s1 { fill: var(--zone); } .s2 { fill: var(--panel-2); }
      .tick { stroke: var(--ink-2); stroke-width: 2; } .tick.on { stroke: var(--bg); } .tick.in { stroke: var(--ink); }
      .major { stroke-width: 5; } .num { fill: var(--ink); text-anchor: middle; }
      .unit { fill: var(--ink-2); font-size: 24px; font-weight: 400; text-anchor: end; }
      .needle { fill: var(--ink); stroke: var(--bg); stroke-width: 3; }
    `];
    static attributes = ['metric', 'value', 'limit', 'compact'];
    render() {
      const id = this.attr('metric') ?? 'rpm', m = M[id], v = read(this, id), app = ds.use('app');
      const compact = this.flag('compact') || !!(this.attr('value') === null && app && app.notice.value);
      const limit = id === 'rpm' ? Number(this.attr('limit') ?? (app ? app.limit.value : 6500)) : null;
      const h = compact ? 96 : 168, band = compact ? 44 : 84, x = (n) => 40 + (Math.min(m.max, Math.max(m.min, n)) - m.min) / (m.max - m.min) * 1200;
      const from = x(Math.max(0, m.min)), at = v == null ? null : x(v), ticks = [], n = Math.round((m.max - m.min) / m.minor), every = Math.round(m.step / m.minor);
      for (let i = 0; i <= n; i++) {
        const val = m.min + i * m.minor, major = i % every === 0, px = x(val);
        const on = at != null && px >= Math.min(from, at) && px < Math.max(from, at), inZone = limit != null && val > limit;
        ticks.push(ds.html`<line class="tick ${major ? 'major' : ''} ${on ? 'on' : inZone ? 'in' : ''}" x1="${px}" x2="${px}" y1="${major ? band * .35 : band * .68}" y2="${band}"></line>`);
        if (major) ticks.push(ds.html`<text class="num" x="${px}" y="${band + 42}">${String(Math.round(val / m.div * 10) / 10).replace('-', '−')}</text>`);
      }
      return ds.html`<svg viewBox="0 0 1280 ${h}" role="img" aria-label="${m.label}: ${text(m, v)} ${m.unit}">
        <defs><pattern id="stripes" width="14" height="14" patternUnits="userSpaceOnUse" patternTransform="skewX(-25)"><rect class="s2" width="14" height="14"></rect><rect class="s1" width="8" height="14"></rect></pattern></defs>
        <rect class="empty" x="0" y="0" width="1280" height="${band}"></rect>
        ${limit != null ? ds.html`<rect class="zone" x="${x(limit)}" y="0" width="${1280 - x(limit)}" height="${band}"></rect>` : ''}
        ${at != null ? ds.html`<rect class="swept" x="${m.min < 0 ? Math.min(from, at) : 0}" y="0" width="${m.min < 0 ? Math.abs(at - from) : at}" height="${band}"></rect>` : ''}
        ${ticks}
        ${at != null ? ds.html`<rect class="needle" x="${at - 6}" y="-4" width="12" height="${band + 14}"></rect>` : ''}
        ${compact ? '' : ds.html`<text class="unit" x="1240" y="160">${m.div === 1000 ? '1000 rpm' : m.label + ', ' + m.unit}</text>`}
      </svg>`;
    }
  }
  ds.define('ds-scale', Scale);

  // <ds-figure metric="speed" value> — the one main value of a screen.
  class Figure extends ds.Base {
    static styles = [ds.css`
      :host { display: flex; flex-direction: column; justify-content: center; font-family: var(--font-ui); }
      .n { font-size: 184px; font-weight: var(--num, 500); line-height: .95; letter-spacing: -.03em; font-variant-numeric: tabular-nums; margin-left: -8px; white-space: nowrap; }
      .u { font-size: 30px; line-height: 1.3; color: var(--ink-2); }
    `];
    static attributes = ['metric', 'value', 'caption'];
    render() {
      const id = this.attr('metric') ?? 'speed', m = M[id];
      return ds.html`<div class="n">${text(m, read(this, id))}</div>
        <div class="u">${this.attr('caption') ?? m.unit}</div>`;
    }
  }
  ds.define('ds-figure', Figure);

  // <ds-readout metric="oil" value> — label, value, and a small scale whose thick part is the normal range.
  class Readout extends ds.Base {
    static styles = [ds.css`
      :host { display: flex; align-items: center; font-family: var(--font-ui); }
      .box { width: 100%; padding: 6px 12px 12px; margin: 0 -12px; border-radius: var(--r-sm); }
      .l { font-size: 24px; line-height: 1.2; color: var(--ink-2); }
      .v { font-size: 60px; font-weight: var(--num, 500); line-height: 1.1; font-variant-numeric: tabular-nums; }
      .v small { margin-left: var(--sp-2); font-size: 28px; font-weight: 400; color: var(--ink-2); }
      svg { display: block; width: 100%; height: 16px; overflow: visible; }
      .t { fill: var(--panel-2); } .ok { fill: var(--ink-3); } .m { fill: var(--accent); }
      .bad { background: var(--danger); color: var(--on-danger); }
      .bad .l, .bad small { color: var(--on-danger); } .bad .t, .bad .ok, .bad .m { fill: var(--on-danger); } .bad .t { opacity: .4; }
    `];
    static attributes = ['metric', 'value'];
    render() {
      const id = this.attr('metric') ?? 'oil', m = M[id], v = read(this, id), isBad = bad(m, v);
      const x = (n) => (Math.min(m.max, Math.max(m.min, n)) - m.min) / (m.max - m.min) * 100;
      return ds.html`<div class="box ${isBad ? 'bad' : ''}">
        <div class="l">${m.label}${isBad ? (m.high != null && v >= m.high ? ' too hot' : ' low') : ''}</div>
        <div class="v">${text(m, v)}<small>${m.unit}</small></div>
        <svg aria-hidden="true"><rect class="t" x="0" y="6" width="100%" height="4"></rect>
          ${m.ok ? ds.html`<rect class="ok" x="${x(m.ok[0])}%" y="3" width="${x(m.ok[1]) - x(m.ok[0])}%" height="10"></rect>` : ''}
          ${v == null ? '' : ds.html`<rect class="m" x="${x(v)}%" y="-1" width="7" height="18"></rect>`}</svg>
      </div>`;
    }
  }
  ds.define('ds-readout', Readout);

  // <ds-mode-name> — the name of the driving mode, across the car for a moment each time it changes.
  class ModeName extends ds.Base {
    static styles = [ds.css`
      :host { display: grid; place-items: center; pointer-events: none; }
      p { margin: 0; font: var(--num, 500) 150px/1 var(--font-ui); letter-spacing: -.03em; color: var(--ink); white-space: nowrap; animation: pass 1.7s linear both; }
      @keyframes pass { 0% { opacity: 0; transform: translateX(-90px); } 14% { opacity: 1; transform: translateX(-12px); } 62% { opacity: 1; transform: translateX(12px); } 100% { opacity: 0; transform: translateX(120px); } }
      @media (prefers-reduced-motion: reduce) { p { display: none; } }
    `];
    render() { const app = ds.use('app'); return app ? ds.html`<p aria-hidden="true">${app.modes.find(([id]) => id === app.mode.value)[1]}</p>` : ''; }
  }
  ds.define('ds-mode-name', ModeName);

  // <ds-notice kind="hot|lost"> — what is wrong, then what to do. Takes no space when nothing is wrong.
  const NOTICE = {
    hot: ['Coolant is too hot.', 'Ease off and let the engine cool.'],
    lost: ['No data from the engine.', 'Trying to reconnect.'],
  };
  class Notice extends ds.Base {
    static styles = [ds.css`
      :host { display: block; font-family: var(--font-ui); }
      p { display: flex; align-items: center; gap: 14px; height: 60px; margin: 6px 0; padding: 0 40px; font-size: 30px; line-height: 1; white-space: nowrap; }
      .hot { background: var(--danger); color: var(--on-danger); } .lost { background: var(--ink); color: var(--bg); }
    `];
    static attributes = ['kind'];
    render() {
      const app = ds.use('app'), kind = this.attr('kind') ?? (app ? app.notice.value : null), n = NOTICE[kind];
      return n ? ds.html`<p class="${kind}" role="status"><b>${n[0]}</b><span>${n[1]}</span></p>` : '';
    }
  }
  ds.define('ds-notice', Notice);

  // <ds-warmup-chart minutes="4"> — oil and coolant since the start: solid is measured, dashed is the estimate.
  const curve = { oil: (t) => 12 + 90 * (1 - Math.exp(-t / 6)), coolant: (t) => 12 + 84 * (1 - Math.exp(-t / 3)) };
  ds.provide('curve', curve);
  class WarmupChart extends ds.Base {
    static styles = [ds.css`
      :host { display: block; font-family: var(--font-ui); }
      p { margin: 0 0 6px; font-size: 30px; font-weight: 700; line-height: 1.2; white-space: nowrap; }
      svg { display: block; width: 100%; height: auto; font: 400 24px/1 var(--font-ui); }
      text { fill: var(--ink-2); } .end { text-anchor: end; } .mid { text-anchor: middle; }
      .goal { stroke: var(--ink-3); stroke-width: 3; } .axis { stroke: var(--line); stroke-width: 2; }
      path { fill: none; stroke: var(--ink); stroke-width: 7; } .cool { stroke: var(--ink-3); stroke-width: 4; } .next { stroke-dasharray: 4 12; }
      .dot { fill: var(--accent); } .name { font-weight: 700; fill: var(--ink); }
    `];
    static attributes = ['minutes'];
    render() {
      const app = ds.use('app'), fixed = this.attr('minutes');
      if (fixed === null && app && app.notice.value === 'lost') return ds.html`<p>Warm-up starts again when data is back</p>`;
      const now = Math.min(15, fixed !== null ? Number(fixed) : app ? app.minutes.value : 15);
      const X = (t) => 60 + t / 15 * 600, Y = (c) => 200 - c / 120 * 190;
      const line = (f, a, b) => { let d = ''; for (let t = a; t <= b + .001; t += .25) d += (d ? 'L' : 'M') + X(t).toFixed(1) + ' ' + Y(f(t)).toFixed(1); return d; };
      const done = 6 * Math.log(90 / 22), left = Math.ceil(done - now);
      return ds.html`<p>${fixed === null && app && app.notice.value === 'hot' ? 'Too hot. Keep the revs low.' : now >= done ? 'Oil is warm. Full revs are fine.' : 'Oil is warm in about ' + left + ' min'}</p>
      <svg viewBox="0 0 720 236" role="img" aria-label="Oil and coolant temperature since the engine started">
        <line class="axis" x1="60" x2="660" y1="200" y2="200"></line><line class="goal" x1="60" x2="660" y1="${Y(80)}" y2="${Y(80)}"></line>
        <text class="end" x="50" y="${Y(80) + 8}">80°</text><text class="end" x="50" y="206">0°</text>
        <text class="mid" x="${X(5)}" y="230">5</text><text class="mid" x="${X(10)}" y="230">10</text><text class="end" x="660" y="230">15 min</text>
        <path class="cool next" d="${line(curve.coolant, now, 15)}"></path><path class="cool" d="${line(curve.coolant, 0, now)}"></path>
        <path class="next" d="${line(curve.oil, now, 15)}"></path><path d="${line(curve.oil, 0, now)}"></path>
        <circle class="dot" cx="${X(now)}" cy="${Y(curve.oil(now))}" r="11"></circle>
        <text x="${X(4.2)}" y="${Y(90)}" class="end">Coolant</text><text class="name" x="${X(3.6)}" y="${Y(30)}">Oil</text>
      </svg>`;
    }
  }
  ds.define('ds-warmup-chart', WarmupChart);

  // <ds-launcher> — our menu: one column per choice, turned through with the knob. The focused column is filled.
  class Launcher extends ds.Base {
    static styles = [ds.css`
      :host { display: block; height: 480px; font-family: var(--font-ui); }
      nav { display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; height: 100%; }
      button { display: flex; flex-direction: column; justify-content: flex-end; align-items: flex-start; gap: var(--sp-2); padding: var(--sp-8) 16px; border: 0; border-right: 2px solid var(--line); background: var(--bg); color: var(--ink); font: inherit; text-align: left; cursor: pointer; }
      button:last-child { border-right: 0; }
      b { font-size: 38px; line-height: 1.15; } span { font-size: 24px; line-height: 1.25; color: var(--ink-2); }
      .on { background: var(--accent); color: var(--on-accent); } .on span { color: var(--on-accent); }
      button:focus-visible { outline: 4px solid var(--ink); outline-offset: -8px; }
    `];
    render() {
      const app = ds.use('app');
      if (!app) return '';
      return ds.html`<nav aria-label="My apps">${app.menu.value.map((it, i) => ds.html`<button class="${i === app.focus.value ? 'on' : ''}" data-i="${i}"><b>${it.name}</b><span>${it.note}</span></button>`)}</nav>`;
    }
    rendered() {
      this.shadowRoot.querySelectorAll('button').forEach((b) => b.addEventListener('click', () => { const app = ds.use('app'); app.focus.value = Number(b.dataset.i); app.press(); }));
    }
  }
  ds.define('ds-launcher', Launcher);

  // <ds-bench> — not part of the car: the knob and the situations, to try the design on a computer.
  class Bench extends ds.Base {
    static styles = [ds.css`
      :host { display: block; font: 400 16px/1.4 var(--font-ui); color: var(--ink); background: var(--panel); border-top: 2px solid var(--line); }
      .in { display: grid; grid-template-columns: repeat(auto-fit, minmax(340px, 1fr)); gap: var(--sp-6) var(--sp-8); padding: var(--sp-6) var(--sp-8); }
      fieldset { min-width: 0; margin: 0; padding: 0; border: 0; } legend { margin-bottom: var(--sp-3); padding: 0; font-weight: 700; }
      .g { display: flex; flex-wrap: wrap; gap: var(--sp-2); } p { margin: var(--sp-3) 0 0; color: var(--ink-2); font-size: 14px; }
      button { min-height: 44px; padding: 0 var(--sp-4); border: 1px solid var(--line); border-radius: var(--r-md); background: var(--bg); color: var(--ink); font: inherit; cursor: pointer; }
      button:hover { border-color: var(--ink); } button[aria-pressed='true'] { background: var(--ink); color: var(--bg); }
      button:focus-visible, input:focus-visible { outline: 3px solid var(--accent); outline-offset: 2px; }
      label { display: flex; align-items: center; gap: var(--sp-3); margin-top: var(--sp-3); } input { flex: 1; min-width: 0; height: 32px; accent-color: var(--accent); } output { min-width: 80px; text-align: right; font-variant-numeric: tabular-nums; }
    `];
    render() {
      const app = ds.use('app');
      if (!app) return '';
      const b = (act, arg, label) => ds.html`<button data-act="${act}" data-arg="${arg}">${label}</button>`;
      return ds.html`<div class="in">
        <fieldset><legend>iDrive knob</legend><div class="g">${[b('turn', -1, 'Turn left'), b('press', '', 'Press'), b('turn', 1, 'Turn right'), b('back', '', 'Back')]}</div>
          <p>Turn to change dashboard, press for the menu, Back for iDrive. With a button here focused, the arrow keys turn and Escape goes back.</p></fieldset>
        <fieldset><legend>Situation</legend><div class="g">${app.situations.map(([id, name]) => b('situation', id, name))}</div>
          <label>Speed <input type="range" min="0" max="200" step="1"><output></output></label>
          <p>Drag the speed to hold it. Idle uses the values logged from your car. The others are sample data; the cold start runs six times faster than real time.</p></fieldset>
        <fieldset><legend>Driving mode</legend><div class="g">${app.modes.map(([id, name]) => b('mode', id, name))}</div>
          <p>In the car, BMW's mode switch decides and the screen follows by itself.</p></fieldset>
      </div>`;
    }
    rendered() {
      const app = ds.use('app');
      if (!app) return;
      const run = { turn: (a) => app.turn(Number(a)), press: () => app.press(), back: () => app.back(), situation: (a) => app.setSituation(a), mode: (a) => { app.mode.value = a; } };
      const buttons = this.shadowRoot.querySelectorAll('button'), slider = this.$('input'), shown = this.$('output');
      buttons.forEach((b) => {
        b.addEventListener('click', () => run[b.dataset.act](b.dataset.arg));
        b.addEventListener('keydown', (e) => {
          const go = { ArrowLeft: () => app.turn(-1), ArrowRight: () => app.turn(1), Escape: () => app.back() }[e.key];
          if (go) { e.preventDefault(); go(); }
        });
      });
      slider.oninput = () => app.holdSpeed(Number(slider.value));
      if (this._marks) this._marks();
      this._marks = ds.effect(() => {
        const on = { situation: app.situation.value, mode: app.mode.value }, v = Math.round(app.car.value.speed ?? 0);
        buttons.forEach((b) => { if (b.dataset.act in on) b.setAttribute('aria-pressed', on[b.dataset.act] === b.dataset.arg); });
        if (on.situation !== 'hold') slider.value = v;
        shown.textContent = v + ' km/h';
      });
    }
    disconnectedCallback() { if (this._marks) this._marks(); this._marks = null; super.disconnectedCallback(); }
  }
  ds.define('ds-bench', Bench);
});

// The BMW-style parts: the angular gauge, the home screen's facts, and the car itself.
(self.DS = self.DS || []).push(function (ds) {
  // <ds-gauge metric="speed|rpm" side="left|right" value> — an open angular gauge; the pair frames the screen.
  const G = { speed: { min: 0, max: 240, step: 40, unit: 'km/h', div: 1 }, rpm: { min: 0, max: 7000, step: 1000, unit: 'rpm', div: 1000 } };
  const PTS = [[372, 412], [150, 412], [44, 226], [150, 40], [372, 40]];                 // from the start of the scale to its end
  const LEN = PTS.slice(1).map((p, i) => Math.hypot(p[0] - PTS[i][0], p[1] - PTS[i][1])), SUM = LEN.reduce((a, b) => a + b);
  const along = (f) => { let d = f * SUM, i = 0; while (i < LEN.length - 1 && d > LEN[i]) d -= LEN[i++]; const a = PTS[i], b = PTS[i + 1], k = d / LEN[i]; return [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, i]; };
  class Gauge extends ds.Base {
    static styles = [ds.css`
      :host { display: block; min-height: 0; } svg { display: block; width: 100%; height: 100%; font-family: var(--font-ui); }
      path { fill: none; stroke-width: var(--gauge, 26); stroke-linejoin: miter; }
      .bg { stroke: var(--panel-2); } .on { stroke: var(--accent); } .no { stroke: var(--zone); stroke-dasharray: 7 5; }
      .thin { stroke: var(--accent); stroke-width: 2; opacity: .7; } .end { stroke: var(--ink); stroke-width: 7; }
      text { fill: var(--ink-2); font-size: 25px; text-anchor: middle; dominant-baseline: central; }
      .n { fill: var(--ink); font-size: 118px; font-weight: var(--num, 500); letter-spacing: -.03em; font-variant-numeric: tabular-nums; } .u { font-size: 28px; }
    `];
    static attributes = ['metric', 'side', 'value', 'limit'];
    render() {
      const id = this.attr('metric') ?? 'speed', m = G[id], app = ds.use('app'), fixed = this.attr('value'), right = this.attr('side') === 'right';
      const v = fixed !== null ? (fixed === '' ? null : Number(fixed)) : app ? app.car.value[id] ?? null : null;
      const frac = (n) => Math.min(1, Math.max(0, (n - m.min) / (m.max - m.min))), X = (x) => (right ? 450 - x : x);
      const path = (a, b) => { const s = along(a), e = along(b), mid = PTS.slice(s[2] + 1, e[2] + 1); return [s, ...mid, e].map((p, i) => (i ? 'L' : 'M') + X(p[0]).toFixed(1) + ' ' + p[1].toFixed(1)).join(''); };
      const limit = id === 'rpm' ? Number(this.attr('limit') ?? (app ? app.limit.value : 6500)) : null, labels = [];
      for (let n = m.min; n <= m.max; n += m.step) {
        const [x, y, i] = along(frac(n)), inward = [[0, -34], [46, -8], [46, 8], [0, 34]][i];
        labels.push(ds.html`<text x="${X(x + inward[0])}" y="${y + inward[1]}">${n / m.div}</text>`);
      }
      const shown = v == null ? '–' : id === 'rpm' ? Math.round(v / 50) * 50 : Math.round(v), at = v == null ? null : frac(v);
      const tip = at == null ? '' : (() => { const [x, y, i] = along(at), a = PTS[i], b = PTS[i + 1], l = LEN[i], nx = -(b[1] - a[1]) / l * 21, ny = (b[0] - a[0]) / l * 21; return ds.html`<path class="end" d="M${X(x - nx)} ${y - ny}L${X(x + nx)} ${y + ny}"></path>`; })();
      return ds.html`<svg viewBox="0 0 450 452" role="img" aria-label="${id === 'rpm' ? 'Engine speed' : 'Speed'}: ${shown} ${m.unit}">
        <path class="bg" d="${path(0, 1)}"></path>${limit != null ? ds.html`<path class="no" d="${path(frac(limit), 1)}"></path>` : ''}
        ${at ? ds.html`<path class="on" d="${path(0, at)}"></path>` : ''}${tip}${labels}
        <text class="n" x="${X(258)}" y="216">${shown}</text><text class="u" x="${X(258)}" y="296">${m.unit}</text></svg>`;
    }
  }
  ds.define('ds-gauge', Gauge);

  // <ds-fact name="mode|speed|fuel|use|battery|oil|odometer|health" big quiet> — a label and a value, no scale.
  // big: a main value of Home; quiet: the health line only when something needs attention.
  const nb = (n) => Math.round(n).toLocaleString('en-US').replace(/,/g, ' ');
  const FACT = {
    mode: (a) => ['Driving mode', a.modes.find(([id]) => id === a.mode.value)[1]],
    speed: (a, c) => ['Speed', c.speed == null ? null : nb(c.speed), 'km/h'],
    use: (a, c) => (c.speed > 5 ? ['Fuel use', (c.use / c.speed * 100).toFixed(1), 'l/100 km'] : ['Fuel use', c.use == null ? null : c.use.toFixed(1), 'l/h']),
    fuel: (a, c) => ['Fuel', c.fuel == null ? null : nb(c.fuel), '%'],
    battery: (a, c) => ['Battery', c.battery == null ? null : c.battery.toFixed(1), 'V'],
    oil: (a, c) => ['Oil', c.oil == null ? null : nb(c.oil), '°C'],
    odometer: (a, c) => ['Odometer', c.odometer == null ? null : nb(c.odometer), 'km'],
    health: (a) => [a.health.value[0], a.health.value[1]],
  };
  class Fact extends ds.Base {
    static styles = [ds.css`
      :host { display: block; font-family: var(--font-ui); }
      .l { font-size: 24px; line-height: 1.25; color: var(--ink-2); }
      .v { font-size: 46px; font-weight: var(--num, 500); line-height: 1.1; white-space: nowrap; font-variant-numeric: tabular-nums; } small { margin-left: 8px; font-size: 26px; font-weight: 400; font-style: normal; letter-spacing: 0; color: var(--ink-2); }
      :host([name='mode']) .v { color: var(--accent); }
      :host([big]) { text-align: inherit; } :host([big]) .v { font-size: 136px; line-height: .92; letter-spacing: -.04em; }
      :host([name='health']) { display: flex; gap: 14px; align-items: baseline; } :host([name='health']) .l { order: 0; font-weight: 600; color: var(--ink); } :host([name='health']) .v { font-size: 24px; font-weight: 400; color: var(--ink-2); }
      :host([warn]) { padding: 10px 0; background: var(--danger); } :host([warn]) .l, :host([warn]) .v { color: var(--on-danger); }
    `];
    static attributes = ['name', 'big', 'quiet'];
    render() {
      const app = ds.use('app'), f = FACT[this.attr('name')];
      if (!app || !f || (this.flag('quiet') && app.health.value[2] === 'fine')) return '';
      const [label, value, unit] = f(app, app.car.value);
      const big = this.flag('big');
      this.toggleAttribute('warn', this.attr('name') === 'health' && app.health.value[2] === 'warn');
      return ds.html`<div class="l">${label}${big && unit ? ', ' + unit : ''}</div><div class="v">${value ?? '–'}${unit && !big ? ds.html`<small>${unit}</small>` : ''}</div>`;
    }
  }
  ds.define('ds-fact', Fact);

  // The stand-in for <ds-car>: a compact SUV with the X1's length, width, height and wheelbase, drawn in code.
  const curve = (pts) => (x) => {                                                        // smooth line through [x, value] points
    let i = 0; while (i < pts.length - 2 && x > pts[i + 1][0]) i++;
    const p = (k) => pts[Math.min(pts.length - 1, Math.max(0, k))], a = p(i), b = p(i + 1), h = b[0] - a[0], t = Math.min(1, Math.max(0, (x - a[0]) / h));
    const slope = (k) => { const l = p(k - 1), r = p(k + 1); return (r[1] - l[1]) / (r[0] - l[0]); }, t2 = t * t, t3 = t2 * t;
    return (2 * t3 - 3 * t2 + 1) * a[1] + (t3 - 2 * t2 + t) * h * slope(i) + (3 * t2 - 2 * t3) * b[1] + (t3 - t2) * h * slope(i + 1);
  };
  const top = curve([[-2.22, .98], [-2.14, 1.1], [-1.9, 1.15], [-1, 1.13], [0, 1.1], [.9, 1.08], [1.5, 1.03], [1.95, .95], [2.14, .85], [2.22, .72]]);
  const wide = curve([[-2.22, .7], [-2.14, .81], [-1.9, .88], [-1.3, .91], [0, .9], [1.3, .91], [1.8, .87], [2.05, .77], [2.17, .64], [2.22, .52]]);
  const low = curve([[-2.22, .4], [-2.1, .3], [-1.5, .23], [1.5, .22], [2.1, .26], [2.22, .34]]);
  const roof = curve([[-2.12, 1.12], [-1.98, 1.34], [-1.86, 1.49], [-1.5, 1.55], [-.5, 1.598], [.05, 1.55], [.35, 1.42], [.7, 1.23], [1.02, 1.07]]);
  function build() {
    const pos = [], nor = [], mat = [], idx = [];
    // a closed-off surface from a grid of points; normals by differences
    const grid = (rows, cols, at, m) => {
      const base = pos.length / 3, e = 1e-3;
      for (let i = 0; i <= rows; i++) for (let j = 0; j <= cols; j++) {
        const u = i / rows, v = j / cols, p = at(u, v), a = at(Math.min(1, u + e), v), b = at(Math.max(0, u - e), v), c = at(u, Math.min(1, v + e)), d = at(u, Math.max(0, v - e));
        const du = a.map((x, k) => x - b[k]), dv = c.map((x, k) => x - d[k]);
        let n = [du[1] * dv[2] - du[2] * dv[1], du[2] * dv[0] - du[0] * dv[2], du[0] * dv[1] - du[1] * dv[0]]; const l = Math.hypot(...n) || 1;
        pos.push(...p); nor.push(n[0] / l, n[1] / l, n[2] / l); mat.push(m);
        if (i < rows && j < cols) { const q = base + i * (cols + 1) + j; idx.push(q, q + 1, q + cols + 1, q + 1, q + cols + 2, q + cols + 1); }
      }
    };
    const ring = (pts, v) => { const f = v * (pts.length - 1), i = Math.min(pts.length - 2, Math.floor(f)), t = f - i; const g = (k, c) => pts[Math.min(pts.length - 1, Math.max(0, k))][c];
      const cr = (c) => { const a = g(i - 1, c), b = g(i, c), d = g(i + 1, c), e = g(i + 2, c); return .5 * (2 * b + (d - a) * t + (2 * a - 5 * b + 4 * d - e) * t * t + (3 * b - a - 3 * d + e) * t * t * t); }; return [cr(0), cr(1)]; };
    for (const s of [1, -1]) {
      const body = (u, v) => { const x = -2.22 + 4.44 * u, w = wide(x), a = low(x), h = top(x) - a; const [y, z] = ring([[0, a], [w * .82, a], [w * .95, a + .07], [w, a + h * .38], [w * .985, a + h * .62], [w * .965, a + h * .82], [w * .88, a + h * .965], [w * .55, a + h], [0, a + h + .015]], v); return [x, s * y, z]; };
      grid(110, 40, body, 0);
      for (const x of [2.22, -2.22]) { const p = (u, v) => { const q = body(x > 0 ? 1 : 0, v), c = [x + Math.sign(x) * .025, 0, low(x) + (top(x) - low(x)) * .5]; return q.map((k, i) => c[i] + (k - c[i]) * u); }; grid(6, 40, p, 0); }
      grid(90, 26, (u, v) => { const x = -2.12 + 3.14 * u, b = top(x) - .06, r = Math.max(b + .01, roof(x)), w = wide(x) * .9, k = Math.min(1, (r - b) / .5), e = w - .2 * k; const [y, z] = ring([[w, b], [w - .06 * k, b + (r - b) * .35], [e + .02, b + (r - b) * .78], [e - .09, r - .02 * k], [e * .5, r + .008], [0, r + .014]], v); return [x, s * y, z]; }, 1);
      grid(14, 14, (u, v) => { const a = u * Math.PI, b = v * 2 * Math.PI; return [.66 + .09 * Math.sin(a) * Math.cos(b), s * (.95 + .14 * Math.cos(a)), 1.13 + .075 * Math.sin(a) * Math.sin(b)]; }, 5);
      for (const cx of [1.335, -1.335]) {
        const wheel = (r0, y0, r1, y1, m) => grid(1, 48, (u, v) => { const a = v * 2 * Math.PI, r = r0 + (r1 - r0) * u; return [cx + r * Math.cos(a), s * (y0 + (y1 - y0) * u), .345 + r * Math.sin(a)]; }, m);
        wheel(.345, .64, .345, .85, 2); wheel(.345, .85, .325, .88, 2); wheel(.325, .88, .255, .885, 2); wheel(.255, .87, 0, .85, 3); wheel(.43, .6, 0, .6, 4); wheel(.43, .6, .43, .84, 4);
      }
    }
    grid(1, 1, (u, v) => [-4 + 8 * u, -4 + 8 * v, 0], 6);
    return { pos: new Float32Array(pos), nor: new Float32Array(nor), mat: new Float32Array(mat), idx: new Uint16Array(idx) };
  }
  const VS = 'attribute vec3 p,n;attribute float m;uniform mat4 V;varying vec3 P,N;varying float M;void main(){P=p;N=n;M=m;gl_Position=V*vec4(p,1.);}';
  const FS = `precision highp float;varying vec3 P,N;varying float M;uniform vec3 eye,paint,glow;
    float box(float v,float a,float b){return smoothstep(a-.006,a+.006,v)*(1.-smoothstep(b-.006,b+.006,v));}
    vec3 room(vec3 r){float t=smoothstep(.55,.75,r.z)*(1.-smoothstep(.93,.99,r.z));float side=smoothstep(.05,.2,r.z)*(1.-smoothstep(.26,.5,r.z));
      return vec3(.02)+vec3(1.)*t*.8+vec3(.22)*side+glow*(.06*smoothstep(.35,.0,abs(r.z-.02)));}
    void main(){
      vec3 E=normalize(eye-P),n=normalize(N);if(dot(n,E)<0.)n=-n;vec3 a=abs(P);float wd=min(length(P.xz-vec2(1.335,.345)),length(P.xz-vec2(-1.335,.345)));
      if(M>5.5){float d=length(P.xy/vec2(2.35,1.05));float sh=1.-smoothstep(.55,1.15,d);float ring=exp(-pow((d-1.2)*8.,2.))*.8;float o=max(sh*.9,ring*.5);gl_FragColor=vec4(glow*ring*.5,o);return;}
      if(M<.5&&wd<.405&&a.y>.5)discard;
      vec3 c=paint;float gloss=1.,rough=0.;vec3 add=vec3(0.);
      if(M<.5){
        float clad=max(1.-smoothstep(.345,.36,P.z),(1.-smoothstep(.45,.457,wd))*step(.5,a.y));
        float front=step(1.55,P.x),back=step(P.x,-1.7);
        float slope=P.z-.03*(a.y-.5);
        float lamp=front*box(slope,.70,.80)*smoothstep(.40,.42,a.y)*step(1.72,P.x);
        float kid=step(2.0,P.x)*box(P.z,.56,.785)*box(a.y,.035,.335);float rim=step(2.0,P.x)*box(P.z,.54,.805)*box(a.y,.015,.355)*(1.-kid);
        float air=step(1.95,P.x)*box(P.z,.36,.48)*(1.-smoothstep(.60,.62,a.y));
        float tail=back*box(P.z,.86,1.0)*smoothstep(.40,.42,a.y)*step(P.x,-1.86);
        float seam=(1.-smoothstep(.004,.010,min(min(abs(P.x-.80),abs(P.x+.16)),abs(P.x+1.0+.35*max(0.,.75-P.z)))))*step(.7,a.y)*step(.40,P.z)*step(.45,wd);
        float handle=step(.8,a.y)*box(P.z,.93,.96)*max(box(P.x,-.10,.10),box(P.x,-.98,-.78));
        c=mix(c,vec3(.02),max(clad,air));gloss=mix(1.,.18,max(clad,air));c*=1.-.75*seam;c*=1.-.35*handle;
        c=mix(c,vec3(.75),rim);c=mix(c,vec3(.012)+.10*step(.5,fract(a.y*26.)),kid);gloss=mix(gloss,.25,kid);
        c=mix(c,vec3(.06),lamp);add+=lamp*(vec3(.75,.85,1.)*(.25+1.3*box(slope,.715,.735)+1.*box(slope,.765,.785)));
        c=mix(c,vec3(.25,.0,.01),tail);add+=tail*vec3(1.,.05,.03)*(.25+.9*box(P.z,.89,.915));
      }else if(M<1.5){
        float screen=max(step(.06,P.x)*(1.-smoothstep(.62,.64,a.y+.10*P.x)),step(P.x,-1.9)*(1.-smoothstep(.60,.62,a.y))*step(1.16,P.z));
        float r=P.x>-.5?1.598-.18*pow(max(0.,P.x+.5),2.):1.598-.05*pow(P.x+.5,2.);
        float side=step(.60,a.y)*box(P.z,1.135,r-.105)*box(P.x,-1.72,.66-1.1*(P.z-1.135));float post=max(box(P.x,-.20,-.12),box(P.x,-1.12,-1.05));
        float g=max(screen,side);c=mix(c,vec3(.012,.016,.02),g);gloss=mix(1.,.75,g);c=mix(c,vec3(.01),post*side);
      }else if(M<2.5){c=vec3(.018);gloss=.06;}
      else if(M<3.5){vec2 q=P.xz-vec2(P.x>0.?1.335:-1.335,.345);float d=length(q),s=abs(fract(atan(q.y,q.x)/6.2832*5.)-.5);float sp=max(1.-smoothstep(.07+.10*d,.085+.10*d,abs(s-.12)),max(smoothstep(.225,.232,d),1.-smoothstep(.05,.055,d)));c=mix(vec3(.015),vec3(.62),sp);gloss=.45*sp;}
      else if(M<4.5){gl_FragColor=vec4(vec3(.006),1.);return;}
      vec3 L=normalize(vec3(.35,.45,1.));float dif=max(dot(n,L),0.)*.8+max(n.z,0.)*.12+.10;float f=.05+.95*pow(1.-max(dot(n,E),0.),5.);
      vec3 col=c*dif+room(reflect(-E,n))*gloss*(f*.9+.05)+glow*gloss*.12*pow(1.-max(dot(n,E),0.),3.)+add;
      gl_FragColor=vec4(pow(col/(1.+.25*col),vec3(1./2.2)),1.);}`;
  // The packed model (shared/x1-model.js): one flat colour, gloss and openness per part. Wheels turn, the body leans.
  // Every shader here is plain GLSL ES 1.00, so the car app can run it unchanged on OpenGL ES 2.
  const VS2 = `attribute vec4 p;attribute vec2 o;uniform mat4 V;uniform float span,turn,wheel,hub;uniform vec2 axles;uniform float lean;varying vec3 P,N;varying float A;
    void main(){P=p.xyz*span;A=p.w;N=vec3(o,1.-abs(o.x)-abs(o.y));if(N.z<0.)N.xy=(1.-abs(N.yx))*vec2(N.x<0.?-1.:1.,N.y<0.?-1.:1.);
      if(turn>.75){vec2 c=vec2(P.x>0.?axles.x:axles.y,hub),q=P.xz-c;float s=sin(wheel),k=cos(wheel);P.xz=c+vec2(q.x*k+q.y*s,q.y*k-q.x*s);N.xz=vec2(N.x*k+N.z*s,N.z*k-N.x*s);}
      else if(turn<.25)P.z+=lean*P.x;
      gl_Position=V*vec4(P,1.);}`;
  const FS2 = `precision highp float;varying vec3 P,N;varying float A;uniform vec3 eye,base,glow,emit;uniform vec4 look;uniform float pick,hot,rim,sweep,glide;
    vec3 room(vec3 r,float k){float t=smoothstep(.55-k,.75+k,r.z)*(1.-smoothstep(.93-k,.99+2.*k,r.z))/(1.+2.*k),side=smoothstep(.05-k,.2+k,r.z)*(1.-smoothstep(.26-k,.5+k,r.z));
      return vec3(.015+1.15*t+.5*side)+glow*.06*smoothstep(.35,.0,abs(r.z-.02));}
    void main(){
      if(pick>0.){gl_FragColor=vec4(pick/255.,0.,0.,1.);return;}
      vec3 E=normalize(eye-P),n=normalize(N);if(dot(n,E)<0.)n=-n;vec3 R=reflect(-E,n);float f=pow(1.-max(dot(n,E),0.),5.),open=clamp(A*1.4-.15,0.,1.);
      float dif=max(dot(n,normalize(vec3(.35,.45,1.))),0.)*.8+max(n.z,0.)*.12+.08;
      vec3 F=mix(vec3(.04),base,look.x);F+=(1.-F)*f*(1.-look.y);
      vec3 shine=(room(R,look.y*.5)*F*1.3+look.z*room(R,.03)*(.075+.9*f))*open;
      float lamp=pow(.5+.5*sin(P.x*1.7+P.y*.4+sweep),26.)*glide*smoothstep(-.15,.6,n.z);                 // lights passing overhead
      shine+=max(look.z,step(look.w,.99))*lamp*mix(vec3(.34),glow*.12+vec3(.36,.33,.31),min(1.,rim*7.))*open;
      vec3 col=base*dif*(1.-.45*look.x)*(.2+.8*A)*1.12+shine+glow*(rim*pow(1.-max(dot(n,E),0.),4.)*open*step(.99,look.w)+.45*hot)+emit;
      float a=look.w<1.?look.w+(1.-look.w)*clamp(max(shine.g,max(emit.r,.5*hot))*1.6,0.,1.):1.;
      gl_FragColor=vec4(pow(col/(1.+.25*col),vec3(1./2.2)),a);}`;
  const FLAT = 'attribute vec3 p;attribute vec2 q;uniform mat4 V;varying vec3 P;varying vec2 Q;void main(){P=p;Q=q;gl_Position=V*vec4(p,1.);}';
  // The ground: the car's shadow, and once it moves the road, its lane marks smeared by the speed.
  const ROAD = `precision highp float;varying vec3 P;uniform vec3 tint,ink;uniform float lit,travel,road,blur,lanes,solid,grain,under,rev,pulse;
    void main(){
      float y=abs(P.y),d=length(P.xy/vec2(2.35,1.05)),sh=1.-smoothstep(.55,1.15,d),ring=exp(-pow((d-1.2)*8.,2.))*.22*(1.-.8*road);
      float far=smoothstep(-24.,-5.,P.x)*(1.-smoothstep(4.,12.,P.x))*(1.-smoothstep(4.5,8.5,y));
      float u=mod(P.x+travel,9.),s=.06+blur,dash=mix(smoothstep(0.,s,u)*(1.-smoothstep(3.,3.+s,u)),1.,solid),mark=(1.-smoothstep(.05,.10,abs(y-1.95)))*dash*lanes*road;
      float w=P.y*18.,k=fract(sin(floor(w)*91.7)*437.5),q=fract((P.x+travel)/(5.+9.*k)+k),e=fract(w);
      float dust=step(.5,k)*smoothstep(0.,.5,q)*(1.-smoothstep(.5,1.,q))*smoothstep(0.,.3,e)*(1.-smoothstep(.7,1.,e))*grain*road;
      float rail=exp(-abs(y-3.)*9.)*(.35+.65*smoothstep(.45,1.,fract((P.x+travel)/8.)))*under*road;
      float below=under*(.30+.55*rev)*exp(-pow(max(d-.75,0.),2.)*2.6);
      float wave=pulse<1.?exp(-pow((length(P.xy)-pulse*10.)*1.3,2.))*(1.-pulse)*.9:0.;
      float beam=lit*.16*smoothstep(2.2,4.2,P.x)*(1.-smoothstep(4.2,10.,P.x))*exp(-y*y*.7);
      vec3 l=tint*(ring+wave+below+(rail+mark*solid)*far)+ink*(mark*(1.-solid)+dust)*far+vec3(.85,.92,1.)*beam;
      float a=clamp(max(sh*.92*(1.-.5*min(1.,below)),max(l.r,max(l.g,l.b))),0.,1.);gl_FragColor=vec4(l/max(a,.001),a);}`;
  // Fast wheels blur into a disc instead of strobing.
  const DISC = `precision highp float;varying vec2 Q;uniform vec3 tint;uniform float blur,wheel,rim;
    void main(){float r=length(Q)*.29,a=atan(Q.y,Q.x)+wheel;float c=.20+.16*smoothstep(.17,.25,r)+.22*(1.-smoothstep(.035,.05,r))+.035*sin(a*10.)*smoothstep(.05,.12,r);
      gl_FragColor=vec4(vec3(c)+tint*rim*.45*smoothstep(.10,.26,r),blur*.82*(1.-smoothstep(.262,.272,r)));}`;
  // Lines in the air, always a few pixels wide: airflow over the body (air) and light streaks (streak).
  const LINE = 'vec4 line(vec3 a,vec3 b,float t,float side){vec4 A=V*vec4(a,1.),B=V*vec4(b,1.),C=mix(A,B,t);vec2 e=normalize((B.xy/B.w-A.xy/A.w)*vec2(aspect,1.)+vec2(1e-5));C.xy+=vec2(-e.y/aspect,e.x)*side*wide*C.w;return C;}';
  const AIR_V = `attribute vec3 p,d;attribute vec3 k;uniform mat4 V;uniform float aspect,wide;varying vec3 K;${LINE}void main(){K=k;gl_Position=line(p,p+d*.05,0.,k.y);}`;
  const AIR_F = `precision highp float;varying vec3 K;uniform vec3 tint,ink;uniform float air,flow;
    void main(){float q=fract(K.x*1.5-flow+K.z),a=(.16+.84*pow(q,3.))*smoothstep(0.,.14,K.x)*(1.-smoothstep(.70,1.,K.x))*(1.-K.y*K.y)*air;gl_FragColor=vec4(mix(tint,ink,.25+.5*pow(q,8.)),a);}`;
  const STREAK_V = `attribute vec3 p;attribute vec3 k;uniform mat4 V;uniform float aspect,wide,travel,len;varying vec3 K;varying float X;${LINE}
    void main(){K=k;float x=6.-mod(p.x*24.+travel*1.1,24.),z=min(x+len*(.6+.8*fract(k.z*7.)),6.4);if(k.z<0.){x=-2.16-len*1.7;z=-2.16;}X=x;gl_Position=line(vec3(x,p.yz),vec3(z,p.yz),k.x,k.y);}`;
  const STREAK_F = `precision highp float;varying vec3 K;varying float X;uniform vec3 tint,red;uniform float streak,trail;
    void main(){float s=1.-K.y*K.y;if(K.z<0.){gl_FragColor=vec4(red,trail*s*K.x*K.x*.85);return;}
      float a=step(K.z,streak)*min(1.,streak)*s*(1.-K.x)*smoothstep(0.,.08,K.x)*smoothstep(-18.,-11.,X)*(1.-smoothstep(3.5,6.,X));gl_FragColor=vec4(mix(tint,vec3(1.,.93,.86),pow(1.-K.x,5.)*.8),a*.9);}`;
  const srgb = (c) => (c.startsWith('#') ? [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16) / 255) : (c.match(/[\d.]+/g) || [80, 160, 255]).slice(0, 3).map((x) => x / 255));
  const lin = (c) => srgb(c).map((x) => Math.pow(x, 2.2));
  // The character of each driving mode: where the camera stands (Sport and Comfort share it), and how much of each effect.
  // pace: how much faster than the real road the effects run.
  const LOOK = {
    comfort: { ang: .62, el: .2, zoom: .78, lift: .07, pace: 1, rim: .05, air: 1, streak: 0, trail: 0, lanes: .55, solid: 0, grain: .10, under: 0, glide: .7, shake: 0, lean: 1 },
    sport: { ang: .62, el: .2, zoom: .78, lift: .07, pace: 1.7, rim: .16, air: 0, streak: 1, trail: 1, lanes: .30, solid: 0, grain: .30, under: 1, glide: 1, shake: 1, lean: 2.4 },
    eco: { ang: 1.22, el: .13, zoom: .72, lift: .04, pace: 1, rim: .02, air: 0, streak: 0, trail: 0, lanes: .45, solid: 1, grain: 0, under: 0, glide: 0, shake: 0, lean: .4 },
  };
  const POSE = ['ang', 'el', 'zoom'];
  // What a click on the car does. Each region is a set of the model's parts.
  const REGIONS = [
    { parts: ['bonnet'], label: () => 'Engine', run: (app) => app.open('engine'), go: 'engine' },
    { parts: ['rims', 'silver', 'tire_mat3', 'brakes1', 'brake_caliper'], label: () => 'Drive', run: (app) => app.open('drive'), go: 'drive' },
    { parts: ['lights', 'glass', 'vd_glass', 'stripe_glass', 'r_lights', 'r_glass', 'stripe_r_glass', 'material'], label: (app) => (app.lights.peek() ? 'Lights off' : 'Lights on'), run: (app) => { app.lights.value = !app.lights.peek(); } },
  ];
  const EMIT = { lights: [1.5, 1.7, 2], stripe_glass: [.8, .9, 1], r_lights: [1.3, .03, .02], stripe_r_glass: [1.3, .03, .02], material: [.9, .02, .02], r_glass: [.35, 0, 0] };

  // <ds-car full> — the owner's car in 3D, moving with the speed. Drag to turn and tilt, scroll or pinch to zoom, click a part.
  // `full` fills its box edge to edge, for effects across the whole screen.
  // Without shared/x1-model.js (it is private) it draws the stand-in shape above, with the same effects but no clickable parts.
  class Car extends ds.Base {
    static styles = [ds.css`
      :host { display: block; position: relative; min-width: 0; }
      canvas { display: block; width: 100%; height: 100%; cursor: grab; touch-action: none; mask-image: linear-gradient(90deg, transparent, #000 12%, #000 88%, transparent), linear-gradient(#000 91%, transparent); mask-composite: intersect; }
      :host([full]) canvas { mask-image: none; }
      canvas:active { cursor: grabbing; } canvas.hit { cursor: pointer; } canvas:focus { outline: none; } canvas:focus-visible { outline: 3px solid var(--accent); outline-offset: -3px; }
      .tip { position: absolute; padding: 4px 12px; background: var(--ink); color: var(--bg); font: 600 20px/1.3 var(--font-ui); white-space: nowrap; pointer-events: none; transform: translate(-50%, -140%); } .tip[hidden] { display: none; }
      p { font: 24px/1.3 var(--font-ui); color: var(--ink-2); text-align: center; padding-top: 15%; margin: 0; }
    `];
    static attributes = ['angle', 'full'];
    render() {
      this._model = ds.use('carModel');
      return ds.html`<canvas tabindex="0" role="application" aria-label="Your car in 3D. Arrow keys turn and tilt it, plus and minus zoom, L switches the lights, 0 resets the view."></canvas><span class="tip" aria-hidden="true" hidden></span>`;
    }
    rendered() {
      cancelAnimationFrame(this._raf);
      const cv = this.$('canvas'), tip = this.$('.tip'), model = this._model, gl = cv.getContext('webgl', { antialias: true, premultipliedAlpha: false });
      if (!gl) { this.shadowRoot.innerHTML = '<p>The 3D view needs WebGL.</p>'; return; }
      const program = (vs, fs) => {
        const pr = gl.createProgram(), at = {}, un = {};
        for (const [t, s] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]]) { const o = gl.createShader(t); gl.shaderSource(o, s); gl.compileShader(o); if (!gl.getShaderParameter(o, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(o)); gl.attachShader(pr, o); }
        gl.linkProgram(pr);
        const u = (n) => (n in un ? un[n] : (un[n] = gl.getUniformLocation(pr, n)));
        // numbers and arrays by name; a name the shader does not use is ignored
        const set = (o) => { for (const n in o) { const l = u(n), x = o[n]; if (!l) continue; if (typeof x === 'number') gl.uniform1f(l, x); else if (x.length === 16) gl.uniformMatrix4fv(l, false, x); else gl['uniform' + x.length + 'fv'](l, x); } };
        return { use(o) { gl.useProgram(pr); set(o); }, set, a: (n) => (n in at ? at[n] : (at[n] = gl.getAttribLocation(pr, n))) };
      };
      const buffer = (kind, d) => { const b = gl.createBuffer(); gl.bindBuffer(kind, b); gl.bufferData(kind, d, gl.STATIC_DRAW); return b; };
      const point = (at, b, n, type, norm, stride, off) => { if (at < 0) return; gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.enableVertexAttribArray(at); gl.vertexAttribPointer(at, n, type, norm, stride, off); };
      const kit = { gl, program, buffer, point };
      gl.enable(gl.DEPTH_TEST); gl.blendFuncSeparate(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      const scene = model ? this._real(kit, model) : this._standIn(kit), fx = this._effects(kit, model);

      const reduced = matchMedia('(prefers-reduced-motion: reduce)'), calm = { get matches() { return reduced.matches || app()?.effects?.peek() === false; } }, fixed = this.attr('angle'), app = () => ds.use('app');
      const modeNow = () => { const a = app(), m = a && a.mode && a.mode.peek(); return LOOK[m] ? m : 'comfort'; };
      let mode = modeNow(); const rest = () => (fixed !== null ? { ...LOOK[mode], ang: Number(fixed) } : LOOK[mode]);
      const v = { ...rest(), lit: 0, speed: 0, travel: 0, wheel: 0, flow: 0, pitch: 0, pulse: 1, kick: 0, rev: 0 }, touch = new Map();
      if (app()) v.speed = calm.matches ? 0 : app().car.peek().speed || 0;
      if (fixed === null && !calm.matches && !v.speed) v.ang -= 2 * Math.PI;                    // one turn on opening, never while driving
      let spin = 0, held = false, moved = 0, hot = null, view = null, seen = '', ratio = 0, last = performance.now(), slow = 0, sharp = 2;
      const clamp = (x, a, b) => Math.min(b, Math.max(a, x)), near = (a, b) => b + Math.atan2(Math.sin(a - b), Math.cos(a - b));
      const nudge = (da, de, z = 1) => { held = true; v.ang += da; v.el = clamp(v.el + de, .02, 1.25); v.zoom = clamp(v.zoom * z, .4, 3); };
      const reset = () => { held = false; spin = 0; v.ang = near(v.ang, rest().ang); };
      const region = (e) => {
        if (!scene.pick || !view || !app()) return null;
        const b = cv.getBoundingClientRect(), r = scene.pick(view, (e.clientX - b.left) / b.width, 1 - (e.clientY - b.top) / b.height);
        return r && (!r.go || document.getElementById(r.go)) ? r : null;
      };
      const hover = (e) => { hot = e && e.pointerType === 'mouse' ? region(e) : null; cv.classList.toggle('hit', !!hot); tip.hidden = !hot; if (!hot) return;
        const b = this.getBoundingClientRect(), k = b.width / this.offsetWidth || 1; tip.textContent = hot.label(app()); tip.style.left = clamp((e.clientX - b.left) / k, 70, this.offsetWidth - 70) + 'px'; tip.style.top = Math.max(56, (e.clientY - b.top) / k) + 'px'; };
      cv.onpointerdown = (e) => { touch.set(e.pointerId, e); cv.setPointerCapture(e.pointerId); moved = touch.size > 1 ? 99 : 0; spin = 0; };
      cv.onpointermove = (e) => {
        const old = touch.get(e.pointerId); if (!old) { hover(e); return; }
        const dx = e.clientX - old.clientX, dy = e.clientY - old.clientY, other = [...touch.values()].find((x) => x.pointerId !== e.pointerId);
        touch.set(e.pointerId, e); moved += Math.abs(dx) + Math.abs(dy); if (moved < 5) return;
        hover(null);
        if (other) nudge(0, 0, Math.hypot(e.clientX - other.clientX, e.clientY - other.clientY) / (Math.hypot(old.clientX - other.clientX, old.clientY - other.clientY) || 1));
        else { nudge(-dx * .008, dy * .005); spin = calm.matches ? 0 : -dx * .008; }
      };
      cv.onpointerup = (e) => { if (touch.delete(e.pointerId) && moved < 5) { const r = region(e); if (r) { r.run(app()); hover(e); } } };
      cv.onpointercancel = (e) => touch.delete(e.pointerId); cv.onpointerleave = () => hover(null);
      cv.ondblclick = (e) => { if (!region(e)) reset(); };
      cv.onwheel = (e) => { if (this.shadowRoot.activeElement !== cv) return; e.preventDefault(); nudge(0, 0, Math.exp(-e.deltaY * .0012)); };   // only once clicked, so the page still scrolls
      cv.onkeydown = (e) => {
        const act = { ArrowLeft: () => nudge(.15, 0), ArrowRight: () => nudge(-.15, 0), ArrowUp: () => nudge(0, .1), ArrowDown: () => nudge(0, -.1), '+': () => nudge(0, 0, 1.15), '=': () => nudge(0, 0, 1.15), '-': () => nudge(0, 0, 1 / 1.15), 0: reset, l: () => { const a = app(); if (a) a.lights.value = !a.lights.peek(); } }[e.key];
        if (act && !e.ctrlKey && !e.metaKey) { e.preventDefault(); act(); }
      };

      const frame = (now) => {
        this._raf = requestAnimationFrame(frame);
        const real = (now - last) / 1000, dt = clamp(real, 0, .05); last = now;
        const w = cv.clientWidth, h = cv.clientHeight; if (!w || !h) return;                // hidden screen: draw nothing
        const a = app(), car = a ? a.car.peek() : {}, still = calm.matches;                 // peek: a tracked read here would rebuild the whole view
        // what the mode asks for
        if (modeNow() !== mode) { mode = modeNow(); held = false; v.ang = near(v.ang, rest().ang); if (!still) v.pulse = 0; }
        const to = rest(), ease = (k, x, rate) => { v[k] = still || Math.abs(x - v[k]) < 1e-4 ? x : v[k] + (x - v[k]) * (1 - Math.exp(-dt * rate)); };
        for (const k in to) if (!POSE.includes(k)) ease(k, to[k], 4); else if (!held) ease(k, to[k], 2);
        // what the car does
        const before = v.speed; ease('speed', still ? 0 : car.speed || 0, 5); ease('lit', a && a.lights.peek() ? 1 : 0, 12);
        const ms = v.speed / 3.6, s = Math.min(1.5, v.speed / 130), road = clamp(v.speed / 12, 0, 1), hub = model ? model.hub : .345, turn = ms / hub;
        ease('rev', car.rpm ? Math.round(clamp((car.rpm - 700) / 5800, 0, 1) * 50) / 50 : 0, 6);   // steps: an idling engine must not redraw the car
        ease('pitch', dt ? clamp((v.speed - before) / 3.6 / dt * .0045, -.014, .014) : 0, 5);
        const revs = car.speed > 15 && car.rpm ? car.rpm / car.speed : 0;                    // revs that drop while the speed does not: a gear change
        if (ratio && revs && revs < ratio * .88) { if (mode === 'sport' && !still) v.kick = 1; ratio = revs; } else ratio = ratio && revs ? ratio + (revs - ratio) * (1 - Math.exp(-dt * 3)) : revs;
        ease('kick', 0, 7); if (v.pulse < 1) v.pulse = Math.min(1, v.pulse + dt * 1.1);
        v.travel = (v.travel + ms * v.pace * dt) % 1e5; v.flow += dt * road * (.12 + .75 * s); v.wheel = (v.wheel + dt * 17 * (1 - Math.exp(-turn / 17))) % (2 * Math.PI);   // past 17 rad/s the blur says the rest: no strobing
        if (!touch.size && Math.abs(spin) > .0004) { v.ang += spin; spin *= .94; }

        const accent = getComputedStyle(this).getPropertyValue('--accent').trim(), color = a ? a.paint : '#1560b0';
        const key = [w, h, sharp, accent, color, hot && hot.parts[0], ...Object.values(v).map((x) => x.toFixed(4))].join(); if (key === seen) { slow = 0; return; } seen = key;
        if (real > .028 && real < .5) { if (++slow > 45 && sharp > 1) { sharp = 1; slow = 0; } } else slow = Math.max(0, slow - 2);      // a slow computer gets fewer pixels, not fewer frames
        if (cv.width !== w * sharp || cv.height !== h * sharp) { cv.width = w * sharp; cv.height = h * sharp; }
        const jolt = v.shake * s * s * .0011, R = 8.6, ang = v.ang + jolt * Math.sin(now * .061), el = v.el + jolt * Math.sin(now * .047), mid = .74, eye = [R * Math.cos(ang) * Math.cos(el), R * Math.sin(ang) * Math.cos(el), mid + R * Math.sin(el)];
        const f = eye.map((x, i) => ([0, 0, mid][i] - x) / R), sd = [-Math.sin(ang), Math.cos(ang), 0], u = [sd[1] * f[2] - sd[2] * f[1], sd[2] * f[0] - sd[0] * f[2], sd[0] * f[1] - sd[1] * f[0]];
        const F = Math.min(h / 2.35, w / 4.9) / h * 2 * R * v.zoom, dot = (b) => -(b[0] * eye[0] + b[1] * eye[1] + b[2] * eye[2]), n = 1.5, z = 45, za = (z + n) / (n - z), zb = 2 * z * n / (n - z);
        const depth = [...f, dot(f)], row = [[...sd, dot(sd)].map((x) => x * F * h / w), [...u, dot(u)].map((x, i) => x * F + depth[i] * v.lift * (this.flag('full') ? 1 : 0)), depth.map((x, i) => -x * za + (i === 3 ? zb : 0)), depth];
        const V = []; for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) V.push(row[j][i]);
        const ink = srgb(getComputedStyle(this).getPropertyValue('--ink').trim()), red = srgb(getComputedStyle(this).getPropertyValue('--zone').trim());
        view = { V, eye, glow: lin(accent), tint: srgb(accent), ink, red, paint: lin(color), lit: v.lit, over: hot, aspect: w / h, wide: 5 / h, travel: v.travel, wheel: v.wheel, lean: v.pitch * v.lean, rim: v.rim * (1 + v.kick * .6), glide: v.glide * road * Math.min(1, .25 + s), sweep: v.travel * .26,
          road, blur: clamp(ms * .03, 0, 2.5), spun: clamp((turn - 6) / 30, 0, 1), lanes: v.lanes, solid: v.solid, grain: v.grain * Math.min(1, s * 1.4), under: v.under, rev: Math.min(1.4, v.rev + v.kick * .5), pulse: v.pulse,
          air: v.air * road * (.35 + .65 * Math.min(1, s)), flow: v.flow, streak: v.streak * clamp((v.speed - 15) / 90, 0, 1), trail: v.trail * clamp((v.speed - 25) / 80, 0, 1), len: .4 + 4.2 * s };
        gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, cv.width, cv.height); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); gl.enable(gl.BLEND);
        fx.below(view); scene.draw(view, () => fx.wheels(view)); fx.above(view);
      };
      this._raf = requestAnimationFrame(frame);
    }
    // Road, blurred wheels, airflow and streaks: the same for the real car and the stand-in.
    _effects({ gl, program, buffer, point }, m) {
      const road = program(FLAT, ROAD), disc = program(FLAT, DISC), air = program(AIR_V, AIR_F), streak = program(STREAK_V, STREAK_F), F = (a) => buffer(gl.ARRAY_BUFFER, new Float32Array(a));
      const ground = F([-26, -9, 0, 14, -9, 0, -26, 9, 0, 14, 9, 0]), axles = m ? m.axles : [1.335, -1.335], hub = m ? m.hub : .345, wheels = [], lines = [], lights = [], quad = [[0, -1], [1, -1], [0, 1], [0, 1], [1, -1], [1, 1]];
      for (const x of axles) for (const y of [.904, -.904]) for (const [a, b] of quad) wheels.push(x + (a * 2 - 1) * .29, y, hub + b * .29, a * 2 - 1, b);
      // the outline of the car from nose to tail, in four strips from the middle outwards
      const N = 100, tall = [0, 1, 2, 3].map(() => new Float32Array(N)), bin = (x) => Math.round((x + 2.5) / 5 * (N - 1));
      if (m) { const p = new Int16Array(m.data, 0, m.points * 6), k = m.span / 32767; for (let i = 0; i < p.length; i += 6) { const c = Math.min(3, Math.round(Math.abs(p[i + 1]) * k / .27)), b = bin(p[i] * k); if (tall[c][b] < p[i + 2] * k) tall[c][b] = p[i + 2] * k; } }
      const height = (x, y) => (m ? tall[Math.min(3, Math.round(Math.abs(y) / .27))][bin(x)] : Math.max(top(x), x < 1.02 && x > -2.12 ? roof(x) : 0));
      const S = 80, at = (i) => 4.4 - 11 * i / S;
      for (let l = 0; l < 11; l++) {
        const y = (l - 5) * .165, high = [], z = [];
        for (let i = 0; i <= S; i++) { const x = at(i); high.push(x > 2.2 ? .7 : x < -2.15 ? 1.2 : Math.min(1.6, height(x, y)) + .05); }
        const raw = high.map((_, i) => Math.max(...high.slice(Math.max(0, i - 3), i + 4)));
        for (let i = 0; i <= S; i++) { let a = 0, b = 0; for (let j = Math.max(0, i - 12); j <= Math.min(S, i + 12); j++) { const g = Math.exp(-(j - i) * (j - i) / 26); a += g * raw[j]; b += g; } z.push(a / b + .03); }
        const p = (i) => [at(i), y * (1 + .10 * Math.sin(i / S * Math.PI)), z[i]], v = (i, side) => { const a = p(Math.max(0, i - 1)), b = p(Math.min(S, i + 1)), k = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]); lines.push(...p(i), (b[0] - a[0]) / k, (b[1] - a[1]) / k, (b[2] - a[2]) / k, i / S, side, l * .37 % 1); };
        for (let i = 0; i < S; i++) for (const [a, b] of quad) v(i + a, b);
      }
      let seed = 7; const rnd = () => (seed = seed * 16807 % 2147483647) / 2147483647;
      for (let i = 0; i < 110; i++) { const x = rnd(), high = rnd() < .3, y = high ? (rnd() - .5) * 5 : (rnd() < .5 ? -1 : 1) * (1.35 + rnd() * 2.2), z = high ? 1.95 + rnd() * .9 : .08 + rnd() * 1.9; for (const [a, b] of quad) lights.push(x, y, z, a, b, (i + .5) / 110); }
      for (const y of [.72, -.72]) for (const [a, b] of quad) lights.push(0, y, .97, a, b * 2.4, -1);
      const B = { wheels: F(wheels), lines: F(lines), lights: F(lights) }, thin = (draw) => { gl.depthMask(false); draw(); gl.depthMask(true); };
      const flat = (p, b, stride) => { point(p.a('p'), b, 3, gl.FLOAT, false, stride, 0); if (stride) point(p.a('q'), b, 2, gl.FLOAT, false, stride, 12); };
      return {
        below: (v) => thin(() => { road.use(v); flat(road, ground, 0); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); }),
        wheels: (v) => { if (v.spun > 0) thin(() => { disc.use(v); disc.set({ blur: v.spun }); flat(disc, B.wheels, 20); gl.drawArrays(gl.TRIANGLES, 0, wheels.length / 5); }); },
        above: (v) => thin(() => {
          if (v.air > .01) { air.use(v); point(air.a('p'), B.lines, 3, gl.FLOAT, false, 36, 0); point(air.a('d'), B.lines, 3, gl.FLOAT, false, 36, 12); point(air.a('k'), B.lines, 3, gl.FLOAT, false, 36, 24); gl.drawArrays(gl.TRIANGLES, 0, lines.length / 9); }
          if (v.streak > .01 || v.trail > .01) { streak.use(v); point(streak.a('p'), B.lights, 3, gl.FLOAT, false, 24, 0); point(streak.a('k'), B.lights, 3, gl.FLOAT, false, 24, 12); gl.drawArrays(gl.TRIANGLES, 0, lights.length / 6); }
        }),
      };
    }
    _standIn({ gl, program, buffer, point }) {
      const p = program(VS, FS), g = Car.mesh ??= build(), bufs = [['p', g.pos, 3], ['n', g.nor, 3], ['m', g.mat, 1]].map(([k, d, n]) => [k, buffer(gl.ARRAY_BUFFER, d), n]), idx = buffer(gl.ELEMENT_ARRAY_BUFFER, g.idx);
      return { draw(v, wheels) {
        p.use(v); bufs.forEach(([k, b, n]) => point(p.a(k), b, n, gl.FLOAT, false, 0, 0)); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, idx);
        gl.drawElements(gl.TRIANGLES, g.idx.length, gl.UNSIGNED_SHORT, 0); wheels();
      } };
    }
    _real({ gl, program, buffer, point }, m) {
      const p = program(VS2, FS2), pts = buffer(gl.ARRAY_BUFFER, new Uint8Array(m.data, 0, m.points * 12)), idx = buffer(gl.ELEMENT_ARRAY_BUFFER, new Uint8Array(m.data, m.points * 12));
      const of = m.parts.map((part) => REGIONS.find((r) => r.parts.includes(part.name.replace('_hub', ''))) || null), glass = m.parts.map((x) => x.alpha < 1);
      const parts = (v, pick, clear) => {
        p.use(v); p.set({ span: m.span, axles: m.axles, hub: m.hub }); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, idx);
        m.parts.forEach((part, i) => {
          if (!pick && glass[i] !== clear) return;
          point(p.a('p'), pts, 4, gl.SHORT, true, 12, part.from * 12); point(p.a('o'), pts, 2, gl.SHORT, true, 12, part.from * 12 + 8);
          p.set({ pick: pick ? 1 + (of[i] ? REGIONS.indexOf(of[i]) + 1 : 0) : 0, hot: of[i] && of[i] === v.over ? 1 : 0, turn: part.spin ? 1 : /^brake/.test(part.name) ? .5 : 0,
            base: part.colour || v.paint, look: [part.metal, part.rough, part.coat, part.alpha], emit: (EMIT[part.name] || [0, 0, 0]).map((x) => x * v.lit) });
          gl.drawElements(gl.TRIANGLES, part.count, gl.UNSIGNED_SHORT, part.start * 2);
        });
      };
      const fb = gl.createFramebuffer(), tex = gl.createTexture(), depth = gl.createRenderbuffer(), px = new Uint8Array(4);
      gl.bindTexture(gl.TEXTURE_2D, tex); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
      gl.bindRenderbuffer(gl.RENDERBUFFER, depth); gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT16, 1, 1);
      gl.bindFramebuffer(gl.FRAMEBUFFER, fb); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depth);
      return {
        draw(v, wheels) { parts(v, false, false); wheels(); gl.depthMask(false); parts(v, false, true); gl.depthMask(true); },
        pick(v, x, y) {                                     // draw only the pixel under the pointer, coloured by region
          const W = gl.drawingBufferWidth, H = gl.drawingBufferHeight;
          gl.bindFramebuffer(gl.FRAMEBUFFER, fb); gl.viewport(-Math.floor(x * W), -Math.floor(y * H), W, H); gl.disable(gl.BLEND); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
          parts(v, true); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px); return REGIONS[px[0] - 2] || null;
        },
      };
    }
    disconnectedCallback() { cancelAnimationFrame(this._raf); super.disconnectedCallback(); }
  }
  ds.define('ds-car', Car);
});
