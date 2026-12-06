//! Rows, columns and wrapping rows, laid out with `taffy` (flexbox).
//!
//! Each container lays out only its own children: a child container is a leaf of
//! its parent, measured through `Piece::measure`, and lays its own children out
//! when it is shown. Measurements are kept for the frame, so nesting stays cheap.
//! Right to left is done here, once per container, by mirroring its children.

use egui::{Id, Rect, Response, Sense, Ui, UiBuilder, Vec2, pos2, vec2};
use taffy::prelude::{
    AlignContent, AlignItems, AvailableSpace, Display, FlexDirection, FlexWrap, JustifyContent,
    LengthPercentage, NodeId, Size, Style, TaffyTree,
};

use super::piece::{Align, Item, Piece, SHADOW_ROOM, sane};
use super::space::Space;

/// How the children of a row or a column are spread along it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
}

/// What a row and a column share.
struct Flex<'a> {
    children: Vec<Box<dyn Piece + 'a>>,
    items: Vec<Item>,
    column: bool,
    wrap: bool,
    gap: Space,
    padding: (Space, Space),
    align: Align,
    justify: Justify,
    stack_below: Option<f32>,
    salt: Option<u64>,
    /// Sizes asked for this frame: (known width, known height, max width) to size.
    kept: Vec<([u32; 3], Vec2)>,
}

/// A width or height as a key: rounded to half a point, NaN and infinity as themselves.
fn key(v: Option<f32>) -> u32 {
    match v {
        None => u32::MAX,
        Some(v) if !v.is_finite() => u32::MAX - 1,
        Some(v) => (v.max(0.0) * 2.0).round() as u32,
    }
}

fn length(space: Space) -> LengthPercentage {
    LengthPercentage::length(space.points())
}

fn align_items(align: Align) -> AlignItems {
    match align {
        Align::Start => AlignItems::FLEX_START,
        Align::Center => AlignItems::CENTER,
        Align::End => AlignItems::FLEX_END,
        Align::Stretch => AlignItems::STRETCH,
    }
}

impl<'a> Flex<'a> {
    fn new(column: bool) -> Self {
        Self {
            children: Vec::new(),
            items: Vec::new(),
            column,
            wrap: false,
            gap: Space::None,
            padding: (Space::None, Space::None),
            align: Align::Start,
            justify: Justify::Start,
            stack_below: None,
            salt: None,
            kept: Vec::new(),
        }
    }

    fn add(&mut self, piece: impl Piece + 'a, item: Option<Item>) {
        self.items.push(item.unwrap_or_else(|| piece.item()));
        self.children.push(Box::new(piece));
    }

