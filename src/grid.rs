#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cell {
    Empty,
    Human,
    Zombie,
}

pub struct Playground {
    pub cells: Vec<Cell>,
    pub width: usize,
    pub height: usize,
}

impl Playground {
    pub fn new(width: usize, height: usize) -> Self {
        let initial_cells = vec![Cell::Empty; width * height];

        Playground {
            cells: initial_cells,
            width,
            height,
        }
    }

    pub fn index(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    pub fn get(&self, x: usize, y: usize) -> Cell {
        let idx = self.index(x, y);
        self.cells[idx]
    }

    pub fn set(&mut self, x: usize, y: usize, state: Cell) {
        let idx = self.index(x, y);
        self.cells[idx] = state;
    }

    pub fn empty_field(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width {
                self.set(x,y,Cell::Empty);
            }
        }
    }

    pub fn init(&mut self, probability: f32) {
        self.empty_field();
        for y in 0..self.height {
            for x in 0..self.width {
                let rand = macroquad::rand::gen_range(0.0, 1.0);
                if rand < probability {
                    self.set(x, y, Cell::Human);
                }
            }
        }

        let zombie_x = macroquad::rand::gen_range(0, self.width);
        let zombie_y = macroquad::rand::gen_range(0, self.height);
        self.set(zombie_x, zombie_y, Cell::Zombie);
    }

    pub fn step(&mut self) -> bool{
        let mut next = self.cells.clone();

        for x in 0..self.width {
            for y in 0..self.height {
                if self.get(x, y) == Cell::Zombie {
                    if x != 0 {
                        if self.get(x - 1, y) == Cell::Human {
                            let idx = self.index(x - 1, y);
                            next[idx] = Cell::Zombie;
                        }
                    }
                    if x != self.width - 1 {
                        if self.get(x + 1, y) == Cell::Human {
                            let idx = self.index(x + 1, y);
                            next[idx] = Cell::Zombie;
                        }
                    }
                    if y != 0 {
                        if self.get(x, y - 1) == Cell::Human {
                            let idx = self.index(x, y - 1);
                            next[idx] = Cell::Zombie;
                        }
                    }
                    if y != self.height - 1 {
                        if self.get(x, y + 1) == Cell::Human {
                            let idx = self.index(x, y + 1);
                            next[idx] = Cell::Zombie;
                        }
                    }
                }
            }
        }

        let changed = self.cells != next;                                                                                                                                                     
        self.cells = next;                                                                                                                                                                    
        changed    
    }

    pub fn check_percolation(&self) -> bool {
        let mut has_top = false;
        let mut has_bottom = false;
        for x in 0..self.width {
            if self.get(x, 0) == Cell::Zombie {
                has_top = true;
            }
            if self.get(x, self.height - 1) == Cell::Zombie {
                has_bottom = true;
            }
        }

        let mut has_left = false;
        let mut has_right = false;
        for y in 0..self.height {
            if self.get(0, y) == Cell::Zombie {
                has_left = true;
            }
            if self.get(self.width - 1, y) == Cell::Zombie {
                has_right = true;
            }
        }

        (has_top && has_bottom) || (has_left && has_right)
    }
}
