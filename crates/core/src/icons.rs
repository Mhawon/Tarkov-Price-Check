//! Pack d'icônes d'objets, intégré à l'exécutable pour ne pas les télécharger une à une.
//!
//! Format : `TPCI`, nombre d'entrées (u32 LE), puis pour chaque entrée triée par identifiant :
//! identifiant (24 octets ASCII), début et longueur des données (u32 LE) ; enfin les images.

const MAGIC: &[u8; 4] = b"TPCI";
const ID_LEN: usize = 24;
const ENTRY_LEN: usize = ID_LEN + 8;

/// Vue sur un pack ; un pack vide ou abîmé ne contient simplement aucune icône.
#[derive(Debug, Clone, Copy, Default)]
pub struct IconPack<'a> {
    index: &'a [u8],
    data: &'a [u8],
}

impl<'a> IconPack<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        let parse = || {
            let count = u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?) as usize;
            let end = 8 + count.checked_mul(ENTRY_LEN)?;
            (bytes.get(..4)? == MAGIC).then_some(())?;
            Some(Self {
                index: bytes.get(8..end)?,
                data: &bytes[end..],
            })
        };
        parse().unwrap_or_default()
    }

    pub fn len(&self) -> usize {
        self.index.len() / ENTRY_LEN
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, id: &str) -> Option<&'a [u8]> {
        let entry = |i: usize| &self.index[i * ENTRY_LEN..(i + 1) * ENTRY_LEN];
        let (mut low, mut high) = (0, self.len());
        while low < high {
            let mid = (low + high) / 2;
            let e = entry(mid);
            match e[..ID_LEN].cmp(id.as_bytes()) {
                std::cmp::Ordering::Less => low = mid + 1,
                std::cmp::Ordering::Greater => high = mid,
                std::cmp::Ordering::Equal => {
                    let u32_at = |o: usize| u32::from_le_bytes(e[o..o + 4].try_into().unwrap());
                    let start = u32_at(ID_LEN) as usize;
                    return self.data.get(start..start + u32_at(ID_LEN + 4) as usize);
                }
            }
        }
        None
    }
}

/// Construit un pack. Les identifiants qui ne font pas 24 caractères ASCII sont ignorés.
pub fn build(mut icons: Vec<(String, Vec<u8>)>) -> Vec<u8> {
    icons.retain(|(id, _)| id.len() == ID_LEN && id.is_ascii());
    icons.sort_by(|a, b| a.0.cmp(&b.0));
    icons.dedup_by(|a, b| a.0 == b.0);
    let mut out = MAGIC.to_vec();
    out.extend((icons.len() as u32).to_le_bytes());
    let mut offset = 0u32;
    for (id, data) in &icons {
        out.extend(id.as_bytes());
        out.extend(offset.to_le_bytes());
        out.extend((data.len() as u32).to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in icons {
        out.extend(data);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let a = "5447a9cd4bdc2dbd208b4567".to_owned();
        let b = "544a38634bdc2d58388b4568".to_owned();
        let pack = build(vec![
            (a.clone(), b"aaa".to_vec()),
            (b.clone(), b"bbbb".to_vec()),
            ("trop-court".to_owned(), b"x".to_vec()),
        ]);
        let pack = IconPack::new(&pack);
        assert_eq!(pack.len(), 2);
        assert_eq!(pack.get(&a), Some(&b"aaa"[..]));
        assert_eq!(pack.get(&b), Some(&b"bbbb"[..]));
        assert_eq!(pack.get("000000000000000000000000"), None);
    }

    #[test]
    fn empty_or_broken() {
        assert!(IconPack::new(&[]).is_empty());
        assert!(IconPack::new(b"TPCI\xff\xff\xff\xff").is_empty());
        assert_eq!(IconPack::new(b"nope").get("x"), None);
    }
}
