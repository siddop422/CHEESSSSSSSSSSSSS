#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod pieces;

use chess::{
    Board, BoardStatus, ChessMove, Color as ChessColor, File, MoveGen, Piece, Rank, Square,
};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::{
    cmp::Reverse,
    collections::HashMap,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const APP_NAME: &str = "CHEESSSSSSSSSSSSS";
const SEARCH_NODE_LIMIT: u64 = 65_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum GameMode {
    Computer,
    Local,
}

impl GameMode {
    fn label(self) -> &'static str {
        match self {
            Self::Computer => "Player vs computer",
            Self::Local => "Local 2-player",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Difficulty {
    Beginner,
    Easy,
    Club,
    Strong,
    Expert,
}

impl Difficulty {
    fn label(self) -> &'static str {
        match self {
            Self::Beginner => "Beginner",
            Self::Easy => "Easy",
            Self::Club => "Club",
            Self::Strong => "Strong",
            Self::Expert => "Expert",
        }
    }

    fn depth(self) -> u8 {
        match self {
            Self::Beginner => 0,
            Self::Easy => 1,
            Self::Club => 2,
            Self::Strong => 3,
            Self::Expert => 4,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BoardTheme {
    Classic,
    Forest,
    Slate,
}

impl BoardTheme {
    fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic ivory",
            Self::Forest => "Forest green",
            Self::Slate => "Slate blue",
        }
    }

    fn colors(self) -> (Color32, Color32, Color32) {
        match self {
            Self::Classic => (
                Color32::from_rgb(238, 232, 218),
                Color32::from_rgb(166, 133, 103),
                Color32::from_rgb(44, 76, 62),
            ),
            Self::Forest => (
                Color32::from_rgb(232, 237, 218),
                Color32::from_rgb(103, 135, 92),
                Color32::from_rgb(43, 82, 55),
            ),
            Self::Slate => (
                Color32::from_rgb(224, 231, 239),
                Color32::from_rgb(104, 127, 151),
                Color32::from_rgb(49, 74, 101),
            ),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TimeControl {
    Off,
    Five,
    Ten,
    Fifteen,
    Thirty,
}

impl TimeControl {
    fn label(self) -> &'static str {
        match self {
            Self::Off => "No clock",
            Self::Five => "5 minutes",
            Self::Ten => "10 minutes",
            Self::Fifteen => "15 minutes",
            Self::Thirty => "30 minutes",
        }
    }

    fn seconds(self) -> Option<f32> {
        match self {
            Self::Off => None,
            Self::Five => Some(300.0),
            Self::Ten => Some(600.0),
            Self::Fifteen => Some(900.0),
            Self::Thirty => Some(1800.0),
        }
    }
}

struct ChessApp {
    board: Board,
    positions: Vec<Board>,
    san_moves: Vec<String>,
    last_move: Option<ChessMove>,
    halfmove_clock: u16,
    halfmove_history: Vec<u16>,
    selected: Option<Square>,
    legal_targets: Vec<Square>,
    pending_promotion: Option<(Square, Square)>,
    textures: HashMap<(ChessColor, Piece), egui::TextureHandle>,
    mode: GameMode,
    difficulty: Difficulty,
    human_color: ChessColor,
    board_theme: BoardTheme,
    time_control: TimeControl,
    remaining: [f32; 2],
    last_tick: Instant,
    show_coordinates: bool,
    show_legal_moves: bool,
    flip_board: bool,
    dark_interface: bool,
    ai_busy: bool,
    ai_receiver: Option<Receiver<Option<ChessMove>>>,
    game_over: bool,
    status_message: String,
}

impl ChessApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut textures = HashMap::new();
        for color in [ChessColor::White, ChessColor::Black] {
            for piece in [
                Piece::King,
                Piece::Queen,
                Piece::Rook,
                Piece::Bishop,
                Piece::Knight,
                Piece::Pawn,
            ] {
                let svg = pieces::svg_for(piece, color);
                if let Some(texture) = rasterize_svg(&cc.egui_ctx, &svg, piece, color) {
                    textures.insert((color, piece), texture);
                }
            }
        }

        cc.egui_ctx.set_visuals(egui::Visuals::light());
        Self {
            board: Board::default(),
            positions: vec![Board::default()],
            san_moves: Vec::new(),
            last_move: None,
            halfmove_clock: 0,
            halfmove_history: vec![0],
            selected: None,
            legal_targets: Vec::new(),
            pending_promotion: None,
            textures,
            mode: GameMode::Computer,
            difficulty: Difficulty::Club,
            human_color: ChessColor::White,
            board_theme: BoardTheme::Classic,
            time_control: TimeControl::Off,
            remaining: [0.0, 0.0],
            last_tick: Instant::now(),
            show_coordinates: true,
            show_legal_moves: true,
            flip_board: false,
            dark_interface: false,
            ai_busy: false,
            ai_receiver: None,
            game_over: false,
            status_message: "Your move — select a piece to begin.".to_owned(),
        }
    }

    fn reset_game(&mut self) {
        self.board = Board::default();
        self.positions.clear();
        self.positions.push(self.board);
        self.san_moves.clear();
        self.last_move = None;
        self.halfmove_clock = 0;
        self.halfmove_history.clear();
        self.halfmove_history.push(0);
        self.selected = None;
        self.legal_targets.clear();
        self.pending_promotion = None;
        self.ai_receiver = None;
        self.ai_busy = false;
        self.game_over = false;
        let seconds = self.time_control.seconds().unwrap_or(0.0);
        self.remaining = [seconds, seconds];
        self.last_tick = Instant::now();
        self.refresh_status();
    }

    fn refresh_status(&mut self) {
        match self.board.status() {
            BoardStatus::Checkmate => {
                self.game_over = true;
                let winner = if self.board.side_to_move() == ChessColor::White {
                    "Black"
                } else {
                    "White"
                };
                self.status_message = format!("Checkmate — {} wins.", winner);
                return;
            }
            BoardStatus::Stalemate => {
                self.game_over = true;
                self.status_message = "Draw by stalemate.".to_owned();
                return;
            }
            BoardStatus::Ongoing => {}
        }

        let side = if self.board.side_to_move() == ChessColor::White {
            "White"
        } else {
            "Black"
        };
        let in_check = self.board.checkers().popcnt() > 0;
        let turn = if self.mode == GameMode::Computer {
            if self.board.side_to_move() == self.human_color {
                "Your move"
            } else {
                "Computer to move"
            }
        } else {
            "Choose a move"
        };
        if self.halfmove_clock >= 100 {
            self.game_over = true;
            self.status_message = "Draw by the 50-move rule.".to_owned();
            return;
        }
        let current_hash = self.board.get_hash();
        let repetitions = self.positions.iter().filter(|position| position.get_hash() == current_hash).count();
        if repetitions >= 3 {
            self.game_over = true;
            self.status_message = "Draw by threefold repetition.".to_owned();
            return;
        }
        self.status_message = if in_check {
            format!("{} to move — check!", side)
        } else {
            format!("{} — {}.", side, turn)
        };
    }

    fn apply_move(&mut self, mv: ChessMove) {
        if self.game_over {
            return;
        }
        let san = san_for(&self.board, mv);
        let moving_piece = self.board.piece_on(mv.get_source()).unwrap_or(Piece::Pawn);
        let is_capture = self.board.piece_on(mv.get_dest()).is_some()
            || (moving_piece == Piece::Pawn && mv.get_source().get_file() != mv.get_dest().get_file());
        self.halfmove_clock = if moving_piece == Piece::Pawn || is_capture {
            0
        } else {
            self.halfmove_clock.saturating_add(1)
        };
        self.halfmove_history.push(self.halfmove_clock);
        self.board = self.board.make_move_new(mv);
        self.san_moves.push(san);
        self.last_move = Some(mv);
        self.positions.push(self.board);
        self.selected = None;
        self.legal_targets.clear();
        self.pending_promotion = None;
        self.refresh_status();
    }

    fn undo_move(&mut self) {
        if self.san_moves.is_empty() {
            return;
        }
        let count = if self.mode == GameMode::Computer
            && self.board.side_to_move() == self.human_color
        {
            2
        } else {
            1
        };
        for _ in 0..count.min(self.san_moves.len()) {
            self.san_moves.pop();
            self.positions.pop();
            self.halfmove_history.pop();
        }
        self.halfmove_clock = *self.halfmove_history.last().unwrap_or(&0);
        self.board = *self.positions.last().unwrap_or(&Board::default());
        self.last_move = None;
        self.selected = None;
        self.legal_targets.clear();
        self.pending_promotion = None;
        self.game_over = false;
        self.ai_busy = false;
        self.ai_receiver = None;
        self.refresh_status();
    }

    fn choose_square(&mut self, square: Square) {
        if self.game_over || self.ai_busy || self.pending_promotion.is_some() {
            return;
        }
        if self.mode == GameMode::Computer && self.board.side_to_move() != self.human_color {
            return;
        }

        if let Some(from) = self.selected {
            let candidates: Vec<ChessMove> = MoveGen::new_legal(&self.board)
                .filter(|mv| mv.get_source() == from && mv.get_dest() == square)
                .collect();

            if !candidates.is_empty() {
                let promotion = candidates.iter().any(|mv| mv.get_promotion().is_some());
                if promotion {
                    self.pending_promotion = Some((from, square));
                } else {
                    self.apply_move(candidates[0]);
                }
                return;
            }
        }

        if self.board.color_on(square) == Some(self.board.side_to_move()) {
            self.selected = Some(square);
            self.legal_targets = MoveGen::new_legal(&self.board)
                .filter(|mv| mv.get_source() == square)
                .map(|mv| mv.get_dest())
                .collect();
        } else {
            self.selected = None;
            self.legal_targets.clear();
        }
    }

    fn start_ai(&mut self, ctx: &egui::Context) {
        if self.ai_busy
            || self.game_over
            || self.mode != GameMode::Computer
            || self.board.side_to_move() == self.human_color
        {
            return;
        }

        let board = self.board;
        let difficulty = self.difficulty;
        let repaint = ctx.clone();
        let (tx, rx) = mpsc::channel();
        self.ai_receiver = Some(rx);
        self.ai_busy = true;
        thread::spawn(move || {
            let result = choose_move(board, difficulty);
            let _ = tx.send(result);
            repaint.request_repaint();
        });
    }

    fn poll_ai(&mut self) {
        let result = match self.ai_receiver.as_ref() {
            Some(rx) => match rx.try_recv() {
                Ok(mv) => Some(Some(mv)),
                Err(TryRecvError::Disconnected) => Some(None),
                Err(TryRecvError::Empty) => None,
            },
            None => None,
        };

        if let Some(result) = result {
            self.ai_receiver = None;
            self.ai_busy = false;
            if let Some(mv) = result {
                self.apply_move(mv);
            }
        }
    }

    fn tick_clock(&mut self) {
        let elapsed = self.last_tick.elapsed().as_secs_f32();
        self.last_tick = Instant::now();
        if self.game_over || self.time_control == TimeControl::Off {
            return;
        }
        let index = if self.board.side_to_move() == ChessColor::White {
            0
        } else {
            1
        };
        self.remaining[index] = (self.remaining[index] - elapsed).max(0.0);
        if self.remaining[index] <= 0.0 {
            self.game_over = true;
            let winner = if index == 0 { "Black" } else { "White" };
            self.status_message = format!("Time expired — {} wins on time.", winner);
        }
    }

    fn pgn(&self) -> String {
        let result = match self.board.status() {
            BoardStatus::Checkmate => {
                if self.board.side_to_move() == ChessColor::White { "0-1" } else { "1-0" }
            }
            BoardStatus::Stalemate => "1/2-1/2",
            BoardStatus::Ongoing if self.remaining[0] <= 0.0 && self.time_control != TimeControl::Off => "0-1",
            BoardStatus::Ongoing if self.remaining[1] <= 0.0 && self.time_control != TimeControl::Off => "1-0",
            BoardStatus::Ongoing if self.game_over && self.status_message.starts_with("Draw") => "1/2-1/2",
            BoardStatus::Ongoing => "*",
        };
        let mut text = format!(
            "[Event \"CHEESSSSSSSSSSSSS Game\"]\n[Site \"Local\"]\n[White \"White\"]\n[Black \"Black\"]\n[Result \"{}\"]\n\n",
            result
        );
        for (index, pair) in self.san_moves.chunks(2).enumerate() {
            text.push_str(&format!("{}. {}", index + 1, pair[0]));
            if pair.len() > 1 {
                text.push_str(&format!(" {}", pair[1]));
            }
            text.push(' ');
        }
        text.push_str(result);
        text
    }

    fn draw_board(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter();
        let cell = rect.width() / 8.0;
        let (light, dark, _highlight) = self.board_theme.colors();
        painter.rect_filled(rect, 5.0, dark);

        for row in 0..8 {
            for col in 0..8 {
                let file = if self.flip_board { 7 - col } else { col };
                let rank = if self.flip_board { row } else { 7 - row };
                let square = Square::make_square(Rank::from_index(rank), File::from_index(file));
                let square_rect = Rect::from_min_max(
                    Pos2::new(rect.left() + col as f32 * cell, rect.top() + row as f32 * cell),
                    Pos2::new(rect.left() + (col + 1) as f32 * cell, rect.top() + (row + 1) as f32 * cell),
                );
                let is_light = (file + rank) % 2 == 1;
                let base = if is_light { light } else { dark };
                painter.rect_filled(square_rect, 0.0, base);

                if self.last_move.map(|mv| mv.get_source() == square || mv.get_dest() == square).unwrap_or(false) {
                    painter.rect_filled(square_rect, 0.0, Color32::from_rgba_unmultiplied(236, 198, 72, 72));
                }
                if self.selected == Some(square) {
                    painter.rect_filled(square_rect, 0.0, Color32::from_rgba_unmultiplied(246, 214, 86, 105));
                }

                if self.show_legal_moves && self.legal_targets.contains(&square) {
                    let center = square_rect.center();
                    if self.board.piece_on(square).is_some() {
                        painter.circle_stroke(
                            center,
                            cell * 0.43,
                            Stroke::new((cell * 0.075).max(2.0), Color32::from_rgba_unmultiplied(28, 42, 31, 190)),
                        );
                    } else {
                        painter.circle_filled(
                            center,
                            cell * 0.13,
                            Color32::from_rgba_unmultiplied(28, 42, 31, 115),
                        );
                    }
                }

                if let Some(piece) = self.board.piece_on(square) {
                    let color = self.board.color_on(square).unwrap_or(ChessColor::White);
                    let piece_rect = square_rect.shrink(cell * 0.055);
                    if let Some(texture) = self.textures.get(&(color, piece)) {
                        painter.image(
                            texture.id(),
                            piece_rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    } else {
                        let glyph = pieces::glyph(piece, color);
                        let tint = if color == ChessColor::White {
                            Color32::from_rgb(250, 249, 241)
                        } else {
                            Color32::from_rgb(30, 34, 42)
                        };
                        painter.text(
                            square_rect.center(),
                            Align2::CENTER_CENTER,
                            glyph,
                            FontId::proportional(cell * 0.77),
                            tint,
                        );
                    }
                }

                if self.show_coordinates && (row == 7 || col == 0) {
                    let coord_color = if is_light {
                        Color32::from_rgb(68, 78, 72)
                    } else {
                        Color32::from_rgb(244, 239, 226)
                    };
                    if row == 7 {
                        let file_char = (b'a' + file as u8) as char;
                        painter.text(
                            Pos2::new(square_rect.right() - 4.0, square_rect.bottom() - 3.0),
                            Align2::RIGHT_BOTTOM,
                            file_char.to_string(),
                            FontId::proportional((cell * 0.14).max(9.0)),
                            coord_color,
                        );
                    }
                    if col == 0 {
                        painter.text(
                            Pos2::new(square_rect.left() + 4.0, square_rect.top() + 3.0),
                            Align2::LEFT_TOP,
                            (rank + 1).to_string(),
                            FontId::proportional((cell * 0.14).max(9.0)),
                            coord_color,
                        );
                    }
                }
            }
        }
    }

    fn draw_sidebar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.heading("Game");
        ui.label(egui::RichText::new(&self.status_message).strong().color(Color32::from_rgb(44, 104, 75)));
        if self.ai_busy {
            ui.label("Computer is thinking…");
        }
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            let white_active = self.board.side_to_move() == ChessColor::White;
            let black_active = !white_active;
            let white_text = format!("White  {}", clock_text(self.remaining[0], self.time_control));
            let black_text = format!("Black  {}", clock_text(self.remaining[1], self.time_control));
            ui.colored_label(if white_active { Color32::from_rgb(46, 122, 80) } else { ui.visuals().text_color() }, white_text);
            ui.separator();
            ui.colored_label(if black_active { Color32::from_rgb(46, 122, 80) } else { ui.visuals().text_color() }, black_text);
        });

        ui.separator();
        ui.heading("Settings");

        let old_mode = self.mode;
        egui::ComboBox::from_label("Game mode")
            .selected_text(self.mode.label())
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.mode, GameMode::Computer, "Player vs computer");
                ui.selectable_value(&mut self.mode, GameMode::Local, "Local 2-player");
            });
        if old_mode != self.mode {
            if self.mode == GameMode::Local {
                self.human_color = ChessColor::White;
            }
            self.reset_game();
        }

        if self.mode == GameMode::Computer {
            egui::ComboBox::from_label("Difficulty")
                .selected_text(self.difficulty.label())
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.difficulty, Difficulty::Beginner, "Beginner");
                    ui.selectable_value(&mut self.difficulty, Difficulty::Easy, "Easy");
                    ui.selectable_value(&mut self.difficulty, Difficulty::Club, "Club");
                    ui.selectable_value(&mut self.difficulty, Difficulty::Strong, "Strong");
                    ui.selectable_value(&mut self.difficulty, Difficulty::Expert, "Expert");
                });

            let old_color = self.human_color;
            egui::ComboBox::from_label("Play as")
                .selected_text(if self.human_color == ChessColor::White { "White" } else { "Black" })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.human_color, ChessColor::White, "White");
                    ui.selectable_value(&mut self.human_color, ChessColor::Black, "Black");
                });
            if old_color != self.human_color {
                self.reset_game();
            }
        }

        let old_time = self.time_control;
        egui::ComboBox::from_label("Time control")
            .selected_text(self.time_control.label())
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.time_control, TimeControl::Off, "No clock");
                ui.selectable_value(&mut self.time_control, TimeControl::Five, "5 minutes");
                ui.selectable_value(&mut self.time_control, TimeControl::Ten, "10 minutes");
                ui.selectable_value(&mut self.time_control, TimeControl::Fifteen, "15 minutes");
                ui.selectable_value(&mut self.time_control, TimeControl::Thirty, "30 minutes");
            });
        if old_time != self.time_control {
            self.reset_game();
        }

        egui::ComboBox::from_label("Board style")
            .selected_text(self.board_theme.label())
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.board_theme, BoardTheme::Classic, "Classic ivory");
                ui.selectable_value(&mut self.board_theme, BoardTheme::Forest, "Forest green");
                ui.selectable_value(&mut self.board_theme, BoardTheme::Slate, "Slate blue");
            });

        ui.checkbox(&mut self.show_coordinates, "Show coordinates");
        ui.checkbox(&mut self.show_legal_moves, "Show legal move hints");
        ui.checkbox(&mut self.dark_interface, "Dark interface");
        if self.dark_interface {
            ctx.set_visuals(egui::Visuals::dark());
        } else {
            ctx.set_visuals(egui::Visuals::light());
        }

        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("New game").clicked() {
                self.reset_game();
            }
            if ui.button("Undo").clicked() {
                self.undo_move();
            }
        });
        ui.horizontal(|ui| {
            if ui.button("Flip board").clicked() {
                self.flip_board = !self.flip_board;
            }
            if ui.button("Copy PGN").clicked() {
                ctx.copy_text(self.pgn());
            }
        });

        ui.separator();
        ui.heading("Move history");
        egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
            if self.san_moves.is_empty() {
                ui.weak("Moves will appear here.");
            } else {
                for (index, pair) in self.san_moves.chunks(2).enumerate() {
                    let black = pair.get(1).map(String::as_str).unwrap_or("");
                    ui.label(format!("{:>2}. {:<9} {}", index + 1, pair[0], black));
                }
            }
        });
        ui.add_space(5.0);
        ui.weak("Artwork: custom Staunton SVG pieces supplied for this game.");
    }

    fn show_promotion(&mut self, ctx: &egui::Context) {
        let Some((from, to)) = self.pending_promotion else {
            return;
        };
        egui::Window::new("Promote pawn")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label("Choose the piece for your pawn:");
                ui.horizontal(|ui| {
                    for (piece, label) in [
                        (Piece::Queen, "Queen"),
                        (Piece::Rook, "Rook"),
                        (Piece::Bishop, "Bishop"),
                        (Piece::Knight, "Knight"),
                    ] {
                        if ui.button(label).clicked() {
                            self.apply_move(ChessMove::new(from, to, Some(piece)));
                        }
                    }
                });
            });
    }
}

