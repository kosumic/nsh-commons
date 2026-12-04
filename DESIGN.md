# Shared About controls

The host owns navigation, translations, destinations and platform adapters.
`nsh-about` owns the themed panel, links and controls. The sharing section lets a
reader scan an offline QR code, open the same URL or invoke the host's share
sheet. Its only button is the filled primary Share app action, matching Whip's
hierarchy. It works in the host's existing scrolling panel on native desktop,
mobile and web surfaces. No additional scroll view or overlay is introduced.

Use the existing typography, spacing, radius and foreground/background tokens.
The Share app button uses `primary` and `primary-foreground`, with muted opacity
while disabled. Buttons and links use NSH base semantics, visible keyboard focus
and hover/press feedback. Actions have at least 48pt height and wrap with enlarged
text. The QR code keeps its four-module quiet zone and black-on-white artwork in
both themes; these are encoded image colors for scanning, rather than
presentation colors. Its accessible label and the adjacent URL provide a text
alternative. Constrain the square artwork to 240pt and the available content
width without cropping it.

## Motion inventory

| Change | Tool and tokens | Reduced motion |
| --- | --- | --- |
| Share/link hover and press | Existing theme color transitions with `duration-fast`; primary fill opacity changes on the share button | Zero duration |
| Keyboard focus | Base button/link focus state and theme ring | Same |
| Share pending | Disable and dim the button immediately; expose busy state and preserve its label and geometry | Same |
| Share completion or failure | Inline polite live-region feedback, updated in place | Same |
| Share cancellation | Clear pending state; host may supply empty feedback | Same |
| Share-sheet presentation and dismissal | Host platform adapter owns native motion and focus restoration | Platform policy |
| QR and URL | Static content; no entrance animation | Same |

No sound or continuous animation is added. Repeated activation while a request is
pending must not invoke another request. Share feedback only claims success when
the host confirms it. QR encoding errors are returned to the host.
