//! Repérage de la barre de titre : une bande de couleur unie, une loupe claire à gauche
//! et une croix rouge à droite. Toutes les tailles sont relatives à la hauteur de la bande,
//! donc rien ne dépend de la résolution.

use crate::frame::{Frame, TitleImage};

/// Fond de la barre. Celui des conteneurs ouverts est (34, 35, 36).
const BAR: [u8; 3] = [25, 27, 27];
const TOLERANCE: u8 = 4;
const BRIGHT: u8 = 90;
const MIN_RUN: usize = 200;
const MIN_HEIGHT: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleBar {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    pub title: TitleImage,
}

/// Bande en cours d'assemblage, ligne par ligne.
struct Band {
    left: usize,
    right: usize,
    top: usize,
    bottom: usize,
}

fn is_bar(p: [u8; 3]) -> bool {
    p.iter().zip(BAR).all(|(a, b)| a.abs_diff(b) <= TOLERANCE)
}

fn is_red([r, g, b]: [u8; 3]) -> bool {
    let limit = u16::from(r) * 2;
    r > 50 && u16::from(g) * 5 < limit && u16::from(b) * 5 < limit
}

fn is_bright(p: [u8; 3]) -> bool {
    p.iter().any(|&c| c > BRIGHT)
}

/// Barres de titre visibles, la plus basse d'abord.
///
/// Quand deux fenêtres se chevauchent et que leurs deux barres sont visibles, c'est
/// forcément la plus basse qui est au premier plan : sinon l'autre la recouvrirait.
pub fn find_title_bars(frame: &Frame) -> Vec<TitleBar> {
    let mut open: Vec<Band> = Vec::new();
    let mut found = Vec::new();
    for y in 0..frame.height() {
        for (left, right) in runs(frame, y) {
            // Le titre coupe la bande : seule la partie droite reste continue sur ces lignes.
            match open
                .iter_mut()
                .find(|b| b.bottom + 2 >= y && b.left < right && left < b.right)
            {
                Some(band) => {
                    band.left = band.left.min(left);
                    band.right = band.right.max(right);
                    band.bottom = y;
                }
                None => open.push(Band {
                    left,
                    right,
                    top: y,
                    bottom: y,
                }),
            }
        }
        open.retain(|band| {
            let alive = band.bottom + 2 > y;
            if !alive {
                found.extend(validate(frame, band));
            }
            alive
        });
    }
    found.extend(open.iter().filter_map(|band| validate(frame, band)));
    found.sort_by_key(|bar| std::cmp::Reverse(bar.y));
    found
}

/// Segments `[début, fin)` de la couleur de la barre, d'au moins `MIN_RUN` pixels.
/// Un segment de cette longueur contient toujours un des points sondés.
fn runs(frame: &Frame, y: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut x = 0;
    while x < frame.width() {
        if !is_bar(frame.rgb(x, y)) {
            x += MIN_RUN / 2;
            continue;
        }
        let matches = |&px: &usize| is_bar(frame.rgb(px, y));
        let left = (0..x).rev().take_while(matches).last().unwrap_or(x);
        let right = (x..frame.width()).take_while(matches).last().unwrap_or(x) + 1;
        if right - left >= MIN_RUN {
            out.push((left, right));
        }
        x = right + 1;
    }
    out
}

fn validate(frame: &Frame, band: &Band) -> Option<TitleBar> {
    let height = band.bottom - band.top + 1;
    let width = band.right - band.left;
    if height < MIN_HEIGHT || !(height * 15..height * 80).contains(&width) {
        return None;
    }
    let column = |x: usize, test: fn([u8; 3]) -> bool| {
        (band.top..=band.bottom)
            .filter(|&y| test(frame.rgb(x, y)))
            .count()
    };

    // Croix de fermeture, contre le bord droit.
    let mut cross = (band.right.saturating_sub(height * 2)
        ..(band.right + height * 2).min(frame.width()))
        .filter(|&x| column(x, is_red) * 5 >= height * 2);
    let cross_left = cross.next()?;
    if (cross.count() + 1) * 2 < height {
        return None;
    }

    // Rectangle net, et non un dégradé qui traverse cette couleur : le bord haut est continu
    // jusqu'à la croix et la marge gauche est pleine.
    let edge = (height / 10).max(2);
    let solid_top = (band.top..=band.top + edge).any(|y| {
        runs(frame, y)
            .iter()
            .any(|&(left, right)| left <= band.left + edge && right + height / 4 >= cross_left)
    });
    let solid_left =
        (band.left + edge..band.left + height / 4).all(|x| column(x, is_bar) + 2 * edge >= height);
    if !solid_top || !solid_left {
        return None;
    }

    // Loupe, puis titre.
    let title_left = band.left + height * 23 / 20;
    let title_right = cross_left.checked_sub(height / 6)?;
    if !(band.left..title_left).any(|x| column(x, is_bright) > 0) {
        return None;
    }
    let last = (title_left..title_right)
        .rev()
        .find(|&x| column(x, is_bright) > 0)?;
    let title_right = (last + 1 + height / 2).min(title_right);
    Some(TitleBar {
        x: band.left,
        y: band.top,
        width,
        height,
        title: frame.crop(title_left, band.top, title_right - title_left, height),
    })
}
