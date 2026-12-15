// No console window behind the game in Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use faultline_core::{
    Command, Config, EntityKind, Faction, Game, LanAdvertisement, LanClient, LanEvent, LanHost,
    Order, PlayerConfig, UnitClass, DEFAULT_DISCOVERY_PORT, DEFAULT_TCP_PORT,
};
use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::Arc;

mod view3d;
use std::time::{Duration, Instant};

const BG: Color32 = Color32::from_rgb(8, 13, 18);
const PANEL: Color32 = Color32::from_rgb(14, 21, 28);
const PANEL_2: Color32 = Color32::from_rgb(19, 28, 36);
const LINE: Color32 = Color32::from_rgb(39, 54, 64);
const MUTED: Color32 = Color32::from_rgb(125, 145, 154);
const TEXT: Color32 = Color32::from_rgb(220, 231, 232);
const CYAN: Color32 = Color32::from_rgb(82, 213, 218);
const ORANGE: Color32 = Color32::from_rgb(238, 157, 77);

fn main() -> eframe::Result {
    let mut wgpu_options = eframe::WgpuConfiguration::default();
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut wgpu_options.wgpu_setup {
        setup.power_preference = eframe::egui_wgpu::wgpu::PowerPreference::HighPerformance;
        #[cfg(target_os = "windows")]
        {
            setup.instance_descriptor.backends =
                eframe::egui_wgpu::wgpu::Backends::DX12 | eframe::egui_wgpu::wgpu::Backends::VULKAN;
        }
        #[cfg(target_os = "macos")]
        {
            setup.instance_descriptor.backends = eframe::egui_wgpu::wgpu::Backends::METAL;
        }
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("FAULTLINE 2030  /  COMMAND")
            .with_inner_size([1500.0, 940.0])
            .with_min_inner_size([1100.0, 720.0]),
        wgpu_options,
        ..Default::default()
    };
    eframe::run_native(
        "Faultline 2030",
        options,
        Box::new(|cc| Ok(Box::new(DesktopApp::new(cc)))),
    )
}

struct DesktopApp {
    game: Option<Game>,
    lan_host: Option<LanHost>,
    lan_client: Option<LanClient>,
    discovered: Vec<LanAdvertisement>,
    commander_name: String,
    join_code: String,
    manual_address: String,
    directory_address: String,
    lan_players: usize,
    lan_map: String,
    selected: Vec<u32>,
    camera: [f32; 2],
    zoom: f32,
    map_id: String,
    last: Instant,
    accumulator: f32,
    paused: bool,
    screen: Screen,
    status: String,
    /// 3D battlefield (default) or the flat 2D command map.
    view_3d: bool,
    /// Map the camera was last centred for, so a new match starts at home.
    centered_on: Option<String>,
    /// (map, version, vertices, side) of the last terrain mesh.
    terrain_mesh: Option<(String, u64, Arc<Vec<view3d::TerrainVertex>>, u32)>,
    gpu_3d: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Landing,
    Match,
}

