//! Printing: a project or a card as a plain page that opens in the browser
//! with its print window up. From there it goes to a printer or a PDF.

use chrono::Local;
use eframe::egui;

use crate::app::LevhaApp;
use crate::i18n::{fill, t};
use crate::markdown::{self, Block, Inline};
use crate::model::{Card, Project, format_long, schedule_text};
use crate::theme::LABEL_COLORS;
use crate::timelog::clock;

const STYLE: &str = "\
*{box-sizing:border-box}\
body{font:13px/1.45 'Segoe UI',system-ui,sans-serif;color:#18181b;margin:24px auto;max-width:900px;padding:0 24px}\
h1{font-size:22px;margin:0 0 2px}\
h2{font-size:15px;margin:22px 0 6px;padding-bottom:4px;border-bottom:1px solid #d4d4d8;break-after:avoid}\
h3{font-size:14px;margin:0}\
.sub{color:#71717a;margin:0 0 12px}\
.card{padding:8px 0 8px 22px;border-bottom:1px solid #ececef;break-inside:avoid;position:relative}\
.box{position:absolute;left:0;top:11px;width:12px;height:12px;border:1.5px solid #71717a;border-radius:3px}\
.on{background:#71717a}\
.done h3{text-decoration:line-through;color:#71717a}\
.meta{color:#52525b;font-size:12px;margin-top:2px}\
.dot{display:inline-block;width:8px;height:8px;border-radius:4px;margin:0 4px 0 0;print-color-adjust:exact;-webkit-print-color-adjust:exact}\
.label{margin-right:10px;white-space:nowrap}\
ul{list-style:none;margin:4px 0;padding:0}\
li{position:relative;padding-left:20px;margin:2px 0}\
li .box{top:3px;width:11px;height:11px}\
.note{margin:6px 0}.note p{margin:0 0 2px;min-height:.6em}\
blockquote{margin:4px 0;padding-left:10px;border-left:3px solid #d4d4d8;color:#52525b}\
pre{background:#f4f4f5;padding:8px;border-radius:6px;white-space:pre-wrap;overflow-wrap:anywhere}\
code{font-family:Consolas,monospace}\
@media print{body{margin:0;max-width:none;padding:0}}";

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// A line of a description. Links are printed as their text: on paper there
/// is nothing to click, and the page stays free of outside addresses.
fn line(text: &str) -> String {
    markdown::inlines(text)
        .into_iter()
        .map(|part| match part {
            Inline::Text(text) | Inline::Card(text) => escape(&text),
            Inline::Bold(text) => format!("<b>{}</b>", escape(&text)),
            Inline::Italic(text) => format!("<i>{}</i>", escape(&text)),
            Inline::Code(text) => format!("<code>{}</code>", escape(&text)),
            Inline::Link { text, url } if text == url => escape(&url),
            Inline::Link { text, url } => format!("{} ({})", escape(&text), escape(&url)),
        })
        .collect()
}

fn tick(done: bool) -> &'static str {
    if done {
        "<span class=\"box on\"></span>"
    } else {
        "<span class=\"box\"></span>"
    }
}

fn note(source: &str) -> String {
    let mut out = String::from("<div class=\"note\">");
    let indent = |depth: usize| depth * 18;
    for block in markdown::parse(source) {
        out += &match block {
            Block::Heading(_, text) => format!("<p><b>{}</b></p>", line(&text)),
            Block::Line(text) => format!("<p>{}</p>", line(&text)),
            Block::Bullet { depth, text } => {
                let left = indent(depth);
                format!("<p style=\"margin-left:{left}px\">• {}</p>", line(&text))
            }
            Block::Numbered {
                depth,
                number,
                text,
            } => {
                let (left, number) = (indent(depth), escape(&number));
                format!(
                    "<p style=\"margin-left:{left}px\">{number}. {}</p>",
                    line(&text)
                )
            }
            Block::Task {
                depth, done, text, ..
            } => {
                let left = indent(depth);
                let mark = if done { "☑" } else { "☐" };
                format!(
                    "<p style=\"margin-left:{left}px\">{mark} {}</p>",
                    line(&text)
                )
            }
            Block::Quote(text) => format!("<blockquote>{}</blockquote>", line(&text)),
            Block::Code(text) => format!("<pre>{}</pre>", escape(&text)),
            Block::Rule => "<hr>".to_owned(),
            Block::Blank => "<p></p>".to_owned(),
        };
    }
    out + "</div>"
}

