# Mobile design tokens

Direction: paper ledger. See `MOBILE_DESIGN_BRIEF.md` for the reasons behind each choice.

| Token | Light (default) | Dark |
| --- | --- | --- |
| Canvas (paper) | #F5EFE3 | #16140F |
| Surface | #FFFBF3 | #211D17 |
| Text (ink) | #1F1B14 | #F2ECDF |
| Muted | #5E5545 | #B9AF9C |
| Accent (vermilion, main action only) | #B23A1E | #F08A68 |
| Ink (text on accent) | #FFFBF3 | #1F1B14 |
| Line (control edges, dashed rules) | #8A7F6C | #857B69 |
| Rule (quiet dividers, panel edges) | #D6CBB6 | #3D372D |
| Credit (incoming amounts, success mark) | #2B6A3C | #8FCDA0 |
| Error | #9C2A14 | #FFA48F |
| Press (hover fill) | #ECE3D2 | #2C271F |

Contrast, checked with the antislop contrast checker: every text pairing is at least 5.2:1 and Line is at least 3.4:1 against Canvas and Surface, so control edges meet the 3:1 non-text minimum.

Type: system sans for interface text. Serif (`ui-serif`, New York on iOS, Noto Serif on Android) for headings, the balance, transaction amounts, the amount field, and receipt totals, always with tabular lining figures.

Shape: panels 10 px radius, buttons and inputs 6 px, the Demo mode stamp 3 px, toggles fully round. No shadows except the review dialog. Spacing scale 4 / 8 / 12 / 16 / 24 / 32 px; 16 px panel padding; touch targets at least 44 px.

Focus: a 2 px ink outline with a 2 px offset on every control in both themes.