impl DesktopApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let gpu_3d = cc.wgpu_render_state.as_ref().is_some_and(|rs| {
            view3d::install(rs);
            true
        });
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        cc.egui_ctx.style_mut_of(egui::Theme::Dark, |style| {
            style.visuals.panel_fill = PANEL;
            style.visuals.window_fill = PANEL;
            style.visuals.override_text_color = Some(TEXT);
            style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        });
        Self {
            game: None,
            lan_host: None,
            lan_client: None,
            discovered: Vec::new(),
            commander_name: "Commander".into(),
            join_code: String::new(),
            manual_address: String::new(),
            directory_address: String::new(),
            lan_players: 2,
            lan_map: "twinfronts".into(),
            selected: Vec::new(),
            camera: [0.0, 0.0],
            zoom: 1.0,
            map_id: "dustdevil".into(),
            last: Instant::now(),
            accumulator: 0.0,
            paused: false,
            screen: Screen::Landing,
            status: "READY // LOCAL SIMULATION".into(),
            view_3d: gpu_3d,
            centered_on: None,
            terrain_mesh: None,
            gpu_3d,
        }
    }

    fn launch(&mut self, map_id: &str) {
        self.lan_host = None;
        self.lan_client = None;
        let cfg = Config {
            seed: 2030,
            half_extent_milli: 120_000,
            players: vec![
                PlayerConfig {
                    faction: Faction::Coalition,
                    team: 0,
                    starting_credits: 6000,
                },
                PlayerConfig {
                    faction: Faction::Meridian,
                    team: 1,
                    starting_credits: 6000,
                },
            ],
        };
        match Game::new_on_map(cfg, map_id) {
            Ok(game) => {
                self.game = Some(game);
                self.map_id = map_id.to_owned();
                self.camera = [0.0, 0.0];
                self.zoom = 1.0;
                self.selected.clear();
                self.screen = Screen::Match;
                self.status = format!("DEPLOYED // {}", map_id.to_uppercase());
                self.last = Instant::now();
            }
            Err(error) => self.status = format!("MAP LOAD FAILED // {error:?}"),
        }
    }

    fn game_ref(&self) -> Option<&Game> {
        self.lan_host
            .as_ref()
            .map(|h| &h.game)
            .or_else(|| self.lan_client.as_ref().map(|c| &c.game))
            .or(self.game.as_ref())
    }
    fn local_player(&self) -> usize {
        self.lan_client.as_ref().map_or(0, |c| c.player)
    }
    fn host_lan_match(&mut self, map_id: &str) {
        let factions = [Faction::Coalition, Faction::Meridian, Faction::Ashfall];
        let players = (0..self.lan_players)
            .map(|i| PlayerConfig {
                faction: factions[i % factions.len()],
                team: (i % 2) as u8,
                starting_credits: 6000,
            })
            .collect();
        match LanHost::bind(
            map_id,
            2030,
            players,
            DEFAULT_TCP_PORT,
            DEFAULT_DISCOVERY_PORT,
        ) {
            Ok(mut host) => {
                let directory_status = if self.directory_address.trim().is_empty() {
                    None
                } else {
                    Some(
                        self.directory_address
                            .to_socket_addrs()
                            .ok()
                            .and_then(|addresses| addresses.into_iter().find(SocketAddr::is_ipv4))
                            .ok_or_else(|| std::io::Error::other("invalid directory host:port"))
                            .and_then(|address| {
                                host.publish_to_directory(address).map(|_| address)
                            }),
                    )
                };
                self.map_id = map_id.into();
                self.join_code = host.join_code().to_owned();
                self.lan_host = Some(host);
                self.lan_client = None;
                self.game = None;
                self.selected.clear();
                self.screen = Screen::Match;
                self.status = match directory_status {
                    Some(Ok(address)) => {
                        format!("PUBLIC LOBBY // {} // CODE {}", address, self.join_code)
                    }
                    Some(Err(error)) => format!("HOSTED // DIRECTORY PUBLISH FAILED // {error}"),
                    None => format!(
                        "LAN LOBBY // CODE {} // WAITING FOR COMMANDERS",
                        self.join_code
                    ),
                };
                self.last = Instant::now();
            }
            Err(error) => self.status = format!("LAN HOST FAILED // {error}"),
        }
    }
    fn join_lan(&mut self, address: SocketAddr, code: &str) {
        match LanClient::connect(
            address,
            code,
            &self.commander_name,
            None,
            Duration::from_secs(4),
        ) {
            Ok(client) => {
                self.map_id = client.map_id.clone();
                self.lan_client = Some(client);
                self.lan_host = None;
                self.game = None;
                self.selected.clear();
                self.screen = Screen::Match;
                self.status = format!(
                    "LAN CONNECTED // PLAYER {} // SYNCING",
                    self.lan_client.as_ref().unwrap().player + 1
                );
                self.last = Instant::now();
            }
            Err(error) => self.status = format!("LAN JOIN FAILED // {error}"),
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top")
            .exact_size(54.0)
            .frame(
                egui::Frame::new()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(18, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("FL").size(22.0).strong().color(CYAN));
                    ui.label(
                        egui::RichText::new("FAULTLINE")
                            .size(15.0)
                            .strong()
                            .extra_letter_spacing(2.0),
                    );
                    ui.label(egui::RichText::new("2030").size(13.0).color(MUTED));
                    ui.separator();
                    if self.screen == Screen::Match {
                        let players = self
                            .lan_host
                            .as_ref()
                            .map(|host| (host.connected_players(), host.player_capacity()))
                            .or_else(|| {
                                self.lan_client.as_ref().map(|client| {
                                    (client.connected_players(), client.player_capacity())
                                })
                            });
                        if let Some((connected, capacity)) = players {
                            ui.label(
                                egui::RichText::new(format!("PEERS {connected:02}/{capacity:02}"))
                                    .small()
                                    .monospace()
                                    .color(CYAN),
                            );
                        }
                        if ui
                            .add_enabled(
                                self.lan_host.is_none() && self.lan_client.is_none(),
                                egui::Button::new(if self.paused {
                                    "▶  RESUME"
                                } else {
                                    "Ⅱ  PAUSE"
                                }),
                            )
                            .clicked()
                        {
                            self.paused = !self.paused;
                        }
                        let tick = self.game_ref().map_or(0, |g| g.tick);
                        ui.label(
                            egui::RichText::new(format!("SIM  {tick:06}  ·  30 HZ"))
                                .monospace()
                                .color(CYAN),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if self.lan_client.is_some()
                                && (self.status.contains("LAN DISCONNECTED")
                                    || self.status.contains("LAN RECONNECT FAILED"))
                                && ui.button("RECONNECT").clicked()
                            {
                                let result = self
                                    .lan_client
                                    .as_mut()
                                    .unwrap()
                                    .reconnect(Duration::from_secs(4));
                                self.status = match result {
                                    Ok(()) => "LAN RECONNECTING // REPLAYING MATCH".into(),
                                    Err(error) => format!("LAN RECONNECT FAILED // {error}"),
                                };
                            }
                            if ui.button("ABORT MATCH").clicked() {
                                self.screen = Screen::Landing;
                                self.game = None;
                                self.lan_host = None;
                                self.lan_client = None;
                            }
                            if let Some(host) = &self.lan_host {
                                ui.label(
                                    egui::RichText::new(format!("LAN CODE {}", host.join_code()))
                                        .small()
                                        .monospace()
                                        .color(CYAN),
                                );
                            }
                            ui.label(egui::RichText::new(&self.status).small().color(MUTED));
                        });
                    } else {
                        ui.label(
                            egui::RichText::new("NATIVE TACTICAL CLIENT")
                                .small()
                                .color(MUTED),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new("DX12  /  METAL")
                                    .monospace()
                                    .color(CYAN),
                            );
                        });
                    }
                });
            });
    }

    fn landing(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG).inner_margin(32.0))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(62.0);
                    ui.label(
                        egui::RichText::new("THE FRONT IS MOVING")
                            .size(13.0)
                            .strong()
                            .extra_letter_spacing(3.0)
                            .color(CYAN),
                    );
                    ui.add_space(12.0);
                    ui.label(
                        egui::RichText::new("FAULTLINE")
                            .size(68.0)
                            .strong()
                            .extra_letter_spacing(5.0),
                    );
                    ui.label(egui::RichText::new("2030").size(30.0).color(ORANGE));
                    ui.add_space(18.0);
                    ui.label(
                        egui::RichText::new("COMMAND THE LINE. CHANGE THE MAP.")
                            .size(15.0)
                            .color(MUTED),
                    );
                    ui.add_space(70.0);
                    ui.set_max_width(820.0);
                    ui.horizontal(|ui| {
                        for (id, name, detail) in [
                            ("dustdevil", "DUST DEVIL", "2 COMMANDERS · DESERT PASS"),
                            ("breakwater", "BREAKWATER", "2 COMMANDERS · COASTAL CITY"),
                            ("crossroads", "CROSSROADS", "4 COMMANDERS · STEPPE"),
                        ] {
                            egui::Frame::new()
                                .fill(PANEL)
                                .stroke(Stroke::new(1.0, LINE))
                                .corner_radius(8.0)
                                .inner_margin(18.0)
                                .show(ui, |ui| {
                                    ui.set_min_size(Vec2::new(225.0, 150.0));
                                    ui.label(
                                        egui::RichText::new("◈  AUTHORED THEATER")
                                            .small()
                                            .color(CYAN),
                                    );
                                    ui.add_space(12.0);
                                    ui.label(egui::RichText::new(name).size(19.0).strong());
                                    ui.label(egui::RichText::new(detail).small().color(MUTED));
                                    ui.add_space(18.0);
                                    if ui
                                        .add_sized(
                                            [190.0, 34.0],
                                            egui::Button::new("DEPLOY  →")
                                                .fill(Color32::from_rgb(24, 83, 88)),
                                        )
                                        .clicked()
                                    {
                                        self.launch(id);
                                    }
                                });
                        }
                    });
                    ui.add_space(18.0);
                    ui.separator();
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("MULTIPLAYER").strong().color(CYAN));
                        egui::ComboBox::from_id_salt("lan-map")
                            .selected_text(self.lan_map.to_uppercase())
                            .show_ui(ui, |ui| {
                                for (id, name) in [
                                    ("dustdevil", "DUST DEVIL"),
                                    ("frostline", "FROSTLINE"),
                                    ("breakwater", "BREAKWATER"),
                                    ("serpent", "SERPENT"),
                                    ("tripoint", "TRIPOINT"),
                                    ("crossroads", "CROSSROADS"),
                                    ("atoll", "ATOLL"),
                                    ("whiteout", "WHITEOUT"),
                                    ("slagworks", "SLAGWORKS"),
                                    ("starfall", "STARFALL"),
                                    ("manifold", "MANIFOLD"),
                                    ("sixwinds", "SIX WINDS"),
                                    ("circuit", "CIRCUIT"),
                                    ("twinfronts", "TWIN FRONTS"),
                                ] {
                                    ui.selectable_value(&mut self.lan_map, id.into(), name);
                                }
                            });
                        egui::ComboBox::from_id_salt("lan-players")
                            .selected_text(format!("{} PLAYERS", self.lan_players))
                            .show_ui(ui, |ui| {
                                for count in 2..=16 {
                                    ui.selectable_value(
                                        &mut self.lan_players,
                                        count,
                                        format!("{count} PLAYERS"),
                                    );
                                }
                            });
                    });
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Commander").small().color(MUTED));
                        ui.add_sized(
                            [120.0, 26.0],
                            egui::TextEdit::singleline(&mut self.commander_name),
                        );
                        ui.label(egui::RichText::new("Invite code").small().color(MUTED));
                        ui.add_sized(
                            [100.0, 26.0],
                            egui::TextEdit::singleline(&mut self.join_code),
                        );
                        if ui.button("HOST MATCH").clicked() {
                            let map = self.lan_map.clone();
                            self.host_lan_match(&map);
                        }
                        if ui.button("SCAN LAN").clicked() {
                            match LanClient::discover(
                                Duration::from_millis(400),
                                DEFAULT_DISCOVERY_PORT,
                            ) {
                                Ok(found) => {
                                    self.discovered = found;
                                    self.status =
                                        format!("LAN SCAN // {} MATCHES", self.discovered.len());
                                }
                                Err(error) => self.status = format!("LAN SCAN FAILED // {error}"),
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Internet directory")
                                .small()
                                .color(MUTED),
                        );
                        ui.add_sized(
                            [250.0, 26.0],
                            egui::TextEdit::singleline(&mut self.directory_address)
                                .hint_text("match.example.com:20302"),
                        );
                        if ui.button("FIND INTERNET MATCHES").clicked() {
                            let directory = self.directory_address.to_socket_addrs().ok().and_then(
                                |addresses| addresses.into_iter().find(SocketAddr::is_ipv4),
                            );
                            match directory {
                                Some(address) => match LanClient::discover_directory(
                                    address,
                                    Duration::from_secs(2),
                                ) {
                                    Ok(found) => {
                                        self.discovered = found;
                                        self.status = format!(
                                            "INTERNET DIRECTORY // {} OPEN MATCHES",
                                            self.discovered.len()
                                        );
                                    }
                                    Err(error) => {
                                        self.status = format!("DIRECTORY QUERY FAILED // {error}")
                                    }
                                },
                                None => self.status = "ENTER A MATCH DIRECTORY HOST:PORT".into(),
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Host address (LAN or internet)")
                                .small()
                                .color(MUTED),
                        );
                        ui.add_sized(
                            [240.0, 26.0],
                            egui::TextEdit::singleline(&mut self.manual_address)
                                .hint_text("host.example.com:20300"),
                        );
                        if ui.button("JOIN ADDRESS").clicked() {
                            let address =
                                self.manual_address
                                    .to_socket_addrs()
                                    .ok()
                                    .and_then(|addresses| {
                                        addresses.into_iter().find(SocketAddr::is_ipv4)
                                    });
                            match address {
                                Some(address) => {
                                    let code = self.join_code.clone();
                                    self.join_lan(address, &code);
                                }
                                None => {
                                    self.status =
                                        "JOIN FAILED // ENTER HOSTNAME:PORT AND INVITE CODE".into()
                                }
                            }
                        }
                    });
                    let sessions: Vec<_> = self
                        .discovered
                        .iter()
                        .map(|a| {
                            (
                                a.name.clone(),
                                a.map.clone(),
                                a.address,
                                a.code.clone(),
                                a.players,
                                a.capacity,
                                a.started,
                            )
                        })
                        .collect();
                    for (name, map, address, code, players, capacity, started) in sessions {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{name} · {} · {players}/{capacity} · {address}",
                                    map.to_uppercase()
                                ))
                                .small()
                                .color(MUTED),
                            );
                            if ui
                                .add_enabled(
                                    !started && players < capacity,
                                    egui::Button::new("JOIN"),
                                )
                                .clicked()
                            {
                                let code = if code.is_empty() {
                                    self.join_code.clone()
                                } else {
                                    code
                                };
                                self.join_lan(address, &code);
                            }
                        });
                    }
                    ui.add_space(32.0);
                    ui.label(
                        egui::RichText::new(&self.status)
                            .monospace()
                            .small()
                            .color(MUTED),
                    );
                });
            });
    }

    fn match_view(&mut self, ui: &mut egui::Ui) {
        self.step_simulation();
        egui::Panel::left("forces")
            .resizable(false)
            .exact_size(238.0)
            .frame(egui::Frame::new().fill(PANEL).inner_margin(14.0))
            .show(ui, |ui| self.force_panel(ui));
        egui::Panel::right("inspect")
            .resizable(false)
            .exact_size(282.0)
            .frame(egui::Frame::new().fill(PANEL).inner_margin(14.0))
            .show(ui, |ui| {
                if let Some(command) = self.inspector(ui) {
                    self.submit(command);
                }
            });
        egui::Panel::bottom("footer")
            .exact_size(36.0)
            .frame(
                egui::Frame::new()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(14, 6)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("LMB SELECT").small().color(CYAN));
                    ui.label(egui::RichText::new("·").color(LINE));
                    ui.label(
                    egui::RichText::new("RMB MOVE / ATTACK")
                            .small()
                            .color(MUTED),
                    );
                    ui.label(egui::RichText::new("·").color(LINE));
                    ui.label(
                        egui::RichText::new("WHEEL ZOOM  /  MMB PAN")
                            .small()
                            .color(MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new("LOCAL BUILD  ·  DETERMINISTIC CORE")
                                .small()
                                .monospace()
                                .color(MUTED),
                        )
                    });
                });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG).inner_margin(0.0))
            .show(ui, |ui| self.tactical_map(ui));
        if !self.paused {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(16));
        }
    }

    fn step_simulation(&mut self) {
        if let Some(host) = &mut self.lan_host {
            host.poll();
        }
        if let Some(client) = &mut self.lan_client {
            client.poll();
        }
        let mut network_status = None;
        if let Some(host) = &mut self.lan_host {
            for event in host.drain_events() {
                network_status = Some(match event {
                    LanEvent::PeerJoined { name, .. } => {
                        format!("LAN PEER JOINED // {name} // SYNCING")
                    }
                    LanEvent::PeerLeft { resumable, .. } => {
                        if resumable {
                            "LAN PEER LOST // PAUSED // RECONNECT WINDOW 60S".into()
                        } else {
                            "LAN PEER EXPIRED // MATCH PAUSED".into()
                        }
                    }
                    LanEvent::Resyncing => "NETWORK RECOVERY // WAITING FOR PEERS".into(),
                    LanEvent::Resynced => "NETWORK RECOVERED // SYNCHRONIZING".into(),
                    _ => self.status.clone(),
                });
            }
        }
        if let Some(client) = &mut self.lan_client {
            for event in client.drain_events() {
                network_status = Some(match event {
                    LanEvent::Desync { .. } => "LAN DESYNC // MATCH PAUSED BY HOST CHECKSUM".into(),
                    LanEvent::CommandRejected(error) => format!("ORDER REJECTED // {error}"),
                    LanEvent::PeerLeft { .. } => "HOST PAUSED // PEER DISCONNECTED".into(),
                    LanEvent::Disconnected(error) => format!("LAN DISCONNECTED // {error}"),
                    LanEvent::Resyncing => {
                        "NETWORK RESYNC // INSTALLING AUTHORITATIVE STATE".into()
                    }
                    LanEvent::Resynced => "NETWORK RESYNC COMPLETE // WAITING FOR HOST".into(),
                    _ => self.status.clone(),
                });
            }
        }
        if let Some(status) = network_status {
            self.status = status;
        }
        if self.lan_host.as_ref().is_some_and(LanHost::is_started) {
            self.status = format!("LAN MATCH LIVE // CODE {}", self.join_code);
        } else if self.lan_client.as_ref().is_some_and(LanClient::is_started)
            && (self.status.contains("SYNCING")
                || self.status.contains("WAITING FOR HOST")
                || self.status.contains("RECOVERED"))
        {
            self.status = "NETWORK MATCH LIVE // LOCKSTEP".into();
        }
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32().min(0.1);
        self.last = now;
        if self.paused && self.lan_host.is_none() && self.lan_client.is_none() {
            self.accumulator = 0.0;
            return;
        }
        self.accumulator += dt;
        if let Some(host) = &mut self.lan_host {
            while self.accumulator >= 1.0 / 30.0 {
                host.step();
                self.accumulator -= 1.0 / 30.0;
            }
        } else if let Some(client) = &mut self.lan_client {
            while self.accumulator >= 1.0 / 30.0 {
                client.step();
                self.accumulator -= 1.0 / 30.0;
            }
        } else if let Some(game) = &mut self.game {
            while self.accumulator >= 1.0 / 30.0 {
                game.ai_step(1, 1).ok();
                game.step();
                self.accumulator -= 1.0 / 30.0;
            }
        }
    }

    fn force_panel(&self, ui: &mut egui::Ui) {
        section(ui, "COMMAND", "01");
        ui.add_space(8.0);
        if let Some(game) = self.game_ref() {
            for (index, p) in game.players.iter().enumerate() {
                let accent = if index == 0 { CYAN } else { ORANGE };
                egui::Frame::new()
                    .fill(PANEL_2)
                    .corner_radius(5.0)
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.colored_label(accent, "●");
                            ui.label(
                                egui::RichText::new(if index == 0 {
                                    "ATLANTIC COALITION"
                                } else {
                                    "IRON MERIDIAN"
                                })
                                .size(11.0)
                                .strong(),
                            );
                        });
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(format!("${}", p.credits))
                                .size(23.0)
                                .monospace(),
                        );
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("GRID").small().color(MUTED));
                            let color = if p.low_power { ORANGE } else { CYAN };
                            ui.colored_label(color, format!("{} / {}", p.power_use, p.power));
                            if p.low_power {
                                ui.colored_label(ORANGE, "LOW");
                            }
                        });
                    });
                ui.add_space(8.0);
            }
            let player = self.local_player();
            let own = game.entities.values().filter(|e| e.owner == player);
            let units = own.clone().filter(|e| e.kind == EntityKind::Unit).count();
            let buildings = own.filter(|e| e.kind == EntityKind::Building).count();
            ui.label(
                egui::RichText::new("FIELD STATUS")
                    .small()
                    .strong()
                    .color(MUTED),
            );
            ui.add_space(4.0);
            stat_row(ui, "COMBAT UNITS", &format!("{units:02}"));
            stat_row(ui, "STRUCTURES", &format!("{buildings:02}"));
            stat_row(
                ui,
                "SUPPLY SITES",
                &format!("{:02}", game.piles.iter().filter(|p| p.amount > 0).count()),
            );
            ui.add_space(14.0);
            section(ui, "ORDERS", "02");
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(
                    "Select a unit, then right-click the theater to issue an order.",
                )
                .small()
                .color(MUTED),
            );
        }
    }

    fn inspector(&self, ui: &mut egui::Ui) -> Option<Command> {
        let mut command = None;
        section(ui, "INTELLIGENCE", "03");
        ui.add_space(12.0);
        if let Some(game) = self.game_ref() {
            ui.label(
                egui::RichText::new("DUST DEVIL  /  SECTOR 07")
                    .size(12.0)
                    .strong(),
            );
            ui.label(
                egui::RichText::new("ARID CANYON · VISIBILITY CLEAR")
                    .small()
                    .color(MUTED),
            );
            ui.add_space(14.0);
            ui.label(
                egui::RichText::new("SELECTED ELEMENTS")
                    .small()
                    .strong()
                    .color(MUTED),
            );
            let selected: Vec<_> = self
                .selected
                .iter()
                .filter_map(|id| game.entities.get(id))
                .collect();
            if selected.is_empty() {
                ui.add_space(8.0);
                ui.label(egui::RichText::new("No elements selected").color(MUTED));
            }
            for e in selected.iter().take(8) {
                egui::Frame::new()
                    .fill(PANEL_2)
                    .corner_radius(4.0)
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        let name = e
                            .catalog_id
                            .as_deref()
                            .unwrap_or("FIELD UNIT")
                            .to_uppercase();
                        ui.label(egui::RichText::new(name).small().strong());
                        ui.label(
                            egui::RichText::new(format!("HULL  {} / {}", e.hp, e.spec.hp))
                                .small()
                                .monospace()
                                .color(CYAN),
                        );
                        health_bar(ui, e.hp as f32 / e.spec.hp.max(1) as f32);
                        let status = if e.inside.is_some() {
                            "INSIDE"
                        } else {
                            order_name(&e.order)
                        };
                        ui.label(egui::RichText::new(status).small().color(MUTED));
                        let seats = game.seats(e);
                        if seats > 0 && e.owner == self.local_player() {
                            let inside = game.occupants(e);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "ABOARD  {} / {}",
                                        game.seats_used(e),
                                        seats
                                    ))
                                    .small()
                                    .monospace()
                                    .color(CYAN),
                                );
                                if !inside.is_empty() && ui.small_button("UNLOAD").clicked() {
                                    command = Some(Command::Unload {
                                        carrier: e.id,
                                        one: None,
                                    });
                                }
                            });
                        }
                    });
                ui.add_space(5.0);
            }
            ui.add_space(18.0);
            section(ui, "THEATER MAP", "04");
            ui.add_space(8.0);
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 180.0), Sense::hover());
            ui.painter()
                .rect_filled(rect, 4.0, Color32::from_rgb(20, 34, 36));
            ui.painter()
                .rect_stroke(rect, 4.0, Stroke::new(1.0, LINE), egui::StrokeKind::Inside);
            let world = game.half_extent_milli as f32;
            let team = game.players.get(self.local_player()).map_or(0, |p| p.team);
            for e in game.entities.values().filter(|e| game.sees(team, e)) {
                let p = Pos2::new(
                    rect.center().x + e.x as f32 / world * rect.width() * 0.46,
                    rect.center().y + e.z as f32 / world * rect.height() * 0.46,
                );
                let c = if e.owner == self.local_player() {
                    CYAN
                } else if e.owner == 1 {
                    ORANGE
                } else {
                    MUTED
                };
                ui.painter().circle_filled(
                    p,
                    if e.kind == EntityKind::Building {
                        3.5
                    } else {
                        2.0
                    },
                    c,
                );
            }
            ui.add_space(14.0);
            section(ui, "SECTOR CONTROL", "05");
            ui.add_space(8.0);
            for o in &game.objectives {
                let owner = o.owner.map_or("NEUTRAL", |p| {
                    if p == self.local_player() {
                        "FRIENDLY"
                    } else {
                        "HOSTILE"
                    }
                });
                stat_row(
                    ui,
                    &format!("{:?} {:02}", o.kind, o.id + 1).to_uppercase(),
                    owner,
                );
            }
        }
        command
    }

    fn tactical_map(&mut self, ui: &mut egui::Ui) {
        if self.gpu_3d && ui.input(|i| i.key_pressed(egui::Key::V)) {
            self.view_3d = !self.view_3d;
        }
        if self.view_3d {
            self.tactical_3d(ui);
            return;
        }
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, Color32::from_rgb(24, 31, 26));
        let Some(game) = self.game_ref() else {
            return;
        };
        let extent = game.half_extent_milli as f32;
        let terrain_n = game.terrain.as_ref().map_or(0, |t| t.n);
        let local_team = game
            .players
            .get(self.local_player())
            .map_or(0, |p| p.team);
        let entities: Vec<_> = game
            .entities
            .values()
            .filter(|e| e.inside.is_none() && game.sees(local_team, e))
            .map(|e| {
                let size = e
                    .catalog_id
                    .as_deref()
                    .and_then(|id| faultline_core::GameCatalog::embedded().building(id))
                    .and_then(|d| d["size"].as_f64())
                    .unwrap_or(2.0) as f32;
                (
                    e.id,
                    e.owner,
                    e.kind,
                    e.x,
                    e.z,
                    e.spec.class,
                    e.hp,
                    e.spec.hp,
                    size,
                )
            })
            .collect();
        let objectives: Vec<_> = game
            .objectives
            .iter()
            .map(|o| (o.x, o.z, o.owner))
            .collect();
        let camera = self.camera;
        let local_player = self.local_player();
        let scale = (rect.width().min(rect.height()) * 0.47 / (extent / 1000.0)) * self.zoom;
        let world_to_screen = |x: i32, z: i32| {
            Pos2::new(
                rect.center().x + (x as f32 / 1000.0 - camera[0]) * scale,
                rect.center().y + (z as f32 / 1000.0 - camera[1]) * scale,
            )
        };
        let grid = scale * 20.0;
        if grid > 8.0 {
            let mut x = rect.left() + (rect.center().x % grid);
            while x < rect.right() {
                painter.line_segment(
                    [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                    Stroke::new(0.5, Color32::from_rgba_unmultiplied(137, 151, 129, 22)),
                );
                x += grid;
            }
            let mut y = rect.top() + (rect.center().y % grid);
            while y < rect.bottom() {
                painter.line_segment(
                    [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                    Stroke::new(0.5, Color32::from_rgba_unmultiplied(137, 151, 129, 22)),
                );
                y += grid;
            }
        }
        // Ground shaded by height and passability in 4-unit cells, under fog
        // of war: full colour where seen now, dimmed where explored, near
        // black where never seen.
        if let (Some(terrain), true) = (game.terrain.as_ref(), game.vision.size > 0) {
            let cell = faultline_core::VISION_CELL as f32;
            let half = extent / 1000.0;
            let n = game.vision.size;
            for cz in 0..n {
                let z0 = cz as f32 * cell - half;
                for cx in 0..n {
                    let x0 = cx as f32 * cell - half;
                    let a = world_to_screen((x0 * 1000.0) as i32, (z0 * 1000.0) as i32);
                    let b = world_to_screen(
                        ((x0 + cell) * 1000.0) as i32,
                        ((z0 + cell) * 1000.0) as i32,
                    );
                    let r = Rect::from_two_pos(a, b);
                    if !rect.intersects(r) {
                        continue;
                    }
                    let mx = ((x0 + cell / 2.0) * 1000.0) as i32;
                    let mz = ((z0 + cell / 2.0) * 1000.0) as i32;
                    let (tx, tz) = terrain.world_cell(mx, mz);
                    let base = if !terrain.walkable_cell(tx, tz, true) {
                        [38.0, 46.0, 52.0]
                    } else {
                        let h = (terrain.height_at(mx, mz) as f32 / 12.0).clamp(0.0, 1.0);
                        [56.0 + 60.0 * h, 62.0 + 50.0 * h, 44.0 + 30.0 * h]
                    };
                    let light = if !game.fog {
                        1.0
                    } else {
                        match game.vision.cell_state(local_team, cx, cz) {
                            (true, _) => 1.0,
                            (false, true) => 0.55,
                            (false, false) => 0.18,
                        }
                    };
                    let c = Color32::from_rgb(
                        (base[0] * light) as u8,
                        (base[1] * light) as u8,
                        (base[2] * light) as u8,
                    );
                    painter.rect_filled(r.expand(0.5), 0.0, c);
                }
            }
        }
        // Stream only visible units and structures into the painter; simulation remains on fixed 30 Hz steps.
        for &(id, owner, kind, x, z, class, hp_value, max_hp, size_value) in &entities {
            let p = world_to_screen(x, z);
            if !rect.expand(28.0).contains(p) {
                continue;
            }
            let own = owner == local_player;
            let color = if own {
                CYAN
            } else if owner == 1 {
                ORANGE
            } else {
                Color32::from_rgb(180, 169, 131)
            };
            let selected = self.selected.contains(&id);
            if selected {
                painter.circle_stroke(p, 13.0, Stroke::new(1.5, Color32::WHITE));
            }
            if kind == EntityKind::Building {
                let size = (size_value * scale * 0.55).clamp(8.0, 34.0);
                let r = Rect::from_center_size(p, Vec2::splat(size));
                painter.rect_filled(
                    r,
                    2.0,
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 110),
                );
                painter.rect_stroke(r, 2.0, Stroke::new(1.0, color), egui::StrokeKind::Inside);
            } else {
                let radius = if class == UnitClass::Infantry {
                    4.0
                } else {
                    6.0
                };
                painter.circle_filled(p, radius, color);
                painter.circle_stroke(p, radius, Stroke::new(1.0, Color32::from_rgb(8, 13, 16)));
            }
            let hp = (hp_value as f32 / max_hp.max(1) as f32).clamp(0.0, 1.0);
            let bar = Rect::from_min_size(p + Vec2::new(-9.0, 10.0), Vec2::new(18.0, 2.0));
            painter.rect_filled(bar, 0.0, Color32::from_gray(35));
            painter.rect_filled(
                Rect::from_min_size(bar.min, Vec2::new(bar.width() * hp, 2.0)),
                0.0,
                color,
            );
        }
        for &(x, z, owner) in &objectives {
            let p = world_to_screen(x, z);
            let color = owner.map_or(MUTED, |o| if o == local_player { CYAN } else { ORANGE });
            painter.circle_stroke(p, 8.0, Stroke::new(1.0, color));
            painter.circle_filled(p, 2.5, color);
        }
        if response.dragged_by(egui::PointerButton::Middle) {
            let d = response.drag_delta();
            self.camera[0] -= d.x / scale;
            self.camera[1] -= d.y / scale;
        }
        if response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                self.zoom = (self.zoom * (scroll * 0.001).exp()).clamp(0.55, 2.8);
            }
        }
        if response.clicked_by(egui::PointerButton::Primary) {
            if let Some(pos) = response.interact_pointer_pos() {
                let found = entities
                    .iter()
                    .filter(|e| e.1 == local_player)
                    .min_by_key(|e| {
                        let p = world_to_screen(e.3, e.4);
                        ((p.x - pos.x).powi(2) + (p.y - pos.y).powi(2)) as i32
                    });
                self.selected.clear();
                if let Some(e) = found {
                    let p = world_to_screen(e.3, e.4);
                    if p.distance(pos) < 18.0 {
                        self.selected.push(e.0);
                    }
                }
            }
        }
        if response.clicked_by(egui::PointerButton::Secondary) {
            if let Some(pos) = response.interact_pointer_pos() {
                let x = ((pos.x - rect.center().x) / scale + self.camera[0]) * 1000.0;
                let z = ((pos.y - rect.center().y) / scale + self.camera[1]) * 1000.0;
                let clicked_entity = entities.iter().filter(|e| e.1 != local_player)
                    .filter_map(|e| {
                        let screen = world_to_screen(e.3, e.4);
                        let radius = if e.2 == EntityKind::Building { (e.8 * scale * 0.55).max(10.0) } else { 12.0 };
                        (screen.distance(pos) <= radius).then_some((screen.distance(pos), e.0))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|(_, id)| id);
                let carrier = entities.iter().filter(|e| e.1 == local_player && !self.selected.contains(&e.0))
                    .filter(|e| world_to_screen(e.3, e.4).distance(pos) <= if e.2 == EntityKind::Building { (e.8 * scale * 0.55).max(10.0) } else { 12.0 })
                    .map(|e| e.0)
                    .find(|id| self.game_ref().and_then(|g| g.entities.get(id).map(|c| g.seats(c) > 0)).unwrap_or(false));
                let command = if let Some(target) = clicked_entity {
                    Command::Attack { ids: self.selected.clone(), target }
                } else if let Some(target) = carrier {
                    Command::Enter { ids: self.selected.clone(), target }
                } else {
                    Command::Move { ids: self.selected.clone(), x: x.round() as i32, z: z.round() as i32 }
                };
                if let Some(host) = &mut self.lan_host {
                    if let Err(error) = host.submit_local(command) { self.status = format!("ORDER REJECTED // {error:?}"); }
                } else if let Some(client) = &mut self.lan_client {
                    if let Err(error) = client.submit(command) { self.status = format!("ORDER REJECTED // {error:?}"); }
                } else if let Some(game) = &mut self.game {
                    if let Err(error) = game.command(0, command) { self.status = format!("ORDER REJECTED // {error:?}"); }
                }
            }
        }
        painter.text(
            rect.left_top() + Vec2::new(14.0, 12.0),
            Align2::LEFT_TOP,
            format!(
                "{}  /  {} × {}",
                self.map_id.to_uppercase(),
                terrain_n,
                terrain_n
            ),
            FontId::monospace(11.0),
            Color32::from_rgba_unmultiplied(220, 231, 232, 150),
        );
        painter.text(
            rect.right_top() + Vec2::new(-14.0, 12.0),
            Align2::RIGHT_TOP,
            format!("ZOOM {:03}%", (self.zoom * 100.0) as i32),
            FontId::monospace(11.0),
            CYAN,
        );
    }
}

