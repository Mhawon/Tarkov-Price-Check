//! Lecture d'une ligne de texte avec PP-OCRv6 small (reconnaissance seule).

use std::path::Path;

use rten::Model;
use rten_tensor::prelude::*;
use rten_tensor::{NdTensor, NdTensorView};

use crate::frame::TitleImage;

const HEIGHT: usize = 48;
const MAX_WIDTH: usize = 3200;

#[derive(Debug, thiserror::Error)]
pub enum OcrError {
    #[error("modèle OCR illisible : {0}")]
    Model(String),
    #[error("fichier du modèle OCR : {0}")]
    Io(#[from] std::io::Error),
    #[error("échec de la lecture : {0}")]
    Run(String),
    #[error("le modèle attend {expected} caractères, le dictionnaire en fournit {actual}")]
    Dictionary { expected: usize, actual: usize },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Text {
    pub text: String,
    /// Confiance moyenne, de 0 à 1.
    pub confidence: f32,
}

pub struct Reader {
    model: Model,
    /// Classe 0 = « rien » (CTC), puis le dictionnaire, puis l'espace.
    classes: Vec<String>,
}

impl Reader {
    pub fn from_files(
        model: impl AsRef<Path>,
        dictionary: impl AsRef<Path>,
    ) -> Result<Self, OcrError> {
        Self::new(std::fs::read(model)?, &std::fs::read_to_string(dictionary)?)
    }

    /// `dictionary` : un caractère par ligne.
    pub fn new(model: Vec<u8>, dictionary: &str) -> Result<Self, OcrError> {
        let classes = std::iter::once("")
            .chain(dictionary.lines())
            .chain(std::iter::once(" "))
            .map(str::to_owned)
            .collect();
        Ok(Self {
            model: Model::load(model).map_err(|e| OcrError::Model(e.to_string()))?,
            classes,
        })
    }

    pub fn read(&self, image: &TitleImage) -> Result<Text, OcrError> {
        if image.width == 0 || image.height == 0 {
            return Ok(Text {
                text: String::new(),
                confidence: 0.0,
            });
        }
        let run_error = |e: &dyn std::fmt::Display| OcrError::Run(e.to_string());
        let input = prepare(image);
        let output = self
            .model
            .run_one(input.view().into(), None)
            .map_err(|e| run_error(&e))?;
        let output: NdTensor<f32, 3> = output.try_into().map_err(|e| run_error(&e))?;
        if output.size(2) != self.classes.len() {
            return Err(OcrError::Dictionary {
                expected: output.size(2),
                actual: self.classes.len(),
            });
        }
        Ok(self.decode(output.slice(0)))
    }

    /// Décodage CTC : on retire les répétitions et les « rien ».
    fn decode(&self, scores: NdTensorView<f32, 2>) -> Text {
        let (mut text, mut total, mut count, mut previous) = (String::new(), 0.0, 0u16, 0);
        for step in 0..scores.size(0) {
            let (class, score) = scores.slice(step).iter().copied().enumerate().fold(
                (0, f32::MIN),
                |best, (class, score)| {
                    if score > best.1 { (class, score) } else { best }
                },
            );
            if class != 0 && class != previous {
                text.push_str(&self.classes[class]);
                total += score;
                count += 1;
            }
            previous = class;
        }
        Text {
            text: text.trim().to_owned(),
            confidence: if count == 0 {
                0.0
            } else {
                total / f32::from(count)
            },
        }
    }
}

/// Met l'image à 48 pixels de haut (bilinéaire), en BGR entre -1 et 1.
fn prepare(image: &TitleImage) -> NdTensor<f32, 4> {
    let width = (image.width * HEIGHT / image.height).clamp(HEIGHT, MAX_WIDTH);
    let axis = |i: usize, size: usize, target: usize| {
        let position = ((i as f32 + 0.5) * size as f32 / target as f32 - 0.5).max(0.0);
        let low = (position as usize).min(size - 1);
        (low, (low + 1).min(size - 1), position - low as f32)
    };
    let columns: Vec<_> = (0..width).map(|x| axis(x, image.width, width)).collect();
    let rows: Vec<_> = (0..HEIGHT).map(|y| axis(y, image.height, HEIGHT)).collect();
    NdTensor::from_fn([1, 3, HEIGHT, width], |[_, channel, y, x]| {
        let ((y0, y1, fy), (x0, x1, fx)) = (rows[y], columns[x]);
        let at = |x: usize, y: usize| f32::from(image.rgb[(y * image.width + x) * 3 + 2 - channel]);
        let top = at(x0, y0) * (1.0 - fx) + at(x1, y0) * fx;
        let bottom = at(x0, y1) * (1.0 - fx) + at(x1, y1) * fx;
        (top * (1.0 - fy) + bottom * fy) / 127.5 - 1.0
    })
}
