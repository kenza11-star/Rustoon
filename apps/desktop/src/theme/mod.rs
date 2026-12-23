//! Colors shared by the views.

use gpui::{Rgba, rgb};
use rustoon_core::Background;

pub fn background() -> Rgba {
    rgb(0x15120f)
}
pub fn panel() -> Rgba {
    rgb(0x221d1a)
}
pub fn hover() -> Rgba {
    rgb(0x332a25)
}
pub fn text() -> Rgba {
    rgb(0xede0d9)
}
pub fn muted() -> Rgba {
    rgb(0xa8988f)
}
pub fn accent() -> Rgba {
    rgb(0xffb693)
}
pub fn error() -> Rgba {
    rgb(0xff8a80)
}

pub fn reader_background(choice: Background) -> Rgba {
    match choice {
        Background::Black => rgb(0x000000),
        Background::Gray => rgb(0x303030),
        Background::White => rgb(0xffffff),
    }
}
