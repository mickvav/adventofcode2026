use pathfinding::prelude::dijkstra_all;
use std::collections::HashMap;

use std::fs;

#[derive(Debug)]
struct Distancemap {
    size: usize,
    distances: Vec<u64>,
}
impl Distancemap {
    // 0 == infinity or error
    fn distance(&self, a: usize, b: usize) -> u64 {
        return self.distances[self.idx(a, b)];
    }
    fn set_distance(&mut self, a: usize, b: usize, v: u64) {
        let i = self.idx(a, b);
        if i != 0 {
            self.distances[i] = v;
        }
    }
    fn idx(&self, a: usize, b: usize) -> usize {
        if a > self.size || b > self.size {
            return 0;
        };
        let mut lower = a;
        let mut bigger = b;
        if b < a {
            lower = b;
            bigger = a;
        };
        if lower == 0 {
            return bigger;
        };
        //   bigger
        //   0123
        //
        // 0 0123
        //l1  456
        // 2   78
        // 3    9
        //
        return (bigger + (lower) * self.size) - (lower + 1) * lower / 2;
    }

    fn new(size: usize) -> Self {
        Self {
            size: size,
            distances: vec![0; size * (size + 1) / 2],
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, Hash, PartialEq)]
struct Point {
    row: usize,
    col: usize,
}

impl Point {
    fn new(row: usize, col: usize) -> Self {
        Self { row: row, col: col }
    }

    fn neighbours(&self) -> Vec<Point> {
        let mut res = Vec::<Point>::with_capacity(4);
        if self.row > 0 {
            res.push(Point {
                row: self.row - 1,
                col: self.col,
            });
        };
        if self.col > 0 {
            res.push(Point {
                row: self.row,
                col: self.col - 1,
            });
        };
        res.push(Point {
            row: self.row + 1,
            col: self.col,
        });
        res.push(Point {
            row: self.row,
            col: self.col + 1,
        });
        return res;
    }
    fn add(&self, other: Point) -> Point {
        return Point {
            row: self.row + other.row,
            col: self.col + other.col,
        };
    }
    fn onedge(&self, size: usize) -> bool {
        return self.row == size - 1 || self.col == size - 1 || self.col == 0 || self.row == 0;
    }
}
#[derive(Debug, Clone)]
struct Distancehash {
    points: HashMap<Point, bool>,
    distances: HashMap<(Point, Point), u64>,
}
impl Distancehash {
    // 0 == infinity or error
    fn distance(&self, a: (usize, usize), b: (usize, usize)) -> u64 {
        self.distances
            .get(&(Point::new(a.0, a.1), Point::new(b.0, b.1)))
            .copied()
            .unwrap_or(0)
    }

    fn basis_distance(&self, corner: (usize, usize), a: (usize, usize), b: (usize, usize)) -> u64 {
        return self.distance(
            (a.0 - corner.0, a.1 - corner.1),
            (b.0 - corner.0, b.1 - corner.1),
        );
    }
    fn set_distance(&mut self, a: Point, b: Point, v: u64) {
        self.points.insert(a, true);
        self.points.insert(b, true);
        self.distances.insert((a, b), v);
        self.distances.insert((b, a), v);
    }
    fn new() -> Self {
        Self {
            distances: HashMap::new(),
            points: HashMap::new(),
        }
    }
    fn glue(&mut self, p: Point) {
        for pn in p.neighbours() {
            if let Some(_) = self.points.get(&pn) {
                self.distances.insert((pn, p), 1);
                self.distances.insert((p, pn), 1);
                self.points.insert(p, true);
            }
        }
    }
    fn append(&mut self, other: &Distancehash, corner: Point) {
        for ((p1, p2), dist) in &other.distances {
            let p1r = p1.add(corner);
            let p2r = p2.add(corner);
            self.distances.insert((p1r, p2r), *dist);
            self.points.insert(p1r, true);
            self.points.insert(p2r, true);
            self.glue(p1r);
            self.glue(p2r);
        }
    }

