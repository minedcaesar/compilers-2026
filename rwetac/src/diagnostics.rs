use logos::Span;
use crate::source_map::SourceMap;
use std::io::IsTerminal;
pub enum Severity {Error,Warning,Note}
pub struct Label { pub span: Span, pub msg: String }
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
    let w = d.primary.span.len();
    let line_text = map.get_code_line(line);
    let width = line.to_string().len();   // digits in the line number
    let margin = " ".repeat(width);
    let column_spacing = " ".repeat(column-1);
    let carets = "^".repeat(w);

    // Colour only when stderr is a terminal, not when it's saved to a file
    let color = std::io::stderr().is_terminal();
    let red = |t: &str| paint(t, "1;31", color);
    let blue = |t: &str| paint(t, "1;34", color);

    eprintln!("{}: {}", red("error"), d.message);
    eprintln!("{margin}{} {file}:{line}:{column}", blue("-->"));
    eprintln!("{margin} {}", blue("|"));
    eprintln!("{} {} {line_text}", blue(&format!("{line:>width$}")), blue("|"));
    eprintln!("{margin} {}{column_spacing} {}", blue("|"), red(&format!("{carets} {}", d.primary.msg)));
    if std::env::var("DEBUG_DIAG").is_ok() {
    eprintln!("  (created at {})", d.created_at);
}
    }