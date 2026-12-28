Cockpit is the look of our own dashboards on the BMW X1's 8.8 inch screen: 1280 × 480, dark, angular, coloured by the driving mode, turned with one knob.

## Content

- Sentence case. Name the thing: "Coolant", "Oil", "Fuel".
- Show only values that were read from this car (`car-log.md`, section 2). A name BMW's software knows is not a value we have.
- A warning says what is wrong, then what to do: "Coolant is too hot. Ease off and let the engine cool."
- A value we do not have is a dash. Never show the last known value as if it were live.

## Visual foundations

- Themes are driving modes: `comfort` is blue, `sport` is red, `eco` is green. BMW's `driving.mode` picks one; unknown means `comfort`.
- Sport and Comfort share one layout: same values, same camera, same type. Sport trades the angular lines around the car for effects: red streaks, trails and glow, faster than the road. Comfort has air flowing over the car. Eco Pro is thin and nearly empty: three values and a clean road.
- Eco Pro's thin numbers and gauges are `--num` and `--gauge` in `bundle.css`. `data-mode="eco"` on an element keeps it for that mode.
- Warnings show in every mode, Eco Pro included.
- `accent` is the mode: gauge fill, focused item, light around the car. The needle is `ink`.
- `danger` is a yellow ground with `on-danger` text, the same in every mode, always with words.
- `zone` is the striped part of the rev gauge. With cold oil it starts low and moves up as the oil warms.
- Shapes come from BMW's angular open gauges: straight lines, a bend at the side, open towards the middle. No round dials, no cards, no BMW logo or typeface.
- One main thing per screen: the car on Home, the two gauges on Drive, one `figure` elsewhere.
- Nothing on the car screen is smaller than `label` (24 px, capitals about 3 mm tall on this display). `title`, `body` and `small` are for notes around the screen.
- Content keeps `sp-8` from the left and right edge.
- Motion follows the car: wheels, road and effects run at the measured speed and stop with it. A new mode shows its name for under two seconds. The body never turns by itself while driving. With reduced motion everything stands still.

## Using it

- Elements are named `ds-…`, defined in `components/bundle.js`, global `Cockpit`.
- Pages load `tokens.css`, `components/bundle.css`, `components/bundle.js`, then the app's `shared/store.js`, which provides `app`.
- The car app is drawn in Rust: tokens and sizes carry over, the HTML does not.

## Limits

- Misano Blue is approximate on a screen.
- Moving effects can distract. Before using them on the road, test them parked and as a passenger, and keep a switch to turn them off.
- Warning temperatures and the cold-oil limit are proposals, not BMW figures.
- Hanken Grotesk loads from Google Fonts here. The car app must ship the font files: weights 300 to 700 (open font licence).
- Readability in the car, in sun and at night, is not checked yet.