impl DesktopApp {
    fn submit(&mut self, command: Command) {
        let result = if let Some(host) = &mut self.lan_host {
            host.submit_local(command).map(|_| ())
        } else if let Some(client) = &mut self.lan_client {
            client.submit(command).map(|_| ())
        } else if let Some(game) = &mut self.game {
            game.command(0, command)
        } else {
            Ok(())
        };
        if let Err(error) = result {
            self.status = format!("ORDER REJECTED // {error:?}");
        }
    }

    /// Terrain mesh for the 3D view, rebuilt when the fog changes.
    fn terrain_mesh(&mut self, team: u8) -> Option<(Arc<Vec<view3d::TerrainVertex>>, u32, u64)> {
        let game = self.game_ref()?;
        let terrain = game.terrain.as_ref()?;
        let version = game.tick / faultline_core::VISION_TICKS + 1;
        if let Some((map, v, mesh, side)) = &self.terrain_mesh {
            if *map == self.map_id && *v == version {
                return Some((mesh.clone(), *side, version));
            }
        }
        let n = terrain.n as i32;
        let side = (n + 1) as u32;
        let half = terrain.half_extent_milli;
        let cell = half * 2 / n;
        let height = |x: i32, z: i32| terrain.height_at(x.clamp(-half, half), z.clamp(-half, half)) as f32;
        let mut vertices = Vec::with_capacity((side * side) as usize);
        for cz in 0..=n {
            for cx in 0..=n {
                let x = -half + cx * cell;
                let z = -half + cz * cell;
                let h = height(x, z);
                // Light from the slope.
                let dx = height(x + cell, z) - height(x - cell, z);
                let dz = height(x, z + cell) - height(x, z - cell);
                let normal = glam::Vec3::new(-dx, 2.0 * cell as f32 / 1000.0, -dz).normalize();
                let light = 0.55 + 0.45 * normal.dot(glam::Vec3::new(0.45, 1.0, 0.35).normalize()).max(0.0);
                let (tx, tz) = terrain.world_cell(x.clamp(-half, half - 1), z.clamp(-half, half - 1));
                let base = if !terrain.walkable_cell(tx, tz, true) {
                    [0.30, 0.32, 0.33]
                } else {
                    let t = (h / 12.0).clamp(0.0, 1.0);
                    [0.50 + 0.25 * t, 0.46 + 0.20 * t, 0.32 + 0.14 * t]
                };
                let fog = if !game.fog {
                    1.0
                } else if game.sees_point(team, x, z) {
                    1.0
                } else if game.explored(team, x, z) {
                    0.5
                } else {
                    0.16
                };
                let k = light * fog;
                vertices.push(view3d::TerrainVertex {
                    pos: [x as f32 / 1000.0, h, z as f32 / 1000.0],
                    color: [base[0] * k, base[1] * k, base[2] * k],
                });
            }
        }
        let mesh = Arc::new(vertices);
        self.terrain_mesh = Some((self.map_id.clone(), version, mesh.clone(), side));
        Some((mesh, side, version))
    }

