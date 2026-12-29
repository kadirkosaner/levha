//! A small Markdown reader for card descriptions and comments.
//!
//! It covers what people write in notes: headings, bullet and numbered
//! lists, task boxes, quotes, code, rules, **bold**, *italic*, `code`,
//! [links](https://…), bare web addresses, and [[Card title]] links to other
//! cards. Each line is kept as its own line, the way people expect from a
//! notes field, instead of being folded into paragraphs.

use eframe::egui::{self, Color32, CursorIcon, FontId, Frame, Margin, RichText, Sense, Stroke};

use crate::theme::Palette;
use crate::widgets::semibold;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading(u8, String),
    Line(String),
    Bullet {
        depth: usize,
        text: String,
    },
    Numbered {
        depth: usize,
        number: String,
        text: String,
    },
    /// `line` is the source line, so a click can tick the box in the text.
    Task {
        depth: usize,
        done: bool,
        text: String,
        line: usize,
    },
    Quote(String),
    Code(String),
    Rule,
    Blank,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Link { text: String, url: String },
    Card(String),
}

/// What the person clicked in rendered Markdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Click {
    Url(String),
    Card(String),
    /// Tick or untick the task box on this source line.
    ToggleTask(usize),
}

pub fn parse(source: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut code: Option<Vec<&str>> = None;
    for (index, raw) in source.lines().enumerate() {
        let trimmed = raw.trim_start();
        if trimmed.starts_with("```") {
            match code.take() {
                Some(lines) => blocks.push(Block::Code(lines.join("\n"))),
                None => code = Some(Vec::new()),
            }
            continue;
        }
        if let Some(lines) = code.as_mut() {
            lines.push(raw);
            continue;
        }
        let depth = (raw.len() - trimmed.len()) / 2;
        let block = if trimmed.is_empty() {
            Block::Blank
        } else if let Some((level, text)) = heading(trimmed) {
            Block::Heading(level, text.to_owned())
        } else if is_rule(trimmed) {
            Block::Rule
        } else if let Some(text) = trimmed.strip_prefix('>') {
            Block::Quote(text.trim_start().to_owned())
        } else if let Some((done, text)) = task(trimmed) {
            Block::Task {
                depth,
                done,
                text: text.to_owned(),
                line: index,
            }
        } else if let Some(text) = ["- ", "* ", "+ "]
            .iter()
            .find_map(|m| trimmed.strip_prefix(m))
        {
            Block::Bullet {
                depth,
                text: text.to_owned(),
            }
        } else if let Some((number, text)) = numbered(trimmed) {
            Block::Numbered {
                depth,
                number: number.to_owned(),
                text: text.to_owned(),
            }
        } else {
            Block::Line(trimmed.to_owned())
        };
        blocks.push(block);
    }
    // An unclosed fence still shows what was typed.
    if let Some(lines) = code {
        blocks.push(Block::Code(lines.join("\n")));
    }
    while blocks.last() == Some(&Block::Blank) {
        blocks.pop();
    }
    blocks
}

fn heading(line: &str) -> Option<(u8, &str)> {
    let hashes = line.chars().take_while(|c| *c == '#').count();
    if (1..=3).contains(&hashes) {
        line[hashes..]
            .strip_prefix(' ')
            .map(|text| (hashes as u8, text.trim()))
    } else {
        None
    }
}

fn is_rule(line: &str) -> bool {
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    compact.len() >= 3
        && (compact.chars().all(|c| c == '-')
            || compact.chars().all(|c| c == '*')
            || compact.chars().all(|c| c == '_'))
}

fn task(line: &str) -> Option<(bool, &str)> {
    let rest = ["- ", "* ", "+ "]
        .iter()
        .find_map(|m| line.strip_prefix(m))?;
    for (marker, done) in [("[ ] ", false), ("[x] ", true), ("[X] ", true)] {
        if let Some(text) = rest.strip_prefix(marker) {
            return Some((done, text));
        }
    }
    match rest {
        "[ ]" => Some((false, "")),
        "[x]" | "[X]" => Some((true, "")),
        _ => None,
    }
}

fn numbered(line: &str) -> Option<(&str, &str)> {
    let digits = line.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 || digits > 4 {
        return None;
    }
    let rest = &line[digits..];
    rest.strip_prefix(". ")
        .or_else(|| rest.strip_prefix(") "))
        .map(|text| (&line[..digits], text))
}