    fn nbr(&self) -> HashMap<Point, Vec<(Point, usize)>> {
        let mut res: HashMap<Point, Vec<(Point, usize)>> = HashMap::new();
        for ((p1, p2), d) in &self.distances {
            if let Some(rp1) = res.get_mut(&p1) {
                rp1.push((*p2, (*d).try_into().unwrap()));
            } else {
                res.insert(*p1, vec![(*p2, (*d).try_into().unwrap())]);
            }
        }
        return res;
    }
    fn dijkstra(
        &self,
        start: Point,
        nbr: &HashMap<Point, Vec<(Point, usize)>>,
        size: usize,
    ) -> Distancehash {
        //println!("== {:?} {:?}", start, size);
        let successors = |n: &Point| -> Vec<(Point, usize)> {
            nbr.get(n)
                .map(|neighbours| neighbours.iter().copied().collect())
                .unwrap_or_default()
        };
        let reachables = dijkstra_all(&start, successors);
        let mut res = Distancehash::new();
        for (p, d) in reachables {
            //println!("reachable: p={:?} d={:?}", p, d);
            res.set_distance(start, p, d.1.try_into().unwrap());
        }
        return res;
    }
    fn dijkstra_full(&self, size: usize) -> Distancehash {
        println!("DF! size: {:?}", size);
        let mut res0 = Distancehash::new();
        let mut res = Distancehash::new();
        let corner = Point { row: 0, col: 0 };
        let nbr = self.nbr();
        for (p, _) in &self.points {
            if p.onedge(size) {
                res0.append(&self.dijkstra(*p, &nbr, size), corner);
            };
        }
        for ((p1, p2), d) in res0.distances {
            if p1.onedge(size) && p2.onedge(size) {
                res.set_distance(p1, p2, d)
            } else {
                println!("Filtered: {:?}-{:?} {:?}", p1, p2, d);
            };
        }
        return res;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dhash() {
        let mut dmap = Distancehash::new();

        dmap.set_distance(Point { row: 0, col: 0 }, Point { row: 1, col: 1 }, 2);
        assert_eq!(dmap.distance((0, 0), (1, 1)), 2);
        assert_eq!(dmap.distance((1, 1), (0, 0)), 2);
        assert_eq!(dmap.distance((10, 0), (0, 0)), 0);
        let nbr = dmap.nbr();
        assert_eq!(
            nbr,
            HashMap::from([
                (
                    Point { row: 0, col: 0 },
                    vec![(Point { row: 1, col: 1 }, 2)]
                ),
                (
                    Point { row: 1, col: 1 },
                    vec![(Point { row: 0, col: 0 }, 2)]
                ),
            ])
        );
    }

    #[test]
    fn test_dijkstra_full() {
        let mut dmap = Distancehash::new();
        //   (0,0)20(0,1)
        //        2
        //          (1,1)200(1,2)
        dmap.set_distance(Point { row: 0, col: 0 }, Point { row: 1, col: 1 }, 2);
        dmap.set_distance(Point { row: 0, col: 0 }, Point { row: 0, col: 1 }, 20);
        dmap.set_distance(Point { row: 1, col: 2 }, Point { row: 1, col: 1 }, 200);
        println!("dmap: {:?}", dmap);
        let df = dmap.dijkstra_full(3);
        println!("df {:?}", df);
        assert_eq!(df.distance((0, 0), (1, 2)), 202);
    }

    #[test]
    fn test_append() {
        let mut dmap = Distancehash::new();
        //   (0,0)20(0,1)
        //        2
        //          (1,1)200(1,2)
        dmap.set_distance(Point { row: 0, col: 0 }, Point { row: 1, col: 1 }, 2);
        dmap.set_distance(Point { row: 0, col: 0 }, Point { row: 0, col: 1 }, 20);
        dmap.set_distance(Point { row: 1, col: 2 }, Point { row: 1, col: 1 }, 200);

        let mut dmap1 = Distancehash::new();
        //   (0,0)10(0,3)
        dmap1.set_distance(Point { row: 0, col: 0 }, Point { row: 0, col: 3 }, 10);
        dmap.append(&dmap1, Point { row: 1, col: 2 });
        assert_eq!(dmap.distance((1, 2), (1, 5)), 10);
    }

    #[test]
    fn test_dmap() {
        let mut dmap = Distancemap::new(3);

        dmap.set_distance(0, 1, 2);
        assert_eq!(dmap.distance(0, 1), 2);
        assert_eq!(dmap.distance(1, 0), 2);
        assert_eq!(dmap.distance(10, 0), 0);
        dmap.set_distance(2, 1, 3);
        assert_eq!(dmap.distance(2, 1), 3);
        assert_eq!(dmap.distance(1, 2), 3);
    }

    #[test]
    fn test_room_new() {
        let mut pos = 0_usize;
        let r = Room::new(
            &vec![
                "Room \"R\":".to_string(),
                "".to_string(),
                "929".to_string(),
                "asd".to_string(),
                "asd".to_string(),
                "".to_string(),
                "#.#".to_string(),
                "...".to_string(),
                "#.#".to_string(),
            ],
            &mut pos,
        );
        assert_eq!(r.size, 3);
        assert_eq!(pos, 11);
        assert_eq!(r.name, "R".to_string());
        assert_eq!(r.rawmap, "#.#...#.#".chars().collect::<Vec<_>>());
        assert_eq!(r.recmap, "929asdasd".chars().collect::<Vec<_>>());
        assert_eq!(r.raw_wall(0, 0), true);
        assert_eq!(r.raw_wall(1, 0), false);
        assert_eq!(r.dmap_size(0), 4);
        assert_eq!(r.dmap_size(2), 4 * 9);
        assert_eq!(r.raw_walk(0, 0), vec![0, 3, 3, 3]);
    }
}

struct Room {
    name: String,
    size: usize,
    rawmap: Vec<char>,
    recmap: Vec<char>,
    dmaps: Vec<Distancemap>,
}

impl Room {
    fn idx(&self, row: usize, column: usize) -> usize {
        return column + self.size * row;
    }

