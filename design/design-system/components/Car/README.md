`<ds-car>` shows the owner's car in 3D on the home screen.

- Attributes: `angle` (radians; without it, the camera of the driving mode), `full` (fills its box edge to edge, for effects across the whole screen).
- The wheels turn with `car.speed`: true speed at walking pace, then slower than real while a blur takes over, so they never seem to run backwards.
- Effects, all scaled by the speed: Sport has light streaks, tail-light trails, red light under the car that follows the revs, a small shake and a flash when the revs drop at a gear change, all 1.7 times faster than the road. Comfort has air flowing over the body and soft lights gliding over the paint. Eco Pro has two calm road lines.
- The body squats when accelerating and dips when braking, most in Sport.
- Changing mode sends one ring of light over the ground. Sport and Comfort share one camera; Eco Pro looks from the side.
- Drag turns and tilts, scroll (once clicked) or pinch zooms, double-click or `0` resets. Arrow keys, `+`, `-` and `L` do the same from the keyboard.
- Parts are clickable: bonnet → Engine, wheels → Drive, any light → lights on or off (`lights` in the store). A part whose screen is not on the page does nothing.
- The real car comes from the app as `carModel` (`car/shared/x1-model.js`, made by `tools/pack_car.py`). Without it, a stand-in shape is drawn: it turns and zooms, but has no clickable parts.

Limits

- Its lights show nothing about the real lights: those cannot be read yet. They stay off until the owner switches them.
- The model file is private (its licence is unclear): never commit it or share a page that holds it.
- Needs WebGL. About 240,000 triangles; draws on every frame while moving, not at all at a standstill. A slow computer gets half the resolution.
- The body never turns by itself while the car moves; only the owner's hand does that.
- With reduced motion: no turning wheels, no effects.
- Dragging is for the mockup. On the car there is the iDrive knob, and the camera of the mode.
