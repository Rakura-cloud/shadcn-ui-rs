//! shadcn/ui `AspectRatio`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/aspect-ratio.tsx`
//! (Radix's `AspectRatio`: a box whose height follows its width).

use rune::{El, el};

pub struct AspectRatio {
    ratio: f32,
    children: Vec<El>,
}

impl AspectRatio {
    /// `ratio` is width over height: `16.0 / 9.0`.
    pub fn new(ratio: f32) -> AspectRatio {
        AspectRatio { ratio, children: Vec::new() }
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Fills its parent's width; the height follows. Children stretch to fill it.
    pub fn build(self) -> El {
        let mut root = el().w_full().aspect_ratio(self.ratio);
        for child in self.children {
            root = root.child(child);
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds() {
        let _ = AspectRatio::new(16.0 / 9.0).child(el().w_full().h_full()).build();
    }
}