    fn nbr_idx(&self, idx: usize) -> Vec<usize> {
        let mut res = Vec::<usize>::with_capacity(4);
        if idx >= self.size {
            res.push(idx - self.size);
        };
        if idx <= self.size * (self.size - 1) {
            res.push(idx + self.size);
        };
        if idx % self.size > 0 {
            res.push(idx - 1);
        };
        if idx % self.size < self.size - 1 {
            res.push(idx + 1)
        };
        return res;
    }

    fn dmap_size(&self, rec_level: usize) -> usize {
        return 4 * (self.size.pow(rec_level.try_into().unwrap()));
    }

    fn dmap_edge_idxs(&self, rec_level: usize, edge: usize) -> (usize, usize) {
        let edgesize = self.size.pow(rec_level.try_into().unwrap());
        return (edge * edgesize, (edge + 1) * edgesize);
    }

    fn dmap_idx_to_coords(&self, rec_level: usize, idx: usize) -> (usize, usize) {
        // row, column
        let edgesize = self.size.pow(rec_level.try_into().unwrap());
        let edgenumber = idx / edgesize;
        let edgepos = idx % edgesize;
        let lastcolumn = edgesize * self.size - 1;
        //    >>>
        //v    3    v
        //v  0   2  v
        //v    1    v
        //    >>>
        if edgenumber == 0 {
            return (self.size / 2 + self.size * edgepos, 0);
        };
        if edgenumber == 1 {
            return (lastcolumn, self.size / 2 + self.size * edgepos);
        };
        if edgenumber == 2 {
            return (self.size / 2 + self.size * edgepos, lastcolumn);
        };
        if edgenumber == 3 {
            return (0, self.size / 2 + self.size * edgepos);
        };
        return (0, 0);
    }
    fn is_dmap_idx(&self, rec_level: usize, row: usize, column: usize) -> bool {
        let edgefullsize = self.size.pow((rec_level + 1).try_into().unwrap());
        /*        println!(
            "is_dmap_idx: {:?}, {:?}, {:?}, {:?}. {:?}",
            rec_level,
            edgefullsize,
            row % self.size,
            column,
            self.size / 2
        );*/
        if row > 0 && row < edgefullsize && column > 0 && column < edgefullsize - 1 {
            return false;
        }
        if row % self.size == self.size / 2 {
            //println!("return true!");
            return true;
        };
        if column % self.size == self.size / 2 {
            //println!("return true!");
            return true;
        };
        return false;
    }

