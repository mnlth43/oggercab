use anyhow::Result;
use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect, Alignment},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Clear},
    Frame,
};

// Farben: Gothic · Minnesota Vikings · Altnordisch
const PURPLE: Color = Color::Rgb(79, 38, 131);
const GOLD: Color = Color::Rgb(255, 198, 47);
const DARK_BG: Color = Color::Rgb(12, 8, 18);
const RUNE_GRAY: Color = Color::Rgb(160, 150, 170);
const HIGHLIGHT: Color = Color::Rgb(200, 160, 255);

#[derive(Debug, Clone, PartialEq)]
pub enum Panel {
    Navigation,
    Content,
    Player,
}

#[derive(Debug, Clone)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_secs: u64,
    pub liked: bool,
}

pub struct App {
    pub panel: Panel,
    pub nav_index: usize,
    pub content_index: usize,
    pub search_mode: bool,
    pub search_query: String,
    pub tracks: Vec<Track>,
    pub current_track: Option<Track>,
    pub is_playing: bool,
    pub progress_secs: u64,
    pub volume: u8,
    pub status_message: String,
}

impl App {
    pub async fn new() -> Result<Self> {
        let tracks = vec![
            Track { id: "1".into(), title: "Bohemian Rhapsody".into(), artist: "Queen".into(), album: "A Night at the Opera".into(), duration_secs: 354, liked: false },
            Track { id: "2".into(), title: "Stairway to Heaven".into(), artist: "Led Zeppelin".into(), album: "Led Zeppelin IV".into(), duration_secs: 482, liked: true },
            Track { id: "3".into(), title: "Hotel California".into(), artist: "Eagles".into(), album: "Hotel California".into(), duration_secs: 391, liked: false },
            Track { id: "4".into(), title: "Imagine".into(), artist: "John Lennon".into(), album: "Imagine".into(), duration_secs: 183, liked: false },
            Track { id: "5".into(), title: "Smells Like Teen Spirit".into(), artist: "Nirvana".into(), album: "Nevermind".into(), duration_secs: 301, liked: false },
            Track { id: "6".into(), title: "Billie Jean".into(), artist: "Michael Jackson".into(), album: "Thriller".into(), duration_secs: 294, liked: false },
            Track { id: "7".into(), title: "Sweet Child O' Mine".into(), artist: "Guns N' Roses".into(), album: "Appetite for Destruction".into(), duration_secs: 356, liked: true },
            Track { id: "8".into(), title: "Enter Sandman".into(), artist: "Metallica".into(), album: "Metallica".into(), duration_secs: 331, liked: false },
        ];

        Ok(Self {
            panel: Panel::Content,
            nav_index: 0,
            content_index: 0,
            search_mode: false,
            search_query: String::new(),
            tracks,
            current_track: None,
            is_playing: false,
            progress_secs: 0,
            volume: 80,
            status_message: "øgger𐕣cab  │  / Suche  │  Space Play/Pause  │  n/p  │  l Like  │  Tab  │  q Quit".into(),
        })
    }

    pub fn start_search(&mut self) {
        self.search_mode = true;
        self.search_query.clear();
        self.status_message = "ᚠ Suche aktiv".into();
    }

    pub fn toggle_play_pause(&mut self) {
        if self.current_track.is_some() {
            self.is_playing = !self.is_playing;
            self.status_message = if self.is_playing { "▶ Playing".into() } else { "❚❚ Paused".into() };
        } else if let Some(track) = self.tracks.get(self.content_index).cloned() {
            self.current_track = Some(track);
            self.is_playing = true;
            self.progress_secs = 0;
            self.status_message = "ᚱ Wiedergabe gestartet".into();
        }
    }

    pub fn next_track(&mut self) {
        if self.tracks.is_empty() { return; }
        self.content_index = (self.content_index + 1) % self.tracks.len();
        if let Some(track) = self.tracks.get(self.content_index).cloned() {
            self.current_track = Some(track);
            self.progress_secs = 0;
            self.is_playing = true;
        }
    }

    pub fn prev_track(&mut self) {
        if self.tracks.is_empty() { return; }
        self.content_index = if self.content_index == 0 { self.tracks.len() - 1 } else { self.content_index - 1 };
        if let Some(track) = self.tracks.get(self.content_index).cloned() {
            self.current_track = Some(track);
            self.progress_secs = 0;
            self.is_playing = true;
        }
    }

