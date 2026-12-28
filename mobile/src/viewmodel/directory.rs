use crate::api_dure_directory::{
    fetch_postcode_business, load_industry_codes_sync, load_product_categories_sync,
};
use crate::models::directory::{
    BusinessEntry, IndustryCode, PostcodeBusinessEntry, ProductCategory,
};
use async_channel::{Receiver, Sender};
use eframe::egui;
use std::collections::HashMap;

// ── Commands ───────────────────────────────────────────────────────────────

#[derive(Debug)]
pub enum DirectoryCommand {
    LoadAll,
    LoadPostcodeBusiness,
}

// ── Events ─────────────────────────────────────────────────────────────────

#[derive(Debug)]
pub enum DirectoryEvent {
    Loading,
    DirectoryLoaded {
        industry_codes: Vec<IndustryCode>,
        product_categories: Vec<ProductCategory>,
    },
    PostcodeBusinessLoaded(HashMap<String, PostcodeBusinessEntry>),
    Error(String),
}

// ── Actor ──────────────────────────────────────────────────────────────────

struct DirectoryActor {
    cmd_rx: Receiver<DirectoryCommand>,
    event_tx: Sender<DirectoryEvent>,
    egui_ctx: egui::Context,
}

impl DirectoryActor {
    fn spawn(
        cmd_rx: Receiver<DirectoryCommand>,
        event_tx: Sender<DirectoryEvent>,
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
                DirectoryCommand::LoadAll => {
                    self.emit(DirectoryEvent::Loading).await;
                    let result = smol::unblock(|| {
                        Ok::<_, anyhow::Error>((
                            load_industry_codes_sync()?,
                            load_product_categories_sync()?,
                        ))
                    })
                    .await;
                    match result {
                        Ok((industry_codes, product_categories)) => {
                            self.emit(DirectoryEvent::DirectoryLoaded {
                                industry_codes,
                                product_categories,
                            })
                            .await
                        }
                        Err(e) => self.emit(DirectoryEvent::Error(e.to_string())).await,
                    }
                }
                DirectoryCommand::LoadPostcodeBusiness => {
                    let result = smol::unblock(fetch_postcode_business).await;
                    match result {
                        Ok(map) => {
                            self.emit(DirectoryEvent::PostcodeBusinessLoaded(map)).await
                        }
                        Err(e) => self.emit(DirectoryEvent::Error(e.to_string())).await,
                    }
                }
            }
        }
    }

    async fn emit(&self, event: DirectoryEvent) {
        let _ = self.event_tx.send(event).await;
        self.egui_ctx.request_repaint();
    }
}

// ── ViewModel ─────────────────────────────────────────────────────────────

pub struct DirectoryViewModel {
    cmd_tx: Sender<DirectoryCommand>,
    event_rx: Receiver<DirectoryEvent>,
    pub industry_codes: Vec<IndustryCode>,
    pub product_categories: Vec<ProductCategory>,
    pub entries: Vec<BusinessEntry>,
    pub postcode_business: HashMap<String, PostcodeBusinessEntry>,
    pub is_loading: bool,
    pub error: Option<String>,
    pub loaded: bool,
}

impl DirectoryViewModel {
    pub fn new(egui_ctx: egui::Context) -> Self {
        let (cmd_tx, cmd_rx) = async_channel::unbounded();
        let (event_tx, event_rx) = async_channel::unbounded();
        DirectoryActor::spawn(cmd_rx, event_tx, egui_ctx);
        Self {
            cmd_tx,
            event_rx,
            industry_codes: Vec::new(),
            product_categories: Vec::new(),
            entries: Vec::new(),
            postcode_business: HashMap::new(),
            is_loading: false,
            error: None,
            loaded: false,
        }
    }

    pub fn sync_state(&mut self) {
        while let Ok(event) = self.event_rx.try_recv() {
            match event {
                DirectoryEvent::Loading => {
                    self.is_loading = true;
                    self.error = None;
                }
                DirectoryEvent::DirectoryLoaded { industry_codes, product_categories } => {
                    self.is_loading = false;
                    self.loaded = true;
                    self.industry_codes = industry_codes;
                    self.product_categories = product_categories;
                }
                DirectoryEvent::PostcodeBusinessLoaded(map) => {
                    self.postcode_business = map;
                }
                DirectoryEvent::Error(msg) => {
                    self.is_loading = false;
                    self.error = Some(msg);
                }
            }
        }
    }

    pub fn send(&self, cmd: DirectoryCommand) {
        let _ = self.cmd_tx.try_send(cmd);
    }
}