impl eframe::App for ChessApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tick_clock();
        self.poll_ai();

        let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let new_game = ctx.input(|i| i.key_pressed(egui::Key::N));
        let undo = ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Z));
        let flip = ctx.input(|i| i.key_pressed(egui::Key::F));
        if escape {
            self.selected = None;
            self.legal_targets.clear();
        }
        if new_game {
            self.reset_game();
        }
        if undo {
            self.undo_move();
        }
        if flip {
            self.flip_board = !self.flip_board;
        }

        if self.mode == GameMode::Computer && !self.game_over && !self.ai_busy
            && self.board.side_to_move() != self.human_color
        {
            self.start_ai(ctx);
        }

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new(APP_NAME).strong().size(23.0));
                ui.separator();
                ui.label("Chess • Rust edition");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("SIDD").small().strong().color(Color32::from_rgb(54, 112, 78)));
                });
            });
        });

        egui::SidePanel::right("settings_panel")
            .resizable(true)
            .default_width(292.0)
            .min_width(250.0)
            .show(ctx, |ui| self.draw_sidebar(ui, ctx));

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                let headline = if self.ai_busy {
                    "COMPUTER THINKING"
                } else if self.game_over {
                    "GAME FINISHED"
                } else if self.mode == GameMode::Computer && self.board.side_to_move() == self.human_color {
                    "YOUR TURN"
                } else if self.mode == GameMode::Computer {
                    "COMPUTER TURN"
                } else {
                    "LOCAL MATCH"
                };
                ui.label(egui::RichText::new(headline).strong().size(12.0).color(Color32::from_rgb(74, 111, 87)));
                ui.add_space(7.0);

                let available = ui.available_size();
                let board_size = available.x.min(available.y).min(720.0).max(260.0);
                let (board_rect, response) = ui.allocate_exact_size(Vec2::splat(board_size), Sense::click());
                self.draw_board(ui, board_rect);

                if response.clicked() {
                    if let Some(pointer) = response.interact_pointer_pos() {
                        if board_rect.contains(pointer) {
                            let cell = board_rect.width() / 8.0;
                            let col = ((pointer.x - board_rect.left()) / cell).floor() as usize;
                            let row = ((pointer.y - board_rect.top()) / cell).floor() as usize;
                            if row < 8 && col < 8 {
                                let file = if self.flip_board { 7 - col } else { col };
                                let rank = if self.flip_board { row } else { 7 - row };
                                self.choose_square(Square::make_square(
                                    Rank::from_index(rank),
                                    File::from_index(file),
                                ));
                            }
                        }
                    }
                }
                ui.add_space(8.0);
                ui.label(egui::RichText::new("Click a piece, then click a highlighted destination.").small().color(ui.visuals().weak_text_color()));
            });
        });

        self.show_promotion(ctx);
        if self.ai_busy || self.time_control != TimeControl::Off {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
}

