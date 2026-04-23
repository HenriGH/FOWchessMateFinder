use chessframe::board::Board;
use chessframe::bitboard::EMPTY;
use chessframe::chess_move::ChessMove;
use chessframe::square::Square;
use chessframe::color::{COLORS, Color};
use chessframe::piece::Piece;
use std::rc::{Rc, Weak};
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use serde_json::Value;
use indextree::{Arena, NodeId};

//type NodeRef = Rc<RefCell<Node>>;

#[derive(Hash, Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub visible: u64,

    // piece bitboards (masked by visibility)
    pub white: u64,
    pub black: u64,

    pub pawns: u64,
    pub knights: u64,
    pub bishops: u64,
    pub rooks: u64,
    pub queens: u64,
    pub kings: u64,
}

// #[derive(Debug)]
// struct Node {
//     // Your data
//     data: Vec<(Board, HashMap<Board, u16>)>,

//     // Tree structure
//     parent: Option<Weak<RefCell<Node>>>,
//     children: Vec<NodeRef>,
// }

// impl Node {
//     fn new(data: Vec<(Board, HashMap<Board, u16>)>) -> NodeRef {
//         Rc::new(RefCell::new(Node {
//             data,
//             parent: None,
//             children: Vec::new(),
//         }))
//     }
// }

// fn add_child(parent: &NodeRef, child: NodeRef) {
//     child.borrow_mut().parent = Some(Rc::downgrade(parent));
//     parent.borrow_mut().children.push(child);
// }

// fn detach(node: &NodeRef) {
//     if let Some(weak_parent) = &node.borrow().parent {
//         if let Some(parent) = weak_parent.upgrade() {
//             parent
//                 .borrow_mut()
//                 .children
//                 .retain(|c| !Rc::ptr_eq(c, node));
//         }
//     }

//     //node.borrow_mut().parent = None;
// }

// fn to_viz_json(node: &NodeRef) -> serde_json::Value {
//     let n = node.borrow();
//     serde_json::json!({
//         "label": "AND",   // alternate "AND"/"OR" by depth, or store it in Node
//         "data_summary": format!("{} boards", n.data.len()),
//         "children": n.children.iter().map(|c| to_viz_json(c)).collect::<Vec<_>>()
//     })
// }



fn main() {
    println!("Hello, world!");
    let fen = "3rpk2/3nq3/8/8/8/8/1N1B4/1KRRP3 w - - 0 1";
    let board = Board::from_fen(fen);

    // //test won
    // let fen2 = "8/8/8/8/8/8/8/3K4 w - - 0 1";
    // let board2 = Board::from_fen(fen2);
    // println!("won works: {}", won(&board2, Color::White));

    let res = groupingTreeSearch(board, Color::White);
    println!("res = {}", res);
}

fn groupingTreeSearch(initialPosition : Board, playerColor : Color) -> bool{
    let mut arena = Arena::new();
    let map : HashMap<Board, u16> = HashMap::new();
    let root = arena.new_node(vec![(initialPosition, map)]);
    
    //let root : NodeRef = Node::new(vec![(initialPosition, map)]);
    let mut queue = VecDeque::from(vec![root.clone()]);
    while let Some(node) = queue.pop_front(){
        println!("queue length: {}", queue.len());
        //let data = node.borrow().data.clone();
        let copy = arena.clone();
        let data = copy[node].get();
        let mut newlist : Vec<(Board, HashMap<Board, u16>)> = Vec::new();
        if(data[0].0.side_to_move == playerColor){
            let moves = data[0].0.generate_moves_vec(!EMPTY);
            for mv in &moves{
                let mut boardcount = 0;
                let mut skip = false;
                for (board, map) in data{
                    let newboard = board.make_move_new(*mv).unwrap();
                    if won(&newboard, playerColor) {
                        boardcount += 1;
                        if boardcount == data.len() {
                            if orNodeTrue(&node, &mut arena){
                                // then print it:
                                // println!("{}", to_viz_json(&root));
                                return true;
                            }
                        }
                    }else if lossOrDraw(&newboard, &map, playerColor){
                        skip = true;  //next move
                    }
                }
                for (board, map) in data{
                    let newboard = board.make_move_new(*mv).unwrap();
                    if skip {
                        break;
                    }
                    if won(&newboard, playerColor) {
                        continue;
                    }
                    
                    let mut newmap = map.clone();
                    *newmap.entry(newboard).or_insert(0) += 1;
                    newlist.push((newboard, newmap));
                }
            }
        }else{
            let mut boardxmovecount = 0;
            let mut skip = false;
            'outer: for (board, map) in data{
                let moves = board.generate_moves_vec(!EMPTY);
                for mv in &moves {
                    let newboard = board.make_move_new(*mv).unwrap();
                    if lossOrDraw(&newboard, &map, playerColor){
                        node.detach(&mut arena);
                        skip = true;
                        break 'outer;
                    }
                }
            }
            
            if !skip {
                
                for (board, map) in data{
                    let moves = board.generate_moves_vec(!EMPTY);
                    for mv in &moves {
                        let newboard = board.make_move_new(*mv).unwrap();
                        let mut newmap = map.clone();
                        *newmap.entry(newboard).or_insert(0) += 1;
                        newlist.push((newboard, newmap));
                    }
                }
            }
        }
        //grouping
        let mut groups : HashMap<Observation, Vec<(Board, HashMap<Board, u16>)>>  = HashMap::new();
        for (board, map) in newlist{
            groups.entry(observation(&board, board.side_to_move)).or_default().push((board.clone(), map));
        }
        for group in groups.values() {
            if !group.is_empty() {
                //let newnode : NodeRef = Node::new(group.clone());
                //add_child(&node, newnode.clone());
                let newnode = arena.new_node(group.clone());
                node.append(newnode, &mut arena);
                queue.push_back(newnode);
            }
        }
    }
    // then print it:
    //println!("{}", to_viz_json(&root));
    return false;
}

