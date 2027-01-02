# OrbitCalc guide

[Versión en español](GUIA.md)

OrbitCalc computes and draws the orbit of a small object (the **spacecraft**)
around a large one (the **central body**), using Kepler's mechanics. You describe
the orbit with six numbers and the application shows its shape, where the
spacecraft is and how fast it moves.

## 1. Screens

| Tab | What it is for |
|---|---|
| **Orbit Simulator** | Change parameters and see the orbit at once. |
| **Orbital Parameters** | The same fields, each explained, plus the spacecraft mass. |
| **Calculations** | Every result with its formula. *Values used* shows the numbers that went in. |
| **Reference Data** | Gravity, radius, mass and rotation of each body, with sources. |
| **⚙ Settings** | Language and *About*. The chosen language is remembered. |

## 2. Using the simulator

1. Choose the **central body**. For your own, give its μ or its mass.
2. Choose how to give the size: **semi-major axis** or **periapsis**.
3. Type the elements, with a point for decimals: `0.5`, not `0,5`.
4. Move the **ν** slider to move the spacecraft.
5. Press **Play** to watch it move as it really would: fast near periapsis, slow
   near apoapsis. The slider beside it sets how many orbital seconds pass per real
   second (`×1000` by default). On parabolas and hyperbolas it stops once far
   away; press again to repeat the pass. Changing tab pauses the animation.

An invalid value shows a red message under its field, and no orbit is drawn until
it is fixed. *Reset parameters* returns to the starting example.

### Saved work and orbit files

The last valid orbit, the 2D or 3D view, its viewing direction and layers, the
playback speed and the language are restored on the next start. Zoom and pan are
not.

At the top of the simulator, *Examples* loads a well-known orbit and
*Orbit file…* exports the orbit to a JSON file or imports one. Type the full
path; `~/` means your home folder. A file that is not an orbit is never
overwritten.

## 3. The six orbital elements

| Element | What it controls | How to read it |
|---|---|---|
| **a**, semi-major axis | Size. | Half the long axis of the ellipse. Larger means a bigger orbit and a longer period. Negative for hyperbolas. |
| **e**, eccentricity | Shape. | `0` circle · 0 to 1 ellipse, more elongated as it grows · `1` parabola · above 1 hyperbola. |
| **i**, inclination | Tilt of the orbital plane. | `0°` over the equator · `90°` polar · above 90° goes against the body's rotation. |
| **Ω**, ascending node | Which way that plane is turned. | Where the orbit crosses the reference plane going north. |
| **ω**, argument of periapsis | Which way the orbit points within its plane. | Angle from the ascending node to the closest point. |
| **ν**, true anomaly | Where the spacecraft is now. | `0°` at periapsis · `180°` at apoapsis. |

The **2D** view shows the **orbital plane seen face on**. That is why `i`, `Ω`
and `ω` do not change it: they orient the plane in space without changing its
shape. To see their effect use the **3D** view (section 5).

## 4. Reading the 2D picture

| What you see | What it is |
|---|---|
| Blue curve | The trajectory. Arrow heads show the direction of motion. |
| Blue disc with a white cross | The central body, at a **focus**, not at the centre. Drawn to scale; if too small it becomes a marker and says so. |
| Orange dot | The spacecraft. |
| Orange line **r** | Distance from the body's centre to the spacecraft. |
| Red arrow **v** | Direction of the velocity. Its length is fixed: the value is in the label. |
| Arc **ν** | Angle from periapsis to the spacecraft. |
| Green diamonds | **Periapsis** (closest point) and **apoapsis** (farthest). |
| Grey cross "centre" | Geometric centre of the ellipse. |
| "empty focus" | The ellipse's second focus, where there is nothing. |
| Dashed lines | Major (**a**) and minor (**b**) axes. For hyperbolas, the asymptotes: lines the path approaches without touching. |
| Bar at the bottom | Scale, in km. |

A **circular** orbit has no periapsis or apoapsis: only `ν = 0` is marked.

### Moving the view

- **Drag** to pan.
- **Scroll**, or `+` and `−`, to zoom.
- **Double-click** or *Reset view* to fit again.