    fn tactical_3d(&mut self, ui: &mut egui::Ui) {
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let local_player = self.local_player();
        let Some(team) = self.game_ref().map(|g| g.players.get(local_player).map_or(0, |p| p.team)) else {
            return;
        };
        // Start each match looking at the player's own base.
        if self.centered_on.as_deref() != Some(self.map_id.as_str()) {
            if let Some(game) = self.game_ref() {
                if let Some(hq) = game.entities.values().find(|e| {
                    e.owner == local_player && e.kind == EntityKind::Building
                }) {
                    self.camera = [hq.x as f32 / 1000.0, hq.z as f32 / 1000.0 + 10.0];
                }
            }
            self.centered_on = Some(self.map_id.clone());
            self.zoom = 1.0;
        }
        let Some((mesh, side, version)) = self.terrain_mesh(team) else {
            return;
        };
        let distance = 110.0 / self.zoom;
        let selected = self.selected.clone();
        let right_click = response
            .clicked_by(egui::PointerButton::Secondary)
            .then(|| response.interact_pointer_pos())
            .flatten();
        let game = self.game_ref().expect("checked above");
        let extent = game.half_extent_milli as f32 / 1000.0;
        let ground = |x: f32, z: f32| {
            game.terrain_height_at((x * 1000.0) as i32, (z * 1000.0) as i32)
                .unwrap_or(0.0) as f32
        };
        let target = glam::Vec3::new(self.camera[0], ground(self.camera[0], self.camera[1]), self.camera[1]);
        let camera = view3d::Camera::new(rect, target, distance);
        let catalog = faultline_core::GameCatalog::embedded();
        let mut instances = Vec::new();
        // (id, owner, kind, screen position of the top, hp fraction)
        let mut marks: Vec<(u32, usize, EntityKind, Pos2, f32)> = Vec::new();
        for e in game.entities.values().filter(|e| e.inside.is_none() && game.sees(team, e)) {
            let x = e.x as f32 / 1000.0;
            let z = e.z as f32 / 1000.0;
            let y = ground(x, z);
            let own = e.owner == local_player;
            let mut color = if own {
                [0.32, 0.84, 0.86, 1.0]
            } else if game.players.get(e.owner).is_some_and(|p| p.team == team) {
                [0.45, 0.75, 0.45, 1.0]
            } else {
                [0.93, 0.55, 0.25, 1.0]
            };
            if selected.contains(&e.id) {
                color = [color[0] * 0.5 + 0.5, color[1] * 0.5 + 0.5, color[2] * 0.5 + 0.5, 1.0];
            }
            let (size, lift) = if e.kind == EntityKind::Building {
                let s = e
                    .catalog_id
                    .as_deref()
                    .and_then(|id| catalog.building(id))
                    .and_then(|d| d["size"].as_f64())
                    .unwrap_or(2.0) as f32;
                let built = e.construction.as_ref().map_or(1.0, |c| {
                    0.25 + 0.75 * c.ticks_done as f32 / c.ticks_required.max(1) as f32
                });
                if e.construction.is_some() {
                    color = [color[0] * 0.6, color[1] * 0.6, color[2] * 0.6, 1.0];
                }
                ([s * 1.8, (1.2 + s * 0.7) * built, s * 1.8], 0.0)
            } else {
                match e.spec.class {
                    UnitClass::Infantry => ([0.8, 1.7, 0.8], 0.0),
                    UnitClass::Aircraft => ([2.6, 0.9, 2.6], if e.parked { 0.0 } else { 9.0 }),
                    UnitClass::HeavyVehicle => ([2.6, 1.6, 3.4], 0.0),
                    _ => ([2.0, 1.3, 2.8], 0.0),
                }
            };
            instances.push(view3d::Instance {
                base: [x, y + lift, z],
                size,
                color,
            });
            if let Some(top) = camera.project(glam::Vec3::new(x, y + lift + size[1] + 0.6, z)) {
                let hp = (e.hp as f32 / e.spec.hp.max(1) as f32).clamp(0.0, 1.0);
                marks.push((e.id, e.owner, e.kind, top, hp));
            }
        }
        for o in &game.objectives {
            let (x, z) = (o.x as f32 / 1000.0, o.z as f32 / 1000.0);
            let c = match o.owner {
                None => [0.62, 0.62, 0.58, 1.0],
                Some(p) if game.players.get(p).is_some_and(|q| q.team == team) => [0.32, 0.84, 0.86, 1.0],
                Some(_) => [0.93, 0.55, 0.25, 1.0],
            };
            instances.push(view3d::Instance { base: [x, ground(x, z), z], size: [1.0, 4.5, 1.0], color: c });
        }
        for p in &game.piles {
            if p.amount <= 0 {
                continue;
            }
            let (x, z) = (p.x as f32 / 1000.0, p.z as f32 / 1000.0);
            instances.push(view3d::Instance { base: [x, ground(x, z), z], size: [2.4, 0.9, 2.4], color: [0.78, 0.66, 0.30, 1.0] });
        }
        let nearest = |pos: Pos2, mine: bool| {
            marks
                .iter()
                .filter(|m| (m.1 == local_player) == mine)
                .map(|m| ((m.3 + Vec2::new(0.0, 8.0)).distance(pos), m.0, m.2))
                .filter(|m| m.0 < if m.2 == EntityKind::Building { 26.0 } else { 18.0 })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|m| m.1)
        };
        let order = right_click.filter(|_| !selected.is_empty()).and_then(|pos| {
            if let Some(target) = nearest(pos, false) {
                Some(Command::Attack { ids: selected.clone(), target })
            } else if let Some(target) = nearest(pos, true)
                .filter(|id| !selected.contains(id))
                .filter(|id| game.entities.get(id).is_some_and(|c| game.seats(c) > 0))
            {
                Some(Command::Enter { ids: selected.clone(), target })
            } else {
                camera.pick(pos, &ground).map(|(x, z)| Command::Move {
                    ids: selected.clone(),
                    x: (x * 1000.0).round() as i32,
                    z: (z * 1000.0).round() as i32,
                })
            }
        });
        let clicked = response
            .clicked_by(egui::PointerButton::Primary)
            .then(|| response.interact_pointer_pos())
            .flatten()
            .map(|pos| nearest(pos, true));