fn andNodeTrue(node : &indextree::NodeId, arena : &mut indextree::Arena<Vec<(Board, HashMap<Board, u16>)>>) -> bool {
    // let parent = {
    //     let node = noderef.borrow();
    //     node.parent.as_ref().and_then(|w| w.upgrade())
    // };

    // if let Some(p) = parent {
    //     return orNodeTrue(&p);
    // }

    // if let Some(weak_parent) = &noderef.borrow().parent {
    //     if let Some(parent) = weak_parent.upgrade() {
    //         return orNodeTrue(&parent);
    //     }   
    // }
    let parent = node.parent(arena);
    if parent.is_none(){
        return true;
    }
    return orNodeTrue(&parent.unwrap(), arena);
}

fn orNodeTrue(node : &indextree::NodeId, arena : &mut indextree::Arena<Vec<(Board, HashMap<Board, u16>)>>) -> bool {
    // let parent = {
    //     let node = noderef.borrow();
    //     node.parent.as_ref().and_then(|w| w.upgrade())
    // };

    // if let Some(p) = parent {
    //     if p.borrow().children.len() > 1 {
    //         detach(noderef);
    //         println!("backprop false!");
    //         return false;
    //     }
    //     return andNodeTrue(&p);
    // }

    // if let Some(weak_parent) = &noderef.borrow().parent {
    //     if let Some(parent) = weak_parent.upgrade() {
    //         if parent.borrow().children.len() > 1{
    //             detach(noderef);
    //             println!("backprop false!");
    //             return false;
    //         }
    //     }
    // }

    let parent = node.parent(arena);
    if parent.is_none() {
        return true;
    }
    if parent.unwrap().children(arena).count() > 1 {
        node.detach(arena);
        return false;
    }
    return andNodeTrue(node, arena);
}

fn won(board : &Board, playerColor : Color) -> bool {
    
    if (board.pieces(Piece::King).0 & board.occupancy(playerColor).0) == board.pieces(Piece::King).0 {
        return true;
    }
    return false;
}

fn lossOrDraw(board : &Board, map : &HashMap<Board, u16>, playerColor : Color) -> bool{
    let mut color;
    if playerColor == Color::White {
        color = Color::Black;
    }else{
        color = Color::White; 
    }
    if (board.pieces(Piece::King).0 & board.occupancy(color).0) == board.pieces(Piece::King).0 {
        println!("loss!");
        return true;
    }
    if let Some(x) = map.get(board) {
        if *x >= 2 {
            println!("draw!");
            return true;
        }
    }
    //50 move rule not implemented yet, doesnt matter because we do not get 50 deep

    return false
}



fn observation(board: &Board, color: Color) -> Observation {
    let mut visible: u64 = 0;

    // 1. Own pieces are always visible
    let own_pieces = match color {
        Color::White => board.occupancy(Color::White).0,
        Color::Black => board.occupancy(Color::Black).0,
    };

    visible |= own_pieces;

    // 2. Add all move destinations
    let moves = board.generate_moves_vec(!EMPTY); // adjust if needed

    for mv in moves {
        let sq = mv.to.to_int(); // should be 0..63
        visible |= 1u64 << sq;
    }

    // 3. Mask all piece bitboards with visibility
    Observation {
        visible,

        white: board.occupancy(Color::White).0 & visible,
        black: board.occupancy(Color::Black).0 & visible,

        pawns: board.pieces[0].0 & visible,
        knights: board.pieces[1].0 & visible,
        bishops: board.pieces[2].0 & visible,
        rooks: board.pieces[3].0 & visible,
        queens: board.pieces[4].0 & visible,
        kings: board.pieces[5].0 & visible,
    }
}