Until you move the view it follows the orbit. Once you do, the scale stays fixed,
so you can compare two orbits by changing a value.

The boxes above hide reference lines, labels, radius vector or velocity. Labels
move off lines and markers where they can; one with no free space hides itself.

### Launching the spacecraft

In the 2D view, drag the tip of the red velocity arrow (*Velocity* must be
ticked). The spacecraft stays where it is and gets the new velocity: the arrow's
length is the speed, and its direction the direction of motion. While you drag,
the resulting orbit is drawn in red with its speed, the change `Δv`,
eccentricity and apsides, and it warns if it hits the surface.

Release to apply, or press `Esc` to cancel. The view then turns so that the new
periapsis points right. *Undo drag*, on the left, goes back one launch. Pin
the orbit first to keep it on screen and compare.

### Moving points of the orbit

Also in the 2D view, drag:

| Point | What changes | What stays |
|---|---|---|
| Spacecraft | `ν` | The orbit |
| Periapsis | Size and `e` | Apoapsis, plane, `ν` (open orbits keep `e`) |
| Apoapsis | Size and `e` | Periapsis, plane, `ν` |

The picture does not rescale while you drag. `Esc` cancels, and *Undo drag*
goes back one change. A circle has no apsides to grab.

### Without a mouse

On the simulator, with no control focused: `Z` `X` lower or raise the periapsis,
`C` `V` the apoapsis, `K` `I` launch slower or faster, `J` `L` turn the velocity,
comma and period move the spacecraft. The steps are 1 % or 1°, ten times larger
with `Shift`, and *Undo drag* goes back over a run of them. The list is under
*Keyboard*, on the left.

### Equal areas

Tick *Equal areas* (2D view) to see Kepler's second law. The orbit is cut into
12 sectors that each take the same time, so all have the same area, `h·Δt/2`:
short and wide near periapsis, long and thin near apoapsis. The sector holding
the spacecraft is brighter. An open orbit splits only the passage out to five
periapsis radii.

### Hodograph and effective potential

Tick them under *Also show*; both follow the spacecraft.

- **Hodograph:** the velocity vector drawn from a fixed origin. Its tip always
  lies on a circle of radius `μ/h` centred `eμ/h` from the origin. The origin is
  inside the circle for an ellipse, on it for a parabola and outside for a
  hyperbola, which only uses the highlighted arc.
- **Effective potential:** the curve `h²/2r² − μ/r` and the energy line `ε`. The
  radius can only be where the curve is below the line, so the two meet at
  periapsis and apoapsis. The vertical gap is the radial kinetic energy.

### Comparing two orbits

Press **Pin this orbit** under the results, then change anything. The pinned
orbit stays on the drawing, dashed, in 2D and 3D. The panel lists what differs
(current minus pinned) and, under *Why did it change?*, sentences that say which
change caused what. They come from fixed rules, not from AI. **Unpin** removes
it. The pinned orbit is remembered between sessions.

In the 2D view, a pinned orbit in another plane is seen projected; the caption
says how far it is tilted.

## 5. The 3D view

Switch it on with **2D / 3D** above the picture. It shows the orbit in the
**reference frame**, with the central body at the origin.

| What you see | What it is |
|---|---|
| Grey rings and spokes | The **reference plane** (the equator, or the ecliptic for the Sun). |
| **X, Y, Z** axes | `X` is the reference direction; `Z` is normal to the plane. |
| Faint blue fill | The orbital plane (closed orbits only). |
| Darker curve | The part of the orbit **below** the reference plane. |
| Very faint curve | The part hidden **behind** the central body. |
| Purple line | **Line of nodes**, where the two planes meet. |
| Ascending / descending node | Where the spacecraft crosses the plane going north / south. |
| **Ω** arc | In the reference plane, from `X` to the ascending node. |
| **ω** arc | In the orbital plane, from the ascending node to periapsis. |
| **ν** arc | In the orbital plane, from periapsis to the spacecraft. |
| **i** arc and **h** arrow | `h` is normal to the orbit; `i` is how far it leans from `Z`. |

