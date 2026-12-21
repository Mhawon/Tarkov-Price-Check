//! Repère la fenêtre d'inspection d'un objet à l'écran et lit son titre.
//! Aucune dépendance à Windows : l'image est fournie par l'appelant.

pub mod detect;
pub mod frame;
pub mod ocr;

pub use detect::{TitleBar, find_title_bars};
pub use frame::{Frame, PixelFormat, TitleImage};
pub use ocr::{OcrError, Reader, Text};
