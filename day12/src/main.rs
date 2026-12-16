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
        return (bigger + (lower)*self.size ) -(lower + 1) * lower / 2 ;
    }

    fn new(size: usize) -> Self {
        Self {
            size: size,
            distances: vec![0; size*(size+1)/2],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(r.raw_walk(0,0), vec![0,3,3,3]);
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

    fn dmap_idx_to_coords(&self, rec_level: usize, idx: usize) -> (usize, usize) {
        // row, column
        let edgesize = self.size.pow(rec_level.try_into().unwrap());
        let edgenumber = idx / edgesize;
        let edgepos = idx % edgesize;
        //    >>>
        //v    3    v
        //v  0   2  v
        //v    1    v
        //    >>>
        if edgenumber == 0 {
            return (self.size / 2 + self.size * edgepos, 0);
        };
        if edgenumber == 1 {
            return (self.size - 1, self.size / 2 + self.size * edgepos);
        };
        if edgenumber == 2 {
            return (self.size / 2 + self.size * edgepos, self.size - 1);
        };
        if edgenumber == 3 {
            return (0, self.size / 2 + self.size * edgepos);
        };
        return (0, 0);
    }

    fn raw_wall(&self, row: usize, column: usize) -> bool {
        return self.rawmap[self.idx(row, column)] == '#';
    }

    fn raw_walk(&self, rec_level: usize, idx: usize) -> Vec<u64> {
        if rec_level > 0 {
            return vec![];
        };
        let mut v: Vec::<u64> = vec![0; self.size * self.size];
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
            for j in 0..size {
               // println!("pos {:?} {:?} {:?}", *pos, i, lines[*pos + i]);

                recmap.push(lines[*pos + i].chars().nth(j).expect("Ups"))
            }
        }
        *pos = *pos + size + 1;
        let mut rawmap = Vec::<char>::with_capacity(size * size);
        for i in 0..size {
            println!("r[{:?},{:?}]: {:?}",name, i, lines[*pos + i]);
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

    fn compute_dmaps(&mut self ) {
        let mut dm = Distancemap::new(self.dmap_size(0));
        for i in 0..self.dmap_size(0) {
            let v = self.raw_walk(0,i);
            for j in 0..v.len() {
                dm.set_distance(i,j,v[j]);
            }
        }
        self.dmaps.push(dm);


    }
}


struct Rooms {
    r: HashMap<String,Room>,
    base: usize,
}

impl Rooms {
    fn new(filename: &str) -> Self {
        let lines: Vec<String> = fs::read_to_string(filename).expect("File read error").lines().map(str::to_string).collect();
        
        let mut res = Rooms { r:  HashMap::new(), base: 0 };
        let mut pos : usize = 0;

        while pos < lines.len() {
            let r = Room::new(&lines, &mut pos);
            let n = r.name.clone();
            res.base = r::dmap_size(0);
            res.r.insert(n, r);
        };
        return res;
    }
    
    fn rec_walk(&self, ltr: String, rec_level: usize, idx: usize) -> Vec<u64> {
        let base
    }

}

fn main() {
    let mut r = Rooms::new("input.txt");
    for v in r.r.values_mut() {
       v.compute_dmaps();
       println!("{:?} : {:?}", v.name, v.dmaps[0]);
    };

}