    /// Lays the children out. `known`: a width and height the container must take; `max_width`:
    /// how wide it may grow when its width is not known. Returns its size and each child's rect,
    /// relative to its own top left, before any turning over.
    fn lay(
        &mut self,
        ui: &Ui,
        id: Id,
        known: Size<Option<f32>>,
        max_width: Option<f32>,
    ) -> (Vec2, Vec<Rect>) {
        let width = known.width.or(max_width);
        let column =
            self.column || matches!((self.stack_below, width), (Some(below), Some(w)) if w < below);
        let mut tree: TaffyTree<usize> = TaffyTree::new();
        // (egui draws at fractions of a point: rounding to whole points would cut a measured text short.)
        tree.disable_rounding();
        let leaves: Vec<NodeId> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let style = Style {
                    // (A child may shrink below its content: what does not fit is clipped, not pushed out.)
                    min_size: Size {
                        width: taffy::LengthPercentageAuto::length(0.0),
                        height: taffy::LengthPercentageAuto::length(0.0),
                    },
                    flex_grow: item.grow.max(0.0),
                    flex_shrink: item.shrink.max(0.0),
                    align_self: item.align.map(align_items),
                    ..Style::DEFAULT
                };
                tree.new_leaf_with_context(style, i).expect("a leaf")
            })
            .collect();
        let gap = length(self.gap);
        let style = Style {
            display: Display::Flex,
            flex_direction: if column {
                FlexDirection::Column
            } else {
                FlexDirection::Row
            },
            flex_wrap: if self.wrap && !column {
                FlexWrap::Wrap
            } else {
                FlexWrap::NoWrap
            },
            gap: Size {
                width: gap,
                height: gap,
            },
            padding: taffy::Rect {
                left: length(self.padding.0),
                right: length(self.padding.0),
                top: length(self.padding.1),
                bottom: length(self.padding.1),
            },
            align_items: align_items(self.align),
            align_content: AlignContent::FLEX_START,
            justify_content: match self.justify {
                Justify::Start => JustifyContent::FLEX_START,
                Justify::Center => JustifyContent::CENTER,
                Justify::End => JustifyContent::FLEX_END,
                Justify::SpaceBetween => JustifyContent::SPACE_BETWEEN,
            },
            size: Size {
                width: known
                    .width
                    .map_or(taffy::Dimension::auto(), taffy::Dimension::length),
                height: known
                    .height
                    .map_or(taffy::Dimension::auto(), taffy::Dimension::length),
            },
            ..Style::DEFAULT
        };
        let root = tree.new_with_children(style, &leaves).expect("a root");
        let available = Size {
            width: match width {
                Some(w) => AvailableSpace::Definite(w),
                None => AvailableSpace::MaxContent,
            },
            height: AvailableSpace::MaxContent,
        };
        let children = &mut self.children;
        let _ =
            tree.compute_layout_with_measure(root, available, |inputs, _node, context, style| {
                taffy::compute_leaf_layout(
                    inputs,
                    style,
                    |_, _| 0.0,
                    |known, room| {
                        let Some(&i) = context.as_deref() else {
                            return Size::ZERO;
                        };
                        let max = vec2(
                            known.width.unwrap_or(match room.width {
                                AvailableSpace::Definite(w) => w,
                                _ => f32::INFINITY,
                            }),
                            known.height.unwrap_or(match room.height {
                                AvailableSpace::Definite(h) => h,
                                _ => f32::INFINITY,
                            }),
                        );
                        let size = sane(children[i].measure(ui, id.with(i), max));
                        Size {
                            width: known.width.unwrap_or(size.x),
                            height: known.height.unwrap_or(size.y),
                        }
                    },
                )
            });
        let size = tree
            .layout(root)
            .map_or(Vec2::ZERO, |l| vec2(l.size.width, l.size.height));
        let rects = leaves
            .iter()
            .map(|leaf| {
                tree.layout(*leaf).map_or(Rect::NOTHING, |l| {
                    Rect::from_min_size(
                        pos2(l.location.x, l.location.y),
                        vec2(l.size.width, l.size.height),
                    )
                })
            })
            .collect();
        (sane(size), rects)
    }

    fn measure(&mut self, ui: &Ui, id: Id, max: Vec2) -> Vec2 {
        let max_width = (max.x.is_finite()).then(|| max.x.max(0.0));
        let k = [u32::MAX, u32::MAX, key(max_width)];
        if let Some((_, size)) = self.kept.iter().find(|(kk, _)| *kk == k) {
            return *size;
        }
        // A row that stacks below a width decides by the room, and takes all of it, so that it is
        // shown at the width it decided by.
        if let (Some(_), Some(w)) = (self.stack_below, max_width) {
            let size = self
                .lay(
                    ui,
                    id,
                    Size {
                        width: Some(w),
                        height: None,
                    },
                    Some(w),
                )
                .0;
            self.kept.push((k, size));
            return size;
        }
        // As wide as its content, or the room it has when that is less.
        let (mut size, _) = self.lay(
            ui,
            id,
            Size {
                width: None,
                height: None,
            },
            None,
        );
        if let Some(w) = max_width
            && size.x > w
        {
            size = self
                .lay(
                    ui,
                    id,
                    Size {
                        width: Some(w),
                        height: None,
                    },
                    Some(w),
                )
                .0;
        }
        self.kept.push((k, size));
        size
    }

    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let size = rect.size();
        if !(rect.min.x.is_finite()
            && rect.min.y.is_finite()
            && size.x.is_finite()
            && size.y.is_finite())
        {
            return;
        }
        let size = sane(size);
        let (_, rects) = self.lay(
            ui,
            id,
            Size {
                width: Some(size.x),
                height: Some(size.y),
            },
            Some(size.x),
        );
        let rtl = crate::look(ui).rtl;
        let own = Rect::from_min_size(rect.min, size);
        // A child that fits keeps room for its shadow past the edge; one that sticks out is cut at it.
        let (roomy, exact) = (
            ui.clip_rect().intersect(own.expand(SHADOW_ROOM)),
            ui.clip_rect().intersect(own),
        );
        for (i, (child, r)) in self.children.iter_mut().zip(rects).enumerate() {
            if !(r.min.x.is_finite()
                && r.min.y.is_finite()
                && r.max.x.is_finite()
                && r.max.y.is_finite())
            {
                continue;
            }
            let mut r = r.translate(rect.min.to_vec2());
            if rtl {
                // (Turned over inside this container only: a container inside it turns its own.)
                let x = rect.left() + rect.left() + size.x - r.right();
                r = Rect::from_min_size(pos2(x, r.top()), r.size());
            }
            let mut inner = ui.new_child(UiBuilder::new().max_rect(r).id_salt(i));
            inner.set_clip_rect(if own.expand(0.5).contains_rect(r) {
                roomy
            } else {
                exact
            });
            child.show(&mut inner, id.with(i), r);
        }
    }

    /// In a plain egui layout: the width it has, the height it needs.
    fn show_in(mut self, ui: &mut Ui) -> Response {
        let id = match self.salt {
            Some(salt) => ui.make_persistent_id(("photophore flex", salt)),
            None => ui.next_auto_id(),
        };
        let width = ui.available_width();
        let width = if width.is_finite() {
            width.max(0.0)
        } else {
            0.0
        };
        let (size, _) = self.lay(
            ui,
            id,
            Size {
                width: Some(width),
                height: None,
            },
            Some(width),
        );
        let (rect, response) = ui.allocate_exact_size(vec2(width, size.y), Sense::hover());
        if ui.is_rect_visible(rect) {
            self.show(ui, id, rect);
        }
        response
    }
}

