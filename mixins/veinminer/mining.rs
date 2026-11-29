fn mining(
    game: &mut crate::game::Game<'_>,
    pos: [i32; 3],
) -> core::ops::ControlFlow<Result<bool>> {
    // Extra blocks use the same player-mining method. Skip expansion while
    // the adapter is already running so Horizon's original body can proceed.
    if game.veinminer_is_active() {
        core::ops::ControlFlow::Continue(())
    } else {
        core::ops::ControlFlow::Break(game.veinminer_break_block(pos))
    }
}
