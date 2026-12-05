use crate::model::{Element, ElementKind, Paper, Script};
use anyhow::{anyhow, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct ExportResult {
    pub troff_path: PathBuf,
    pub pdf_path: PathBuf,
}

pub fn export_pdf(script: &Script, out_pdf: &Path) -> Result<ExportResult> {
    let troff = render_troff(script);
    let troff_path = out_pdf.with_extension("troff");
    fs::write(&troff_path, troff).with_context(|| format!("write {}", troff_path.display()))?;

    let paper = match script.paper {
        Paper::Letter => "letter",
        Paper::A4 => "a4",
    };
    // Try groff. -P-p sets paper for grops; also set registers for safety.
    let output = Command::new("groff")
        .arg("-Tpdf")
        .arg(format!("-P-p{paper}"))
        .arg(&troff_path)
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                anyhow!("groff not found. Install groff to export PDF (e.g. `sudo apt install groff`). Troff source saved to {}", troff_path.display())
            } else {
                anyhow!("failed to run groff: {e}")
            }
        })?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!("groff failed ({}): {}", output.status, err.trim()));
    }
    fs::write(out_pdf, &output.stdout).with_context(|| format!("write {}", out_pdf.display()))?;
    Ok(ExportResult {
        troff_path,
        pdf_path: out_pdf.to_path_buf(),
    })
}

pub fn render_troff(script: &Script) -> String {
    let mut out = String::new();
    push_preamble(&mut out, script.paper);
    push_title_page(&mut out, script);
    for el in &script.elements {
        push_element(&mut out, el);
    }
    out.push_str(".bp\n");
    out
}

fn push_preamble(out: &mut String, paper: Paper) {
    let (w, h, ll) = match paper {
        Paper::Letter => ("8.5i", "11i", "6i"), // 8.5 - 1.5 - 1.0
        Paper::A4 => ("210m", "297m", "5.77i"), // 8.27 - 1.5 - 1.0
    };
    // Indents (inches from left margin): Character 2.69, Parenthetical L2.1/R1.9, Dialogue L1.4/R1.31
    // ll is line length from page offset; content width = ll. right indent reduces ll.
    out.push_str(&format!(
        r#".\" troff-script generated screenplay
.pl {h}
.po 1.5i
.ll {ll}
.lt {ll}
.nr LL {ll}
.ps 12
.vs 12
.fam C
.ft CR
.hy 0
.nh
.ad l
.de SH
.  br
.  ne 2
.  sp 1
.  in 0
.  ti 0
.  ll \n[LL]u
.  ad l
.  ft CR
..
.de AC
.  br
.  sp 1
.  in 0
.  ti 0
.  ll \n[LL]u
.  ad l
.  ft CR
..
.de CH
.  br
.  ne 2
.  sp 1
.  in 2.69i
.  ti 0
.  ll \n[LL]u
.  ad l
.  ft CR
..
.de PA
.  br
.  in 2.1i
.  ti 0
.  ll (\n[LL]u - 1.9i)
.  ad l
.  ft CR
..
.de DL
.  br
.  in 1.4i
.  ti 0
.  ll (\n[LL]u - 1.31i)
.  ad l
.  ft CR
..
.de TR
.  br
.  sp 1
.  in 0
.  ti 0
.  ll \n[LL]u
.  ad r
.  ft CR
..
.de CT
.  br
.  ad c
.  in 0
.  ti 0
.  ll \n[LL]u
.  ft CR
..
.\" paper: {paper}
."#,
        h = h,
        ll = ll,
        paper = match paper {
            Paper::Letter => "US Letter",
            Paper::A4 => "A4",
        }
    ));
    out.push_str(&format!(".\" page {w}x{h}\n"));
}

fn esc(s: &str) -> String {
    let mut r = String::new();
    for c in s.chars() {
        match c {
            '\\' => r.push_str("\\\\"),
            '.' if r.is_empty() => r.push_str("\\&."),
            '\'' if r.is_empty() => r.push_str("\\&'"),
            _ => r.push(c),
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
    out.push_str(".bp\n");
    out.push_str(".sp 3i\n");
    out.push_str(".CT\n");
    out.push_str(&esc(&tp.title.to_uppercase()));
    out.push('\n');
    out.push_str(".sp 1\n");
    out.push_str(".CT\n");
    out.push_str(&esc(&tp.written_by));
    out.push('\n');
    out.push_str(".sp 1\n");
    out.push_str(".CT\n");
    out.push_str(&esc(&tp.author));
    out.push('\n');
    if !tp.contact.is_empty() {
        out.push_str(".sp 2\n");
        for line in &tp.contact {
            if !line.trim().is_empty() {
                out.push_str(".CT\n");
                out.push_str(&esc(line));
                out.push('\n');
            }
        }
    }
    out.push_str(".bp\n");
}

fn push_element(out: &mut String, el: &Element) {
    let text = el.text.replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    match el.kind {
        ElementKind::SceneHeading => {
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
        ElementKind::Transition => {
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
