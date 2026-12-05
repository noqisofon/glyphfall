//! 罫線文字セット（単線・二重線・太線）。
//!
//! Bevyに依存しない定義だけを置く。画面への反映は `ui` モジュール側で行う。

/// 標準の日本語等幅フォント。画面の本文はこれで描く。
pub const BIZIN_FONT_PATH: &str = "fonts/BizinGothic-Regular.ttf";
/// Bizin Gothic には二重線（U+2550〜）の字形が無いため、二重線の枠だけに使う。
pub const MINT_FONT_PATH: &str = "fonts/MintMono-Regular.ttf";

/// ウィンドウ枠の罫線の種類。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoxStyle {
    #[default]
    Single,
    Double,
    Heavy,
}

/// 枠のうち、どの部分のセルか。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxPart {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Horizontal,
    Vertical,
}

impl BoxPart {
    /// `outer_cols`×`outer_rows` の枠で (col, row) が受け持つ部分。内側のセルは `None`。
    pub fn at(col: usize, row: usize, outer_cols: usize, outer_rows: usize) -> Option<Self> {
        let is_top = row == 0;
        let is_bottom = row + 1 == outer_rows;
        let is_left = col == 0;
        let is_right = col + 1 == outer_cols;

        match (is_top, is_bottom, is_left, is_right) {
            (true, _, true, _) => Some(Self::TopLeft),
            (true, _, _, true) => Some(Self::TopRight),
            (_, true, true, _) => Some(Self::BottomLeft),
            (_, true, _, true) => Some(Self::BottomRight),
            (true, false, false, false) | (false, true, false, false) => Some(Self::Horizontal),
            (false, false, true, false) | (false, false, false, true) => Some(Self::Vertical),
            _ => None,
        }
    }
}

impl BoxStyle {
    /// 単線 → 二重線 → 太線 → 単線 の順に切り替える。
    pub fn next(self) -> Self {
        match self {
            Self::Single => Self::Double,
            Self::Double => Self::Heavy,
            Self::Heavy => Self::Single,
        }
    }

    pub fn glyph(self, part: BoxPart) -> char {
        // 並びは [左上, 右上, 左下, 右下, 横, 縦]
        let set = match self {
            Self::Single => ['┌', '┐', '└', '┘', '─', '│'],
            Self::Double => ['╔', '╗', '╚', '╝', '═', '║'],
            Self::Heavy => ['┏', '┓', '┗', '┛', '━', '┃'],
        };
        set[part as usize]
    }

    /// 枠の描画に使うフォント。
    pub fn font_path(self) -> &'static str {
        match self {
            Self::Single | Self::Heavy => BIZIN_FONT_PATH,
            Self::Double => MINT_FONT_PATH,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_cycles_through_all_three() {
        let start = BoxStyle::default();
        assert_eq!(start, BoxStyle::Single);
        assert_eq!(start.next(), BoxStyle::Double);
        assert_eq!(start.next().next(), BoxStyle::Heavy);
        assert_eq!(start.next().next().next(), start);
    }

    #[test]
    fn frame_cells_map_to_glyphs_of_each_style() {
        let frame = |style: BoxStyle| -> Vec<String> {
            (0..3)
                .map(|row| {
                    (0..4)
                        .map(|col| BoxPart::at(col, row, 4, 3).map_or(' ', |p| style.glyph(p)))
                        .collect()
                })
                .collect()
        };
        assert_eq!(frame(BoxStyle::Single), ["┌──┐", "│  │", "└──┘"]);
        assert_eq!(frame(BoxStyle::Double), ["╔══╗", "║  ║", "╚══╝"]);
        assert_eq!(frame(BoxStyle::Heavy), ["┏━━┓", "┃  ┃", "┗━━┛"]);
    }
}