fn rasterize_svg(
    ctx: &egui::Context,
    svg: &str,
    piece: Piece,
    color: ChessColor,
) -> Option<egui::TextureHandle> {
    let options = usvg::Options::default();
    let tree = usvg::Tree::from_data(svg.as_bytes(), &options).ok()?;
    let size = tree.size().to_int_size();
    let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height())?;
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [size.width() as usize, size.height() as usize],
        pixmap.data(),
    );
    let name = format!("{:?}-{:?}", color, piece);
    Some(ctx.load_texture(name, image, egui::TextureOptions::LINEAR))
}

fn piece_value(piece: Piece) -> i32 {
    match piece {
        Piece::Pawn => 100,
        Piece::Knight => 320,
        Piece::Bishop => 335,
        Piece::Rook => 500,
        Piece::Queen => 900,
        Piece::King => 20_000,
    }
}

fn evaluate(board: &Board) -> i32 {
    let mut white_score = 0;
    for rank in 0..8 {
        for file in 0..8 {
            let square = Square::make_square(Rank::from_index(rank), File::from_index(file));
            let Some(piece) = board.piece_on(square) else {
                continue;
            };
            let color = board.color_on(square).unwrap_or(ChessColor::White);
            let sign = if color == ChessColor::White { 1 } else { -1 };
            let center = 7 - ((file as i32 * 2 - 7).abs() + (rank as i32 * 2 - 7).abs()) / 2;
            let advance = if color == ChessColor::White { rank as i32 } else { 7 - rank as i32 };
            let positional = match piece {
                Piece::Pawn => advance * 7 + center * 2,
                Piece::Knight => center * 7,
                Piece::Bishop => center * 4,
                Piece::Rook => if advance == 6 { 18 } else { 0 },
                Piece::Queen => center * 2,
                Piece::King => 0,
            };
            white_score += sign * (piece_value(piece) + positional);
        }
    }
    if board.side_to_move() == ChessColor::White { white_score } else { -white_score }
}