/// Splits a line into styled pieces. Markers without a partner stay as text.
pub fn inlines(text: &str) -> Vec<Inline> {
    let mut out = Vec::new();
    let mut plain = String::new();
    let mut rest = text;
    let flush = |plain: &mut String, out: &mut Vec<Inline>| {
        if !plain.is_empty() {
            out.push(Inline::Text(std::mem::take(plain)));
        }
    };
    while let Some(c) = rest.chars().next() {
        let found = if let Some(after_open) = rest.strip_prefix("[[") {
            closing(after_open, "]]")
                .map(|(inner, after)| (Inline::Card(inner.trim().to_owned()), after))
        } else if let Some(after_open) = rest.strip_prefix("**") {
            closing(after_open, "**").map(|(inner, after)| (Inline::Bold(inner.to_owned()), after))
        } else if c == '`' {
            closing(&rest[1..], "`").map(|(inner, after)| (Inline::Code(inner.to_owned()), after))
        } else if c == '*' || (c == '_' && plain.chars().last().is_none_or(char::is_whitespace)) {
            let marker = if c == '*' { "*" } else { "_" };
            closing(&rest[1..], marker)
                .filter(|(inner, _)| !inner.starts_with(' '))
                .map(|(inner, after)| (Inline::Italic(inner.to_owned()), after))
        } else if c == '[' {
            // A link's text has no "]" in it; "[draft] see [docs](…)" links
            // only "docs".
            closing(&rest[1..], "](")
                .filter(|(label, _)| !label.contains(']'))
                .and_then(|(label, after)| {
                    closing(after, ")").map(|(url, after)| {
                        (
                            Inline::Link {
                                text: label.to_owned(),
                                url: url.trim().to_owned(),
                            },
                            after,
                        )
                    })
                })
        } else if (rest.starts_with("https://") || rest.starts_with("http://"))
            && plain
                .chars()
                .last()
                .is_none_or(|c| c.is_whitespace() || c == '(')
        {
            let end = rest.find(|c: char| c.is_whitespace()).unwrap_or(rest.len());
            // A closing bracket or full stop right after an address isn't part of it.
            let url = rest[..end].trim_end_matches(['.', ',', ')', ';', ':', '!', '?']);
            Some((
                Inline::Link {
                    text: url.to_owned(),
                    url: url.to_owned(),
                },
                &rest[url.len()..],
            ))
        } else {
            None
        };
        match found {
            Some((inline, after)) if !matches!(&inline, Inline::Card(t) if t.is_empty()) => {
                flush(&mut plain, &mut out);
                out.push(inline);
                rest = after;
            }
            _ => {
                plain.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    flush(&mut plain, &mut out);
    out
}

/// The text before `marker` (if it is not empty) and what follows the marker.
fn closing<'a>(text: &'a str, marker: &str) -> Option<(&'a str, &'a str)> {
    let end = text.find(marker)?;
    (end > 0).then(|| (&text[..end], &text[end + marker.len()..]))
}

/// Ticks or unticks the task box on `line` of `source`.
pub fn toggle_task(source: &str, line: usize) -> String {
    let mut lines: Vec<String> = source.lines().map(str::to_owned).collect();
    if let Some(text) = lines.get_mut(line) {
        // Only the box right after the list marker, never a "[ ]" later in
        // the text of the item.
        let indent = text.len() - text.trim_start().len();
        let at = indent + 2;
        let marker = text.get(indent..at);
        let task = matches!(marker, Some("- " | "* " | "+ "));
        if task {
            let next = match text.get(at..at + 3) {
                Some("[ ]") => Some("[x]"),
                Some("[x]" | "[X]") => Some("[ ]"),
                _ => None,
            };
            if let Some(next) = next {
                text.replace_range(at..at + 3, next);
            }
        }
    }
    let mut out = lines.join("\n");
    if source.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// How rendered text looks and behaves.
pub struct Style<'a> {
    pub p: Palette,
    pub size: f32,
    /// Whether a `[[Card title]]` names a card in this project.
    pub card_exists: &'a dyn Fn(&str) -> bool,
    pub missing_card_hint: &'a str,
}

/// Draws Markdown and returns what was clicked, if anything.
pub fn show(ui: &mut egui::Ui, source: &str, style: &Style) -> Option<Click> {
    let mut click = None;
    let p = style.p;
    ui.spacing_mut().item_spacing.y = 4.0;
    for block in parse(source) {
        match block {
            Block::Heading(level, text) => {
                ui.add_space(if level == 1 { 6.0 } else { 3.0 });
                let size = match level {
                    1 => style.size + 5.0,
                    2 => style.size + 3.0,
                    _ => style.size + 1.0,
                };
                line(
                    ui,
                    &text,
                    style,
                    FontId::new(size, semibold(size).family),
                    p.ink,
                    &mut click,
                );
            }
            Block::Line(text) => {
                line(
                    ui,
                    &text,
                    style,
                    FontId::proportional(style.size),
                    p.ink,
                    &mut click,
                );
            }
            Block::Bullet { depth, text } => {
                item(ui, depth, Marker::Text("•"), &text, style, &mut click);
            }
            Block::Numbered {
                depth,
                number,
                text,
            } => {
                item(
                    ui,
                    depth,
                    Marker::Text(&format!("{number}.")),
                    &text,
                    style,
                    &mut click,
                );
            }
            Block::Task {
                depth,
                done,
                text,
                line,
            } => {
                if item(ui, depth, Marker::Task(done), &text, style, &mut click) {
                    click = Some(Click::ToggleTask(line));
                }
            }
            Block::Quote(text) => {
                let response = Frame::new()
                    .inner_margin(Margin {
                        left: 12,
                        right: 0,
                        top: 2,
                        bottom: 2,
                    })
                    .show(ui, |ui| {
                        line(
                            ui,
                            &text,
                            style,
                            FontId::proportional(style.size),
                            p.text_secondary,
                            &mut click,
                        );
                    })
                    .response;
                let rect = response.rect;
                ui.painter().vline(
                    rect.left() + 2.0,
                    rect.y_range(),
                    Stroke::new(3.0, p.line_strong),
                );
            }
            Block::Code(text) => {
                Frame::new()
                    .fill(p.chip)
                    .corner_radius(6)
                    .inner_margin(Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(text)
                                .monospace()
                                .size(style.size - 1.0)
                                .color(p.ink),
                        );
                    });
            }
            Block::Rule => {
                ui.add_space(2.0);
                ui.separator();
            }
            Block::Blank => {
                ui.add_space(style.size * 0.5);
            }
        }
    }
    click
}

