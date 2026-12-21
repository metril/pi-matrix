import { Segmented } from './controls';

/** The Living Window modes; the panel shows one as the built-in playlist `lw-<mode>`. */
export const LW_MODES: [string, string][] = [['auto', 'Auto'], ['home', 'Home'], ['night', 'Night'], ['laundry', 'Laundry'], ['ride', 'Ride']];
export const LW_HELP: Record<string, string> = {
  auto: 'Picks the scene by time and events',
  home: 'The everyday loop (about 2 min): weather, almanac, calendar, energy and photos, plus air, printer, vacuum and house cards when they apply. Now playing joins when music is on.',
  night: 'The night clock only. Alerts show as a corner icon.',
  laundry: 'Washer, dryer or both for 30 s, then the weather for 10 s.',
  ride: 'The ride dashboard only: power, zone, cadence and speed from the exercise bike.',
};
/** The mode of a Living Window playlist id (`lw-home` gives `home`), else null. */
export const lwMode = (id?: string | null): string | null => (id && id.startsWith('lw-') ? id.slice(3) : null);
export const lwModeName = (m: string) => LW_MODES.find(([v]) => v === m)?.[1] ?? m;

export function ModePicker({ name, value, onChange, disabled }: { name: string; value: string; onChange: (m: string) => void; disabled?: boolean }) {
  return (
    <>
      <Segmented name={name} label="Mode" options={LW_MODES} value={value} onChange={onChange} disabled={disabled} />
      <p class="help modehelp">{LW_HELP[value]}</p>
    </>
  );
}
