//! The image files of one work card, for the `srcset` attribute.

/// The widths of the smaller copies of a work card image, in pixels. Each copy
/// is a file next to the full image, with the width in its name:
/// `work-reddit.webp` has `work-reddit-760.webp` and `work-reddit-1140.webp`.
///
/// - 760: the desktop image panel on a screen with one device pixel per CSS
///   pixel.
/// - 1140: a phone. Its image is about 350 CSS pixels wide, on a screen with
///   three device pixels per CSS pixel.
///
/// A new work image needs both copies in `public/images/`.
const SMALLER_WIDTHS: [u32; 2] = [760, 1140];

/// The `srcset` value for the work card image at `path`, which is
/// `full_width` pixels wide. The browser picks the smallest file that is
/// sharp enough for the screen.
///
/// A path without a file extension has no smaller copies, so the value names
/// only the full image.
pub(crate) fn work_image_srcset(path: &str, full_width: u32) -> String {
    let full = format!("{path} {full_width}w");
    let Some((stem, extension)) = path.rsplit_once('.') else {
        return full;
    };
    let mut files: Vec<String> = SMALLER_WIDTHS
        .iter()
        .map(|width| format!("{stem}-{width}.{extension} {width}w"))
        .collect();
    files.push(full);
    files.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_srcset_names_each_copy_with_its_width() {
        assert_eq!(
            work_image_srcset("/images/work-reddit.webp", 1520),
            "/images/work-reddit-760.webp 760w, /images/work-reddit-1140.webp 1140w, /images/work-reddit.webp 1520w"
        );
    }

    #[test]
    fn a_path_without_an_extension_names_only_the_full_image() {
        assert_eq!(
            work_image_srcset("/images/work", 1520),
            "/images/work 1520w"
        );
    }

    #[test]
    fn every_work_image_has_its_smaller_copies() {
        for name in ["reddit", "sword", "moss", "flowlab"] {
            for width in SMALLER_WIDTHS {
                let file = format!(
                    "{}/public/images/work-{name}-{width}.webp",
                    env!("CARGO_MANIFEST_DIR")
                );
                assert!(
                    std::path::Path::new(&file).is_file(),
                    "missing image file {file}"
                );
            }
        }
    }
}
