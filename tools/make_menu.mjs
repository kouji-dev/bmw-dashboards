// Makes the two files with the menu entry's texts and pictures: node tools/make_menu.mjs
// iDrive reads only ASCII letters here, and slows down with large pictures: keep them small.
import { writeFileSync } from 'node:fs';
import { crc32, deflateRawSync, deflateSync } from 'node:zlib';

const LANGUAGES = {
  de: 'Deutsch', 'en-UK': 'English (UK)', 'en-US': 'English (US)', 'es-ES': 'Espanol', 'es-US': 'Espanol (US)', 'fr-FR': 'Francais', 'fr-CA': 'Francais (CA)',
  it: 'Italiano', pl: 'Polski', pt: 'Portugues', ru: 'Russkij',
};
// the numbers of BmwDashboards.xml; English everywhere, like the dashboards themselves
const TEXTS = { 1: 'BMW Dashboards', 2: 'Home', 3: 'Drive', 4: 'Engine', 5: 'Warm-up', 6: 'Close', 7: 'Effects' };

const u16 = (n) => Buffer.from([n & 255, n >> 8]);
const u32 = (n, big) => { const b = Buffer.alloc(4); big ? b.writeUInt32BE(n >>> 0) : b.writeUInt32LE(n >>> 0); return b; };

/** Always the same bytes for the same content: the date is fixed. */
function zip(files) {
  const parts = [], list = [];
  let at = 0;
  for (const [name, data] of files) {
    const packed = deflateRawSync(data, { level: 9 });
    const about = Buffer.concat([u16(20), u16(0), u16(8), u16(0), u16(0x5c21), u32(crc32(data)), u32(packed.length), u32(data.length), u16(name.length), u16(0)]);
    const part = Buffer.concat([u32(0x04034b50), about, Buffer.from(name), packed]);
    list.push(Buffer.concat([u32(0x02014b50), u16(20), about, u16(0), u16(0), u16(0), u32(0), u32(at), Buffer.from(name)]));
    parts.push(part);
    at += part.length;
  }
  const index = Buffer.concat(list);
  return Buffer.concat([...parts, index, u32(0x06054b50), u16(0), u16(0), u16(list.length), u16(list.length), u32(index.length), u32(at), u16(0)]);
}

/** White with this much cover, 0 to 1, at each point. */
function png(w, h, cover) {
  const rows = Buffer.alloc((w * 4 + 1) * h);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    let sum = 0;
    for (let i = 0; i < 16; i++) sum += cover(x + (i % 4 + 0.5) / 4, y + ((i >> 2) + 0.5) / 4) ? 1 : 0;
    rows.set([255, 255, 255, Math.round(sum * 255 / 16)], y * (w * 4 + 1) + 1 + x * 4);
  }
  const chunk = (type, data) => { const body = Buffer.concat([Buffer.from(type), data]); return Buffer.concat([u32(data.length, true), body, u32(crc32(body), true)]); };
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', Buffer.concat([u32(w, true), u32(h, true), Buffer.from([8, 6, 0, 0, 0])])), chunk('IDAT', deflateSync(rows, { level: 9 })), chunk('IEND', Buffer.alloc(0))]);
}

/** Our mark: the open angular gauge of the Drive screen with its needle, 1 high, around 0,0. */
function mark(x, y) {
  const line = (ax, ay, bx, by, half) => {
    const t = Math.max(0, Math.min(1, ((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2)));
    return Math.hypot(x - ax - t * (bx - ax), y - ay - t * (by - ay)) < half;
  };
  const p = [[-0.26, 0.44], [-0.56, 0], [-0.26, -0.44], [0.26, -0.44], [0.56, 0], [0.26, 0.44]];
  return p.slice(1).some((to, i) => line(...p[i], ...to, 0.055)) || line(0, 0.1, 0.24, -0.2, 0.05) || Math.hypot(x, y - 0.1) < 0.105;
}
const picture = (w, h, size) => png(w, h, (x, y) => mark((x - w / 2) / size, (y - h / 2) / size));

const folder = new URL('../plugin/', import.meta.url);
const texts = Object.entries(TEXTS);
writeFileSync(new URL('BmwDashboards_ALL_Texts.zip', folder), zip(Object.entries(LANGUAGES).map(([code, name]) => [`${code}.txt`, Buffer.from([['100000', name], ...texts].map(([id, text]) => `${id}=${text}\n`).join(''))])));
writeFileSync(new URL('BmwDashboards_ALL_Images.zip', folder), zip([['57001.png', picture(63, 54, 40)], ['57002.png', picture(549, 484, 190)]]));
