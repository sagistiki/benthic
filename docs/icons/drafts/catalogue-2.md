# Catalogue 2: Design and vector, Colour paint and photo, 3D

Worlds 5, 6 and 9 of the brief. Based on the toolbars, menus and panels of Figma, Illustrator, Affinity Designer, Photoshop, Lightroom and Blender, and checked against Lucide (design, photography, shapes, layout), Phosphor, Material Symbols and SF Symbols for names and coverage.

Counts: world 5 has 78, world 6 has 48, world 9 has 37. Total 163.

Existing icons these worlds lean on, and so do not repeat: `bezier` (curve with handles and nodes), `cursor`, `select` (selection box with handles, so also free transform), `resize` (also the scale tool), `move`, `crop`, `flip-h` and `flip-v` (also mirror and symmetry), `magnet` (snapping), `ruler`, `shapes`, `star` (also the star tool), `layers`, `cube` (also the cube primitive), `eyedropper`, `eraser`, `wand` (magic wand, auto), `colours`, `colour-wheel` (hue), `drop`, `sun` (brightness, sun light), `spotlight` (spot light), `bulb`, `thermometer` (white balance temperature), `image`, `camera`, `keyframe`, `flow` (node editor), `align-top`, `align-bottom`, `distribute`.

Note on alignment: the existing `align-left`, `align-center` and `align-right` are text paragraph rows, while `align-top` and `align-bottom` are object alignment (shapes standing on a line). So the object set for left, right and the two centres needs its own names here (`align-edge-left`, `align-edge-right`, `align-center-h`, `align-center-v`). The existing `distribute` is horizontal (two vertical edges, a shape between).

## 5. Design and vector (78)

