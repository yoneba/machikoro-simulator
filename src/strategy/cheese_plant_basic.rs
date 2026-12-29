use crate::{
    STATION, SHOPPING_MALL, AMUSEMENT_PARK, RADIO_TOWER,
    PASTURELAND, CHEESE_PLANT, NOTHING,
};

pub fn roll_routine(game: &crate::Game) -> usize {
    let me = game.current_player();
    if me.cards[STATION] > 0 && me.cards[PASTURELAND] * me.cards[CHEESE_PLANT] >= 2 { 2 }
    else { 1 }
}

pub fn revoke_routine(game: &crate::Game) -> bool {
    let howmany = roll_routine(game);
    let pips = game.dice.0 + game.dice.1;
    howmany == 1 && pips != 2 || howmany == 2 && pips != 7
}

pub fn main_routine(game: &crate::Game) -> usize {
    let me = game.current_player();
    if me.cards[RADIO_TOWER] < 1 && me.afford(RADIO_TOWER) {
        RADIO_TOWER
    }
    else if me.cards[PASTURELAND] < 3 && me.afford(PASTURELAND) {
        PASTURELAND
    }
    else if me.cards[STATION] < 1 && me.afford(STATION) {
        STATION
    }
    else if me.cards[AMUSEMENT_PARK] < 1 && me.afford(AMUSEMENT_PARK) {
        AMUSEMENT_PARK
    }
    else if me.cards[RADIO_TOWER] > 0 && me.cards[SHOPPING_MALL] < 1 && me.afford(SHOPPING_MALL) {
        SHOPPING_MALL
    }
    else if me.cards[CHEESE_PLANT] < me.cards[PASTURELAND] && me.afford(CHEESE_PLANT) {
        CHEESE_PLANT
    }
    else if me.afford(PASTURELAND) {
        PASTURELAND
    }
    else {
        NOTHING
    }
}
