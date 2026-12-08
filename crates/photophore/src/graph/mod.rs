//! The node graph (row 43, Band): a canvas that pans and zooms, nodes the app describes (a
//! raised card with its title on a band of its kind's colour, and a row for each thing going in
//! or out), and wires between their ports. The graph is the app's: every frame it describes
//! the nodes and wires, and the graph asks for changes (`Change`) which the app makes.

mod draw;
mod editor;
mod geometry;

pub use editor::{Change, Chosen, End, Graph, GraphResponse, Node, NodeId, Port, View, Wire};
