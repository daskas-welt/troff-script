use crate::domain::model::{is_fade_in_text, Element, ElementKind, Paper, Script};
use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub struct ExportResult {
    pub troff_path: PathBuf,
    pub pdf_path: PathBuf,
}

pub fn export_pdf(script: &Script, out_pdf: &Path) -> Result<ExportResult> {
    let troff = render_troff(script);
    let troff_path = out_pdf.with_extension("troff");
    fs::write(&troff_path, &troff).with_context(|| format!("write {}", troff_path.display()))?;

    let pdf = crate::domain::pdf::render(&troff, script.paper)?;
    fs::write(out_pdf, pdf).with_context(|| format!("write {}", out_pdf.display()))?;

    Ok(ExportResult {
        troff_path,
        pdf_path: out_pdf.to_path_buf(),
    })
}

pub fn render_troff(script: &Script) -> String {
    let mut out = String::new();
    push_preamble(&mut out, script.paper);
    push_title_page(&mut out, script);
    if !script.elements.is_empty() {
        out.push_str(".bp\n");
        if !starts_with_fade_in(script) {
            out.push_str(".FI\nFADE IN:\n");
        }
        let mut scene_no = 0;
        for el in &script.elements {
            push_element(&mut out, el, &mut scene_no, script.scene_numbers);
        }
    }
    out
}

fn starts_with_fade_in(script: &Script) -> bool {
    script
        .elements
        .first()
        .is_some_and(|el| is_fade_in_text(&el.text))
}

