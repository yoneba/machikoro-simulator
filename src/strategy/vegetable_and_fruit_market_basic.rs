use crate::{
    STATION, SHOPPING_MALL, AMUSEMENT_PARK, RADIO_TOWER,
    CORNFIELD, APPLE_ORCHARD, VEGETABLE_AND_FRUIT_MARKET, NOTHING,
};

pub fn roll_routine(game: &crate::Game) -> usize {
    let me = game.current_player();
    if me.cards[STATION] > 0 && me.cards[VEGETABLE_AND_FRUIT_MARKET] > 0 && (
        me.cards[VEGETABLE_AND_FRUIT_MARKET] >= 2 ||
        me.cards[APPLE_ORCHARD] >= 2 ||
        me.cards[APPLE_ORCHARD] == 1 && (me.coin >= 2 || me.cards[AMUSEMENT_PARK] > 0)
    ) { 2 }
    else { 1 }
}

pub fn revoke_routine(game: &crate::Game) -> bool {
    let howmany = roll_routine(game);
    let pips = game.dice.0 + game.dice.1;
    howmany == 1 && pips != 1 || howmany == 2 && pips < 10
}

pub fn main_routine(game: &crate::Game) -> usize {
    let me = game.current_player();
    if me.cards[RADIO_TOWER] < 1 && me.afford(RADIO_TOWER) {
        RADIO_TOWER
    }
    else if me.cards[CORNFIELD] < 4 && me.afford(CORNFIELD) {
        CORNFIELD
    }
    else if me.cards[APPLE_ORCHARD] < 1 && me.afford(APPLE_ORCHARD) {
        APPLE_ORCHARD
    }
    else if me.cards[STATION] < 1 && me.afford(STATION) {
        STATION
    }
    else if me.cards[VEGETABLE_AND_FRUIT_MARKET] < 1 && me.afford(VEGETABLE_AND_FRUIT_MARKET) {
        VEGETABLE_AND_FRUIT_MARKET
    }
    else if me.cards[AMUSEMENT_PARK] < 1 && me.afford(AMUSEMENT_PARK) {
        AMUSEMENT_PARK
    }
    else if me.cards[RADIO_TOWER] >= 1 && me.cards[SHOPPING_MALL] < 1 && me.afford(SHOPPING_MALL) {
        SHOPPING_MALL
    }
    else if me.cards[VEGETABLE_AND_FRUIT_MARKET] < 3 && me.afford(VEGETABLE_AND_FRUIT_MARKET) {
        VEGETABLE_AND_FRUIT_MARKET
    }
    else if me.cards[RADIO_TOWER] < 1 && me.cards[AMUSEMENT_PARK] < 1 && me.cards[VEGETABLE_AND_FRUIT_MARKET] < 4 && me.afford(VEGETABLE_AND_FRUIT_MARKET) {
        VEGETABLE_AND_FRUIT_MARKET
    }
    else if me.afford(APPLE_ORCHARD) {
        APPLE_ORCHARD
    }
    else {
        NOTHING
    }
}
