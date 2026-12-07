use logos::Span;
use crate::source_map::SourceMap;
use std::io::IsTerminal;
#[derive(Debug)]
pub enum Severity {Error,Warning,Note}
#[derive(Debug)]
pub struct Label { pub span: Span, pub msg: String }
#[derive(Debug)]
pub struct Diagnostic{
    pub severity : Severity,
    pub message : String,
    pub primary: Label,
    pub secondary: Vec<Label>,
    pub suggestion: Option<String>,
    pub created_at: &'static std::panic::Location<'static>,
}
impl Diagnostic{
    #[track_caller]
    pub fn error(msg:impl Into<String>,span:Span,label:impl Into<String>) -> Self{
        Self{
            severity:Severity::Error,
            message:msg.into(),
            primary:Label{span:span,msg:label.into()},
            secondary:vec![],
            suggestion:None,
            created_at: std::panic::Location::caller()
            //To Do Suggestions;
        }
    }
    pub fn warning(msg:impl Into<String>,span:Span,label:impl Into<String>) -> Self{
        Self{
            severity:Severity::Warning,
            message:msg.into(),
            primary:Label{span:span,msg:label.into()},
            secondary:vec![],
            suggestion:None,
            created_at: std::panic::Location::caller()
            //To Do Suggestions;
        }
    }
    pub fn add_secondary(mut self,span:Span,msg: impl Into<String>) -> Self{
        self.secondary.push(Label{span:span,msg:msg.into()});
        self
    }
    pub fn add_suggestion(mut self,msg:impl Into<String>) -> Self{
        self.suggestion=Some(msg.into());
        self
    }
}   

/// Wraps `text` in an ANSI colour code if `color` is true, e.g. "1;31" = bold red.
fn paint(text: &str, code: &str, color: bool) -> String {
    if color {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text.to_string()
    }
}

pub fn render(d: &Diagnostic,map: &SourceMap, file: &str){
    let (line,column) = map.get_span_location(&d.primary.span);

    // The margin has to fit the largest line number of all the labels
    let largest_line = d
        .secondary
        .iter()
        .map(|l| map.get_span_location(&l.span).0)
        .fold(line, usize::max);
    let width = largest_line.to_string().len();   // digits in the line number
    let margin = " ".repeat(width);

    // Colour only when stderr is a terminal, not when it's saved to a file
    let color = std::io::stderr().is_terminal();
    let red = |t: &str| paint(t, "1;31", color);
    let blue = |t: &str| paint(t, "1;34", color);

    eprintln!("{}: {}", red("error"), d.message);
    eprintln!("{margin}{} {file}:{line}:{column}", blue("-->"));
    eprintln!("{margin} {}", blue("|"));

    // The primary label first (^, red), then each secondary label (-, blue).
    // A source line is only printed again if the label is on a different line.
    let mut last_line = None;
    let labels = std::iter::once((&d.primary, true)).chain(d.secondary.iter().map(|l| (l, false)));
    for (label, is_primary) in labels {
        let (line, column) = map.get_span_location(&label.span);
        if last_line != Some(line) {
            let line_text = map.get_code_line(line);
            eprintln!("{} {} {line_text}", blue(&format!("{line:>width$}")), blue("|"));
            last_line = Some(line);
        }
        let column_spacing = " ".repeat(column-1);
        let marks = if is_primary { "^" } else { "-" }.repeat(label.span.len().max(1));
        let text = format!("{marks} {}", label.msg);
        let text = if is_primary { red(&text) } else { blue(&text) };
        eprintln!("{margin} {}{column_spacing} {}", blue("|"), text);
    }

    if let Some(s) = &d.suggestion {
        eprintln!("{margin} {} help: {s}", blue("="));
    }
    if std::env::var("DEBUG_DIAG").is_ok() {
    eprintln!("  (created at {})", d.created_at);
}
    }