fn move_order(board: &Board, mv: ChessMove) -> i32 {
    let mut score = 0;
    if let Some(captured) = board.piece_on(mv.get_dest()) {
        score += 10 * piece_value(captured) - piece_value(board.piece_on(mv.get_source()).unwrap_or(Piece::Pawn));
    }
    if let Some(promotion) = mv.get_promotion() {
        score += piece_value(promotion);
    }
    score
}

fn negamax(
    board: Board,
    depth: u8,
    mut alpha: i32,
    beta: i32,
    ply: i32,
    nodes: &mut u64,
) -> i32 {
    *nodes += 1;
    if *nodes >= SEARCH_NODE_LIMIT {
        return evaluate(&board);
    }
    match board.status() {
        BoardStatus::Checkmate => return -100_000 + ply,
        BoardStatus::Stalemate => return 0,
        BoardStatus::Ongoing => {}
    }
    if depth == 0 {
        return evaluate(&board);
    }

    let mut moves: Vec<ChessMove> = MoveGen::new_legal(&board).collect();
    moves.sort_by_key(|mv| Reverse(move_order(&board, *mv)));
    let mut best = -110_000;
    for mv in moves {
        if *nodes >= SEARCH_NODE_LIMIT {
            break;
        }
        let next = board.make_move_new(mv);
        let score = -negamax(next, depth - 1, -beta, -alpha, ply + 1, nodes);
        best = best.max(score);
        alpha = alpha.max(score);
        if alpha >= beta {
            break;
        }
    }
    best
}

