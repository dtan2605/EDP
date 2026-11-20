//! edp-core: kiểu dữ liệu dùng chung. Không I/O, không GPU.
pub mod image;
pub mod layers;
pub mod mask_resolve;
pub mod output_space;
pub mod recipe;

pub use image::ImageBuf;
pub use mask_resolve::Guide;
pub use layers::{check_supported, needs_ai_masks, needs_guide, Layer, LayerAdjust, LayerMask, LayerMasks, Mask, MaskType, Stroke, StrokeMode, SubjectMasks, MAX_LAYERS};
pub use output_space::OutputSpace;
pub use recipe::{Base, ClampedField, Curve, Lut, Recipe, ThemeRef, Tone};