    fn raw_wall(&self, row: usize, column: usize) -> bool {
        return self.rawmap[self.idx(row, column)] == '#';
    }

    fn rec_elem(&self, row: usize, column: usize) -> String {
        return self.recmap[self.idx(row, column)].to_string();
    }

    fn raw_walk(&self, rec_level: usize, idx: usize) -> Vec<u64> {
        if rec_level > 0 {
            return vec![];
        };
        let mut v: Vec<u64> = vec![0; self.size * self.size];
        let (r, c) = self.dmap_idx_to_coords(rec_level, idx);
        v[self.idx(r, c)] = 1;
        let mut wave = Vec::<usize>::with_capacity(1);
        let mut nextwave = Vec::<usize>::with_capacity(1);
        wave.push(self.idx(r, c));
        let mut cp = 1;
        while wave.len() > 0 {
            cp = cp + 1;
            for i in &wave {
                for j in self.nbr_idx(*i) {
                    if self.rawmap[j] != '#' && v[j] == 0 {
                        nextwave.push(j);
                        v[j] = cp;
                    };
                }
            }
            std::mem::swap(&mut wave, &mut nextwave);
            nextwave.clear();
        }
        let mut res = Vec::<u64>::with_capacity(self.dmap_size(rec_level));
        for i in 0..self.dmap_size(rec_level) {
            let (r, c) = self.dmap_idx_to_coords(rec_level, i);
            let ii = self.idx(r, c);
            if i == idx {
                res.push(0);
            } else {
                res.push(v[ii]);
            }
        }
        return res;
    }

    fn new(lines: &Vec<String>, pos: &mut usize) -> Self {
        let mut name = "_";
        // Room "x":
        if let Some((_, after_open)) = lines[*pos].split_once('"') {
            if let Some((inside, _)) = after_open.split_once('"') {
                println!("name: {:?}", inside);
                name = inside
            };
        };
        *pos = *pos + 2;
        // AAsd
        // asda
        // aaad
        // aaaa
        let size = lines[*pos].len();
        let mut recmap = Vec::<char>::with_capacity(size * size);
        for i in 0..size {
            //println!("R[{:?},{:?}]: {:?}", name, i, lines[*pos + i]);
            for j in 0..size {
                recmap.push(lines[*pos + i].chars().nth(j).expect("Ups"))
            }
        }
        *pos = *pos + size + 1;
        let mut rawmap = Vec::<char>::with_capacity(size * size);
        for i in 0..size {
            //println!("r[{:?},{:?}]: {:?}", name, i, lines[*pos + i]);
            for j in 0..size {
                rawmap.push(lines[*pos + i].chars().nth(j).expect("Ups"))
            }
        }
        *pos = *pos + size + 2;

        let dmaps = Vec::<Distancemap>::with_capacity(8);

        Self {
            name: name.to_string(),
            size: size,
            recmap: recmap,
            rawmap: rawmap,
            dmaps: dmaps,
        }
    }

