# The icon catalogue

New icons to draw: **758** (with the 256: 1014). Merged 8.12 from four drafts and a second pass (the home worlds deeper, and worlds 21 and 22 Sagi added); the order is the order of drawing. Each icon: its name, when an app shows it, search words, the drawing in words, and what it pairs with.

Merge rulings: one icon each for `contrast` (photo; the theme choice is `sun-moon`), `cast` and `eject` (devices), `regex` (text, with the find toggles), `captions` (playback), `frame-next/prev` (video), `sort-az/za`, `gauge`, `percent` (data), `hard-drive` (devices), `puzzle` (code), `minimap` (interface). Renamed so no name means two things: `time-stretch` (audio warp), `mix-bus` (audio bus), `airplane` (transport). Left out because an existing icon draws them: `fog` (`haze`), `snowflake` (`snow`), `locate` (`crosshair`).
 Names follow the kit's spelling: `colour`.

## 5. Design and vector (103)

| name | when an app shows it | search words | drawing | pairs with |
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
| align-left | Align left (objects) in the align bar | align left, objects, left edges | a vertical line on the left, a long and a short bar hanging off it to the right | `align-top`, align-right |
| align-right | Align right (objects) | align right, objects, right edges | a vertical line on the right, a long and a short bar hanging off it to the left | align-left |
| align-center-h | Align horizontal centres | align centre, horizontal centers, middle | a vertical line through the middle of a long and a short bar stacked above each other | align-left |
| align-center-v | Align vertical centres | align middle, vertical centers | a horizontal line through the middle of a tall and a short bar standing side by side | `align-top`, `align-bottom` |
| distribute-v | Distribute vertical spacing | distribute, vertical spacing, space evenly | two horizontal edge lines top and bottom, a wide flat rounded box between them | `distribute-h` |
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
| prototype | The Prototype tab in a design tool's right panel, and the connection noodle drawn between two frames | prototype, connection, noodle, link frames, interaction | two rounded squares side by side, a curved arrow arching over the gap from the top of the left one to the top of the right one | flow-start, smart-animate, present |
| flow-start | Flow starting point marker on a frame (Figma "Add starting point"), and the flows list in prototype mode | flow, starting point, start, entry | a circle holding a small solid play triangle at the left, a short straight line from it into a rounded square at the right | prototype |
| smart-animate | Animation type "Smart animate" in the interaction details (Keynote's Magic Move) | smart animate, magic move, morph, tween | a small dashed rounded square at bottom-left, a larger solid rounded square at top-right, a curved arrow from the small one to the large one | prototype, ease-in-out |
| overlay-open | Action "Open overlay" in the prototype interaction menu, and overlay settings | overlay, modal, popup, open overlay | a large rounded frame whose inside is hatched with diagonal lines, a smaller clear rounded frame centred over it | prototype |
| scroll-overflow | Overflow scrolling setting of a frame in prototype mode (vertical, horizontal, both) | scroll, overflow, scrolling content | a tall narrow frame, a dashed sheet carrying on below its bottom edge, a small down arrow inside the frame | prototype |
| token | Apply variable / design token: the binding button beside a fill, radius or spacing field in the inspector | variable, token, design token, bind | a pair of curly braces with a filled circle between them | `braces`, style |
| style | Apply style (the four-dot button beside a fill, text or effect property), Styles section of the panel | style, shared style, text style, colour style | four small circles in a 2 by 2 grid, the top-left one filled | token |
| instance-detach | Detach instance (Ctrl+Alt+B): break an instance off its main component | detach, unlink, break instance | the instance diamond cut down its middle, the two halves pulled a little apart | instance, component |
| instance-swap | Swap instance menu in the inspector of a selected instance | swap, replace component, instance swap | the instance diamond, two small arrows chasing in a circle around it | instance |
| angle | Rotation field in the transform section of the inspector | rotation, angle, degrees | two lines from a point at bottom-left, one flat and one rising at 45°, a small arc between them | rotate-cw |
| row-grid | Layout grid of type Rows on a frame | layout grid, rows, baseline grid | a rounded frame with three filled horizontal bands separated by gaps | column-grid |
| size-fixed | "Fixed width / height" in the resizing menu of auto layout | fixed, fixed size, set width | a rounded box with a straight line under it, short upright ticks at both ends of the line, no arrowheads | size-hug, size-fill |
| auto-layout-grid | Auto layout direction "Grid" (Figma's grid layout, CSS grid in web builders) | grid layout, auto layout grid, rows and columns | a frame holding a 2 by 2 grid of boxes, a small right arrow below it and a small down arrow at its right | auto-layout-h, auto-layout-v, auto-layout-wrap |
| absolute-position | "Ignore auto layout" / absolute position toggle on a child of an auto-layout frame | absolute, ignore layout, float, position | a frame with three stacked bars on its left, a small filled square overlapping its top-right corner | auto-layout-v |
| tidy-up | Tidy up (Ctrl+Alt+T): snap a loose selection into an even grid | tidy up, arrange grid, clean up spacing | four small rounded squares in a 2 by 2 grid, the top-right one tilted and offset, a short arrow pulling it into line | `distribute-h`, distribute-v |
| shape-star | Star tool in the shape tools menu (Figma, Illustrator, Affinity) | star tool, star shape, points | a five-point star outline with soft corners, a small square handle at its top point and one at an inner corner | shape-polygon, `star` |
| shape-arrow | Arrow tool (Shift+L) in the shape tools menu | arrow tool, connector, line arrow | a diagonal line from bottom-left to top-right ending in a filled triangular head, a small square handle at its start | shape-line |
| pen-curvature | Curvature pen / Curvature tool in the pen group (Illustrator, Photoshop) | curvature, smooth pen, curve tool | the pen nib, a small smooth arc over its top right | pen-tool, pen-add, pen-remove |
| isolate | Isolation mode (Illustrator, Affinity) on a group, and local view in a 3D app | isolate, isolation mode, focus, local view | a small filled square in the centre inside a dashed circle, three small hollow shapes outside the circle | frame-selected |
| section | Section tool (Shift+S) in the frame tool menu, sections in the layers list | section, area, group frames | a dashed rounded frame holding a small solid frame, a short label line above the dashed frame's top-left | frame |
| select-same | Select matching layers, Select → Same → Fill colour | select same, select matching, similar | two small circles, each inside its own dashed corner brackets, and a small square with no brackets | `select` |
| blend-steps | Blend tool (W) / Object → Blend → Make (Illustrator, Affinity) | blend, steps, interpolate shapes | a small filled circle at bottom-left and a small filled square at top-right, two outlined in-between shapes on the diagonal between them | smart-animate |
| blur-background | Effect type "Background blur" in the effects list (frosted glass) | background blur, frosted, glass, backdrop | a rounded square in front of three horizontal lines; inside the square the lines turn dotted | blur, shadow-drop, shadow-inner |
| rasterize | Rasterize layer / Rasterize selection: turn vectors into pixels | rasterize, flatten to pixels, bitmap | a smooth curve with two square nodes at the top, a short arrow down, a stair-stepped line at the bottom | image-trace |
| image-trace | Image Trace / Vectorize: turn a bitmap into paths | trace, vectorize, auto trace | a small picture frame with a sun dot, its mountain drawn as a bezier curve with two square nodes | rasterize, `image` |

## 6. Colour, paint and photo (64)

| name | when an app shows it | search words | drawing | pairs with |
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
| exposure | Exposure slider (Lightroom, Photoshop, Blender colour management) | exposure, ev, stops | a rounded square split by a diagonal, a plus in the top-left half and a minus in the filled bottom-right half | contrast |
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
| liquify | Liquify filter / persona | liquify, push, forward warp, distort | forward warp: a brush ring with a chevron pushing three lines to the right where it passes | warp |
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
| white-balance | White balance menu and its picker in the Basic / Light panel (Lightroom, Camera Raw, Capture One) | white balance, wb, temperature, tint | a rounded square holding the letters WB | exposure, `thermometer` |
| colour-grade | Colour grading wheels: shadows, midtones, highlights (Lightroom Color Grading, Resolve primaries) | colour grading, wheels, split toning, lift gamma gain | three small circles in a row, each with a dot set off its centre in a different direction | `colour-wheel`, saturation |
| invert | Invert adjustment (Ctrl+I), invert mask | invert, negative, reverse colours | a circle, its left half filled with a small hollow circle inside it, its right half empty with a small filled circle inside it | contrast |
| quick-select | Quick Selection tool (W) in Photoshop's selection group | quick select, brush select, paint selection | a round brush tip with a dashed circle around it, a short dashed trail behind it | lasso, select-subject |
| lasso-magnetic | Magnetic Lasso, third tool in the lasso group | magnetic lasso, edge snap | the lasso loop with a small horseshoe magnet at the end of its tail | lasso, lasso-polygon, `magnet` |
| refine-edge | Select and Mask / Refine edge button in the selection options bar | refine edge, select and mask, smooth edge, edge | a circle whose left half is jagged pixel steps and right half a smooth arc | layer-mask |
| sponge | Sponge tool (saturate / desaturate) in the dodge group | sponge, saturate, desaturate | a rounded block seen at a slant, four small holes on its face | dodge, burn |
| patch-tool | Patch tool in the healing group: drag a selection onto a clean area | patch, repair area, content aware move | a dashed blob at left, an arrow to a solid copy of the blob at right | healing, clone-stamp |
| generative-fill | Generative Fill / Generative Remove in the contextual task bar (Photoshop, Lightroom) | generative fill, ai fill, remove, content aware | a dashed rectangle with a sparkle inside it | select-subject, `sparkles` |
| red-eye | Red eye correction tool in Lightroom's tool strip and Photoshop's healing group | red eye, pet eye, eye fix | an eye shape with a small crosshair over its pupil | healing, `eye` |
| preset | Presets panel (Lightroom), Styles (Capture One), filter presets in a photo app | preset, look, filter, style | a small picture frame with a mountain line, a slider track under it with its knob near the right | `sliders` |
| lut | Colour lookup / LUT picker (Photoshop Color Lookup, Resolve LUT browser) | lut, look up table, cube, look | a cube whose front face is split into a 2 by 2 grid, one cell filled | colour-grade, material |
| clipping | Show highlight and shadow clipping (J) on a histogram | clipping, clipped highlights, blown out, crushed | a rounded square with a small filled triangle in its top-left corner and another in its top-right corner | histogram |
| smart-object | Convert to Smart Object; the badge on a layer thumbnail | smart object, linked, embedded, non destructive | a rounded square with a small page (folded corner) in its lower-right corner | layer-add |
| gradient-reflected | Reflected gradient type (Photoshop's five gradient types) | reflected gradient, mirror gradient | a rounded square, solid at a vertical centre band, fading in bands to empty at the left and right edges | gradient-linear, gradient-diamond |
| symmetry | Paint symmetry in the brush options bar (Photoshop, Affinity), sculpt mirror in Blender | symmetry, mirror paint, mirror x | a vertical dashed axis, the same curved stroke on each side of it, mirrored | `flip-h`, mirror-3d |

## 1. Interface and window (36)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| sidebar-right | Shows or hides the inspector or properties panel on the right of an editor's window | inspector, properties, panel, right | A rounded frame with a vertical line near its right edge, which makes a strip on the right | sidebar |
| sidebar-collapse | The button at the top of a navigator sidebar that folds it away | hide sidebar, close panel, fold | A rounded frame with its left strip, and a small chevron pointing left in the open area | sidebar-expand, sidebar |
| sidebar-expand | Brings a folded sidebar back | show sidebar, open panel, unfold | Like sidebar-collapse, with the chevron pointing right | sidebar-collapse |
| sidebars | Hides or shows all side panels at once, like Tab in Photoshop or the clean canvas view in Figma | panels, hide UI, both sides | A rounded frame with a strip on the left and a strip on the right | sidebar, sidebar-right |
| panel-bottom | Shows or hides the bottom dock (timeline, console, mixer) | dock, console, bottom panel, status | A rounded frame with a horizontal line near its bottom, which makes a strip along the bottom | panel-top |
| panel-top | Shows or hides the top toolbar or ribbon strip | toolbar, header, ribbon | A rounded frame with a horizontal line near its top | panel-bottom |
| panel-float | Pops a docked panel out into its own floating window (Blender, DaVinci and VS Code all offer this) | undock, detach, float, pop out | A rounded frame, and a smaller frame raised off its upper-right corner and offset from it | panel-bottom, external |
| columns-2 | Splits the editor side by side, or opens a two-up compare view | split right, side by side, two panes | A rounded frame with one vertical line down the middle | rows-2, columns-3 |
| columns-3 | A three-pane layout, or the column view in a file browser | column view, three panes | A rounded frame with two vertical lines that make three equal columns | columns-2 |
| rows-2 | Splits the editor top and bottom | split down, stacked, two rows | A rounded frame with one horizontal line across the middle | columns-2 |
| dashboard | The home or overview screen made of tiles of different sizes | overview, tiles, widgets, home | Four rounded tiles: tall top-left, short bottom-left, short top-right, tall bottom-right | grid |
| workspace | The workspace switcher (Edit, Colour, Audio) in a video editor's title bar | layout, workspace, arrangement, preset | A rounded frame divided into a header band, a left column and a bottom band around an empty middle | sidebar, panel-bottom |
| grid-dense | The small-thumbnails end of a thumbnail-size slider in an asset browser, or a 3×3 grid view | thumbnails small, dense grid, 3x3 | Nine small rounded squares in a 3×3 block | grid |
| gallery | The filmstrip view in a photo editor: one large image over a row of thumbnails | filmstrip, loupe, carousel, preview | A large rounded rectangle above a row of three small squares | grid, list |
| list-tree | The outliner or scene-hierarchy tab, or a nested layers list | outliner, hierarchy, tree, nested | A line at the top, and an elbow line from its start down to two shorter, indented lines | list, layers |
| window | The Window menu, or "Show in a new window" | app window, window menu | A rounded frame with a band across the top that holds three small dots on its left | window-plus |
| window-plus | File → New Window | new window, open window | The window drawing with a plus in its empty area | window, folder-plus |
| window-maximize | The maximise button on a custom title bar (borderless egui window on Windows or Linux) | maximize, zoom window, title bar | A single rounded square with a thicker band along its top edge | window-restore, minus, close |
| window-restore | The restore-down button on the same custom title bar, shown while the window is maximised | restore, unmaximize, title bar | Two offset rounded squares, each with a top band. The front one hides the corner of the back one, and the bands set it apart from `copy` | window-maximize |
| tabs | The tab bar, or "Show all tabs" | tab bar, documents, tabbed | A window whose top band is split into tabs; the first, open tab has no line under it | window |
| more-vertical | The overflow menu at the end of a list row or panel header, where a vertical kebab fits better than `more` | kebab, overflow, options, ellipsis vertical | Three dots in a vertical column | more |
| grip-horizontal | The drag handle on a horizontal sheet, bottom panel or row whose grip runs sideways | drag handle, reorder, horizontal | Two rows of three dots | grip |
| resize-corner | The resize grip in the bottom-right corner of a floating panel or window | resize handle, corner, drag size | Three short diagonal lines in the bottom-right corner, each one shorter than the one before | resize |
| toggle-left | A switch in its off state, used as the icon for a boolean setting in a menu or command list | switch, off, boolean | A rounded pill outline with a round knob at its left end | toggle-right |
| toggle-right | The same switch in its on state | switch, on, enabled | A filled pill with a round knob cut out of its right end | toggle-left |
| apps | The app or tool launcher, or "All plugins" | launcher, waffle, all apps | Nine dots in a 3×3 grid | grid-dense, grid |
| minimap | Toggles the navigator or minimap overlay in a code editor, node editor or Photoshop's Navigator | navigator, overview, minimap | A rounded frame with a small filled rectangle in its bottom-right corner, and inside that rectangle a smaller outlined rectangle | zoom-fit |
| zoom-fit | View → Fit to Window (Cmd+0) on a canvas, timeline or image | fit screen, zoom to fit, fit all | The four corner brackets of `expand`, with a small rounded rectangle inside them | zoom-in, zoom-out, expand |
| zoom-actual | View → Actual Size, 100 % or 1:1 pixels | 100%, actual pixels, 1:1 | A rounded frame with "1:1" inside | zoom-fit |
| zoom-selection | Zooms to the selection, or frames the selected object (Shift+2 in Figma, Numpad . in Blender) | frame selected, zoom to selection | A magnifier lens with four small selection corners inside it | zoom-in, select |
| drop-zone | The empty import panel that says "Drop files here" | drag and drop, drop files, import area | A dashed rounded rectangle with an arrow coming down into it from above | upload, file-import |
| paste | Edit → Paste, or "Paste in Place" in a vector editor | paste, clipboard | A clipboard with a small sheet in front of its lower-right half | clipboard, copy |
| present | Present or Play prototype in design tools, slide and storyboard apps | present, presentation, projector, play | A wide rectangle screen on a short centre stand with two splayed legs, and a small play triangle on the screen | play |
| option | The ⌥ glyph in menu shortcuts and the command palette | alt, option key, modifier | The ⌥ shape: a line falls from the top left to the bottom right, a short line runs across the top right | command, shift |
| shift | The ⇧ glyph in menu shortcuts | shift key, modifier | An outlined upward arrow with a wide head and a square stem | command, option |
| backspace | The ⌫ glyph in shortcuts, and the delete key on an on-screen number pad | delete key, erase left | A pentagon pointing left (a tag shape) with a small x inside | command |

## 2. Arrows and navigation (34)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| arrow-up-right | Opens or jumps to a linked item inside the app, or shows that a value went up | diagonal, northeast, go to | A diagonal line from the bottom left to the top right, with an open corner head at the top right | arrow-right, external |
| arrow-up-left | The diagonal family, for corner-anchored moves and "back to parent" corner links | diagonal, northwest | The same line from the bottom right to the top left, with its head at the top left | arrow-up-right |
| arrow-down-right | Shows that a value went down, or places an item into the corner | diagonal, southeast | The line from the top left to the bottom right, with its head at the bottom right | arrow-up-right |
| arrow-down-left | The diagonal family, for corner moves | diagonal, southwest | The line from the top right to the bottom left, with its head at the bottom left | arrow-up-right |
| arrow-left-right | The width field in a transform panel, or horizontal stretch | width, horizontal, both ways | One horizontal line with a head at each end | arrow-up-down, swap |
| arrow-up-down | The height field in a transform panel, or vertical stretch | height, vertical, both ways | One vertical line with a head at each end | arrow-left-right, sort |
| arrow-up-to-line | Scroll to top, or move a layer or track to the top of its stack | to top, first, top | An upward arrow under a horizontal bar | arrow-down-to-line |
| arrow-down-to-line | Scroll to end, or move a layer or track to the bottom of its stack | to bottom, last, end | A downward arrow over a horizontal bar | arrow-up-to-line |
| arrow-left-to-line | Go to the start of a line or row (Home), or snap to the left edge | to start, home, beginning | A leftward arrow that ends at a vertical bar on the left | arrow-right-to-line |
| arrow-right-to-line | The Tab key glyph ⇥ in shortcut hints, or go to the end (End) | tab key, to end | A rightward arrow that ends at a vertical bar on the right | arrow-left-to-line |
| chevrons-left | The « at the start of a pager, or collapse a panel to the left | double chevron, first, rewind | Two chevrons pointing left, side by side | chevrons-right, chevron-left |
| chevrons-right | The » overflow button at the end of a toolbar too narrow for all its tools | overflow, more tools, double chevron | Two chevrons pointing right, side by side | chevrons-left |
| chevrons-up | Collapses a section upward, or "Move to top" in a priority list | double up, raise | Two chevrons pointing up, one above the other | chevrons-down |
| chevrons-down | "Show more" below a cut-off list, or expands a section downward | double down, show more | Two chevrons pointing down, one above the other | chevrons-up |
| chevrons-horizontal | The ‹ › ends of a draggable number field (Blender's value fields), or horizontal scrub | scrub, stepper, horizontal | A chevron pointing left and one pointing right, back to back with a gap | chevrons-vertical |
| chevrons-vertical-in | Collapse all groups in a layers or outliner panel | collapse all, fold, inward | Two chevrons pointing toward each other: one pointing down above, one pointing up below | chevrons-vertical |
| chevron-first | Go to the first page in a long asset list or multipage viewer | first page, start | A chevron pointing left with a vertical bar to its left | chevron-last, chevron-left |
| chevron-last | Go to the last page | last page, end | A chevron pointing right with a vertical bar to its right | chevron-first |
| caret-right | The disclosure triangle of a closed row in an outliner or tree | disclosure, expand row, triangle | A small solid triangle pointing right | caret-down |
| caret-down | The disclosure triangle of an open row, or the dropdown caret on a picker button | disclosure open, dropdown | A small solid triangle pointing down | caret-right, caret-up |
| caret-up | The sort-ascending marker in a table header, or a stepper up | sort indicator, increase | A small solid triangle pointing up | caret-down, sort-up |
| caret-left | The disclosure triangle in right-to-left layouts, or a stepper back | disclosure rtl, decrease | A small solid triangle pointing left | caret-right |
| corner-down-left | The Return ⏎ glyph in shortcut hints, or "insert line break" | return, enter, newline | A line that runs down, then turns left into an arrowhead | corner-down-right |
| corner-down-right | Marks a child row ("nested under") in an outliner, or "move into group" | child, nested, sub-item | A line that runs down, then turns right into an arrowhead | corner-down-left |
| corner-left-up | Go up to the enclosing folder or parent level (Cmd+↑) | parent, up a level, enclosing | A line that runs left, then turns up into an arrowhead | folder-up |
| rotate-cw | Image → Rotate 90° clockwise in a photo editor or viewer | rotate right, 90, clockwise | A rounded square whose own outline turns: its top edge runs into a head pointing clockwise, with gaps on the top and the left | rotate-ccw, flip-h |
| rotate-ccw | Rotate 90° counter-clockwise | rotate left, 90, counter-clockwise | The same drawing mirrored, the head pointing counter-clockwise | rotate-cw |
| rotate | The free-rotate tool or the rotation field in a transform panel | rotate tool, angle, spin | The rotate cursor: a quarter arc with a head at each end, turning round a pivot dot at the lower left | rotate-cw, move, resize |
| fit-width | Fit to width in a timeline, or fit page width in a viewer | fit width, stretch horizontal | Two arrows pointing out from the centre to short vertical bars at the left and right | fit-height, zoom-fit |
| fit-height | Fit to height in a waveform, track or page view | fit height, stretch vertical | Two arrows pointing out from the centre to short horizontal bars at the top and bottom | fit-width |
| shrink | Restore a maximised pane back to its slot, or scale down | minimize, reduce, inward | Two short diagonal arrows that point in toward the centre from opposite corners | resize, collapse |
| arrows-merge | Merge layers, merge cells, merge down | merge, join, combine | Two arrows from the top left and top right that meet and continue down as one | arrows-split |
| arrows-split | Split a cell or group into parts | split, fork, divide | One arrow up from the bottom that branches into two at the top left and top right | arrows-merge |
| undo-all | File → Revert to Saved, or reset a panel to its defaults | reset, revert, restore defaults | The kit's `undo` arrow, its head stopped against a vertical bar on the left | undo, history |

## 3. Files and documents (34)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| save | File → Save, and the save button in every editor's toolbar | save, floppy, disk | A floppy disk: a rounded square with its top-right corner cut, a shutter rectangle at the top and a label rectangle at the bottom | save-all, save-as |
| save-all | File → Save All when several documents are open | save all, floppies | Two floppy disks offset, the front one hiding part of the back one | save |
| save-as | File → Save As… or Save a Copy | save as, save copy, new name | The floppy disk with a small pencil across its bottom-right corner | save, rename |
| files | Several files selected, or batch actions on files | multiple, documents, batch | Two pages with folded corners, offset like `copy` | file, copy |
| duplicate | Edit → Duplicate (Cmd+D) on a layer, clip, file or node | duplicate, clone, copy plus | Two overlapping rounded squares like `copy`, with a small plus in the front one | copy |
| rename | Rename a file, layer or track | rename, edit name, label | A wide rounded text field with an I-beam cursor standing inside it near the right | edit, text-cursor |
| file-image | An image asset in a file browser, or Import Image | picture file, png, jpg | A page with a folded corner, holding a small mountain and sun | image, file |
| file-video | A video clip in a media pool or project bin | movie file, clip, mp4 | A page with a folded corner, holding a small play triangle | video, file |
| file-audio | An audio file in a sample browser or bin | sound file, wav, sample | A page with a folded corner, holding a short waveform of three bars | music, waveform |
| file-code | A script or source file in a project tree | source, script, code file | A page with a folded corner, holding `< >` brackets | code, braces |
| file-archive | A .zip in a browser, or "Export as archive" | zip, compressed, bundle | A page with a folded corner, and a label band across its lower half with "ZIP" in large capitals | archive |
| file-pdf | Export as PDF, or a PDF asset in a list | pdf, export pdf, print file | A page with a folded corner, and a label band the full width of the icon across its lower half with "PDF" in large capitals | file-text |
| file-font | A font file in a font manager, or the missing-fonts dialog | font file, ttf, otf | A page with a folded corner, holding a capital "A" | font |
| file-3d | A 3D model asset (.glb, .obj) in an asset browser | model file, mesh, glb | A page with a folded corner, holding a small cube | cube |
| file-spreadsheet | A CSV or sheet import, for data-driven designs or subtitle tables | csv, sheet file, table | A page with a folded corner, and a label band across its lower half with "CSV" in large capitals | table |
| file-vector | An SVG or vector asset in a list | svg, vector file, eps | A page with a folded corner, holding a small curve with two square anchor points | bezier |
| file-settings | Import or export preferences or a preset file | preset, config, preferences file | A page with a folded corner, holding a small cog | settings |
| file-missing | Offline or missing media in a video editor's bin, or a broken linked asset | offline, missing, not found | A page with a folded corner, holding a question mark | file, help |
| file-minus | Remove from project, without deleting from disk | remove, exclude | A page with a folded corner, holding a minus | file-plus |
| file-search | Find in files, or search the asset library | find file, search files | A page with a folded corner, with a magnifier overlapping its bottom-right corner | search |
| file-lock | A read-only or locked file in a project | read-only, locked, protected | A page with a folded corner, with a small padlock over its bottom-right corner | lock |
| file-import | File → Import… | import, bring in, place | A page with a folded corner, and an arrow coming in from the left that points into the page | file-export |
| file-export | File → Export…, the main output command in creative apps | export, output, save out | A page with a folded corner, and an arrow leaving from its right side | file-import, share |
| file-link | A linked (not embedded) asset: Illustrator linked files, Blender library links | linked, reference, alias | A page with a folded corner, with a small chain link over its bottom-right corner | link |
| file-clock | File → Open Recent, or the autosave versions list | recent, versions, autosave | A page with a folded corner, with a small clock over its bottom-right corner | history |
| file-revert | File → Revert to Saved | revert, discard changes | A page with a folded corner, with a small `undo` arrow over its bottom-right corner | undo-all, undo |
| file-template | New from Template | template, starter, preset document | A page with a folded corner, holding a layout to fill: a header block, a picture block and two short lines | file-plus |
| file-info | The File Info or metadata panel (EXIF, author, copyright) | metadata, properties, exif | A page with a folded corner, holding a small "i" | info |
| folder-up | Go to the parent folder in a file browser | parent folder, up, enclosing | A folder with an upward arrow inside it | corner-left-up, folder |
| folder-move | Move to Folder… | move to, relocate | A folder with a rightward arrow inside it | folder |
| folder-minus | Remove a folder from a library or watched list (Lightroom: Remove Folder) | remove folder, unwatch | A folder with a minus inside it | folder-plus |
| library | The asset or media library panel | library, assets, collection | Three book spines standing, the last one leaning | book, book-open |
| book-open | Opens the user manual or documentation from the Help menu | manual, docs, read, guide | An open book seen from the front: two pages curving down from a middle spine | book |
| trash-restore | Put Back or Restore from the app's own bin | restore, undelete, put back | The trash can with an upward arrow inside it | trash |

## 4. Text and writing (36)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| strikethrough | The strikethrough button in a rich-text or character panel | strike, cross out, deleted | A capital "S" with a horizontal line through its middle | underline, bold |
| superscript | The superscript button in a character panel | superscript, exponent, raised | A capital "X" with a small "2" raised at its top right | subscript |
| subscript | The subscript button in a character panel | subscript, lowered, index | A capital "X" with a small "2" sunk at its bottom right | superscript |
| font | The font family picker, or the Fonts panel | typeface, font family | A capital "A" with short serif feet, standing alone | font-size, file-font |
| font-size | The font size field | text size, size, points | A large "A" with a smaller "A" beside it on the same baseline (a T pair is `small-caps`) | font |
| text-case | Format → Change Case, or the "Match case" toggle in a find bar | case, match case, Aa | "Aa": a capital A and a small a side by side | all-caps |
| all-caps | The All Caps toggle in a character panel | uppercase, caps, TT | Two capital "T"s side by side, the same height | small-caps, text-case |
| small-caps | The Small Caps toggle in a character panel | small capitals, Tt | A capital "T" and a smaller capital "T" on the same baseline | all-caps |
| line-height | The leading or line-height field | leading, line spacing | Three short text lines on the right, and a vertical two-headed arrow on the left | letter-spacing, paragraph-spacing |
| letter-spacing | The tracking or letter-spacing field | tracking, spacing, character spacing | "AB", with a horizontal two-headed arrow beneath it | line-height, kerning |
| kerning | The kerning field (pair spacing) | kerning, pair, AV | "AV" with two small arrows above it pointing toward each other | letter-spacing |
| paragraph-spacing | Space before and after a paragraph | paragraph space, gap | Two blocks of two lines each, with a small vertical two-headed arrow in the gap between them | line-height |
| baseline-shift | The baseline-shift field in a character panel (Illustrator, Affinity, Photoshop) | baseline, shift, raise text | A capital "A" sitting above a horizontal line, with a small upward arrow beside it | superscript |
| text-wrap | Soft-wrap toggle in a script editor, or wrap text in a cell or frame | wrap, word wrap, soft wrap | Two lines: the top one turns down at the right and curls back left into an arrowhead under itself | pilcrow |
| pilcrow | Show invisibles or paragraph marks | paragraph mark, invisibles, ¶ | The ¶ mark: a filled bowl on the left of two vertical stems | text-wrap |
| list-ordered | The numbered list button | numbered, ordered list, 1 2 3 | Three lines, each with a small digit 1, 2 or 3 before it | list |
| outdent | Decrease indent | outdent, dedent, decrease indent | Like `indent`, with the dot or arrow pointing left and the middle lines shifted left | indent |
| heading-1 | The H1 button in a rich-text toolbar (notes, docs, comments) | h1, title, heading 1 | An "H" with a small "1" at its bottom right | heading |
| heading-2 | The H2 button | h2, subtitle | An "H" with a small "2" | heading-1 |
| heading-3 | The H3 button | h3, subheading | An "H" with a small "3" | heading-1 |
| text-colour | The text colour button in a text toolbar | font colour, text colour, fill | A capital "A" over a thick horizontal bar, which takes the chosen colour | highlighter |
| highlighter | Highlight text in notes or review comments | highlight, marker, mark | A slanted chisel-tip marker over a short thick line | text-colour edit |
| replace | Find and Replace | replace, substitute, find | A small outlined square at the top left, a curved arrow, and a small filled square at the bottom right | search |
| whole-word | The "Match whole word" toggle in a find bar | whole word, word match | "ab" over a bracket line that has upturned ends, like a tray under the word | text-case, regex |
| regex | The "Use regular expression" toggle in a find bar | regex, regular expression, pattern | ".*": a small dot at the bottom left and an asterisk at the upper right | whole-word |
| translate | Translate captions or text, or the language of a text layer | translate, language, localize | A Latin "A" at the bottom right and a simple ideogram stroke at the top left, crossed by a slant | globe |
| spell-check | The spell-check toggle | spelling, proofing, abc | "abc" in small letters with a small check mark beneath it | check |
| text-cursor | The text insertion (I-beam) cursor or edit-text mode | i-beam, caret, insert text | An I-beam: a vertical line with short curved serifs at the top and bottom | text, rename |
| text-box | The area-type or text-frame tool, as opposed to point text | text frame, area type, text box | A "T" inside a dashed rounded frame | text |
| text-path | The type-on-a-path tool | text on path, curve text | A small "T" sitting on a gentle S curve that runs across the grid | text, bezier |
| text-rtl | Right-to-left paragraph direction, for a Hebrew or Arabic text panel | rtl, right to left, direction | A pilcrow on the right, with an arrow under it pointing left | text-ltr |
| text-ltr | Left-to-right paragraph direction | ltr, left to right, direction | A pilcrow on the left, with an arrow under it pointing right | text-rtl |
| text-auto-width | Figma-style "Auto width" text resizing | auto width, hug, fit text | A "T" with a two-headed horizontal arrow below it | text-auto-height, arrow-left-right |
| text-auto-height | "Auto height" text resizing | auto height, grow down | A "T" with a two-headed vertical arrow to its right | text-auto-width |
| sticky-note | Adds a note or annotation to a canvas or timeline | note, annotation, memo | A rounded square with its bottom-right corner folded over, and no lines inside (unlike `file-text`) | file-text, chat |
| glyphs | The Glyphs or special-characters panel | special character, symbol, Ω | The Ω symbol | text |

## 7. Video and motion editing (67)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| razor | The blade tool in a video editor's timeline toolbar, used to cut a clip at the pointer | blade, cut, split, add edit | a razor blade at an angle: a rounded bar with a long slot and a notch at each end | scissors |
| ripple-edit | The ripple-edit tool: trimming one edge moves all the following clips | ripple, trim, shift | a right bracket ] followed by two clip blocks, with one long arrow under both pointing right | roll-edit, ripple-delete |
| roll-edit | The roll-edit tool: moves an edit point between two clips without changing the total length | roll, edit point | two clip blocks meeting at a ][ edit point, with a double arrow across the join | ripple-edit |
| slip | The slip tool: changes which part of the source a clip shows, keeping its place | slip, source offset | a clip block inside a longer dashed frame, with a double arrow inside the block | slide |
| slide | The slide tool: moves a clip between its neighbours, which trim to fit | slide, move clip | three clip blocks in a row, the middle one with a double arrow above it | slip |
| rate-stretch | The rate-stretch tool: drag a clip's end to change its speed to fit a gap | stretch, retime, fit to fill | a clip block with outward arrows from both of its ends | retime |
| trim-start | Trim the start of a clip to the playhead (the "trim start" command or button) | trim, head, in edge | a left bracket [ with a short arrow pointing in toward the right | trim-end |
| trim-end | Trim the end of a clip to the playhead | trim, tail, out edge | a right bracket ] with a short arrow pointing in toward the left | trim-start |
| mark-in | The Mark In button under the source or program monitor | in point, mark, I | a vertical line with a small pennant at its top, flying to the right | mark-out |
| mark-out | The Mark Out button under the source or program monitor | out point, mark, O | a vertical line with a small pennant at its top, flying to the left | mark-in |
| timeline-marker | Add or go to a marker on the timeline or a clip | marker, locator, cue, note | an upside-down house shape (a pentagon pointing down), on its own | timeline, flag, bookmark |
| playhead | Snap to the playhead, or "go to playhead", in a timeline's options | playhead, current time, CTI | a small downward-pointing head on top of a long vertical line | timeline |
| edit-insert | The Insert edit button: drops the source clip in and pushes the rest to the right | insert, splice in | a row of three clips, the middle one filled (the new clip), a down chevron above it and a small arrow pushing the right clip away | edit-overwrite |
| edit-overwrite | The Overwrite edit button: drops the source clip over what is already there | overwrite, replace | two clips, a filled new clip laid over their join covering part of each, a down chevron above it | edit-insert |
| ripple-delete | Ripple delete, or "close gap": removes a clip and closes the space it leaves | close gap, delete gap | two clip blocks with a dashed gap between them and arrows pointing in from both sides | ripple-edit |
| film | Media pool or browser items that are video clips, and the "movie" type filter | film, clip, footage, movie | a tall film strip with small perforation squares down both sides | video, film-* |
| clapperboard | New project, scene or take, and slate metadata in a media browser | slate, clapper, scene, take | a slate with a hinged top bar marked with diagonal stripes | film |
| clip-compound | Make a compound clip, nest or pre-compose a selection | compound, nest, precompose | a clip block holding two smaller stacked blocks inside it | layers |
| clips-linked | The linked-selection toggle that keeps a clip's video and audio together (the Slashed variant is "unlink") | link, linked selection, A/V | a video block above an audio block (a wavy line inside), joined by a small chain link at the left | link |
| multicam | Create or switch angles in a multicamera clip | multicam, angle, cameras | four small frames in a 2×2 grid, the top-left one holding a small play triangle | grid |
| proxy | Generate proxies, or the toggle to play from proxy media | proxy, optimized media, low res | a large frame with a small frame inside its lower-right corner and a short arrow between them |  |
| track-video | Add a video track, or the label on a video track header | video track, V1, lane | a long horizontal lane holding a row of small film frames | track-audio, track-midi |
| freeze-frame | Hold the current frame of a clip | freeze, hold frame, still | a film frame with two pause bars inside it | pause, film |
| frame-prev | Step back one frame (the left arrow key in a viewer) | step back, previous frame, jog | a small film frame with a left chevron beside it | frame-next, skip-prev |
| frame-next | Step forward one frame | step forward, next frame, jog | a small film frame with a right chevron beside it | frame-prev, skip-next |
| transition | Effects library's transitions folder, or "add default transition" at an edit point | transition, wipe, effect | two clip blocks meeting, a bow tie (two triangles pointing at each other) above the join | dissolve |
| dissolve | Cross dissolve, the default video transition | cross dissolve, fade, mix | two overlapping squares, the overlap hatched with three diagonal lines | transition, crossfade |
| retime | Retime controls or the speed/duration dialog for a clip | speed, duration, retime | a clock face with two small forward chevrons in front of it | rate-stretch, speed-ramp |
| speed-ramp | Speed ramp, time remapping or variable speed on a clip | ramp, time remap, slow motion | inside a clip bar, a low flat line that ramps up to a high flat line | retime, ease-in-out |
| ease-linear | Linear interpolation in a keyframe menu or easing picker | linear, interpolation | a straight diagonal from bottom-left to top-right, with a dot at each end | ease-in, ease-out, ease-in-out, ease-hold |
| ease-in | Ease in on a keyframe (slow start) | ease in, slow start | a curve flat at the start that rises steeply at the end | ease-out |
| ease-out | Ease out on a keyframe (slow end) | ease out, slow end | a curve that rises steeply at the start and flattens at the end | ease-in |
| ease-in-out | Easy ease or smooth on a keyframe | ease in out, smooth, easy ease | an S-curve from bottom-left to top-right | ease-in, ease-out |
| ease-hold | Hold or step interpolation: the value jumps at the next keyframe | hold, step, constant | a flat line, a vertical jump, then a flat line again | ease-linear |
| graph-editor | Open the graph or curve editor for keyframes | graph editor, curves, value graph | an L-shaped axis corner with a curve that peaks, and a tangent handle with two dots at the peak | bezier, keyframe |
| keyframe-prev | Go to the previous keyframe beside a property in the inspector | previous keyframe | a left chevron beside a diamond | keyframe, keyframe-next |
| keyframe-next | Go to the next keyframe beside a property in the inspector | next keyframe | a diamond beside a right chevron | keyframe, keyframe-prev |
| motion-path | Show or edit an object's motion path in the viewer | path, animation path, trajectory | a dotted S-path with a small circle at its start and a small square at its end | bezier |
| onion-skin | Onion skin toggle in an animation timeline | onion skin, ghost frames | three overlapping circles, the back two dashed and the front one solid |  |
| anchor-point | The anchor point tool, or the anchor-point property of a layer | anchor point, pivot, origin | a circle with a crosshair whose lines reach past its edge | target |
| tracker | Motion tracking: track a point or region through a clip | track, tracking, follow | the four corner marks of a square around a dot, with a short dotted trail leaving it |  |
| stabilize | Stabilize a shaky clip (warp stabilizer) | stabilize, steady, shake | a frame with two short wobbly lines outside its left edge and a level line inside it |  |
| motion-blur | The motion blur switch on a layer or in render settings | motion blur, speed lines | a circle with three horizontal speed lines trailing from its left side |  |
| chroma-key | Keyer or green screen effect | chroma key, green screen, keyer | a head-and-shoulders silhouette in front of a frame with a small checkerboard in one corner |  |
| scopes | Open the video scopes (waveform, parade, vectorscope) on a colour page | scopes, waveform monitor, levels | a box with a noisy horizontal band across its middle and three faint grid lines |  |
| safe-area | Show the title-safe and action-safe guides in a viewer | safe margins, title safe, overlay | a frame with a dashed frame inside it and a small cross at the centre |  |
| reframe | Auto or smart reframe to another aspect ratio | reframe, aspect, vertical video | a wide frame with a tall narrow frame inside it around a dot, with arrows left and right | crop |
| render | Start a render, or the deliver page tab | render, deliver, encode | a film frame with a play triangle, and a progress bar along its foot, partly filled | render-queue |
| render-queue | The render queue panel listing waiting jobs | queue, jobs, batch | three stacked rows with a small play triangle at the left of the top row | render, playlist |
| transcript | Text-based editing: open the transcript of a clip | transcript, speech to text | a page with text lines and a small waveform across its top | captions |
| title | Titles browser or "add title" to the timeline | title, text, graphics | a frame with a large letter T in its middle | text, heading |
| fx | Effects panel, effect badge on a clip, or the effect controls tab | fx, effects, filter | the italic letters fx | plugin |
| null-object | Layer → New → Null Object (After Effects), null in Fusion and Blender | null, empty, controller | an empty square outline with a small square anchor box on its top-left corner | anchor-point, pick-whip |
| pick-whip | The parent pick whip in the timeline's parent column (After Effects) | parent, pick whip, link layer | a small spiral at bottom-left, a straight line from its centre to a small square at top-right | null-object |
| roto-brush | Roto Brush (After Effects), Magic Mask (Resolve) | roto, rotoscope, magic mask, isolate subject | a head-and-shoulders outline with a small brush crossing its lower right | chroma-key, select-subject |
| timecode | The timecode field, "Go to timecode", or the burn-in timecode effect | timecode, TC, SMPTE, time | a rounded rectangle holding two pairs of short vertical bars separated by a colon | playhead |
| lift | Lift (;) under the program monitor: removes a range and leaves the gap | lift, remove leave gap | a row of three clip blocks, the middle one raised above the row, a dashed gap where it was | ripple-delete (Extract) |
| match-frame | Match frame (F): find the source frame of the clip under the playhead | match frame, reveal source, find source | two frames side by side holding the same picture (a play triangle in each) | frame-prev, frame-next |
| lower-third | Lower thirds in a titles or graphics template browser | lower third, name title, caption bar | a wide frame with a short thick bar and a thinner line below it, both in its lower-left quarter | title |
| edit-j-cut | J-cut: the audio starts before the video (Final Cut, Resolve, Premiere split edit) | J cut, split edit, audio leads | a video block above an audio block, the audio block starting further left, both ending on one line | edit-l-cut, clips-linked |
| edit-l-cut | L-cut: the audio carries on after the video ends | L cut, split edit, audio trails | a video block above an audio block, the audio block running further right, both starting on one line | edit-j-cut |
| edit-replace | Replace edit button in the timeline toolbar (Resolve's third edit button) | replace, swap clip | a row of three clip blocks, the middle one filled, and the `swap` arrows (one right, one left) above it | edit-insert, edit-overwrite |
| edit-append | Append to end (E in Final Cut, Resolve "Append at end") | append, add to end | a row of two clip blocks, a third block at the right end with a left arrow inside it | edit-insert |
| edit-place-top | Place on top: drop the clip on the first free track above | place on top, connect, overlay edit | a long clip below, a shorter clip above it, and a down arrow at the left beside them | edit-overwrite |
| track-select | Track Select Forward tool (A): select every clip from here to the end | track select, select forward | on a short lane, a solid arrowhead pointing right with an outlined arrowhead behind it | `select` |
| marker-range | Duration marker on a clip or timeline | duration marker, range marker, region | the timeline marker shape at the left, a line running on to a short end stop at the right | timeline-marker |
| tracker-planar | Planar tracker (Resolve, Mocha) | planar, plane track, surface track | a tilted parallelogram with a dot at each corner, a short dotted trail leaving it | tracker |

## 8. Audio and music production (56)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| track-mute | The mute button on a DAW track header (the Square variant makes the button) | mute, M | the letter M | track-solo, volume-x |
| track-solo | The solo button on a DAW track header | solo, S | the letter S | track-mute, headphones |
| track-audio | Add an audio track, or the type label on a track | audio track, lane | a long horizontal lane holding a small waveform | track-midi, track-video |
| track-midi | Add a MIDI or instrument track, or the type label on a track | MIDI track, instrument track | a long horizontal lane holding a few small note blocks | track-audio, track-video |
| loop-region | The loop or cycle switch, and the loop brace above the arrangement | loop, cycle, region | a horizontal bar with brackets at its ends and a curved arrow above it, going back from right to left | repeat |
| midi | MIDI settings, MIDI input and output, or a MIDI clip type | MIDI, DIN, controller | a 5-pin DIN plug: a circle with five dots in an arc and a notch at the top | xlr |
| piano-roll | Open the piano roll or MIDI editor for a clip | piano roll, MIDI editor, notes | a column of small keys on the left, beside horizontal note bars on a grid | keys |
| quantize | Quantize notes or audio to the grid | quantize, snap to grid | three note blocks snapping onto vertical grid lines, with small arrows | magnet |
| velocity | Note velocity lane in the MIDI editor | velocity, dynamics | four vertical stems of different heights, each topped by a small circle |  |
| drum-pads | Drum rack or drum machine pads | pads, drum rack, sampler pads | a 4×4 grid of small rounded pads, two of them lit | drum |
| step-sequencer | Step sequencer view or device | step sequencer, steps, pattern | a row of eight small squares, some filled, under a small tick marking the play position |  |
| arpeggiator | Arpeggiator MIDI effect | arpeggiator, arp | four short note bars climbing like steps, with an up arrow |  |
| plugin | Insert a plugin or device on a track, or the plugin browser category | plugin, device, VST, AU, insert | a rack-unit box with two small knobs and a screw at each end | plugin-rack, fx |
| plugin-rack | A rack or chain of devices (instrument or effect rack, FX chain) | rack, chain, container | three stacked rack units with screws at their ends | plugin |
| mix-bus | Create a bus or group track that sums several tracks | bus, group, submix, sum | three lines from the left that merge into one thicker line on the right | aux-send |
| aux-send | Send knobs or sends section of a track | send, aux, return | a horizontal line with a small circle on it and an arrow branching off down and to the right | bus |
| sidechain | The sidechain or key-input selector on a compressor or gate | sidechain, key input, ducking | a box with one line running through it left to right and a second line entering from its top | compressor |
| tempo | Tempo field or tempo track | tempo, BPM | a quarter note followed by an equals sign | metronome, tap-tempo |
| tap-tempo | Tap tempo button | tap, tap tempo | a fingertip tapping a small circle, with three short impact lines | tempo |
| automation | Show automation lanes, or the automation mode menu | automation, envelope, breakpoints | a polyline through four hollow dots, rising, flat, then falling |  |
| adsr | Amplitude or filter envelope in a synth or sampler | ADSR, envelope, attack, release | a line that rises sharply, falls to a plateau, then falls to the baseline | sine |
| wave-square | Oscillator waveform picker | square wave, pulse, oscillator | a square wave: high, drop, low, rise, repeated twice | sine, wave-saw, wave-triangle |
| wave-saw | Oscillator waveform picker | saw, sawtooth, oscillator | a sawtooth wave: a slow rise and a vertical drop, repeated twice | sine, wave-square |
| wave-triangle | Oscillator waveform picker | triangle wave, oscillator | a zigzag of straight rising and falling lines | sine, wave-square |
| eq-low-cut | EQ band type: low cut (high-pass) | low cut, high-pass, HPF | a flat line that falls away steeply at its left end | eq-high-cut |
| eq-high-cut | EQ band type: high cut (low-pass) | high cut, low-pass, LPF | a flat line that falls away steeply at its right end | eq-low-cut |
| eq-low-shelf | EQ band type: low shelf | low shelf, bass | a line raised on the left that steps smoothly down to a flat line on the right | eq-high-shelf |
| eq-high-shelf | EQ band type: high shelf | high shelf, treble | a flat line on the left that steps smoothly up to a raised line on the right | eq-low-shelf |
| eq-bell | EQ band type: bell or peak | bell, peak, parametric | a flat line with one rounded hump in its middle | equalizer |
| compressor | Compressor or dynamics device | compressor, dynamics, ratio | a line at 45° on an L-shaped axis that bends flatter above a knee point | sidechain |
| level-meter | Peak or level meters on a channel strip | meter, peak, VU, level | two narrow vertical bars side by side, segmented, one taller than the other | equalizer |
| panner | The pan control on a track or channel strip | pan, balance, left right | a half-circle arc with a dot on it near the left end, and a short tick at its top centre | knob, stereo |
| stereo | Stereo or mono switch, or the stereo-width utility (Slashed reads as mono) | stereo, width, mono | two overlapping rings side by side | panner |
| bounce | Bounce in place, freeze to audio, or export audio from a track | bounce, render audio, consolidate | a small waveform above a down arrow that points into a clip bar | render |
| time-stretch | Warp or flex time: stretch audio to the tempo | warp, flex, time stretch | a waveform with a small marker triangle on top and arrows pointing out on both sides of it | rate-stretch |
| tuner | Tuner device or tuner window | tuner, tuning, pitch | a tuning fork |  |
| drum | Drums category in an instrument browser, or the icon on a drum track | drums, kit, percussion | a snare drum seen from the side, with two crossed sticks above it | drum-pads |
| guitar | Guitar or amp category in a browser, or the icon on a guitar track | guitar, amp, strings | an electric guitar lying on a diagonal |  |
| fade-in | Fade-in handle or the fade-in command on an audio region | fade in | a clip rectangle with a rising diagonal across its top-left corner | fade-out, crossfade |
| fade-out | Fade-out handle or the fade-out command on an audio region | fade out | a clip rectangle with a falling diagonal across its top-right corner | fade-in, crossfade |
| crossfade | Crossfade between two overlapping audio regions | crossfade, overlap | two overlapping clip bars with an X of fade lines across the overlap | crossfader, dissolve |
| input-monitor | The input monitoring button on a track header (Logic's I, Ableton In/Auto) | monitor, input monitoring, hear input | a speaker cone facing right, a short arrow coming into its back from the left | `speaker`, `record` |
| audio-to-midi | Convert audio to MIDI (melody, harmony, drums) | audio to MIDI, convert, extract notes | a small waveform at left, an arrow, three small note blocks at right | track-audio, track-midi |
| groove | Groove pool / swing amount on a clip (Ableton, Logic, Bitwig) | groove, swing, shuffle, feel | four short vertical note bars, spaced long gap then short gap, over a gently wavy line | quantize |
| sampler | Sampler / Simpler instrument in a device browser | sampler, simpler, sample, instrument | a rounded rectangle holding a waveform, a strip of small keys under it | `keys`, drum-pads |
| transpose | Transpose field of a clip or region | transpose, pitch, semitones | a music note with a small up arrow above and a small down arrow below beside it | `music` |
| reverb | Reverb category in the effects browser, or a reverb device | reverb, room, hall, space | a filled shape: a vertical edge at the left and a curve falling smoothly to the baseline at the right | delay |
| delay | Delay / echo category in the effects browser, or a delay device | delay, echo, repeats | four circles in a row, the first filled and largest, each next one smaller and hollow | reverb |
| distortion | Distortion / saturation category in the effects browser | distortion, drive, saturation, overdrive | a wave that starts as a smooth sine at the left and turns into a jagged zigzag at the right | `sine` |
| lfo | LFO modulator in a synth or device chain (Bitwig modulators, Ableton LFO) | LFO, modulation, modulator | a short sine wave at top-left, an arrow from it to a ring knob with a pointer at bottom-right | `knob`, `sine` |
| limiter | Limiter device, usually last on the master | limiter, ceiling, maximizer | a flat bar near the top with a small down arrow on it, a row of waveform bars of even height below it | compressor |
| chord | Chord track, chord tool or chord device in the MIDI editor | chord, harmony, triad | three note heads stacked on one shared stem | `music`, arpeggiator |
| takes | Take lanes / take folder for comping | takes, comping, take folder, lanes | three stacked thin lanes, one segment filled on each, staggered so they join end to end | track-audio |
| punch-in | Autopunch in/out button in the control bar | punch in, punch out, autopunch | a small filled circle between two vertical bars, each with a short foot turned inward | `record`, loop-region |
| capture-midi | Capture MIDI / Capture last take | capture, retrospective record, recall | three small note bars inside a dashed box, a curved arrow coming back into the box from the right | track-midi |
| clip-launcher | Session view / clip launcher grid (Ableton, Bitwig) | session, clip launcher, scenes, slots | a 3 by 2 grid of small rounded slots, a small play triangle to the right of the top row | drum-pads |

## 9. 3D (47)

| name | when an app shows it | search words | drawing | pairs with |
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
| wrench | The modifier properties tab (Blender), tools settings | modifier, wrench, tool, properties | an open-ended wrench on a diagonal | array, subdivision |
| mirror-3d | Mirror modifier / symmetrize | mirror, symmetrize, mirror modifier | the left half of a cube outline, a dashed vertical plane, the right half drawn dashed | symmetry, `flip-h` |
| solidify | Solidify modifier: give a surface thickness | solidify, thickness, shell | a curved sheet with a parallel copy below it, joined at both ends | extrude |
| remesh | Remesh / voxel remesh (Ctrl+R in sculpt mode) | remesh, voxel, retopology, even mesh | a rounded blob outline filled with an even square grid | mesh, subdivision |
| normals | Recalculate normals (Shift+N), face-normals overlay | normals, face direction, flip normals | a flat parallelogram face with a short arrow standing up from its centre | plane, mesh-face |
| particles | Particle properties tab, particle system on an object | particles, emitter, hair, scatter | a small flat disc at the bottom, five dots flying up from it in a spray | physics |
| physics | Physics properties tab, rigid body or cloth | physics, rigid body, simulation, collision | a filled ball at top-left, a dashed bouncing arc down to a ground line | particles |
| sculpt-grab | Grab brush (G) in sculpt mode | grab, pull, move brush | a surface line pulled up into a smooth peak, a brush circle at the peak, a small up arrow inside it | sculpt |
| sculpt-smooth | Smooth brush (Shift held) in sculpt mode | smooth, relax, soften | a surface line bumpy at the left and smooth at the right, a brush circle above the join | sculpt |
| sculpt-crease | Crease brush in sculpt mode | crease, groove, cut line | a surface line with a sharp V groove in its middle, a brush circle above the groove | sculpt, sculpt-smooth |

## 10. Code, development and git (52)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| git-commit | Commit button or commit item in a history list | commit, revision, sha | a horizontal line with a ring in its middle | branch |
| git-merge | Merge a branch, or the "merged" status on a pull request | merge, join | a vertical line from a bottom dot to a top dot, with a second line curving in from a dot at the side | branch, git-pull-request |
| git-pull-request | Pull requests list or "create pull request" | pull request, PR, merge request | two vertical lines: the left with a dot at each end, the right with a dot below and an arrow curving back toward the left line at the top | git-merge |
| git-pull-request-closed | A closed, unmerged pull request | closed PR, rejected | the pull-request drawing with the right line ending in a small x instead of the arrow | git-pull-request |
| git-pull-request-draft | A draft pull request | draft PR, WIP | the pull-request drawing with the right line dashed | git-pull-request |
| git-fork | Fork a repository, or the forks count | fork, copy repo | a Y shape with a dot at each of its three ends | branch |
| git-compare | Compare two branches or commits | compare, range | two dots in opposite corners, each with a line and arrowhead pointing toward the other's side | diff |
| git-graph | Show the commit graph or history | graph, history, log | a vertical line with three dots, and a branch curving off to a fourth dot on the right | branch, history |
| git-push | Push commits to the remote | push, upload | a vertical line with a ring at its bottom and an arrowhead pointing up at its top | git-pull |
| git-pull | Pull from the remote | pull, fetch | a vertical line with a ring at its bottom and an arrowhead pointing down into the ring | git-push |
| git-stash | Stash changes, or the stashes list | stash, shelve | a small open tray with a commit ring dropping into it | archive |
| git-conflict | Merge-conflict marker in a file list or editor | conflict, collision | two arrows coming from left and right that meet head-on at a short vertical bar | git-merge |
| diff | Open changes, or the side-by-side diff view | diff, changes, compare files | two page outlines side by side, a plus in the left one and a minus in the right | git-compare |
| repo | Repository in a list or picker | repository, repo, project | a book with a small branch mark on its cover | book, branch |
| issue | Open issue in a tracker list (closed is `success`) | issue, ticket, open | a ring with a dot at its centre | success |
| code-review | Start or submit a review on a pull request | review, comment on code | a speech bubble containing the angle brackets < > | chat, code |
| pipeline | CI pipeline, GitHub Actions or build status | CI, pipeline, actions, workflow run | three circles joined by lines from left to right, the first two filled | flow |
| rocket | Deploy, release or launch | deploy, launch, ship, release | a rocket pointing up and to the right, with a small flame |  |
| package | Packages, dependencies or crates | package, dependency, crate, npm | a box with its top flaps closed and a tape stripe down the middle | container |
| container | Containers or dev containers (Docker, Podman) | container, docker, image | a cube with three vertical ribs on its front face | package, cube |
| api | API section, endpoints, API keys page | API, endpoint, request | two small rounded boxes, with a right arrow above and a left arrow below between them | webhook |
| webhook | Webhooks in settings or integrations | webhook, callback, hook | three dots joined by curved lines into a loose triangle | api |
| remote | Remote connection status (SSH, remote dev) in an editor's status bar | remote, SSH, connect | two chevrons pointing at each other with a gap between them (> <) | terminal |
| variable | Variables panel in a debugger, or inserting a variable in a template | variable, x, value | an italic x inside round brackets | function |
| function | Functions in an outline, or the "function" node or field type | function, method, lambda | an italic ƒ | variable, fx |
| brackets | Arrays in a JSON viewer, or the "array" field type | array, brackets, list | a pair of square brackets [ ] | braces |
| debug | Run and debug view, or "start debugging" | debug, run debug | a bug with a small play triangle at its lower right | bug, play |
| breakpoint | Breakpoints list, or "toggle breakpoint" | breakpoint, stop point | a dot in a left gutter beside two short code lines | debug |
| step-over | Step over in the debug toolbar | step over, next | a curved arrow arcing over a dot from left to right | step-into, step-out |
| step-into | Step into in the debug toolbar | step into | an arrow pointing down onto a dot | step-over, step-out |
| step-out | Step out in the debug toolbar | step out | an arrow pointing up and away from a dot | step-over, step-into |
| puzzle | Extensions or add-ons view in an editor or app | extension, add-on, plugin | a single jigsaw-puzzle piece | plugin |
| schema | Database schema or entity-relation view | schema, ERD, relations | two small tables (a header bar and rows each) joined by an elbow line | database, table |
| symbol-class | Classes in an outline panel or an autocomplete list | class, struct, type | a small box at the top joined by an elbow line to two boxes below it | symbol-interface |
| symbol-method | Methods and functions in an outline or autocomplete list | method, fn | a hexagon with a dot at its centre | function |
| symbol-field | Fields and properties in an outline or autocomplete list | field, property, member | a tall pill with a short horizontal bar inside it | symbol-class |
| symbol-interface | Interfaces and traits in an outline or autocomplete list | interface, trait, protocol | a ring at the end of a short line (a lollipop) | symbol-class |
| symbol-enum | Enums in an outline or autocomplete list | enum, variants | two overlapping rounded squares, the front one holding three short lines | symbol-constant |
| symbol-constant | Constants in an outline or autocomplete list | constant, const, static | three short horizontal lines (≡) between square brackets | symbol-enum |
| inspect | Element picker in dev tools, or "inspect" in a preview | inspect, pick element, devtools | a dashed square with an arrow cursor at its lower right | cursor, select |
| flame-graph | Profiler results or a performance trace | profiler, flame graph, performance | stacked horizontal bars, widest at the bottom, getting narrower and splitting toward the top | chart |
| coverage | "Run with coverage" in a test explorer, coverage bars in the gutter | coverage, test coverage, lines covered | a page of three code lines, a thick bar along its left edge, the top two thirds filled | `flask` |
| debug-continue | Continue (F5) in the debug toolbar | continue, resume | a short vertical bar, an outlined play triangle right after it | step-over, step-into, step-out |
| notebook | Notebooks (.ipynb) and the kernel picker in an editor | notebook, jupyter, cells, kernel | a rounded page holding two stacked rounded cells, each with a short marker bar on its left | `code` |
| lint | Linter status in the status bar, lint problems in a file | lint, linter, squiggle, problems | two short code lines, a wavy squiggle under the lower one | `warning` |
| git-cherry-pick | Cherry-pick a commit onto the current branch | cherry pick, apply commit | two parallel vertical lines, a ring on the left one, a curved arrow carrying it to a ring on the right one | git-commit |
| git-rebase | Rebase the current branch | rebase, replay, move branch | a vertical line, a branch of two rings lifted off its middle and set on its top by a curved arrow | git-merge |
| git-squash | Squash commits / "Squash and merge" | squash, combine commits, fixup | three small rings at the left, lines converging into one larger ring at the right | git-commit, git-merge |
| git-blame | Toggle blame annotations in the editor | blame, annotate, who changed | three short code lines, a small head and shoulders at the left of the middle one | git-graph |
| references | Find all references (Shift+F12), the references count above a function | references, usages, callers | a small filled square at the left, three thin lines fanning from it to three short code lines at the right | function |
| hammer | The Build button in an IDE toolbar (Xcode, build tasks, cargo build) | build, compile, make | a hammer on a diagonal, its head at top-right | rocket, pipeline |
| folders | Open workspace (multi-root), several folders in a picker | folders, workspace, multiple folders | two folders offset, the front one hiding part of the back one | `folder`, files |

## 22. Stage and lighting (27)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| par | The PAR fixture type in a fixture library or patch list | par, par can, can light, fixture | a short can seen from the side: a tube whose front is a tall ellipse on the right, a hanging clamp hook on top | `spotlight`, wash |
| wash | The Wash fixture type (LED wash, moving wash) in the fixture library | wash, led wash, flood, fixture | a large circle holding seven small round cells in a hexagonal cluster | `moving-head`, par |
| beam | The Beam fixture type, and the Beam feature tab (shutter, gobo, prism, iris) in the attribute bar | beam, beam light, sharpy, feature | a small round lens at the lower left, a narrow shaft of two parallel lines from it to the upper right corner | `moving-head`, `laser` |
| profile | The Profile or Ellipsoidal (Source Four, leko) fixture type | profile, ellipsoidal, leko, source four, ers | a long barrel lying level, a narrower lens tube at its right end, two short shutter handles sticking up from its middle | framing, par |
| led-bar | The LED bar or batten fixture type, a multi-cell fixture in the patch | led bar, batten, strip, pixel bar | a long thin rounded bar holding five small square cells, standing on two short feet | pixel-tube, `strobe` |
| blinder | The Blinder fixture type (2-lite, 4-lite, molefay), or the Blinder hit button on an executor | blinder, audience blinder, molefay, 4-lite | a rounded square panel holding four round lamps in a 2×2 grid | `strobe` |
| follow-spot | The Follow Spot fixture type, or the follow-spot operator position in a plot | follow spot, followspot, operator, super trouper | a long tube tilted up to the right on a tall three-legged stand, a handle at its back end | `spotlight` |
| pixel-tube | The LED tube fixture type (Astera-style tubes) in the patch, or wireless tubes in a device list | pixel tube, led tube, titan tube, astera | a slim tube on a slant from the lower left to the upper right, split into four segments, every other one filled | led-bar, pixel-map |
| pan-tilt | The Position feature tab, and the pan and tilt encoder labels | pan, tilt, position, focus | a horizontal arc with a head at each end crossing a vertical arc with a head at each end, a dot where they meet | `moving-head`, `move` |
| gobo | The Gobo feature tab, and the gobo-wheel picker in the attribute editor | gobo, pattern, breakup, gobo wheel | a filled disc with a 2×2 window of small square holes cut out of its middle | `colour-wheel`, prism |
| prism | The Prism attribute (in, out, rotate) in the Beam tab | prism, facets, beam split | a triangle outline, one line entering its left side and three lines fanning out of its right side | gobo, beam |
| frost | The Frost or diffusion attribute in the Beam tab | frost, diffusion, soften, wash out | a small lens at the top and a wide beam cone below it, both sides dotted, ending in a dotted bottom edge | beam, aperture |
| framing | The framing shutters or blades tab (Eos Framing, grandMA Shapers) for a profile | shutters, blades, framing, shapers | a circle crossed by two straight blade lines, one across its top and one across its lower left, the cut-off parts filled | profile, aperture |
| fog-machine | The fog or smoke machine fixture type, or the fog button on a special executor | fog machine, smoke, fogger, low fog | a low box with a short nozzle on its right side, a round puff of three bumps leaving the nozzle | `haze` |
| co2-jet | The CO2 jet or cryo cannon fixture type, and its fire button | co2, cryo, jet, blast | a narrow nozzle on a small base, a tall plume rising from it that widens toward the top | fog-machine |
| confetti-cannon | The confetti or streamer cannon fixture type, and its fire button | confetti, streamer, cannon, sfx | an upright tube on a small square base, a wide fan of small squares and strips bursting from its top | party, pyro |
| pyro | The pyro or spark-machine channel (cold spark, gerb) and its armed fire button | pyro, sparkular, cold spark, gerb, fountain | a small cylinder on the floor, a fountain of sparks above it: three arcs of dots rising and falling to the sides | `flame`, confetti-cannon |
| dmx-universe | The universe picker in the patch, and the DMX or Art-Net output list (Universe 1, 2…) | dmx, universe, art-net, sacn, output | "DMX" in small capitals inside a wide rounded rectangle | `xlr`, network, address |
| patch | The Patch window, where fixtures are given addresses (Eos Patch, grandMA Patch, QLC+ Fixtures) | patch, patching, fixture schedule, assign | two rows of three small rings, a cable curving from the top-left ring down to the bottom-right ring | address, dmx-universe |
| address | The DMX start-address field on a fixture, and "Set address" in the patch | address, dmx address, dip switch, start channel | a wide rounded rectangle holding a row of eight small DIP switches, some up and some down | patch |
| cue | Record cue, Update cue, and the cue badge in a cue sheet ("Q 12") | cue, q, record cue, look | a bold capital Q with a long tail | cue-list, go, timeline-marker |
| cue-list | The cue list or sequence window, or a cue stack on a playback | cue list, cue stack, sequence, chaser | a small capital Q at the upper left, three horizontal lines below and to its right, stepping down like a list | cue, `playlist` |
| go | The GO button under a cue list, and the Go key in a shortcut list | go, fire, next cue, advance | the word GO in bold capitals | cue, `play` |
| fader-bank | The executor, playback or fader page (grandMA executors, MagicQ playbacks, QLC+ virtual console) | faders, executors, playbacks, fader page | four thin vertical tracks with a square cap on each at a different height, and a small round button under each track | `mixer`, `crossfader` |
| fx-engine | The effects engine (grandMA Phaser, Eos Effects, MagicQ Shapes, QLC+ EFX) applied across fixtures | effects, phaser, shapes, efx, chase | a sine wave across the icon with four small filled dots on it, evenly spaced | `sine`, fx |
| fixture-group | A group in the group pool, or "Store group" for a selection of fixtures | fixture group, group pool, selection | three small circles in a row, a short ray below each, inside a dashed rounded frame | group |
| pixel-map | The pixel mapper or matrix (MagicQ Pixel Mapper, QLC+ RGB Matrix, grandMA Bitmap) over a grid of LED cells | pixel map, matrix, rgb matrix, bitmap | a 4×4 grid of round dots, the dots in one diagonal band filled | led-bar, pixel-tube |

## 21. AI and generation (20)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| prompt | The prompt box at the bottom of a generation panel (Firefly, Krea, Photoshop's Generative Fill bar), and "Focus prompt" in a shortcut list | prompt, ask, describe, input | a wide rounded field with a small sparkle inside its left end and a small round button with an up arrow at its right end | `send`, assistant |
| regenerate | "Regenerate" under a generated image or an AI answer | regenerate, retry, reroll, again | two curved arrows chasing in a circle, a small sparkle at the centre | `refresh`, variations |
| variations | "Variations" or "More like this" on a generated image (Midjourney V1–V4, Firefly) | variations, alternatives, more like this, vary | four rounded squares in a 2×2 grid, the bottom-right square replaced by a sparkle | regenerate, `grid` |
| inpaint | Generative Fill on a selection, or the inpaint mask brush (Photoshop, Krita AI, Invoke) | inpaint, generative fill, fill selection, replace area | a rounded image frame with a mountain line, and a dashed rectangle over its middle that holds a small sparkle | outpaint, remove-object, marquee |
| outpaint | Generative Expand: grow the canvas and let the model fill the new edges | outpaint, generative expand, extend canvas, uncrop | a small solid image frame with a mountain line, centred in a larger dashed frame, a small sparkle in the dashed band at the upper right | inpaint, `crop`, aspect-ratio |
| remove-object | Generative Remove or Magic Eraser: brush over an object and it disappears (Lightroom, Photoshop Remove tool, Google Photos) | remove object, magic eraser, generative remove, clean up | the `eraser` block, a small sparkle at its upper right | `eraser`, healing, inpaint |
| remove-background | "Remove background" quick action on a selected photo layer (Photoshop, Canva, Keynote, Figma) | remove background, cut out, bg remover, isolate | a solid head-and-shoulders at the lower left, in front of an empty dashed rounded frame offset to the upper right | select-subject, chroma-key |
| upscale | "Upscale" or Super Resolution on an image or clip (Photoshop, Topaz, Krea, DaVinci Super Scale) | upscale, super resolution, enhance, enlarge, 4x | a small 2×2 block of square pixels at the lower left, and a diagonal arrow from it to a corner bracket at the upper right | `resize`, `expand` |
| style-reference | Adds a style reference image to a generation (Firefly "Style reference", Midjourney --sref, Krea) | style reference, sref, style match, look | a rounded image frame with a mountain line, a small paintbrush laid across its lower-right corner | image-to-image, brush |
| text-to-image | The "Text to image" mode tab or start card in a generation app | text to image, generate image, t2i | a capital T at the upper left, a curved arrow down to a small image frame with a mountain line at the lower right | image-to-image, text-to-video |
| image-to-image | The "Image to image" mode: a picture as the starting point (Stable Diffusion img2img, Firefly "Composition reference") | image to image, img2img, transform image, restyle | a small image frame at the upper left, a curved arrow down to a second small image frame at the lower right | text-to-image, style-reference |
| text-to-video | The "Text to video" mode tab (Runway, Firefly Video, Kling, Veo) | text to video, generate video, t2v | a capital T at the upper left, a curved arrow down to a small frame holding a play triangle at the lower right | text-to-image, image-to-video |
| image-to-video | The "Image to video" or "Animate image" mode: a still becomes a clip | image to video, animate, i2v, motion | a small image frame at the upper left, a curved arrow down to a small frame holding a play triangle at the lower right | text-to-video |
| text-to-speech | "Generate voiceover" or "Text to speech" on a caption or text clip (CapCut, Descript, ElevenLabs) | text to speech, tts, voiceover, read aloud | a capital T at the upper left, a curved arrow down to three short sound bars at the lower right | user-voice, transcript |
| model | The model picker in a generation panel ("Model: Firefly Image 4", Flux, SDXL), or the models page in settings | model, llm, checkpoint, ai model | a brain seen from the side, its two halves split by a wavy line | agent, `chip` |
| agent | "Agent mode" in an assistant's composer, or the list of agents that carry out tasks in the app on their own | agent, autonomous, automate, task | the `robot` head, a small circular arrow around its lower right | `robot`, assistant |
| assistant | "Ask AI": opens the assistant panel or chat in the app | assistant, ask ai, copilot, ai chat | a speech bubble holding a sparkle | `chat`, chat-plus, agent |
| rewrite | "Rewrite" or "Improve writing" on selected text in a text panel, caption or comment box | rewrite, improve, rephrase, magic write | two text lines at the top, a pencil lying where the third line would be, a small sparkle above its tip | `edit`, summarize |
| summarize | "Summarize" on a long transcript, a comment thread or a board of sticky notes (FigJam, Premiere, Notion) | summarize, tl;dr, digest, recap | three long text lines at the top, a short down arrow, one short line beneath | rewrite, transcript |
| ai-label | The "AI-generated" badge on an asset, layer or thumbnail, and the Content Credentials option on export | ai generated, made with ai, content credentials, label | the `tag` shape, a small sparkle where its hole would be | `tag`, seal-check |

## 12. Data and charts (32)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| chart-line | Line chart type in an insert-chart menu | line chart, series | an L-shaped axis with a zigzag line through three dots | chart, trend |
| chart-area | Area chart type | area chart, filled | an L-shaped axis with a wavy line and the area under it filled | chart-line |
| chart-bar-h | Horizontal bar chart type | bar chart, horizontal, ranking | three horizontal bars of different lengths from a vertical axis | chart |
| chart-stacked | Stacked column chart type | stacked, column, composition | three vertical columns, each split by a line into two segments | chart |
| chart-scatter | Scatter plot type | scatter, XY, correlation | an L-shaped axis with five loose dots | chart-line |
| chart-donut | Donut chart type | donut, ring, share | a ring split into three arcs by small gaps | pie |
| chart-candlestick | Stock or candlestick chart type | candlestick, OHLC, stock | three vertical candles (small rectangles) with wicks above and below | chart |
| chart-waterfall | Waterfall chart type for running totals | waterfall, bridge, running total | floating columns, each starting where the last ended, stepping up then down | chart |
| chart-radar | Radar or spider chart type | radar, spider, polar | a pentagon web with a smaller, uneven pentagon inside it |  |
| chart-funnel | Funnel chart type | funnel, conversion, stages | three horizontal bars stacked and centred, each narrower than the one above | filter |
| chart-combo | Combo chart type (columns with a line) | combo, combination, dual axis | three columns with a dotted line running across their tops | chart, chart-line |
| chart-heatmap | Heatmap chart, or colour-scale view | heatmap, matrix, density | a 3×3 grid of cells at three shades (filled, hatched, empty) | conditional-format |
| chart-treemap | Treemap chart type | treemap, hierarchy, share | a rectangle split into unequal parts: a large left block, two stacked on the right and one small corner block |  |
| gauge | Gauge chart or KPI dial on a dashboard | gauge, KPI, meter, dial | a half-circle dial with tick marks and a needle pointing up and to the right |  |
| trend-down | A KPI or row that has fallen since the last period | trend down, decrease, loss | a zigzag line falling to the right, with an arrowhead at its end | trend |
| row-insert-above | Insert row above, in a sheet or table context menu | insert row, add row above | a row of three cells with a small plus above it | row-insert-below |
| row-insert-below | Insert row below | insert row, add row below | a row of three cells with a small plus below it | row-insert-above |
| column-insert-left | Insert column to the left | insert column, add column left | a column of three cells with a small plus to its left | column-insert-right |
| column-insert-right | Insert column to the right | insert column, add column right | a column of three cells with a small plus to its right | column-insert-left |
| row-delete | Delete row | delete row, remove row | a row of three cells with a small x to its right | row-insert-above |
| column-delete | Delete column | delete column, remove column | a column of three cells with a small x below it | column-insert-left |
| merge-cells | Merge cells in the toolbar | merge cells, combine | two side-by-side cells with arrows pointing in toward the border they share | split-cells |
| split-cells | Unmerge or split cells | unmerge, split | one cell with arrows pointing outward from a line through its centre | merge-cells |
| freeze-panes | Freeze the top row or the first column | freeze, pin rows, lock header | a grid whose top row and left column are cut off by a thicker line |  |
| pivot-table | Insert a pivot table | pivot, summarize, cross-tab | a grid with a header row and a header column, and a curved arrow from its top-right to its bottom-left | table |
| sigma | AutoSum, or a summary row (sum, count, average) | sum, total, autosum, aggregate | the Greek letter Σ |  |
| percent | Format as percent | percent, ratio | the percent sign % |  |
| decimal-increase | Add a decimal place to number format | decimals, precision | a dot and two zeros, with a small arrow pointing right below them | decimal-decrease |
| decimal-decrease | Remove a decimal place from number format | decimals, round | a dot and one zero, with a small arrow pointing left below them | decimal-increase |
| sort-az | Sort A to Z | sort ascending, alphabetical | the letter A above the letter Z, beside a down arrow | sort-up, sort-za |
| sort-za | Sort Z to A | sort descending, reverse | the letter Z above the letter A, beside a down arrow | sort-down, sort-az |
| conditional-format | Conditional formatting, or data bars on a range | conditional format, data bars, rules | three rows of cells, each with a bar filled to a different length | chart-heatmap |

## 11. Communication and people (28)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| phone | the phone field in a contact or account form, and "Call support" in a help menu | call, telephone, handset, contact | a classic handset, earpiece top left, mouthpiece bottom right | smartphone |
| phone-call | the "Start call" button in a team space or huddle | ringing, voice call, dial | the handset with two short arcs at its top right | phone |
| phone-hang-up | the red "End call" button in a call bar | end call, hang up, leave call, disconnect | the handset turned on its back, lying flat, earpiece left and mouthpiece right | phone-call |
| phone-missed | a missed-call notification in the activity feed | missed call, unanswered | the handset with a small bent arrow (down then up-right) beside it | phone |
| reply | "Reply" on a comment thread or message hover bar | respond, answer, back | a curved arrow leaving right-to-left, then bending down | reply-all, forward, undo |
| reply-all | "Reply all" in a mail or comment thread | respond all, answer everyone | two nested curved arrows pointing left | reply |
| forward | "Forward" on a message or comment | pass on, resend, share | a curved arrow leaving left-to-right, then bending down (mirror of reply) | reply, share |
| chats | the "Conversations" or "Threads" item in a sidebar, many chats at once | messages, threads, conversations, forum | two speech bubbles overlapping, the back one offset top right | chat |
| chat-plus | "Add comment" in a design-review toolbar | new comment, add note, annotate | a speech bubble with a plus inside | chat, chat-check |
| chat-check | "Resolve" on a review comment thread | resolve, done, mark resolved | a speech bubble with a check inside | chat-plus, check |
| chat-alert | "Send feedback" or "Report a problem" in the Help menu | feedback, report, issue | a speech bubble with an exclamation mark inside | chat |
| mail-open | the "Mark as read" action, and read messages in a list | read, opened, envelope open | an envelope with its flap open upward, a letter edge showing | mail |
| smile-plus | the "Add reaction" button on a comment or message | reaction, emoji, react | a smiling face with a small plus at its top right | smile |
| thumbs-up | a like/approve reaction on a comment, "Helpful" on a help article | like, approve, upvote, good | a hand with thumb raised | thumbs-down, heart |
| thumbs-down | "Not helpful" on a help article or AI answer | dislike, downvote, bad | the same hand turned thumb down | thumbs-up |
| hand-raised | "Raise hand" in a call or live session | raise hand, question, attention | an open hand, palm forward, fingers up | — |
| screen-share | "Share screen" in a call bar | present, screen sharing, broadcast screen | a monitor with an arrow pointing up out of its screen | monitor |
| contacts | the address book or "People" directory in a sidebar | address book, directory, people list | a book with a small person on its cover and tabs on the right edge | id-card, users |
| megaphone | an announcement banner or "What's new" broadcast to a team | announce, news, campaign, promote | a megaphone pointing right with a short handle below | broadcast |
| team | the "Teams" or "Organisation" switcher, a group bigger than two | group, organisation, workspace, people | three heads and shoulders, the middle one in front and larger | users |
| user-minus | "Remove from project" in a members list | remove member, kick, unshare | a person with a minus at bottom right | user-plus |
| user-check | an accepted invite or approved member | approved, verified member, joined | a person with a check at bottom right | user-plus, user-clock |
| user-clock | an invite that is still pending | pending invite, waiting, invited | a person with a small clock at bottom right | user-check |
| user-settings | "Account settings" in the profile menu | profile settings, account, manage account | a person with a small gear at bottom right | settings, user |
| user-search | "Find people" in a share dialog or mention picker | find member, look up, people search | a person with a small magnifier at bottom right | search, user |
| user-edit | "Edit profile" on a profile card | edit profile, rename user | a person with a small pencil at bottom right | edit, user |
| user-switch | "Switch account" in the profile menu | change account, switch user, swap profile | a person with two small arrows chasing in a circle around its lower half | user, swap |
| user-voice | choosing a voice in a text-to-speech or dubbing tool; "who is speaking" in a call | voice, speaker, narrate, tts | a person in profile facing right, three short arcs coming from the mouth | mic, user |

## 13. Devices and connectivity (31)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| tablet | the tablet preset in a design tool's frame list or a responsive preview | ipad, device, frame size | an upright rounded rectangle, wider than the phone, a small dot at the bottom | smartphone, laptop |
| watch | the watch preset in a frame list | smartwatch, wearable, wrist | a rounded square face with a strap stub above and below | tablet |
| tv | the TV preset in a frame list or video export target | television, screen, display, 10-foot | a wide screen on two short splayed legs | monitor |
| keyboard | "Keyboard shortcuts" in the Help menu and settings | shortcuts, keys, hotkeys, typing | a wide rounded rectangle with rows of small key dots and a long space bar | command, keys |
| mouse | mouse settings, or a binding in an input-map editor | mouse, click, pointer device | an upright rounded pill with a centre line splitting its top | trackpad |
| trackpad | trackpad gesture settings for pan and zoom in a 2D or 3D view | touchpad, gestures, pinch | a wide rounded rectangle with a short divider line near the bottom | mouse |
| pen-tablet | pen pressure and stylus settings in a drawing or photo app | stylus, wacom, pressure, graphics tablet | a pen held at an angle over a flat slab | edit, brush |
| gamepad | controller input in a game engine or emulator, game mode | controller, joystick, game | a controller with a cross pad left and two buttons right | — |
| webcam | choosing the camera source in a call or streaming setup | camera, video source, face cam | a circle lens on a small stand | camera, video |
| headset | voice chat and support, choosing an input that has a mic | headset, voice chat, support | headphones with a mic boom curving from the left cup toward the mouth | headphones, mic |
| vr-headset | "Preview in VR" in a 3D viewport | vr, virtual reality, goggles, xr | a wide goggle shape with a nose notch at the bottom middle | — |
| monitors | "Display 2" or extended output, choosing the output screen in a stage or presentation app | multi-monitor, second screen, output, displays | two monitors side by side, the back one offset up and left | monitor |
| projector | output to a projector in a stage, VJ or presentation app | projector, beamer, projection | a box with a lens circle at the front and a light cone leaving it | monitors |
| devices | "All devices" in sync settings, or responsive preview of all sizes | devices, sync, responsive, multi-device | a laptop with a phone standing in front of its right side | laptop, smartphone |
| device-rotate | the portrait/landscape toggle for a device frame | rotate, orientation, landscape, portrait | a phone outline tilted, with a curved arrow around its top right corner | tablet |
| printer-3d | "Export for 3D printing" in a 3D app | 3d print, resin, slicer, fabricate | a printer frame with a nozzle above a small cube on a bed | print, cube |
| hard-drive | choosing a disk or volume for export, cache or scratch | disk, drive, volume, storage, ssd | a flat wide box with a short line and a dot at its right end | database |
| sd-card | "Import from card" in a photo or video app | memory card, camera card, import | a card with its top right corner cut off and short contact lines at the top | hard-drive |
| usb | a USB device connected, a MIDI or DMX interface on USB | usb, connection, port | the USB trident: a stem with a circle, a square and an arrow tip on three branches | plug |
| eject | "Eject" next to a card or drive after an import | eject, unmount, safely remove | a triangle pointing up over a flat bar | hard-drive, sd-card |
| memory | RAM use in a performance or render panel | ram, memory, usage | a long stick with small chips on it and teeth along the bottom edge | chip, gpu |
| gpu | choosing the GPU render device, GPU load | graphics card, render device, cuda, metal | a card with a large fan circle and a bracket on its left | chip, memory |
| bluetooth | connecting a wireless pen, controller or speaker | bluetooth, wireless, pair | the Bluetooth rune: a vertical line with two crossing angled loops on the right | wifi |
| cast | "Cast to device" for a preview or show output | cast, chromecast, airplay, mirror | a screen outline with three quarter-arcs rising from its bottom left corner | screen-share, tv |
| signal | the connection-quality indicator in a call or live session | signal, bars, reception, connection | four bars rising left to right | wifi, signal-low |
| signal-low | the "weak connection" warning | weak signal, poor connection | four bar outlines, only the first one filled | signal |
| network | network setup: LAN, Art-Net/sACN nodes, render farm | network, lan, ethernet, nodes | three small boxes, one on top and two below, joined by lines to a bus | server |
| cloud-check | "All changes saved" or "Synced" | synced, saved, uploaded | a cloud with a check inside | cloud, cloud-sync |
| cloud-sync | "Syncing…" while changes upload | syncing, uploading, in progress | a cloud with two small arrows chasing in a circle inside | cloud-check, sync |
| battery-low | the low battery warning for a wireless pen, controller or headset | battery low, charge | a battery outline with one short bar on the left | battery |
| battery-charging | a wireless device charging | charging, power, plugged in | a battery outline with a bolt inside | battery |

## 14. Security and privacy (15)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| shield-check | "Protected" or "Secure" status, a passed security check | secure, protected, safe | a shield with a check inside | shield, shield-alert |
| shield-alert | a security warning or vulnerability notice | unsafe, threat, vulnerability, risk | a shield with an exclamation mark inside | shield-check, warning |
| fingerprint | "Unlock with Touch ID", biometric sign-in setting | biometric, touch id, fingerprint | four nested open arcs, like a fingerprint | passkey |
| face-scan | "Unlock with Face ID", and face detection in a photo app | face id, face recognition, detect faces | four corner brackets framing a simple face (two eyes, a smile) | fingerprint, smile |
| seal-check | the verified mark on an account, creator or plugin | verified, official, approved, trusted | a wavy-edged seal (rosette) with a check inside | seal (19), seal-percent (16) |
| user-shield | the admin role in a members list, "Roles and permissions" | admin, permissions, role, moderator | a person with a small shield at bottom right | user-check |
| password | a password field, and "Change password" in account settings | password, secret, pin, credentials | a wide rounded rectangle with three asterisks in a row | key |
| two-factor | "Two-factor authentication" in account security settings | 2fa, otp, mfa, authenticator, code | a phone with a small shield and check overlapping its bottom right | smartphone, shield-check |
| passkey | "Sign in with a passkey", passkey list in settings | passkey, passwordless, webauthn | a person with a small key at bottom right | key, fingerprint |
| incognito | a private window, or an anonymous viewer on a shared file | private, anonymous, guest, hidden | a hat brim over a pair of round glasses | eye-off |
| vault | the secrets store in a developer tool (API keys, tokens) | secrets, safe, vault, keychain | a square safe door with a round dial and a handle on the right | lock, key |
| cookie | the cookie-consent banner and privacy settings | cookie, consent, tracking, privacy | a round cookie with a bite out of its top right and three chips | — |
| certificate | a licence, a signed build, an SSL certificate | certificate, licence, signed, ssl | a page with lines, a round seal with two ribbon tails at bottom right | file, seal-check |
| redact | the redact tool in a screenshot or PDF tool, hiding private data | redact, censor, hide text, black out | three text lines, the middle one replaced by a solid filled bar | eye-off, text |
| lock-reset | "Reset password" or "Forgot password" | reset, recover, forgot password | a lock with a curved arrow circling it on the left | lock, refresh |

## 15. Time and calendar (13)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| calendar-range | the date-range picker in a filter or report | date range, from to, period | a calendar with a filled bar across three days of one row | calendar |
| calendar-plus | "New event" or "Add to calendar" | add event, schedule, new | a calendar with a plus in the grid area | calendar, calendar-check |
| calendar-check | a confirmed booking, a scheduled task done | booked, confirmed, attending | a calendar with a check in the grid area | calendar-plus, calendar-x |
| calendar-x | a cancelled event or declined invite | cancelled, declined, no date | a calendar with an x in the grid area | calendar-check |
| calendar-clock | "Schedule for later": publish, send or render at a set time | schedule, later, date and time, deadline | a calendar with a small clock overlapping its bottom right | clock, calendar |
| calendar-day | the Day view in a calendar, and "Today" | day view, today, single day | a calendar with one large filled square in its grid | calendar-week, calendar |
| calendar-week | the Week view in a calendar | week view, seven days | a calendar with one full row of the grid filled | calendar-day, calendar |
| calendar-list | the Agenda (list) view in a calendar | agenda, schedule list, upcoming | a calendar with three short horizontal lines instead of a grid | calendar-week |
| calendar-repeat | the recurrence picker on an event or a repeating task | recurring, repeat, every week | a calendar with two small arrows chasing in a circle inside | repeat |
| timer | a countdown: self-timer, slideshow interval, auto-save interval | countdown, timer, delay | a circle with a button on top and a filled pie wedge from twelve to four o'clock | stopwatch, hourglass |
| snooze | "Remind me later" on a reminder or notification | snooze, later, remind | an alarm clock with a small "z" at its top right | alarm |
| clock-alert | an overdue task, a missed deadline | overdue, late, deadline | a clock with an exclamation mark beside it at the right | clock |
| time-zone | the time-zone setting on an event or in preferences | time zone, world clock, utc | a globe with a small clock overlapping its bottom right | globe, clock |

## 16. Commerce (17)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| receipt | order receipts and invoices in the billing page | receipt, invoice, bill, order | a paper slip with a zigzag bottom edge and three lines | — |
| coins | the credits balance for AI or render credits, token use | credits, coins, tokens, balance | three coins stacked, seen at a slant | wallet |
| banknote | the price or payment amount, cash payment | money, cash, price, payment | a wide rectangle with a circle in the middle and small dots at both ends | card |
| store | the asset, plugin or extension store | shop, store, marketplace, extensions | a shop front with a scalloped awning and a door | building |
| truck | shipping status on an order | shipping, delivery, freight | a box truck facing right, two wheels | parcel |
| parcel | an order's package, "Shipped" or "Delivered" | package, box, parcel, order | a closed box in three-quarter view with a band of tape across its top | truck |
| seal-percent | a discount or sale on a plan or item | discount, sale, offer, promo | a wavy-edged seal (rosette) with a % inside | seal-check (14), percent |
| cart-plus | "Add to cart" | add to cart, buy | a cart with a plus above its basket | cart |
| card-plus | "Add payment method" in billing | add card, new payment method | a card with a plus at its bottom right | card |
| barcode | a product SKU field, "Scan barcode" | barcode, sku, product code, upc | vertical bars of mixed widths | qr |
| donate | "Support this project" or "Sponsor" in an open-source app | donate, sponsor, support, tip | an open hand, palm up, a heart floating above it | heart, gift |
| subscription | the "Subscription" or "Plan" section in billing, renewal date | subscription, recurring, renew, plan | a card with two small arrows chasing in a circle at its bottom right | card, calendar-repeat |
| bank | a bank account or payout method | bank, payout, transfer, institution | a building with a triangle roof, four columns and a base | building |
| calculator | the cost or price calculator, a math helper in a panel | calculator, cost, estimate, math | an upright rectangle with a display at top and a 3×3 key grid | — |
| refund | a refunded order or "Issue refund" | refund, return, money back | a receipt with a curved arrow pointing left across it | receipt |
| gem | the "Pro" or premium mark on a paid feature | premium, pro, paid, upgrade | a cut gem: a flat top, a crown band, a point below | crown |
| briefcase | a work or business account, the "Business" plan | work, business, job, portfolio | a case with a short handle on top and a line across its middle | — |

## 17. Maps, travel and transport (13)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| navigate | "Directions" mode, or the current heading on a map | navigation, heading, gps, arrow | a solid arrowhead pointing up-right, notched at its tail | compass |
| route | a planned route or path between two places | route, path, trip, waypoints | a winding dotted path from a small circle bottom left to a pin top right | map, pin |
| directions | "Get directions" on a place card | directions, turn, way | a diamond sign with a right-turn arrow inside | navigate |
| car | driving directions, a travel-mode toggle | car, drive, vehicle | a car seen from the front: windshield, two lights, two wheels | bus |
| bus | transit directions | bus, transit, public transport | a bus seen from the front, a wide windshield and two wheels | train |
| train | rail directions | train, rail, metro, tram | a train seen from the front, rounded top and two rails below | bus |
| airplane | flight details, airplane mode | plane, flight, travel, airplane mode | a plane seen from above, nose up-right | — |
| bike | cycling directions | bike, bicycle, cycling | a bicycle side view, two wheels joined by a frame | walk |
| walk | walking directions | walk, pedestrian, on foot | a person mid-stride, seen from the side | bike |
| ship | ferry route | ship, boat, ferry, cruise | a hull on short waves with a cabin on top | anchor |
| luggage | a trip or travel event, a booking card | suitcase, travel, trip, luggage | an upright suitcase with a handle on top and two small wheels | briefcase |
| bed | lodging or hotel, sleep mode | hotel, bed, sleep, stay | a bed side view: headboard on the left, mattress, a pillow | moon |
| utensils | a restaurant or food place | restaurant, food, dining, eat | a fork and knife side by side, upright | coffee |

## 18. Weather and nature (10)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| sunset | sunset time, a "golden hour" sky preset in a 3D or photo app | sunset, dusk, evening | a half sun on a horizon line with a down arrow above it | sunrise |
| cloud-moon | a partly cloudy night in a forecast, a night sky preset | night, cloudy night | a crescent moon behind a cloud's top right | cloud-sun |
| clouds | an overcast sky preset, cloudy weather | overcast, cloudy | two clouds, the smaller one behind and offset up right | cloud |
| drizzle | light rain in a forecast, a light-rain effect preset | drizzle, light rain, showers | a cloud with three short dotted drops below | rain |
| storm | a thunderstorm in a forecast, a lightning effect preset | storm, thunder, lightning | a cloud with a zigzag bolt below | rain, bolt |
| wind | the wind force field in a 3D simulation; wind speed | wind, breeze, air, force | three horizontal lines, the top and bottom ones curling back at their right ends | tornado |
| tornado | the vortex force field in a 3D simulation | vortex, twister, swirl, turbulence | stacked horizontal lines, each shorter and shifted, forming a funnel | wind |
| flower | macro focus mode in a camera or photo app; nature category | flower, macro, bloom, spring | a flower with five round petals around a circle | leaf |
| sprout | a beginner level or "Getting started", a new or growing project | sprout, grow, beginner, seedling | a short stem with two leaves opening at its top, a ground line | leaf, tree |
| sun-moon | the "System" (auto) option of a light/dark theme switch | theme, auto, light dark, appearance | a circle split down the middle: sun rays on the left half, a crescent on the right | sun, moon |

## 19. Status, feedback and badges (11)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| loader | the inline loading icon in a button or list row (the animated loader component covers big areas) | loading, spinner, busy, wait | a ring with a quarter gap, its ends round | hourglass, refresh |
| pending | the "Pending" or "Backlog" status of a task, job or render | pending, queued, backlog, waiting | a dashed circle | in-progress |
| in-progress | the "In progress" status of a task or render job | in progress, started, doing, partial | a ring, inside it a smaller half disc filled on the right, a gap between | pending, success |
| blocked | "Blocked" status, a disabled action, "not allowed" | blocked, banned, forbidden, no entry | an empty circle with one diagonal line from top left to bottom right | error |
| seal | a "New" or "Featured" sticker on a feature, template or plugin | new, featured, badge, sticker | a wavy-edged seal (rosette), empty | seal-check (14), seal-percent (16) |
| star-half | a half star in a rating display (4.5 stars) | rating, half star, review | a star outline with its left half filled | star |
| bell-ring | a notification that just fired, "Notify me" turned on | ringing, alert, notification on | the bell tilted a little, two short arcs at each side | bell, snooze |
| construction | "Coming soon", "Under maintenance", a work-in-progress feature | construction, maintenance, coming soon, wip | a barrier: a striped bar on two short legs | warning |
| party | a celebration: setup done, a milestone reached, release notes | celebrate, party, confetti, success | a party popper cone pointing up-right with confetti bits above | sparkles, success |
| laugh | the best mark in a five-face satisfaction scale | very happy, delighted, great | a face with a wide open laughing mouth and curved closed eyes | smile, meh, frown, angry |
| angry | the worst mark in a five-face satisfaction scale | very unhappy, angry, terrible | a face with slanted brows and a downturned mouth | frown, laugh |

## 20. Media playback (12)

| name | when an app shows it | search words | drawing | pairs with |
|---|---|---|---|---|
| fast-forward | Shuttle forward faster (the L key in an editor's transport) | fast forward, ff, shuttle | Two solid triangles pointing right, touching | rewind, skip-next |
| rewind | Shuttle backward (the J key) | rewind, rw, back | Two solid triangles pointing left, touching | fast-forward, skip-prev |
| forward-10 | Jump forward 10 seconds in a player, podcast or review tool | skip 10, seek forward, +10 | A clockwise arc arrow, nearly a circle, with a small "10" inside | back-10, redo |
| back-10 | Jump back 10 seconds | back 10, seek back, −10 | A counter-clockwise arc arrow with a small "10" inside | forward-10 |
| repeat-one | Repeat the current track or clip only | repeat once, loop one | The `repeat` loop drawing with a small "1" in its centre | repeat |
| play-pause | The single play/pause toggle in a shortcut list or a compact transport | toggle play, space | A small solid triangle and two short bars side by side | play, pause |
| replay | Play again from the start after playback ends | replay, again, restart | A counter-clockwise circular arrow with a small solid play triangle in its centre | refresh, play |
| captions | Toggles subtitles or captions in a player | cc, subtitles | A rounded rectangle with "CC" inside | — |
| picture-in-picture | Pops the video into a small floating player | pip, mini player, float video | A rounded frame with a small filled rounded rectangle in its bottom-right corner (no inner outline, unlike `minimap`) | expand |
| podcast | A podcast episode in an audio app, or a podcast export preset | podcast, show, episode | A round mic head on a short stem, inside two open arcs that radiate out to its sides | mic, broadcast |
| playback-speed | The playback speed menu (0.5×, 1×, 2×) | speed, rate, 2x | A speedometer: an open arc across the top with a needle from the centre pointing up and right | stopwatch |
| lyrics | Toggles the lyrics panel in a music player or karaoke host | lyrics, words, sing along | A speech bubble with a small music note inside | music, chat |
