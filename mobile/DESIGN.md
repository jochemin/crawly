# Crawly design system ("survey sheet")

Subject: a crawler that maps the Bitcoin peer-to-peer network. Audience: node runners and
bitcoiners who want to know how big, healthy and decentralized the network is, and whether
their own node is reachable. The app reads like a field survey of the network: calm,
precise, cartographic. Light or dark follows the phone (useColorScheme).

## Colour (theme.colors, from palettes in mobile/src/theme.js)
| token      | light     | dark      | use |
|------------|-----------|-----------|-----|
| paper      | #ECEFF2   | #0F1923   | screen background (cool survey paper / night navy) |
| surface    | #FFFFFF   | #172433   | panels, list groups, tab bar |
| ink        | #13202E   | #E6ECF2   | primary text, active icons |
| ink2       | #566576   | #93A3B5   | secondary text, axis labels (AA on paper and surface) |
| line       | #D3DAE1   | #26374A   | hairlines, borders, chart guides |
| signal     | #F2900F   | #F7A23B   | Bitcoin orange: chart line, active dot, primary button fill |
| signalText | #A85A00   | #F7A23B   | orange used AS TEXT (links, selected chip label) |
| onSignal   | #13202E   | #13202E   | text on an orange fill |
| up         | #1F8A5B   | #3CCB8A   | positive change |
| down       | #C8363D   | #FF6B70   | negative change, errors |
| warn       | #9A6B00   | #E3B341   | warnings |
Networks (theme.colors.net): ipv4 #2B6CB0/#5B9BE0, ipv6 #1C9C8C/#3CC7B5, onion #7A4CC4/#A989F0,
i2p #C23E78/#F07BAE, cjdns #8C6D1F/#D4B04A. Tinted backgrounds = colour + "1F" alpha.

## Type (assets/fonts, loaded with expo-font in App.js)
- Barlow-Regular 15/22: body. Barlow-Medium 13/18: labels, chips, list subtitles.
- Barlow-SemiBold 17/22: section titles (sentence case). 22/28: screen titles.
- BarlowCondensed-Bold: the hero number only (60/60) .
- BarlowSemiCondensed-SemiBold: all other figures (28/32 stats, 17 in lists).
- Figures always fontVariant ['tabular-nums'] and toLocaleString().
- Use fontFamily, never fontWeight, with these fonts (Android ignores weight on custom fonts).

## Layout
- Screen padding 20. Vertical rhythm: 8 / 12 / 20 / 32. Sections separated by 32 of space and a
  section title, not by boxes.
- Hierarchy through radius: primary panel (main chart) 20, grouped lists 14, chips/buttons pill.
- No shadows/elevation anywhere. Panels and list groups get a 1px `line` border.
- The Network tab hero sits directly on the paper, NOT in a card:
  ```
  Reachable nodes                         updated 10:42
  21 384                     <- hero, BarlowCondensed 60
  +1.2% 24h   -0.4% 7d   +3.1% 30d       <- up/down colours, no boxes
  [====IPv4====|=IPv6=|=======Tor=======|i2p]   <- the "cable": 10px stacked bar, radius 5
  IPv4 38%  IPv6 9%  Tor 50%  I2P 3%     <- legend: 8px dot + label
  ```
- Lists (Explore, software versions, countries, providers, my nodes) are grouped inset lists:
  one surface container radius 14 with hairline separators; each row min height 56:
  [36px tile radius 10, net colour at 12% bg + icon in net colour] title / subtitle ... trailing value.
- Several small stats go in a plain row of columns divided by vertical hairlines, not tiles.
- Chips: pill, 1px line border; selected = ink background with paper text.
- Tab bar: surface, hairline top border, icons ink2; active = ink icon + 4px signal dot under it.
- Left-aligned everywhere except the empty states.

## Charts (components/LineChart.js, react-native-svg)
- Monotone cubic curve, 2px signal stroke, area fill vertical gradient signal 22% -> 0%.
- Only 3 faint horizontal guides (line colour) with values at the right edge in ink2 12px; dates
  under the axis (first, middle, last). No dots on every point.
- Press and drag: vertical hairline, 6px dot ringed in surface colour, and a floating bubble
  (surface, 1px line border, radius 10) with the value (SemiCondensed 17) and date (ink2 12).
  The bubble stays inside the chart bounds.
- Multi-series (software share, network share): series colours from theme, legend under the chart.

## Motion
- One moment: the hero number counts up from 0 on the first load (600 ms, ease-out), skipped when
  AccessibilityInfo.isReduceMotionEnabled() is true. Nothing else animates on its own.
- The chart bubble follows the finger (that is a response, not decoration).

## Words
- Sentence case everywhere. No ALL CAPS labels, no eyebrows over headings, no "A · B · C" meta
  strings, no "→" after button text.
- Name things as users do: "Reachable nodes", "Check my node", "Not enough history yet - the
  chart fills in as Crawly collects hourly snapshots."
- Errors say what failed and what to do: "Couldn't reach the Crawly server. Pull down to retry."

## Do not
- Gradient washes, identical card grids, grey drop shadows, glassmorphism, emoji as icons.
- Hardcoded colours in screens: always theme tokens via useTheme().
