use std::cmp;
use rand::Rng;

const STATION: usize = 0;
const SHOPPING_MALL: usize = 1;
const AMUSEMENT_PARK: usize = 2;
const RADIO_TOWER: usize = 3;
const CORNFIELD: usize = 4;
const PASTURELAND: usize = 5;
const BAKERY: usize = 6;
const CAFE: usize = 7;
const CONVENIENCE_STORE: usize = 8;
const FOREST: usize = 9;
const STADIUM: usize = 10;
const TELEVISION_STATION: usize = 11;
const BUSINESS_CENTER: usize = 12;
const CHEESE_PLANT: usize = 13;
const FURNITURE_FACTORY: usize = 14;
const MINE: usize = 15;
const FAMILY_RESTAURANT: usize = 16;
const APPLE_ORCHARD: usize = 17;
const VEGETABLE_AND_FRUIT_MARKET: usize = 18;
const NOTHING: usize = 113;
const COST: [usize; 19] = [
    4, 10, 16, 22,
    1, 1, 1, 2, 2,
    3, 6, 7, 8, 5,
    3, 6, 3, 3, 2,
];

struct Player {
    coin: usize,
    cards: [usize; 19],
}

impl Player {
    fn new() -> Self {
        Self {
            coin: 3,
            cards: [0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        }
    }

    fn landmarks(&self) -> &[usize] {
        &self.cards[..4]
    }

    fn afford(&self, card_num: usize) -> bool {
        self.coin >= COST[card_num]
    }

    fn purchase(&mut self, card_num: usize) {
        if !self.afford(card_num) { panic!("The player does not have enough money to buy card {}", card_num); }
        if self.cards[card_num] > 0 {
            match card_num {
                STATION | SHOPPING_MALL | AMUSEMENT_PARK | RADIO_TOWER | STADIUM | TELEVISION_STATION | BUSINESS_CENTER
                => panic!("Players cannot build more than 1 institutions of type {}", card_num),
                _ => ()
            };
        }
        self.coin -= COST[card_num];
        self.cards[card_num] += 1;
    }

    fn imposition(&self, pips: usize) -> usize {
        match pips {
            3 => self.cards[CAFE] * (1 + self.cards[SHOPPING_MALL]),
            9 | 10 => self.cards[FAMILY_RESTAURANT] * (1 + self.cards[SHOPPING_MALL]),
            _ => 0
        }
    }

    fn gain(&self, pips: usize, oneself: bool) -> usize {
        match pips {
            1 => self.cards[CORNFIELD],
            2 => self.cards[PASTURELAND] + if oneself { self.cards[BAKERY] * (1 + self.cards[SHOPPING_MALL]) } else { 0 },
            3 => if oneself { self.cards[BAKERY] * (1 + self.cards[SHOPPING_MALL]) } else { 0 },
            4 => if oneself { self.cards[CONVENIENCE_STORE] * (3 + self.cards[SHOPPING_MALL]) } else { 0 },
            5 => self.cards[FOREST],
            7 => if oneself { self.cards[CHEESE_PLANT] * self.cards[PASTURELAND] * 3 } else { 0 },
            8 => if oneself { self.cards[FURNITURE_FACTORY] * (self.cards[FOREST] + self.cards[MINE]) * 3 } else { 0 },
            9 => self.cards[MINE] * 5,
            10 => self.cards[APPLE_ORCHARD] * 3,
            11 | 12 => if oneself { self.cards[VEGETABLE_AND_FRUIT_MARKET] * (self.cards[CORNFIELD] + self.cards[APPLE_ORCHARD]) * 2 } else { 0 },
            _ => 0
        }
    }

    fn complete(&self) -> bool {
        self.landmarks().iter().all(|&x| x > 0)
    }

    #[allow(dead_code)]
    fn expected_revenue_36() -> [usize; 13] {
        let expectation = [0; 13];
        expectation
    }

    fn println(&self) {
        println!("{}コイン", self.coin);
        println!(
            "駅:{}, ショッピングモール:{}, 遊園地:{}, 電波塔:{}",
            self.cards[STATION],
            self.cards[SHOPPING_MALL],
            self.cards[AMUSEMENT_PARK],
            self.cards[RADIO_TOWER],
        );
        if self.cards[CORNFIELD] > 0 { print!("麦畑:{}, ", self.cards[CORNFIELD]); }
        if self.cards[PASTURELAND] > 0 { print!("牧場:{}, ", self.cards[PASTURELAND]); }
        if self.cards[BAKERY] > 0 { print!("パン屋:{}, ", self.cards[BAKERY]); }
        if self.cards[CAFE] > 0 { print!("カフェ:{}, ", self.cards[CAFE]); }
        if self.cards[CONVENIENCE_STORE] > 0 { print!("コンビニ:{}, ", self.cards[CONVENIENCE_STORE]); }
        if self.cards[FOREST] > 0 { print!("森林:{}, ", self.cards[FOREST]); }
        if self.cards[BUSINESS_CENTER] > 0 { print!("ビジネスセンター:{}, ", self.cards[BUSINESS_CENTER]); }
        if self.cards[TELEVISION_STATION] > 0 { print!("テレビ局:{}, ", self.cards[TELEVISION_STATION]); }
        if self.cards[STADIUM] > 0 { print!("スタジアム:{}, ", self.cards[STADIUM]); }
        if self.cards[CHEESE_PLANT] > 0 { print!("チーズ工場:{}, ", self.cards[CHEESE_PLANT]); }
        if self.cards[FURNITURE_FACTORY] > 0 { print!("家具工場:{}, ", self.cards[FURNITURE_FACTORY]); }
        if self.cards[MINE] > 0 { print!("鉱山:{}, ", self.cards[MINE]); }
        if self.cards[FAMILY_RESTAURANT] > 0 { print!("ファミレス:{}, ", self.cards[FAMILY_RESTAURANT]); }
        if self.cards[APPLE_ORCHARD] > 0 { print!("リンゴ園:{}, ", self.cards[APPLE_ORCHARD]); }
        if self.cards[VEGETABLE_AND_FRUIT_MARKET] > 0 { print!("青果市場:{}, ", self.cards[VEGETABLE_AND_FRUIT_MARKET]); }
        println!("");
    }
}

pub struct Game {
    players: Vec<Player>,
    turn: usize,
    dice: (usize, usize),
    chance: usize,
}

impl Game {
    fn new(n: usize) -> Self {
        let mut players = Vec::new();
        for _ in 0..n { players.push(Player::new()); }
        Self {
            players,
            turn: 0,
            dice: (0, 0),
            chance: 1,
        }
    }

