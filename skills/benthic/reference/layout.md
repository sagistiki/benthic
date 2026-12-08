# Layout

Every piece is measured, then shown in the rect it is given (`Piece::measure`, `Piece::show`).

- `Row::new()` side by side; `Row::wrapping()` flows onto new rows; `.stack_below(560.0)` becomes a column when the row itself is narrower (its own width, not the window's).
- `Column::new()` one under the other. `Stack::new()` one over the other.
- `.gap(Space)`, `.padding(Space)` / `.padding_xy(Space, Space)`, `.align(Align::Start|Center|End|Stretch)` across, `.justify(Justify::Start|Center|End|SpaceBetween)` along.
- A child takes spare room with `.add_item(piece, Item::new().grow(1.0))`; `Spacer::grow()` pushes what follows to the end.
- `Start` is the side the language starts from: the right in Hebrew or Arabic. Containers turn themselves over; never mirror by hand.
- A child that does not fit shrinks, then is cut at its own edge (text) or the container's.
- Radios of one value: add them one after another inside one `Egui::new(|ui| ..)` (a tree cannot hold two `&mut` of one value).