**Moving:** drag to rotate; right-drag (or Shift-drag) to move; scroll to zoom;
double-click to reset.

**Views:** *Isometric*, *Top* (from `Z`), *Front*, *Side* and *Face-on*, which has
the same shape as the 2D view.

The projection is **orthographic**: no perspective, so parallel lines stay
parallel. Angles and lengths only look undistorted when their plane faces you.
The exact values are those in the fields.

Try this: change `i` and watch the plane lift; change `Ω` and watch the line of
nodes turn; change `ω` and watch the ellipse turn within its plane.

## 6. Reading the results

| Result | Meaning |
|---|---|
| **Periapsis / apoapsis** | Smallest and largest distance from the body's **centre**. |
| **Radius** | Current distance from the centre. |
| **Altitude** | Radius minus the body's radius. Negative means below the surface. |
| **Speed** | Highest near periapsis, lowest at apoapsis. |
| **Circular velocity** | The speed that would make the orbit circular at this distance. |
| **Escape velocity** | At this speed or more, the spacecraft does not come back. |
| **Specific energy ε** | Energy per kilogram. Negative: closed orbit. Zero: parabola. Positive: escapes. |
| **Angular momentum h** | Constant along the whole orbit. |
| **Flight path angle γ** | Climb (positive) or descent (negative) relative to the local horizontal. |
| **Period T** | Time for one revolution. Open orbits have none. |
| **Mean anomaly M** | Grows steadily with time, unlike ν. |
| **Time since periapsis** | Time elapsed since the closest point. Open orbits may show "time to". |

The **spacecraft mass** only affects total energy and orbital angular momentum.
It does not change the path.

## 7. Predictions

