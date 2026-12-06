# Merged mining in the campaign

Auxiliary rewards come from hashing work, independently of accepted BTC blocks or BTC pool settlements. Each chain has its own saved attempt clock, nonce, proof hash and block counter. A find pays only that chain. Solo miners keep the reward; supporting pools distribute it in proportion to the player's active hashrate, minus the selected pool fee. Auxiliary payouts are proportional even when that pool's BTC offer is PPS/FPPS.

The table is keyed by pool name, not payout scheme. It represents documented payouts selected for this historical game, **not a complete live catalogue**. An omitted payout does not mean a pool secretly retains it or does not mine that chain.

| Pool in the campaign | Represented rewards, once each chain is available |
| --- | --- |
| Slush, BitMinter, AntPool | Namecoin |
| F2Pool | Namecoin, Elastos, Hathor, Fractal |
| ViaBTC (2024 chapter) | Namecoin, Syscoin, Elastos, Fractal |
| Other pools | No auxiliary payout modeled |

Sources:

- [F2Pool merged-mining and payout guide](https://f2pool.zendesk.com/hc/en-us/articles/4403287269773-App-merged-mining-guide).
- [ViaBTC's September 2024 FB launch announcement](https://support.viabtc.com/hc/en-us/articles/10777107707535-FB-Merged-Mining-Launched-for-BTC-30-Day-ZERO-Fee-Withdrawal-Benefits-Available), listing ELA, NMC, SYS and FB. This is the campaign-era offer, not a claim about its current catalogue.
- [AntPool's historical NMC payout documentation](https://antpool.gitbooks.io/help-center/content/en/chapter-3/07.html). Dedicated Fractal mining documentation alone does not establish distribution of FB from BTC merged mining.
- [Slush's October 2011 announcement](https://bitcointalk.org/index.php?topic=1976.msg578347) and [BitMinter's operator thread](https://bitcointalk.org/index.php?topic=27062.420).

Solo requires the **Pruned altcoin nodes** upgrade, unlocked after merged-mining research and Bitcoin height 150,000. Pools provide their own nodes. The upgrade bundles background validation, pruning and an automatic watchdog; it creates no additional failure alerts or manual repair tasks. Pruning still requires initial validation. Offering this managed bundle from 2011 is an explicit gameplay abstraction, not a claim about historical node implementations.

## Deliberate simulation limits

Normal auxiliary attempts calculate real SHA-256d over the previous auxiliary proof, chain identifier and nonce. Only hashes with two leading zero bits earn a reward. Attempt arrivals are scheduled at four times the desired find rate, so rejecting three quarters of hashes on average preserves the calibrated block rate and its variance without depending on the device's CPU speed. The saved nonce and proof hash continue after reopening the game. Existing successful-find clocks migrate once to attempt clocks, preserving balances and pending rewards.

These are small game headers, not real AuxPoW commitments or independently validated altcoin networks. Real AuxPoW solutions can meet more than one target at once; the game's separate per-chain attempts approximate their arrival statistics. A single auxiliary event never awards a basket of coins.

Work factors, BTC-equivalent reward values, price decay and approximate Bitcoin-height activation points are game calibration, not live profitability or difficulty data. The previous grouped minor-chain bonus is split into three named chains. Fractal's launch cadence had one merged-mined block per three blocks, not two.

Solo auxiliary rewards retain the game's existing simplified wait of 100 **Bitcoin** blocks. Actual maturity rules belong to each auxiliary chain. Pools advance available auxiliary payouts from their funds. Existing bags and immature balances are preserved; new per-chain counters start at zero on older saves because past finds cannot be reconstructed.

An explicit exception protects extreme legacy saves: above 10,000 expected finds for one chain in one work slice, counts use a normal approximation to Poisson instead of calculating every proof. Normal 100-BTC-block slices, including ordinary offline progress, stay below this threshold. This emergency aggregation does not fabricate stored proof hashes for the estimated finds.

The work update runs in the same time/fault slices as Bitcoin mining, including offline progress. It uses only active work assigned to Bitcoin; hardware on a BCH attack cannot earn these rewards. The same implementation serves Android and the web.