/// Dates, priority, time and labels on one line.
fn meta(project: &Project, card: &Card) -> String {
    let today = Local::now().date_naive();
    let mut parts: Vec<String> = Vec::new();
    if card.due.is_some() {
        parts.push(escape(&schedule_text(card, today, true)));
    }
    if card.priority > 0 {
        let name = t().priority_names[usize::from(card.priority)];
        parts.push(format!("{}: {}", escape(t().priority), escape(name)));
    }
    let worked = card.worked(crate::store::now_unix());
    if worked >= 60 {
        parts.push(format!("{}: {}", escape(t().time_worked), clock(worked)));
    }
    if let Some(minutes) = card.estimate {
        let estimate = clock(i64::from(minutes) * 60);
        parts.push(format!("{}: {estimate}", escape(t().estimate)));
    }
    let labels: String = card
        .labels
        .iter()
        .filter_map(|id| project.labels.iter().find(|label| label.id == *id))
        .map(|label| {
            let index = usize::from(label.color).min(LABEL_COLORS.len() - 1);
            let [r, g, b, _] = LABEL_COLORS[index].to_array();
            let name = if label.name.is_empty() {
                t().color_names[index]
            } else {
                &label.name
            };
            format!(
                "<span class=\"label\"><span class=\"dot\" style=\"background:rgb({r},{g},{b})\"></span>{}</span>",
                escape(name)
            )
        })
        .collect();
    if !labels.is_empty() {
        parts.push(labels);
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!(
            "<div class=\"meta\">{}</div>",
            parts.join(" &nbsp;·&nbsp; ")
        )
    }
}

fn checklist(card: &Card) -> String {
    if card.checklist.is_empty() {
        return String::new();
    }
    let items: String = card
        .checklist
        .iter()
        .map(|item| format!("<li>{}{}</li>", tick(item.done), escape(&item.text)))
        .collect();
    format!("<ul>{items}</ul>")
}

fn page(title: &str, body: &str) -> String {
    // Its own style and the one line that opens the print window are all
    // the page may use, whatever a card says.
    let policy = "default-src 'none'; style-src 'unsafe-inline'; script-src 'sha256-iOKN5WzJp33gT4CEm7qlj2xz52/dSeKrTMbYRX1z4ME='";
    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\">\
         <meta http-equiv=\"Content-Security-Policy\" content=\"{policy}\">\
         <title>{}</title><style>{STYLE}</style></head><body>{body}\
         <script>{SCRIPT}</script></body></html>",
        escape(title)
    )
}

const SCRIPT: &str = "addEventListener('load',()=>print())";

/// A project's lists and cards, the archive left out.
pub(crate) fn project_page(project: &Project) -> String {
    let today = Local::now().date_naive();
    let cards = || {
        project
            .columns
            .values()
            .flat_map(|column| &column.card_ids)
            .filter_map(|id| project.cards.get(id))
    };
    let done = cards().filter(|card| card.due_done).count();
    let mut body = format!(
        "<h1>{}</h1><p class=\"sub\">{} · {}</p>",
        escape(&project.name),
        escape(&format_long(today)),
        escape(&fill(t().done_on_board, &[&done, &cards().count()]))
    );
    for column in project
        .column_order
        .iter()
        .filter_map(|id| project.columns.get(id))
    {
        let count = column.card_ids.len();
        body += &format!("<h2>{} ({count})</h2>", escape(&column.title));
        for card in column
            .card_ids
            .iter()
            .filter_map(|id| project.cards.get(id))
        {
            body += &format!(
                "<div class=\"card{}\">{}<h3>{}</h3>{}{}</div>",
                if card.due_done { " done" } else { "" },
                tick(card.due_done),
                escape(&card.title),
                meta(project, card),
                checklist(card)
            );
        }
    }
    page(&project.name, &body)
}