    pub fn toggle_like(&mut self) {
        if let Some(track) = self.tracks.get_mut(self.content_index) {
            track.liked = !track.liked;
            self.status_message = if track.liked {
                format!("♥ {}", track.title)
            } else {
                format!("♡ {}", track.title)
            };
            if let Some(ref mut cur) = self.current_track {
                if cur.id == track.id { cur.liked = track.liked; }
            }
        }
    }

    pub fn select_next(&mut self) {
        match self.panel {
            Panel::Navigation => self.nav_index = (self.nav_index + 1).min(4),
            Panel::Content => if !self.tracks.is_empty() {
                self.content_index = (self.content_index + 1) % self.tracks.len();
            },
            Panel::Player => {}
        }
    }

    pub fn select_prev(&mut self) {
        match self.panel {
            Panel::Navigation => self.nav_index = self.nav_index.saturating_sub(1),
            Panel::Content => if !self.tracks.is_empty() {
                self.content_index = if self.content_index == 0 { self.tracks.len() - 1 } else { self.content_index - 1 };
            },
            Panel::Player => {}
        }
    }

    pub fn activate_selected(&mut self) {
        if self.panel == Panel::Content {
            if let Some(track) = self.tracks.get(self.content_index).cloned() {
                self.current_track = Some(track);
                self.is_playing = true;
                self.progress_secs = 0;
                self.status_message = "ᚢ Track gestartet".into();
            }
        }
    }

    pub fn next_panel(&mut self) {
        self.panel = match self.panel {
            Panel::Navigation => Panel::Content,
            Panel::Content => Panel::Player,
            Panel::Player => Panel::Navigation,
        };
    }

    pub fn prev_panel(&mut self) {
        self.panel = match self.panel {
            Panel::Navigation => Panel::Player,
            Panel::Content => Panel::Navigation,
            Panel::Player => Panel::Content,
        };
    }

    pub fn handle_mouse(&mut self, mouse: MouseEvent) {
        if mouse.kind == MouseEventKind::Down(MouseButton::Left) {
            self.status_message = format!("Maus {},{}", mouse.column, mouse.row);
        }
    }

    pub async fn on_tick(&mut self) {
        if self.is_playing {
            if let Some(ref track) = self.current_track {
                self.progress_secs = (self.progress_secs + 1).min(track.duration_secs);
                if self.progress_secs >= track.duration_secs {
                    self.next_track();
                }
            }
        }
    }
}

// ========== SPLASH ==========
pub fn draw_splash(f: &mut Frame) {
    let area = f.area();
    f.render_widget(Clear, area);

    let logo = r#"
      ██████╗  ██████╗  ██████╗ ███████╗██████╗  ██████╗ █████╗ ██████╗ 
     ██╔═══██╗██╔════╝ ██╔════╝ ██╔════╝██╔══██╗██╔════╝██╔══██╗██╔══██╗
     ██║   ██║██║  ███╗██║  ███╗█████╗  ██████╔╝██║     ███████║██████╔╝
     ██║   ██║██║   ██║██║   ██║██╔══╝  ██╔══██╗██║     ██╔══██║██╔══██╗
     ╚██████╔╝╚██████╔╝╚██████╔╝███████╗██║  ██║╚██████╗██║  ██║██████╔╝
      ╚═════╝  ╚═════╝  ╚═════╝ ╚══════╝╚═╝  ╚═╝ ╚═════╝╚═╝  ╚═╝╚═════╝ 
                          ø g g e r 𐕣 c a b
                     gothic · vikings · old norse
"#;

    let para = Paragraph::new(logo)
        .style(Style::default().fg(GOLD).bg(DARK_BG))
        .alignment(Alignment::Center);

    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Min(12),
            Constraint::Percentage(25),
        ])
        .split(area);

    f.render_widget(para, vertical[1]);
}

// ========== MAIN UI ==========
pub fn draw(f: &mut Frame, app: &App) {
    let bg = Block::default().style(Style::default().bg(DARK_BG));
    f.render_widget(bg, f.area());

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(8),
            Constraint::Length(9),
            Constraint::Length(1),
        ])
        .split(f.area());

    draw_main(f, app, chunks[0]);
    draw_now_playing(f, app, chunks[1]);
    draw_status(f, app, chunks[2]);
}

fn draw_main(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(22), Constraint::Min(40)])
        .split(area);

    draw_navigation(f, app, chunks[0]);
    draw_content(f, app, chunks[1]);
}