    fn compute_dmaps(&mut self) {
        let mut dm = Distancemap::new(self.dmap_size(0));
        for i in 0..self.dmap_size(0) {
            let v = self.raw_walk(0, i);
            for j in 0..v.len() {
                dm.set_distance(i, j, v[j]);
            }
        }
        self.dmaps.push(dm);
    }
}

struct Rooms {
    r: HashMap<String, Room>,
    recwalk_mem: HashMap<(String, usize, usize), Distancehash>,
    hasroutes_mem: HashMap<(String, usize, usize), bool>,
    allroutes_mem: HashMap<(String, usize), Distancehash>,
    dmap_base: usize,
    base: usize,
}

impl Rooms {
    fn new(filename: &str) -> Self {
        let lines: Vec<String> = fs::read_to_string(filename)
            .expect("File read error")
            .lines()
            .map(str::to_string)
            .collect();

        let mut res = Rooms {
            r: HashMap::new(),
            recwalk_mem: HashMap::new(),
            hasroutes_mem: HashMap::new(),
            allroutes_mem: HashMap::new(),
            base: 0,
            dmap_base: 0,
        };
        let mut pos: usize = 0;

        while pos < lines.len() {
            let r = Room::new(&lines, &mut pos);
            let n = r.name.clone();
            res.dmap_base = r.dmap_size(0);
            res.base = r.size;
            res.r.insert(n, r);
        }
        return res;
    }

    fn dmap_size(&self, rec_level: usize) -> usize {
        return 4 * (self.base.pow(rec_level.try_into().unwrap()));
    }
    fn child_edge_size(&self, rec_level: usize) -> usize {
        return self.base.pow((rec_level).try_into().unwrap());
    }
    fn edge_size(&self, rec_level: usize) -> usize {
        return self.base.pow((rec_level + 1).try_into().unwrap());
    }

    fn rec_wall(&self, ltr: &String, rec_level: usize, row: usize, column: usize) -> bool {
        //      println!("rw: {:?}({:?})[{:?},{:?}]", ltr, rec_level, row, column);
        if let Some(room) = self.r.get(ltr) {
            if rec_level == 0 {
                let res = room.raw_wall(row, column);
                //                println!("res: {:?}", res);
                return res;
            };
            let mbase = self.base.pow(rec_level.try_into().unwrap());
            let rec_row = row / mbase;
            let rem_row = row % mbase;
            let rec_column = column / mbase;
            let rem_column = column % mbase;
            // println!("-- b: {:?}, rec_row: {:?}, rec_column: {:?}", mbase, rec_row, rec_column);
            let newltr = room.rec_elem(rec_row, rec_column);
            return self.rec_wall(&newltr, rec_level - 1, rem_row, rem_column);
        };
        return true;
    }

    fn rec_nbr_idx(&self, base: usize, row: usize, column: usize) -> Vec<(usize, usize)> {
        let mut res = Vec::<(usize, usize)>::with_capacity(4);
        if row > 0 {
            res.push((row - 1, column));
        };
        if column > 0 {
            res.push((row, column - 1));
        };
        if row < base - 1 {
            res.push((row + 1, column));
        };
        if column < base - 1 {
            res.push((row, column + 1));
        };
        //        println!("nbr[{:?}]: ({:?},{:?}) : {:?}", base, row, column, res);
        return res;
    }

    fn draw_waves(
        &self,
        room: &Room,
        rec_level: usize,
        base: usize,
        w1: &Vec<(usize, usize)>,
        w2: &Vec<(usize, usize)>,
        w3: &Vec<(usize, usize)>,
    ) {
        let mut screen = vec![vec!['.'; base]; base];
        for row in 0..base {
            for column in 0..base {
                if self.rec_wall(&room.name, rec_level, row, column) {
                    screen[row][column] = '#';
                };
            }
        }
        for (ri, ci) in w1 {
            screen[*ri][*ci] = '1';
        }
        for (ri, ci) in w2 {
            screen[*ri][*ci] = '2';
        }
        for (ri, ci) in w3 {
            screen[*ri][*ci] = '3';
        }
        for rowlist in screen {
            let line: String = rowlist.iter().collect();
            println!("{}", line);
        }
    }