/// One card with everything written on it.
pub(crate) fn card_page(project: &Project, card: &Card) -> String {
    let today = Local::now().date_naive();
    let list = project
        .column_of(card.id)
        .and_then(|id| project.columns.get(&id))
        .map_or(t().archive, |column| column.title.as_str());
    let mut body = format!(
        "<h1>{}</h1><p class=\"sub\">{} · {}</p>{}",
        escape(&card.title),
        escape(&project.name),
        escape(list),
        meta(project, card)
    );
    if !card.note.trim().is_empty() {
        body += &format!("<h2>{}</h2>{}", escape(t().description), note(&card.note));
    }
    if !card.checklist.is_empty() {
        body += &format!("<h2>{}</h2>{}", escape(t().checklist), checklist(card));
    }
    let fields: String = project
        .fields
        .iter()
        .filter_map(|field| Some((field, card.fields.get(&field.id)?)))
        .map(|(field, value)| format!("<p>{}: {}</p>", escape(&field.name), escape(value)))
        .collect();
    if !fields.is_empty() {
        body += &format!(
            "<h2>{}</h2><div class=\"note\">{fields}</div>",
            escape(t().fields)
        );
    }
    if !card.comments.is_empty() {
        body += &format!("<h2>{}</h2>", escape(t().comments));
        for comment in &card.comments {
            let when = crate::card_sections::moment(comment.at, today);
            body += &format!(
                "<p class=\"sub\">{}</p>{}",
                escape(&when),
                note(&comment.text)
            );
        }
    }
    page(&card.title, &body)
}

impl LevhaApp {
    pub(crate) fn print_project(&mut self, ctx: &egui::Context, id: u64) {
        if let Some(project) = self.board.projects.get(&id) {
            let page = project_page(project);
            self.open_page(ctx, &page);
        }
    }

    pub(crate) fn print_card(&mut self, ctx: &egui::Context, project: u64, card: u64) {
        let Some(project) = self.board.projects.get(&project) else {
            return;
        };
        if let Some(card) = project.cards.get(&card) {
            let page = card_page(project, card);
            self.open_page(ctx, &page);
        }
    }

    /// The page goes beside the save file, always under one name, so what
    /// was printed doesn't pile up.
    fn open_page(&mut self, ctx: &egui::Context, page: &str) {
        let path = self.path.with_file_name("print.html");
        match std::fs::write(&path, page) {
            Ok(()) => crate::system::open_path(&path),
            Err(_) => self.note(ctx, t().print_failed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Board;

    #[test]
    fn what_a_card_says_cannot_become_part_of_the_page() {
        let mut board = Board::empty();
        let id = board.add_project("<b>Work</b>");
        let list = board.projects[&id].column_order[0];
        let title = "<script>alert(1)</script>";
        let note = "**x** <img src=x onerror=alert(1)> [a\"](javascript:alert(1))\n```\n</pre><script>\n```";
        let card = board.add_card(id, list, title, note, 0).unwrap();
        let project = &board.projects[&id];
        for page in [
            project_page(project),
            card_page(project, &project.cards[&card]),
        ] {
            assert_eq!(page.matches("<script>").count(), 1, "only our own");
            assert!(!page.contains("<img"));
            assert!(!page.contains("href"));
            assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        }
        assert!(card_page(project, &project.cards[&card]).contains("<b>x</b>"));
    }
}