enum Marker<'a> {
    Text(&'a str),
    Task(bool),
}

/// A list item. Returns true when its task box was clicked.
fn item(
    ui: &mut egui::Ui,
    depth: usize,
    marker: Marker,
    text: &str,
    style: &Style,
    click: &mut Option<Click>,
) -> bool {
    let p = style.p;
    let mut toggled = false;
    ui.horizontal_top(|ui| {
        ui.add_space(4.0 + depth.min(6) as f32 * 18.0);
        let done = match marker {
            Marker::Text(text) => {
                ui.add_sized(
                    [16.0, style.size + 4.0],
                    egui::Label::new(RichText::new(text).size(style.size).color(p.text_secondary)),
                );
                false
            }
            Marker::Task(done) => {
                let mut ticked = done;
                if ui.checkbox(&mut ticked, "").changed() {
                    toggled = true;
                }
                done
            }
        };
        ui.vertical(|ui| {
            let color = if done { p.text_tertiary } else { p.ink };
            line(
                ui,
                text,
                style,
                FontId::proportional(style.size),
                color,
                click,
            );
        });
    });
    toggled
}

/// One line of inline pieces, wrapping at the available width.
fn line(
    ui: &mut egui::Ui,
    text: &str,
    style: &Style,
    font: FontId,
    color: Color32,
    click: &mut Option<Click>,
) {
    let p = style.p;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for piece in inlines(text) {
            let plain = |text: String| RichText::new(text).font(font.clone()).color(color);
            match piece {
                Inline::Text(text) => {
                    ui.label(plain(text));
                }
                Inline::Bold(text) => {
                    ui.label(RichText::new(text).font(semibold(font.size)).color(color));
                }
                Inline::Italic(text) => {
                    ui.label(plain(text).italics());
                }
                Inline::Code(text) => {
                    ui.label(
                        RichText::new(text)
                            .monospace()
                            .size(font.size - 1.0)
                            .color(p.ink)
                            .background_color(p.chip),
                    );
                }
                Inline::Link { text, url } => {
                    let response = ui
                        .add(egui::Label::new(plain(text).color(p.focus)).sense(Sense::click()))
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(&url);
                    if response.clicked() {
                        *click = Some(Click::Url(url));
                    }
                }
                Inline::Card(title) => {
                    let exists = (style.card_exists)(&title);
                    let shown = plain(title.clone());
                    if exists {
                        let response = ui
                            .add(
                                egui::Label::new(shown.color(p.focus).underline())
                                    .sense(Sense::click()),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand);
                        if response.clicked() {
                            *click = Some(Click::Card(title));
                        }
                    } else {
                        ui.label(shown.color(p.text_tertiary).strikethrough())
                            .on_hover_text(crate::i18n::fill(style.missing_card_hint, &[&title]));
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_are_recognised() {
        let blocks = parse(
            "# Plan\n- milk\n  - oat\n1. call\n- [x] paid\n> note\n---\n```\nx = 1\n```\ntext\n\n",
        );
        assert_eq!(
            blocks,
            [
                Block::Heading(1, "Plan".into()),
                Block::Bullet {
                    depth: 0,
                    text: "milk".into()
                },
                Block::Bullet {
                    depth: 1,
                    text: "oat".into()
                },
                Block::Numbered {
                    depth: 0,
                    number: "1".into(),
                    text: "call".into()
                },
                Block::Task {
                    depth: 0,
                    done: true,
                    text: "paid".into(),
                    line: 4
                },
                Block::Quote("note".into()),
                Block::Rule,
                Block::Code("x = 1".into()),
                Block::Line("text".into()),
            ]
        );
    }

    #[test]
    fn inline_styles_and_links() {
        assert_eq!(
            inlines(
                "Buy **oat** milk, *soon*, see [[Shopping list]] or [site](https://a.example) `v2`"
            ),
            [
                Inline::Text("Buy ".into()),
                Inline::Bold("oat".into()),
                Inline::Text(" milk, ".into()),
                Inline::Italic("soon".into()),
                Inline::Text(", see ".into()),
                Inline::Card("Shopping list".into()),
                Inline::Text(" or ".into()),
                Inline::Link {
                    text: "site".into(),
                    url: "https://a.example".into()
                },
                Inline::Text(" ".into()),
                Inline::Code("v2".into()),
            ]
        );
    }

    #[test]
    fn bare_addresses_become_links_without_trailing_punctuation() {
        assert_eq!(
            inlines("Docs: https://example.com/a?b=1."),
            [
                Inline::Text("Docs: ".into()),
                Inline::Link {
                    text: "https://example.com/a?b=1".into(),
                    url: "https://example.com/a?b=1".into()
                },
                Inline::Text(".".into()),
            ]
        );
    }

    #[test]
    fn lone_markers_stay_text() {
        assert_eq!(
            inlines("2 * 3 = 6, a_b, [x"),
            [Inline::Text("2 * 3 = 6, a_b, [x".into())]
        );
        assert_eq!(inlines("[[]]"), [Inline::Text("[[]]".into())]);
    }

    #[test]
    fn only_the_box_after_the_marker_toggles() {
        assert_eq!(toggle_task("- [x] fill form [ ]", 0), "- [ ] fill form [ ]");
        assert_eq!(toggle_task("  * [ ] şey [x]", 0), "  * [x] şey [x]");
        assert_eq!(toggle_task("plain [ ] text", 0), "plain [ ] text");
    }

    #[test]
    fn an_earlier_bracket_does_not_swallow_a_link() {
        assert_eq!(
            inlines("[draft] see [docs](https://x.y)"),
            [
                Inline::Text("[draft] see ".into()),
                Inline::Link {
                    text: "docs".into(),
                    url: "https://x.y".into()
                },
            ]
        );
    }

    #[test]
    fn task_boxes_toggle_in_the_source() {
        let source = "Shopping\n- [ ] milk\n- [x] eggs\n";
        assert_eq!(toggle_task(source, 1), "Shopping\n- [x] milk\n- [x] eggs\n");
        assert_eq!(toggle_task(source, 2), "Shopping\n- [ ] milk\n- [ ] eggs\n");
        assert_eq!(toggle_task(source, 9), source);
    }
}