        let painter = ui.painter_at(rect);
        painter.add(egui::Shape::Callback(egui_wgpu_callback(rect, view3d::Frame {
            camera,
            terrain: mesh,
            terrain_side: side,
            terrain_version: version,
            instances,
            sky: [0.035, 0.055, 0.07],
        })));
        for &(id, owner, _, top, hp) in &marks {
            if !rect.contains(top) {
                continue;
            }
            let color = if owner == local_player { CYAN } else { ORANGE };
            if selected.contains(&id) {
                painter.circle_stroke(top + Vec2::new(0.0, 8.0), 10.0, Stroke::new(1.5, Color32::WHITE));
            }
            if hp < 1.0 || selected.contains(&id) {
                let bar = Rect::from_min_size(top + Vec2::new(-9.0, -4.0), Vec2::new(18.0, 2.5));
                painter.rect_filled(bar, 0.0, Color32::from_gray(35));
                painter.rect_filled(Rect::from_min_size(bar.min, Vec2::new(bar.width() * hp, 2.5)), 0.0, color);
            }
        }
        painter.text(
            rect.left_top() + Vec2::new(14.0, 12.0),
            Align2::LEFT_TOP,
            format!("{}  /  3D  ·  V FOR 2D MAP", self.map_id.to_uppercase()),
            FontId::monospace(11.0),
            Color32::from_rgba_unmultiplied(220, 231, 232, 170),
        );

