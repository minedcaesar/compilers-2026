use logos::Span;
use crate::source_map::SourceMap;
pub enum Severity {Error,Warning,Note}
pub struct Label { pub span: Span, pub msg: String }
pub struct Diagnostic{
    pub severity : Severity,
    pub message : String,
    pub primary: Label,
    pub secondary: Vec<Label>,
    pub suggestion: Option<String>    
}
impl Diagnostic{
    pub fn error(msg:impl Into<String>,span:Span,label:impl Into<String>) -> Self{
        Self{
            severity:Severity::Error,
            message:msg.into(),
            primary:Label{span:span,msg:label.into()},
            secondary:vec![],
            suggestion:None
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

pub fn render(d: &Diagnostic,map: &SourceMap, file: &str){
    let (line,column) = map.get_span_location(&d.primary.span);
    let _width = d.primary.span.len();
    let line_text = map.get_code_line(line);
    let width = line.to_string().len();   // digits in the line number
    let margin = " ".repeat(width);
    let column_spacing = " ".repeat(column-1);
    eprintln!("error: {}", d.message);
    eprintln!("{margin}--> {file}:{line}:{column}");
    eprintln!("{margin} |");
    eprintln!("{line:>width$} | {line_text}");
    eprintln!("{margin} |{column_spacing} ^s {}", d.primary.msg);
    }