//! OfficinaPDF's mark, drawn from the app icon's SVG. The pictures come from the framework's SVG source, which bounds
//! the decode and draws nothing for bytes it cannot read. (This fork ships none of the upstream brand's logos.)

use craft::ui::contract::Show as _;
use craft::ui::display::{Picture, PictureSize};

pub(crate) const MARK: &[u8] = include_bytes!("../../../assets/app-icon/pdfcraft.svg");

/// The square OfficinaPDF mark at `size`.
pub(crate) fn mark(ui: &mut egui::Ui, size: PictureSize) {
    let _ = Picture::svg("OfficinaPDF".to_string(), MARK).extent(size).show(ui);
}