| name | reason (when an app shows it) | search words | drawing | pairs with |
|---|---|---|---|---|
| pen-tool | The Pen tool (P) in a vector editor's toolbar | pen, nib, vector, path, draw | a fountain-pen nib pointing down-left, a small hole in its centre | `bezier`, `edit` |
| pen-add | Add Anchor Point tool (+) in Illustrator's pen group | add point, anchor, node, plus | the pen nib, a small plus at its top right | pen-tool |
| pen-remove | Delete Anchor Point tool (−) in the pen group | delete point, remove anchor, node | the pen nib, a small minus at its top right | pen-add |
| node-convert | Convert Anchor Point tool (Shift+C), turns a corner into a curve | convert, anchor, corner to smooth | an upturned caret, its apex a square node | node-corner, node-smooth |
| node-corner | "Sharp" or "Corner" node type button in the node toolbar (Affinity, Figma mirroring: none) | sharp, corner point, cusp | two straight lines meeting at a square node, forming a V | node-smooth |
| node-smooth | "Smooth" node type button, handles kept in one line | smooth point, tangent, curve point | a gentle arc through a square node, a straight handle line across it with round ends | node-corner, node-mirror |
| node-mirror | Figma "Mirror angle and length" handle mode (Affinity "Smart"/symmetric) | symmetric, mirror handles, equal | a square node with two equal handle lines either side and a small mirror tick on each | node-smooth |
| path-join | Join (Ctrl+J): connect two open end points into one path | join, connect, merge points | two curve ends meeting at one filled node, a small link arc below | path-break |
| path-break | Break curve / cut path at the selected node | break, split, cut path, open | a curve with a gap in the middle, two hollow nodes facing each other | path-join, `scissors` |
| path-close | Close curve: turn an open path into a closed shape | close path, closed, loop | a near-circle path whose two ends meet at a node with a small arrow | path-break |
| path-reverse | Reverse path direction (stroke arrows, text on path) | reverse, direction, flip path | an S-curve with an arrowhead at each end pointing opposite ways | path-close |
| path-simplify | Simplify / Smooth path: fewer nodes, same shape | simplify, smooth, reduce nodes | a wavy line with many nodes above, a smooth line with two nodes below | `bezier` |
| path-offset | Offset Path / Contour: an outline drawn at a set distance | offset, contour, inset path, outset | a small rounded square inside a larger one, both outlines, a short arrow between them | stroke-outline |
| stroke-outline | Outline stroke / Expand stroke: turn a stroke into a filled shape | outline stroke, expand, convert stroke | a thick curved stroke drawn as a hollow band, nodes at its two end caps | path-offset |
| stroke-weight | The stroke weight field in a Stroke panel | stroke width, thickness, line weight | three horizontal lines, thin, medium, thick, from top to bottom | brush-size |
| stroke-taper | Width tool / Pressure profile: variable stroke width | width tool, taper, profile, variable width | a horizontal lens shape, thin at both ends and fat in the middle | stroke-weight |
| stroke-dashed | Dashes option in the stroke panel | dash, dotted, dashed line | a horizontal line broken into four dashes, a short slider tick above | stroke-weight |
| stroke-inside | Stroke position: Inside (Figma, Illustrator "Align stroke to inside") | inner stroke, align inside | a rounded square outline, a thick band along the inner side of its edge | stroke-center, stroke-outside |
| stroke-center | Stroke position: Center | centre stroke, align center | a rounded square outline, a thick band straddling the edge | stroke-inside |
| stroke-outside | Stroke position: Outside | outer stroke, align outside | a rounded square outline, a thick band along the outer side of its edge | stroke-inside |
| cap-butt | Line cap: Butt in the stroke panel | butt cap, flat end, line end | a thick bar ending flush at a thin vertical guide line | cap-round, cap-square |
| cap-round | Line cap: Round | round cap, line end | a thick bar ending in a half-circle past the thin guide line | cap-butt |
| cap-square | Line cap: Projecting / Square | projecting cap, square cap | a thick bar ending in a square past the thin guide line | cap-butt |
| join-miter | Corner join: Miter | miter join, sharp join, corner | a thick L-corner with a sharp outer point | join-round, join-bevel |
| join-round | Corner join: Round | round join | a thick L-corner with a rounded outer edge | join-miter |
| join-bevel | Corner join: Bevel | bevel join, cut corner | a thick L-corner with the outer point cut flat | join-miter, bevel |
| boolean-union | Boolean Union / Unite / Add in the toolbar | union, unite, add, combine, pathfinder | two overlapping squares, outer outline only, whole shape filled | boolean-subtract |
| boolean-subtract | Boolean Subtract / Minus Front | subtract, minus front, difference, cut out | back square filled, the overlapping front square drawn dashed and cut away | boolean-union |
| boolean-intersect | Boolean Intersect | intersect, overlap, common | two overlapping square outlines, only their shared region filled | boolean-exclude |
| boolean-exclude | Boolean Exclude / Xor | exclude, xor, difference | two overlapping squares filled, the shared region left empty | boolean-intersect |
| boolean-divide | Divide (Illustrator Pathfinder, Affinity): split into all pieces | divide, split, fragment, pathfinder | two overlapping square outlines, the overlap edges drawn as gaps so three pieces float apart | boolean-union |
| flatten | Flatten (Ctrl+E in Figma): bake a boolean or group into one vector | flatten, merge, expand, bake | two stacked shape outlines above, an arrow down, one single merged outline with nodes below | boolean-union |
| align-edge-left | Align left (objects) in the align bar | align left, objects, left edges | a vertical line on the left, a long and a short bar hanging off it to the right | `align-top`, align-edge-right |
| align-edge-right | Align right (objects) | align right, objects, right edges | a vertical line on the right, a long and a short bar hanging off it to the left | align-edge-left |
| align-center-h | Align horizontal centres | align centre, horizontal centers, middle | a vertical line through the middle of a long and a short bar stacked above each other | align-edge-left |
| align-center-v | Align vertical centres | align middle, vertical centers | a horizontal line through the middle of a tall and a short bar standing side by side | `align-top`, `align-bottom` |
| distribute-v | Distribute vertical spacing | distribute, vertical spacing, space evenly | two horizontal edge lines top and bottom, a wide flat rounded box between them | `distribute` |
| auto-layout-v | Add auto layout / vertical direction (Figma Shift+A) | auto layout, stack, vertical, column | a frame with three stacked bars and a small down arrow at its right | auto-layout-h |
| auto-layout-h | Auto layout horizontal direction | auto layout, row, horizontal | a frame with three bars side by side and a small right arrow below | auto-layout-v |
| auto-layout-wrap | Auto layout wrap | wrap, flow, grid layout | two rows of boxes, a bent arrow from the end of the first row to the start of the second | auto-layout-h |
| gap | Gap between items field in auto layout / stack settings | spacing, gap, gutter, item spacing | two vertical bars with a short double-headed arrow in the space between them | padding |
| padding | Padding field in auto layout | padding, inner space, inset | a dashed inner square inside a solid outer square, small ticks marking the space on each side | gap |
| size-hug | "Hug contents" resizing | hug, fit content, shrink to fit | two inward-pointing arrows either side of a small filled box | size-fill |
| size-fill | "Fill container" resizing | fill, stretch, expand to container | a box touching two outer edge lines, outward arrows inside it | size-hug |
| frame | Frame tool (F, #) / Artboard tool | frame, artboard, board, canvas | an upright hash: two vertical and two horizontal lines crossing near their ends to make a square with overhangs | slice |
| slice | Slice tool for export regions (Figma, Photoshop) | slice, export area, cut | a small knife blade crossing a dashed square from corner to corner | frame |
| component | Create component (Ctrl+Alt+K), main component in layers | component, symbol, master, main | four small diamonds arranged in a diamond | instance |
| instance | Component instance in the layers panel | instance, symbol instance, copy | one larger diamond outline | component |
| component-set | Component set / variants container | variants, component set, states | a diamond inside a dashed rounded square | component |
| group | Group selection (Ctrl+G) | group, combine, bundle | a circle and a square inside a dashed rounded frame | ungroup |
| ungroup | Ungroup (Ctrl+Shift+G) | ungroup, separate, release | a circle and a square apart, the dashed frame broken into two corners | group |
| mask | Use as mask / Clipping mask on shapes | mask, clip, clipping mask | a square outline and a circle overlapping it, only the overlap filled, the circle's outer part dashed | layer-mask |
| constraints | Constraints section (pin to left, right, scale) | constraints, pin, responsive, anchor | a small square centred in a larger one, a short line from each side of the small one to the large one | `pin` |
| corner-radius | Corner radius field | radius, round corners, rounding | one quarter-circle corner, an L whose bend is a large arc, a small dot at the arc's centre | corners-independent |
| corners-independent | Independent corners toggle | individual corners, per-corner radius | four separate rounded corner marks at the four corners of a square, no edges between | corner-radius |
| shape-rectangle | Rectangle tool (R / M) | rectangle, box, shape | a wide rectangle outline with small square handles at two opposite corners | `shapes` |
| shape-ellipse | Ellipse tool (O / L) | ellipse, oval, circle tool | a wide ellipse outline with small square handles at two opposite bounding corners | shape-rectangle |
| shape-triangle | Triangle / polygon tool with 3 sides (Figma default polygon) | triangle, polygon | an upright triangle outline with soft corners | shape-polygon |
| shape-polygon | Polygon tool (Illustrator, Affinity) | polygon, hexagon, sides | an upright hexagon outline, a small dot at one vertex as the sides handle | shape-triangle |
| shape-line | Line tool (L / \) | line, segment, straight line | a diagonal line from bottom-left to top-right with a hollow node at each end | `bezier` |
| shape-builder | Shape Builder tool (Shift+M) | shape builder, merge shapes, combine | two overlapping circle outlines, a small cursor with a plus over the overlap | boolean-union |
| direct-select | Direct Selection tool (A): pick nodes, not objects | direct select, node select, white arrow | a hollow cursor arrow with a small square node at its tip | `cursor` |
| hand | Hand tool (H, hold Space) to pan the canvas | hand, pan, grab, scroll canvas | an open palm with four fingers and a thumb | `move` |
| skew | Skew / Shear (Illustrator, Photoshop transform) | skew, shear, slant | a parallelogram outline with a small arrow along the top edge pointing right | perspective |
| perspective | Perspective transform / Perspective tool | perspective, distort, trapezoid | a trapezoid outline, narrow at the top, square handles at its four corners | skew, view-persp |
| warp | Warp / Envelope distort / Puppet warp | warp, distort, envelope, mesh | a square whose top and bottom edges are waves, one wavy grid line through the middle | liquify |
| reference-point | Reference point picker in the transform panel (9 anchor squares) | origin, anchor, transform origin | a 3 by 3 grid of small dots, the centre dot filled and larger | pivot |
| guides | Show/lock guides, drag a guide from the ruler | guides, guidelines, ruler guides | an L of a short ruler at the top-left, one dashed vertical and one dashed horizontal line crossing the square | `ruler` |
| pixel-grid | Pixel grid / Snap to pixel grid | pixel grid, pixel preview, snap pixel | a 3 by 3 lattice of thin lines, one cell filled | column-grid, `grid` |
| column-grid | Layout grid (columns) on a frame | layout grid, columns, gutters | a rounded frame with three filled vertical columns separated by gaps | pixel-grid |
| dimension | Measure / redlines: distance between two objects | measure, distance, dimension, spacing | a horizontal line with arrowheads at both ends, each end against a short vertical bar | `ruler`, gap |
| crosshair | Precision cursor, snapping point, centre of canvas | crosshair, precise, aim, centre | a circle with four short ticks, one through each side, a small dot in the middle | `target`, cursor-3d |
| arrange-front | Bring to front (Ctrl+Shift+]) | bring to front, arrange, order, top | three stacked squares offset diagonally, the top one filled | arrange-forward, `layers` |
| arrange-forward | Bring forward (Ctrl+]) | bring forward, raise, order | two stacked squares, the front one filled, a small up arrow beside them | arrange-front |
| arrange-backward | Send backward (Ctrl+[) | send backward, lower, order | two stacked squares, the back one filled, a small down arrow beside them | arrange-back |
| arrange-back | Send to back (Ctrl+Shift+[) | send to back, bottom, order | three stacked squares offset diagonally, the bottom one filled | arrange-front |
| shadow-drop | Drop shadow effect in the Effects / Layer FX panel | drop shadow, shadow, effect, elevation | a rounded square outline with a filled copy offset down-right behind it | shadow-inner |
| shadow-inner | Inner shadow effect | inner shadow, inset shadow, effect | a rounded square outline, a filled L-shaped band inside its top and left edges | shadow-drop |

**What world 5 left out, and why**
- Text tools (type tool, text on a path, outline text): world 4.
- Rotate tool: it is the rotate arrow from world 2.
- Scale tool and free transform: `resize` and `select` already show them.
- Star tool and arrow tool: `star` and `arrow-up-right` are the same pictures.
- Snap types (to grid, to point, to pixel): `magnet` plus a variant covers them; `pixel-grid` covers the pixel case.
- Detach instance and unlink: the Slashed variant of `instance` and `link-off` cover them.
- Tidy up, distribute by left/centre/right edges (Illustrator's six), align to artboard or key object, section tool, corner smoothing, chamfered and concave corner types, spiral and arc tools, blend tool, repeat grid, outline view (Ctrl+Y), prototype hotspots: real but used by too few apps, or too close in picture to icons above at 24 units.
- Export, duplicate: world 3. Variables, inspect/dev mode: world 10.

## 6. Colour, paint and photo (48)

| name | reason (when an app shows it) | search words | drawing | pairs with |
|---|---|---|---|---|
| brush | Brush tool (B) in a paint or photo editor | brush, paintbrush, paint | a paintbrush at a 45° slant, a ferrule band, a pointed filled tip at bottom-left | `edit`, smudge |
| paint-bucket | Paint bucket / Fill tool (G) | bucket, fill, flood fill | a tipped bucket with a handle arc, a drop falling from its lip | `drop` |
| airbrush | Airbrush toggle / Spray brush (Photoshop, Affinity, Blender) | airbrush, spray, spray can | a spray can with a nozzle on top and three small dots spraying out to the side | brush |
| smudge | Smudge tool (finger) | smudge, blend, smear, finger | a pointing finger angled down-left, a short wavy smear line under its tip | brush |
| blur | Blur filter / tool, layer blur effect | blur, gaussian, soft, defocus | a filled dot in the middle, a ring of small dots around it, an outer ring of smaller dots | sharpen |
| sharpen | Sharpen tool / Sharpening in Detail panel | sharpen, detail, crisp | a tall pointed triangle outline, its right half filled | blur |
| dodge | Dodge tool: lighten areas | dodge, lighten, exposure brush | a lollipop: a circle outline on a short stick | burn |
| burn | Burn tool: darken areas | burn, darken | a hand pinched into a ring between thumb and finger | dodge |
| clone-stamp | Clone stamp tool (S) | clone, stamp, copy pixels | a rubber stamp: a round knob, a narrow neck, a wide flat base | healing |
| healing | Spot healing / Healing brush (J), Lightroom Heal | heal, spot remove, retouch, bandage | an adhesive bandage at 45°, a dotted pad in its middle | clone-stamp |
| gradient-linear | Linear gradient fill / tool | gradient, linear, fade | a rounded square, filled with four vertical bands fading from solid to empty, left to right | gradient-radial, mask-linear |
| gradient-radial | Radial gradient | radial, circular gradient | a rounded square with a filled centre dot and two concentric rings fading outward | gradient-linear, mask-radial |
| gradient-angular | Angular / conic gradient | angular, conic, sweep, angle | a rounded square with a circle split into wedges of decreasing fill around its centre | gradient-radial |
| gradient-diamond | Diamond gradient | diamond, gradient | a rounded square with a filled small diamond centred in a larger diamond outline | gradient-radial |
| fill-stroke | Fill and stroke swatches (Illustrator, Affinity toolbar) | fill, stroke, swatch, colour | a filled square at top-left behind a thick outlined square at bottom-right | swatches |
| swatches | Swatches panel / colour library | swatches, palette, colour book | three rounded colour chips fanned out from a shared pivot dot at the bottom | palette, `colours` |
| palette | Colour panel / colour picker | palette, paint, artist | a painter's palette: a rounded blob with a thumb hole and three small paint dots | swatches |
| blend-mode | Blend mode menu (Multiply, Screen...) | blend mode, multiply, screen, overlay | two overlapping circle outlines side by side, the lens-shaped overlap filled | `colours`, opacity |
| opacity | Opacity / layer transparency field | opacity, transparency, alpha | a rounded square holding a 3 by 3 checkerboard, alternate cells filled | blend-mode |
| pattern | Pattern fill / pattern overlay | pattern, hatch, texture fill | a rounded square filled with four diagonal hatch lines | gradient-linear |
| contrast | Contrast slider; new adjustment layer (Photoshop's half circle) | contrast, adjustment, tone | a circle, its left half filled | `sun` |
| exposure | Exposure slider (Lightroom, Photoshop, Blender colour management) | exposure, EV, stops | a rounded square split by a diagonal, a plus in the top-left half and a minus in the filled bottom-right half | contrast |
| levels | Levels adjustment | levels, input, black point | a histogram silhouette, three small triangles below it at left, middle and right | curves, histogram |
| curves | Curves / Tone curve | curves, tone curve, rgb curve | a rounded square with faint centre lines and an S-curve from bottom-left to top-right | levels |
| histogram | Histogram panel | histogram, distribution, tones | a filled mountain silhouette on a base line, two peaks | levels, `chart` |
| saturation | Saturation / Vibrance / Hue-Saturation | saturation, vibrance, colour intensity | a water drop, its left half filled | `drop`, `colour-wheel` |
| vignette | Vignette effect / post-crop vignette | vignette, edges, darken corners | a rounded square with a thick filled border whose inner edge is an ellipse | `image` |
| grain | Film grain effect | grain, film, noise, texture | a rounded square scattered with eight small dots of different sizes | denoise |
| denoise | Denoise / Noise reduction | denoise, noise reduction, clean | a rounded square, its left half scattered with dots, its right half clean | grain |
| compare | Before/after compare slider (Lightroom \ and Y) | before after, compare, split | a rounded square split by a vertical line, a round handle with two small arrows on the line | `image` |
| straighten | Straighten / level tool in crop | straighten, level, angle, horizon | a spirit level: a long rounded bar with a small bubble window in the middle | `crop` |
| aspect-ratio | Crop aspect ratio / constrain proportions | aspect ratio, ratio, proportions | a wide rounded rectangle with an inner L-bracket at top-left and another at bottom-right | `crop` |
| panorama | Photo merge: panorama | panorama, wide, stitch | a wide frame whose top and bottom edges bow inward, a mountain line inside | `image` |
| aperture | Lens blur / depth of field / aperture (f-stop) | aperture, iris, lens, f-stop, bokeh | a circle with six blades meeting in a hexagonal opening | `camera`, camera-3d |
| liquify | Liquify filter / persona | liquify, push, swirl, distort | a spiral swirl curling inward from the outside, three turns | warp |
| lasso | Lasso selection tool (L / Q) | lasso, freehand select | a loose closed loop outline, a short tail and a small knot at the bottom | marquee, `select` |
| lasso-polygon | Polygonal lasso | polygonal lasso, straight select | a closed loop made of five straight segments, a small node at each corner | lasso |
| marquee | Rectangular marquee tool (M) | marquee, rectangle select | a dashed rectangle outline | marquee-ellipse, `select` |
| marquee-ellipse | Elliptical marquee tool | ellipse select, round selection | a dashed ellipse outline | marquee |
| select-subject | Select subject / Select sky (Lightroom, Photoshop) | select subject, object select, ai select | a person's head and shoulders inside dashed corner brackets, a small sparkle at top-right | marquee, `sparkles` |
| layer-mask | Add layer mask / masking panel | layer mask, mask, hide | a filled rounded square with a circular hole in its centre | mask |
| mask-linear | Linear gradient mask (Lightroom, Capture One) | linear mask, graduated filter | three parallel horizontal lines, a small round pin on the middle one | gradient-linear |
| mask-radial | Radial gradient mask | radial mask, radial filter | a dashed ellipse around a solid smaller ellipse, a small round pin at the centre | gradient-radial |
| layer-add | Create new layer | new layer, add layer | two stacked flat diamonds (the `layers` style), a small plus at top-right | `layers` |
| layer-merge | Merge down / merge visible | merge, combine layers, flatten | two flat diamonds above, a short arrow down, one flat diamond below | layer-add |
| brush-size | Brush size control in the options bar | brush size, diameter, tip | three filled circles of growing size in a row | brush-hardness, stroke-weight |
| brush-hardness | Brush hardness / softness | hardness, soft edge, feather | a solid circle at left, a circle with a soft dotted edge at right | brush-size |
| pen-pressure | Tablet pressure controls size / opacity | pressure, tablet, stylus | a stylus pen at 45°, two small arcs under its tip | brush, `edit` |

**What world 6 left out, and why**
- Brightness, temperature and hue: `sun`, `thermometer` and `colour-wheel` already show them.
- Magic wand and auto-enhance: `wand`. Generative fill: `sparkles`.
- Adjustment layer: Photoshop's own icon is the half circle that `contrast` draws; one icon serves both.
- Black and white, invert, posterize, threshold, colour balance, gradient map, HDR, dehaze, clarity, red-eye, sponge, mixer brush, patch tool, colour sampler: real but rare as standalone icons, or the drawing would collide with contrast, saturation or opacity at 24 units.
- Layer styles "fx" and the film strip: world 7 owns them. Photo stacks, library, export: world 3. Pick/reject flags: `flag` with the Slashed variant.
- World 6 is at 48, slightly under 50: past this point every candidate was a near-copy picture or a single-app feature.

## 9. 3D (37)

| name | reason (when an app shows it) | search words | drawing | pairs with |
|---|---|---|---|---|
| sphere | Add > UV Sphere in a 3D app's add menu | sphere, ball, primitive | a circle with an equator ellipse, its back half dashed | `cube`, cylinder |
| cylinder | Add > Cylinder | cylinder, tube, primitive | two ellipses joined by vertical sides, the back half of the bottom ellipse dashed | sphere, cone |
| cone | Add > Cone | cone, primitive | a point at the top, two sides down to an ellipse, its back half dashed | cylinder |
| torus | Add > Torus | torus, donut, ring, primitive | a wide flat ellipse with a smaller flat ellipse hole inside | sphere |
| plane | Add > Plane | plane, quad, ground, primitive | a flat parallelogram seen in perspective, a small dot in its centre | `cube` |
| mesh | Mesh object / object data tab | mesh, polygon, geometry, triangles | a triangle split into four smaller triangles, a dot at each vertex | mesh-vertex |
| mesh-vertex | Vertex select mode (1 in edit mode) | vertex, point, select mode | a cube outline with one front corner a large filled dot | mesh-edge, mesh-face |
| mesh-edge | Edge select mode (2) | edge, select mode | a cube outline with one front edge drawn thick | mesh-vertex |
| mesh-face | Face select mode (3) | face, polygon, select mode | a cube outline with its front face filled | mesh-vertex |
| extrude | Extrude (E) | extrude, pull, push out | a flat square at the bottom, a raised square above it joined by short sides, an up arrow on top | inset |
| inset | Inset faces (I) | inset, inner face | a square with a smaller square inside, four short diagonal lines joining their corners | extrude |
| bevel | Bevel (Ctrl+B) / bevel modifier | bevel, chamfer, round edge | a cube outline with its top front edge cut into a narrow chamfer strip | join-bevel, corner-radius |
| loop-cut | Loop cut (Ctrl+R) | loop cut, edge loop, ring | a cube outline with one loop drawn around its middle, dashed at the back | knife |
| knife | Knife tool (K) in Blender, knife in Illustrator and Affinity | knife, cut, slice | a straight blade with a handle, pointing down-left | `scissors`, loop-cut |
| subdivision | Subdivision surface modifier (Ctrl+1) | subdivide, subsurf, smooth | a square cage outline with a rounded blob drawn inside, touching each edge midpoint | mesh |
| array | Array modifier / duplicate in a row | array, repeat, instances | three cubes in a row, each a little smaller and further back | `copy` |
| bone | Armature / bone (rigging) | bone, armature, rig, skeleton | a long thin diamond with a small circle at each end (Blender octahedral bone) | move-3d |
| move-3d | Move tool / translate gizmo (G, W) | move, translate, gizmo, axes | three arrows from one origin dot: up, down-left and down-right | `move`, rotate-3d |
| rotate-3d | Rotate tool / rotate gizmo (R, E) | rotate, gizmo, orbit axes | three interlocking ring ellipses around a centre dot | move-3d |
| scale-3d | Scale tool / scale gizmo (S, R) | scale, gizmo | three lines from one origin dot ending in small squares: up, down-left and down-right | move-3d, `resize` |
| pivot | Pivot point / transform origin menu | pivot, origin, median point | a small filled dot ringed by a circle, two small hollow dots joined to it by thin lines | reference-point |
| cursor-3d | 3D cursor (Shift+right-click) | 3d cursor, place point | a dashed ring with four short crosshair lines stopping at the ring | crosshair |
| orbit | Orbit the view (middle mouse drag) | orbit, rotate view, tumble | a sphere outline with an arrowed arc sweeping around it | rotate-3d |
| view-persp | Perspective view toggle (numpad 5) | perspective view, projection | a floor grid whose lines converge toward a point at the top | view-ortho |
| view-ortho | Orthographic view toggle (numpad 5) | orthographic, ortho, parallel projection | a floor grid as a parallelogram with parallel lines | view-persp |
| frame-selected | Frame selected (numpad . / F) | frame selected, focus, zoom to | a small cube inside four corner brackets | `expand`, `zoom-in` |
| x-ray | X-ray / see-through (Alt+Z) | x-ray, transparent, see-through | two overlapping squares, the front one dashed so the back one shows through | `eye` |
| shading-wireframe | Viewport shading: Wireframe | wireframe, wire, shading | a cube with all twelve edges drawn, the hidden ones too | shading-solid |
| shading-solid | Viewport shading: Solid | solid, shading, flat | a circle, a crescent along its lower-right edge filled | shading-rendered |
| shading-rendered | Viewport shading: Rendered | rendered, shaded, preview | a filled circle with a small round highlight cut out at top-left | material |
| material | Material tab / Material preview shading | material, shader, surface | a circle whose lower half is a 2 by 3 checker | shading-rendered |
| uv-unwrap | UV unwrap / UV editor | uv, unwrap, texture map | the unfolded net of a cube: a cross of six small squares | material |
| light-point | Add > Light > Point | point light, omni, lamp | a small filled dot with eight short rays set well apart from it | `bulb`, `sun`, `spotlight` |
| light-area | Add > Light > Area | area light, softbox, rect light | a small flat square at the top, four parallel rays pointing down from it | light-point |
| camera-3d | Camera object / set active camera | scene camera, camera object, view | a square-on frustum: a small square at left, lines opening to a larger square at right, a small triangle on top | `camera` |
| sculpt | Sculpt mode / sculpt brushes | sculpt, clay, draw sculpt | a surface line with a smooth bump in its middle, a brush circle above the bump | brush |
| proportional-edit | Proportional editing (O) / soft selection | proportional, falloff, soft select | a dot at the top of a bell-shaped falloff curve, a circle around it | sculpt |

**What world 9 left out, and why**
- Cube primitive: `cube`. Mirror modifier and symmetry: `flip-h`. Boolean modifier: `boolean-union` from world 5. Sun and spot lights: `sun` and `spotlight`. Node editor: `flow`. Keyframes: `keyframe`. Particles: `sparkles`.
- Modifier wrench: whichever world adds `wrench` (likely 10).
- Render (F12) and render queue: world 7 owns render.
- 3D printer, VR headset: world 13.
- View front/top/side (numpad 1/3/7) would be near-copies of `mesh-face`; shade smooth/flat, remesh, decimate, lattice, solidify, ico sphere, monkey, capsule, metaball, normals, weight and vertex paint, walk/fly navigation, light probes: Blender-only or too close in picture to icons above.
- World 9 is at 37, about 5% over 35: the mesh select modes, the three gizmos and the four shading modes are each a complete set that would look broken with one missing.

## Borderline

Kept here, but another world could claim them; the merge should keep one.

- `hand` (world 5) — pan; world 1 or 2 may add it, world 11 may want a waving hand (different picture).
- `crosshair` (world 5) — world 2 or 1 may add it.
- `gap`, `padding` (world 5) — world 4 has letter and line spacing, world 1 panel layouts; different pictures, check names.
- `frame` (world 5) — world 1 may use "frame" for window chrome; the drawing here is the upright hash.
- `group`, `ungroup` (world 5) — world 1 or 11 may propose a group of users (`users` exists).
- `slice` (world 5) — world 7 may want slice/razor; the razor is a different picture.
- `perspective` (world 5) and `view-persp` (world 9) — different pictures (trapezoid with handles vs converging floor grid); keep both.
- `lasso`, `marquee` (world 6) — selection tools used across worlds 5, 6 and 9.
- `layer-add`, `layer-merge`, `layer-mask` (world 6) — world 5 apps use them too; kept in 6 with Photoshop's layer panel.
- `contrast` (world 6) — world 1 may want a half-circle for the light/dark theme toggle; same picture.
- `blur`, `vignette`, `grain` (world 6) — world 7 may list video effects; keep here.
- `histogram` (world 6) — world 12 may have a histogram chart type; same idea.
- `compare` (world 6) — world 1 may have split view (two panes, no handle); different picture.
- `aperture` (world 6) — world 13 or 20 may add it for camera settings.
- `knife` (world 9) — also world 5 (Illustrator, Affinity knife).
- `camera-3d` (world 9) — world 7 may want a scene or cinema camera.
- `shadow-drop`, `shadow-inner` (world 5) — world 6 could claim effects; kept with Figma's Effects panel.