    fn current_player(&self) -> &Player {
        &self.players[self.turn]
    }

    fn roll(howmany: usize) -> (usize, usize) {
        (rand::thread_rng().gen_range(1..=6), if howmany == 2 { rand::thread_rng().gen_range(1..=6) } else { 0 })
    }

    fn cast(&mut self, dice: (usize, usize)) {
        self.dice = dice;
        self.chance -= 1;
    }

    fn transact(&mut self) {
        let pips = self.dice.0 + self.dice.1;
        for i in 1..self.players.len() {
            let p = (self.turn + i) % self.players.len();
            let charge = cmp::min(self.players[p].imposition(pips), self.current_player().coin);
            self.players[self.turn].coin -= charge;
            self.players[p].coin += charge + self.players[p].gain(pips, false);
        }
        self.players[self.turn].coin += self.current_player().gain(pips, true);
    }

    fn buy(&mut self, card_num: usize) {
        let once_more = self.current_player().cards[AMUSEMENT_PARK] > 0 && self.dice.0 == self.dice.1;
        if card_num != NOTHING { self.players[self.turn].purchase(card_num) }
        if !(once_more || self.over()) { self.turn = (self.turn + 1) % self.players.len() }
        self.chance = 1 + self.current_player().cards[RADIO_TOWER];
    }

    fn over(&self) -> bool {
        self.current_player().complete()
    }

    #[allow(dead_code)]
    fn println(&self) {
        println!("出目: {} + {} = {}", self.dice.0, self.dice.1, self.dice.0 + self.dice.1);
        for (i, player) in self.players.iter().enumerate() {
            if i == self.turn { println!("[Player {}] <- turn", i); }
            else { println!("[Player {}]", i); }
            player.println();
            println!("");
        }
    }
}

mod strategy;

struct Routine {
    name: String,
    roll_routine: fn (&Game) -> usize,
    revoke_routine: fn (&Game) -> bool,
    main_routine: fn (&Game) -> usize,
}

fn main() {
    const REPEAT: usize = 100000;
    let routines = [
        Routine {
            name: String::from("麦畑 + リンゴ園 + 青果市場"),
            roll_routine: strategy::vegetable_and_fruit_market_basic::roll_routine,
            revoke_routine: strategy::vegetable_and_fruit_market_basic::revoke_routine,
            main_routine: strategy::vegetable_and_fruit_market_basic::main_routine,
        },
        Routine {
            name: String::from("牧場 + チーズ工場"),
            roll_routine: strategy::cheese_plant_basic::roll_routine,
            revoke_routine: strategy::cheese_plant_basic::revoke_routine,
            main_routine: strategy::cheese_plant_basic::main_routine,
        },
        Routine {
            name: String::from("森林 + 鉱山 + 家具工場"),
            roll_routine: strategy::furniture_factory_basic::roll_routine,
            revoke_routine: strategy::furniture_factory_basic::revoke_routine,
            main_routine: strategy::furniture_factory_basic::main_routine,
        },
    ];
    let mut win_counts = vec![0; routines.len()];
    for _ in 0..REPEAT {
        let mut game = Game::new(routines.len());
        while !game.over() {
            let Routine { name: _, roll_routine, revoke_routine, main_routine } = routines[game.turn];
            while {
                let howmany = if game.current_player().cards[STATION] > 0 { roll_routine(&game) } else { 1 };
                game.cast(Game::roll(howmany));
                game.chance > 0 && revoke_routine(&game)
            } {}
            game.transact();
            game.buy(main_routine(&game));
            //game.println();
        }
        win_counts[game.turn] += 1;
        //break;
    }
    for (routine, win_count) in routines.iter().zip(win_counts.iter()) { println!("{}: {}", routine.name, win_count); }
}
