use crate::{
    STATION, SHOPPING_MALL, AMUSEMENT_PARK, RADIO_TOWER,
    BAKERY, CONVENIENCE_STORE, NOTHING,
};

#[allow(unused_variables)]
pub fn roll_routine(game: &crate::Game) -> usize {
    1
}

pub fn revoke_routine(game: &crate::Game) -> bool {
    let pips = game.dice.0 + game.dice.1;
    pips < 2 || pips > 4
}

pub fn main_routine(game: &crate::Game) -> usize {
    let me = game.current_player();
    if me.cards[RADIO_TOWER] < 1 && me.afford(RADIO_TOWER) {
        RADIO_TOWER
    }
    else if me.cards[SHOPPING_MALL] < 1 {
        if me.afford(SHOPPING_MALL) {
            SHOPPING_MALL
        }
        else if me.cards[CONVENIENCE_STORE] < 4 && me.afford(CONVENIENCE_STORE) {
            CONVENIENCE_STORE
        }
        else if me.afford(BAKERY) {
            BAKERY
        }
        else {
            NOTHING
        }
    }
    else {
        if me.cards[RADIO_TOWER] > 0 && me.cards[AMUSEMENT_PARK] < 1 && me.afford(AMUSEMENT_PARK) {
            AMUSEMENT_PARK
        }
        else if me.cards[RADIO_TOWER] > 0 && me.cards[STATION] < 1 && me.afford(STATION) {
            STATION
        }
        else if me.afford(BAKERY) {
            BAKERY
        }
        else {
            NOTHING
        }
    }
}
