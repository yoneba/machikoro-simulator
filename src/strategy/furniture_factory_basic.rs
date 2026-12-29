use crate::{
    STATION, SHOPPING_MALL, AMUSEMENT_PARK, RADIO_TOWER,
    PASTURELAND, CONVENIENCE_STORE, FOREST, FURNITURE_FACTORY, MINE, NOTHING,
};

pub fn roll_routine(game: &crate::Game) -> usize {
    let me = game.current_player();
    if me.cards[STATION] > 0 && (
        me.cards[MINE] >= 2 ||
        me.cards[MINE] == 1 && me.cards[PASTURELAND] == 0 && me.cards[CONVENIENCE_STORE] == 0 ||
        me.cards[FURNITURE_FACTORY] * (me.cards[FOREST] + me.cards[MINE] * 2) >= 2
    ) { 2 }
    else { 1 }
}

pub fn revoke_routine(game: &crate::Game) -> bool {
    let howmany = roll_routine(game);
    let pips = game.dice.0 + game.dice.1;
    howmany == 1 && game.current_player().gain(pips, true) == 0 ||
    howmany == 2 && game.current_player().gain(pips, true) < 3
}

pub fn main_routine(game: &crate::Game) -> usize {
    let me = game.current_player();
    if me.cards[RADIO_TOWER] < 1 && me.afford(RADIO_TOWER) {
        RADIO_TOWER
    }
    else if me.cards[MINE] < 1 {
        if me.afford(MINE) {
            MINE
        }
        else if me.cards[FOREST] < 1 && me.afford(FOREST) {
            FOREST
        }
        else if me.cards[PASTURELAND] < 1 && me.cards[CONVENIENCE_STORE] < 1 && me.cards[STATION] < 1 && me.cards[FOREST] < 2 && me.afford(FOREST) {
            FOREST
        }
        else if me.cards[STATION] < 1 && me.cards[FOREST] >= 2 && me.afford(STATION) {
            STATION
        }
        else if me.cards[STATION] > 0 && me.cards[FOREST] > 0 && me.afford(FURNITURE_FACTORY) {
            FURNITURE_FACTORY
        }
        else if me.cards[STATION] < 1 && me.cards[FOREST] < 2 {
            if game.players.len() <= 2 && me.afford(CONVENIENCE_STORE) {
                CONVENIENCE_STORE
            }
            else if me.afford(PASTURELAND) {
                PASTURELAND
            }
            else {
                NOTHING
            }
        }
        else {
            NOTHING
        }
    }
    else if me.cards[STATION] < 1 && me.afford(STATION) {
        STATION
    }
    else if me.cards[FURNITURE_FACTORY] < 1 && me.afford(FURNITURE_FACTORY) {
        FURNITURE_FACTORY
    }
    else if me.cards[AMUSEMENT_PARK] < 1 && me.afford(AMUSEMENT_PARK) {
        AMUSEMENT_PARK
    }
    else if me.cards[RADIO_TOWER] > 0 && me.cards[SHOPPING_MALL] < 1 && me.afford(SHOPPING_MALL) {
        SHOPPING_MALL
    }
    else if me.cards[FURNITURE_FACTORY] >= 2 && me.afford(MINE) {
        MINE
    }
    else if me.cards[FURNITURE_FACTORY] <= (me.cards[FOREST] + me.cards[MINE]) && me.afford(FURNITURE_FACTORY) {
        FURNITURE_FACTORY
    }
    else if me.afford(FOREST) {
        FOREST
    }
    else {
        NOTHING
    }
}