        if let Some(hit) = clicked {
            self.selected.clear();
            self.selected.extend(hit);
        }
        if let Some(command) = order {
            self.submit(command);
        }
        // Camera: middle drag pans, wheel zooms, arrow keys pan.
        let units_per_px = distance / rect.height().max(1.0) * 1.1;
        if response.dragged_by(egui::PointerButton::Middle) {
            let d = response.drag_delta();
            self.camera[0] -= d.x * units_per_px;
            self.camera[1] -= d.y * units_per_px * 1.3;
        }
        let (kx, kz) = ui.input(|i| {
            let k = |a, b| f32::from(u8::from(i.key_down(a))) - f32::from(u8::from(i.key_down(b)));
            (k(egui::Key::ArrowRight, egui::Key::ArrowLeft), k(egui::Key::ArrowDown, egui::Key::ArrowUp))
        });
        self.camera[0] = (self.camera[0] + kx * distance * 0.02).clamp(-extent, extent);
        self.camera[1] = (self.camera[1] + kz * distance * 0.02).clamp(-extent, extent + 20.0);
        if response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                self.zoom = (self.zoom * (scroll * 0.001).exp()).clamp(0.35, 3.0);
            }
        }
    }
}

fn egui_wgpu_callback(rect: Rect, frame: view3d::Frame) -> egui::PaintCallback {
    eframe::egui_wgpu::Callback::new_paint_callback(rect, frame)
}

