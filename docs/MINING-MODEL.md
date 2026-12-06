# SHA-256d mining at game scale

Automatic Bitcoin mining and the fork/attack network compute a real double SHA-256 for each candidate. A candidate becomes a block only when the first two bits of its digest are zero: a one-in-four target. A failed hash produces no block or reward. Headers are simplified game data bound to the miner, parent and nonce, not Bitcoin's 80-byte headers or mainnet proofs.

The game's displayed hashrate and difficulty still describe the simulated network. Let `lambda = hashrate / (difficulty * 2^32)` be the expected blocks per simulated second. The scheduler supplies candidate attempts at `4 * lambda`; on average a quarter pass the hash test. Attempt times are exponential, so accepting hashes this way preserves the Poisson block-arrival model, including its variance. Random scheduling assigns work, not successful blocks. A more expensive target would burn more CPU without improving those arrival statistics.

On Android, the WebAssembly interpreter calls the same SHA-256 implementation compiled natively, rather than interpreting its arithmetic instructions. Web builds link it directly. No second hash implementation or new dependency is needed.

The actual device's benchmark speed is never used as mining power. Faster clocks, propagation delays, retargets, pool shares, player shares and attack allocations keep their existing meanings. Offline Bitcoin progress runs the same hash checks as online progress. Save migration changes only the pending candidate clock, preserving the campaign and balances; future random outcomes can differ from the previous implementation.

The main core binds candidates to its parent block identifier and height. The fork network binds them to the actual parent hash and retains the winning hash and nonce. Neither network connects to Bitcoin or earns real cryptocurrency.

## Offline progress and interface rate

The playable builds restore saved progress without blocking on the entire absence. A shared Rust queue processes batches between frames and displays how much elapsed time has been simulated. Closing during processing saves both the updated state and the remaining time debt; reopening adds only the new absence, subject to the usual offline cap.

Settings offer 100–20,000 offline ticks (default 2,000). Each tick covers the remaining time divided by the remaining tick count. **Simulate faster** halves the remaining count, down to 32. The same elapsed time is processed with coarser updates; economic sampling can be less accurate and outcomes can differ. The block target is still checked with SHA-256d. The control does not multiply time or promise twice the wall-clock throughput.

The separate UI update interval ranges from 16 to 250 milliseconds (default 33). It controls how often Android and web paint and update the screen, not the purchased campaign clock. Input requests a fresh frame.

The distinction between offline tick count and interface update rate was checked against [Antimatter Dimensions' simulation](https://github.com/IvarK/AntimatterDimensionsSourceCode/blob/master/src/game.js) and [visual settings](https://github.com/IvarK/AntimatterDimensionsSourceCode/blob/master/src/components/tabs/options-visual/OptionsVisualTab.vue). The queue and interface here use Spam to Sats' existing Rust code and display list.

## Bounded shortcuts

- Auxiliary chains use the same easy hash test for ordinary work batches, with independent candidate clocks and payouts. Extreme batches retain an aggregate approximation; see [merged mining](MERGED-MINING.md).
- The early fast-block and block-interval workshops retain their existing shortcut for long absences: simulate the first minute, then extrapolate the remaining counts. Those extrapolated counters are not individually hashed blocks.
- Automatic offline Hashcash can aggregate stamp batches statistically. Small batches and interactive Hashcash use real SHA-1.

These exceptions keep huge counters and offline tutorials cheap. The game does not claim to execute every hash represented by its historical hashrates.
