//! Components, each built only from the tokens. Each returns an [`rune::El`]; the app adds what
//! happens on press with `.on_press(..)` (Segmented takes a callback, since it has a press per
//! option).

pub mod button;
pub mod card;
pub mod chip;
pub mod date_time;
pub mod float;
pub mod hover_card;
pub mod offer;
pub mod shelf;
pub mod meter;
pub mod pick;
pub mod choice_row;
pub mod caret;
pub mod input;
pub mod segmented;
pub mod menu;
pub mod row_tool;
pub mod select;
pub mod switch;
pub mod timeline;

pub use button::{Button, Kind};
pub use card::card;
pub use chip::Chip;
pub use date_time::date_time;
pub use float::Float;
pub use hover_card::hover_card;
pub use offer::Offer;
pub use shelf::{marked, shelf};
pub use pick::pick;
pub use choice_row::{ChoiceRow, ChoiceTile};
pub use caret::{Shape, caret};
pub use input::{Look, input};
pub use segmented::{segmented, segmented_fill};
pub use segmented::Look as SegmentedLook;
pub use menu::{Menu, MenuItem, Placement, menu};
pub use row_tool::RowTool;
pub use select::{AsChoice, Choice, Trigger, select};
pub use switch::switch;
pub use timeline::{Block, BlockStyle, Lane, Timeline};

