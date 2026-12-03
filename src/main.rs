use poker_bot::*;

// ——— Main ———————————————————————————————————————————————————————————————————————————————————————————————————————————

fn main() {
    let mut state = State::create_std(2);
    state.start();

    [
        Call,
        Call,

        // Call,
        // Call,

    ].into_iter().for_each(|action| state.turn(action));

    state.table();

    // let hand_strength = hand_strength(&state.players[0].hole_cards, &state.community_cards);
    // println!("Hand strength: {}", hand_strength.percent());

    cfr(&state);
}

