import { expect, test } from 'vitest';
import { render } from 'preact-render-to-string';
import { DEFAULT_DURATION, DURATIONS, TEXT_MAX, WaitingList, validateNotify } from '../src/screens/Notify';

test('validateNotify', () => {
  expect(validateNotify({ text: '', icon: null, image: null })).toBe('Add text, an icon or an image.');
  expect(validateNotify({ text: '  ', icon: null, image: null })).not.toBeNull();
  expect(validateNotify({ text: 'Hi', icon: null, image: null })).toBeNull();
  expect(validateNotify({ text: '', icon: 'bell', image: null })).toBeNull();
  expect([TEXT_MAX, DEFAULT_DURATION, [...DURATIONS]]).toEqual([200, 10, [5, 10, 30, 60]]);
});

test('waiting list renders count, states, empty', () => {
  const items = [{ id: 1, notification: { text: 'Door open' }, shown_at: 5 }, { id: 2, notification: { image: 'x' } }];
  const h = render(<WaitingList items={items} onRemove={() => {}} onClear={() => {}} />);
  expect(h).toContain('Waiting (2)');
  expect(h).toContain('Showing now');
  expect(h).toContain('>Image<');
  expect(h).toContain('Clear all');
  const e = render(<WaitingList items={[]} onRemove={() => {}} onClear={() => {}} />);
  expect(e).toContain('Nothing waiting.');
  expect(e).not.toContain('Clear all');
});
