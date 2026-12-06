use std::fs;
use priority_queue::PriorityQueue;
#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
enum DIR {
    Up,Down,Left,Right
}
impl DIR {
    fn to_index(&self) -> usize {
        match self {
            DIR::Up => 0,
            DIR::Down => 1,
            DIR::Left => 2,
            DIR::Right => 3,
        }
    }
}
static ARROUND : [(i32, i32, DIR);4] = [(-1,0, DIR::Up), (1,0, DIR::Down), (0,-1, DIR::Left), (0,1, DIR::Right)];

fn get_neightboor(map : &Vec<Vec<char>>, u : (usize, usize)) -> Vec<(usize, usize, DIR)> {
    let mut neighboor: Vec<(usize, usize, DIR)> = Vec::with_capacity(4);
    let u_i = (u.0 as i32 , u.1 as i32);
    for n in ARROUND {
        let new0 = u_i.0 + n.0;
        let new1 = u_i.1 + n.1;
        if new0 >= 0 && new1 >= 0 && map[new0 as usize][new1 as usize] != '#' {
            neighboor.push(( (new0) as usize, (new1 )as usize , n.2) );
        }
    }
    neighboor
}
fn main() {
   //let input = fs::read_to_string("input").unwrap();
   let input = fs::read_to_string("exemple").unwrap();
   let mut map: Vec<Vec<char>> = Vec::new();
   let mut pos_s = (0,0);
   let mut pos_e = (0,0);
   for (i, line) in input.lines().enumerate() {
        map.push(line.chars().collect());
        if let Some(pos) = line.chars().position(|x| x == 'S') { pos_s = (i,pos); }
        if let Some(pos) = line.chars().position(|x| x == 'E') { pos_e = (i,pos); }
   }
   let score = dijsktra(&map, pos_s, pos_e);
   println!("{}", score);
}
fn dijsktra(map : &Vec<Vec<char>>, s : (usize, usize), e : (usize, usize)) -> usize {
    //let mut dist= vec![vec![u32::MAX;map[0].len()];map.len()];
    let mut dist= vec![vec![vec![u32::MAX as i64;4];map[0].len()];map.len()];
    let mut pq: PriorityQueue<(usize, usize, DIR), i64> = PriorityQueue::new();
    let mut parent = vec![vec![(usize::MAX,usize::MAX, DIR::Down);map[0].len()];map.len()];
    pq.push((s.0, s.1, DIR::Up), 0);
    pq.push((s.0, s.1, DIR::Down), 0);
    pq.push((s.0, s.1, DIR::Left), 0);
    pq.push((s.0, s.1, DIR::Right), 0);
    dist[s.0][s.1][DIR::Down.to_index()] = 0;
    dist[s.0][s.1][DIR::Up.to_index()] = 0;
    dist[s.0][s.1][DIR::Left.to_index()] = 0;
    dist[s.0][s.1][DIR::Right.to_index()] = 0;
    while let Some((u, _curr_dist)) = pq.pop() {
        for v in get_neightboor(map, (u.0,u.1)) {
            let edge_weight = dist[u.0][u.1][u.2.to_index()] + 1 + ((v.2 != u.2) as i64) * 999;
            if map[v.0][v.1] != '#' && dist[v.0][v.1][v.2.to_index()] > dist[u.0][u.1][u.2.to_index()] + edge_weight  {
                parent[v.0][v.1] = u;
                dist[v.0][v.1][v.2.to_index()] = dist[u.0][u.1][u.2.to_index()] + edge_weight;
                pq.push(v, -dist[v.0][v.1][v.2.to_index()]);
                println!("{:?} -> {:?}", u, v);
            }
        }
    }
    let mut current = parent[e.0][e.1];
    let mut score = 0;
    let mut i = 0;
    while !(current.0 == s.0 && current.1 == s.1) {
        let new_c = parent[current.0][current.1];
        if i > 0 && new_c.2 != current.2 {
            score += 1000;
        }
        else {
            score +=1;
        }
        current = new_c;
        i+=1;
    }
    return score;
}