    fn edge_idxs(&self, edgenumber: usize) -> Vec<(usize, usize)> {
        //    >>>
        //v    3    v
        //v  0   2  v
        //v    1    v
        //    >>>
        let mut res = Vec::<(usize, usize)>::with_capacity(self.base);
        if edgenumber == 0 {
            for i in 0..self.base {
                res.push((i, 0))
            }
        };
        if edgenumber == 1 {
            for i in 0..self.base {
                res.push((self.base - 1, i))
            }
        };
        if edgenumber == 2 {
            for i in 0..self.base {
                res.push((i, self.base - 1))
            }
        };
        if edgenumber == 3 {
            for i in 0..self.base {
                res.push((0, i))
            }
        };
        res
    }

    fn lr_route(&mut self, ltr: &String, rec_level: usize) -> u64 {
        let ar = self.all_routes(ltr, rec_level);
        let lastcol = self.edge_size(rec_level) - 1;
        let mut res = u64::MAX;
        for ((p1, p2), dist) in ar.distances {
            if p1.col == 0 && p2.col == lastcol {
                if dist < res {
                    res = dist;
                };
            };
        }
        return res;
    }
    fn all_routes(&mut self, ltr: &String, rec_level: usize) -> Distancehash {
        let key = (ltr.clone(), rec_level);
        if let Some(res0) = self.allroutes_mem.get(&key) {
            return res0.clone();
        };
        println!(
            "Computing all routes for letter {:?} at rec {:?}",
            ltr, rec_level
        );
        let res = self.all_routes_true(ltr, rec_level);
        println!(
            "Done      all routes for letter {:?} at rec {:?} -> {:?}",
            ltr,
            rec_level,
            res.distances.len()
        );
        self.allroutes_mem.insert(key, res.clone());
        res
    }

    fn all_routes_true(&mut self, ltr: &String, rec_level: usize) -> Distancehash {
        let mut res = Distancehash::new();
        if rec_level >= 1 {
            let mut ltrs = Vec::<(String, usize, usize)>::new();
            if let Some(room) = self.r.get(ltr) {
                for r in 0..self.base {
                    for c in 0..self.base {
                        let newltr = room.rec_elem(r, c);
                        ltrs.push((newltr, r, c));
                    }
                }
            }
            let mut dh = Distancehash::new();
            let cs = self.child_edge_size(rec_level);
            for newltr in ltrs {
                let corner = Point::new(newltr.1 * cs, newltr.2 * cs);
                let r1 = self.all_routes(&newltr.0, rec_level - 1);
                dh.append(&r1, corner);
            }
            return dh.dijkstra_full(self.edge_size(rec_level));
        };
        let mut all_idxs = Vec::<usize>::new();
        if let Some(room) = self.r.get_mut(ltr) {
            for edge in 0..4 {
                let idxs = room.dmap_edge_idxs(rec_level, edge);
                for idx in idxs.0..idxs.1 {
                    all_idxs.push(idx)
                }
            }
        }
        for idx in all_idxs {
            let dh = self.rec_walk(ltr, rec_level, idx);
            if !dh.distances.is_empty() {
                res.append(&dh, Point { row: 0, col: 0 });
            }
        }
        return res;
    }

    fn has_routes(&mut self, ltr: &String, rec_level: usize, edge: usize) -> bool {
        let key = (ltr.clone(), rec_level, edge);
        if let Some(res0) = self.hasroutes_mem.get(&key) {
            return res0.clone();
        };
        let res = self.has_routes_true(ltr, rec_level, edge);
        self.hasroutes_mem.insert(key, res.clone());
        res
    }