The **Predictions** page answers where the spacecraft will be and when things
will happen. Times count **from its current position** (the simulator's `ν`);
they are not calendar dates.

- **Where will it be?** Enter a time and pick the unit. *X, Y, Z* and the angles
  are in the reference frame of the 3D view. The *angle from X* is not a
  geographic longitude: the body's rotation is not considered. *Show in the
  simulator* moves the spacecraft there. *Mark this point on the drawing* draws
  a ring there instead, and it stays that much time ahead of the spacecraft.
- **What happens next?** The next periapsis, apoapsis, node crossings and impact.
  After an impact nothing else is announced.
- **When will it get there?** The next times it crosses an altitude.
- **Table:** the state at equal intervals; *Copy as CSV* takes it to a
  spreadsheet.

They are exact for the two-body model. A real satellite drifts further and
further from them: use them to learn and estimate, not to track or steer one.

## 8. Warnings

- **Would hit the body:** periapsis is below the surface.
- **Periapsis undefined:** the orbit is circular, so `ω` and `ν` are measured
  from an arbitrary origin.
- **Ascending node undefined:** the orbit is equatorial, so `Ω` is arbitrary.

## 9. Examples to try

Around the Earth:

| Case | a (km) | e | What to notice |
|---|---|---|---|
| Low orbit (400 km) | 6778.137 | 0 | About 92.6 min per revolution at 7.67 km/s. |
| Geostationary | 42164.17 | 0 | Period of 23 h 56 min 04 s, one sidereal day. |
| Ellipse | 12000 | 0.3 | Periapsis 8400 km, apoapsis 15600 km. Move ν and watch the speed. |
| Hyperbola | −15000 | 1.6 | Periapsis 9000 km and positive energy: it escapes. |

For a **parabola**, switch to *periapsis*, enter a radius (9000, say) and set
`e = 1`.

## 10. Limits

This is an ideal **two-body** model: no oblateness, atmosphere, radiation
pressure, other bodies or maneuvers. It is for learning and estimating, not for
mission planning. The formulas are in the
[README](../README.md#mathematical-foundations).

## Maneuvers

Add burns one after another. Each says where it happens (this point, periapsis,
apoapsis or a true anomaly) and its `Δv` along the motion, along the orbit
normal and radially outwards. The table shows each resulting orbit and the wait
before each burn; the total `Δv` is compared with your budget. *Undo* and *Redo*
step through your changes.

The *transfer assistant* computes Hohmann or bi-elliptic transfers between
circular orbits in the same plane, and loads the burns for you.

## Challenges and exercises

*Challenges* give a starting orbit, a goal and a `Δv` limit; the program checks
your burns. *Exercises* are questions generated from a number: the same number
gives the same exercise and key on any computer. An answer within 0.5 % counts.

## Learn

The **Learn** page teaches by modules. Each lesson has a derivation that unfolds,
a worked example, a figure with controls and questions; the questions you solve
are remembered. So far there is one lesson, on the rocket equation. A lesson
marked as not reviewed has not been checked by a person. In Portuguese the
lessons are shown in English.

## Step by step, codes and reports

- *Step by step*, on the Calculations page, shows each formula with your numbers
  and units put in.
- *Share…*, on the simulator, gives a one-line **orbit code** to copy and paste,
  and *Export report* writes a Markdown report and an SVG figure next to the
  path shown. *Save drawing (PNG)* saves the orbit as it is on screen.

## Ground track

The **Ground track** page draws the latitude and longitude of the point under
the spacecraft while the body turns (planets and the Moon). There is no map: the
prime meridian is placed under the +X axis now, so read the shape and the shift
between revolutions, not the absolute longitude. An equatorial geostationary
orbit is one point; a low orbit drifts westwards.

*Passes over a point* takes a latitude, an east longitude and a lowest elevation,
and lists when the spacecraft is that far above the horizon there during the time
shown: how long until it rises, how long it lasts and how high it gets. Dates
appear if the Predictions page has one. The body is a sphere, there is no
atmosphere, and the longitude counts from the assumed prime meridian above.

## Advanced physics

Each model is separate, states what it leaves out, and changes none of the
Keplerian results elsewhere.

- **Flattening (J2):** how fast the node and periapsis turn. It explains
  Sun-synchronous and Molniya orbits. It can be added to the ground track and to
  predictions; it is off by default.
- **Atmospheric drag** (Earth only, elliptic orbits): how long until it comes
  down. It uses an average atmosphere: take it as an order of magnitude.
- **Three bodies:** Lagrange points and the motion of a particle in the plane of
  the two large bodies.
- **Between planets:** a transfer with a departure date and duration (1800 to
  2050): excess speeds, C3 and Δv from the parking orbit.

## Languages, look and keyboard

In **Settings**: English, Spanish or Portuguese; light or dark theme;
colour-blind safe colours; and size. Without a mouse: `Tab` and `Shift+Tab` move
between controls; `Ctrl+Page Up` and `Ctrl+Page Down` change page. On the
simulator, with no control focused: `W A S D` move or turn the view, `+` and `−`
zoom, `0` fits, `P` plays, comma and period move the spacecraft. The keys that
stand for dragging are under [Without a mouse](#without-a-mouse).

## Web version

The same application in the browser (it needs WebGL). The page address holds the
orbit: copy it to share it. What uses files on the desktop (export, import,
reports) is not there; the orbit code is.

## Laboratory: real objects

Follow asteroids and comets with JPL's public data. The network is used only
when you ask.

1. **Choose an object.** *List* shows those passing near in the coming months
   (LD = lunar distance). Or search by name or number, pick a date and press
   *Download trajectory*.
2. **Follow:** distance, speed and countdown to the closest point. *Real time*
   follows the clock when the table covers today.
3. **Predicted vs published:** from the instant you choose, OrbitCalc computes
   the two-body orbit and measures how far it drifts from the published path. The
   error starts at zero and grows because the Sun (or Earth), Moon and planets
   are left out.
4. **Round the Sun:** Earth, object and Sun together.

Downloads are kept and work offline. You can also import a
[Horizons](https://ssd.jpl.nasa.gov/horizons/app.html) table: *Vector Table*, CSV
format, centre `500@399` (Earth) or `500@10` (Sun). The web version only imports,
from pasted text.

Times are shown in UTC (clock time) and TDB (JPL's), about 69 s apart. It is an
educational tool: no impact probabilities and no warnings.

In **Predictions**, *Give dates* turns the "in …" times into dates.
