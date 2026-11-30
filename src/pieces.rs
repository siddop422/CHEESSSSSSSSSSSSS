pub const KING: &str = r#"
<path class="svg-light-detail" d="M50 10 V24 M44 16 H56"/>
<path class="svg-light-body" d="M50 26 C44 26 42 32 45 37 L55 37 C58 32 56 26 50 26 Z"/>
<path class="svg-light-body" d="M27 42 C24 34 34 29 44 37 L44 54 L28 54 C24 49 24 45 27 42 Z"/>
<path class="svg-light-body" d="M73 42 C76 34 66 29 56 37 L56 54 L72 54 C76 49 76 45 73 42 Z"/>
<path class="svg-light-body" d="M36 42 C36 33 43 32 50 32 C57 32 64 33 64 42 L62 55 L38 55 Z"/>
<path class="svg-light-shade" d="M35 55 H65 L62 63 H38 Z"/>
<path class="svg-light-body" d="M37 63 L31 77 H69 L63 63 Z"/>
<rect class="svg-light-shade" x="26" y="77" width="48" height="6" rx="2"/>
<rect class="svg-light-body" x="21" y="83" width="58" height="7" rx="3"/>
<path class="svg-light-detail" d="M35 59 H65"/>
"#;

pub const QUEEN: &str = r#"
<path class="svg-light-body" d="M31 58 L22 30 L37 45 L39 24 L50 43 L61 24 L63 45 L78 30 L69 58 Z"/>
<circle class="svg-light-body" cx="21" cy="27" r="3.4"/>
<circle class="svg-light-body" cx="39" cy="21" r="3.6"/>
<circle class="svg-light-body" cx="50" cy="18" r="3.8"/>
<circle class="svg-light-body" cx="61" cy="21" r="3.6"/>
<circle class="svg-light-body" cx="79" cy="27" r="3.4"/>
<path class="svg-light-shade" d="M31 58 H69 L65 65 H35 Z"/>
<path class="svg-light-body" d="M35 65 L31 77 H69 L65 65 Z"/>
<rect class="svg-light-shade" x="26" y="77" width="48" height="6" rx="2"/>
<rect class="svg-light-body" x="21" y="83" width="58" height="7" rx="3"/>
<path class="svg-light-detail" d="M35 61 H65"/>
"#;

pub const ROOK: &str = r#"
<path class="svg-light-body" d="M29 22 H38 V29 H45 V22 H55 V29 H62 V22 H71 V36 L64 42 H36 L29 36 Z"/>
<path class="svg-light-body" d="M36 42 H64 L66 71 H34 Z"/>
<path class="svg-light-shade" d="M31 71 H69 L71 77 H29 Z"/>
<rect class="svg-light-shade" x="26" y="77" width="48" height="6" rx="2"/>
<rect class="svg-light-body" x="21" y="83" width="58" height="7" rx="3"/>
<path class="svg-light-detail" d="M30 36 H70 M36 42 H64"/>
"#;

pub const BISHOP: &str = r#"
<circle class="svg-light-body" cx="50" cy="18" r="4.5"/>
<path class="svg-light-body" d="M50 23 C36 30 33 46 39 58 H61 C67 46 64 30 50 23 Z"/>
<path class="svg-light-detail" d="M44 43 L56 31 M47 47 H53 M50 44 V50"/>
<path class="svg-light-shade" d="M36 58 H64 L62 64 H38 Z"/>
<path class="svg-light-body" d="M38 64 L32 77 H68 L62 64 Z"/>
<rect class="svg-light-shade" x="26" y="77" width="48" height="6" rx="2"/>
<rect class="svg-light-body" x="21" y="83" width="58" height="7" rx="3"/>
"#;

