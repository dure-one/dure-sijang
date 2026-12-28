use crate::api_dure_directory::{fetch_manifest, fetch_sigungu};
use crate::models::directory::{PostcodeManifest, PostcodeRecord};
use async_channel::{Receiver, Sender};
use eframe::egui;

// ── Commands (View → Actor) ────────────────────────────────────────────────

#[derive(Debug)]
pub enum PostcodeCommand {
    LoadManifest,
    LoadSigungu { sido: String, sigungu: String },
}

// ── Events (Actor → ViewModel) ─────────────────────────────────────────────

#[derive(Debug)]
pub enum PostcodeEvent {
    Loading { label: String },
    ManifestLoaded(PostcodeManifest),
    SigunguLoaded { key: (String, String), records: Vec<PostcodeRecord> },
    Error { label: String, msg: String },
}

// ── Actor ──────────────────────────────────────────────────────────────────

struct PostcodeActor {
    cmd_rx: Receiver<PostcodeCommand>,
    event_tx: Sender<PostcodeEvent>,
    egui_ctx: egui::Context,
}

impl PostcodeActor {
    fn spawn(
        cmd_rx: Receiver<PostcodeCommand>,
        event_tx: Sender<PostcodeEvent>,
        egui_ctx: egui::Context,
    ) {
        std::thread::spawn(move || {
            let ex = smol::Executor::new();
            smol::block_on(ex.run(async move {
                let mut actor = Self { cmd_rx, event_tx, egui_ctx };
                actor.run().await;
            }));
        });
    }

    async fn run(&mut self) {
        while let Ok(cmd) = self.cmd_rx.recv().await {
            match cmd {
                PostcodeCommand::LoadManifest => {
                    self.emit(PostcodeEvent::Loading { label: "manifest".into() }).await;
                    let result = smol::unblock(fetch_manifest).await;
                    match result {
                        Ok(m) => self.emit(PostcodeEvent::ManifestLoaded(m)).await,
                        Err(e) => {
                            self.emit(PostcodeEvent::Error {
                                label: "manifest".into(),
                                msg: e.to_string(),
                            })
                            .await
                        }
                    }
                }
                PostcodeCommand::LoadSigungu { sido, sigungu } => {
                    self.emit(PostcodeEvent::Loading { label: sigungu.clone() }).await;
                    let (s, sg) = (sido.clone(), sigungu.clone());
                    let result = smol::unblock(move || fetch_sigungu(&s, &sg)).await;
                    match result {
                        Ok(records) => {
                            self.emit(PostcodeEvent::SigunguLoaded {
                                key: (sido, sigungu),
                                records,
                            })
                            .await
                        }
                        Err(e) => {
                            self.emit(PostcodeEvent::Error {
                                label: sigungu,
                                msg: e.to_string(),
                            })
                            .await
                        }
                    }
                }
            }
        }
    }

    async fn emit(&self, event: PostcodeEvent) {
        let _ = self.event_tx.send(event).await;
        self.egui_ctx.request_repaint();
    }
}

// ── ViewModel ─────────────────────────────────────────────────────────────

pub struct PostcodeViewModel {
    cmd_tx: Sender<PostcodeCommand>,
    event_rx: Receiver<PostcodeEvent>,
    pub manifest: Option<PostcodeManifest>,
    pub manifest_loading: bool,
    pub manifest_error: Option<String>,
    pub records: Vec<PostcodeRecord>,
    pub records_loading: bool,
    pub records_error: Option<String>,
    pub loaded_key: Option<(String, String)>,
}

impl PostcodeViewModel {
    pub fn new(egui_ctx: egui::Context) -> Self {
        let (cmd_tx, cmd_rx) = async_channel::unbounded();
        let (event_tx, event_rx) = async_channel::unbounded();
        PostcodeActor::spawn(cmd_rx, event_tx, egui_ctx);
        Self {
            cmd_tx,
            event_rx,
            manifest: None,
            manifest_loading: false,
            manifest_error: None,
            records: Vec::new(),
            records_loading: false,
            records_error: None,
            loaded_key: None,
        }
    }

    pub fn sync_state(&mut self) {
        while let Ok(event) = self.event_rx.try_recv() {
            match event {
                PostcodeEvent::Loading { label } => {
                    if label == "manifest" {
                        self.manifest_loading = true;
                    } else {
                        self.records_loading = true;
                        self.records_error = None;
                    }
                }
                PostcodeEvent::ManifestLoaded(m) => {
                    self.manifest_loading = false;
                    self.manifest = Some(m);
                }
                PostcodeEvent::SigunguLoaded { key, records } => {
                    self.records_loading = false;
                    self.loaded_key = Some(key);
                    self.records = records;
                }
                PostcodeEvent::Error { label, msg } => {
                    if label == "manifest" {
                        self.manifest_loading = false;
                        self.manifest_error = Some(msg);
                    } else {
                        self.records_loading = false;
                        self.records_error = Some(msg);
                    }
                }
            }
        }
    }

    pub fn send(&self, cmd: PostcodeCommand) {
        let _ = self.cmd_tx.try_send(cmd);
    }

    pub fn is_loaded(&self, sido: &str, sigungu: &str) -> bool {
        self.loaded_key
            .as_ref()
            .map(|(s, sg)| s == sido && sg == sigungu)
            .unwrap_or(false)
    }
}
