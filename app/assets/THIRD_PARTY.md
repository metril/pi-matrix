# Third-party material

Dependencies are covered by `cargo deny` (see `app/deny.toml`). The assets below are embedded in
the binary and are not crates.

## CJK pixel font: Fusion Pixel Font 12px (SIL OFL 1.1)

`app/assets/cjk12.bin` is a subset of Fusion Pixel Font 12px proportional (`ja`, `zh_hans`, `ko`
builds, release 2026.11.10) from <https://github.com/TakWolf/fusion-pixel-font>, licensed under the
SIL Open Font License 1.1 (the upstream repo's `LICENSE-OFL`; code is MIT). It is a derived,
subsetted bitmap conversion (scripts/gen-cjk-font.py); the font name is not used for the product.
The subset: ASCII, Latin-1/Extended-A, Greek, Cyrillic, symbols, kana, CJK punctuation, fullwidth
forms, JIS X 0208, GB2312 hanzi and the 2,350 KS X 1001 Hangul syllables.

Fusion Pixel Font is itself derived from these OFL / permissively licensed fonts:

- Ark Pixel Font, Copyright (c) 2021 TakWolf <https://takwolf.com>, SIL OFL 1.1
- Galmuri (Hangul), Copyright (c) 2019-2025 Lee Minseo (quiple@quiple.dev), SIL OFL 1.1
- Cubic 11 (with JF Dot M+H 12), "free software ... Unlimited permission is granted to use, copy, and distribute them,
  with or without modification, either commercially or noncommercially. THESE FONTS ARE PROVIDED
  "AS IS" WITHOUT WARRANTY."

Fusion Pixel Font: Copyright (c) 2022, TakWolf (https://takwolf.com).

## Emoji: Twemoji (CC BY 4.0)

`app/assets/emoji12.bin` holds about 350 emoji scaled to 12x12 (scripts/gen-emoji.py) from the
Twemoji graphics, Copyright Twitter, Inc and other contributors, maintained at
<https://github.com/jdecked/twemoji>, licensed under Creative Commons Attribution 4.0
International (<https://creativecommons.org/licenses/by/4.0/>). The images were downscaled,
alpha-thresholded and colour-quantised to a shared palette.

## SIL Open Font License 1.1

SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.

## Memory

Both blobs are zlib streams in the binary (about 157 KB + 17 KB) inflated into RAM on first use,
never from the SD card: roughly 0.38 MB for the CJK font (326 KB bitmaps + 53 KB offsets) and 55 KB
for the emoji. Plain-Latin screens never touch them.

## Gallery photo pipeline

No third-party code or texture is included. `app/assets/blue_noise_64.bin` (a 64x64 blue-noise
threshold texture) is generated by `scripts/gen-blue-noise.py`, our own void-and-cluster
implementation (R. Ulichney, 1993). The faithful tone curves are the public formulas of Reinhard
(2002), the Narkowicz ACES fit and Hable's filmic curve, and a simplified display-adaptive curve
after Mantiuk, Daly and Kerofsky (2008). The feature-preserving downscale is our own cheap
approximation inspired by Kopf et al. (2013). libimagequant (GPLv3) and the hub75 matrix projects
were read for ideas only; nothing was copied.