fn push_preamble(out: &mut String, paper: Paper) {
    let (w, h, pl, ll, ch, pa_in, pa_ll, dl_in, dl_ll, tr_in) = match paper {
        Paper::Letter => (
            "8.5i", "11i", "10i", "6i", "2.3i", "1.5i", "4i", "1i", "4.5i", "4i",
        ),
        Paper::A4 => (
            "210m", "297m", "10.6929i", "5.77i", "2.2118i", "1.4425i", "3.8467i", "0.9617i",
            "4.3275i", "3.8467i",
        ),
    };
    out.push_str(&format!(
        r#".\" troff-script generated screenplay
.pl {pl}
.po 1.5i
.ll {ll}
.lt {ll}
.nr LL {ll}
.ta {ll}R
.ps 12
.vs 12
.fam C
.ft CR
.hy 0
.nh
.ad l
.de HD
'  sp 30p
.  nr PAGENO \\n%-1
.  if \\n%>2 .tl '''\\n[PAGENO].'
'  sp |1i
.  nr ATTOP 1
..
.de SH
.  br
.  ne 2
.  if \\n[ATTOP]=0 .sp 1
.  nr ATTOP 0
.  in 0
.  ti 0
.  ll \\n[LL]u
.  ad l
.  ft CR
..
.de AC
.  br
.  if \\n[ATTOP]=0 .sp 1
.  nr ATTOP 0
.  in 0
.  ti 0
.  ll \\n[LL]u
.  ad l
.  ft CR
..
.de CH
.  br
.  ne 2
.  if \\n[ATTOP]=0 .sp 1
.  nr ATTOP 0
.  in {ch}
.  ll \\n[LL]u
.  ad l
.  ft CR
..
.de ST
.  br
.  ne 2
.  if \\n[ATTOP]=0 .sp 1
.  nr ATTOP 0
.  in 0
.  ti 0
.  ll \\n[LL]u
.  ad l
.  ft CR
..
.de PA
.  br
.  in {pa_in}
.  ll {pa_ll}
.  ad l
.  ft CR
..
.de DL
.  br
.  in {dl_in}
.  ll {dl_ll}
.  ad l
.  ft CR
..
.de TR
.  br
.  if \\n[ATTOP]=0 .sp 1
.  nr ATTOP 0
.  in {tr_in}
.  ll \\n[LL]u
.  ad r
.  ft CR
..
.de FI
.  br
.  if \\n[ATTOP]=0 .sp 1
.  nr ATTOP 0
.  in 0
.  ti 0
.  ll \\n[LL]u
.  ad l
.  ft CR
..
.de TL
.  br
.  if \\n[ATTOP]=0 .sp 1
.  nr ATTOP 0
.  in {tr_in}
.  ll \\n[LL]u
.  ad l
.  ft CR
..
.de CT
.  br
.  ad c
.  in 0
.  ti 0
.  ll \\n[LL]u
.  ft CR
..
.de CL
.  br
.  in 0
.  ti 0
.  ll \\n[LL]u
.  ad l
.  ft CR
..
.\" paper: {paper}
."#,
        pl = pl,
        ll = ll,
        ch = ch,
        pa_in = pa_in,
        pa_ll = pa_ll,
        dl_in = dl_in,
        dl_ll = dl_ll,
        tr_in = tr_in,
        paper = match paper {
            Paper::Letter => "US Letter",
            Paper::A4 => "A4",
        }
    ));
    out.push_str(&format!("\\\" page {w}x{h}\n"));
}

fn esc(s: &str) -> String {
    let mut r = String::new();
    let mut line_start = true;
    for c in s.chars() {
        match c {
            '\\' => {
                r.push_str("\\\\");
                line_start = false;
            }
            '\n' => {
                r.push('\n');
                line_start = true;
            }
            '.' if line_start => {
                r.push_str("\\&.");
                line_start = false;
            }
            '\'' if line_start => {
                r.push_str("\\&'");
                line_start = false;
            }
            _ => {
                r.push(c);
                line_start = false;
            }
        }
    }
    if r.is_empty() {
        " ".to_string()
    } else {
        r
    }
}

fn push_title_page(out: &mut String, script: &Script) {
    let tp = &script.title_page;
    out.push_str(".sp 4.13i\n");
    out.push_str(".CT\n");
    out.push_str(&esc(&tp.title.to_uppercase()));
    out.push('\n');
    out.push_str(".sp 1.9\n");
    out.push_str(".CT\n");
    let written_by = if tp.written_by.trim().is_empty() {
        "Written by"
    } else {
        &tp.written_by
    };
    out.push_str(&esc(written_by));
    out.push('\n');
    out.push_str(".sp 1.9\n");
    out.push_str(".CT\n");
    out.push_str(&esc(&tp.author));
    out.push('\n');
    out.push_str(".wh 0 HD\n");
    if !tp.contact.is_empty() {
        out.push_str(".sp |8.5i\n");
        for line in &tp.contact {
            if !line.trim().is_empty() {
                out.push_str(".CL\n");
                out.push_str(&esc(line));
                out.push('\n');
            }
        }
    }
}

fn push_element(out: &mut String, el: &Element, scene_no: &mut usize, scene_numbers: bool) {
    let text = el.text.replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    match el.kind {
        ElementKind::SceneHeading => {
            if scene_numbers {
                *scene_no += 1;
            }
            let number = scene_no.to_string();
            out.push_str(".SH\n");
            for (i, line) in lines.iter().enumerate() {
                let t = line.trim().to_uppercase();
                if i > 0 {
                    out.push_str(".br\n");
                }
                out.push_str(&esc(&t));
                if scene_numbers && i == 0 {
                    out.push('\t');
                    out.push_str(&number);
                }
                out.push('\n');
            }
        }
        ElementKind::Subheader => {
            out.push_str(".SH\n");
            for (i, line) in lines.iter().enumerate() {
                let t = line.trim().to_uppercase();
                if i > 0 {
                    out.push_str(".br\n");
                }
                out.push_str(&esc(&t));
                out.push('\n');
            }
        }
        ElementKind::Action => {
            out.push_str(".AC\n");
            for (i, line) in lines.iter().enumerate() {
                if i > 0 {
                    out.push_str(".br\n");
                }
                out.push_str(&esc(line));
                out.push('\n');
            }
        }
        ElementKind::Shot => {
            out.push_str(".ST\n");
            for (i, line) in lines.iter().enumerate() {
                let t = line.trim().to_uppercase();
                if i > 0 {
                    out.push_str(".br\n");
                }
                out.push_str(&esc(&t));
                out.push('\n');
            }
        }
        ElementKind::Character => {
            out.push_str(".CH\n");
            for (i, line) in lines.iter().enumerate() {
                let t = line.trim().to_uppercase();
                if i > 0 {
                    out.push_str(".br\n");
                }
                out.push_str(&esc(&t));
                out.push('\n');
            }
        }
        ElementKind::Parenthetical => {
            out.push_str(".PA\n");
            let joined = lines.join(" ").trim().to_string();
            let t = if joined.is_empty() {
                "()".to_string()
            } else if joined.starts_with('(') {
                joined
            } else {
                format!("({joined})")
            };
            out.push_str(&esc(&t));
            out.push('\n');
        }
        ElementKind::Dialogue => {
            out.push_str(".DL\n");
            for (i, line) in lines.iter().enumerate() {
                if i > 0 {
                    out.push_str(".br\n");
                }
                out.push_str(&esc(line));
                out.push('\n');
            }
        }
        ElementKind::TransitionLeft => {
            out.push_str(if is_fade_in_text(&el.text) {
                ".FI\n"
            } else {
                ".TL\n"
            });
            for (i, line) in lines.iter().enumerate() {
                let t = line.trim().to_uppercase();
                if i > 0 {
                    out.push_str(".br\n");
                }
                out.push_str(&esc(&t));
                out.push('\n');
            }
        }
        ElementKind::TransitionRight => {
            out.push_str(".TR\n");
            for (i, line) in lines.iter().enumerate() {
                let t = line.trim().to_uppercase();
                if i > 0 {
                    out.push_str(".br\n");
                }
                out.push_str(&esc(&t));
                out.push('\n');
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preamble_uses_the_source_metrics() {
        let troff = render_troff(&Script::default());

        assert!(troff.contains(".pl 10i"), "{troff}");
        assert!(troff.contains(".vs 12"), "{troff}");
        assert!(troff.contains(".  in 2.3i"), "{troff}");
        assert!(troff.contains(".  ll 4i"), "{troff}");
        assert!(troff.contains(".  ll 4.5i"), "{troff}");
        assert!(troff.contains("'  sp |1i"), "{troff}");
        assert!(
            troff.contains(r".  if \\n%>2 .tl '''\\n[PAGENO].'"),
            "{troff}"
        );
    }

    #[test]
    fn macro_bodies_carry_the_right_metrics() {
        fn macro_body<'a>(troff: &'a str, name: &str) -> &'a str {
            let start = troff.find(&format!(".de {name}\n")).expect("macro");
            let rest = &troff[start..];
            let end = rest.find("..\n").expect("macro end");
            &rest[..end]
        }

        let troff = render_troff(&Script::default());
        assert!(macro_body(&troff, "CH").contains(".  in 2.3i"), "{troff}");
        assert!(macro_body(&troff, "PA").contains(".  ll 4i"), "{troff}");
        assert!(macro_body(&troff, "DL").contains(".  ll 4.5i"), "{troff}");
        assert!(macro_body(&troff, "ST").contains(".  in 0"), "{troff}");
    }

    #[test]
    fn a4_preamble_scales_the_source_metrics() {
        let script = Script {
            paper: Paper::A4,
            ..Default::default()
        };
        let troff = render_troff(&script);

        assert!(troff.contains(".pl 10.6929i"), "{troff}");
        assert!(troff.contains(".  in 2.2118i"), "{troff}");
        assert!(troff.contains(".  ll 3.8467i"), "{troff}");
        assert!(troff.contains(".  ll 4.3275i"), "{troff}");
    }

    #[test]
    fn shot_uses_the_st_macro_and_uppercases_its_text() {
        let script = Script {
            elements: vec![Element {
                kind: ElementKind::Shot,
                text: "close on the ticket".into(),
            }],
            ..Default::default()
        };
        let troff = render_troff(&script);

        assert!(troff.contains(".de ST"), "{troff}");
        assert!(troff.contains(".ST\nCLOSE ON THE TICKET"), "{troff}");
    }
}