    fn has_routes_true(&mut self, ltr: &String, rec_level: usize, edge: usize) -> bool {
        if rec_level >= 2 {
            let mut res = false;
            let mut ltrs = Vec::<String>::new();
            if let Some(room) = self.r.get(ltr) {
                for (r, c) in self.edge_idxs(edge) {
                    let newltr = room.rec_elem(r, c);
                    ltrs.push(newltr);
                }
            }
            for newltr in ltrs {
                let r1 = self.has_routes(&newltr, rec_level - 1, edge);
                res = res || r1;
                if res {
                    return res;
                };
            }
            return res;
        };
        if let Some(room) = self.r.get(ltr) {
            let idxs = room.dmap_edge_idxs(rec_level, edge);
            for idx in idxs.0..idxs.1 {
                let dh = self.rec_walk(ltr, rec_level, idx);
                if !dh.distances.is_empty() {
                    return true;
                }
            }
        };
        return false;
    }
    fn rec_walk(&mut self, ltr: &String, rec_level: usize, idx: usize) -> Distancehash {
        let key = (ltr.clone(), rec_level, idx);
        if let Some(res0) = self.recwalk_mem.get(&key) {
            return res0.clone();
        };

        let res = self.rec_walk_true(ltr, rec_level, idx);
        self.recwalk_mem.insert(key, res.clone());
        res
    }

    fn rec_walk_true(&self, ltr: &String, rec_level: usize, idx: usize) -> Distancehash {
        let mut res = Distancehash::new();
        if let Some(room) = self.r.get(ltr) {
            let mut v: HashMap<(usize, usize), u64> = HashMap::new();
            let (r, c) = room.dmap_idx_to_coords(rec_level, idx);
            v.insert((r, c), 1);
            let mut previouswave: Vec<(usize, usize)> = Vec::with_capacity(1);
            let mut wave: Vec<(usize, usize)> = Vec::with_capacity(1);
            let mut nextwave: Vec<(usize, usize)> = Vec::with_capacity(1);
            wave.push((r, c));
            let mut cp = 1;
            let base = room.size.pow((1 + rec_level).try_into().unwrap());

            while wave.len() > 0 {
                cp = cp + 1;
                //println!("== {:?} : {:?}", cp, wave);
                for (ri, ci) in &wave {
                    for (rn, cn) in self.rec_nbr_idx(base, *ri, *ci) {
                        if !self.rec_wall(ltr, rec_level, rn, cn) && !v.contains_key(&(rn, cn)) {
                            nextwave.push((rn, cn));
                            v.insert((rn, cn), cp);
                        };
                    }
                }
                //                self.draw_waves(room, rec_level, base, &nextwave, &wave, &previouswave);
                if cp > 2 {
                    // cleanup
                    for (ri, ci) in &previouswave {
                        if !room.is_dmap_idx(rec_level, *ri, *ci) {
                            //println!("rm: ({:?},{:?})", *ri, *ci);
                            v.remove(&(*ri, *ci));
                        }
                    }
                };
                std::mem::swap(&mut wave, &mut nextwave);
                std::mem::swap(&mut nextwave, &mut previouswave);
                nextwave.clear();
            }
            //println!("v: {:?}", v);
            for ((ri, ci), dist) in v {
                if room.is_dmap_idx(rec_level, ri, ci) {
                    if ri == r && ci == c {
                        continue;
                    }

                    if dist > 1 {
                        res.set_distance(
                            Point { row: r, col: c },
                            Point { row: ri, col: ci },
                            dist - 1,
                        )
                    }
                }
            }
        };
        return res;
    }
}

fn main() {
    let mut r = Rooms::new("input.txt");
    for v in r.r.values_mut() {
        v.compute_dmaps();
        println!("{:?} : {:?}", v.name, v.dmaps[0]);
    }
    let g = r.rec_walk_true(&("T".to_string()), 1, 9);
    println!("g: {:?}", g);
    let g1 = r.rec_walk(&("T".to_string()), 1, 9);
    println!("g_1: {:?}", g1);
    let h1 = r.has_routes(&("T".to_string()), 8, 0);
    println!("h_1: {:?}", h1);
    let ar = r.lr_route(&("T".to_string()), 9);
    println!("ar: {:?}", ar);
    /*    let ar = r.lr_route(&("T".to_string()), 5);
    println!("ar: {:?}", ar);
    let ar = r.lr_route(&("T".to_string()), 6);
    println!("ar: {:?}", ar);*/
}