impl eframe::App for DesktopApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.top_bar(ui);
        match self.screen {
            Screen::Landing => self.landing(ui),
            Screen::Match => self.match_view(ui),
        }
    }
}

fn section(ui: &mut egui::Ui, name: &str, num: &str) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(num).small().monospace().color(CYAN));
        ui.label(
            egui::RichText::new(name)
                .small()
                .strong()
                .extra_letter_spacing(1.3),
        );
    });
    ui.separator();
}
fn stat_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).small().color(MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(value).small().monospace())
        });
    });
}
fn health_bar(ui: &mut egui::Ui, f: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 3.0), Sense::hover());
    ui.painter().rect_filled(r, 0.0, LINE);
    ui.painter().rect_filled(
        Rect::from_min_size(r.min, Vec2::new(r.width() * f.clamp(0.0, 1.0), r.height())),
        0.0,
        CYAN,
    );
}
fn order_name(o: &Order) -> &'static str {
    match o {
        Order::Idle => "STANDING BY",
        Order::Move { .. } => "MOVING",
        Order::Attack { .. } => "ENGAGING",
        Order::AttackMove { .. } => "ATTACK MOVE",
        Order::Guard { .. } => "GUARDING",
        Order::Capture { .. } => "CAPTURING",
        Order::Build { .. } => "CONSTRUCTING",
        Order::Haul { .. } => "HAULING",
        Order::Enter { .. } => "BOARDING",
    }
}