fn draw_navigation(f: &mut Frame, app: &App, area: Rect) {
    let items = ["ᚠ Mediathek", "ᚢ Suche", "ᚦ Playlists", "ᚨ Neue Musik", "ᚱ Artists"];
    let list_items: Vec<ListItem> = items.iter().enumerate().map(|(i, &label)| {
        let style = if i == app.nav_index && app.panel == Panel::Navigation {
            Style::default().fg(Color::Black).bg(GOLD).add_modifier(Modifier::BOLD)
        } else if i == app.nav_index {
            Style::default().fg(GOLD)
        } else {
            Style::default().fg(RUNE_GRAY)
        };
        ListItem::new(Line::from(Span::styled(format!(" {}", label), style)))
    }).collect();

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(PURPLE))
        .title(Span::styled(" øgger𐕣cab ", Style::default().fg(GOLD).add_modifier(Modifier::BOLD)))
        .style(Style::default().bg(DARK_BG));

    f.render_widget(List::new(list_items).block(block), area);
}

fn draw_content(f: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app.tracks.iter().enumerate().map(|(i, track)| {
        let like = if track.liked { "♥" } else { " " };
        let prefix = if i == app.content_index { "▶" } else { " " };
        let line = format!("{} {} {:02}:{:02}  {} – {}  [{}]",
            prefix, like,
            track.duration_secs / 60, track.duration_secs % 60,
            track.artist, track.title, track.album);

        let style = if i == app.content_index && app.panel == Panel::Content {
            Style::default().fg(Color::Black).bg(GOLD).add_modifier(Modifier::BOLD)
        } else if i == app.content_index {
            Style::default().fg(GOLD)
        } else {
            Style::default().fg(RUNE_GRAY)
        };
        ListItem::new(Line::from(Span::styled(line, style)))
    }).collect();

    let title = if app.search_mode {
        format!(" ᚢ Suche: {} ", app.search_query)
    } else {
        " Tracks ".into()
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(PURPLE))
        .title(Span::styled(title, Style::default().fg(HIGHLIGHT)))
        .style(Style::default().bg(DARK_BG));

    f.render_widget(List::new(items).block(block), area);
}

fn draw_now_playing(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(GOLD))
        .title(Span::styled(" ▓ NOW PLAYING ▓ ", Style::default().fg(GOLD).add_modifier(Modifier::BOLD)))
        .style(Style::default().bg(Color::Rgb(18, 10, 28)));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(20), Constraint::Min(30)])
        .split(inner);

    let cover = Paragraph::new("\n ╔══════════╗\n ║  COVER   ║\n ║  ART     ║\n ╚══════════╝")
        .style(Style::default().fg(PURPLE))
        .alignment(Alignment::Center);
    f.render_widget(cover, chunks[0]);

    let info_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Min(1),
        ])
        .split(chunks[1]);

    let (title, artist_album, duration) = if let Some(ref t) = app.current_track {
        (t.title.clone(), format!("{}  ·  {}", t.artist, t.album), t.duration_secs)
    } else {
        ("Kein Track".into(), "Enter oder Space drücken".into(), 0)
    };

    let title_line = Paragraph::new(vec![
        Line::from(Span::styled(title, Style::default().fg(GOLD).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled(artist_album, Style::default().fg(RUNE_GRAY))),
    ]);
    f.render_widget(title_line, info_chunks[0]);

    let bar_width = info_chunks[1].width.saturating_sub(16) as usize;
    let progress = if duration > 0 && bar_width > 0 {
        let pct = ((app.progress_secs as f64 / duration as f64) * bar_width as f64) as usize;
        format!("{:02}:{:02}  {}{}  {:02}:{:02}",
            app.progress_secs / 60, app.progress_secs % 60,
            "█".repeat(pct.min(bar_width)),
            "░".repeat(bar_width.saturating_sub(pct)),
            duration / 60, duration % 60)
    } else {
        "--:--  ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  --:--".into()
    };
    f.render_widget(Paragraph::new(progress).style(Style::default().fg(HIGHLIGHT)), info_chunks[1]);

    let play_icon = if app.is_playing { "❚❚" } else { "▶" };
    let like_icon = if app.current_track.as_ref().map(|t| t.liked).unwrap_or(false) { "♥" } else { "♡" };
    let controls = format!("  [◀]   [{play_icon}]   [▶▶]     [{like_icon} Like]     Vol {}%", app.volume);
    f.render_widget(
        Paragraph::new(controls).style(Style::default().fg(GOLD).add_modifier(Modifier::BOLD)),
        info_chunks[2],
    );
}

fn draw_status(f: &mut Frame, app: &App, area: Rect) {
    let status = Paragraph::new(app.status_message.as_str())
        .style(Style::default().fg(GOLD).bg(Color::Rgb(20, 12, 30)));
    f.render_widget(status, area);
}
