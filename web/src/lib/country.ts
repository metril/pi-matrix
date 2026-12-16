export const COUNTRY_CODES =
  'AD AE AF AG AI AL AM AO AR AS AT AU AW AX AZ BA BB BD BE BF BG BH BI BJ BL BM BN BO BQ BR BS BT BW BY BZ CA CD CF CG CH CI CK CL CM CN CO CR CU CV CW CY CZ DE DJ DK DM DO DZ EC EE EG ER ES ET FI FJ FK FM FO FR GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GT GU GW GY HK HN HR HT HU ID IE IL IM IN IQ IR IS IT JE JM JO JP KE KG KH KI KM KN KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ MR MS MT MU MV MW MX MY MZ NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM PR PS PT PW PY QA RE RO RS RU RW SA SB SC SD SE SG SH SI SK SL SM SN SO SR SS ST SV SX SY SZ TC TD TG TH TJ TL TM TN TO TR TT TV TW TZ UA UG US UY UZ VA VC VE VG VI VN VU WF WS YE YT ZA ZM ZW';

export function countryOptions(locale: string): [string, string][] {
  let dn: Intl.DisplayNames | null = null;
  try {
    dn = new Intl.DisplayNames([locale], { type: 'region' });
  } catch {
    /* unsupported: show codes */
  }
  const out = COUNTRY_CODES.split(' ').map((c): [string, string] => [c, dn?.of(c) ?? c]);
  return out.sort((a, b) => a[1].localeCompare(b[1], locale));
}

/** Region subtag of a BCP-47 tag if known, else "" (no country sent). */
export function defaultCountry(lang: string): string {
  const m = /[-_]([A-Za-z]{2})(?:[-_]|$)/.exec(lang);
  const c = m?.[1]?.toUpperCase() ?? '';
  return c && COUNTRY_CODES.split(' ').includes(c) ? c : '';
}
