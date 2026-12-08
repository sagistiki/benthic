//! Information: the table and the long list (row 34); charts and number tiles (row 42).

mod chart;
mod stat;
mod table;

pub use chart::{BarChart, LineChart, series_colour};
pub use stat::Stat;
pub use table::{Cell, Column, ColumnKind, Order, Table, TableLook, TableResponse};
