import type { LwSettings } from './lw';

export type Pic = LwSettings['gallery_order'][number];

/** The list without `row`; never empty, as the unit reads an empty list as one Mosaic row. */
export function removeRow(l: Pic[], row: Pic): Pic[] {
  const rest = l.filter((v) => v !== row);
  return rest.length ? rest : [{ kind: 'mosaic', enabled: true }];
}