fn choose_move(board: Board, difficulty: Difficulty) -> Option<ChessMove> {
    let mut moves: Vec<ChessMove> = MoveGen::new_legal(&board).collect();
    if moves.is_empty() {
        return None;
    }
    if difficulty == Difficulty::Beginner {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().subsec_nanos() as usize;
        return Some(moves[seed % moves.len()]);
    }

    moves.sort_by_key(|mv| Reverse(move_order(&board, *mv)));
    let depth = difficulty.depth().saturating_sub(1);
    let mut nodes = 0;
    let mut best_move = moves[0];
    let mut best_score = -110_000;
    for mv in moves {
        if nodes >= SEARCH_NODE_LIMIT {
            break;
        }
        let score = -negamax(board.make_move_new(mv), depth, -110_000, 110_000, 1, &mut nodes);
        if score > best_score {
            best_score = score;
            best_move = mv;
        }
    }
    Some(best_move)
}

fn san_for(board: &Board, mv: ChessMove) -> String {
    let piece = board.piece_on(mv.get_source()).unwrap_or(Piece::Pawn);
    let from = mv.get_source();
    let to = mv.get_dest();

    if piece == Piece::King && from.get_file().to_index().abs_diff(to.get_file().to_index()) == 2 {
        return if to.get_file().to_index() > from.get_file().to_index() {
            "O-O".to_owned()
        } else {
            "O-O-O".to_owned()
        };
    }

    let mut san = String::new();
    if piece != Piece::Pawn {
        san.push(piece_letter(piece));
        let competitors: Vec<ChessMove> = MoveGen::new_legal(board)
            .filter(|other| {
                other.get_dest() == to
                    && other.get_source() != from
                    && board.piece_on(other.get_source()) == Some(piece)
            })
            .collect();
        if !competitors.is_empty() {
            let same_file = competitors.iter().any(|other| other.get_source().get_file() == from.get_file());
            let same_rank = competitors.iter().any(|other| other.get_source().get_rank() == from.get_rank());
            if !same_file {
                san.push((b'a' + from.get_file().to_index() as u8) as char);
            } else if !same_rank {
                san.push(char::from_digit((from.get_rank().to_index() + 1) as u32, 10).unwrap_or('1'));
            } else {
                san.push((b'a' + from.get_file().to_index() as u8) as char);
                san.push(char::from_digit((from.get_rank().to_index() + 1) as u32, 10).unwrap_or('1'));
            }
        }
    }

    let capture = board.piece_on(to).is_some()
        || (piece == Piece::Pawn && from.get_file() != to.get_file());
    if capture {
        if piece == Piece::Pawn {
            san.push((b'a' + from.get_file().to_index() as u8) as char);
        }
        san.push('x');
    }
    san.push_str(&to.to_string());

    if let Some(promotion) = mv.get_promotion() {
        san.push('=');
        san.push(piece_letter(promotion));
    }

    let next = board.make_move_new(mv);
    if next.status() == BoardStatus::Checkmate {
        san.push('#');
    } else if next.checkers().popcnt() > 0 {
        san.push('+');
    }
    san
}