pub const KNIGHT: &str = r#"
<path class="svg-light-body" d="M33 77 L35 61 C36 52 44 46 47 41 C43 43 34 49 28 48 C24 47 22 43 24 39 L34 26 C37 22 40 20 43 19 L45 14 L51 19 C63 21 71 32 72 48 C72 58 68 68 68 77 Z"/>
<circle class="svg-light-accent" cx="38" cy="31" r="2.3"/>
<circle class="svg-light-accent" cx="28" cy="42" r="1.6"/>
<path class="svg-light-detail" d="M53 24 C61 28 66 38 66 51 C66 60 63 68 63 74"/>
<path class="svg-light-detail" d="M46 42 C51 40 55 36 56 32"/>
<rect class="svg-light-shade" x="26" y="77" width="48" height="6" rx="2"/>
<rect class="svg-light-body" x="21" y="83" width="58" height="7" rx="3"/>
"#;

pub const PAWN: &str = r#"
<circle class="svg-light-body" cx="50" cy="30" r="10.5"/>
<path class="svg-light-shade" d="M38 42 H62 C64 42 64 46 61 47 H39 C36 46 36 42 38 42 Z"/>
<path class="svg-light-body" d="M41 47 C40 57 36 67 32 77 H68 C64 67 60 57 59 47 Z"/>
<rect class="svg-light-shade" x="26" y="77" width="48" height="6" rx="2"/>
<rect class="svg-light-body" x="21" y="83" width="58" height="7" rx="3"/>
"#;

const STYLE: &str = r#"
.svg-light-body{fill:#fdfbf7;stroke:#1f242c;stroke-width:2.6;stroke-linecap:round;stroke-linejoin:round}
.svg-light-shade{fill:#ebe4d5;stroke:#1f242c;stroke-width:2.6;stroke-linecap:round;stroke-linejoin:round}
.svg-light-detail{fill:none;stroke:#1f242c;stroke-width:2.3;stroke-linecap:round;stroke-linejoin:round}
.svg-light-accent{fill:#1f242c;stroke:none}
.svg-dark-body{fill:#242933;stroke:#111419;stroke-width:2.6;stroke-linecap:round;stroke-linejoin:round}
.svg-dark-shade{fill:#161a21;stroke:#111419;stroke-width:2.6;stroke-linecap:round;stroke-linejoin:round}
.svg-dark-detail{fill:none;stroke:#e8e2d5;stroke-width:2.2;stroke-linecap:round;stroke-linejoin:round}
.svg-dark-accent{fill:#e8e2d5;stroke:none}
"#;

pub fn svg_for(piece: chess::Piece, color: chess::Color) -> String {
    let source = match piece {
        chess::Piece::King => KING,
        chess::Piece::Queen => QUEEN,
        chess::Piece::Rook => ROOK,
        chess::Piece::Bishop => BISHOP,
        chess::Piece::Knight => KNIGHT,
        chess::Piece::Pawn => PAWN,
    };
    let body = if color == chess::Color::White {
        source.to_owned()
    } else {
        source
            .replace("svg-light-body", "svg-dark-body")
            .replace("svg-light-shade", "svg-dark-shade")
            .replace("svg-light-detail", "svg-dark-detail")
            .replace("svg-light-accent", "svg-dark-accent")
    };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100" viewBox="0 0 100 100"><style>{}</style>{}</svg>"#,
        STYLE, body
    )
}

pub fn glyph(piece: chess::Piece, color: chess::Color) -> &'static str {
    match (color, piece) {
        (chess::Color::White, chess::Piece::King) => "♔",
        (chess::Color::White, chess::Piece::Queen) => "♕",
        (chess::Color::White, chess::Piece::Rook) => "♖",
        (chess::Color::White, chess::Piece::Bishop) => "♗",
        (chess::Color::White, chess::Piece::Knight) => "♘",
        (chess::Color::White, chess::Piece::Pawn) => "♙",
        (chess::Color::Black, chess::Piece::King) => "♚",
        (chess::Color::Black, chess::Piece::Queen) => "♛",
        (chess::Color::Black, chess::Piece::Rook) => "♜",
        (chess::Color::Black, chess::Piece::Bishop) => "♝",
        (chess::Color::Black, chess::Piece::Knight) => "♞",
        (chess::Color::Black, chess::Piece::Pawn) => "♟",
    }
}