macro_rules! containers {
    ($($name:ident, $column:expr, $doc:literal;)*) => {$(
        #[doc = $doc]
        pub struct $name<'a>(Flex<'a>);

        impl<'a> $name<'a> {
            pub fn new() -> Self {
                Self(Flex::new($column))
            }
            /// The space between children (and between the rows of a wrapping row).
            pub fn gap(mut self, gap: Space) -> Self {
                self.0.gap = gap;
                self
            }
            /// The same space inside every edge.
            pub fn padding(mut self, padding: Space) -> Self {
                self.0.padding = (padding, padding);
                self
            }
            /// Space inside the left and right edges, and inside the top and bottom.
            pub fn padding_xy(mut self, x: Space, y: Space) -> Self {
                self.0.padding = (x, y);
                self
            }
            /// Where the children stand across it.
            pub fn align(mut self, align: Align) -> Self {
                self.0.align = align;
                self
            }
            /// How the children are spread along it.
            pub fn justify(mut self, justify: Justify) -> Self {
                self.0.justify = justify;
                self
            }
            /// What tells it from others beside it, where their order may change.
            pub fn id_salt(mut self, salt: impl std::hash::Hash) -> Self {
                use std::hash::Hasher;
                let mut h = std::collections::hash_map::DefaultHasher::new();
                salt.hash(&mut h);
                self.0.salt = Some(h.finish());
                self
            }
            // (`add` as egui's `ui.add`: a builder step, not the `+` operator.)
            #[allow(clippy::should_implement_trait)]
            pub fn add(mut self, piece: impl Piece + 'a) -> Self {
                self.0.add(piece, None);
                self
            }
            /// A child, with how it takes part given here rather than by the child.
            pub fn add_item(mut self, piece: impl Piece + 'a, item: Item) -> Self {
                self.0.add(piece, Some(item));
                self
            }
            /// In a plain egui layout: takes the available width and the height it needs, and draws.
            pub fn show(self, ui: &mut Ui) -> Response {
                self.0.show_in(ui)
            }
        }

        impl Default for $name<'_> {
            fn default() -> Self {
                Self::new()
            }
        }

        impl Piece for $name<'_> {
            fn measure(&mut self, ui: &Ui, id: Id, max: Vec2) -> Vec2 {
                self.0.measure(ui, id, max)
            }
            fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
                self.0.show(ui, id, rect)
            }
        }
    )*};
}

containers! {
    Row, false, "Children side by side, from the side the interface starts from.";
    Column, true, "Children one under the other.";
}

impl Row<'_> {
    /// A row whose children flow onto new rows when it is too narrow for them.
    pub fn wrapping() -> Self {
        let mut row = Self::new();
        row.0.wrap = true;
        row
    }
    /// Narrower than `width`, it lays its children one under the other.
    pub fn stack_below(mut self, width: f32) -> Self {
        self.0.stack_below = Some(width);
        self
    }
}