fn piece_letter(piece: Piece) -> char {
    match piece {
        Piece::King => 'K',
        Piece::Queen => 'Q',
        Piece::Rook => 'R',
        Piece::Bishop => 'B',
        Piece::Knight => 'N',
        Piece::Pawn => ' ',
    }
}

fn clock_text(seconds: f32, control: TimeControl) -> String {
    if control == TimeControl::Off {
        return "—".to_owned();
    }
    let total = seconds.max(0.0).ceil() as u32;
    format!("{:02}:{:02}", total / 60, total % 60)
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1160.0, 790.0])
            .with_min_inner_size([900.0, 650.0])
            .with_title(APP_NAME),
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(ChessApp::new(cc)))),
    )
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_position_has_twenty_legal_moves() {
        assert_eq!(MoveGen::new_legal(&Board::default()).count(), 20);
    }

    #[test]
    fn e4_is_formatted_as_san_and_changes_turn() {
        let board = Board::default();
        let mv = ChessMove::new(Square::E2, Square::E4, None);
        assert!(board.legal(mv));
        assert_eq!(san_for(&board, mv), "e4");
        assert_eq!(board.make_move_new(mv).side_to_move(), ChessColor::Black);
    }

    #[test]
    fn engine_returns_a_legal_move() {
        let board = Board::default();
        let mv = choose_move(board, Difficulty::Easy).expect("initial position has legal moves");
        assert!(board.legal(mv));
    }
}
