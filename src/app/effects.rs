use crate::domain::export;
use crate::domain::model::Script;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

#[derive(Debug)]
pub enum JobMsg {
    ExportDone(Result<PathBuf, String>),
}

pub fn spawn_export(script: Script, out: PathBuf, tx: Sender<JobMsg>) {
    thread::spawn(move || {
        let res = export::export_pdf(&script, &out)
            .map(|r| r.pdf_path)
            .map_err(|e| e.to_string());
        let _ = tx.send(JobMsg::ExportDone(res));
    });
}

pub fn channel() -> (Sender<JobMsg>, Receiver<JobMsg>) {
    mpsc::channel()
}
