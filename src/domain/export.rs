use crate::domain::model::{is_fade_in_text, Element, ElementKind, Paper, Script};
use anyhow::{anyhow, Context, Result};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct ExportResult {
    pub troff_path: PathBuf,
    pub pdf_path: PathBuf,
}

pub fn export_pdf(script: &Script, out_pdf: &Path) -> Result<ExportResult> {
    let troff = render_troff(script);
    let troff_path = out_pdf.with_extension("troff");
    fs::write(&troff_path, troff).with_context(|| format!("write {}", troff_path.display()))?;

    if let Some(setup) = CourierNewSetup::new() {
        export_with_courier_new(&troff_path, script.paper, out_pdf, &setup)?;
    } else {
        export_with_gropdf(&troff_path, script.paper, out_pdf)?;
    }

    Ok(ExportResult {
        troff_path,
        pdf_path: out_pdf.to_path_buf(),
    })
}

fn paper_arg(paper: Paper) -> &'static str {
    match paper {
        Paper::Letter => "letter",
        Paper::A4 => "a4",
    }
}

fn export_with_gropdf(troff_path: &Path, paper: Paper, out_pdf: &Path) -> Result<()> {
    let output = Command::new("groff")
        .arg("-Tpdf")
        .arg(format!("-P-p{}", paper_arg(paper)))
        .arg(troff_path)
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
    Ok(())
}

fn export_with_courier_new(
    troff_path: &Path,
    paper: Paper,
    out_pdf: &Path,
    setup: &CourierNewSetup,
) -> Result<()> {
    let output = Command::new("groff")
        .arg("-Tps")
        .arg("-F")
        .arg(&setup.dir)
        .arg(format!("-P-p{}", paper_arg(paper)))
        .arg(troff_path)
        .output()
        .map_err(|e| anyhow!("failed to run groff: {e}"))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!("groff failed ({}): {}", output.status, err.trim()));
    }

    let ps_path = setup.dir.join("out.ps");
    fs::write(&ps_path, &output.stdout).with_context(|| format!("write {}", ps_path.display()))?;

    let output = Command::new("gs")
        .args([
            "-q",
            "-dNOPAUSE",
            "-dBATCH",
            "-sDEVICE=pdfwrite",
            "-dCompatibilityLevel=1.4",
            "-dEmbedAllFonts=true",
            "-dSubsetFonts=true",
        ])
        .arg(format!("-sFONTPATH={}", setup.font_path.to_string_lossy()))
        .arg(format!("-sOutputFile={}", out_pdf.display()))
        .arg(&ps_path)
        .output()
        .map_err(|e| anyhow!("failed to run Ghostscript: {e}"))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!(
            "Ghostscript failed ({}): {}",
            output.status,
            err.trim()
        ));
    }
    Ok(())
}

struct CourierNewSetup {
    dir: PathBuf,
    font_path: OsString,
}

impl CourierNewSetup {
    fn new() -> Option<Self> {
        if !command_available("gs") {
            return None;
        }
        let devps = find_groff_devps()?;
        let font_path = courier_new_font_path()?;
        let dir = temp_font_dir()?;
        match Self::build(dir.clone(), &devps, font_path) {
            Ok(setup) => Some(setup),
            Err(_) => {
                let _ = fs::remove_dir_all(&dir);
                None
            }
        }
    }

    fn build(dir: PathBuf, devps: &Path, font_path: OsString) -> Result<Self> {
        let target = dir.join("devps");
        fs::create_dir_all(&target)?;
        for name in ["CR", "CI", "CB", "CBI", "DESC", "text.enc"] {
            fs::copy(devps.join(name), target.join(name))
                .with_context(|| format!("copy {}", devps.join(name).display()))?;
        }
        for (name, internal) in [
            ("CR", "CourierNewPSMT"),
            ("CI", "CourierNewPS-ItalicMT"),
            ("CB", "CourierNewPS-BoldMT"),
            ("CBI", "CourierNewPS-BoldItalicMT"),
        ] {
            set_internalname(&target.join(name), internal)?;
        }
        Ok(Self { dir, font_path })
    }
}

impl Drop for CourierNewSetup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn command_available(command: &str) -> bool {
    Command::new(command)
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

fn temp_font_dir() -> Option<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = env::temp_dir().join(format!("troff-script-{}-{stamp}", std::process::id()));
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

fn find_groff_devps() -> Option<PathBuf> {
    let mut bases = Vec::new();
    if let Ok(path) = env::var("GROFF_FONT_PATH") {
        bases.extend(env::split_paths(&path));
    }
    for root in [
        "/usr/share/groff",
        "/usr/local/share/groff",
        "/usr/lib/groff",
    ] {
        let root = Path::new(root);
        bases.push(root.join("current"));
        if let Ok(entries) = fs::read_dir(root) {
            bases.extend(entries.flatten().map(|entry| entry.path()));
        }
        bases.push(root.to_path_buf());
    }
    bases.into_iter().find_map(|base| {
        let devps = base.join("font/devps");
        if devps.join("CR").is_file()
            && devps.join("DESC").is_file()
            && devps.join("text.enc").is_file()
        {
            Some(devps)
        } else {
            None
        }
    })
}

fn courier_new_font_path() -> Option<OsString> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    for style in ["Regular", "Bold", "Italic", "Bold Italic"] {
        let output = Command::new("fc-match")
            .arg("-f")
            .arg("%{family}\t%{file}")
            .arg(format!("Courier New:style={style}"))
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let mut parts = text.trim().splitn(2, '\t');
        let family = parts.next().unwrap_or("");
        let file = parts.next().unwrap_or("");
        if !family.to_lowercase().contains("courier new") {
            return None;
        }
        let path = Path::new(file);
        if !path.is_file() {
            return None;
        }
        let parent = path.parent()?.to_path_buf();
        if !dirs.contains(&parent) {
            dirs.push(parent);
        }
    }
    env::join_paths(dirs).ok()
}

fn set_internalname(path: &Path, internal: &str) -> Result<()> {
    let text = fs::read_to_string(path)?;
    let mut out = String::with_capacity(text.len());
    let mut found = false;
    for line in text.lines() {
        if line.starts_with("internalname ") {
            out.push_str("internalname ");
            out.push_str(internal);
            found = true;
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    if !found {
        return Err(anyhow!("missing internalname in {}", path.display()));
    }
    fs::write(path, out)?;
    Ok(())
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
            "8.5i", "11i", "9.8i", "6i", "2i", "1.5i", "4i", "1i", "4.5i", "4i",
        ),
        Paper::A4 => (
            "210m", "297m", "10.49i", "5.77i", "1.9233i", "1.4425i", "3.8467i", "0.9617i",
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
.vs 14
.fam C
.ft CR
.hy 0
.nh
.ad l
.de HD
'  sp 30p
.  nr PAGENO \\n%-1
.  if \\n%>2 .tl '''\\n[PAGENO].'
.  if \\n%<3 'sp 14p
'  sp 22p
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
