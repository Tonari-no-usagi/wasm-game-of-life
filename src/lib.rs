mod utils;

use wasm_bindgen::prelude::*;

// メモリ割り当ての最適化（必須ではありませんがテンプレートに含まれる設定です）
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

// 細胞の状態（死んでいるか、生きているか）
#[wasm_bindgen]
#[repr(u8)] // 各セルを1バイトとしてメモリに保存する設定
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Dead = 0,
    Alive = 1,
}

// ライフゲーム全体の世界
#[wasm_bindgen]
pub struct Universe {
    width: u32,
    height: u32,
    cells: Vec<Cell>,
}

#[wasm_bindgen]
impl Universe {
    // コンストラクタ（新しい世界を作る）
    pub fn new() -> Universe {
        let width = 64;
        let height = 64;

        // すべてのセルを初期化
        // ここではテスト用に「2か7で割り切れる場所だけ生きている」というパターンにします
        let cells = (0..width * height)
            .map(|i| {
                if i % 2 == 0 || i % 7 == 0 {
                    Cell::Alive
                } else {
                    Cell::Dead
                }
            })
            .collect();

        Universe {
            width,
            height,
            cells,
        }
    }

    // 幅を取得する
    pub fn width(&self) -> u32 {
        self.width
    }

    // 高さを取得する
    pub fn height(&self) -> u32 {
        self.height
    }

    // セルのデータの場所（メモリの番地）を返す
    // ★これが重要！JSからRustのメモリを直接読み取るために使います
    pub fn cells(&self) -> *const Cell {
        self.cells.as_ptr()
    }


    // 指定された場所の配列インデックスを計算するヘルパー関数
    fn get_index(&self, row: u32, column: u32) -> usize {
        (row * self.width + column) as usize
    }

    // 周囲8マスの「生きているセル」の数を数える関数
    // （端っこは反対側とつながっている「ラップアラウンド」処理をしています）
    fn live_neighbor_count(&self, row: u32, column: u32) -> u8 {
        let mut count = 0;
        // 上下左右と斜めをチェック
        for delta_row in [self.height - 1, 0, 1].iter().cloned() {
            for delta_col in [self.width - 1, 0, 1].iter().cloned() {
                if delta_row == 0 && delta_col == 0 {
                    continue; // 自分自身は数えない
                }

                let neighbor_row = (row + delta_row) % self.height;
                let neighbor_col = (column + delta_col) % self.width;
                let idx = self.get_index(neighbor_row, neighbor_col);
                count += self.cells[idx] as u8;
            }
        }
        count
    }

    // ★メイン機能：時間を1コマ進める関数
    pub fn tick(&mut self) {
        let mut next = self.cells.clone();

        for row in 0..self.height {
            for col in 0..self.width {
                let idx = self.get_index(row, col);
                let cell = self.cells[idx];
                let live_neighbors = self.live_neighbor_count(row, col);

                let next_cell = match (cell, live_neighbors) {
                    // ルール1: 過疎（生きているセルで隣が2未満 → 死ぬ）
                    (Cell::Alive, x) if x < 2 => Cell::Dead,
                    // ルール2: 生存（生きているセルで隣が2か3 → そのまま）
                    (Cell::Alive, 2) | (Cell::Alive, 3) => Cell::Alive,
                    // ルール3: 過密（生きているセルで隣が3より多い → 死ぬ）
                    (Cell::Alive, x) if x > 3 => Cell::Dead,
                    // ルール4: 誕生（死んでいるセルで隣がちょうど3 → 生まれる）
                    (Cell::Dead, 3) => Cell::Alive,
                    // それ以外は変化なし
                    (otherwise, _) => otherwise,
                };

                next[idx] = next_cell;
            }
        }

        self.cells = next;
    }

    // 指定した行・列のセルの生死を反転させる
    pub fn toggle_cell(&mut self, row: u32, column: u32) {
        let idx = self.get_index(row, column);
        self.cells[idx] = match self.cells[idx] {
            Cell::Dead => Cell::Alive,
            Cell::Alive => Cell::Dead,
        };
    }
}