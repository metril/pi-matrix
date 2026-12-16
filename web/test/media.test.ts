import { expect, it } from 'vitest';
import { createBlobQueue, preflight, uploadErrorText, uploadName } from '../src/lib/media';

it('uploadName strips the extension and caps at 64', () => {
  expect(uploadName('cat.photo.gif')).toBe('cat.photo');
  expect(uploadName(`${'a'.repeat(80)}.png`)).toHaveLength(64);
});

it('preflight message', () => {
  expect(preflight({ name: 'cat.gif', size: 3250586 }, 2097152)).toBe('cat.gif is 3.1 MB; the limit is 2 MB.');
  expect(preflight({ name: 'a.gif', size: 100 }, 2097152)).toBeNull();
});

it('upload error copy uses the unit host', () => {
  expect(uploadErrorText(413)).toBe('Too large');
  expect(uploadErrorText(422, 'unit')).toBe('Not an image unit can show (use PNG, GIF or JPEG)');
  expect(uploadErrorText(422)).toBe('Not an image this unit can show (use PNG, GIF or JPEG)');
  expect(uploadErrorText(507)).toBe('Storage full. Delete something first.');
});

it('blob queue never exceeds max', async () => {
  const q = createBlobQueue(6);
  let active = 0, peak = 0;
  const task = () => q(async () => { peak = Math.max(peak, ++active); await new Promise((r) => setTimeout(r, 5)); active--; });
  await Promise.all(Array.from({ length: 10 }, task));
  expect(peak).toBe(6);
});

it('media referrers are named page ids', async () => {
  const { mediaReferrers } = await import('../src/lib/media');
  expect(mediaReferrers(['intro', 'playlist:m', 'panel'], { intro: 'Intro' })).toEqual(['page Intro', 'playlist m', 'the panels']);
});
