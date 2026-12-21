//! Campaign data: eras, goals, hardware, research, clock speeds, achievements.
//!
//! Everything a player is asked to do is written here with a short "why" so the
//! interface can always explain the purpose of the current goal.

#[derive(Clone, Copy)]
pub struct L {
    pub es: &'static str,
    pub en: &'static str,
}
impl L {
    pub fn get(&self, en: bool) -> &'static str {
        if en {
            self.en
        } else {
            self.es
        }
    }
}
/// Bitcoin address for donations to the author. Empty: the game shows no
/// donation entry at all. Only the browser build has it: store builds
/// (Android, iOS) enable `no_donations`.
#[cfg(not(feature = "no_donations"))]
pub const DONATION_BTC: &str = "bc1q5gtv4zkzrd9t3hk5nnfx6v773km4a3v56s8dhv";
#[cfg(feature = "no_donations")]
pub const DONATION_BTC: &str = "";

#[cfg(not(any(feature = "only_es", feature = "only_en")))]
macro_rules! l {
    ($es:expr, $en:expr) => {
        L { es: $es, en: $en }
    };
}
#[cfg(feature = "only_es")]
macro_rules! l {
    ($es:expr, $en:expr) => {
        L { es: $es, en: "" }
    };
}
#[cfg(all(feature = "only_en", not(feature = "only_es")))]
macro_rules! l {
    ($es:expr, $en:expr) => {
        L { es: "", en: $en }
    };
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// 1997 Hashcash mailroom. Every tap is one real SHA-1 stamp attempt.
    Mail,
    /// 2008 workshop: blocks linked by the previous block's hash.
    Chain,
    /// 2008 workshop, a faster computer: blocks come too quickly.
    Rush,
    /// 2008 workshop: choosing how often a block should arrive.
    Tempo,
    /// 2008 test lab: a toy network with a 10 s target and 20-block window.
    Lab,
    /// Simulated Bitcoin mainnet: 10 min target, 2,016-block retarget, BTC.
    Main,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Goal {
    /// Deliver `n` emails whose stamp met at least `bits` leading zero bits.
    Mail { n: u64, bits: u32 },
    /// Answer the replayed-stamp question correctly.
    Replay,
    /// Complete a research project.
    Research(&'static str),
    /// Workshop chain with this many valid linked blocks.
    ChainLen(u32),
    /// Edit an old block, then repair the chain by re-mining it.
    Tamper,
    /// Use the 2010 overflow bug against the chain, before fixing it.
    Exploit,
    /// Get the corrected chain ahead of the attack's chain, however long
    /// that one was when the patch arrived.
    Overtake,
    /// Push the workshop computer to this many blocks per second.
    RushRate(f64),
    /// See this many blocks collide on the way to the second computer.
    RushForks(u64),
    /// Try this many different block intervals.
    TempoTried(u32),
    /// Watch this many lab blocks while the difficulty is fixed.
    LabFast(u32),
    /// Watch this many difficulty retargets during this era.
    Retargets(u32),
    /// Keep the simulated chain going until it reaches this height.
    Height(u64),
    /// Have this many of your own blocks accepted during this era.
    OwnBlocks(u64),
    /// Reach this fraction of the total network hash rate.
    Share(f64),
    /// Own a clock speed of at least this multiplier.
    Speed(u32),
    /// See a subsidy halving happen live during this era.
    Halving,
    /// Collect this many BTC in fees from your own blocks during this era.
    Fees(f64),
    /// See a 2,016-block signalling window reach 90 %.
    LockIn,
    /// Find this many blocks mining solo, with your own node, this era.
    SoloBlocks(u64),
    /// Have your node come back after going down, this era.
    NodeRestart,
    /// Join a pool this era.
    PoolJoin,
    /// Complete this many ways of spreading the word.
    Popular(u32),
    /// Be paid for this many blocks found by your pool this era.
    PoolBlocks(u64),
}

pub struct GoalDef {
    pub goal: Goal,
    pub title: L,
    pub why: L,
}

pub struct EraDef {
    pub id: &'static str,
    pub year: &'static str,
    pub kind: Kind,
    pub title: L,
    pub story: L,
    pub film: Option<&'static str>,
    /// Chain snapshot when the era starts (mainnet and lab only).
    pub height: u64,
    /// Hash rate of all other miners when the era starts (H/s).
    pub net_hs: f64,
    /// Yearly growth factor of other miners' hash rate.
    pub growth_year: f64,
    /// Mean fees per block (BTC).
    pub fee_btc: f64,
    /// Chance that one of your blocks loses a propagation race.
    pub stale: f64,
    /// Fraction of other miners signalling for a soft fork (start, end of a
    /// 60 simulated-day ramp). Zero when no deployment is in progress.
    pub signal: (f64, f64),
    /// Fastest clock that can be bought in this era.
    pub max_speed: u32,
    pub goals: &'static [GoalDef],
    pub sources: &'static [(&'static str, &'static str)],
}

pub const LAB_TARGET_S: f64 = 10.0;
pub const LAB_WINDOW: f64 = 20.0;
pub const MAIN_TARGET_S: f64 = 600.0;
pub const MAIN_WINDOW: f64 = 2016.0;
pub const MAIL_EASY_BITS: u32 = 4;
pub const MAIL_HARD_BITS: u32 = 8;
pub const CHAIN_BITS: u32 = 8;
/// The workshop and the lab come with their own PCs: at least this many H/s.
pub const WORKSHOP_MIN_RATE: f64 = 24.0;

pub static ERAS: &[EraDef] = &[
    // 0 -------------------------------------------------------------------
    EraDef {
        id: "hashcash", year: "1997", kind: Kind::Mail,
        title: l!("Un sello que cuesta trabajo", "A stamp that costs work"),
        story: l!(
            "1997. El spam es gratis. Adam Back propone Hashcash: para enviar un correo, el remitente debe encontrar un sello cuyo hash empiece por ceros. Encontrarlo cuesta intentos; comprobarlo, uno solo.",
            "1997. Spam is free. Adam Back proposes Hashcash: to send an email, the sender must find a stamp whose hash starts with zeros. Finding one takes many tries; checking it takes one."),
        film: Some("postage"),
        height: 0, net_hs: 0.0, growth_year: 1.0, fee_btc: 0.0, stale: 0.0, signal: (0.0, 0.0), max_speed: 1,
        goals: &[
            GoalDef { goal: Goal::Mail { n: 2, bits: MAIL_EASY_BITS },
                title: l!("Envía 2 correos con sello válido", "Send 2 emails with a valid stamp"),
                why: l!("Cada toque prueba un sello. Vale si su hash empieza por 0 (1 de cada 16).", "Each tap tries one stamp. It counts if its hash starts with 0 (1 in 16).") },
            GoalDef { goal: Goal::Research("stamper"),
                title: l!("Instala la selladora automática", "Install the automatic stamper"),
                why: l!("Un programa puede probar sellos por ti, incluso con el juego cerrado.", "A program can try stamps for you, even while the game is closed.") },
            GoalDef { goal: Goal::Replay,
                title: l!("Detecta el sello reutilizado", "Catch the reused stamp"),
                why: l!("Un spammer reenvía un sello válido. ¿Debe aceptarse?", "A spammer resends a valid stamp. Should it be accepted?") },
            GoalDef { goal: Goal::Mail { n: 15, bits: MAIL_HARD_BITS },
                title: l!("Entrega 15 correos con el filtro estricto", "Deliver 15 emails under the strict filter"),
                why: l!("Ahora el hash debe empezar por 00: 1 de cada 256 intentos. Más trabajo por correo.", "Now the hash must start with 00: 1 in 256 tries. More work per email.") },
        ],
        sources: &[("Adam Back · Hashcash (1997)", "http://www.hashcash.org/papers/hashcash.pdf")],
    },
    // 1 -------------------------------------------------------------------
    EraDef {
        id: "chain", year: "2008", kind: Kind::Chain,
        title: l!("Del sello a la cadena", "From stamps to a chain"),
        story: l!(
            "2008. El whitepaper de Satoshi enlaza sellos: cada bloque incluye el hash del anterior. Cambiar un bloque viejo rompe todos los enlaces que le siguen. (Taller imaginario.)",
            "2008. Satoshi's white paper links stamps together: each block carries the previous block's hash. Changing an old block breaks every link after it. (Imagined workshop.)"),
        film: Some("chain"),
        height: 0, net_hs: 0.0, growth_year: 1.0, fee_btc: 0.0, stale: 0.0, signal: (0.0, 0.0), max_speed: 1,
        goals: &[
            GoalDef { goal: Goal::ChainLen(1),
                title: l!("Mina el bloque 1 sobre el génesis", "Mine block 1 on top of genesis"),
                why: l!("El génesis ya está hecho. Tu bloque 1 lleva dentro su hash.", "Genesis is already made. Your block 1 carries its hash inside.") },
            GoalDef { goal: Goal::ChainLen(6),
                title: l!("Encadena 6 bloques", "Chain 6 blocks together"),
                why: l!("Cada bloque nuevo apila más trabajo encima de los anteriores.", "Each new block stacks more work on top of the earlier ones.") },
            GoalDef { goal: Goal::Tamper,
                title: l!("Revierte un pago del bloque 2 y repara la cadena", "Reverse a payment in block 2, then repair the chain"),
                why: l!("Reescribir el pasado obliga a rehacer el trabajo de todos los bloques posteriores.", "Rewriting history means redoing the work of every later block.") },
        ],
        sources: &[("Satoshi Nakamoto · Bitcoin white paper", "https://bitcoin.org/bitcoin.pdf")],
    },
    // 2 -------------------------------------------------------------------
    EraDef {
        id: "rush", year: "2008", kind: Kind::Rush,
        title: l!("El ordenador nuevo", "The new computer"),
        story: l!(
            "La cadena funciona, así que toca lo que haría cualquier ingeniero: hacerla más rápida. Mejor procesador, más núcleos, código afinado. Con la dificultad fija, más hashes son más bloques… hasta que algo se rompe. (Taller imaginario: no sabemos cómo fueron las pruebas de Satoshi.)",
            "The chain works, so it is time for what any engineer would do: make it faster. A better processor, more cores, tighter code. With the difficulty fixed, more hashes means more blocks… until something breaks. (Imagined workshop: we do not know how Satoshi's tests went.)"),
        film: Some("rush"),
        height: 0, net_hs: 0.0, growth_year: 1.0, fee_btc: 0.0, stale: 0.0, signal: (0.0, 0.0), max_speed: 1,
        goals: &[
            GoalDef { goal: Goal::Research("cpu2"),
                title: l!("Mina 4 bloques y monta el procesador nuevo", "Mine 4 blocks and fit the new processor"),
                why: l!("Fíjate antes en el ritmo de ahora: un bloque cada varios segundos y ningún problema.", "First notice the pace now: a block every several seconds and no trouble at all.") },
            GoalDef { goal: Goal::RushForks(3),
                title: l!("Observa los 3 primeros choques", "Watch the first 3 collisions"),
                why: l!("Un bloque tarda medio segundo en llegar al nodo 2. A veces el siguiente sale antes.", "A block takes half a second to reach node 2. Sometimes the next one is found first.") },
            GoalDef { goal: Goal::RushRate(3.0),
                title: l!("Llega a 3 bloques por segundo", "Reach 3 blocks per second"),
                why: l!("Cada mejora dobla el ritmo. Mira cómo crece el porcentaje de choques.", "Each upgrade doubles the pace. Watch the share of collisions grow.") },
            GoalDef { goal: Goal::RushForks(250),
                title: l!("Observa 250 choques de bloques", "Watch 250 blocks collide"),
                why: l!("A este ritmo casi todos chocan: hay dos versiones de la cadena a cada momento.", "At this pace nearly all of them collide: there are two versions of the chain at every moment.") },
        ],
        sources: &[("Satoshi Nakamoto · Bitcoin white paper", "https://bitcoin.org/bitcoin.pdf")],
    },
    // 3 -------------------------------------------------------------------
    EraDef {
        id: "tempo", year: "2008", kind: Kind::Tempo,
        title: l!("¿Cada cuánto un bloque?", "How often a block?"),
        story: l!(
            "Tres bloques por segundo rompieron la red de pruebas. Demasiado seguidos, los bloques chocan y el trabajo se tira; demasiado espaciados, un pago tarda horas en quedar firme. Hay que elegir un ritmo para una red del tamaño del mundo. (Recreación: Satoshi no dejó escrito cómo eligió los 10 minutos; este es el equilibrio que tuvo que pesar.)",
            "Three blocks per second broke the test network. Too close together, blocks collide and work is thrown away; too far apart, a payment takes hours to settle. A pace must be chosen for a network the size of the world. (Re-creation: Satoshi left no record of how he chose 10 minutes; this is the trade-off he had to weigh.)"),
        film: Some("tempo"),
        height: 0, net_hs: 0.0, growth_year: 1.0, fee_btc: 0.0, stale: 0.0, signal: (0.0, 0.0), max_speed: 1,
        goals: &[
            GoalDef { goal: Goal::TempoTried(4),
                title: l!("Prueba los 4 intervalos", "Try all 4 intervals"),
                why: l!("Compara cuánto trabajo se pierde con cuánto hay que esperar.", "Compare how much work is lost with how long you must wait.") },
            GoalDef { goal: Goal::Research("tenmin"),
                title: l!("Fija el objetivo en 10 minutos", "Set the target to 10 minutes"),
                why: l!("Casi nada se pierde y un pago queda enterrado en una hora.", "Hardly anything is lost and a payment is buried within an hour.") },
        ],
        sources: &[("Satoshi Nakamoto · Bitcoin white paper", "https://bitcoin.org/bitcoin.pdf")],
    },
    // 4 -------------------------------------------------------------------
    EraDef {
        id: "lab", year: "2008", kind: Kind::Lab,
        title: l!("Encontrar el ritmo", "Finding the rhythm"),
        story: l!(
            "Diez minutos es el objetivo, pero falta una pieza. Si llegan más mineros y la dificultad no cambia, los bloques vuelven a salir cada vez más deprisa, como con el ordenador nuevo. El reajuste corrige la dificultad cada cierto número de bloques. Aquí: objetivo 10 s y ventana de 20 bloques; en Bitcoin, 10 minutos y 2.016 bloques.",
            "Ten minutes is the target, but a piece is missing. If more miners join and the difficulty stays put, blocks come faster and faster again, just as with the new computer. A retarget corrects the difficulty every so many blocks. Here: a 10 s target and a 20-block window; on Bitcoin, 10 minutes and 2,016 blocks."),
        film: Some("retarget"),
        height: 0, net_hs: 120.0, growth_year: 0.0, fee_btc: 0.0, stale: 0.0, signal: (0.0, 0.0), max_speed: 1,
        goals: &[
            GoalDef { goal: Goal::LabFast(20),
                title: l!("Observa 20 bloques sin reajuste", "Watch 20 blocks without a retarget"),
                why: l!("Llegan mineros nuevos: fíjate en cómo el intervalo baja de 10 s.", "New miners are joining: watch the interval drop below 10 s.") },
            GoalDef { goal: Goal::Research("retarget"),
                title: l!("Activa la regla de reajuste", "Turn on the retarget rule"),
                why: l!("Nueva dificultad = antigua × (tiempo esperado ÷ tiempo real).", "New difficulty = old × (expected time ÷ actual time).") },
            GoalDef { goal: Goal::Retargets(2),
                title: l!("Observa 2 reajustes", "Watch 2 retargets"),
                why: l!("Tras cada ventana de 20 bloques el ritmo vuelve hacia 10 s.", "After each 20-block window the pace returns toward 10 s.") },
        ],
        sources: &[("Bitcoin developer guide · Mining", "https://developer.bitcoin.org/devguide/mining.html")],
    },
    // 3 -------------------------------------------------------------------
    EraDef {
        id: "genesis", year: "2009", kind: Kind::Main,
        title: l!("Tu PC entra en la red", "Your PC joins the network"),
        story: l!(
            "3 de enero de 2009: nace la red real. Es un puñado de ordenadores corrientes y el tuyo es uno de ellos. Nadie vende máquinas para minar: se mina con el PC que se tiene. Juntos sois tan pocos que los bloques tardan más de 10 minutos, y la dificultad no puede bajar de 1. Tus hashes son intentos; solo cobras BTC cuando la red construye encima de un bloque tuyo.",
            "January 3, 2009: the real network is born. It is a handful of ordinary computers and yours is one of them. Nobody sells mining machines: you mine with the PC you have. Together you are so few that blocks take longer than 10 minutes, and the difficulty cannot go below 1. Your hashes are attempts; you only earn BTC when the network builds on top of a block of yours."),
        film: Some("genesis"),
        height: 0, net_hs: 1.6e6, growth_year: 1.2, fee_btc: 0.0, stale: 0.004, signal: (0.0, 0.0), max_speed: 10,
        goals: &[
            GoalDef { goal: Goal::OwnBlocks(1),
                title: l!("Mina tu primer bloque", "Mine your first block"),
                why: l!("Es tuyo en cuanto todos los nodos lo aceptan. Solo queda en ámbar si otro bloque le disputa la altura.", "It is yours as soon as every node accepts it. It only stays amber if another block contests its height.") },
            GoalDef { goal: Goal::Speed(2),
                title: l!("Compra el reloj ×2", "Buy the ×2 clock"),
                why: l!("Más velocidad acelera el tiempo simulado; las reglas no cambian.", "Speed makes simulated time pass faster; the rules stay the same.") },
            GoalDef { goal: Goal::Research("build"),
                title: l!("Exprime tu PC: compila el programa optimizado", "Squeeze your PC: build the optimised program"),
                why: l!("No hay máquinas que comprar: lo que mejora es el software.", "There are no machines to buy: what improves is the software.") },
            GoalDef { goal: Goal::Popular(3),
                title: l!("Corre la voz: 3 acciones de difusión", "Spread the word: 3 ways of telling people"),
                why: l!("Con dificultad 1, más mineros no te quitan bloques: la red sale ganando.", "At difficulty 1 more miners cost you no blocks: the network only gains.") },
            GoalDef { goal: Goal::OwnBlocks(12),
                title: l!("Consigue 12 bloques propios", "Get 12 blocks of your own"),
                why: l!("Cada bloque aceptado paga 50 BTC de subsidio.", "Each accepted block pays a 50 BTC subsidy.") },
            GoalDef { goal: Goal::Height(2016),
                title: l!("Llega al bloque 2.016: la red revisa el ritmo", "Reach block 2,016: the network checks its pace"),
                why: l!("Vais lentos: la dificultad querría bajar, pero su mínimo es 1.", "You are slow: the difficulty would drop, but its minimum is 1.") },
        ],
        sources: &[("Satoshi · Bitcoin v0.1 released", "https://www.metzdowd.com/pipermail/cryptography/2009-January/014994.html")],
    },
    // 4 -------------------------------------------------------------------
    EraDef {
        id: "difficulty", year: "2009", kind: Kind::Main,
        title: l!("La dificultad despega", "Difficulty takes off"),
        story: l!(
            "Finales de 2009. Más gente mina con su CPU y los bloques llegan antes de 10 minutos. En el bloque 32.256 la dificultad sube por primera vez por encima de 1.",
            "Late 2009. More people mine on their CPUs and blocks come in under 10 minutes. At block 32,256 the difficulty rises above 1 for the first time."),
        film: Some("difficulty"),
        height: 30_240, net_hs: 3.6e6, growth_year: 40.0, fee_btc: 0.0, stale: 0.005, signal: (0.0, 0.0), max_speed: 10,
        goals: &[
            GoalDef { goal: Goal::Height(32256),
                title: l!("Llega al reajuste del bloque 32.256", "Reach the retarget at block 32,256"),
                why: l!("La ventana llegó rápida: la dificultad sube en proporción.", "The window arrived fast, so the difficulty rises in proportion.") },
            GoalDef { goal: Goal::Share(0.15),
                title: l!("Alcanza el 15 % de la red", "Reach 15% of the network"),
                why: l!("Con más potencia ganas más carreras… y la dificultad sube para todos.", "More hash rate wins more races… and pushes difficulty up for everyone.") },
            GoalDef { goal: Goal::Speed(5),
                title: l!("Compra el reloj ×5", "Buy the ×5 clock"),
                why: l!("Una ventana de 2.016 bloques dura unas dos semanas simuladas.", "A 2,016-block window lasts about two simulated weeks.") },
            GoalDef { goal: Goal::Height(34272),
                title: l!("Sigue hasta el bloque 34.272", "Keep going to block 34,272"),
                why: l!("Otra ventana completa: mira el nuevo factor de reajuste.", "One more full window: watch the new retarget factor.") },
        ],
        sources: &[("Bitcoin Core · mainnet consensus parameters", "https://github.com/bitcoin/bitcoin/blob/master/src/kernel/chainparams.cpp")],
    },
    // 5 -------------------------------------------------------------------
    EraDef {
        id: "gpu", year: "2010", kind: Kind::Main,
        title: l!("Una tarjeta, miles de intentos", "One card, thousands of tries"),
        story: l!(
            "Primavera y verano de 2010. Una tarjeta gráfica ejecuta miles de hashes en paralelo y deja a las CPU atrás. En cuatro meses la dificultad se multiplica por cuarenta.",
            "Spring and summer 2010. A graphics card runs thousands of hashes in parallel and leaves CPUs behind. In four months the difficulty multiplies by forty."),
        film: Some("gpu"),
        height: 56_448, net_hs: 8.5e7, growth_year: 5.6e4, fee_btc: 0.01, stale: 0.008, signal: (0.0, 0.0), max_speed: 10,
        goals: &[
            GoalDef { goal: Goal::Share(0.06),
                title: l!("Alcanza el 6 % de la red", "Reach 6% of the network"),
                why: l!("Tus CPU ya casi no cuentan: la red crece muy rápido.", "Your CPUs barely count now: the network grows fast.") },
            GoalDef { goal: Goal::Speed(10),
                title: l!("Compra el reloj ×10", "Buy the ×10 clock"),
                why: l!("Recorrer ventanas largas requiere acelerar el reloj.", "Getting through long windows needs a faster clock.") },
            GoalDef { goal: Goal::OwnBlocks(24),
                title: l!("Encuentra 24 bloques en esta era", "Find 24 blocks this era"),
                why: l!("Cuanto más crece la red, más potencia necesitas para el mismo ritmo.", "The more the network grows, the more power you need for the same pace.") },
            GoalDef { goal: Goal::Height(74592),
                title: l!("Llega al bloque 74.592", "Reach block 74,592"),
                why: l!("En 2010 la dificultad sube en casi cada ventana.", "In 2010 the difficulty climbs almost every window.") },
        ],
        sources: &[("m0mchil · poclbm OpenCL miner", "https://github.com/m0mchil/poclbm")],
    },
    // 6 -------------------------------------------------------------------
    EraDef {
        id: "overflow", year: "2010", kind: Kind::Main,
        title: l!("184.000 millones de la nada", "184 billion out of thin air"),
        story: l!(
            "15 de agosto de 2010. El programa de Bitcoin tiene un fallo que nadie ha visto: suma las salidas de cada transacción sin preguntarse si la suma tiene sentido. Esta noche lo encuentras tú. Primero te sientas en la silla del atacante y usas el fallo contra la cadena. Después cambias de silla, porque lo que entra en un bloque no se borra sin más: hará falta la regla que faltaba y una cadena nueva que deje ese bloque atrás.",
            "August 15, 2010. Bitcoin's program has a flaw nobody has seen: it adds up the outputs of each transaction without asking whether the sum makes sense. Tonight you are the one who finds it. First you sit in the attacker's chair and use the flaw against the chain. Then you change chairs, because what goes into a block cannot simply be deleted: it will take the missing rule, and a new chain that leaves that block behind."),
        film: Some("overflow"),
        height: 74_637, net_hs: 3.7e9, growth_year: 30.0, fee_btc: 0.01, stale: 0.008, signal: (0.0, 0.0), max_speed: 10,
        goals: &[
            GoalDef { goal: Goal::Exploit,
                title: l!("Ataca la cadena con el fallo", "Attack the chain with the bug"),
                why: l!("Para entender el fallo, primero lo usas: crea monedas de la nada.", "To understand the bug you use it first: make coins out of nothing.") },
            GoalDef { goal: Goal::Research("patch"),
                title: l!("Instala el parche 0.3.10", "Install the 0.3.10 patch"),
                why: l!("Sin parche, tus bloques se suman a la cadena de tu ataque y no valen nada.", "Without the patch your blocks join the chain of your attack and are worth nothing.") },
            GoalDef { goal: Goal::Overtake,
                title: l!("Adelanta a la cadena corrupta", "Overtake the corrupt chain"),
                why: l!("Gana la cadena con más trabajo. Cuanto antes llega el parche, menos hay que superar.", "The chain with the most work wins. The sooner the patch arrives, the less there is to beat.") },
        ],
        sources: &[("Bitcoin Wiki · Value overflow incident", "https://en.bitcoin.it/wiki/Value_overflow_incident"), ("CVE-2010-5139", "https://nvd.nist.gov/vuln/detail/CVE-2010-5139"), ("Satoshi · 0.3.10 (bitcointalk)", "https://bitcointalk.org/index.php?topic=827.0")],
    },
    // 6 -------------------------------------------------------------------
    EraDef {
        id: "pools", year: "2010", kind: Kind::Main,
        title: l!("Solo o en equipo", "Alone or together"),
        story: l!(
            "Diciembre de 2010. La red ha crecido tanto que un minero pequeño puede pasar semanas sin encontrar un bloque. Aparece el primer pool: muchos mineros buscan el mismo bloque y se reparten la recompensa según el trabajo de cada uno. En solitario mantienes tu propio nodo y el bloque es todo tuyo. En pool no necesitas nodo: lo lleva el pool, y tú confías en él.",
            "December 2010. The network has grown so much that a small miner can go weeks without finding a block. The first pool appears: many miners search for the same block and split the reward by the work each one did. Solo, you keep your own node running and the block is all yours. In a pool you need no node: the pool runs it, and you trust the pool."),
        film: Some("pool"),
        height: 97_834, net_hs: 1.0e11, growth_year: 150.0, fee_btc: 0.01, stale: 0.012, signal: (0.0, 0.0), max_speed: 10,
        goals: &[
            GoalDef { goal: Goal::SoloBlocks(1),
                title: l!("Encuentra 1 bloque en solitario", "Find 1 block mining solo"),
                why: l!("Con tu nodo, el bloque entero es tuyo. Pero puede tardar.", "With your own node the whole block is yours. But it can take a while.") },
            GoalDef { goal: Goal::NodeRestart,
                title: l!("Vuelve a levantar tu nodo cuando se caiga", "Bring your node back up when it goes down"),
                why: l!("En solitario lo mantienes tú: sin nodo, tus máquinas no tienen sobre qué trabajar.", "Solo, you maintain it: without a node your machines have nothing to work on.") },
            GoalDef { goal: Goal::Research("linux"),
                title: l!("Mejora el nodo: pásalo a Linux", "Improve the node: move it to Linux"),
                why: l!("Un nodo más estable se cae la mitad de veces.", "A steadier node goes down half as often.") },
            GoalDef { goal: Goal::PoolJoin,
                title: l!("Únete al pool", "Join the pool"),
                why: l!("No necesitas nodo: el pool lo lleva y reparte el trabajo. A cambio, confías en él.", "You need no node: the pool runs it and hands out the work. In exchange, you trust it.") },
            GoalDef { goal: Goal::PoolBlocks(3),
                title: l!("Cobra 3 bloques del pool", "Get paid for 3 pool blocks"),
                why: l!("Cobras tu parte de cada bloque que encuentra cualquiera del pool.", "You are paid your part of every block anyone in the pool finds.") },
            GoalDef { goal: Goal::Height(98_500),
                title: l!("Elige cómo minar y llega al bloque 98.500", "Choose how to mine and reach block 98,500"),
                why: l!("Solitario o pool: puedes cambiar cuando quieras.", "Solo or pool: you can change whenever you like.") },
        ],
        sources: &[("Bitcoin Wiki · Pooled mining", "https://en.bitcoin.it/wiki/Pooled_mining")],
    },
    EraDef {
        id: "handover", year: "2011", kind: Kind::Main,
        title: l!("Satoshi se va", "Satoshi walks away"),
        story: l!(
            "Abril de 2011. Satoshi lleva cuatro meses sin escribir en el foro, y su último mensaje no fue una despedida. Las versiones del programa las publican ya otras personas. Nadie ha heredado un cargo, porque no lo había: tu nodo es tuyo y nadie puede obligarte a instalar nada. Mientras tanto, un pool nuevo no deja de crecer. Si el inventor ya no está, ¿quién manda aquí?",
            "April 2011. Satoshi has not written on the forum for four months, and his last message was not a goodbye. Other people already publish the program's releases. Nobody has inherited a post, because there was none: your node is yours and nobody can make you install anything. Meanwhile a new pool keeps growing. If the inventor is gone, who is in charge here?"),
        film: Some("handover"),
        height: 120_000, net_hs: 9.000000e+11, growth_year: 8.0, fee_btc: 0.02, stale: 0.035, signal: (0.0, 0.0), max_speed: 10,
        goals: &[
            GoalDef { goal: Goal::Research("release"),
                title: l!("Instala la primera versión sin Satoshi", "Install the first release without Satoshi"),
                why: l!("Nadie te obliga: decides tú qué programa ejecuta tu nodo.", "Nobody makes you: you decide which program your node runs.") },
            GoalDef { goal: Goal::Share(0.012),
                title: l!("Alcanza el 1,2 % de la red", "Reach 1.2% of the network"),
                why: l!("Llegan los equipos de varias GPU.", "Multi-GPU rigs arrive.") },
            GoalDef { goal: Goal::OwnBlocks(8),
                title: l!("Encuentra 8 bloques en esta era", "Find 8 blocks this era"),
                why: l!("La red sigue igual sin su inventor: un bloque cada 10 minutos.", "The network goes on without its inventor: a block every 10 minutes.") },
            GoalDef { goal: Goal::Height(133056),
                title: l!("Llega al bloque 133.056", "Reach block 133,056"),
                why: l!("Seis ventanas de reajuste de 2011.", "Six retarget windows of 2011.") },
        ],
        sources: &[("Satoshi · Added some DoS limits, removed safe mode (0.3.19)", "https://bitcointalk.org/index.php?topic=2228.0"), ("Satoshi a Mike Hearn · 23 abr 2011", "https://plan99.net/~mike/satoshi-emails/thread5.html"), ("Gavin Andresen · Bitcoin 0.3.20", "https://bitcointalk.org/index.php?topic=3704.0"), ("Bitcoin Wiki · Alert system", "https://en.bitcoin.it/wiki/Alert_system"), ("Bitcoin Wiki · Majority attack", "https://en.bitcoin.it/wiki/Majority_attack")],
    },
    // 7 -------------------------------------------------------------------
    EraDef {
        id: "fpga", year: "2011", kind: Kind::Main,
        title: l!("Cablear el hash", "Wiring up the hash"),
        story: l!(
            "Finales de 2011. Las FPGA hacen hashes con mucha menos electricidad. A partir de ahora tu instalación tiene un límite de potencia eléctrica: la eficiencia (vatios por hash) importa tanto como la velocidad.",
            "Late 2011. FPGAs hash with far less electricity. From now on your site has a power limit: efficiency (watts per hash) matters as much as speed."),
        film: Some("power"),
        height: 163_296, net_hs: 8.5e12, growth_year: 1.6, fee_btc: 0.03, stale: 0.02, signal: (0.0, 0.0), max_speed: 10,
        goals: &[
            GoalDef { goal: Goal::Share(0.005),
                title: l!("Alcanza el 0,5 % de la red", "Reach 0.5% of the network"),
                why: l!("Con el límite eléctrico, retira equipos viejos para hacer sitio.", "With a power limit, retire old hardware to make room.") },
            GoalDef { goal: Goal::OwnBlocks(6),
                title: l!("Encuentra 6 bloques en esta era", "Find 6 blocks this era"),
                why: l!("Más hashes por vatio = más bloques con la misma electricidad.", "More hashes per watt = more blocks from the same electricity.") },
            GoalDef { goal: Goal::Height(175392),
                title: l!("Llega al bloque 175.392", "Reach block 175,392"),
                why: l!("El halving de 2012 se acerca.", "The 2012 halving is getting close.") },
        ],
        sources: &[("Open Source FPGA Bitcoin Miner", "https://github.com/progranism/Open-Source-FPGA-Bitcoin-Miner")],
    },
    // 8 -------------------------------------------------------------------
    EraDef {
        id: "halving1", year: "2012", kind: Kind::Main,
        title: l!("De cincuenta a veinticinco", "From fifty to twenty-five"),
        story: l!(
            "Noviembre de 2012. Cada 210.000 bloques el subsidio se reduce a la mitad. En el bloque 210.000 pasa de 50 a 25 BTC. Las comisiones no se reducen.",
            "November 2012. Every 210,000 blocks the subsidy is cut in half. At block 210,000 it drops from 50 to 25 BTC. Fees are not halved."),
        film: Some("halving"),
        height: 205_000, net_hs: 2.200000e+13, growth_year: 2.5, fee_btc: 0.1, stale: 0.012, signal: (0.0, 0.0), max_speed: 20,
        goals: &[
            GoalDef { goal: Goal::Speed(20),
                title: l!("Compra el reloj ×20", "Buy the ×20 clock"),
                why: l!("Quedan miles de bloques hasta el halving.", "Thousands of blocks remain until the halving.") },
            GoalDef { goal: Goal::Halving,
                title: l!("Vive el halving del bloque 210.000", "Live through the halving at block 210,000"),
                why: l!("La recompensa la fija la altura del bloque, no la fecha.", "The reward is set by block height, not by the date.") },
            GoalDef { goal: Goal::Share(0.003),
                title: l!("Alcanza el 0,3 % de la red", "Reach 0.3% of the network"),
                why: l!("Tras el halving casi todos siguen minando: la potencia no cae a la mitad.", "After the halving most miners keep going: hash rate does not halve.") },
            GoalDef { goal: Goal::Height(223776),
                title: l!("Llega al bloque 223.776", "Reach block 223,776"),
                why: l!("Cada bloque vale ahora la mitad.", "Each block is now worth half.") },
        ],
        sources: &[("Bitcoin Wiki · Controlled supply", "https://en.bitcoin.it/wiki/Controlled_supply")],
    },
    // -------------------------------------------------------------------
    EraDef {
        id: "fork2013", year: "2013", kind: Kind::Main,
        title: l!("Una red, dos cadenas", "One network, two chains"),
        story: l!(
            "11 de marzo de 2013. Un bloque grande minado con la versión 0.8 es rechazado por los nodos que siguen en la 0.7. La red se divide: unos siguen una cadena y otros otra. No es un ataque: es un fallo de consenso. La cadena nueva tiene más potencia; la antigua es la única que todos los nodos entienden. Mientras las dos sigan vivas, las mismas monedas pueden gastarse dos veces. Hay que elegir, y rápido.",
            "March 11, 2013. A large block mined with version 0.8 is rejected by nodes still on 0.7. The network splits: some follow one chain and some another. It is not an attack: it is a consensus failure. The newer chain has more hash power; the older one is the only chain every node understands. While both are alive, the same coins can be spent twice. A choice has to be made, and fast."),
        film: Some("fork"),
        height: 225_429, net_hs: 4.0e13, growth_year: 3.0, fee_btc: 0.1, stale: 0.01, signal: (0.0, 0.0), max_speed: 20,
        goals: &[
            GoalDef { goal: Goal::Research("downgrade"),
                title: l!("Vuelve a la versión 0.7", "Go back to version 0.7"),
                why: l!("Con la 0.8 minas en la cadena que se va a abandonar: esos bloques no valdrán nada.", "On 0.8 you mine the chain that will be abandoned: those blocks will be worth nothing.") },
            GoalDef { goal: Goal::Overtake,
                title: l!("Adelanta a la cadena de la 0.8", "Overtake the 0.8 chain"),
                why: l!("No gana quien ataca: gana la cadena que la mayoría decide seguir.", "Nobody is attacking: the chain most miners choose to follow wins.") },
        ],
        sources: &[("BIP 50 · March 2013 chain fork post-mortem", "https://github.com/bitcoin/bips/blob/master/bip-0050.mediawiki"), ("IRC #bitcoin-dev · 12 mar 2013", "https://buildingbitcoin.org/bitcoin-dev/log-2013-03-12.html"), ("Pieter Wuille · Alert: chain fork (bitcointalk)", "https://bitcointalk.org/index.php?topic=152030.0"), ("Gavin Andresen · Compensating miners (bitcointalk)", "https://bitcointalk.org/index.php?topic=156641.0")],
    },
    // 9 -------------------------------------------------------------------
    EraDef {
        id: "asic", year: "2013", kind: Kind::Main,
        title: l!("Un chip con un solo trabajo", "A chip with one job"),
        story: l!(
            "2013. Llegan los ASIC: chips diseñados solo para SHA-256 doble. Son cientos de veces más eficientes que una GPU y la red crece mil veces en un año.",
            "2013. ASICs arrive: chips built only for double SHA-256. They are hundreds of times more efficient than a GPU, and the network grows a thousandfold in a year."),
        film: Some("asic"),
        height: 236_000, net_hs: 1.000000e+14, growth_year: 400.0, fee_btc: 0.15, stale: 0.01, signal: (0.0, 0.0), max_speed: 20,
        goals: &[
            GoalDef { goal: Goal::Share(0.0012),
                title: l!("Alcanza el 0,12 % de la red", "Reach 0.12% of the network"),
                why: l!("Una GPU ya no tiene ninguna posibilidad real.", "A GPU no longer stands a real chance.") },
            GoalDef { goal: Goal::OwnBlocks(3),
                title: l!("Encuentra 3 bloques en esta era", "Find 3 blocks this era"),
                why: l!("Cuentan los que encuentran tus máquinas, en solitario o para tu pool.", "Blocks found by your machines count, solo or for your pool.") },
            GoalDef { goal: Goal::Height(264096),
                title: l!("Llega al bloque 264.096", "Reach block 264,096"),
                why: l!("La carrera del hardware empuja la dificultad en cada ventana.", "The hardware race pushes difficulty up every window.") },
        ],
        sources: &[("Bitcoin Wiki · ASIC", "https://en.bitcoin.it/wiki/ASIC")],
    },
    // 10 ------------------------------------------------------------------
    EraDef {
        id: "halving2", year: "2016", kind: Kind::Main,
        title: l!("Segundo halving: 12,5 BTC", "Second halving: 12.5 BTC"),
        story: l!(
            "Julio de 2016. Segundo halving en el bloque 420.000. Los bloques compactos (BIP 152) ayudan a propagar bloques casi al instante.",
            "July 2016. The second halving lands at block 420,000. Compact blocks (BIP 152) help blocks propagate almost instantly."),
        film: Some("halving2"),
        height: 407_232, net_hs: 1.300000e+18, growth_year: 3.0, fee_btc: 0.4, stale: 0.01, signal: (0.0, 0.0), max_speed: 20,
        goals: &[
            GoalDef { goal: Goal::Research("compact"),
                title: l!("Investiga los bloques compactos", "Research compact blocks"),
                why: l!("Menos datos que enviar = menos bloques huérfanos.", "Less data to send = fewer stale blocks.") },
            GoalDef { goal: Goal::Halving,
                title: l!("Vive el halving del bloque 420.000", "Live through the halving at block 420,000"),
                why: l!("25 → 12,5 BTC por bloque.", "25 → 12.5 BTC per block.") },
            GoalDef { goal: Goal::Share(0.0006),
                title: l!("Alcanza el 0,06 % de la red", "Reach 0.06% of the network"),
                why: l!("La red ya mide su potencia en EH/s (10^18).", "The network now measures its power in EH/s (10^18).") },
            GoalDef { goal: Goal::Height(433440),
                title: l!("Llega al bloque 433.440", "Reach block 433,440"),
                why: l!("Las comisiones empiezan a notarse junto al subsidio.", "Fees start to matter next to the subsidy.") },
        ],
        sources: &[("BIP 152 · Compact block relay", "https://github.com/bitcoin/bips/blob/master/bip-0152.mediawiki")],
    },
    // 11 ------------------------------------------------------------------
    EraDef {
        id: "segwit", year: "2017", kind: Kind::Main,
        title: l!("Pesar un bloque", "Weighing a block"),
        story: l!(
            "Agosto de 2017. Tras dos años de pelea por el tamaño de los bloques, SegWit se activa sin obligar a ningún nodo a actualizar, y quienes querían bloques grandes se han ido con una cadena propia, Bitcoin Cash. SegWit cambia el tamaño por el peso: caben más transacciones en un bloque. A finales de año la demanda dispara las comisiones.",
            "August 2017. After two years of fighting over the size of blocks, SegWit activates without forcing any node to upgrade, and those who wanted big blocks have left with a chain of their own, Bitcoin Cash. SegWit replaces size with weight: more transactions fit into a block. By the end of the year demand sends fees soaring."),
        film: Some("fees"),
        height: 481_824, net_hs: 6.400000e+18, growth_year: 4.0, fee_btc: 2.0, stale: 0.006, signal: (0.0, 0.0), max_speed: 50,
        goals: &[
            GoalDef { goal: Goal::Research("segwit"),
                title: l!("Construye plantillas SegWit", "Build SegWit templates"),
                why: l!("Más transacciones por bloque = más comisiones para quien lo mina.", "More transactions per block = more fees for whoever mines it.") },
            GoalDef { goal: Goal::Speed(50),
                title: l!("Compra el reloj ×50", "Buy the ×50 clock"),
                why: l!("A ×50, un bloque llega cada 12 s reales de media.", "At ×50 a block lands every 12 real seconds on average.") },
            GoalDef { goal: Goal::Fees(0.25),
                title: l!("Reúne 0,25 BTC en comisiones", "Gather 0.25 BTC in fees"),
                why: l!("Cuentan las de los bloques en solitario y tu parte de las del pool.", "Fees from solo blocks and your part of the pool's both count.") },
            GoalDef { goal: Goal::Share(0.00025),
                title: l!("Alcanza el 0,025 % de la red", "Reach 0.025% of the network"),
                why: l!("La competencia ya es industrial.", "The competition is industrial now.") },
            GoalDef { goal: Goal::Height(544320),
                title: l!("Llega al bloque 544.320", "Reach block 544,320"),
                why: l!("La fiebre de comisiones de finales de 2017.", "The fee frenzy of late 2017.") },
        ],
        sources: &[("Poon & Dryja · The Bitcoin Lightning Network", "https://lightning.network/lightning-network-paper.pdf"), ("BOLT 3 · Lightning transactions", "https://github.com/lightning/bolts/blob/master/03-transactions.md"), ("lnd 0.4-beta · first mainnet release", "https://github.com/lightningnetwork/lnd/releases/tag/v0.4-beta"), ("Laszlo Hanyecz · pizza over Lightning", "https://www.mail-archive.com/lightning-dev@lists.linuxfoundation.org/msg00307.html"), ("BIP 141 · Segregated Witness", "https://github.com/bitcoin/bips/blob/master/bip-0141.mediawiki"), ("Bitcoin Core · Segregated Witness benefits", "https://bitcoincore.org/en/2016/01/26/segwit-benefits/"), ("BIP 148 · Mandatory activation of segwit deployment", "https://github.com/bitcoin/bips/blob/master/bip-0148.mediawiki"), ("BIP 91 · Reduced threshold Segwit MASF", "https://github.com/bitcoin/bips/blob/master/bip-0091.mediawiki"), ("Bitcoin Wiki · Block size limit controversy", "https://en.bitcoin.it/wiki/Block_size_limit_controversy")],
    },
    // 12 ------------------------------------------------------------------
    EraDef {
        id: "halving3", year: "2020", kind: Kind::Main,
        title: l!("Tercer halving: 6,25 BTC", "Third halving: 6.25 BTC"),
        story: l!(
            "Mayo de 2020. Tercer halving en el bloque 630.000. Los chips de 7 nm ofrecen casi 100 TH/s por máquina.",
            "May 2020. The third halving lands at block 630,000. 7 nm chips deliver almost 100 TH/s per machine."),
        film: Some("halving3"),
        height: 615_000, net_hs: 1.000000e+20, growth_year: 1.6, fee_btc: 0.5, stale: 0.005, signal: (0.0, 0.0), max_speed: 50,
        goals: &[
            GoalDef { goal: Goal::Halving,
                title: l!("Vive el halving del bloque 630.000", "Live through the halving at block 630,000"),
                why: l!("12,5 → 6,25 BTC. Las comisiones pesan cada vez más.", "12.5 → 6.25 BTC. Fees matter more and more.") },
            GoalDef { goal: Goal::Share(0.00012),
                title: l!("Alcanza el 0,012 % de la red", "Reach 0.012% of the network"),
                why: l!("Más de 100 EH/s compiten por cada bloque.", "More than 100 EH/s compete for every block.") },
            GoalDef { goal: Goal::OwnBlocks(1),
                title: l!("Encuentra 1 bloque en esta era", "Find 1 block this era"),
                why: l!("Ya eres un minero entre miles: cada bloque que encuentras es un acontecimiento.", "You are one miner among thousands now: every block you find is an event.") },
            GoalDef { goal: Goal::Height(669312),
                title: l!("Llega al bloque 669.312", "Reach block 669,312"),
                why: l!("Siguiente parada: la activación de Taproot.", "Next stop: Taproot activation.") },
        ],
        sources: &[("BOLT 5 · closing a channel on-chain", "https://github.com/lightning/bolts/blob/master/05-onchain.md"), ("mempool.space · Lightning statistics", "https://mempool.space/api/v1/lightning/statistics/all"), ("Bitcoin Core · getblocktemplate", "https://developer.bitcoin.org/reference/rpc/getblocktemplate.html")],
    },
    // 13 ------------------------------------------------------------------
    EraDef {
        id: "taproot", year: "2021", kind: Kind::Main,
        title: l!("Señalizar una actualización", "Signalling an upgrade"),
        story: l!(
            "2021. Taproot se activa con Speedy Trial: los mineros marcan sus bloques y la mejora queda fijada cuando el 90 % de una ventana de 2.016 bloques la señaliza.",
            "2021. Taproot activates through Speedy Trial: miners mark their blocks, and the upgrade locks in once 90% of a 2,016-block window signals for it."),
        film: Some("signal"),
        height: 681_408, net_hs: 1.600000e+20, growth_year: 1.3, fee_btc: 0.3, stale: 0.004, signal: (0.55, 0.93), max_speed: 50,
        goals: &[
            GoalDef { goal: Goal::Research("taproot"),
                title: l!("Prepara tu nodo para Taproot", "Make your node Taproot-ready"),
                why: l!("Solo así tus bloques llevarán el bit de señal.", "Only then will your blocks carry the signal bit.") },
            GoalDef { goal: Goal::LockIn,
                title: l!("Logra una ventana con un 90 % de señal", "Reach a window with 90% signalling"),
                why: l!("Cada bloque tuyo cuenta. Más cuota = más señal.", "Every block of yours counts. More share = more signal.") },
            GoalDef { goal: Goal::Height(709632),
                title: l!("Llega a la activación (bloque 709.632)", "Reach activation (block 709,632)"),
                why: l!("Taproot se activó en este bloque en noviembre de 2021.", "Taproot activated at this block in November 2021.") },
            GoalDef { goal: Goal::Height(735840),
                title: l!("Sigue minando hasta el bloque 735.840", "Keep mining to block 735,840"),
                why: l!("Mayo de 2022: Taproot ya es parte de las reglas.", "May 2022: Taproot is now part of the rules.") },
        ],
        sources: &[("BIP 341 · Taproot", "https://github.com/bitcoin/bips/blob/master/bip-0341.mediawiki"), ("BIP 9 · Version bits", "https://github.com/bitcoin/bips/blob/master/bip-0009.mediawiki")],
    },
    // 14 ------------------------------------------------------------------
    EraDef {
        id: "halving4", year: "2022", kind: Kind::Main,
        title: l!("Inscripciones, runas y cuarto halving", "Inscriptions, runes and the fourth halving"),
        story: l!(
            "De finales de 2022 a 2024. Aparecen las inscripciones y, en el propio bloque del cuarto halving (840.000), las runas. Ese día una avalancha de transacciones disparó las comisiones.",
            "Late 2022 to 2024. Inscriptions appear and, in the very block of the fourth halving (840,000), so do runes. That day a flood of transactions sent fees sky-high."),
        film: Some("halving4"),
        height: 766_080, net_hs: 2.6e20, growth_year: 1.8, fee_btc: 0.35, stale: 0.004, signal: (0.0, 0.0), max_speed: 100,
        goals: &[
            GoalDef { goal: Goal::Speed(100),
                title: l!("Compra el reloj ×100", "Buy the ×100 clock"),
                why: l!("El reloj más rápido de la campaña.", "The fastest clock in the campaign.") },
            GoalDef { goal: Goal::Halving,
                title: l!("Vive el halving del bloque 840.000", "Live through the halving at block 840,000"),
                why: l!("6,25 → 3,125 BTC.", "6.25 → 3.125 BTC.") },
            GoalDef { goal: Goal::Share(5e-05),
                title: l!("Alcanza el 0,005 % de la red", "Reach 0.005% of the network"),
                why: l!("Unas 600 EH/s: eso ya son cientos de máquinas modernas.", "Around 600 EH/s: that is already hundreds of modern machines.") },
            GoalDef { goal: Goal::Fees(0.025),
                title: l!("Reúne 0,025 BTC en comisiones", "Gather 0.025 BTC in fees"),
                why: l!("El halving no recorta las comisiones.", "The halving does not cut fees.") },
            GoalDef { goal: Goal::Height(921312),
                title: l!("Llega al bloque 921.312", "Reach block 921,312"),
                why: l!("Rumbo a 2026.", "Heading for 2026.") },
        ],
        sources: &[("Braiins Pool · rewards and payouts", "https://academy.braiins.com/en/braiins-pool/rewards-and-payouts/"), ("OCEAN · Lightning payouts", "https://ocean.xyz/docs/lightning"), ("Bitcoin Core · Halving schedule (GetBlockSubsidy)", "https://github.com/bitcoin/bitcoin/blob/master/src/validation.cpp"),
            ("Ordinal theory handbook · rarity", "https://docs.ordinals.com/overview.html"),
            ("Ordinals BIP · where a block's sats go", "https://github.com/ordinals/ord/blob/master/bip.mediawiki"),
            ("b10c · F2Pool splitting uncommon sats", "https://b10c.me/observations/09-non-standard-transactions"),
            ("Bitcoin Magazine · the epic sat sold for 33.3 BTC", "https://bitcoinmagazine.com/markets/one-of-only-four-bitcoin-epic-sats-just-auctioned-off-for-over-2-1-million"),
            ("Ordiscan · rare sats, list prices", "https://ordiscan.com/rare-sats"),
            ("Bitmap · the convention", "https://gitbook.bitmap.land/"),
            ("domo · BRC-20 experiment", "https://domo-2.gitbook.io/brc-20-experiment/"),
            ("Glassnode · UTXO growth, week 39 2023", "https://research.glassnode.com/the-week-onchain-week-39-2023"),
            ("Casey Rodarmor · Runes (25 Sep 2023)", "https://rodarmor.com/blog/runes/"),
            ("Ordinal theory handbook · Runes", "https://docs.ordinals.com/runes.html"),
            ("CryptoSlate · 30 days of Runes", "https://cryptoslate.com/30-days-of-runes-interest-fizzles-after-spectacular-launch/")],
    },
    // 15 ------------------------------------------------------------------
    EraDef {
        id: "fees", year: "2026", kind: Kind::Main,
        title: l!("¿Acabado otra vez?", "Finished, again?"),
        story: l!(
            "De finales de 2025 a hoy. El precio cae desde su récord de octubre, las comisiones están en su nivel más bajo en diez años, los bloques se llenan de transacciones diminutas, una minoría quiere filtros en las reglas y crece el miedo al ordenador cuántico. Y cada diez minutos, un bloque. Hasta diciembre de 2026 es historia; el halving de 2028 es futuro simulado.",
            "From late 2025 to today. The price falls from its October record, fees are at their lowest in ten years, blocks fill with tiny transactions, a minority wants filters in the rules, and fear of the quantum computer grows. And every ten minutes, a block. Up to December 2026 it is history; the 2028 halving is a simulated future."),
        film: Some("tail"),
        height: 921_312, net_hs: 9.500000e+20, growth_year: 1.3, fee_btc: 0.2, stale: 0.003, signal: (0.0, 0.0), max_speed: 100,
        goals: &[
            GoalDef { goal: Goal::Share(0.0001),
                title: l!("Alcanza el 0,01 % de la red", "Reach 0.01% of the network"),
                why: l!("Casi un zettahash por segundo compite contigo.", "Almost a zettahash per second competes with you.") },
            GoalDef { goal: Goal::Fees(0.03),
                title: l!("Reúne 0,03 BTC en comisiones", "Gather 0.03 BTC in fees"),
                why: l!("El futuro de la minería depende de ellas.", "The future of mining depends on them.") },
            GoalDef { goal: Goal::OwnBlocks(1),
                title: l!("Encuentra 1 bloque en esta era", "Find 1 block this era"),
                why: l!("En solitario o para tu pool: con tu cuota, cada uno tarda miles de bloques.", "Solo or for your pool: at your share, each one takes thousands of blocks.") },
            GoalDef { goal: Goal::Halving,
                title: l!("Llega al halving de 2028 (bloque 1.050.000)", "Reach the 2028 halving (block 1,050,000)"),
                why: l!("Futuro simulado: 3,125 → 1,5625 BTC, tal como fijan las reglas.", "Simulated future: 3.125 → 1.5625 BTC, exactly as the rules dictate.") },
        ],
        sources: &[("Bitcoin white paper §6 · Incentive", "https://bitcoin.org/bitcoin.pdf"),
            ("Bitcoin Core 30.0 · release notes", "https://bitcoincore.org/en/releases/30.0/"),
            ("Bitcoin Core · statement on transaction relay (6 Jun 2025)", "https://bitcoincore.org/en/2025/06/06/relay-statement/"),
            ("Bitcoin Core PR 28408 · the filter debate", "https://github.com/bitcoin/bitcoin/pull/28408"),
            ("Bitcoin Core 29.1 · 0.1 sat/vB", "https://bitcoincore.org/en/releases/29.1/"),
            ("Bitcoin Core PR 33106 · lower the minimum relay fee", "https://github.com/bitcoin/bitcoin/pull/33106"),
            ("Bitcoin Core 31.0 · cluster mempool", "https://bitcoincore.org/en/releases/31.0/"),
            ("Bitcoin Core 32.1 · release notes", "https://bitcoincore.org/en/releases/32.1/"),
            ("Crypto Briefing · fees of 2024, 2025 and 2026", "https://cryptobriefing.com/bitcoin-miners-lowest-transaction-fees-since-2011/"),
            ("Cointelegraph · fee share at a ten-year low", "https://cointelegraph.com/news/bitcoin-miners-earn-under-07-of-revenue-from-fees-in-new-10-year-low"),
            ("CoinDesk · the Runes revival (Jun 2026)", "https://www.coindesk.com/markets/2026/06/24/the-runes-revival-bitcoin-traffic-hits-a-two-year-high-as-transactions-blast-past-820-000"),
            ("Luxor Hashrate Index · hashprice at all-time lows", "https://hashrateindex.com/blog/hashprice-at-all-time-lows-so-far"),
            ("BIP-110 · Reduced Data Temporary Softfork", "https://github.com/bitcoin/bips/blob/master/bip-0110.mediawiki"),
            ("Jameson Lopp · BIP-110 post-mortem", "https://blog.lopp.net/bip-110-post-mortem/"),
            ("Bitcoin Knots 29.4.1 · release notes (BLAKE2b)", "https://github.com/bitcoinknots/bitcoin/blob/v29.4.1.knots20260508/doc/release-notes.md"),
            ("b10c · MARA's invalid block 809,478", "https://b10c.me/observations/07-invalid-block-809478"),
            ("CoinDesk · MARA sells 1.5 billion and turns to AI", "https://www.coindesk.com/markets/2026/05/12/bitcoin-miner-mara-sold-usd1-5-billion-of-bitcoin-as-it-shifts-toward-ai-infrastructure"),
            ("Bitcoin Magazine · Peter Todd joins MARA", "https://bitcoinmagazine.com/news/peter-todd-joins-mara-to-lead-slipstream"),
            ("CoinDesk · 3 Dec 2026, bitcoin below 53,000", "https://www.coindesk.com/markets/2026/12/03/live-updates-bitcoin-nosedives-below-usd53-000-as-quantum-fears-grip-crypto"),
            ("Bitcoin Magazine · post-quantum signatures, top priority", "https://bitcoinmagazine.com/news/bitcoin-developers-post-quantum-signatures"),
            ("ONCD, NSA and CISA · cryptography statement (2 Dec 2026)", "https://www.whitehouse.gov/wp-content/uploads/2026/12/Encryption-Statement.pdf"),
            ("OpenAI and Anthropic · cryptography statement (5 Dec 2026)", "https://openai.com/index/joint-statement-recent-advances-cryptography/"),
            ("BIP-360 · Pay-to-Merkle-Root", "https://github.com/bitcoin/bips/blob/master/bip-0360.mediawiki"),
            ("BIP-361 · legacy signature sunset", "https://github.com/bitcoin/bips/blob/master/bip-0361.mediawiki"),
            ("Chaincode Labs · Bitcoin and quantum computing", "https://chaincode.com/bitcoin-post-quantum.pdf"),
            ("Google Quantum AI · March 2026 estimate", "https://research.google/blog/safeguarding-cryptocurrency-by-disclosing-quantum-vulnerabilities-responsibly/"),
            ("mempool.space · difficulty adjustments", "https://mempool.space/api/v1/mining/difficulty-adjustments")],
    },
];

pub fn era_end_height(e: &EraDef) -> Option<u64> {
    e.goals.iter().filter_map(|g| if let Goal::Height(h) = g.goal { Some(h) } else { None }).max()
}
pub fn first_mainnet_era() -> usize {
    ERAS.iter().position(|e| e.kind == Kind::Main).unwrap_or(0)
}
pub fn era_index(id: &str) -> Option<usize> {
    ERAS.iter().position(|e| e.id == id)
}

// ---------------------------------------------------------------------------
// Hardware. Hash rates and power use are realistic for each generation; lot
// sizes grow with the network so the number of purchases stays playable.
// Prices in BTC are derived in `economy.rs` from each era's block economics.
// ---------------------------------------------------------------------------
pub struct HwDef {
    pub id: &'static str,
    pub name: L,
    pub note: L,
    pub era: usize,
    /// H/s per machine.
    pub hs: f64,
    /// Watts per machine.
    pub watts: f64,
    /// Machines per purchase.
    pub lot: u32,
}

pub static HARDWARE: &[HwDef] = &[
    HwDef { id: "cpu", name: l!("PC de sobremesa", "Desktop PC"), note: l!("CPU de doble núcleo con Windows · 2009", "Dual-core CPU running Windows · 2009"),
        era: 6, hs: 1.5e6, watts: 90.0, lot: 1 },
    HwDef { id: "quad", name: l!("Torre de 4 núcleos", "Quad-core tower"), note: l!("Más núcleos, más nonces a la vez", "More cores, more nonces at once"),
        era: 6, hs: 6.0e6, watts: 130.0, lot: 1 },
    HwDef { id: "gpu", name: l!("Tarjeta gráfica", "Graphics card"), note: l!("Primeros mineros GPU de 2010 · ~25 MH/s", "The first GPU miners of 2010 · ~25 MH/s"),
        era: 7, hs: 2.5e7, watts: 180.0, lot: 1 },
    HwDef { id: "gpurig", name: l!("Equipo de 6 GPU", "6-GPU rig"), note: l!("Marco abierto y ventiladores", "Open frame and fans"),
        era: 10, hs: 1.8e9, watts: 1100.0, lot: 30 },
    HwDef { id: "fpga", name: l!("Placa FPGA", "FPGA board"), note: l!("Lógica reconfigurable · mucho más eficiente", "Reconfigurable logic · far more efficient"),
        era: 11, hs: 8.0e8, watts: 40.0, lot: 200 },
    HwDef { id: "asic1", name: l!("ASIC de 1.ª generación", "First-gen ASIC"), note: l!("Chip solo para SHA-256 · 2013", "SHA-256-only chip · 2013"),
        era: 14, hs: 6.0e10, watts: 620.0, lot: 30 },
    HwDef { id: "asic16", name: l!("ASIC de 16 nm", "16 nm ASIC"), note: l!("~14 TH/s por máquina", "~14 TH/s per machine"),
        era: 15, hs: 1.4e13, watts: 1350.0, lot: 200 },
    HwDef { id: "asic7", name: l!("ASIC de 7 nm", "7 nm ASIC"), note: l!("~95 TH/s por máquina", "~95 TH/s per machine"),
        era: 17, hs: 9.5e13, watts: 3250.0, lot: 1500 },
    HwDef { id: "asic5", name: l!("ASIC de 5 nm", "5 nm ASIC"), note: l!("~200 TH/s por máquina", "~200 TH/s per machine"),
        era: 19, hs: 2.0e14, watts: 3500.0, lot: 3500 },
    HwDef { id: "asic3", name: l!("ASIC de 3 nm", "3 nm ASIC"), note: l!("~300 TH/s por máquina", "~300 TH/s per machine"),
        era: 20, hs: 3.0e14, watts: 3300.0, lot: 4000 },
];

/// Electrical capacity of the player's site, unlocked from the FPGA era.
pub struct PowerDef {
    pub name: L,
    pub watts: f64,
    /// Price in "price index" units of the era when it is bought.
    pub cost: f64,
    /// First chapter in which a site this size makes sense.
    pub era: usize,
}
pub const POWER_ERA: usize = 11;
// Each size arrives with the generation of machines that needs it, and is
// sized (from runs of the pacing bot) to hold what that generation takes
// to meet the chapter's goals, with little to spare: the old machines have
// to go. The site feeds the most efficient machines first.
pub static POWER: &[PowerDef] = &[
    PowerDef { name: l!("Garaje", "Garage"), watts: 6.0e3, cost: 0.0, era: 0 },
    PowerDef { name: l!("Local alquilado", "Rented unit"), watts: 25.0e3, cost: 0.6, era: 11 },
    PowerDef { name: l!("Nave pequeña", "Small warehouse"), watts: 100.0e3, cost: 1.5, era: 14 },
    PowerDef { name: l!("Nave industrial", "Industrial hall"), watts: 600.0e3, cost: 3.0, era: 15 },
    PowerDef { name: l!("Granja de contenedores", "Container farm"), watts: 4.5e6, cost: 8.0, era: 16 },
    PowerDef { name: l!("Campus de 12 MW", "12 MW campus"), watts: 12.0e6, cost: 12.0, era: 20 },
];

// ---------------------------------------------------------------------------
// Clock speeds. ×1 is the default; faster clocks are bought once with BTC.
// They make simulated time pass faster. They never change the target, the
// retarget window, hash rates or rewards.
// ---------------------------------------------------------------------------
pub struct SpeedDef {
    pub x: u32,
    pub era: usize,
    /// Price in price-index units of the era when it is bought.
    pub cost: f64,
}
pub static SPEEDS: &[SpeedDef] = &[
    SpeedDef { x: 1, era: 0, cost: 0.0 },
    SpeedDef { x: 2, era: 5, cost: 0.05 },
    SpeedDef { x: 5, era: 5, cost: 0.5 },
    SpeedDef { x: 10, era: 5, cost: 0.9 },
    SpeedDef { x: 20, era: 12, cost: 2.5 },
    SpeedDef { x: 50, era: 16, cost: 3.5 },
    SpeedDef { x: 100, era: 19, cost: 5.0 },
];

// ---------------------------------------------------------------------------
// Research: each item states its requirement and its exact effect.
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Req {
    None,
    /// Emails delivered in this era at the given difficulty.
    Mail(u64, u32),
    Replay,
    ChainLen(u32),
    /// Blocks mined in the fast-computer chapter.
    RushBlocks(u64),
    /// Block intervals tried.
    TempoTried(u32),
    LabFast(u32),
    OwnBlocks(u64),
    Stale(u64),
    Research(&'static str),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Effect {
    /// Lab stamper / miner rate (attempts per second), added.
    LabRate(f64),
    /// Multiplies the lab stamper rate.
    LabMult(f64),
    /// Multiplies the workshop computer in the fast-computer chapter.
    RushMult(f64),
    /// The ten-minute target is set.
    TenMinutes,
    Retarget,
    /// Multiplies the hash rate of all mainnet hardware.
    HashMult(f64),
    /// Multiplies the stale probability.
    Stale(f64),
    /// Multiplies fees in your blocks.
    Fees(f64),
    /// Multiplies the watts used by every machine.
    Watts(f64),
    /// Your blocks signal for the active soft fork.
    Signal,
    /// Raises the overclock ceiling (fraction).
    Overclock(f64),
    /// Rejects the August 2010 overflow transaction.
    Patch,
    /// Mine other SHA-256 chains with the same hashes.
    Merged,
    /// Sell merged-mining coins for BTC as soon as they become spendable.
    AutoDump,
    /// Find the numbered satoshis of the ordinals handbook in your coinbases.
    SatIndex,
    /// Also the marketplace categories (black, alpha, omega).
    SatExotic,
    /// Claim your own blocks as Bitmap parcels.
    Bitmap,
    /// The miner runs outside the node: node and miners fail separately.
    ExtMiner,
    /// Restarts a crashed node within a minute; unlocks per-device watchdogs.
    Watchdog,
    /// Multiplies the work lost between you and your pool.
    PoolLink(f64),
    /// Minutes a watchdog takes to bring something back (the lowest wins).
    WatchdogDelay(f64),
    /// Multiplies the mean time between node crashes.
    NodeStable(f64),
    /// Multiplies the mean time between miner faults.
    MinerStable(f64),
    /// A battery keeps the node up and shuts the miners down cleanly, so
    /// everything comes back by itself when the power returns.
    Ups,
    /// The farm keeps mining through a power cut.
    Generator,
    /// Multiplies the mean time between internet outages.
    NetStable(f64),
    /// Multiplies how long an internet outage lasts.
    NetShort(f64),
    /// A second connection takes over: an outage no longer stops you.
    NetBackup,
    /// Spreading the word: multiplies the other miners of 2009.
    Popular(f64),
    /// Start mining on a new block's header before the block itself has
    /// arrived: a block of yours found within this many seconds of the last
    /// one is empty and pays no fees.
    HeaderFirst(f64),
    /// Multiplies hardware prices (an easier way to turn coins into machines).
    Hardware(f64),
    /// Your coins are in a wallet whose keys only you hold: what happens to
    /// an exchange no longer happens to you.
    Custody,
    /// Multiplies how long unsold merged-mined coins keep their value.
    BagLife(f64),
    /// Opens Bitcoin staking (More → Staking).
    Staking,
    /// Multiplies what your pool pays you (payouts without on-chain costs).
    PoolPay(f64),
}
pub struct ResearchDef {
    pub id: &'static str,
    pub era: usize,
    pub title: L,
    pub effect_text: L,
    pub req: Req,
    pub req_text: L,
    /// Price in price-index units (0 = free; labs are always free).
    pub cost: f64,
    pub effect: &'static [Effect],
}
pub static RESEARCH: &[ResearchDef] = &[
    ResearchDef { id: "stamper", era: 0, title: l!("Selladora automática", "Automatic stamper"),
        effect_text: l!("Prueba 6 sellos por segundo sin tocar.", "Tries 6 stamps per second on its own."),
        req: Req::Mail(2, MAIL_EASY_BITS), req_text: l!("Envía 2 correos.", "Send 2 emails."), cost: 0.0, effect: &[Effect::LabRate(6.0)] },
    ResearchDef { id: "tightloop", era: 0, title: l!("Bucle optimizado", "Tight loop"),
        effect_text: l!("La selladora va el doble de rápido.", "The stamper runs twice as fast."),
        req: Req::Mail(4, MAIL_HARD_BITS), req_text: l!("Entrega 4 correos con el filtro estricto.", "Deliver 4 emails under the strict filter."), cost: 0.0, effect: &[Effect::LabMult(2.0)] },
    ResearchDef { id: "secondpc", era: 0, title: l!("Segundo PC", "Second PC"),
        effect_text: l!("+6 sellos por segundo.", "+6 stamps per second."),
        req: Req::Mail(8, MAIL_HARD_BITS), req_text: l!("Entrega 8 correos con el filtro estricto.", "Deliver 8 emails under the strict filter."), cost: 0.0, effect: &[Effect::LabRate(6.0)] },
    ResearchDef { id: "nonces", era: 1, title: l!("Rangos de nonce", "Nonce ranges"),
        effect_text: l!("Tus dos PC prueban nonces distintos: ×2 intentos útiles.", "Your two PCs try different nonces: ×2 useful attempts."),
        req: Req::ChainLen(2), req_text: l!("Encadena 2 bloques.", "Chain 2 blocks."), cost: 0.0, effect: &[Effect::LabMult(2.0)] },
    ResearchDef { id: "cpu2", era: 2, title: l!("Procesador nuevo", "New processor"),
        effect_text: l!("El ordenador del taller prueba el doble de nonces por segundo.", "The workshop computer tries twice as many nonces per second."),
        req: Req::RushBlocks(4), req_text: l!("Mina 4 bloques con el equipo viejo.", "Mine 4 blocks with the old machine."), cost: 0.0, effect: &[Effect::RushMult(2.0)] },
    ResearchDef { id: "cores", era: 2, title: l!("Todos los núcleos a la vez", "Every core at once"),
        effect_text: l!("Cada núcleo busca en su propio rango de nonces: ×2.", "Each core searches its own nonce range: ×2."),
        req: Req::RushBlocks(14), req_text: l!("Mina 14 bloques en este capítulo.", "Mine 14 blocks in this chapter."), cost: 0.0, effect: &[Effect::RushMult(2.0)] },
    ResearchDef { id: "tuned", era: 2, title: l!("Código afinado a mano", "Hand-tuned code"),
        effect_text: l!("El bucle de hash reescrito para esta máquina: ×2.", "The hash loop rewritten for this machine: ×2."),
        req: Req::RushBlocks(34), req_text: l!("Mina 34 bloques en este capítulo.", "Mine 34 blocks in this chapter."), cost: 0.0, effect: &[Effect::RushMult(2.0)] },
    ResearchDef { id: "pushed", era: 2, title: l!("Reloj forzado y más ventilación", "Pushed clock and more cooling"),
        effect_text: l!("El procesador por encima de su velocidad de fábrica: ×2.", "The processor above its factory speed: ×2."),
        req: Req::RushBlocks(74), req_text: l!("Mina 74 bloques en este capítulo.", "Mine 74 blocks in this chapter."), cost: 0.0, effect: &[Effect::RushMult(2.0)] },
    ResearchDef { id: "tenmin", era: 3, title: l!("Objetivo: 10 minutos", "Target: 10 minutes"),
        effect_text: l!("La red buscará un bloque cada 10 minutos de media.", "The network will aim for one block every 10 minutes on average."),
        req: Req::TempoTried(4), req_text: l!("Prueba los 4 intervalos.", "Try all 4 intervals."), cost: 0.0, effect: &[Effect::TenMinutes] },
    ResearchDef { id: "retarget", era: 4, title: l!("Regla de reajuste", "Retarget rule"),
        effect_text: l!("Cada 20 bloques: dificultad × (200 s ÷ tiempo real de la ventana).", "Every 20 blocks: difficulty × (200 s ÷ the window's actual time)."),
        req: Req::LabFast(20), req_text: l!("Observa 20 bloques sin reajuste.", "Watch 20 blocks without a retarget."), cost: 0.0, effect: &[Effect::Retarget] },
    ResearchDef { id: "priority", era: 5, title: l!("Dejar el PC solo para minar", "Leave the PC to mine alone"),
        effect_text: l!("Cierras todo lo demás y le das al minero la prioridad del procesador: +15 % de hash.", "You close everything else and give the miner the processor's priority: +15% hash rate."),
        req: Req::OwnBlocks(1), req_text: l!("Mina 1 bloque en esta era.", "Mine 1 block this era."), cost: 0.02, effect: &[Effect::HashMult(1.15)] },
    ResearchDef { id: "build", era: 5, title: l!("Compilar el programa optimizado", "Build the program optimised"),
        effect_text: l!("Compilas tú mismo el código con las optimizaciones para tu procesador: +20 % de hash.", "You compile the code yourself with the optimisations for your processor: +20% hash rate."),
        req: Req::Research("priority"), req_text: l!("Investiga «Dejar el PC solo para minar».", "Research «Leave the PC to mine alone»."), cost: 0.05, effect: &[Effect::HashMult(1.2)] },
    ResearchDef { id: "announce", era: 5, title: l!("Difusión: anunciarlo en la lista de criptografía", "Word of mouth: announce it on the cryptography list"),
        effect_text: l!("Llegan los primeros curiosos: +25 % de otros mineros. Con la dificultad en 1 no te quitan ni un bloque; la red saca más bloques y es más difícil de atacar.", "The first curious people arrive: +25% other miners. At difficulty 1 they cost you not one block; the network produces more blocks and is harder to attack."),
        req: Req::OwnBlocks(1), req_text: l!("Mina 1 bloque en esta era.", "Mine 1 block this era."), cost: 0.0, effect: &[Effect::Popular(1.25)] },
    ResearchDef { id: "sendhal", era: 5, title: l!("Difusión: enviar bitcoin a alguien para que lo pruebe", "Word of mouth: send bitcoin to someone to try it"),
        effect_text: l!("Un pago de verdad convence más que un documento: +25 % de otros mineros.", "A real payment convinces more than a paper does: +25% other miners."),
        req: Req::OwnBlocks(3), req_text: l!("Mina 3 bloques en esta era.", "Mine 3 blocks this era."), cost: 0.0, effect: &[Effect::Popular(1.25)] },
    ResearchDef { id: "forum", era: 5, title: l!("Difusión: abrir un sitio y un foro del proyecto", "Word of mouth: open a site and a forum for the project"),
        effect_text: l!("Un lugar donde preguntar, descargar y discutir: +25 % de otros mineros.", "A place to ask, download and argue: +25% other miners."),
        req: Req::OwnBlocks(8), req_text: l!("Mina 8 bloques en esta era.", "Mine 8 blocks this era."), cost: 0.0, effect: &[Effect::Popular(1.25)] },
    ResearchDef { id: "overclock", era: 5, title: l!("Overclock manual", "Manual overclock"),
        effect_text: l!("Tus toques pueden subir el rendimiento hasta +40 %.", "Your taps can push performance up to +40%."),
        req: Req::OwnBlocks(1), req_text: l!("Mina 1 bloque en esta era.", "Mine 1 block this era."), cost: 0.03, effect: &[Effect::Overclock(0.40)] },
    ResearchDef { id: "sse2", era: 8, title: l!("Minero SSE2", "SSE2 miner"),
        effect_text: l!("Instrucciones vectoriales: +30 % de hash en todo tu equipo.", "Vector instructions: +30% hash rate on all your hardware."),
        req: Req::OwnBlocks(6), req_text: l!("Mina 6 bloques en esta era.", "Mine 6 blocks this era."), cost: 0.4, effect: &[Effect::HashMult(1.3)] },
    ResearchDef { id: "extminer", era: 7, title: l!("Minero externo (getwork)", "External miner (getwork)"),
        effect_text: l!("El minero sale del nodo y va más fino: ×1,25 H/s. A cambio hay dos cosas que pueden caerse: el nodo y cada tipo de minero.", "The miner leaves the node and runs leaner: ×1.25 H/s. In exchange two things can go down: the node and each kind of miner."),
        req: Req::OwnBlocks(3), req_text: l!("Mina 3 bloques en esta era.", "Mine 3 blocks this era."), cost: 0.3, effect: &[Effect::ExtMiner, Effect::HashMult(1.25)] },
    ResearchDef { id: "router", era: 6, title: l!("Router en condiciones y cable", "A proper router, and a cable"),
        effect_text: l!("Fuera el wifi y el router que regala la operadora: los cortes de internet pasan la mitad de veces.", "No more wifi and no more free router from the provider: internet outages happen half as often."),
        req: Req::None, req_text: l!("", ""), cost: 0.15, effect: &[Effect::NetStable(2.0)] },
    ResearchDef { id: "linux", era: 6, title: l!("Migrar el nodo a Linux", "Move the node to Linux"),
        effect_text: l!("Bitcoin 0.2 ya funciona en Linux. Tu nodo deja el PC con Windows: se cae la mitad de veces.", "Bitcoin 0.2 now runs on Linux. Your node leaves the Windows PC: it crashes half as often."),
        req: Req::None, req_text: l!("", ""), cost: 0.2, effect: &[Effect::NodeStable(2.0)] },
    ResearchDef { id: "opencl", era: 7, title: l!("Kernel OpenCL afinado", "Tuned OpenCL kernel"),
        effect_text: l!("+25 % de hash en todo tu equipo.", "+25% hash rate on all your hardware."),
        req: Req::OwnBlocks(6), req_text: l!("Mina 6 bloques en esta era.", "Mine 6 blocks this era."), cost: 0.8, effect: &[Effect::HashMult(1.25)] },
    ResearchDef { id: "watchdog", era: 7, title: l!("Watchdog del nodo", "Node watchdog"),
        effect_text: l!("Un script casero vigila el nodo y lo vuelve a arrancar: tarda unos 30 minutos simulados en darse cuenta y resincronizar. Permite comprar un watchdog para cada tipo de minero.", "A home-made script watches the node and starts it again: it takes about 30 simulated minutes to notice and resync. Lets you buy a watchdog for each kind of miner."),
        req: Req::Research("extminer"), req_text: l!("Investiga «Minero externo».", "Research «External miner»."), cost: 0.5, effect: &[Effect::Watchdog, Effect::WatchdogDelay(30.0)] },
    ResearchDef { id: "ups", era: 7, title: l!("Batería de emergencia (SAI)", "Emergency battery (UPS)"),
        effect_text: l!("En un apagón, el nodo aguanta y los mineros se apagan con orden. Cuando vuelve la luz, todo arranca solo.", "In a power cut the node holds on and the miners shut down in order. When the power returns, everything starts by itself."),
        req: Req::None, req_text: l!("", ""), cost: 0.5, effect: &[Effect::Ups] },
    ResearchDef { id: "patch", era: 8, title: l!("Parche 0.3.10", "Patch 0.3.10"),
        effect_text: l!("Tu nodo rechaza transacciones cuyas salidas se desbordan o superan los 21 millones: minas en la cadena corregida.", "Your node rejects transactions whose outputs overflow or exceed 21 million: you mine on the corrected chain."),
        req: Req::None, req_text: l!("Nada: es urgente.", "Nothing: it is urgent."), cost: 0.0, effect: &[Effect::Patch] },
    ResearchDef { id: "release", era: 10, title: l!("Versión 0.3.20, sin Satoshi", "Version 0.3.20, without Satoshi"),
        effect_text: l!("La primera versión que no anuncia Satoshi, con arreglos de quienes mantienen ahora el código: el nodo se cuelga un 25 % menos.", "The first release not announced by Satoshi, with fixes by those who now maintain the code: the node hangs 25% less often."),
        req: Req::None, req_text: l!("Nada: la decisión es tuya.", "Nothing: the decision is yours."), cost: 0.0, effect: &[Effect::NodeStable(1.25)] },
    ResearchDef { id: "backuppool", era: 10, title: l!("Pool de reserva", "Backup pool"),
        effect_text: l!("Un segundo pool apuntado en tus mineros: si el primero deja de responder, se pasan solos al otro en vez de quedarse parados. Minando en pool pierdes un 20 % menos de trabajo.", "A second pool listed in your miners: if the first stops answering, they move to the other by themselves instead of standing idle. Mining in a pool you lose 20% less work."),
        req: Req::None, req_text: l!("", ""), cost: 0.4, effect: &[Effect::PoolLink(0.8)] },
    ResearchDef { id: "exchange", era: 9, title: l!("Cuenta en Mt. Gox", "An account at Mt. Gox"),
        effect_text: l!("Vender monedas deja de ser quedar con alguien del foro: el hardware te cuesta un 5 % menos. Lo que dejas allí lo guarda el exchange, no tú.", "Selling coins stops meaning a deal with someone from the forum: hardware costs you 5% less. What you leave there is kept by the exchange, not by you."),
        req: Req::None, req_text: l!("", ""), cost: 0.2, effect: &[Effect::Hardware(0.95)] },
    ResearchDef { id: "selfcustody", era: 12, title: l!("Tus claves, tus bitcoin", "Your keys, your bitcoin"),
        effect_text: l!("Retiras a un monedero cuyas claves solo tienes tú. Lo que le pase a un exchange ya no te alcanza.", "You withdraw to a wallet whose keys only you hold. Whatever happens to an exchange no longer reaches you."),
        req: Req::None, req_text: l!("", ""), cost: 0.3, effect: &[Effect::Custody] },
    ResearchDef { id: "tetherpay", era: 15, title: l!("Pagar en dólares digitales (USDT)", "Paying in digital dollars (USDT)"),
        effect_text: l!("Los fabricantes cobran en dólares. Pagarles en USDT te ahorra cambios y esperas: el hardware te cuesta un 3 % menos.", "Makers charge in dollars. Paying them in USDT saves you conversions and waiting: hardware costs you 3% less."),
        req: Req::None, req_text: l!("", ""), cost: 0.5, effect: &[Effect::Hardware(0.97)] },
    ResearchDef { id: "atomicswap", era: 16, title: l!("Intercambios atómicos", "Atomic swaps"),
        effect_text: l!("Cambias las monedas de otras cadenas por bitcoin sin exchange y sin prisa: lo que no vendes tarda el doble en perder valor.", "You swap coins of other chains for bitcoin with no exchange and no hurry: what you do not sell takes twice as long to lose value."),
        req: Req::Research("merged"), req_text: l!("Investiga «Minería fusionada».", "Research «Merged mining»."), cost: 0.6, effect: &[Effect::BagLife(2.0)] },
    ResearchDef { id: "usdtrgb", era: 20, title: l!("USDT de vuelta en Bitcoin (RGB · Utexo)", "USDT back on Bitcoin (RGB · Utexo)"),
        effect_text: l!("Anunciado y aún sin estrenar en la red principal. Si llega, cada transferencia ancla un compromiso en una transacción de Bitcoin: +2 % de comisiones en tus bloques.", "Announced and not yet live on mainnet. If it arrives, each transfer anchors a commitment in a Bitcoin transaction: +2% fees in your blocks."),
        req: Req::None, req_text: l!("", ""), cost: 0.8, effect: &[Effect::Fees(1.02)] },
    ResearchDef { id: "subsat", era: 20, title: l!("Aceptar 0,1 sat/vB", "Accepting 0.1 sat/vB"),
        effect_text: l!("Tu nodo admite y mina transacciones desde una décima de satoshi por byte virtual, como ya hace casi todo el hash. Mejor cobrar poco que dejar el bloque a medias: +4 % de comisiones en tus bloques.", "Your node accepts and mines transactions from a tenth of a satoshi per virtual byte, as nearly all the hash rate already does. Better to charge little than leave the block half empty: +4% fees in your blocks."),
        req: Req::None, req_text: l!("", ""), cost: 0.3, effect: &[Effect::Fees(1.04)] },
    ResearchDef { id: "cluster", era: 20, title: l!("Bitcoin Core 31: cluster mempool", "Bitcoin Core 31: cluster mempool"),
        effect_text: l!("La mempool ordena las transacciones por lo que pagan en grupo. Tus plantillas se acercan a la mejor posible: +5 % de comisiones en tus bloques.", "The mempool orders transactions by what they pay as a group. Your templates get closer to the best possible one: +5% fees in your blocks."),
        req: Req::Research("subsat"), req_text: l!("Acepta antes las transacciones de 0,1 sat/vB.", "Accept 0.1 sat/vB transactions first."), cost: 0.6, effect: &[Effect::Fees(1.05)] },
    ResearchDef { id: "lnchannel", era: 16, title: l!("Abrir canales Lightning", "Opening Lightning channels"),
        effect_text: l!("Bloqueas bitcoin en una salida de dos firmas con un proveedor y os pagáis fuera de la cadena, al instante; a la cadena solo van la apertura y el cierre. Tus compras pequeñas y frecuentes dejan de pagar comisión una a una: el hardware te cuesta un 2 % menos.", "You lock bitcoin in a two-signature output with a supplier and pay each other off the chain, instantly; only the opening and the closing go on-chain. Your small, frequent purchases stop paying a fee one by one: hardware costs you 2% less."),
        req: Req::Research("segwit"), req_text: l!("Construye plantillas SegWit y llega a marzo de 2018 (bloque 513.500): la primera versión de lnd para la red principal.", "Build SegWit templates and reach March 2018 (block 513,500): the first lnd release for mainnet."), cost: 0.5, effect: &[Effect::Hardware(0.98)] },
    ResearchDef { id: "anchors", era: 17, title: l!("Minar cierres con salida ancla", "Mining closes with anchor outputs"),
        effect_text: l!("Un canal que se cierra a la fuerza lleva la comisión que se pactó hace días. Las salidas ancla dejan que un hijo pague por el padre; tu plantilla valora la pareja entera y no descarta al padre por barato: +2 % de comisiones en tus bloques.", "A channel that is force-closed carries the fee agreed days ago. Anchor outputs let a child pay for its parent; your template values the pair as a whole and does not drop the parent for being cheap: +2% fees in your blocks."),
        req: Req::None, req_text: l!("Llega a enero de 2021 (bloque 667.000): los canales con ancla pasan a ser lo normal.", "Reach January 2021 (block 667,000): anchor channels become the norm."), cost: 0.5, effect: &[Effect::Fees(1.02)] },
    ResearchDef { id: "lnpayout", era: 19, title: l!("Cobrar del pool por Lightning", "Pool payouts over Lightning"),
        effect_text: l!("Tu pool te paga por Lightning en vez de con una transacción en la cadena: sin mínimo y sin comisión de retirada. Para un minero pequeño es dejar de regalar parte de cada cobro: +1 % en lo que te paga el pool.", "Your pool pays you over Lightning instead of with an on-chain transaction: no minimum and no withdrawal fee. For a small miner it means no longer giving away part of each payout: +1% on what the pool pays you."),
        req: Req::Research("lnchannel"), req_text: l!("Ten canales Lightning y llega a febrero de 2024 (bloque 831.000): el primer pool que paga por Lightning.", "Have Lightning channels and reach February 2024 (block 831,000): the first pool to pay over Lightning."), cost: 0.4, effect: &[Effect::PoolPay(1.01)] },
    ResearchDef { id: "relay", era: 14, title: l!("Red de retransmisión", "Relay network"),
        effect_text: l!("Tus bloques llegan antes: ×0,3 bloques huérfanos.", "Your blocks arrive sooner: ×0.3 stale blocks."),
        req: Req::None, req_text: l!("", ""), cost: 0.6, effect: &[Effect::Stale(0.3)] },
    ResearchDef { id: "leased", era: 10, title: l!("Línea de empresa", "Business line"),
        effect_text: l!("Una conexión con contrato de servicio: los cortes pasan un tercio de veces y duran la mitad, porque el técnico viene el mismo día.", "A connection with a service contract: outages happen a third as often and last half as long, because the engineer comes the same day."),
        req: Req::Research("router"), req_text: l!("Investiga «Router en condiciones y cable».", "Research «A proper router, and a cable»."), cost: 0.6, effect: &[Effect::NetStable(3.0), Effect::NetShort(0.5)] },
    ResearchDef { id: "watchdog2", era: 10, title: l!("Watchdog con arranque afinado", "Watchdog with a tuned start"),
        effect_text: l!("Detecta antes el cuelgue y arranca sin revisar toda la cadena: los watchdogs tardan 10 minutos en vez de 30.", "It spots the hang sooner and starts without rechecking the whole chain: watchdogs take 10 minutes instead of 30."),
        req: Req::Research("watchdog"), req_text: l!("Investiga «Watchdog del nodo».", "Research «Node watchdog»."), cost: 0.6, effect: &[Effect::WatchdogDelay(10.0)] },
    ResearchDef { id: "airflow", era: 10, title: l!("Ventilación y filtros de polvo", "Airflow and dust filters"),
        effect_text: l!("Máquinas más frescas y limpias: los mineros fallan la mitad de veces.", "Cooler, cleaner machines: miners fail half as often."),
        req: Req::Research("extminer"), req_text: l!("Investiga «Minero externo».", "Research «External miner»."), cost: 0.5, effect: &[Effect::MinerStable(2.0)] },
    ResearchDef { id: "generator", era: 11, title: l!("Generador de emergencia", "Backup generator"),
        effect_text: l!("Si se va la luz, el generador arranca y la granja sigue minando.", "If the power goes out, the generator starts and the farm keeps mining."),
        req: Req::Research("ups"), req_text: l!("Investiga «Batería de emergencia».", "Research «Emergency battery»."), cost: 2.0, effect: &[Effect::Generator] },
    ResearchDef { id: "undervolt", era: 11, title: l!("Bajar el voltaje", "Undervolting"),
        effect_text: l!("−20 % de consumo en todas tus máquinas.", "−20% power use on all your machines."),
        req: Req::OwnBlocks(2), req_text: l!("Encuentra 2 bloques en esta era (en solitario o para tu pool).", "Find 2 blocks this era (solo or for your pool)."), cost: 1.0, effect: &[Effect::Watts(0.8)] },
    ResearchDef { id: "merged", era: 9, title: l!("Minería fusionada (AuxPoW)", "Merged mining (AuxPoW)"),
        effect_text: l!("Tus mismos hashes podrán encontrar bloques en otras cadenas SHA-256, aunque no encuentres uno de Bitcoin. En pool solo cobras las cadenas que reparta; las monedas obtenidas se pueden vender por BTC. Es la idea de diciembre de 2010; todavía no da nada, porque la primera cadena que la usa, Namecoin, no la activa hasta el bloque 150.000 (octubre de 2011).", "Your same hashes can find blocks on other SHA-256 chains without finding a Bitcoin block. In a pool, you receive only the chains it shares; the coins earned can be sold for BTC. This is the idea of December 2010; it pays nothing yet, because the first chain to use it, Namecoin, does not switch it on until block 150,000 (October 2011)."),
        req: Req::OwnBlocks(1), req_text: l!("Encuentra 1 bloque en esta era (en solitario o para tu pool).", "Find 1 block this era (solo or for your pool)."), cost: 0.6, effect: &[Effect::Merged] },
    ResearchDef { id: "auxnodes", era: 11, title: l!("Nodos podados de altcoins", "Pruned altcoin nodes"),
        effect_text: l!("Necesarios para minar cadenas auxiliares en solitario. Descargan y validan sus cadenas, conservan pocos bloques y funcionan en segundo plano con watchdog automático, sin avisos ni mantenimiento manual. En pool los pone el operador. Es una simplificación del juego, no una función histórica de todos los nodos de 2011.", "Required to mine auxiliary chains solo. They download and validate their chains, retain few blocks and run in the background with an automatic watchdog, without alerts or manual maintenance. In a pool, the operator provides them. This is a game simplification, not a historical feature of every 2011 node."),
        req: Req::Research("merged"), req_text: l!("Investiga minería fusionada y espera a Namecoin (bloque 150.000).", "Research merged mining and wait for Namecoin (block 150,000)."), cost: 0.4, effect: &[] },
    ResearchDef { id: "autodump", era: 11, title: l!("Autodumpeador", "Auto-dumper"),
        effect_text: l!("Vende por BTC las recompensas auxiliares en cuanto están disponibles: no pierden valor esperando en la cartera.", "Sells auxiliary rewards for BTC as soon as they are available: they lose no value waiting in the wallet."),
        req: Req::Research("merged"), req_text: l!("Investiga la minería fusionada y ten ya alguna cadena fusionada que minar (desde el bloque 150.000).", "Research merged mining and have a merged chain to mine (from block 150,000)."), cost: 1.0, effect: &[Effect::AutoDump] },
    ResearchDef { id: "electrum", era: 11, title: l!("Cartera ligera: Electrum", "Light wallet: Electrum"),
        effect_text: l!("Guardas y mueves tus BTC desde una cartera aparte, con frase semilla, en vez de usar el nodo que mina. El nodo, con menos cosas que hacer, se cae un 20 % menos.", "You keep and move your BTC from a separate wallet, with a seed phrase, instead of the node that mines. The node, with less to do, crashes 20% less often."),
        req: Req::None, req_text: l!("", ""), cost: 0.3, effect: &[Effect::NodeStable(1.2)] },
    ResearchDef { id: "stratum", era: 12, title: l!("Stratum", "Stratum"),
        effect_text: l!("Conexión permanente con el pool: se pierde un 40 % menos de trabajo cuando minas en pool.", "A permanent connection to the pool: 40% less work is lost when you mine in a pool."),
        req: Req::None, req_text: l!("", ""), cost: 0.8, effect: &[Effect::PoolLink(0.6)] },
    ResearchDef { id: "server", era: 12, title: l!("Nodo en un servidor dedicado", "Node on a dedicated server"),
        effect_text: l!("Memoria con corrección de errores, discos duplicados y nada más instalado: el nodo se cae un 50 % menos.", "Error-correcting memory, mirrored disks and nothing else installed: the node crashes 50% less often."),
        req: Req::Research("linux"), req_text: l!("Investiga «Migrar el nodo a Linux».", "Research «Move the node to Linux»."), cost: 0.8, effect: &[Effect::NodeStable(1.5)] },
    ResearchDef { id: "gbt", era: 12, title: l!("getblocktemplate (BIP 22)", "getblocktemplate (BIP 22)"),
        effect_text: l!("Tu nodo te da la plantilla del bloque y tú decides qué transacciones entran, en vez de recibir trabajo cerrado: +6 % de comisiones en tus bloques.", "Your node hands you the block template and you decide which transactions go in, instead of receiving sealed work: +6% fees in your blocks."),
        req: Req::None, req_text: l!("", ""), cost: 0.5, effect: &[Effect::Fees(1.06)] },
    ResearchDef { id: "downgrade", era: 13, title: l!("Volver a la versión 0.7", "Go back to version 0.7"),
        effect_text: l!("Tu nodo vuelve a aceptar solo los bloques que la 0.7 entiende: minas en la cadena que seguirá toda la red.", "Your node again accepts only blocks that 0.7 understands: you mine on the chain the whole network will follow."),
        req: Req::None, req_text: l!("Nada: es urgente.", "Nothing: it is urgent."), cost: 0.0, effect: &[Effect::Patch] },
    ResearchDef { id: "failover", era: 14, title: l!("Segunda conexión de respaldo", "A second, backup connection"),
        effect_text: l!("Otra línea por otro camino, de otra operadora. Si la principal cae, la segunda toma el relevo sola: un corte de internet ya no te para.", "Another line by another route, from another provider. If the main one drops, the second takes over by itself: an internet outage no longer stops you."),
        req: Req::Research("leased"), req_text: l!("Investiga «Línea de empresa».", "Research «Business line»."), cost: 1.5, effect: &[Effect::NetBackup] },
    ResearchDef { id: "firmware", era: 14, title: l!("Firmware con autoajuste", "Autotuning firmware"),
        effect_text: l!("+20 % de hash y −10 % de consumo.", "+20% hash rate and −10% power use."),
        req: Req::OwnBlocks(1), req_text: l!("Encuentra 1 bloque en esta era (en solitario o para tu pool).", "Find 1 block this era (solo or for your pool)."), cost: 1.5, effect: &[Effect::HashMult(1.2), Effect::Watts(0.9)] },
    ResearchDef { id: "watchdog3", era: 14, title: l!("Supervisor de servicios", "Service supervisor"),
        effect_text: l!("El sistema vigila cada proceso y lo relanza al momento: 3 minutos, lo que tardaría un técnico de guardia sentado delante.", "The system watches every process and relaunches it at once: 3 minutes, what an on-call technician sitting in front of it would take."),
        req: Req::Research("watchdog2"), req_text: l!("Investiga «Watchdog con arranque afinado».", "Research «Watchdog with a tuned start»."), cost: 1.0, effect: &[Effect::WatchdogDelay(3.0)] },
    ResearchDef { id: "compact", era: 15, title: l!("Bloques compactos (BIP 152)", "Compact blocks (BIP 152)"),
        effect_text: l!("Solo envías lo que falta: ×0,4 bloques huérfanos.", "Send only what peers lack: ×0.4 stale blocks."),
        req: Req::OwnBlocks(1), req_text: l!("Encuentra 1 bloque en esta era (en solitario o para tu pool).", "Find 1 block this era (solo or for your pool)."), cost: 1.0, effect: &[Effect::Stale(0.4)] },
    ResearchDef { id: "pruned", era: 15, title: l!("Nodo podado", "Pruned node"),
        effect_text: l!("El nodo valida toda la cadena pero solo guarda en disco los últimos bloques. Disco menos lleno, menos fallos: se cae un 25 % menos.", "The node validates the whole chain but keeps only the latest blocks on disk. A less crowded disk, fewer failures: it crashes 25% less often."),
        req: Req::None, req_text: l!("", ""), cost: 0.6, effect: &[Effect::NodeStable(1.25)] },
    ResearchDef { id: "headerfirst", era: 15, title: l!("Minar sobre la cabecera", "Mining on the header"),
        effect_text: l!("En cuanto llega la cabecera de un bloque nuevo, tus máquinas ya minan encima, sin esperar al bloque entero: un 35 % menos de bloques huérfanos. A cambio, si encuentras un bloque en los 30 segundos siguientes al anterior, va vacío: cobras el subsidio, pero ninguna comisión.", "As soon as the header of a new block arrives, your machines mine on top of it without waiting for the whole block: 35% fewer stale blocks. In exchange, if you find a block within 30 seconds of the last one it is empty: you get the subsidy, but no fees."),
        req: Req::Research("compact"), req_text: l!("Investiga los bloques compactos.", "Research compact blocks."), cost: 0.8, effect: &[Effect::Stale(0.65), Effect::HeaderFirst(30.0)] },
    ResearchDef { id: "segwit", era: 16, title: l!("Plantillas SegWit", "SegWit templates"),
        effect_text: l!("Caben más transacciones: +60 % de comisiones en tus bloques.", "More transactions fit: +60% fees in your blocks."),
        req: Req::None, req_text: l!("", ""), cost: 0.8, effect: &[Effect::Fees(1.6)] },
    ResearchDef { id: "immersion", era: 17, title: l!("Refrigeración por inmersión", "Immersion cooling"),
        effect_text: l!("+25 % de hash y −10 % de consumo.", "+25% hash rate and −10% power use."),
        req: Req::None, req_text: l!("", ""), cost: 2.0, effect: &[Effect::HashMult(1.25), Effect::Watts(0.9)] },
    ResearchDef { id: "mempoolspace", era: 17, title: l!("Explorador propio: mempool.space", "Your own explorer: mempool.space"),
        effect_text: l!("Ves la cola de transacciones en vivo, bloque a bloque y por comisión, y eliges mejor qué meter en los tuyos: +6 % de comisiones.", "You watch the transaction queue live, block by block and by fee, and choose better what goes into yours: +6% fees."),
        req: Req::None, req_text: l!("", ""), cost: 0.8, effect: &[Effect::Fees(1.06)] },
    ResearchDef { id: "asicboost", era: 17, title: l!("AsicBoost abierto (bits de versión)", "Overt AsicBoost (version bits)"),
        effect_text: l!("Las máquinas reutilizan parte del cálculo del hash variando unos bits del campo de versión: −10 % de consumo.", "The machines reuse part of the hash calculation by varying a few bits of the version field: −10% power use."),
        req: Req::None, req_text: l!("", ""), cost: 1.2, effect: &[Effect::Watts(0.9)] },
    ResearchDef { id: "sparrow", era: 18, title: l!("Cartera de escritorio: Sparrow", "Desktop wallet: Sparrow"),
        effect_text: l!("Conectada a tu propio nodo, te enseña cada moneda que tienes y cuánto costará moverla. Agrupas tus cobros cuando la red está tranquila: equivale a un +3 % de comisiones.", "Connected to your own node, it shows every coin you hold and what moving it will cost. You group your payouts when the network is quiet: worth +3% fees."),
        req: Req::None, req_text: l!("", ""), cost: 0.6, effect: &[Effect::Fees(1.03)] },
    ResearchDef { id: "taproot", era: 18, title: l!("Nodo listo para Taproot", "Taproot-ready node"),
        effect_text: l!("Tus bloques señalizan el bit de Taproot.", "Your blocks signal the Taproot bit."),
        req: Req::None, req_text: l!("", ""), cost: 0.5, effect: &[Effect::Signal] },
    ResearchDef { id: "sv2", era: 19, title: l!("Plantillas propias (Stratum V2)", "Own templates (Stratum V2)"),
        effect_text: l!("Eliges tus transacciones: +25 % de comisiones. En el pool de plantillas propias, su comisión baja al 1 %.", "You choose your transactions: +25% fees. In the own-template pool, its fee drops to 1%."),
        req: Req::None, req_text: l!("", ""), cost: 1.5, effect: &[Effect::Fees(1.25)] },
    ResearchDef { id: "sathunt", era: 19, title: l!("Índice de satoshis (ord)", "Satoshi index (ord)"),
        effect_text: l!("Tu nodo numera cada satoshi y localiza en tus coinbases los que el manual de ordinales llama uncommon, rare y epic. Solo en bloques minados en solitario: en un pool, la coinbase es del pool. Se guardan hasta que decidas venderlos, tras madurar 100 bloques.", "Your node numbers every satoshi and finds in your coinbases the ones the ordinals handbook calls uncommon, rare and epic. Only in blocks mined solo: in a pool, the coinbase is the pool's. Keep them or sell them after 100 blocks of maturity."),
        req: Req::None, req_text: l!("Llega al bloque 767.430: la primera inscripción.", "Reach block 767,430: the first inscription."), cost: 0.8, effect: &[Effect::SatIndex] },
    ResearchDef { id: "exotics", era: 19, title: l!("Catálogo de exóticos", "Exotics catalogue"),
        effect_text: l!("Separa también las categorías que inventaron los mercados: black uncommon (el último sat del bloque), alfa y omega (el primero y el último de cada bitcoin). Más cantidad, menos precio.", "Also splits off the categories marketplaces invented: black uncommon (the last sat of the block), alpha and omega (the first and last of each bitcoin). More of them, cheaper."),
        req: Req::Research("sathunt"), req_text: l!("Investiga el índice de satoshis.", "Research the satoshi index."), cost: 0.6, effect: &[Effect::SatExotic] },
    ResearchDef { id: "bitmap", era: 19, title: l!("Bitmap: reclamar tus bloques", "Bitmap: claiming your blocks"),
        effect_text: l!("Inscribes «altura.bitmap» de cada bloque que minas en solitario: según esa convención, quien lo inscribe primero se queda el bloque como parcela. No tiene precio fiable: el juego lo cuenta, y vale cero.", "You inscribe “height.bitmap” for every block you mine solo: by that convention, whoever inscribes it first owns the block as a parcel. It has no reliable price: the game counts it, at zero."),
        req: Req::Research("sathunt"), req_text: l!("Investiga el índice de satoshis y llega a junio de 2023 (bloque 794.000).", "Research the satoshi index and reach June 2023 (block 794,000)."), cost: 0.3, effect: &[Effect::Bitmap] },
];

// ---------------------------------------------------------------------------
// Achievements: every one states a concrete target.
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ach {
    Emails(u64),
    ManualHashes(u64),
    ChainLen(u32),
    Tamper,
    Retargets(u64),
    FirstBlock,
    TotalBlocks(u64),
    Wallet(f64),
    Speed(u32),
    Share(f64),
    Halvings(u64),
    Stale(u64),
    Fees(f64),
    LockIn,
    Era(usize),
    Research(u32),
    Combo(u32),
    Quiz(u32),
    /// Reach block 170 on simulated mainnet.
    FirstTx,
    /// Witness a milestone block.
    Milestone(&'static str),
    /// Answer this many milestone questions correctly.
    MsBonus(u32),
    /// See this many milestone or curiosity cards.
    MsSeen(u32),
    /// Successful attacks in the Attack lab.
    Attacks(u32),
    /// Special satoshis split off from your own blocks.
    Sats(u64),
    /// Lifetime special satoshis found in one category.
    SatCategory(usize, u64),
    /// Something done in the Attack lab (see `attack::flag`).
    AttackDid(&'static str),
    /// Hardware generations retired for good.
    Retired(u32),
    /// Payments received from a pool.
    PoolPays(u64),
    /// Things restarted by hand after a fault.
    Restarts(u64),
    /// Power cuts lived through.
    Outages(u64),
    /// Internet outages lived through.
    NetOutages(u64),
    /// Ways of spreading the word completed.
    Popular(u32),
    /// Reach the first retarget with the difficulty still at its minimum.
    Floor,
    /// Blocks whose details the player has opened.
    BlocksViewed(u64),
    /// Encyclopedia entries completed.
    Code(u32),
    /// Voices from history collected.
    Voices(u32),
    /// Own this research.
    Did(&'static str),
    /// Blocks found solo once pools exist.
    SoloAmongPools(u64),
    /// Stakes that ran their course or were unbonded.
    StakesEnded(u32),
    /// Size of the site your machines run in (index into POWER).
    Site(usize),
}
pub struct AchDef {
    pub id: &'static str,
    pub title: L,
    pub text: L,
    pub kind: Ach,
}
pub static ACHIEVEMENTS: &[AchDef] = &[
    AchDef { id: "postage", title: l!("Franqueo pagado", "Postage paid"), text: l!("Envía 1 correo con sello válido.", "Send 1 email with a valid stamp."), kind: Ach::Emails(1) },
    AchDef { id: "mailbag", title: l!("La saca de correo", "The mailbag"), text: l!("Entrega 25 correos en total.", "Deliver 25 emails in total."), kind: Ach::Emails(25) },
    AchDef { id: "finger", title: l!("Dedo de acero", "Iron finger"), text: l!("Haz 1.000 hashes a mano.", "Compute 1,000 hashes by hand."), kind: Ach::ManualHashes(1000) },
    AchDef { id: "combo", title: l!("Ráfaga", "Burst"), text: l!("Encadena 30 toques sin pausa (menos de 0,4 s entre toques).", "Chain 30 taps without pausing (under 0.4 s apart)."), kind: Ach::Combo(30) },
    AchDef { id: "links", title: l!("Eslabones", "Links"), text: l!("Encadena 6 bloques en el taller.", "Chain 6 blocks in the workshop."), kind: Ach::ChainLen(6) },
    AchDef { id: "tamper", title: l!("Inmutable", "Immutable"), text: l!("Repara una cadena alterada.", "Repair a tampered chain."), kind: Ach::Tamper },
    AchDef { id: "retarget", title: l!("Objetivo móvil", "Moving target"), text: l!("Observa 5 reajustes de dificultad.", "Watch 5 difficulty retargets."), kind: Ach::Retargets(5) },
    AchDef { id: "first", title: l!("La firma de tu equipo", "Signed by your rig"), text: l!("Mina tu primer bloque en mainnet.", "Mine your first mainnet block."), kind: Ach::FirstBlock },
    AchDef { id: "firsttx", title: l!("De Satoshi para Hal", "From Satoshi to Hal"), text: l!("Llega al bloque 170: la primera transacción entre dos personas (10 BTC, 12 de enero de 2009).", "Reach block 170: the first transaction between two people (10 BTC, January 12, 2009)."), kind: Ach::FirstTx },
    AchDef { id: "address", title: l!("Del 1 al bc1p", "From 1 to bc1p"), text: l!("Llega al bloque 728: el primer pago a una dirección (16 de enero de 2009).", "Reach block 728: the first payment to an address (January 16, 2009)."), kind: Ach::Milestone("address") },
    AchDef { id: "pizza", title: l!("Las pizzas más caras", "The priciest pizzas"), text: l!("Llega al bloque 57.043: Laszlo paga 10.000 BTC por dos pizzas (22 de mayo de 2010).", "Reach block 57,043: Laszlo pays 10,000 BTC for two pizzas (May 22, 2010)."), kind: Ach::Milestone("pizza") },
    AchDef { id: "inscription", title: l!("Inscripción 0", "Inscription 0"), text: l!("Llega al bloque 767.430: la primera inscripción (14 de diciembre de 2022).", "Reach block 767,430: the first inscription (December 14, 2022)."), kind: Ach::Milestone("inscription") },
    AchDef { id: "rune", title: l!("Runa en el halving", "A rune at the halving"), text: l!("Llega al bloque 840.000: la primera runa (20 de abril de 2024).", "Reach block 840,000: the first rune (April 20, 2024)."), kind: Ach::Milestone("rune") },
    AchDef { id: "collector", title: l!("Gabinete de curiosidades", "Cabinet of curiosities"), text: l!("Presencia 12 hitos y curiosidades de la cadena.", "Witness 12 milestones and curiosities of the chain."), kind: Ach::MsSeen(12) },
    AchDef { id: "record", title: l!("291 BTC de comisión", "A 291 BTC fee"), text: l!("Llega al bloque 409.008: el de más comisiones de la historia.", "Reach block 409,008: the one with the highest fees in history."), kind: Ach::Milestone("fee291") },
    AchDef { id: "reunite", title: l!("Otra vez una sola cadena", "One chain again"), text: l!("Resuelve la bifurcación de 2013.", "Resolve the 2013 fork."), kind: Ach::Era(11) },
    AchDef { id: "attacker", title: l!("El lado oscuro", "The dark side"), text: l!("Completa con éxito un ataque del 51 % en el Laboratorio de ataque.", "Pull off a 51% attack in the Attack lab."), kind: Ach::Attacks(1) },
    AchDef { id: "serial", title: l!("Reincidente", "Repeat offender"), text: l!("Completa dos ataques del 51 % a Bitcoin Cash. El segundo ya exige más confirmaciones y roba menos.", "Pull off two 51% attacks on Bitcoin Cash. The second already needs more confirmations and steals less."), kind: Ach::Attacks(2) },
    AchDef { id: "pyrrhic", title: l!("Victoria pírrica", "Pyrrhic victory"), text: l!("Gana un ataque del 51 % y pierde dinero: el Bitcoin que dejaste de minar valía más que lo robado.", "Win a 51% attack and lose money: the Bitcoin you stopped mining was worth more than what you stole."), kind: Ach::AttackDid("pyrrhic") },
    AchDef { id: "minority", title: l!("Contra pronóstico", "Against the odds"), text: l!("Gana un ataque sin alcanzar la mitad del hash total de Bitcoin Cash, ni siquiera con la potencia extra de los toques.", "Win an attack while staying below half of Bitcoin Cash's total hash rate, including the extra power from tapping."), kind: Ach::AttackDid("minority") },
    AchDef { id: "latecomer", title: l!("Ocho segundos tarde", "Eight seconds late"), text: l!("Pierde un ataque porque tus bloques llegaron a los demás nodos cuando la cadena pública ya los había alcanzado.", "Lose an attack because your blocks reached the other nodes when the public chain had already caught up."), kind: Ach::AttackDid("late") },
    AchDef { id: "shitcoin", title: l!("Shitcoin", "Shitcoin"), text: l!("Deja el precio de Bitcoin Cash por debajo del 40 % a base de ataques. Una cadena que se puede reescribir vale lo que vale.", "Push the price of Bitcoin Cash below 40% with your attacks. A chain that can be rewritten is worth what it is worth."), kind: Ach::AttackDid("shitcoin") },
    AchDef { id: "checkpoint", title: l!("Punto de control", "Checkpoint"), text: l!("Ataca tantas veces que los nodos de Bitcoin Cash dejan de aceptar reorganizaciones de más de 10 bloques, como hizo su software en noviembre de 2018.", "Attack so often that Bitcoin Cash nodes stop accepting reorganisations deeper than 10 blocks, as its software did in November 2018."), kind: Ach::AttackDid("checkpoint") },
    AchDef { id: "sathunter", title: l!("Cazador de sats", "Sat hunter"), text: l!("Separa 50 satoshis especiales de tus propias coinbases.", "Split 50 special satoshis off your own coinbases."), kind: Ach::Sats(50) },
    AchDef { id: "epic_sat", title: l!("Hacker", "Hacker"), text: l!("Encuentra un satoshi epic en uno de tus bloques minados en solitario.", "Find an epic satoshi in one of your solo-mined blocks."), kind: Ach::SatCategory(crate::sats::EPIC, 1) },
    AchDef { id: "rare_sat", title: l!("Hallazgo raro", "Rare find"), text: l!("Encuentra un satoshi rare en uno de tus bloques minados en solitario.", "Find a rare satoshi in one of your solo-mined blocks."), kind: Ach::SatCategory(crate::sats::RARE, 1) },
    AchDef { id: "uncommon_collection", title: l!("Pequeña colección", "Small collection"), text: l!("Encuentra 5 satoshis uncommon en tus bloques minados en solitario.", "Find 5 uncommon satoshis in your solo-mined blocks."), kind: Ach::SatCategory(crate::sats::UNCOMMON, 5) },
    AchDef { id: "preimage", title: l!("¿Cuál es la preimagen?", "What is the preimage?"), text: l!("Abre canales Lightning. Es lo que el repartidor le preguntó a Laszlo en 2018 al entregarle las pizzas pagadas por Lightning.", "Open Lightning channels. It is what the driver asked Laszlo in 2018 on delivering the pizzas paid over Lightning."), kind: Ach::Did("lnchannel") },
    AchDef { id: "anchored", title: l!("El hijo paga", "The child pays"), text: l!("Aprende a minar cierres de canal con salida ancla.", "Learn to mine channel closes with anchor outputs."), kind: Ach::Did("anchors") },
    AchDef { id: "nominimum", title: l!("Sin mínimo", "No minimum"), text: l!("Cobra de tu pool por Lightning, satoshi a satoshi.", "Get paid by your pool over Lightning, satoshi by satoshi."), kind: Ach::Did("lnpayout") },
    AchDef { id: "sunk", title: l!("Coste hundido", "Sunk cost"), text: l!("Retira para siempre un tipo de hardware anticuado, por mucho que te costara. Lo pagado no vuelve, y una instalación sencilla falla menos: cada tipo de máquina de más son más averías.", "Retire an outdated type of hardware for good, however much it cost you. What you paid will not come back, and a simple site fails less: every extra kind of machine means more faults."), kind: Ach::Retired(1) },
    AchDef { id: "scrapyard", title: l!("Chatarrero sin lágrimas", "Dry-eyed scrap dealer"), text: l!("Retira 5 generaciones de hardware.", "Retire 5 generations of hardware."), kind: Ach::Retired(5) },
    AchDef { id: "historian", title: l!("Historiador", "Historian"), text: l!("Acierta 8 preguntas de hitos o curiosidades.", "Answer 8 milestone or curiosity questions correctly."), kind: Ach::MsBonus(8) },
    AchDef { id: "hundred", title: l!("Centenario", "Centurion"), text: l!("Mina 100 bloques aceptados.", "Mine 100 accepted blocks."), kind: Ach::TotalBlocks(100) },
    AchDef { id: "thousand", title: l!("Quinientos bloques", "Five hundred blocks"), text: l!("Mina 500 bloques aceptados.", "Mine 500 accepted blocks."), kind: Ach::TotalBlocks(500) },
    AchDef { id: "wallet", title: l!("Cartera pesada", "Heavy wallet"), text: l!("Acumula 1.000 BTC a la vez.", "Hold 1,000 BTC at once."), kind: Ach::Wallet(1000.0) },
    AchDef { id: "fast", title: l!("Relojero", "Clockmaker"), text: l!("Compra el reloj ×10.", "Buy the ×10 clock."), kind: Ach::Speed(10) },
    AchDef { id: "fastest", title: l!("Máquina del tiempo", "Time machine"), text: l!("Compra el reloj ×100.", "Buy the ×100 clock."), kind: Ach::Speed(100) },
    AchDef { id: "share", title: l!("Uno de cada cinco", "One in five"), text: l!("Ten el 20 % de la red desde el primer reajuste (2010).", "Hold 20% of the network from the first retarget (2010) on."), kind: Ach::Share(0.20) },
    AchDef { id: "halving", title: l!("Medio subsidio", "Half the subsidy"), text: l!("Vive 1 halving.", "Live through 1 halving."), kind: Ach::Halvings(1) },
    AchDef { id: "halvings", title: l!("Cuatro años, cuatro veces", "Four times over"), text: l!("Vive los 4 halvings históricos.", "Live through all 4 historical halvings."), kind: Ach::Halvings(4) },
    AchDef { id: "stale", title: l!("Por un segundo", "By a second"), text: l!("Pierde una carrera de bloques.", "Lose a block race."), kind: Ach::Stale(1) },
    AchDef { id: "fees", title: l!("Comisionista", "Fee collector"), text: l!("Reúne 0,5 BTC en comisiones en total.", "Gather 0.5 BTC in fees in total."), kind: Ach::Fees(0.5) },
    AchDef { id: "lockin", title: l!("Bit de señal", "Signal bit"), text: l!("Ayuda a fijar Taproot (90 % de señal).", "Help lock in Taproot (90% signalling)."), kind: Ach::LockIn },
    AchDef { id: "scholar", title: l!("Cuaderno de campo", "Field notebook"), text: l!("Completa 8 investigaciones.", "Complete 8 research projects."), kind: Ach::Research(8) },
    AchDef { id: "student", title: l!("Buen alumno", "Good student"), text: l!("Acierta 8 preguntas de control.", "Answer 8 checkpoint questions correctly."), kind: Ach::Quiz(8) },
    AchDef { id: "professor", title: l!("Matrícula de honor", "Top of the class"), text: l!("Acierta 18 preguntas de control.", "Answer 18 checkpoint questions correctly."), kind: Ach::Quiz(18) },
    AchDef { id: "bugfix", title: l!("53 bloques después", "53 blocks later"), text: l!("Repara la cadena tras el bug de los 184.000 millones.", "Repair the chain after the 184-billion bug."), kind: Ach::Era(7) },
    AchDef { id: "asic", title: l!("Era industrial", "Industrial age"), text: l!("Llega a la era ASIC (2013).", "Reach the ASIC era (2013)."), kind: Ach::Era(11) },
    AchDef { id: "end", title: l!("Campaña completa", "Campaign complete"), text: l!("Termina la campaña.", "Finish the campaign."), kind: Ach::Era(usize::MAX) },
    AchDef { id: "teamwork", title: l!("Trabajo en equipo", "Teamwork"), text: l!("Cobra tu primer pago de un pool.", "Get your first payment from a pool."), kind: Ach::PoolPays(1) },
    AchDef { id: "oncall", title: l!("De guardia", "On call"), text: l!("Reinicia a mano 10 cosas caídas (nodo o mineros).", "Restart 10 things by hand (node or miners)."), kind: Ach::Restarts(10) },
    AchDef { id: "evangelist", title: l!("Boca a boca", "Word of mouth"), text: l!("Completa las 3 acciones de difusión de 2009. Una red que solo usas tú no sirve de nada.", "Complete the 3 ways of spreading the word in 2009. A network only you use is worth nothing."), kind: Ach::Popular(3) },
    AchDef { id: "floor", title: l!("Suelo de dificultad", "Difficulty floor"), text: l!("Llega al bloque 2.016 con la dificultad todavía en 1: la red va lenta y la regla no puede bajar más.", "Reach block 2,016 with the difficulty still at 1: the network is slow and the rule cannot go any lower."), kind: Ach::Floor },
    AchDef { id: "explorer", title: l!("Explorador de bloques", "Block explorer"), text: l!("Toca 5 bloques para leer su información: quién lo encontró, cuándo, qué paga y cuántas confirmaciones lleva.", "Touch 5 blocks to read about them: who found each one, when, what it pays and how many confirmations it has."), kind: Ach::BlocksViewed(5) },
    AchDef { id: "hello", title: l!("Hola, mundo", "Hello, world"), text: l!("Completa una entrada de Código: lee el código y acierta sus preguntas.", "Complete one Code entry: read the code and get its questions right."), kind: Ach::Code(1) },
    AchDef { id: "contributor", title: l!("Colaborador", "Contributor"), text: l!("Completa 15 entradas de Conceptos en la Enciclopedia.", "Complete 15 Concepts entries in the Encyclopedia."), kind: Ach::Code(15) },
    AchDef { id: "maintainer", title: l!("Mantenedor", "Maintainer"), text: l!("Completa las 62 entradas de Conceptos de la Enciclopedia.", "Complete all 62 Concepts entries of the Encyclopedia."), kind: Ach::Code(62) },
    AchDef { id: "offline", title: l!("Sin conexión", "Offline"), text: l!("Pasa por 3 cortes de internet. Sin red no llegan bloques nuevos ni salen los tuyos: da igual cuántos hashes hagas.", "Live through 3 internet outages. With no network, new blocks do not arrive and yours do not leave: it does not matter how many hashes you do."), kind: Ach::NetOutages(3) },
    AchDef { id: "blackout", title: l!("Se fue la luz", "The lights went out"), text: l!("Vive un apagón en tu instalación.", "Live through a power cut at your site."), kind: Ach::Outages(1) },
    AchDef { id: "torch", title: l!("El relevo", "The handover"), text: l!("Instala la primera versión que no publicó Satoshi. Nadie te obligó.", "Install the first release Satoshi did not publish. Nobody made you."), kind: Ach::Did("release") },
    AchDef { id: "plural", title: l!("Hash repartido", "Hash rate spread out"), text: l!("Encuentra 5 bloques en solitario cuando ya existen los pools. Cada minero que va por libre es hash que ningún pool controla.", "Find 5 blocks solo once pools exist. Every miner on their own is hash rate no pool controls."), kind: Ach::SoloAmongPools(5) },
    AchDef { id: "site1", title: l!("Fuera del garaje", "Out of the garage"), text: l!("Alquila un local para tus máquinas.", "Rent a unit for your machines."), kind: Ach::Site(1) },
    AchDef { id: "site3", title: l!("Nave industrial", "Industrial hall"), text: l!("Lleva tu minería a una nave industrial.", "Move your mining into an industrial hall."), kind: Ach::Site(3) },
    AchDef { id: "site6", title: l!("Megavatios", "Megawatts"), text: l!("Levanta un campus de 12 MW.", "Build a 12 MW campus."), kind: Ach::Site(5) },
    AchDef { id: "site8", title: l!("Contenedores", "Containers"), text: l!("Instala una granja de contenedores de 4,5 MW.", "Set up a 4.5 MW container farm."), kind: Ach::Site(4) },
    AchDef { id: "archive", title: l!("Hemeroteca", "Newspaper archive"), text: l!("Reúne 12 voces de la historia de Bitcoin.", "Collect 12 voices from Bitcoin's history."), kind: Ach::Voices(12) },
];

// ---------------------------------------------------------------------------
// Checkpoint questions: one per era, optional, no reward other than knowing.
// ---------------------------------------------------------------------------
pub struct QuizDef {
    pub era: &'static str,
    pub q: L,
    pub options: [L; 3],
    pub answer: u8,
    pub explain: L,
}
pub static QUIZ: &[QuizDef] = &[
    QuizDef { era: "hashcash", q: l!("¿Por qué un sello Hashcash frena el spam?", "Why does a Hashcash stamp slow spam down?"),
        options: [l!("Porque cifra el correo", "Because it encrypts the email"), l!("Porque cuesta trabajo crearlo y casi nada comprobarlo", "Because it is costly to make and nearly free to check"), l!("Porque lo paga el destinatario", "Because the recipient pays for it")],
        answer: 1, explain: l!("Un correo cuesta poco; un millón de sellos, muchísimo. El receptor solo calcula un hash.", "One email is cheap; a million stamps are not. The receiver computes just one hash.") },
    QuizDef { era: "chain", q: l!("Cambias un dato del bloque 2 de una cadena de 6. ¿Qué pasa?", "You change data in block 2 of a 6-block chain. What happens?"),
        options: [l!("Solo cambia el bloque 2", "Only block 2 changes"), l!("La cadena se repara sola", "The chain repairs itself"), l!("Hay que rehacer el trabajo del 2 y de todos los siguientes", "The work for block 2 and every later block must be redone")],
        answer: 2, explain: l!("Cada bloque guarda el hash del anterior: al cambiar uno, se rompen todos los enlaces posteriores.", "Each block stores the previous hash: change one and every later link breaks.") },
    QuizDef { era: "rush", q: l!("¿Por qué chocan los bloques cuando salen muy seguidos?", "Why do blocks collide when they come too close together?"),
        options: [l!("Porque sus hashes se repiten", "Because their hashes repeat"), l!("Porque uno se encuentra antes de que el anterior haya llegado a todos", "Because one is found before the previous one has reached everyone"), l!("Porque el disco se llena", "Because the disk fills up")],
        answer: 1, explain: l!("Un bloque tarda en viajar. Si otro sale mientras tanto, hay dos versiones de la cadena y una acaba tirada.", "A block takes time to travel. If another is found meanwhile, there are two versions of the chain and one ends up discarded.") },
    QuizDef { era: "tempo", q: l!("¿Qué se pierde al elegir un intervalo muy largo entre bloques?", "What is lost by choosing a very long interval between blocks?"),
        options: [l!("Seguridad: hay más bloques perdidos", "Security: more blocks are lost"), l!("Nada", "Nothing"), l!("Rapidez: un pago tarda más en quedar firme", "Speed: a payment takes longer to settle")],
        answer: 2, explain: l!("Con intervalos largos casi no hay choques, pero cada confirmación tarda más. Diez minutos es un punto medio prudente.", "With long intervals there are hardly any collisions, but each confirmation takes longer. Ten minutes is a prudent middle ground.") },
    QuizDef { era: "lab", q: l!("Una ventana de 20 bloques tardó 100 s en vez de 200 s. La nueva dificultad…", "A 20-block window took 100 s instead of 200 s. The new difficulty…"),
        options: [l!("se duplica", "doubles"), l!("baja a la mitad", "halves"), l!("no cambia", "stays the same")],
        answer: 0, explain: l!("Nueva = antigua × esperado ÷ real = × 200 ÷ 100 = × 2.", "New = old × expected ÷ actual = × 200 ÷ 100 = × 2.") },
    QuizDef { era: "genesis", q: l!("Tienes el 25 % de todo el hash. ¿Qué significa?", "You have 25% of all the hash rate. What does it mean?"),
        options: [l!("Cobras el 25 % de cada bloque", "You are paid 25% of every block"), l!("De media encuentras 1 de cada 4 bloques", "On average you find 1 block in 4"), l!("Tus bloques llegan cada 40 minutos exactos", "Your blocks arrive exactly every 40 minutes")],
        answer: 1, explain: l!("Es una lotería: la media es 1 de cada 4, pero las rachas buenas y malas son normales.", "It is a lottery: the average is 1 in 4, but lucky and unlucky streaks are normal.") },
    QuizDef { era: "genesis", q: l!("La red saca un bloque cada 16 minutos, no cada 10. ¿Por qué no baja la dificultad?", "The network makes a block every 16 minutes, not every 10. Why does the difficulty not drop?"),
        options: [l!("Porque nadie se ha acordado de bajarla", "Because nobody remembered to lower it"), l!("Porque ya está en 1, el mínimo que permiten las reglas", "Because it is already at 1, the minimum the rules allow"), l!("Porque solo puede cambiar una vez al año", "Because it can only change once a year")],
        answer: 1, explain: l!("El reajuste puede subirla sin límite, pero nunca dejarla por debajo de 1. En 2009 la red era demasiado pequeña incluso para eso.", "The retarget can raise it without limit, but never leave it below 1. In 2009 the network was too small even for that.") },
    QuizDef { era: "genesis", q: l!("La dificultad sigue en 1 y entra el doble de gente a minar. ¿Encuentras menos bloques al día?", "The difficulty is still 1 and twice as many people start mining. Do you find fewer blocks a day?"),
        options: [l!("Sí, la mitad", "Yes, half as many"), l!("No: encuentras los mismos, y la red entera saca más bloques", "No: you find the same, and the whole network makes more blocks"), l!("Sí, porque la dificultad sube al instante", "Yes, because the difficulty rises at once")],
        answer: 1, explain: l!("Tus bloques dependen de tus hashes y de la dificultad. Solo cuando la red pase de un bloque cada 10 minutos subirá la dificultad, y entonces sí te tocarán menos.", "Your blocks depend on your hashes and on the difficulty. Only when the network beats one block every 10 minutes will the difficulty rise, and then you will get fewer.") },
    QuizDef { era: "difficulty", q: l!("Compras el reloj ×5. ¿Qué cambia?", "You buy the ×5 clock. What changes?"),
        options: [l!("El objetivo pasa a 2 minutos por bloque", "The target becomes 2 minutes per block"), l!("Tu potencia se multiplica por 5", "Your hash rate is multiplied by 5"), l!("El tiempo simulado pasa 5 veces más rápido; las reglas siguen igual", "Simulated time runs 5 times faster; the rules stay the same")],
        answer: 2, explain: l!("Siguen siendo 10 minutos simulados por bloque: solo los ves pasar en 2 minutos reales.", "It is still 10 simulated minutes per block: you just watch them pass in 2 real minutes.") },
    QuizDef { era: "gpu", q: l!("La red crece ×10 y tú no compras nada. Tras los reajustes, tus bloques…", "The network grows ×10 and you buy nothing. After the retargets, your blocks…"),
        options: [l!("llegan unas 10 veces menos a menudo", "arrive about 10 times less often"), l!("llegan igual que antes", "arrive as often as before"), l!("llegan más a menudo", "arrive more often")],
        answer: 0, explain: l!("La dificultad sube para todos; tu parte del hash total es 10 veces menor.", "Difficulty rises for everyone; your share of the total hash rate is 10 times smaller.") },
    QuizDef { era: "overflow", q: l!("¿Cómo desaparecieron los 184.000 millones de BTC falsos?", "How did the 184 billion fake BTC disappear?"),
        options: [l!("Satoshi los borró de una base de datos central", "Satoshi deleted them from a central database"), l!("Los nodos con parche rechazaron ese bloque y su cadena acumuló más trabajo", "Patched nodes rejected that block and their chain gathered more work"), l!("Caducaron solos al cabo de un día", "They expired on their own after a day")],
        answer: 1, explain: l!("No hay base de datos central: cada nodo valida. Al adelantar la cadena corregida, la mala quedó abandonada.", "There is no central database: every node validates. Once the corrected chain pulled ahead, the bad one was abandoned.") },
    QuizDef { era: "pools", q: l!("¿Qué cambias al pasar de minar en solitario a un pool?", "What do you trade when you move from solo mining to a pool?"),
        options: [l!("Nada: es lo mismo con otro nombre", "Nothing: it is the same under another name"), l!("Ingresos más regulares y sin mantener un nodo, a cambio de una comisión y de confiar en el pool", "Steadier income and no node to maintain, for a fee and for trusting the pool"), l!("Más bitcoin en total, porque el pool mina más rápido", "More bitcoin overall, because the pool mines faster")],
        answer: 1, explain: l!("De media se gana casi lo mismo. El pool decide qué entra en los bloques y cuándo cobras.", "On average you earn about the same. The pool decides what goes into blocks and when you are paid.") },
    QuizDef { era: "handover", q: l!("Satoshi deja el proyecto en 2011. ¿Quién decide desde entonces las reglas de Bitcoin?", "Satoshi leaves the project in 2011. Who decides Bitcoin's rules from then on?"),
        options: [l!("Gavin Andresen, su sucesor", "Gavin Andresen, his successor"), l!("Cada nodo, que solo acepta lo que cumple sus reglas", "Each node, which only accepts what follows its rules"), l!("El pool con más hash rate", "The pool with the most hash rate")],
        answer: 1, explain: l!("Quien publica el programa propone; quien lo ejecuta decide. Un bloque que rompa las reglas lo rechazan los nodos, venga de quien venga.", "Whoever publishes the program proposes; whoever runs it decides. A block that breaks the rules is rejected by the nodes, whoever it comes from.") },
    QuizDef { era: "handover", q: l!("Un pool llega a tener más de la mitad del hash rate. ¿Qué sigue sin poder hacer?", "A pool gets more than half of the hash rate. What can it still not do?"),
        options: [l!("Dejar fuera transacciones de sus bloques", "Leave transactions out of its blocks"), l!("Deshacer un pago que hizo él mismo", "Undo a payment it made itself"), l!("Gastar monedas ajenas o crear más de la cuenta", "Spend other people's coins or create more than allowed")],
        answer: 2, explain: l!("La mayoría del hash decide el orden de los bloques, no su validez: sin la firma del dueño o con monedas de más, los nodos tiran el bloque.", "A majority of the hash rate decides the order of the blocks, not their validity: without the owner's signature, or with extra coins, the nodes throw the block away.") },
    QuizDef { era: "fpga", q: l!("Tu instalación está al límite eléctrico. ¿Qué te da más bloques?", "Your site is at its power limit. What gets you more blocks?"),
        options: [l!("Añadir más máquinas antiguas", "Adding more old machines"), l!("Acelerar el reloj", "Speeding up the clock"), l!("Cambiar a hardware con más hashes por vatio", "Switching to hardware with more hashes per watt")],
        answer: 2, explain: l!("Con los mismos vatios, el hardware eficiente calcula más hashes: más parte de la red.", "With the same watts, efficient hardware computes more hashes: a bigger share of the network.") },
    QuizDef { era: "halving1", q: l!("¿Qué decide cuándo ocurre un halving?", "What decides when a halving happens?"),
        options: [l!("La altura: cada 210.000 bloques", "The height: every 210,000 blocks"), l!("La fecha: cada 4 años exactos", "The date: exactly every 4 years"), l!("Una votación de los mineros", "A vote among miners")],
        answer: 0, explain: l!("Sale a unos 4 años porque 210.000 bloques × 10 minutos ≈ 4 años.", "It works out to about 4 years because 210,000 blocks × 10 minutes ≈ 4 years.") },
    QuizDef { era: "fork2013", q: l!("¿En qué se diferencia la bifurcación de 2013 de un ataque del 51 %?", "How does the 2013 fork differ from a 51% attack?"),
        options: [l!("En nada: fue un ataque", "It does not: it was an attack"), l!("Nadie quiso reescribir pagos: fue un fallo, y la mayoría eligió a propósito la cadena compatible", "Nobody set out to rewrite payments: it was a bug, and the majority deliberately chose the compatible chain"), l!("En que duró más de un año", "It lasted more than a year")],
        answer: 1, explain: l!("El mecanismo es el mismo (gana la cadena con más trabajo), pero aquí la mayoría lo usó para reunir a la red, no para engañar a nadie.", "The mechanism is the same (the chain with the most work wins), but here the majority used it to reunite the network, not to cheat anyone.") },
    QuizDef { era: "asic", q: l!("¿Por qué un ASIC supera a una tarjeta gráfica?", "Why does an ASIC beat a graphics card?"),
        options: [l!("Tiene más memoria", "It has more memory"), l!("Está hecho solo para SHA-256: muchos más hashes por vatio", "It is built only for SHA-256: far more hashes per watt"), l!("Cambia las reglas de la red", "It changes the network rules")],
        answer: 1, explain: l!("Al no saber hacer otra cosa, cada transistor trabaja en el hash. Las reglas no cambian.", "Since it can do nothing else, every transistor works on the hash. The rules do not change.") },
    QuizDef { era: "halving2", q: l!("Tras un halving, las comisiones de tu bloque…", "After a halving, the fees in your block…"),
        options: [l!("también se reducen a la mitad", "are also cut in half"), l!("desaparecen", "disappear"), l!("no cambian", "do not change")],
        answer: 2, explain: l!("El halving solo recorta el subsidio. Las comisiones las fijan los usuarios.", "A halving only cuts the subsidy. Fees are set by users.") },
    QuizDef { era: "segwit", q: l!("¿Cuándo cobras las comisiones de las transacciones?", "When do you collect transaction fees?"),
        options: [l!("Solo si entran en un bloque tuyo aceptado", "Only when they are in an accepted block of yours"), l!("Cada vez que retransmites una transacción", "Every time you relay a transaction"), l!("Cada 10 minutos, repartidas entre todos", "Every 10 minutes, split among everyone")],
        answer: 0, explain: l!("Las comisiones van enteras al minero del bloque que incluye la transacción.", "Fees go entirely to the miner of the block that includes the transaction.") },
    QuizDef { era: "segwit", q: l!("¿Por qué la red Lightning no fue posible hasta SegWit?", "Why was the Lightning Network not possible until SegWit?"),
        options: [l!("Porque necesitaba bloques más grandes", "Because it needed bigger blocks"), l!("Porque antes se podía cambiar el identificador de una transacción sin firmar", "Because a transaction's identifier could be changed without signing"), l!("Porque los mineros la bloqueaban", "Because miners were blocking it")],
        answer: 1, explain: l!("Un canal se apoya en transacciones firmadas que gastan otra aún sin confirmar. Si el identificador de esa puede cambiar, las firmas dejan de valer.", "A channel rests on signed transactions that spend another one not yet confirmed. If that one's identifier can change, the signatures stop being valid.") },
    QuizDef { era: "segwit", q: l!("Mil pagos dentro de un canal Lightning. ¿Cuántas transacciones ve un minero?", "A thousand payments inside a Lightning channel. How many transactions does a miner see?"),
        options: [l!("Mil", "A thousand"), l!("Dos: la apertura y el cierre", "Two: the opening and the closing"), l!("Ninguna", "None")],
        answer: 1, explain: l!("Solo la apertura y el cierre van a la cadena y pagan comisión. Lo demás son versiones firmadas que nunca se publican.", "Only the opening and the closing go on-chain and pay a fee. The rest are signed versions that are never published.") },
    QuizDef { era: "halving3", q: l!("En Lightning, ¿qué pasa si alguien publica un estado antiguo del canal?", "In Lightning, what happens if someone publishes an old state of the channel?"),
        options: [l!("Nada: vale el primero que se confirma", "Nothing: the first to confirm wins"), l!("La otra parte puede quedarse con todo, si lo ve a tiempo", "The other party can take everything, if it sees it in time"), l!("Los mineros lo rechazan", "Miners reject it")],
        answer: 1, explain: l!("Quien publica debe esperar un plazo para cobrar; mientras, la otra parte puede usar la clave de revocación. Por eso hay que estar conectado, o tener una torre de vigilancia.", "The publisher must wait out a delay to collect; meanwhile the other party can use the revocation key. That is why you must be online, or have a watchtower.") },
    QuizDef { era: "halving3", q: l!("Con el reloj a ×50, el objetivo de la red es…", "With the clock at ×50, the network target is…"),
        options: [l!("12 segundos simulados por bloque", "12 simulated seconds per block"), l!("10 minutos simulados (unos 12 s reales)", "10 simulated minutes (about 12 real seconds)"), l!("50 bloques por reajuste", "50 blocks per retarget")],
        answer: 1, explain: l!("El reloj acelera lo que ves, no las reglas: 600 s simulados ÷ 50 = 12 s reales.", "The clock speeds up what you see, not the rules: 600 simulated s ÷ 50 = 12 real s.") },
    QuizDef { era: "taproot", q: l!("Con Speedy Trial, Taproot quedaba fijado si…", "Under Speedy Trial, Taproot locked in if…"),
        options: [l!("el 51 % de los nodos lo instalaba", "51% of nodes installed it"), l!("lo aprobaban los desarrolladores", "the developers approved it"), l!("el 90 % de los bloques de una ventana de 2.016 señalizaba", "90% of the blocks in a 2,016-block window signalled")],
        answer: 2, explain: l!("Los bloques llevan un bit de versión. Con 1.815 de 2.016 bloques, la mejora quedó fijada.", "Blocks carry a version bit. With 1,815 of 2,016 blocks, the upgrade locked in.") },
    QuizDef { era: "halving4", q: l!("¿Qué gana un minero pequeño si su pool le paga por Lightning?", "What does a small miner gain if its pool pays over Lightning?"),
        options: [l!("Más hash rate", "More hash rate"), l!("Cobrar sin esperar al mínimo ni pagar comisión de retirada", "Getting paid without waiting for the minimum or paying a withdrawal fee"), l!("Un subsidio mayor", "A bigger subsidy")],
        answer: 1, explain: l!("En la cadena, cada pago es una salida que cuesta comisión, y por eso los pools ponen mínimos. Por Lightning se paga desde 1 satoshi.", "On-chain, each payout is an output that costs a fee, which is why pools set minimums. Over Lightning payouts start at 1 satoshi.") },
    QuizDef { era: "halving4", q: l!("¿Cuántos bitcoin existirán como máximo?", "How many bitcoin will ever exist at most?"),
        options: [l!("Algo menos de 21 millones", "Slightly under 21 million"), l!("No hay límite", "There is no limit"), l!("210.000", "210,000")],
        answer: 0, explain: l!("210.000 × (50 + 25 + 12,5 + …) tiende a 21 millones y nunca los supera.", "210,000 × (50 + 25 + 12.5 + …) approaches 21 million and never exceeds it.") },
    QuizDef { era: "fees", q: l!("Cuando el subsidio tienda a cero, ¿qué pagará a los mineros?", "When the subsidy approaches zero, what will pay miners?"),
        options: [l!("Nada: la minería se acaba", "Nothing: mining ends"), l!("Las comisiones de las transacciones", "Transaction fees"), l!("Un subsidio nuevo automático", "A new automatic subsidy")],
        answer: 1, explain: l!("El diseño prevé que las comisiones sustituyan poco a poco al subsidio.", "The design expects fees to gradually take over from the subsidy.") },
];
/// Every checkpoint question of an era, in order.
pub fn quizzes_for(era: usize) -> Vec<&'static QuizDef> {
    ERAS.get(era).map(|e| QUIZ.iter().filter(|q| q.era == e.id).collect()).unwrap_or_default()
}
pub fn quiz_for(era: usize) -> Option<&'static QuizDef> {
    let id = ERAS.get(era)?.id;
    QUIZ.iter().find(|q| q.era == id)
}

// ---------------------------------------------------------------------------
// Unlucky-streak popups: from Chapter 10 (`pools`) onwards, hitting an active
// bad-luck streak pops up one of three memorylessness questions (~1 hour mean
// active play per trigger at x10). Each right first try grants +2% hash rate.
// ---------------------------------------------------------------------------
pub struct LuckQuiz {
    pub id: &'static str,
    pub title: L,
    pub q: L,
    pub options: [L; 3],
    pub answer: u8,
    pub explain: L,
}
pub const LUCK_QUIZ_BONUS: f64 = 0.02;
pub const LUCK_SOLO_EXP: f64 = 2.0;
pub const LUCK_SOLO_CAP: u64 = 50;
pub const LUCK_POOL_EXP: f64 = 3.0;
pub const LUCK_BLOCK_PPS: f64 = 4.1;
pub const LUCK_BLOCK_ANY: f64 = 4.6;
pub static LUCK_QUIZ: &[LuckQuiz] = &[
    LuckQuiz {
        id: "wait2h",
        title: l!("Dos horas sin bloque", "Two hours without a block"),
        q: l!("En una situación normal, sin cortes de mineros a escala global, lleva 2 horas sin caer un bloque. Desde ese momento, ¿cuál es el tiempo medio esperado hasta el próximo bloque?", "Under normal conditions, with no global miner shutdown, 2 hours have passed without a block. From that moment on, what is the expected average time until the next block?"),
        options: [l!("10 minutos: el trabajo anterior no determina el futuro", "10 minutes: past work does not determine the future"), l!("Menos de 10 min: con tanto esfuerzo ya queda menos", "Under 10 min: after so much effort, less time remains"), l!("Más de 10 min: si tarda tanto, tardará mucho más", "Over 10 min: if it took this long, it will take much longer")],
        answer: 0,
        explain: l!("Minar no tiene memoria: cada hash es independiente y el trabajo fallido se descarta. Desde cualquier instante, la espera media sigue siendo 10 minutos.", "Mining is memoryless: every hash is independent and failed work does not carry over. From any moment, the expected wait is still 10 minutes."),
    },
    LuckQuiz {
        id: "flapduck",
        title: l!("La falacia del minero", "The miner's fallacy"),
        q: l!("Un minero en solitario tiene mala suerte y se le escapan varios bloques seguidos. ¿Han aumentado sus probabilidades de encontrar el próximo bloque?", "A solo miner hits an unlucky streak and misses several blocks in a row. Have their chances of finding the next block increased?"),
        options: [l!("Sí: tras varios fallos seguidos, por estadística ya toca", "Yes: after several misses in a row, they are due for one"), l!("No: su probabilidad en el próximo bloque sigue igual", "No: their chance on the next block is unchanged"), l!("No, han bajado: la mala racha empeora el siguiente", "No, they dropped: the bad streak hurts the next try")],
        answer: 1,
        explain: l!("Creer que una mala racha acerca el siguiente acierto es la falacia del jugador. Cada bloque es un sorteo independiente proporcional a tu parte del hash.", "Believing a bad streak makes the next win more likely is the gambler's fallacy. Every block is an independent draw equal to your share of the hash rate."),
    },
    LuckQuiz {
        id: "fast5",
        title: l!("Cinco bloques en tres minutos", "Five blocks in three minutes"),
        q: l!("En una situación normal, acaban de caer 5 bloques seguidos en 3 minutos. Desde ese momento, ¿cuál es el tiempo medio esperado hasta el siguiente bloque?", "Under normal conditions, 5 blocks have just landed in 3 minutes. From that moment on, what is the expected average time until the next block?"),
        options: [l!("10 minutos: los bloques anteriores no condicionan el siguiente", "10 minutes: earlier blocks do not affect the next one"), l!("Menos de 10 min: la red viene rápida y caerá enseguida", "Under 10 min: the network is fast, so the next comes soon"), l!("Más de 10 min: tras 5 seguidos toca esperar para compensar", "Over 10 min: after 5 so quickly, it must slow to balance")],
        answer: 0,
        explain: l!("La red ni se «calienta» ni compensa las rachas rápidas. Mientras no cambie la dificultad, cada bloque nuevo es independiente y la espera media sigue siendo 10 minutos.", "The network neither gets hot nor balances fast streaks. Until difficulty adjusts, every new block is independent and the expected wait stays at 10 minutes."),
    },
];

// ---------------------------------------------------------------------------
// Glossary: unlocked as the campaign introduces each idea.
// ---------------------------------------------------------------------------
pub struct GlossDef {
    pub term: L,
    pub text: L,
    pub era: usize,
}
pub static GLOSSARY: &[GlossDef] = &[
    GlossDef { era: 0, term: l!("Hash", "Hash"), text: l!("Huella de tamaño fijo de cualquier dato. El mismo dato da siempre la misma huella; cambiar un solo carácter la cambia entera. No se puede calcular al revés.", "A fixed-size fingerprint of any data. The same data always gives the same fingerprint; changing one character changes all of it. It cannot be run backwards.") },
    GlossDef { era: 0, term: l!("Contador / nonce", "Counter / nonce"), text: l!("Número que se va cambiando para obtener un hash distinto en cada intento. En el juego, cada toque prueba un contador.", "A number you keep changing to get a different hash on each try. In the game, each tap tries one counter.") },
    GlossDef { era: 0, term: l!("Objetivo", "Target"), text: l!("Condición que debe cumplir el hash: empezar por cierto número de ceros, es decir, ser menor que un valor. Cuantos más ceros, menos hashes valen.", "The condition a hash must meet: start with a number of zeros, that is, be below a value. The more zeros, the fewer hashes qualify.") },
    GlossDef { era: 0, term: l!("Prueba de trabajo", "Proof of work"), text: l!("Un hash válido demuestra que alguien hizo, de media, muchos intentos. Encontrarlo cuesta; comprobarlo es un solo hash.", "A valid hash proves someone made, on average, many attempts. Finding it is costly; checking it is a single hash.") },
    GlossDef { era: 0, term: l!("Sello reutilizado", "Replayed stamp"), text: l!("Un sello válido copiado en otro mensaje. El receptor debe recordar los sellos ya vistos y rechazarlos. Bitcoin resuelve el mismo problema (el doble gasto) con la cadena.", "A valid stamp copied onto another message. The receiver must remember stamps already seen and reject them. Bitcoin solves the same problem (double spending) with the chain.") },
    GlossDef { era: 1, term: l!("Bloque", "Block"), text: l!("Lote de transacciones con una cabecera: hash del bloque anterior, resumen de las transacciones, hora, objetivo y nonce. El hash de la cabecera debe cumplir el objetivo.", "A batch of transactions with a header: previous block hash, a digest of the transactions, time, target and nonce. The header's hash must meet the target.") },
    GlossDef { era: 1, term: l!("Cadena de bloques", "Block chain"), text: l!("Cada bloque incluye el hash del anterior. Cambiar un bloque antiguo obliga a rehacer su trabajo y el de todos los posteriores, más rápido que el resto de la red.", "Each block includes the previous block's hash. Changing an old block means redoing its work and the work of every later block, faster than the rest of the network.") },
    GlossDef { era: 4, term: l!("Dificultad", "Difficulty"), text: l!("Cuántas veces más difícil es encontrar un bloque que con el objetivo más fácil. Con dificultad D hacen falta, de media, D × 2³² hashes por bloque.", "How many times harder it is to find a block than with the easiest target. At difficulty D it takes, on average, D × 2³² hashes per block.") },
    GlossDef { era: 4, term: l!("Reajuste", "Retarget"), text: l!("Cada 2.016 bloques se compara lo que tardaron con dos semanas y la dificultad se corrige en proporción (como mucho ×4 o ÷4). Así el ritmo vuelve a 10 minutos.", "Every 2,016 blocks the time they took is compared with two weeks and the difficulty is corrected in proportion (at most ×4 or ÷4). That brings the pace back to 10 minutes.") },
    GlossDef { era: 5, term: l!("Hashrate", "Hash rate"), text: l!("Hashes por segundo. kH, MH, GH, TH, PH, EH y ZH son mil, un millón, mil millones… hasta mil trillones. Tu probabilidad por bloque es tu hashrate dividido entre el total.", "Hashes per second. kH, MH, GH, TH, PH, EH and ZH are a thousand, a million, a billion… up to a sextillion. Your chance per block is your hash rate divided by the total.") },
    GlossDef { era: 5, term: l!("Subsidio", "Subsidy"), text: l!("Bitcoin nuevo que crea cada bloque para su minero. Empezó en 50 BTC y se reduce a la mitad cada 210.000 bloques.", "New bitcoin each block creates for its miner. It started at 50 BTC and halves every 210,000 blocks.") },
    GlossDef { era: 5, term: l!("Suerte y varianza", "Luck and variance"), text: l!("Los bloques llegan al azar: los intervalos siguen una distribución exponencial, con muchos cortos y algunos muy largos. Con poca parte de la red puedes pasar mucho tiempo sin bloque.", "Blocks arrive at random: intervals follow an exponential distribution, with many short ones and a few very long ones. With a small share you can go a long time without a block.") },
    GlossDef { era: 5, term: l!("Madurez de la recompensa", "Coinbase maturity"), text: l!("La recompensa de un bloque no se puede gastar hasta que haya 100 bloques encima (unas 17 horas). Si la cadena se reorganiza y un bloque queda fuera, su recompensa deja de existir; si ya se hubiera gastado, todos los pagos hechos con ella desaparecerían también. Con 100 bloques de espera eso es prácticamente imposible. La regla está en el programa desde la versión 0.1 y solo afecta a monedas recién minadas. En solitario la esperas tú; un pool puede pagarte antes de su propia caja. La minería fusionada encuentra bloques en otras cadenas, con sus propias reglas de madurez. El juego simplifica esa espera a 100 bloques Bitcoin.", "A block's reward cannot be spent until 100 blocks are on top of it (about 17 hours). If the chain reorganises and a block is left out, its reward ceases to exist; had it been spent, every payment made with it would vanish too. With a wait of 100 blocks that is practically impossible. The rule has been in the program since version 0.1 and only affects newly mined coins. Mining solo, you wait for it; a pool can pay you earlier from its own funds. Merged mining finds blocks on other chains with their own maturity rules. The game simplifies that wait to 100 Bitcoin blocks.") },
    GlossDef { era: 5, term: l!("Bloque génesis", "Genesis block"), text: l!("El bloque 0, creado por Satoshi el 3 de enero de 2009. Nadie más lo mina: viene escrito en el programa y todos los nodos parten de él. Lleva un titular de prensa de ese día: «The Times 03/Jan/2009 Chancellor on brink of second bailout for banks».", "Block 0, created by Satoshi on January 3, 2009. Nobody else mines it: it is written into the software and every node starts from it. It carries a newspaper headline from that day: “The Times 03/Jan/2009 Chancellor on brink of second bailout for banks”.") },
    GlossDef { era: 1, term: l!("Transacción coinbase", "Coinbase transaction"), text: l!("La primera transacción de cada bloque: crea la recompensa y la envía a quien lo minó. Como cada minero pone su propia dirección, todos buscan sobre datos distintos aunque partan del mismo bloque anterior.", "The first transaction of every block: it creates the reward and sends it to whoever mined it. Because every miner puts in their own address, they all search over different data even when they start from the same previous block.") },
    GlossDef { era: 1, term: l!("Doble SHA-256", "Double SHA-256"), text: l!("Bitcoin aplica SHA-256 dos veces a la cabecera del bloque: hash anterior, raíz de las transacciones, hora, objetivo y nonce. En el taller, cada toque calcula ese doble hash de verdad.", "Bitcoin applies SHA-256 twice to the block header: previous hash, transaction root, time, target and nonce. In the workshop, every tap really computes that double hash.") },
    GlossDef { era: 5, term: l!("La primera transacción", "The first transaction"), text: l!("El 12 de enero de 2009, en el bloque 170, Satoshi Nakamoto envió 10 BTC a Hal Finney. Fue la primera transacción de Bitcoin entre dos personas; hasta entonces los bloques solo contenían la recompensa de su minero.", "On January 12, 2009, in block 170, Satoshi Nakamoto sent 10 BTC to Hal Finney. It was the first Bitcoin transaction between two people; until then blocks only contained their miner's reward.") },
    GlossDef { era: 5, term: l!("Tipos de dirección", "Address types"), text: l!("P2PK (2009): pago directo a una clave pública, sin dirección. P2PKH (2009): empieza por 1, hash de la clave. P2SH (2012): empieza por 3, hash de un script. SegWit v0 (2017): empieza por bc1q. Taproot (2021): empieza por bc1p. Todas conviven: una moneda antigua sigue siendo válida.", "P2PK (2009): payment straight to a public key, no address. P2PKH (2009): starts with 1, hash of the key. P2SH (2012): starts with 3, hash of a script. SegWit v0 (2017): starts with bc1q. Taproot (2021): starts with bc1p. They all coexist: an old coin is still valid.") },
    GlossDef { era: 10, term: l!("Minería en pool", "Pool mining"), text: l!("Muchos mineros apuntan su hash al mismo bloque y se reparten la recompensa según el trabajo aportado. Ganas lo mismo de media, menos la comisión del pool, pero en pagos pequeños y frecuentes en vez de un premio grande muy de tarde en tarde. En el juego puedes elegir pool o solitario desde que existen (diciembre de 2010).", "Many miners point their hash at the same block and split the reward by work contributed. On average you earn the same, minus the pool fee, but in small frequent payments instead of a big prize once in a long while. In the game you can choose pool or solo from the moment pools exist (December 2010).") },
    GlossDef { era: 10, term: l!("Participación (share)", "Share"), text: l!("Un hash que no llega al objetivo de la red pero sí a uno mucho más fácil que fija el pool. No vale nada por sí mismo: demuestra cuánto trabajo aportas y con eso el pool calcula tu parte.", "A hash that misses the network target but meets a much easier one set by the pool. It is worth nothing by itself: it proves how much work you contribute, and the pool uses it to work out your part.") },
    GlossDef { era: 10, term: l!("Varianza", "Variance"), text: l!("Con el 0,1 % de la red encuentras, de media, un bloque de cada mil, pero pueden pasar tres mil sin ninguno. La media no cambia entre pool y solitario; lo que cambia es cuánto tiempo puedes pasar sin cobrar.", "With 0.1% of the network you find, on average, one block in a thousand, but three thousand can pass with none. The average is the same in a pool and solo; what changes is how long you may go unpaid.") },
    GlossDef { era: 7, term: l!("Watchdog", "Watchdog"), text: l!("Un programa o circuito que vigila que otro siga respondiendo y lo reinicia si se queda colgado. Nodos y mineros funcionan meses sin que nadie los mire: sin watchdog, una caída a medianoche son horas sin minar.", "A program or circuit that checks another one is still responding and restarts it if it hangs. Nodes and miners run for months unattended: without a watchdog, a crash at midnight means hours without mining.") },
    GlossDef { era: 5, term: l!("Madurez de la recompensa", "Coinbase maturity"), text: l!("En Bitcoin real, la recompensa de un bloque no puede gastarse hasta 100 bloques después. El juego la abona al instante para simplificar.", "In real Bitcoin, a block's reward cannot be spent until 100 blocks later. The game credits it at once to keep things simple.") },
    GlossDef { era: 8, term: l!("Desbordamiento de entero", "Integer overflow"), text: l!("Un número guardado en 64 bits tiene un máximo. Si una suma lo supera, da la vuelta y parece negativa o pequeña. En agosto de 2010 eso permitió crear 184.467 millones de BTC en el bloque 74.638. Hoy cada salida y cada suma se comprueban contra el límite de 21 millones.", "A number stored in 64 bits has a maximum. If a sum goes past it, it wraps around and looks negative or small. In August 2010 that allowed 184,467 million BTC to be created in block 74,638. Today every output and every sum is checked against the 21 million limit.") },
    GlossDef { era: 8, term: l!("Reorganización de la cadena", "Chain reorganisation"), text: l!("Cuando otra rama acumula más trabajo, los nodos se pasan a ella y los bloques de la rama abandonada dejan de contar. Así se deshizo el bloque del bug: 53 bloques después, la cadena corregida ya era la más larga.", "When another branch gathers more work, nodes switch to it and the abandoned branch's blocks stop counting. That is how the bug block was undone: 53 blocks later, the corrected chain was already the longest.") },
    GlossDef { era: 10, term: l!("Exchange (CEX)", "Exchange (CEX)"), text: l!("Empresa que cruza compras y ventas y guarda las monedas de sus clientes con sus propias claves. Lo que tienes dentro es un saldo que te debe. Mt. Gox (2014) y FTX (2022) quebraron con los fondos de sus clientes.", "A company that matches buys and sells and keeps its customers' coins under its own keys. What you have inside is a balance it owes you. Mt. Gox (2014) and FTX (2022) went bankrupt with their customers' funds.") },
    GlossDef { era: 12, term: l!("Autocustodia", "Self-custody"), text: l!("Guardar tú las claves privadas de tus monedas. Nadie puede congelarlas ni perderlas por ti; a cambio, la copia de seguridad es cosa tuya.", "Keeping the private keys of your coins yourself. Nobody can freeze them or lose them for you; in exchange, the backup is your job.") },
    GlossDef { era: 15, term: l!("Stablecoin", "Stablecoin"), text: l!("Token que promete valer siempre una unidad de una moneda, casi siempre el dólar. Tether (USDT) fue el primero grande y nació sobre Bitcoin en 2014. Su valor depende de que el emisor tenga y devuelva los dólares.", "A token that promises to be always worth one unit of a currency, nearly always the dollar. Tether (USDT) was the first big one and was born on Bitcoin in 2014. Its value depends on the issuer holding and returning the dollars.") },
    GlossDef { era: 16, term: l!("Intercambio atómico (HTLC)", "Atomic swap (HTLC)"), text: l!("Cambio de monedas entre dos cadenas sin intermediario. Cada parte bloquea lo suyo en un contrato con un secreto y un plazo (HTLC): o cobran los dos o cada uno recupera lo suyo.", "An exchange of coins between two chains with no intermediary. Each party locks theirs in a contract with a secret and a deadline (HTLC): either both collect or each gets their own back.") },
    GlossDef { era: 16, term: l!("Red Lightning", "Lightning Network"), text: l!("Red de canales de pago sobre Bitcoin. Dos partes bloquean bitcoin en la cadena y se pagan fuera de ella, al instante; un pago puede saltar por varios canales hasta su destino. A la cadena solo llegan aperturas y cierres.", "A network of payment channels on top of Bitcoin. Two parties lock bitcoin on-chain and pay each other off it, instantly; a payment can hop across several channels to its destination. Only openings and closings reach the chain.") },
    GlossDef { era: 16, term: l!("Canal de pago", "Payment channel"), text: l!("Una salida que exige dos firmas, y una serie de transacciones firmadas y sin publicar que reparten su saldo. Cada pago es una versión nueva del reparto. Publicar una antigua permite a la otra parte quedarse con todo.", "An output requiring two signatures, and a series of signed, unpublished transactions that split its balance. Each payment is a new version of the split. Publishing an old one lets the other party take everything.") },
    GlossDef { era: 16, term: l!("HTLC", "HTLC"), text: l!("Contrato con hash y plazo: «te pago si me enseñas el secreto de este hash antes de tal bloque; si no, recupero el dinero». Encadenando varios, un pago cruza canales de gente que no se conoce sin que nadie pueda quedárselo.", "Hash time-locked contract: “I pay you if you show me the secret behind this hash before such a block; otherwise I get the money back”. Chaining several, a payment crosses channels of people who do not know each other and nobody can keep it.") },
    GlossDef { era: 17, term: l!("Salida ancla", "Anchor output"), text: l!("Salida diminuta (330 satoshis) en una transacción de cierre de canal. Sirve para colgar de ella una transacción hija que pague la comisión que el padre no lleva.", "A tiny output (330 satoshis) in a channel closing transaction. It is there to hang a child transaction from it that pays the fee the parent lacks.") },
    GlossDef { era: 19, term: l!("Staking de bitcoin", "Bitcoin staking"), text: l!("Bloquear bitcoin en un script para respaldar otra red a cambio de un rendimiento. Bitcoin no lo necesita: su seguridad viene de la minería. El rendimiento se paga en otro token y las monedas quedan inmóviles durante el plazo.", "Locking bitcoin in a script to back another network in exchange for a yield. Bitcoin does not need it: its security comes from mining. The yield is paid in another token and the coins stay put for the term.") },
    GlossDef { era: 10, term: l!("Mantenedor", "Maintainer"), text: l!("Quien revisa los cambios del código y publica las versiones. Propone, pero no manda: cada persona decide qué programa ejecuta su nodo. Tras Satoshi, el primero fue Gavin Andresen.", "Whoever reviews changes to the code and publishes the releases. They propose but do not command: each person decides which program their node runs. After Satoshi, the first was Gavin Andresen.") },
    GlossDef { era: 10, term: l!("Clave de alerta", "Alert key"), text: l!("Una clave con la que se podía mostrar un aviso en todos los nodos. La creó Satoshi en 2010 y la tuvieron también Gavin Andresen y theymos. No movía monedas ni cambiaba reglas. El sistema se retiró en 2016.", "A key that could show a warning on every node. Satoshi created it in 2010, and Gavin Andresen and theymos held it too. It moved no coins and changed no rules. The system was retired in 2016.") },
    GlossDef { era: 10, term: l!("Ataque de mayoría (51 %)", "Majority attack (51%)"), text: l!("Con más de la mitad del hash rate, un minero acaba teniendo siempre la cadena más larga: puede deshacer pagos propios y dejar fuera transacciones. No puede gastar monedas ajenas ni crear más de la cuenta. Nunca se ha logrado en Bitcoin.", "With more than half of the hash rate a miner always ends up with the longest chain: it can undo payments of its own and leave transactions out. It cannot spend other people's coins or create more than allowed. It has never been achieved on Bitcoin.") },
    GlossDef { era: 3, term: l!("Bloque huérfano", "Stale block"), text: l!("Bloque válido que pierde la carrera contra otro de la misma altura. No queda en la cadena y no paga. Propagar rápido tus bloques reduce el riesgo.", "A valid block that loses the race against another at the same height. It does not stay in the chain and pays nothing. Propagating your blocks fast lowers the risk.") },
    GlossDef { era: 11, term: l!("Eficiencia (J/TH)", "Efficiency (J/TH)"), text: l!("Julios de electricidad por billón de hashes. Cuanto menor, mejor: más hashes con la misma potencia eléctrica.", "Joules of electricity per trillion hashes. Lower is better: more hashes from the same electrical power.") },
    GlossDef { era: 9, term: l!("Minería fusionada", "Merged mining"), text: l!("Minar dos cadenas con el mismo trabajo: el bloque de Bitcoin lleva dentro el hash de un bloque de la otra, y esa cadena lo acepta como prueba. Namecoin fue la primera (2011). No resta potencia a Bitcoin.", "Mining two chains with the same work: the Bitcoin block carries the hash of a block of the other chain, which accepts it as proof. Namecoin was the first (2011). It takes no hash rate away from Bitcoin.") },
    GlossDef { era: 11, term: l!("Efecto de red", "Network effect"), text: l!("Una moneda vale más cuanta más gente la acepta, la guarda y construye sobre ella. Bitcoin lleva una ventaja enorme en eso, y ninguna copia lo ha desplazado: se puede copiar el código, pero no los usuarios, los mineros ni la historia. Muchas monedas alternativas acaban sirviendo sobre todo para especular.", "A currency is worth more the more people accept it, hold it and build on it. Bitcoin has an enormous lead there, and no copy has displaced it: you can copy the code, but not the users, the miners or the history. Many alternative coins end up serving mostly for speculation.") },
    GlossDef { era: 11, term: l!("Falacia del coste hundido", "Sunk cost fallacy"), text: l!("Seguir con algo solo porque ya gastaste mucho en ello. Lo que pagaste por una máquina no vuelve, la uses o no: lo único que cuenta es si hoy rinde más de lo que consume. Los mineros que no apagan a tiempo el hardware viejo pierden electricidad y sitio que el nuevo aprovecharía mejor.", "Sticking with something only because you already spent a lot on it. What you paid for a machine is gone whether you use it or not: all that counts is whether it earns more today than it consumes. Miners who do not switch off old hardware in time waste electricity and room that new machines would use better.") },
    GlossDef { era: 12, term: l!("Halving", "Halving"), text: l!("Cada 210.000 bloques el subsidio se reduce a la mitad: 50, 25, 12,5, 6,25, 3,125… Por eso nunca habrá más de 21 millones de BTC.", "Every 210,000 blocks the subsidy is cut in half: 50, 25, 12.5, 6.25, 3.125… That is why there will never be more than 21 million BTC.") },
    GlossDef { era: 13, term: l!("Fallo de consenso", "Consensus failure"), text: l!("Ocurre cuando dos versiones del programa no se ponen de acuerdo sobre si un bloque es válido. La red se divide en dos cadenas hasta que la mayoría del hash se concentra en una. Por eso los cambios en las reglas de Bitcoin se hacen con muchísimo cuidado.", "It happens when two versions of the software disagree on whether a block is valid. The network splits into two chains until most of the hash rate gathers on one. That is why changes to Bitcoin's rules are made with extreme care.") },
    GlossDef { era: 16, term: l!("Ataque del 51 %", "51% attack"), text: l!("Quien controla más hash que el resto puede minar en secreto una cadena más larga y publicarla después, borrando pagos recientes. No puede robar monedas ajenas ni crear dinero. En monedas pequeñas esa mayoría se puede alquilar durante unas horas, o basta con que un gran minero de otra moneda con el mismo algoritmo apunte allí sus máquinas; en Bitcoin no hay máquinas suficientes en el mundo.", "Whoever controls more hash rate than everyone else can secretly mine a longer chain and publish it later, erasing recent payments. They cannot steal other people's coins or create money. On small coins that majority can be rented for a few hours, or a big miner of another coin with the same algorithm can simply point its machines there; on Bitcoin there are not enough machines in the world.") },
    GlossDef { era: 14, term: l!("ASIC", "ASIC"), text: l!("Chip de aplicación específica: solo calcula doble SHA-256, pero miles de veces más eficiente que un procesador normal.", "Application-specific chip: it only computes double SHA-256, but thousands of times more efficiently than a regular processor.") },
    GlossDef { era: 16, term: l!("Comisiones y mempool", "Fees and mempool"), text: l!("Las transacciones esperan en la mempool. Cada una ofrece una comisión; el minero elige cuáles incluir y se queda las comisiones de su bloque.", "Transactions wait in the mempool. Each one offers a fee; the miner chooses which to include and keeps the fees of their block.") },
    GlossDef { era: 16, term: l!("Peso del bloque", "Block weight"), text: l!("Desde SegWit, un bloque admite hasta 4 millones de unidades de peso. Los datos de firma pesan menos, así que caben más transacciones.", "Since SegWit, a block holds up to 4 million weight units. Signature data weighs less, so more transactions fit.") },
    GlossDef { era: 18, term: l!("Señalización", "Signalling"), text: l!("Los mineros marcan un bit de versión en sus bloques para indicar que están listos para una mejora. Taproot exigía el 90 % de una ventana de 2.016 bloques.", "Miners set a version bit in their blocks to show they are ready for an upgrade. Taproot required 90% of a 2,016-block window.") },
    GlossDef { era: 16, term: l!("Luke Dashjr y SegWit", "Luke Dashjr and SegWit"), text: l!("En octubre de 2015 Luke Dashjr hizo ver a los demás desarrolladores que SegWit podía activarse como soft fork, sin obligar a todos a actualizar a la vez. Años después, el descuento que SegWit aplica a los datos de firma abarató las inscripciones que él mismo combatió como spam. En 2026 dejó el pool OCEAN, que había cofundado, y siguió a la minoría que cambió a BLAKE2b.", "In October 2015 Luke Dashjr showed the other developers that SegWit could be activated as a soft fork, without forcing everyone to upgrade at once. Years later, the discount SegWit applies to signature data made cheap the inscriptions he himself fought as spam. In 2026 he left the OCEAN pool, which he had co-founded, and followed the minority that switched to BLAKE2b.") },
    GlossDef { era: 19, term: l!("Spam, filtros y comisiones", "Spam, filters and fees"), text: l!("¿Imágenes y tokens en la cadena son spam? En eso hay bastante acuerdo entre quienes desarrollan Bitcoin: es un uso que casi nadie defiende. Hasta el autor de las runas escribió que los tokens fungibles son «en un 99,9 % estafas y memes». El desacuerdo está en el remedio. Unos quieren que los nodos filtren esas transacciones (Luke Dashjr, Bitcoin Knots, las plantillas de OCEAN); sus críticos lo llaman censura. Otros responden que un filtro que los mineros se saltan cobrando no protege nada, y que el límite real es que el espacio del bloque es escaso y se paga. Es la idea de Hashcash de 1997: no juzgar el mensaje, cobrar por enviarlo.", "Are images and tokens on the chain spam? On that there is a good deal of agreement among those who develop Bitcoin: it is a use almost nobody defends. Even the author of runes wrote that fungible tokens are “99.9% scams and memes”. The disagreement is about the remedy. Some want nodes to filter those transactions (Luke Dashjr, Bitcoin Knots, OCEAN's templates); their critics call it censorship. Others answer that a filter miners bypass for a fee protects nothing, and that the real limit is that block space is scarce and paid for. It is the 1997 Hashcash idea: do not judge the message, charge for sending it.") },
    GlossDef { era: 19, term: l!("BRC-20", "BRC-20"), text: l!("Token experimental de marzo de 2023: cada operación (crear, acuñar, transferir) es una inscripción con un pequeño texto JSON. Los nodos de Bitcoin no saben nada de saldos: los calculan programas aparte leyendo todas esas inscripciones. Una transferencia necesita dos pasos y deja salidas diminutas en el conjunto UTXO.", "An experimental token from March 2023: every operation (deploy, mint, transfer) is an inscription holding a small JSON text. Bitcoin nodes know nothing about balances: separate programs work them out by reading all those inscriptions. A transfer takes two steps and leaves tiny outputs in the UTXO set.") },
    GlossDef { era: 19, term: l!("Runas", "Runes"), text: l!("Protocolo de tokens de Casey Rodarmor, activo desde el bloque 840.000. Los saldos viven en las UTXO, y cada transacción dice adónde van con un mensaje en una salida OP_RETURN, que los nodos no guardan en el conjunto UTXO. Su autor lo propuso como «reducción de daños» frente a BRC-20.", "Casey Rodarmor's token protocol, live since block 840,000. Balances live in UTXOs, and each transaction says where they go with a message in an OP_RETURN output, which nodes do not keep in the UTXO set. Its author proposed it as “harm reduction” compared with BRC-20.") },
    GlossDef { era: 19, term: l!("Satoshis raros", "Rare sats"), text: l!("La teoría de ordinales numera cada satoshi. El primero de cada bloque es «uncommon», el primero de cada periodo de dificultad «rare», el primero tras un halving «epic». Están en la coinbase del bloque: son de quien la cobra. Salvo el epic, valen muy poco frente al subsidio.", "Ordinal theory numbers every satoshi. The first of each block is “uncommon”, the first of each difficulty period “rare”, the first after a halving “epic”. They sit in the block's coinbase: they belong to whoever is paid by it. Except for the epic one, they are worth very little next to the subsidy.") },
    GlossDef { era: 20, term: l!("Comisión mínima de retransmisión", "Minimum relay fee"), text: l!("Lo mínimo que debe pagar una transacción para que un nodo la pase a los demás. Es un valor por defecto, no una regla: desde Bitcoin Core 29.1 (septiembre de 2025) es 0,1 satoshis por byte virtual, la décima parte que antes.", "The least a transaction must pay for a node to pass it on. It is a default, not a rule: since Bitcoin Core 29.1 (September 2025) it is 0.1 satoshis per virtual byte, a tenth of what it was.") },
    GlossDef { era: 20, term: l!("Ingreso por hash (hashprice)", "Hashprice"), text: l!("Lo que gana al día un minero por cada unidad de potencia, en dólares. Depende del precio, de las comisiones y de la dificultad. En 2026 marcó varias veces su mínimo histórico: por eso se apagan las máquinas menos eficientes y la dificultad baja.", "What a miner earns per day for each unit of hash rate, in dollars. It depends on the price, the fees and the difficulty. In 2026 it set its all-time low several times: which is why the least efficient machines switch off and difficulty falls.") },
    GlossDef { era: 20, term: l!("BIP-110", "BIP-110"), text: l!("Propuesta de 2025 para limitar durante un año, por consenso, los datos que caben en una transacción. Pedía el 55 % de los mineros y no pasó del 2,5 %. El 8 de agosto de 2026 sus nodos se quedaron en una cadena propia, y a finales de mes Bitcoin Knots cambió de prueba de trabajo.", "A 2025 proposal to limit for a year, by consensus, the data that fits in a transaction. It asked for 55% of miners and never passed 2.5%. On 8 August 2026 its nodes were left on a chain of their own, and at the end of the month Bitcoin Knots changed its proof of work.") },
    GlossDef { era: 20, term: l!("Ordenador cuántico", "Quantum computer"), text: l!("Máquina que, si llega a ser lo bastante grande, podría calcular una clave privada a partir de la pública. Amenaza las firmas, no la minería. A finales de 2026 no existe ninguna capaz. La defensa de hoy es no reutilizar direcciones; la de mañana, firmas poscuánticas.", "A machine that, if it ever becomes large enough, could work out a private key from the public one. It threatens signatures, not mining. In late 2026 none capable exists. Today's defence is not reusing addresses; tomorrow's, post-quantum signatures.") },
    GlossDef { era: 20, term: l!("Firma poscuántica", "Post-quantum signature"), text: l!("Firma que un ordenador cuántico no sabría falsificar. Las hay basadas en hash y en retículos. Todas ocupan mucho más que los 64 bytes de una firma Schnorr, así que caben menos transacciones por bloque.", "A signature a quantum computer could not forge. Some are hash-based, some lattice-based. All take far more than the 64 bytes of a Schnorr signature, so fewer transactions fit in a block.") },
    GlossDef { era: 19, term: l!("21 millones", "21 million"), text: l!("Suma de todos los subsidios: 210.000 × 50 × (1 + ½ + ¼ + …) ≈ 21 millones. El último satoshi se emitirá hacia 2140.", "The sum of all subsidies: 210,000 × 50 × (1 + ½ + ¼ + …) ≈ 21 million. The last satoshi will be issued around 2140.") },
];

// ---------------------------------------------------------------------------
// Milestones: real blocks the simulated chain passes through. Each one shows
// an animated scene, an explanation with the block's real figures and one
// question; a right answer gives a small permanent hash-rate bonus.
// Block figures were read from mempool.space when this build was made.
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MsScene {
    Utxo,
    Pizza,
    Script,
    Timelock,
    Segwit,
    Taproot,
    Inscription,
    Rune,
    /// Public key → hash → address, and the address formats by year.
    Address,
    /// A fee far larger than the payment (label = fee in BTC).
    Fee(&'static str, &'static str),
    LostSat,
    Fork,
    /// A minority chain splitting off (labels: minority, majority).
    Split(&'static str, &'static str),
    Unclaimed,
    BigBlock,
    Attack,
    /// An exchange with its door shut.
    Exchange,
    /// A token riding inside Bitcoin transactions.
    Token,
    /// Two chains swapping coins through one secret.
    Swap,
    /// Coins behind a time lock.
    Lock,
    /// One big figure and what it measures.
    Figure(&'static str, &'static str),
}
pub struct Milestone {
    pub id: &'static str,
    pub height: u64,
    pub date: L,
    pub title: L,
    pub text: L,
    pub scene: MsScene,
    pub q: L,
    pub options: [L; 3],
    pub answer: u8,
    pub explain: L,
    /// Real block figures: transactions, size in bytes, fees in satoshis, miner.
    pub txs: u32,
    pub size: u32,
    pub fees: u64,
    pub miner: &'static str,
    /// A curiosity rather than a protocol milestone (smaller bonus).
    pub curio: bool,
}
/// Permanent hash-rate bonus for each milestone question answered correctly.
pub const MILESTONE_BONUS: f64 = 0.02;
pub const CURIO_BONUS: f64 = 0.01;
impl Milestone {
    pub fn bonus(&self) -> f64 {
        if self.curio { CURIO_BONUS } else { MILESTONE_BONUS }
    }
}
pub static MILESTONES: &[Milestone] = &[
    Milestone { id: "firsttx", height: 170, date: l!("12 ene 2009", "Jan 12, 2009"), scene: MsScene::Utxo,
        title: l!("La primera transacción", "The first transaction"),
        text: l!("Satoshi envía 10 BTC a Hal Finney. Bitcoin no guarda saldos: guarda monedas sin gastar, llamadas UTXO. Una moneda se gasta siempre entera, así que Satoshi gasta una de 50 BTC y la transacción crea dos nuevas: 10 BTC para Hal y 40 BTC de cambio para él.",
                 "Satoshi sends 10 BTC to Hal Finney. Bitcoin keeps no balances: it keeps unspent coins, called UTXOs. A coin is always spent whole, so Satoshi spends a 50 BTC coin and the transaction creates two new ones: 10 BTC for Hal and 40 BTC of change for himself."),
        q: l!("Satoshi gastó una moneda de 50 BTC para pagar 10. ¿Qué pasó con el resto?", "Satoshi spent a 50 BTC coin to pay 10. What happened to the rest?"),
        options: [l!("Se quedó en la moneda original", "It stayed in the original coin"), l!("Volvió a él como una moneda nueva de 40 BTC", "It came back to him as a new 40 BTC coin"), l!("Se lo quedó el minero", "The miner kept it")],
        answer: 1, explain: l!("La moneda de 50 desaparece y nacen dos: 10 para Hal y 40 de cambio. Lo que no se asigna a nadie es la comisión del minero (aquí, cero).", "The 50 coin disappears and two are born: 10 for Hal and 40 of change. Whatever is assigned to no one is the miner's fee (here, zero)."),
        txs: 2, size: 490, fees: 0, miner: "?", curio: false },
    Milestone { id: "address", height: 728, date: l!("16 ene 2009", "Jan 16, 2009"), scene: MsScene::Address,
        title: l!("La primera dirección", "The first address"),
        text: l!("Hasta ahora se pagaba directamente a una clave pública, larga e incómoda: así cobró Hal sus 10 BTC. En este bloque aparece el primer pago a una dirección, que es el hash de la clave: más corta y con comprobación de errores. Después llegaron más formatos: las que empiezan por 3 (P2SH, 2012), por bc1q (SegWit, 2017) y por bc1p (Taproot, 2021).",
                 "Until now you paid straight to a public key, long and awkward: that is how Hal got his 10 BTC. This block holds the first payment to an address, which is the hash of the key: shorter and with error checking. More formats followed: those starting with 3 (P2SH, 2012), with bc1q (SegWit, 2017) and with bc1p (Taproot, 2021)."),
        q: l!("¿Qué es una dirección que empieza por 1?", "What is an address that starts with 1?"),
        options: [l!("La clave privada del dueño", "The owner's private key"), l!("Un número de cuenta que asigna la red", "An account number assigned by the network"), l!("El hash de una clave pública, con comprobación de errores", "The hash of a public key, with error checking")],
        answer: 2, explain: l!("La clave pública solo se revela al gastar. Quien paga solo necesita su hash, y un error al copiarlo se detecta.", "The public key is only revealed when spending. The payer just needs its hash, and a copying mistake is detected."),
        txs: 2, size: 489, fees: 0, miner: "?", curio: false },
    Milestone { id: "pizza", height: 57_043, date: l!("22 may 2010", "May 22, 2010"), scene: MsScene::Pizza,
        title: l!("Dos pizzas por 10.000 BTC", "Two pizzas for 10,000 BTC"),
        text: l!("Laszlo Hanyecz paga 10.000 BTC por dos pizzas: la primera compra conocida de algo físico con bitcoin. Para reunir esa cantidad su transacción junta 131 monedas pequeñas (entradas) en una sola salida de 10.000 BTC, sin cambio, y por eso ocupa casi 24 kB. Dejó 0,99 BTC de comisión al minero.",
                 "Laszlo Hanyecz pays 10,000 BTC for two pizzas: the first known purchase of something physical with bitcoin. To gather that amount his transaction combines 131 small coins (inputs) into a single 10,000 BTC output, with no change, which is why it takes almost 24 kB. He left a 0.99 BTC fee for the miner."),
        q: l!("¿Qué son las «entradas» de una transacción?", "What are the “inputs” of a transaction?"),
        options: [l!("Monedas anteriores sin gastar (UTXO) que se gastan ahora", "Earlier unspent coins (UTXOs) being spent now"), l!("Los bloques donde se confirma", "The blocks where it confirms"), l!("Las comisiones que paga", "The fees it pays")],
        answer: 0, explain: l!("Cada entrada gasta un UTXO anterior. Más entradas significan más datos, y una transacción más grande.", "Each input spends an earlier UTXO. More inputs mean more data, and a bigger transaction."),
        txs: 2, size: 23_835, fees: 99_000_000, miner: "?", curio: false },
    Milestone { id: "p2sh", height: 173_805, date: l!("1 abr 2012", "Apr 1, 2012"), scene: MsScene::Script,
        title: l!("P2SH: pagar a un script", "P2SH: pay to a script"),
        text: l!("Se activa BIP 16. Hasta ahora se pagaba a una clave. Con P2SH se paga al hash de un script, un pequeño programa con las condiciones para gastar, y quien gasta lo revela después. Así nacen las direcciones que empiezan por 3 y las carteras multifirma sencillas.",
                 "BIP 16 activates. Until now you paid to a key. With P2SH you pay to the hash of a script, a small program with the spending conditions, and the spender reveals it later. This gives us addresses starting with 3 and simple multisignature wallets."),
        q: l!("¿Qué hizo posible P2SH?", "What did P2SH make possible?"),
        options: [l!("Bloques más grandes", "Bigger blocks"), l!("Minar sin electricidad", "Mining without electricity"), l!("Pagar al hash de un script, como una cartera 2 de 3 firmas", "Paying to the hash of a script, such as a 2-of-3 signature wallet")],
        answer: 2, explain: l!("Quien paga solo ve un hash corto; las condiciones (por ejemplo, 2 de 3 firmas) las aporta quien gasta.", "The payer only sees a short hash; the conditions (for example, 2 of 3 signatures) are supplied by the spender."),
        txs: 106, size: 52_958, fees: 13_670_000, miner: "BTC Guild", curio: false },
    Milestone { id: "csv", height: 419_328, date: l!("4 jul 2016", "Jul 4, 2016"), scene: MsScene::Timelock,
        title: l!("CSV: bloqueos de tiempo relativos", "CSV: relative timelocks"),
        text: l!("Se activan BIP 68, 112 y 113. Una moneda puede exigir que pasen N bloques desde su confirmación antes de poder gastarse. Parece poco, pero es la pieza que permite canales de pago como los de Lightning: da tiempo a reclamar si la otra parte hace trampa.",
                 "BIPs 68, 112 and 113 activate. A coin can require N blocks to pass after it confirms before it can be spent. It sounds small, but it is the piece that enables payment channels such as Lightning's: it gives you time to object if the other party cheats."),
        q: l!("Una moneda con un bloqueo CSV de 144 bloques…", "A coin with a 144-block CSV lock…"),
        options: [l!("caduca a los 144 bloques", "expires after 144 blocks"), l!("no puede gastarse hasta 144 bloques después de confirmarse", "cannot be spent until 144 blocks after it confirms"), l!("paga 144 veces", "pays 144 times")],
        answer: 1, explain: l!("144 bloques son un día aproximadamente. El bloqueo es relativo: cuenta desde que la propia moneda se confirma.", "144 blocks is about a day. The lock is relative: it counts from when the coin itself confirms."),
        txs: 1667, size: 988_066, fees: 55_670_839, miner: "KanoPool", curio: false },
    Milestone { id: "segwit", height: 481_824, date: l!("24 ago 2017", "Aug 24, 2017"), scene: MsScene::Segwit,
        title: l!("SegWit se activa", "SegWit activates"),
        text: l!("Las firmas (el «testigo») dejan de formar parte del identificador de la transacción, lo que impide alterarlo desde fuera. El límite de 1 MB se sustituye por 4 millones de unidades de peso, donde los datos de firma cuentan menos. Aparecen las direcciones que empiezan por bc1q.",
                 "Signatures (the “witness”) stop being part of the transaction identifier, which prevents third parties from altering it. The 1 MB limit is replaced by 4 million weight units, where signature data counts less. Addresses starting with bc1q appear."),
        q: l!("Desde SegWit, ¿qué limita lo que cabe en un bloque?", "Since SegWit, what limits what fits in a block?"),
        options: [l!("El peso: 4 millones de unidades", "Weight: 4 million units"), l!("El número de transacciones", "The number of transactions"), l!("Los BTC que se mueven", "The BTC being moved")],
        answer: 0, explain: l!("Cada byte normal pesa 4 unidades y cada byte de testigo pesa 1. Por eso un bloque puede superar 1 MB de tamaño real.", "Each ordinary byte weighs 4 units and each witness byte weighs 1. That is why a block can exceed 1 MB of actual size."),
        txs: 1866, size: 989_323, fees: 212_514_269, miner: "BTCC", curio: false },
    Milestone { id: "taproot", height: 709_632, date: l!("14 nov 2021", "Nov 14, 2021"), scene: MsScene::Taproot,
        title: l!("Taproot se activa", "Taproot activates"),
        text: l!("Llegan las firmas Schnorr, que permiten combinar varias firmas en una. Una moneda Taproot se puede gastar con una sola clave o con una rama de un árbol de scripts, y solo se revela la rama usada. Un acuerdo entre varias personas puede verse igual que un pago corriente. Sus direcciones empiezan por bc1p.",
                 "Schnorr signatures arrive, allowing several signatures to be combined into one. A Taproot coin can be spent with a single key or with one branch of a tree of scripts, and only the branch used is revealed. An agreement among several people can look just like an ordinary payment. Its addresses start with bc1p."),
        q: l!("Con Taproot, un gasto multifirma en el que todos cooperan…", "With Taproot, a multisignature spend where everyone cooperates…"),
        options: [l!("ocupa el doble", "takes twice the space"), l!("necesita 2.016 bloques", "needs 2,016 blocks"), l!("se ve como un pago normal de una sola firma", "looks like a normal single-signature payment")],
        answer: 2, explain: l!("Las claves se combinan en una y se publica una sola firma: más privacidad y menos datos.", "The keys are combined into one and a single signature is published: more privacy and less data."),
        txs: 2043, size: 1_410_904, fees: 10_380_137, miner: "F2Pool", curio: false },
    Milestone { id: "inscription", height: 767_430, date: l!("14 dic 2022", "Dec 14, 2022"), scene: MsScene::Inscription,
        title: l!("La primera inscripción", "The first inscription"),
        text: l!("Casey Rodarmor publica la inscripción 0: una pequeña imagen guardada dentro de una transacción Taproot. La teoría de los ordinales numera cada satoshi según el orden en que se minó, y una inscripción asocia datos a uno de ellos. Los datos van en el testigo, que pesa menos, y pagan comisión como cualquier otro.",
                 "Casey Rodarmor publishes inscription 0: a small image stored inside a Taproot transaction. Ordinal theory numbers every satoshi by the order it was mined, and an inscription attaches data to one of them. The data goes in the witness, which weighs less, and pays fees like anything else."),
        q: l!("¿Dónde están guardados los datos de una inscripción?", "Where is an inscription's data stored?"),
        options: [l!("En un servidor externo", "On an external server"), l!("En el testigo de una transacción, dentro de un bloque", "In a transaction's witness, inside a block"), l!("En la cabecera del bloque", "In the block header")],
        answer: 1, explain: l!("Están en la propia cadena. Por eso compiten por el espacio del bloque con los pagos y elevan las comisiones cuando hay demanda.", "It is on the chain itself. That is why it competes for block space with payments and pushes fees up when demand is high."),
        txs: 2332, size: 1_582_942, fees: 11_813_647, miner: "Foundry USA", curio: false },
    Milestone { id: "rune", height: 840_000, date: l!("20 abr 2024", "Apr 20, 2024"), scene: MsScene::Rune,
        title: l!("La primera runa, en el bloque del halving", "The first rune, in the halving block"),
        text: l!("El protocolo Runes se estrena justo en el bloque 840.000. Una runa es una ficha cuyos saldos viven en UTXO normales; las instrucciones van en una salida OP_RETURN. Tanta gente quiso entrar en ese bloque que sus comisiones sumaron 37,6 BTC, doce veces el subsidio recién reducido a 3,125 BTC.",
                 "The Runes protocol launches right at block 840,000. A rune is a token whose balances live in ordinary UTXOs; its instructions go in an OP_RETURN output. So many people wanted into that block that its fees added up to 37.6 BTC, twelve times the subsidy just cut to 3.125 BTC."),
        q: l!("En el bloque 840.000 las comisiones fueron 37,6 BTC. ¿Y el subsidio?", "In block 840,000 the fees were 37.6 BTC. And the subsidy?"),
        options: [l!("3,125 BTC: las comisiones lo multiplicaron por doce", "3.125 BTC: fees were twelve times as much"), l!("6,25 BTC", "6.25 BTC"), l!("37,6 BTC también", "37.6 BTC as well")],
        answer: 0, explain: l!("Fue el primer bloque tras el cuarto halving. En ese bloque, las comisiones aportaron a los mineros más ingresos que el subsidio.", "It was the first block after the fourth halving. In that block, fees paid miners more than the subsidy."),
        txs: 3050, size: 2_325_617, fees: 3_762_561_499, miner: "ViaBTC", curio: false },
    // ---- Curiosities ---------------------------------------------------------
    Milestone { id: "lostsat", height: 124_724, date: l!("18 may 2011", "May 18, 2011"), scene: MsScene::LostSat,
        title: l!("El satoshi que nunca existió", "The satoshi that never existed"),
        text: l!("El minero de este bloque podía cobrar 50 BTC de subsidio más 0,01 de comisiones, pero su programa reclamó 49,99999999. Las reglas permiten cobrar de menos, nunca de más. Lo que no se reclama no va a ninguna parte: simplemente no llega a existir.",
                 "This block's miner could claim a 50 BTC subsidy plus 0.01 in fees, but their software claimed 49.99999999. The rules allow claiming less, never more. What is not claimed goes nowhere: it simply never comes into existence."),
        q: l!("Un minero reclama menos recompensa de la permitida. ¿Qué pasa con la diferencia?", "A miner claims less reward than allowed. What happens to the difference?"),
        options: [l!("Se le abona en el bloque siguiente", "It is credited in the next block"), l!("No se crea nunca: nadie puede recuperarla", "It is never created: nobody can recover it"), l!("Se reparte entre los nodos", "It is shared among the nodes")],
        answer: 1, explain: l!("Por casos así, el total real de bitcoin será algo menor que los 21 millones teóricos.", "Because of cases like this, the real total of bitcoin will be slightly under the theoretical 21 million."),
        txs: 8, size: 3655, fees: 1_000_000, miner: "?", curio: true },
    Milestone { id: "fee200", height: 254_642, date: l!("28 ago 2013", "Aug 28, 2013"), scene: MsScene::Fee("200", "0,1"),
        title: l!("200 BTC de propina", "A 200 BTC tip"),
        text: l!("Una transacción de este bloque paga 200 BTC de comisión. La comisión no se escribe en ningún sitio: es lo que sobra entre las monedas que gastas y las salidas que creas. Si te olvidas de crear la salida de cambio, todo lo que sobra es para el minero.",
                 "One transaction in this block pays a 200 BTC fee. The fee is not written anywhere: it is whatever is left between the coins you spend and the outputs you create. If you forget to create the change output, everything left over goes to the miner."),
        q: l!("Gastas una moneda de 200,1 BTC y creas una única salida de 0,1 BTC. ¿Cuál es la comisión?", "You spend a 200.1 BTC coin and create a single 0.1 BTC output. What is the fee?"),
        options: [l!("0,1 BTC", "0.1 BTC"), l!("Ninguna", "None"), l!("200 BTC", "200 BTC")],
        answer: 2, explain: l!("Comisión = entradas − salidas = 200,1 − 0,1. Las carteras crean el cambio por ti; quien construye la transacción a mano puede olvidarlo.", "Fee = inputs − outputs = 200.1 − 0.1. Wallets create the change for you; someone building the transaction by hand can forget it."),
        txs: 584, size: 234_659, fees: 20_022_600_217, miner: "ASICMiner", curio: true },
    Milestone { id: "fee291", height: 409_008, date: l!("26 abr 2016", "Apr 26, 2016"), scene: MsScene::Fee("291", "0,0001"),
        title: l!("El bloque con más comisiones de la historia", "The block with the highest fees in history"),
        text: l!("Alguien envía una cantidad minúscula y deja 291 BTC de comisión, casi con seguridad por error. Es el récord medido en BTC: las comisiones del bloque suman 291,5 BTC, cuando el subsidio era de 25. Ni el bloque del halving de 2024, con sus runas, se acercó (37,6 BTC).",
                 "Someone sends a tiny amount and leaves a 291 BTC fee, almost certainly by mistake. It is the record measured in BTC: the block's fees add up to 291.5 BTC, when the subsidy was 25. Not even the 2024 halving block, with its runes, came close (37.6 BTC)."),
        q: l!("¿Puede el remitente recuperar una comisión pagada por error?", "Can the sender get back a fee paid by mistake?"),
        options: [l!("Sí, anulando la transacción", "Yes, by cancelling the transaction"), l!("Solo si el minero decide devolvérsela", "Only if the miner decides to give it back"), l!("Sí, pasados 100 bloques", "Yes, after 100 blocks")],
        answer: 1, explain: l!("Una transacción confirmada no se deshace. A veces el minero la devuelve por cortesía; el protocolo no le obliga.", "A confirmed transaction cannot be undone. Sometimes the miner returns it as a courtesy; the protocol does not require it."),
        txs: 1962, size: 998_129, fees: 29_153_275_103, miner: "BitClub", curio: true },
    Milestone { id: "attack51", height: 523_000, date: l!("16 may 2018", "May 16, 2018"), scene: MsScene::Attack,
        title: l!("Ataque del 51 % a una moneda pequeña", "A 51% attack on a small coin"),
        text: l!("Mientras Bitcoin mina este bloque, Bitcoin Gold, una moneda mucho menor, sufre un ataque: alguien alquila más potencia que todos sus mineros juntos, deposita monedas en exchanges, las vende, y luego publica una cadena secreta más larga en la que ese depósito nunca existió. Se lleva unos 18 millones de dólares. Bitcoin Gold usa otro algoritmo, y por eso hubo que alquilar. Una moneda que comparte SHA-256 con Bitcoin, como Bitcoin Cash, está expuesta a algo más sencillo: que un gran minero de Bitcoin apunte allí sus propias máquinas.",
                 "While Bitcoin mines this block, Bitcoin Gold, a much smaller coin, is under attack: someone rents more hash rate than all its miners combined, deposits coins on exchanges, sells them, and then publishes a longer secret chain in which that deposit never existed. They take about 18 million dollars. Bitcoin Gold uses another algorithm, which is why the hash had to be rented. A coin that shares SHA-256 with Bitcoin, such as Bitcoin Cash, is exposed to something simpler: a big Bitcoin miner pointing its own machines at it."),
        q: l!("¿Por qué un exchange espera varias confirmaciones antes de abonar un depósito?", "Why does an exchange wait for several confirmations before crediting a deposit?"),
        options: [l!("Porque cada bloque encima hace más caro reescribir ese pago", "Because each block on top makes rewriting that payment more expensive"), l!("Porque así cobra más comisión", "Because that way it charges more fees"), l!("Porque la ley lo exige", "Because the law requires it")],
        answer: 0, explain: l!("Para deshacer un pago con 6 confirmaciones hay que rehacer 6 bloques más rápido que el resto. Has desbloqueado el Laboratorio de ataque en «Más».", "To undo a payment with 6 confirmations you must redo 6 blocks faster than everyone else. You have unlocked the Attack lab under “More”."),
        txs: 1497, size: 585_538, fees: 17_257_102, miner: "BTC.com", curio: true },
    Milestone { id: "unclaimed", height: 501_726, date: l!("30 dic 2017", "Dec 30, 2017"), scene: MsScene::Unclaimed,
        title: l!("El bloque que no cobró nada", "The block that claimed nothing"),
        text: l!("Este bloque solo contiene su transacción de recompensa, ocupa 200 bytes y su minero reclama 0 BTC. Los 12,5 BTC del subsidio no se crearon nunca. Fue un fallo del programa del minero, y es la mayor cantidad perdida de este modo.",
                 "This block contains only its reward transaction, takes 200 bytes, and its miner claims 0 BTC. The 12.5 BTC subsidy was never created. It was a bug in the miner's software, and it is the largest amount lost this way."),
        q: l!("Tras este bloque, el total de bitcoin que llegará a existir…", "After this block, the total bitcoin that will ever exist…"),
        options: [l!("sigue siendo exactamente 21 millones", "is still exactly 21 million"), l!("sube 12,5 BTC", "rises by 12.5 BTC"), l!("es 12,5 BTC menor de lo previsto", "is 12.5 BTC lower than planned")],
        answer: 2, explain: l!("El calendario de emisión es un máximo. Cada recompensa no reclamada lo reduce para siempre.", "The issuance schedule is a maximum. Every unclaimed reward lowers it for good."),
        txs: 1, size: 200, fees: 0, miner: "?", curio: true },
    Milestone { id: "bigblock", height: 774_628, date: l!("1 feb 2023", "Feb 1, 2023"), scene: MsScene::BigBlock,
        title: l!("El bloque más grande: 3,96 MB", "The biggest block: 3.96 MB"),
        text: l!("Solo 63 transacciones, pero una de ellas es una inscripción con una imagen de casi 4 MB. Cabe porque los datos de testigo pesan una unidad por byte en vez de cuatro. El bloque roza el límite de 4 millones de unidades de peso y, aun así, solo pagó 0,0088 BTC en comisiones.",
                 "Only 63 transactions, but one of them is an inscription with an image of almost 4 MB. It fits because witness data weighs one unit per byte instead of four. The block brushes the limit of 4 million weight units and still paid only 0.0088 BTC in fees."),
        q: l!("¿Cómo cabe un bloque de 3,96 MB si el límite antiguo era 1 MB?", "How does a 3.96 MB block fit if the old limit was 1 MB?"),
        options: [l!("Casi todo era testigo, que pesa la cuarta parte", "Almost all of it was witness data, which weighs a quarter"), l!("El minero pagó un permiso especial", "The miner paid for a special permit"), l!("Ese día se subió el límite", "The limit was raised that day")],
        answer: 0, explain: l!("3,96 MB de testigo son unos 3,96 millones de unidades de peso: justo por debajo de los 4 millones.", "3.96 MB of witness data is about 3.96 million weight units: just under the 4 million."),
        txs: 63, size: 3_955_272, fees: 875_047, miner: "Luxor", curio: true },
    Milestone { id: "fee83", height: 818_087, date: l!("23 nov 2023", "Nov 23, 2023"), scene: MsScene::Fee("83,65", "55,77"),
        title: l!("83 BTC por mover 139", "83 BTC to move 139"),
        text: l!("Una transacción mueve 139 BTC y deja 83,65 de comisión: más de la mitad se queda en el camino. Las comisiones del bloque suman 85,2 BTC frente a un subsidio de 6,25. La comisión entera es para quien mina el bloque que la incluye.",
                 "One transaction moves 139 BTC and leaves 83.65 as a fee: more than half is lost along the way. The block's fees add up to 85.2 BTC against a 6.25 subsidy. The whole fee goes to whoever mines the block that includes it."),
        q: l!("¿Quién recibe la comisión de una transacción?", "Who receives a transaction's fee?"),
        options: [l!("Se reparte entre todos los mineros", "It is split among all miners"), l!("El minero del bloque que la incluye", "The miner of the block that includes it"), l!("Se destruye", "It is destroyed")],
        answer: 1, explain: l!("Por eso los mineros ordenan las transacciones por comisión: cada una es ingreso directo para su bloque.", "That is why miners sort transactions by fee: each one is direct income for their block."),
        txs: 4179, size: 1_608_824, fees: 8_521_634_113, miner: "AntPool", curio: true },
    Milestone { id: "gox", height: 284_546, date: l!("7 feb 2014", "Feb 7, 2014"), scene: MsScene::Exchange,
        title: l!("Mt. Gox cierra la ventanilla", "Mt. Gox shuts the window"),
        text: l!("Mt. Gox, el exchange abierto en julio de 2010, detiene hoy todas las retiradas de bitcoin. A principios de 2014 pasaba por él más del 70 % del comercio de bitcoin. El 28 de febrero se declara en quiebra: faltan 850.000 BTC, de los que más tarde aparecen 200.000 en un monedero viejo. Quien tenía monedas dentro tenía un apunte en una base de datos, no monedas.",
                 "Mt. Gox, the exchange opened in July 2010, halts all bitcoin withdrawals today. By early 2014 over 70% of bitcoin trading went through it. On February 28 it files for bankruptcy: 850,000 BTC are missing, of which 200,000 later turn up in an old wallet. Whoever had coins inside had an entry in a database, not coins."),
        q: l!("¿De quién son los bitcoin que dejas en un exchange?", "Whose are the bitcoin you leave on an exchange?"),
        options: [l!("Tuyos: figuran a tu nombre", "Yours: they are under your name"), l!("Del exchange, que te debe esa cantidad", "The exchange's, which owes you that amount"), l!("De los mineros", "The miners'")],
        answer: 1, explain: l!("En la cadena las monedas están en direcciones del exchange, con sus claves. Tú tienes una promesa de pago, que vale lo que valga quien la hace.", "On the chain the coins sit in the exchange's addresses, under its keys. You hold a promise of payment, worth whatever the one making it is worth."),
        txs: 155, size: 49_207, fees: 6_413_557, miner: "F2Pool", curio: true },
    Milestone { id: "tether", height: 324_140, date: l!("6 oct 2014", "Oct 6, 2014"), scene: MsScene::Token,
        title: l!("Un dólar dentro de Bitcoin", "A dollar inside Bitcoin"),
        text: l!("Una transacción de este bloque crea la propiedad n.º 31 de la capa Omni: «TetherUS». Su descripción dice «The next paradigm of money». Dos horas después, en el bloque 324.157, se emiten los primeros 100. Tether, anunciado en julio como Realcoin, nace así sobre Bitcoin: sus datos van escondidos en salidas multifirma de transacciones corrientes, y los nodos de Bitcoin los guardan sin saber qué son.",
                 "A transaction in this block creates property no. 31 of the Omni layer: “TetherUS”. Its description reads “The next paradigm of money.” Two hours later, in block 324,157, the first 100 are issued. Tether, announced in July as Realcoin, is thus born on Bitcoin: its data is tucked into multisig outputs of ordinary transactions, and Bitcoin nodes store it without knowing what it is."),
        q: l!("¿Qué comprueban los nodos de Bitcoin de un token como ese?", "What do Bitcoin nodes check about a token like that?"),
        options: [l!("Que hay dólares en el banco", "That there are dollars in the bank"), l!("Nada del token: solo que la transacción de bitcoin es válida", "Nothing about the token: only that the bitcoin transaction is valid"), l!("Que nadie emite de más", "That nobody issues too many")],
        answer: 1, explain: l!("Las reglas del token las interpreta otro programa, y el respaldo en dólares depende de fiarse del emisor. Bitcoin solo ordena y guarda los datos.", "The token's rules are interpreted by another program, and the dollar backing depends on trusting the issuer. Bitcoin only orders and stores the data."),
        txs: 803, size: 483_941, fees: 12_491_233, miner: "GHash.IO", curio: true },
    Milestone { id: "swap", height: 486_500, date: l!("22 sep 2017", "Sep 22, 2017"), scene: MsScene::Swap,
        title: l!("Cambiar monedas sin fiarse de nadie", "Swapping coins without trusting anyone"),
        text: l!("En este bloque se cobra un contrato de intercambio atómico: 0,1337 BTC que solo salían mostrando un secreto, o que volvían a su dueño pasada una fecha. Al mostrarlo aquí, la otra parte puede usar ese mismo secreto para cobrar en la otra cadena. Ese día Charlie Lee anunció un intercambio de Litecoin por Bitcoin; la idea la había descrito Tier Nolan en el foro en 2013. O se cumplen los dos pagos o ninguno, y no hay exchange en medio.",
                 "In this block an atomic swap contract is redeemed: 0.1337 BTC that could only leave by revealing a secret, or return to their owner after a date. By revealing it here, the other party can use that same secret to collect on the other chain. That day Charlie Lee announced a swap of Litecoin for Bitcoin; Tier Nolan had described the idea on the forum in 2013. Either both payments happen or neither does, and there is no exchange in the middle."),
        q: l!("¿Qué pasa si una de las partes desaparece a mitad del intercambio?", "What happens if one party vanishes halfway through the swap?"),
        options: [l!("La otra pierde sus monedas", "The other loses their coins"), l!("Pasado el plazo, cada uno recupera lo suyo", "After the deadline, each gets their own back"), l!("Decide un árbitro", "An arbiter decides")],
        answer: 1, explain: l!("Cada contrato lleva un candado de tiempo: si nadie muestra el secreto antes de la fecha, las monedas vuelven a quien las puso.", "Each contract carries a time lock: if nobody reveals the secret before the date, the coins return to whoever put them in."),
        txs: 2613, size: 1_031_068, fees: 57_560_852, miner: "AntPool", curio: true },
    Milestone { id: "babylon", height: 857_910, date: l!("22 ago 2024", "Aug 22, 2024"), scene: MsScene::Lock,
        title: l!("1.000 BTC bajo llave en seis bloques", "1,000 BTC locked up in six blocks"),
        text: l!("Babylon abre su staking de bitcoin con un tope de 1.000 BTC y un máximo de 0,05 por transacción: hacen falta unas 21.000 transacciones, y todas quieren entrar ya. Las comisiones de este bloque suman 9,5 BTC, frente a 0,14 del anterior; el tope se llena en 74 minutos. Los que entran bloquean sus monedas 64.000 bloques y, durante meses, cobran solo puntos «sin valor monetario». Los mineros cobran al momento, y en bitcoin.",
                 "Babylon opens its bitcoin staking with a cap of 1,000 BTC and a maximum of 0.05 per transaction: it takes some 21,000 transactions, and all of them want in now. This block's fees add up to 9.5 BTC, against 0.14 in the one before; the cap fills in 74 minutes. Those who get in lock their coins for 64,000 blocks and, for months, earn only points “with no monetary value”. The miners are paid at once, and in bitcoin."),
        q: l!("¿Quién ganó bitcoin con seguridad ese día?", "Who earned bitcoin for certain that day?"),
        options: [l!("Los que bloquearon sus monedas", "Those who locked their coins"), l!("Los mineros, con las comisiones", "The miners, through the fees"), l!("Nadie", "Nobody")],
        answer: 1, explain: l!("Quien bloqueó pagó comisión por entrar y recibió puntos. La comisión, en cambio, fue ingreso directo del minero de cada bloque.", "Whoever locked coins paid a fee to get in and received points. The fee, on the other hand, was direct income for the miner of each block."),
        txs: 4404, size: 1_230_346, fees: 951_511_959, miner: "AntPool", curio: true },
    Milestone { id: "capitulation2011", height: 151_200, date: l!("31 oct 2011", "Oct 31, 2011"), scene: MsScene::Figure("−18,03 %", "DIFFICULTY"),
        title: l!("La gran caída de 2011", "The great drop of 2011"),
        text: l!("Tras caer el precio de 32 a 2 dólares, muchos mineros dejaron de creer en Bitcoin y apagaron sus equipos. Con bloques más lentos se acumulan más transacciones y comisiones en cada bloque mientras el reajuste se estira, hasta que aquí la dificultad baja un 18,03 %. Lejos de desmotivarte, ves una oportunidad: cobras más comisiones por bloque durante el frenazo y más bloques tras el ajuste.",
                 "After the price crashed from 32 to 2 dollars, many miners stopped believing in Bitcoin and shut off their rigs. Slower blocks pack more waiting transactions and fees into each block while the retarget stretches out, until difficulty drops 18.03% here. Far from losing heart, you see an opportunity: more fees per block during the slowdown, and more blocks after the drop."),
        q: l!("Cuando muchos mineros apagan sus equipos tras un reajuste, ¿qué ocurre con quienes siguen minando?", "When many miners shut off their rigs after a retarget, what happens for those who keep mining?"),
        options: [l!("La red se detiene hasta que vuelvan", "The network stops until they return"), l!("Los bloques se frenan, acumulan más comisiones y luego baja la dificultad", "Blocks slow down, gather more fees per block, and then difficulty drops"), l!("El subsidio sube para compensarlos", "The subsidy rises to compensate them")],
        answer: 1, explain: l!("Con bloques más lentos entran más transacciones y comisiones en cada bloque; luego la regla baja la dificultad y quien siguió minando gana mayor parte de todos los bloques.", "While blocks are slower, more transactions and fees accumulate per block; then the rule lowers difficulty and whoever stayed online wins a larger share of every block."),
        txs: 38, size: 12_480, fees: 1_150_000, miner: "?", curio: false },
    Milestone { id: "chinaban", height: 689_472, date: l!("3 jul 2021", "Jul 3, 2021"), scene: MsScene::Figure("−27,94 %", "DIFFICULTY"),
        title: l!("La mayor caída de dificultad: −27,94 %", "The biggest difficulty drop: −27.94%"),
        text: l!("China prohíbe la minería y casi la mitad del hash mundial se apaga. La ventana de 2.016 bloques tarda más de 19 días en vez de 14: al espaciarse los bloques, llegan más transacciones entre uno y otro y suben las comisiones por bloque (y la puja si se llenan). En este bloque la dificultad cae un 27,94 %, récord histórico, y quien siguió encendido pasa a minar muchos más bloques.",
                 "China bans mining and nearly half the world's hash rate goes dark. The 2,016-block window takes over 19 days instead of 14: with blocks further apart, more transactions arrive between them, lifting fees per block (and fee bidding when blocks fill). At this block difficulty falls 27.94%, an all-time record, and miners who stayed online immediately find far more blocks."),
        q: l!("Si se apaga casi la mitad del hash tras un reajuste, ¿qué pasa con la ventana de 2.016 bloques?", "If nearly half the hash rate shuts off after a retarget, what happens to the 2,016-block window?"),
        options: [l!("Se acorta a la mitad", "It is cut in half"), l!("Se estira más de dos semanas y cada bloque recoge más transacciones y comisiones", "It stretches past two weeks and each slower block gathers more transactions and fees"), l!("Reajusta al día 14 aunque falten bloques", "It retargets on day 14 even with blocks left")],
        answer: 1, explain: l!("El reajuste cuenta 2.016 bloques, no días: mientras tardan más, cada bloque recoge más tiempo de transacciones y comisiones, hasta que la dificultad baja y devuelve el ritmo a 10 minutos.", "Retargeting counts 2,016 blocks, not days: while blocks take longer, each one gathers more minutes of transactions and fees until difficulty drops and restores the 10-minute pace."),
        txs: 2309, size: 1_441_807, fees: 33_657_646, miner: "AntPool", curio: false },
    Milestone { id: "storm", height: 935_424, date: l!("7 feb 2026", "Feb 7, 2026"), scene: MsScene::Figure("−11,16 %", "DIFFICULTY"),
        title: l!("La dificultad también baja", "Difficulty goes down too"),
        text: l!("En este bloque la dificultad baja un 11,16 %, la mayor caída desde 2021. Se apagaron muchas máquinas (según se publicó, por una ola de frío en EE. UU.): los bloques tardaban más de diez minutos y acumulaban más transacciones y comisiones por bloque hasta que el ajuste lo corrigió solo. Doce días después sube un 14,73 %. El récord del bloque 921.312 no se ha vuelto a alcanzar en 2026: con el ingreso en mínimos, las menos eficientes se apagan.",
                 "In this block the difficulty drops 11.16%, the largest fall since 2021. Many machines went dark (according to reports, because of a U.S. cold wave): blocks took over ten minutes and gathered more transactions and fees per block until the adjustment corrected it by itself. Twelve days later it rises 14.73%. The record of block 921,312 has not been reached again in 2026: with income at its lows, the least efficient switch off."),
        q: l!("¿Quién decidió bajar la dificultad?", "Who decided to lower the difficulty?"),
        options: [l!("Los desarrolladores de Bitcoin Core", "The Bitcoin Core developers"), l!("Nadie: la regla, a partir de lo que tardaron los últimos 2.016 bloques", "Nobody: the rule, from how long the last 2,016 blocks took"), l!("Los pools, por votación", "The pools, by vote")],
        answer: 1, explain: l!("Cada nodo hace la misma cuenta con las fechas de los bloques. Si tardaron más de dos semanas, la dificultad baja en esa proporción.", "Every node does the same sum with the block timestamps. If they took longer than two weeks, the difficulty falls in that proportion."),
        txs: 3033, size: 1_557_806, fees: 2_436_009, miner: "Foundry USA", curio: true },
    Milestone { id: "twentym", height: 939_999, date: l!("9 mar 2026", "Mar 9, 2026"), scene: MsScene::Figure("20.000.000", "OF 21 MILLION"),
        title: l!("El bitcoin veinte millones", "The twenty-millionth bitcoin"),
        text: l!("Con el subsidio de este bloque, la emisión prevista llega exactamente a 20 millones de bitcoin: el 95,24 % de todos los que existirán. Han hecho falta 17 años. El millón que falta tardará más de un siglo, porque cada 210.000 bloques el subsidio se divide entre dos. Este bloque lleva 0,0126 BTC en comisiones frente a 3,125 de subsidio: el 0,4 %. Ese es el problema de fondo de estos años. El subsidio se apaga por diseño, y las comisiones todavía no ocupan su sitio.",
                 "With this block's subsidy, scheduled issuance reaches exactly 20 million bitcoin: 95.24% of all there will ever be. It took 17 years. The million still missing will take more than a century, because every 210,000 blocks the subsidy is cut in half. This block carries 0.0126 BTC in fees against a 3.125 subsidy: 0.4%. That is the underlying problem of these years. The subsidy fades by design, and fees have not yet taken its place."),
        q: l!("¿Por qué el último millón tardará más de cien años?", "Why will the last million take more than a hundred years?"),
        options: [l!("Porque la dificultad sube", "Because difficulty rises"), l!("Porque el subsidio se reduce a la mitad cada 210.000 bloques", "Because the subsidy halves every 210,000 blocks"), l!("Porque cada vez hay menos mineros", "Because there are fewer and fewer miners")],
        answer: 1, explain: l!("La dificultad mantiene el ritmo de un bloque cada diez minutos; lo que mengua es lo que cada bloque crea.", "Difficulty keeps the pace at one block every ten minutes; what shrinks is what each block creates."),
        txs: 2065, size: 1_556_692, fees: 1_258_325, miner: "Foundry USA", curio: false },
    Milestone { id: "bip110", height: 961_632, date: l!("8 ago 2026", "Aug 8, 2026"), scene: MsScene::Split("BIP-110", "BTC"),
        title: l!("La minoría que se fue sola", "The minority that left alone"),
        text: l!("BIP-110 quería limitar los datos en las transacciones. Pedía el 55 % de los mineros y no pasó del 2,5 %. Desde este bloque sus nodos rechazan los bloques sin señal y se quedan en una cadena propia que casi nadie mina. Según se publicó, el pool OCEAN llevó allí el hash de sus clientes unas 18 horas, perdió el 96 % de su potencia y siguió en Bitcoin. El 30 de agosto la minoría cambió a BLAKE2b: otra moneda, que un ASIC de SHA-256 no puede minar.",
                 "BIP-110 wanted to limit data in transactions. It asked for 55% of miners and never passed 2.5%. From this block on its nodes reject blocks that do not signal and are left on a chain of their own that hardly anyone mines. According to reports, the OCEAN pool took its customers' hash there for about 18 hours, lost 96% of its hash rate and stayed on Bitcoin. On August 30 the minority switched to BLAKE2b: another coin, which a SHA-256 ASIC cannot mine."),
        q: l!("En un pool, ¿quién decide en qué cadena trabaja tu hash?", "In a pool, who decides which chain your hash works on?"),
        options: [l!("Tú, bloque a bloque", "You, block by block"), l!("El pool, hasta que te vas", "The pool, until you leave"), l!("Los exchanges", "The exchanges")],
        answer: 1, explain: l!("El pool reparte el trabajo. Tu voto es llevarte las máquinas a otro pool o minar en solitario con tu nodo, y eso hicieron sus mineros.", "The pool hands out the work. Your vote is taking your machines to another pool or mining solo with your own node, and that is what its miners did."),
        txs: 5612, size: 1_968_126, fees: 836_100, miner: "AntPool", curio: true },
    Milestone { id: "quantum", height: 978_614, date: l!("3 dic 2026", "Dec 3, 2026"), scene: MsScene::Address,
        title: l!("El día del miedo cuántico", "The day of the quantum scare"),
        text: l!("OpenAI y Anthropic confirmaron después debilidades criptográficas, sin demostrar un ataque a Bitcoin. Darlo por roto era FUD. Hay que prepararse para futuros ataques cuánticos.",
                 "OpenAI and Anthropic later confirmed cryptographic weaknesses, not a Bitcoin hack. Claiming Bitcoin was already broken was FUD. We must prepare for future quantum attacks."),
        q: l!("¿Qué monedas estarían más expuestas a un futuro ordenador cuántico?", "Which coins would be most exposed to a future quantum computer?"),
        options: [l!("Las de direcciones que nunca han gastado", "Those at addresses that have never spent"), l!("Las que ya tienen su clave pública a la vista en la cadena", "Those whose public key is already visible on the chain"), l!("Todas por igual", "All of them equally")],
        answer: 1, explain: l!("Para calcular la clave privada hace falta la pública. Está a la vista en las salidas antiguas P2PK, en las direcciones reutilizadas y en Taproot; en una dirección con hash, solo desde que gastas.", "Working out the private key requires the public one. It is in plain sight in old P2PK outputs, reused addresses and Taproot; at a hashed address, only once you spend."),
        txs: 3297, size: 1_619_747, fees: 7_303_792, miner: "F2Pool", curio: false },
];

// ---------------------------------------------------------------------------
// Background reading for every upgrade: what it is in the real world.
// Keyed by research or hardware id; shown on the cards and in the Library.
// ---------------------------------------------------------------------------
pub static LEARN: &[(&str, L)] = &[
    ("lnchannel", l!("La red Lightning es de Joseph Poon y Thaddeus Dryja: primer borrador en febrero de 2015, versión final el 14 de enero de 2016. Su idea: «si solo a dos participantes les importa una transacción cotidiana y recurrente, no hace falta que todos los demás nodos de la red la conozcan». Dos partes bloquean bitcoin en una salida que exige las dos firmas y van firmándose versiones nuevas del reparto sin publicarlas; a la cadena solo llegan la apertura y el cierre. No fue posible hasta SegWit: antes, un tercero podía cambiar el identificador de una transacción sin firmar y dejar sin valor las devoluciones ya firmadas. Los tres programas principales salieron para la red principal en 2018: lnd el 15 de marzo, eclair el 28 de marzo y c-lightning el 25 de junio. El 25 de febrero de ese año Laszlo Hanyecz, el de las pizzas de 2010, pagó otras dos por Lightning: 649.000 satoshis.", "The Lightning Network is by Joseph Poon and Thaddeus Dryja: first draft in February 2015, final version on 14 January 2016. Its idea: “if only two participants care about an everyday recurring transaction, it's not necessary for all other nodes in the bitcoin network to know about that transaction”. Two parties lock bitcoin in an output requiring both signatures and keep signing new versions of the split without publishing them; only the opening and the closing reach the chain. It was not possible until SegWit: before, a third party could change the identifier of a transaction without signing and void refunds already signed. The three main implementations shipped for mainnet in 2018: lnd on 15 March, eclair on 28 March and c-lightning on 25 June. On 25 February that year Laszlo Hanyecz, of the 2010 pizzas, paid for two more over Lightning: 649,000 satoshis.")),
    ("anchors", l!("La comisión de una transacción de cierre se firma cuando se actualiza el canal, quizá semanas antes de usarla. Si para entonces las comisiones han subido, el cierre se queda atascado, y en Lightning un cierre atascado puede costar dinero porque hay plazos. Desde 2020 la especificación añade a cada cierre dos salidas ancla de 330 satoshis, una por parte, que solo sirven para colgar de ellas una transacción hija con la comisión que haga falta: el hijo paga por el padre (CPFP). Un cierre así pesa más: 281 bytes virtuales frente a 181, más 43 por cada pago en vuelo. lnd las activó por defecto en enero de 2021. Para el minero, un padre barato con un hijo generoso es un buen negocio si su programa sabe valorarlos juntos; Bitcoin Core lo hace al construir plantillas desde 2016, y desde la versión 28 (2024) también al retransmitir la pareja.", "The fee of a closing transaction is signed when the channel is updated, perhaps weeks before it is used. If fees have risen by then, the close gets stuck, and in Lightning a stuck close can cost money because there are deadlines. Since 2020 the specification adds two 330-satoshi anchor outputs to each close, one per party, whose only use is to hang a child transaction from them with whatever fee is needed: the child pays for the parent (CPFP). Such a close is heavier: 281 virtual bytes against 181, plus 43 for each payment in flight. lnd turned them on by default in January 2021. For the miner, a cheap parent with a generous child is good business if its software can value them together; Bitcoin Core has done so when building templates since 2016, and since version 28 (2024) also when relaying the pair.")),
    ("lnpayout", l!("Un pool no puede hacer una transacción por cada minero cada día: cada salida cuesta comisión. Por eso hay mínimos. Braiins Pool paga en la cadena desde 0,0002 BTC y cobra 0,0001 BTC de comisión por debajo de 0,005; OCEAN paga en la cadena al llegar a 0,01048576 BTC. Un minero pequeño puede tardar meses en alcanzarlos. Braiins empezó a pagar por Lightning el 21 de febrero de 2024: desde 1 satoshi, sin comisión, a una dirección Lightning, con un máximo de 0,005 BTC. OCEAN lo hizo el 30 de abril de 2024 con ofertas BOLT12: el minero firma con la clave de su dirección de cobro un mensaje que la enlaza con su oferta. La pega es que para cobrar por Lightning hace falta liquidez entrante y estar conectado; si el pago falla, OCEAN lo reintenta en cada bloque hasta que lo acumulado llega al mínimo de la cadena.", "A pool cannot make a transaction for every miner every day: each output costs a fee. Hence the minimums. Braiins Pool pays on-chain from 0.0002 BTC and charges a 0.0001 BTC fee below 0.005; OCEAN pays on-chain on reaching 0.01048576 BTC. A small miner can take months to get there. Braiins began paying over Lightning on 21 February 2024: from 1 satoshi, with no fee, to a Lightning address, up to 0.005 BTC. OCEAN did so on 30 April 2024 with BOLT12 offers: the miner signs, with the key of its payout address, a message linking it to its offer. The catch is that receiving over Lightning takes inbound liquidity and being online; if the payment fails, OCEAN retries every block until what has accumulated reaches the on-chain minimum.")),
    ("subsat", l!("El mínimo de 1 satoshi por byte virtual nunca fue una regla de consenso, sino el valor por defecto con el que un nodo decidía qué retransmitir. En julio de 2025, con bloques a medio llenar, varios pools empezaron a minar transacciones más baratas. Bitcoin Core 29.1 (4 de septiembre de 2025) bajó el mínimo de retransmisión a 0,1 sat/vB, la décima parte, y el mínimo para entrar en una plantilla a 0,001. Una comisión pequeña es mejor que un hueco vacío: el espacio de un bloque que no se vende no se puede guardar para el siguiente.", "The 1 satoshi per virtual byte minimum was never a consensus rule but the default by which a node decided what to relay. In July 2025, with blocks half empty, several pools began mining cheaper transactions. Bitcoin Core 29.1 (4 September 2025) lowered the relay minimum to 0.1 sat/vB, a tenth, and the minimum to enter a template to 0.001. A small fee beats an empty gap: block space that is not sold cannot be saved for the next one.")),
    ("cluster", l!("Hasta Bitcoin Core 31 (abril de 2026) la mempool ordenaba las transacciones una a una, con apaños para las que dependen de otras. El «cluster mempool» las agrupa por dependencias, hasta 64 por grupo, y calcula lo que paga cada grupo en conjunto. Con eso el nodo sabe en todo momento cuál es el mejor bloque que puede construir y cuáles son las peores transacciones que debe expulsar si falta sitio. No cambia ninguna regla de consenso.", "Until Bitcoin Core 31 (April 2026) the mempool ordered transactions one by one, with workarounds for those that depend on others. “Cluster mempool” groups them by dependency, up to 64 per cluster, and works out what each group pays together. With that the node knows at all times the best block it can build and the worst transactions to evict when room runs out. It changes no consensus rule.")),
    ("sathunt", l!("La teoría de ordinales (Casey Rodarmor, 2022) numera cada satoshi por el orden en que se minó y lo sigue de transacción en transacción: primero en entrar, primero en salir. Los sats nuevos de un bloque van a su coinbase, y detrás los de las comisiones. El manual define la rareza por el calendario de Bitcoin: uncommon es el primer sat de cada bloque (habrá 6.926.535), rare el primero de cada periodo de dificultad (3.432), epic el primero tras cada halving (27), legendary el primero de cada ciclo (5) y mythic el primero del bloque génesis (1). Para encontrarlos hace falta un nodo con índice de transacciones y «ord --index-sats». El primer sat de un bloque está en la primera salida de la coinbase: es de quien cobra la coinbase. F2Pool los separaba en salidas de 546 sats y los vendía desde 450 dólares a principios de 2023; ViaBTC subastó el epic del bloque 840.000 por 33,3 BTC en abril de 2024. A finales de 2026 un uncommon rondaba los 10 dólares en Ordiscan: frente a un subsidio de 3,125 BTC, casi nada.", "Ordinal theory (Casey Rodarmor, 2022) numbers every satoshi in the order it was mined and follows it from transaction to transaction: first in, first out. A block's new sats go to its coinbase, followed by the fee sats. The handbook defines rarity by Bitcoin's own calendar: uncommon is the first sat of each block (there will be 6,926,535), rare the first of each difficulty period (3,432), epic the first after each halving (27), legendary the first of each cycle (5) and mythic the first of the genesis block (1). Finding them takes a node with a transaction index and “ord --index-sats”. A block's first sat is in the first output of the coinbase: it belongs to whoever the coinbase pays. F2Pool split them into 546-sat outputs and sold them from 450 dollars in early 2023; ViaBTC auctioned the epic of block 840,000 for 33.3 BTC in April 2024. In late 2026 an uncommon listed at about 10 dollars on Ordiscan: next to a 3.125 BTC subsidy, almost nothing.")),
    ("exotics", l!("El manual de ordinales dice que qué satoshis son «exóticos» es subjetivo, y los mercados han inventado muchas categorías. Black uncommon: el último sat de cada bloque. Alfa: el primero de cada bitcoin (su número acaba en ocho ceros). Omega: el último de cada bitcoin. Otras no se pueden minar ya, porque son históricas: Nakamoto (sats minados por Satoshi), vintage (los 1.000 primeros bloques), pizza (los 10.000 BTC de las dos pizzas de mayo de 2010), bloque 9 y bloque 78 (el primero que minó alguien distinto de Satoshi, Hal Finney). Para vender un sat hay que dejarlo solo en una salida, y una salida no puede ser menor que el límite de polvo (546 sats en una dirección antigua, 294 en una SegWit nativa): separar cuesta comisión, y en las categorías baratas se come buena parte del precio. Los precios de lista de Ordiscan a finales de 2026 (sin método publicado): alfa unos 12 dólares, omega unos 3, black uncommon unos 2.", "The ordinals handbook says which satoshis are “exotic” is subjective, and marketplaces have invented many categories. Black uncommon: the last sat of each block. Alpha: the first of each bitcoin (its number ends in eight zeros). Omega: the last of each bitcoin. Others can no longer be mined, because they are historical: Nakamoto (sats mined by Satoshi), vintage (the first 1,000 blocks), pizza (the 10,000 BTC of the two pizzas of May 2010), block 9 and block 78 (the first mined by someone other than Satoshi, Hal Finney). To sell a sat it must sit alone in an output, and an output cannot be smaller than the dust limit (546 sats on a legacy address, 294 on a native SegWit one): splitting costs a fee, which in the cheap categories eats a good part of the price. Ordiscan list prices in late 2026 (no method published): alpha about 12 dollars, omega about 3, black uncommon about 2.")),
    ("bitmap", l!("Bitmap es una convención que publicó en junio de 2023 alguien con el seudónimo Bitoshi Blockamoto: quien inscribe primero el texto «altura.bitmap» (por ejemplo «840000.bitmap») reclama ese bloque como una parcela de un mapa. No es un tipo de satoshi ni una regla de Bitcoin: es una inscripción más, y solo significa algo para quien acepte la convención. A la semana ya había unas 67.000. Un minero no tiene aquí una ventaja clara: ordena las transacciones de su bloque, pero el bloque que reclama ya tiene que existir. Por eso el juego las cuenta y no les pone precio.", "Bitmap is a convention published in June 2023 by someone under the pseudonym Bitoshi Blockamoto: whoever first inscribes the text “height.bitmap” (for example “840000.bitmap”) claims that block as a parcel on a map. It is neither a kind of satoshi nor a Bitcoin rule: it is one more inscription, and it only means something to those who accept the convention. Within a week there were about 67,000. A miner has no clear edge here: it orders the transactions of its block, but the block being claimed must already exist. That is why the game counts them and gives them no price.")),
    ("cpu2", l!("Minar es repetir la misma cuenta millones de veces, así que un procesador más rápido se traduce directamente en más intentos por segundo. Con la dificultad fija, eso significa más bloques en el mismo tiempo. Es la primera pista de por qué la dificultad no puede ser un número fijo.", "Mining is repeating the same sum millions of times, so a faster processor turns directly into more tries per second. With the difficulty fixed, that means more blocks in the same time. It is the first hint of why the difficulty cannot be a fixed number.")),
    ("pushed", l!("Un procesador puede trabajar algo por encima de la velocidad que marca el fabricante si se le da más voltaje y mejor refrigeración, a costa de calor y de fallos. Los primeros mineros lo hicieron con sus CPU y luego con sus tarjetas gráficas.", "A processor can run somewhat above the speed its maker states if it gets more voltage and better cooling, at the cost of heat and faults. The first miners did it with their CPUs and later with their graphics cards.")),
    ("cores", l!("Cada núcleo puede probar su propio tramo de nonces sin estorbar a los demás. El minero que venía dentro del primer Bitcoin ya repartía el trabajo entre los núcleos del procesador.", "Each core can try its own stretch of nonces without getting in the others' way. The miner built into the first Bitcoin already spread the work across the processor's cores.")),
    ("tuned", l!("La función SHA-256 son 64 rondas de sumas, giros y mezclas de bits. Escribirla con cuidado para una máquina concreta puede duplicar o triplicar la velocidad sin cambiar el hardware. Años después esa misma carrera se trasladó a las GPU y a los chips hechos a medida.", "The SHA-256 function is 64 rounds of additions, rotations and bit mixing. Writing it carefully for one specific machine can double or triple the speed without changing the hardware. Years later that same race moved to GPUs and custom chips.")),
    ("tenmin", l!("Un bloque tarda un rato en llegar a toda la red. Mientras viaja, otros mineros siguen trabajando sobre el bloque anterior, y si encuentran otro, hay dos versiones de la cadena y una se tira. Cuanto más corto el intervalo, más trabajo perdido y más ventaja para quien está mejor conectado. Cuanto más largo, más tarda un pago en quedar firme. Diez minutos deja mucho margen para la propagación. Satoshi no explicó la cifra con detalle; otras cadenas eligieron intervalos más cortos y aceptaron más bloques perdidos.", "A block takes a while to reach the whole network. While it travels, other miners keep working on the previous block, and if they find another one there are two versions of the chain and one is thrown away. The shorter the interval, the more work is lost and the bigger the edge for whoever is best connected. The longer it is, the longer a payment takes to settle. Ten minutes leaves plenty of room for propagation. Satoshi did not explain the figure in detail; other chains chose shorter intervals and accepted more lost blocks.")),
    ("linux", l!("La versión 0.1 de Bitcoin, de enero de 2009, solo existía para Windows: Satoshi la escribió en C++ con las herramientas de Microsoft. La versión 0.2, de diciembre de 2009, fue la primera que funcionaba en Linux, gracias sobre todo al trabajo de Martti Malmi. La de Mac llegó en 2010 con la 0.3, de la mano de Laszlo Hanyecz, el de las pizzas. Hoy casi todos los nodos que funcionan sin parar lo hacen sobre Linux: menos reinicios forzosos y menos programas ajenos compitiendo por la máquina.", "Bitcoin version 0.1, from January 2009, existed only for Windows: Satoshi wrote it in C++ with Microsoft's tools. Version 0.2, in December 2009, was the first that ran on Linux, thanks above all to Martti Malmi's work. The Mac one came in 2010 with 0.3, by Laszlo Hanyecz, the pizza man. Today almost every node that runs non-stop does so on Linux: fewer forced restarts and fewer unrelated programs competing for the machine.")),
    ("ups", l!("Un SAI (sistema de alimentación ininterrumpida) es una batería entre el enchufe y el equipo. No da para mantener una granja, pero sí para que el nodo no pierda la luz de golpe y para apagar las máquinas con orden. Un corte brusco puede dejar la base de datos del nodo a medio escribir y obligar a reconstruirla durante horas.", "A UPS (uninterruptible power supply) is a battery between the socket and the equipment. It cannot keep a farm running, but it keeps the node from losing power abruptly and lets the machines shut down in order. A sudden cut can leave the node's database half written and force a rebuild lasting hours.")),
    ("generator", l!("Las granjas grandes negocian su electricidad y algunas tienen generadores o baterías industriales para los cortes. Otras hacen lo contrario: cobran de la compañía eléctrica por apagarse cuando la red va justa. En el juego el generador sirve para lo primero: que un apagón no te cueste bloques.", "Large farms negotiate their electricity and some have generators or industrial batteries for outages. Others do the opposite: the utility pays them to switch off when the grid is tight. In the game the generator does the first: a power cut does not cost you blocks.")),
    ("watchdog2", l!("Arrancar un nodo no es instantáneo: comprueba los últimos bloques, carga el conjunto de monedas sin gastar y busca compañeros. Un buen script detecta el cuelgue por la falta de bloques nuevos, no por la hora, y evita comprobaciones que no hacen falta tras un cierre limpio.", "Starting a node is not instant: it checks the latest blocks, loads the set of unspent coins and looks for peers. A good script spots the hang by the lack of new blocks, not by the clock, and skips checks that are not needed after a clean shutdown.")),
    ("watchdog3", l!("Los sistemas modernos traen un supervisor que arranca cada servicio, vigila que responda y lo relanza si muere. Es lo que usan los operadores profesionales. Aun así hay un límite físico: el nodo tiene que volver a cargar su estado y reconectar, igual que si lo hiciera una persona.", "Modern systems come with a supervisor that starts each service, checks that it responds and relaunches it if it dies. It is what professional operators use. Even so there is a physical limit: the node has to reload its state and reconnect, just as if a person did it.")),
    ("airflow", l!("El calor y el polvo son los enemigos de un minero: los ventiladores se atascan, los chips se pasan de temperatura y la máquina se protege apagándose. Las granjas cuidan el flujo de aire, filtran la entrada y limpian con regularidad.", "Heat and dust are a miner's enemies: fans clog, chips overheat and the machine protects itself by shutting down. Farms look after the airflow, filter the intake and clean regularly.")),
    ("router", l!("Un minero no necesita mucho ancho de banda: una cabecera de bloque son 80 bytes. Lo que necesita es no perder la conexión. Mientras está sin red sigue calculando hashes, pero sobre un bloque que quizá ya es viejo, y si encuentra uno no puede anunciarlo. Los primeros mineros lo hacían desde casa, con el wifi y el router doméstico: cualquier reinicio del router era tiempo perdido.", "A miner does not need much bandwidth: a block header is 80 bytes. What it needs is to stay connected. While it is offline it keeps hashing, but on a block that may already be old, and if it finds one it cannot announce it. The first miners did it from home, on wifi and a household router: every router restart was lost time.")),
    ("leased", l!("Las líneas domésticas se venden «al mejor esfuerzo»: si se corta, se arregla cuando se pueda. Una línea de empresa lleva un acuerdo de nivel de servicio: disponibilidad garantizada y un plazo de reparación. Para quien vive de que sus bloques salgan a tiempo, eso vale más que la velocidad.", "Household lines are sold as “best effort”: if it drops, it gets fixed whenever. A business line comes with a service level agreement: guaranteed availability and a repair deadline. For someone who lives off getting blocks out in time, that is worth more than speed.")),
    ("failover", l!("Las granjas serias no dependen de un solo cable. Contratan dos conexiones que entran al edificio por caminos distintos, a menudo fibra y un enlace por radio o móvil, y un router que cambia de una a otra en segundos. Lo mismo se hace con los pools: una dirección principal y otras de reserva, por si el pool deja de responder.", "Serious farms do not depend on one cable. They contract two connections that enter the building by different routes, often fibre and a radio or mobile link, and a router that switches between them in seconds. The same is done with pools: a main address and backup ones, in case the pool stops answering.")),
    ("headerfirst", l!("Un bloque completo tarda en descargarse y comprobarse; su cabecera son 80 bytes y llega casi al instante. Muchos pools empezaron a minar sobre la cabecera en cuanto la veían, a veces copiándola del trabajo que otro pool reparte a sus mineros. Mientras no tienen el bloque entero no saben qué transacciones ha gastado, así que el suyo solo puede llevar la recompensa: por eso aparecen bloques vacíos justo después de otro. El riesgo es real: en julio de 2015, tras la activación de BIP 66, varios pools minaron varios bloques seguidos encima de uno inválido que no habían comprobado, y los perdieron todos.", "A full block takes time to download and check; its header is 80 bytes and arrives almost at once. Many pools started mining on the header as soon as they saw it, sometimes copying it from the work another pool hands to its miners. Until they have the whole block they do not know which transactions it spent, so theirs can only carry the reward: that is why empty blocks show up right after another block. The risk is real: in July 2015, after BIP 66 activated, several pools mined several blocks in a row on top of an invalid one they had not checked, and lost them all.")),
    ("priority", l!("En 2009 no había mineros: minar era una casilla del propio programa de Bitcoin, «Generar monedas», que ponía el procesador a calcular hashes mientras el ordenador se usaba para otras cosas. Lo primero que hacía quien se lo tomaba en serio era dejar la máquina sin nada más que hacer.", "In 2009 there were no miners: mining was a tick-box in the Bitcoin program itself, “Generate coins”, which set the processor hashing while the computer was used for other things. The first thing anyone serious did was leave the machine with nothing else to do.")),
    ("build", l!("El programa se distribuía ya compilado para cualquier PC. Compilarlo uno mismo, con las opciones del compilador para el procesador exacto que tenía, sacaba algunos hashes más por segundo. Los grandes saltos de software llegaron después: instrucciones vectoriales, varios núcleos a la vez y, en 2010, mineros separados del programa.", "The program shipped already compiled for any PC. Building it yourself, with the compiler options for the exact processor you had, squeezed out a few more hashes per second. The big software jumps came later: vector instructions, several cores at once and, in 2010, miners separate from the program.")),
    ("announce", l!("Satoshi anunció la versión 0.1 el 8 de enero de 2009 en una lista de correo de criptografía, la misma donde había presentado el documento dos meses antes. Lo leyeron unas pocas personas; algunas lo probaron esa misma semana.", "Satoshi announced version 0.1 on 8 January 2009 on a cryptography mailing list, the same one where he had presented the paper two months earlier. A few people read it; some tried it that very week.")),
    ("sendhal", l!("Hal Finney fue de los primeros en ejecutar el programa y en minar. El 12 de enero de 2009, en el bloque 170, Satoshi le envió 10 bitcoin: la primera transacción entre dos personas. Durante meses, un bitcoin no tuvo precio alguno.", "Hal Finney was among the first to run the program and to mine. On 12 January 2009, in block 170, Satoshi sent him 10 bitcoin: the first transaction between two people. For months a bitcoin had no price at all.")),
    ("forum", l!("El proyecto tuvo su sitio web y su código en un repositorio público desde el principio, y a finales de 2009 un foro propio donde se concentró la comunidad. Ahí se discutieron después las GPU, los pools y casi todo lo que cuenta este Atlas.", "The project had its website and its code in a public repository from the start, and from late 2009 a forum of its own where the community gathered. That is where GPUs, pools and almost everything in this Atlas were later argued over.")),
    ("electrum", l!("Electrum lo creó Thomas Voegtlin en noviembre de 2011. No descarga la cadena: pregunta a servidores por lo que le interesa y comprueba las respuestas con las cabeceras de los bloques y pruebas de Merkle. Fue de las primeras carteras con frase semilla: unas palabras de las que salen todas tus claves. Para un minero, separar la cartera del nodo es higiene básica: lo que mina no debería guardar los ahorros.", "Electrum was created by Thomas Voegtlin in November 2011. It does not download the chain: it asks servers for what it needs and checks the answers against block headers and Merkle proofs. It was among the first wallets with a seed phrase: a few words from which all your keys derive. For a miner, keeping the wallet apart from the node is basic hygiene: what mines should not hold the savings.")),
    ("gbt", l!("getblocktemplate es el BIP 22, de Luke Dashjr, asignado en febrero de 2012. Antes, con getwork, el minero recibía una cabecera ya hecha y no veía qué había dentro del bloque. Con getblocktemplate recibe la lista de transacciones y puede construir el bloque él mismo. Es la base de que un minero, y no solo su pool, decida qué entra.", "getblocktemplate is BIP 22, by Luke Dashjr, assigned in February 2012. Before it, with getwork, the miner got a ready-made header and could not see what was inside the block. With getblocktemplate it gets the list of transactions and can build the block itself. It is what lets a miner, and not only its pool, decide what goes in.")),
    ("pruned", l!("La poda llegó con Bitcoin Core 0.11.0, en julio de 2015. Un nodo podado descarga y valida toda la cadena igual que cualquier otro, pero va borrando los bloques antiguos y conserva solo lo necesario para seguir validando. En aquella primera versión no se podía usar junto a la cartera. No confía en nadie: solo ocupa menos.", "Pruning arrived with Bitcoin Core 0.11.0, in July 2015. A pruned node downloads and validates the whole chain like any other, but deletes old blocks as it goes and keeps only what it needs to carry on validating. In that first version it could not be used together with the wallet. It trusts nobody: it just takes less room.")),
    ("mempoolspace", l!("mempool.space es un explorador de código abierto: su repositorio es de 2019 y la versión 1.0 salió en febrero de 2020. Dibuja las transacciones pendientes como los bloques que formarían, ordenadas por comisión. Cualquiera puede instalarlo sobre su propio nodo y consultar sin que un tercero vea qué mira. También atribuye cada bloque a un pool con una lista pública de etiquetas y direcciones.", "mempool.space is an open-source explorer: its repository dates from 2019 and version 1.0 came out in February 2020. It draws pending transactions as the blocks they would form, sorted by fee. Anyone can install it on their own node and look things up without a third party seeing what they look at. It also attributes each block to a pool using a public list of tags and addresses.")),
    ("asicboost", l!("AsicBoost aprovecha que el hash se calcula por tramos: si varios intentos comparten un tramo, ese trabajo se hace una vez. La variante «abierta» lo consigue cambiando bits del campo de versión del bloque, a la vista de todos. En 2018 el BIP 320 reservó 16 de esos bits para uso general y el BIP 310 describió cómo negociarlo con el pool. Hubo antes una variante encubierta, mucho más polémica.", "AsicBoost exploits the fact that the hash is computed in stages: if several tries share a stage, that work is done once. The “overt” variant does it by changing bits of the block's version field, in plain view. In 2018 BIP 320 reserved 16 of those bits for general use and BIP 310 described how to negotiate it with the pool. There was an earlier covert variant, far more controversial.")),
    ("sparrow", l!("Sparrow es una cartera de escritorio de código abierto; su repositorio es de marzo de 2020 y la primera versión pública, de ese verano. Enseña lo que otras esconden: cada moneda (UTXO) que tienes, de dónde vino y cuánto pesará gastarla. Se conecta a tu propio nodo, de modo que nadie más sabe qué direcciones son tuyas.", "Sparrow is an open-source desktop wallet; its repository dates from March 2020 and its first public release from that summer. It shows what others hide: every coin (UTXO) you hold, where it came from and how much spending it will weigh. It connects to your own node, so nobody else learns which addresses are yours.")),
    ("server", l!("Un PC de casa hace muchas cosas a la vez y no avisa cuando un bit de memoria se corrompe. Un servidor lleva memoria con corrección de errores, discos duplicados y fuentes redundantes, y solo ejecuta lo que debe. El nodo sigue siendo el mismo programa; lo que cambia es lo poco que le pasa.", "A home PC does many things at once and does not tell you when a bit of memory gets corrupted. A server has error-correcting memory, mirrored disks and redundant power supplies, and runs only what it must. The node is still the same program; what changes is how little happens to it.")),
    ("extminer", l!("El primer programa de Bitcoin minaba él mismo con la CPU. Pronto aparecieron mineros aparte, que pedían trabajo al nodo con la llamada «getwork» y le devolvían los resultados: así nacieron los mineros de CPU optimizados y, en 2010, los de GPU. Separar las piezas permite mejorar cada una, pero también significa que hay más cosas que pueden fallar por su cuenta.", "The first Bitcoin program mined by itself with the CPU. Separate miners soon appeared, asking the node for work through the «getwork» call and handing back results: that is how optimised CPU miners and, in 2010, GPU miners were born. Splitting the pieces lets each one improve, but it also means more things that can fail on their own.")),
    ("watchdog", l!("Un watchdog es un vigilante: si el programa deja de dar señales de vida durante un rato, lo mata y lo vuelve a arrancar. Los mineros profesionales lo llevan en el firmware y los operadores de nodos lo montan con el gestor de servicios del sistema. No evita la caída; evita que dure horas.", "A watchdog is a guard: if the program stops showing signs of life for a while, it kills it and starts it again. Professional miners carry one in their firmware and node operators set one up with the system's service manager. It does not prevent the crash; it keeps it from lasting hours.")),
    ("stratum", l!("Con getwork el minero tenía que preguntar una y otra vez si había trabajo nuevo, y seguía un rato con trabajo viejo cada vez que la red encontraba un bloque. Stratum, publicado en 2012 por el operador del primer pool, mantiene una conexión abierta por la que el pool avisa al instante. Sigue siendo el protocolo más usado para minar en pool.", "With getwork the miner had to ask again and again whether there was new work, and kept going on stale work for a while each time the network found a block. Stratum, published in 2012 by the operator of the first pool, keeps a connection open through which the pool notifies at once. It is still the most widely used protocol for pool mining.")),
    ("stamper", l!("Hashcash era un pequeño programa: tomaba la dirección del destinatario y la fecha, y probaba contadores en bucle hasta dar con un hash con suficientes ceros. Automatizarlo no cambia las probabilidades, solo quién hace los intentos: la máquina en vez de tu dedo.", "Hashcash was a small program: it took the recipient's address and the date, and tried counters in a loop until it hit a hash with enough zeros. Automating it does not change the odds, only who makes the tries: the machine instead of your finger.")),
    ("tightloop", l!("Casi todo el mensaje que se hashea es fijo; solo cambia el contador. Un buen programa calcula una vez la parte fija y la reutiliza en cada intento. Los mineros de Bitcoin hacen lo mismo con la cabecera del bloque: esa optimización se llama «midstate».", "Almost all of the hashed message is fixed; only the counter changes. A good program computes the fixed part once and reuses it on every try. Bitcoin miners do the same with the block header: that optimisation is called “midstate”.")),
    ("secondpc", l!("Buscar un hash es un problema perfectamente paralelo: dos máquinas hacen el doble de intentos por segundo y ninguna tiene que esperar a la otra. Por eso la minería escala simplemente añadiendo máquinas.", "Searching for a hash is a perfectly parallel problem: two machines make twice the tries per second and neither has to wait for the other. That is why mining scales simply by adding machines.")),
    ("nonces", l!("Si dos máquinas prueban los mismos nonces, una de ellas trabaja en balde. La solución es repartir el espacio: cada una recibe un rango distinto. En Bitcoin el nonce solo tiene 32 bits, así que además se cambia un «extranonce» dentro de la transacción de recompensa para tener más combinaciones.", "If two machines try the same nonces, one of them works for nothing. The fix is to split the space: each gets a different range. In Bitcoin the nonce is only 32 bits, so an “extranonce” inside the reward transaction is changed as well to get more combinations.")),
    ("retarget", l!("Cada 2.016 bloques, cada nodo calcula por su cuenta: dificultad nueva = antigua × (dos semanas ÷ tiempo real de la ventana), sin pasar de ×4 ni bajar de ÷4. Nadie lo decide: todos aplican la misma fórmula a los mismos datos y llegan al mismo resultado.", "Every 2,016 blocks, each node works out for itself: new difficulty = old × (two weeks ÷ the window's actual time), never more than ×4 or less than ÷4. Nobody decides it: everyone applies the same formula to the same data and reaches the same result.")),
    ("overclock", l!("Hacer que un chip funcione más rápido de lo previsto subiendo su frecuencia, y a menudo su voltaje. Da más hashes por segundo a cambio de más consumo y más calor, y si te pasas el chip comete errores. En el juego el empujón es temporal: se enfría si dejas de tocar.", "Running a chip faster than intended by raising its frequency, and often its voltage. It gives more hashes per second in exchange for more power and more heat, and if you overdo it the chip makes mistakes. In the game the push is temporary: it cools down if you stop tapping.")),
    ("sse2", l!("SSE2 es un juego de instrucciones de los procesadores x86 (desde 2001) que opera sobre varios números a la vez: con registros de 128 bits caben cuatro valores de 32 bits. Como SHA-256 trabaja con números de 32 bits, un minero SSE2 calcula cuatro hashes en paralelo en un solo núcleo. Los mineros de CPU de 2010 ya lo aprovechaban.", "SSE2 is an instruction set of x86 processors (since 2001) that works on several numbers at once: its 128-bit registers hold four 32-bit values. Since SHA-256 works on 32-bit numbers, an SSE2 miner computes four hashes in parallel on a single core. The CPU miners of 2010 already used it.")),
    ("opencl", l!("OpenCL es un lenguaje para programar tarjetas gráficas. El «kernel» es el pequeño programa que cada núcleo de la GPU ejecuta: aquí, una pasada de doble SHA-256 con su propio nonce. Afinarlo (menos operaciones, mejor uso de instrucciones propias de cada tarjeta) daba mejoras de dos dígitos. El primer minero OpenCL público, poclbm, es de 2010.", "OpenCL is a language for programming graphics cards. The “kernel” is the small program each GPU core runs: here, one pass of double SHA-256 with its own nonce. Tuning it (fewer operations, better use of each card's own instructions) gave double-digit gains. The first public OpenCL miner, poclbm, dates from 2010.")),
    ("patch", l!("La versión 0.3.10 se publicó unas cinco horas después del bloque 74.638. Añade la comprobación que faltaba: ninguna salida puede ser negativa ni mayor de 21 millones, y la suma tampoco. Es un cambio que restringe las reglas, así que los nodos actualizados rechazan el bloque malo sin necesidad de convencer a los demás.", "Version 0.3.10 was released about five hours after block 74,638. It adds the missing check: no output may be negative or above 21 million, and neither may the sum. It is a change that tightens the rules, so updated nodes reject the bad block without having to convince anyone else.")),
    ("release", l!("Satoshi publicó su última versión, la 0.3.19, en diciembre de 2010. La siguiente, la 0.3.20, la anunció Gavin Andresen el 21 de febrero de 2011, y en el foro la felicitaron como la primera versión de la comunidad. Nadie la impuso. El código es público: cualquiera puede leerlo, compilarlo y decidir si lo ejecuta. Si una versión cambiara las reglas (más monedas, por ejemplo), los nodos de los demás rechazarían sus bloques y quien la instalara se quedaría solo. Por eso importa quién ejecuta el programa, no quién lo firma.", "Satoshi published his last release, 0.3.19, in December 2010. The next one, 0.3.20, was announced by Gavin Andresen on February 21, 2011, and on the forum it was congratulated as the first community release. Nobody imposed it. The code is public: anyone can read it, build it and decide whether to run it. If a release changed the rules (more coins, say), everyone else's nodes would reject its blocks and whoever installed it would be left alone. That is why what matters is who runs the program, not who signs it.")),
    ("backuppool", l!("Deepbit abrió en febrero de 2011 y creció tan deprisa que, en su punto más alto, llegó a tener más de la mitad del hash rate. Un pool así no puede gastar monedas ajenas ni crear más de la cuenta, pero sí decidir qué transacciones entran y, con mayoría, deshacer pagos propios. La defensa nunca fue una norma: fue que el hash rate no es del pool. Las máquinas son de cada minero, y cambiar de pool es cambiar una línea de configuración. Con un segundo pool ya apuntado, tus máquinas no se paran si el primero se cae, y si un día decides irte porque ha crecido demasiado, el cambio ya está hecho.", "Deepbit opened in February 2011 and grew so fast that, at its peak, it held more than half of the hash rate. Such a pool cannot spend other people's coins or create more than allowed, but it can decide which transactions get in and, with a majority, undo payments of its own. The defence was never a rule: it was that the hash rate does not belong to the pool. The machines belong to each miner, and changing pool is changing one line of configuration. With a second pool already listed, your machines do not stop if the first goes down, and if one day you decide to leave because it has grown too big, the change is already made.")),
    ("exchange", l!("El primer tipo de cambio lo publicó New Liberty Standard el 5 de octubre de 2009: 1 dólar = 1.309,03 BTC, calculado por lo que costaba la electricidad de minarlos. El primer exchange, Bitcoin Market, empezó a operar el 17 de marzo de 2010, y Mt. Gox abrió el 18 de julio de 2010. Un exchange junta compradores y vendedores y guarda las monedas de todos en sus propias direcciones. Es cómodo, y por eso llegó a concentrar casi todo el comercio. Lo que tienes dentro es un saldo que el exchange te debe.", "The first exchange rate was published by New Liberty Standard on October 5, 2009: 1 dollar = 1,309.03 BTC, worked out from the cost of the electricity to mine them. The first exchange, Bitcoin Market, began trading on March 17, 2010, and Mt. Gox opened on July 18, 2010. An exchange brings buyers and sellers together and keeps everyone's coins in its own addresses. It is convenient, which is why it came to concentrate nearly all the trade. What you have inside is a balance the exchange owes you.")),
    ("selfcustody", l!("Un bitcoin es de quien puede firmar con su clave privada. En junio de 2011 Mt. Gox fue asaltado y el precio se hundió a un céntimo; en 2014 quebró con 850.000 BTC desaparecidos; en agosto de 2016 robaron 119.756 BTC a Bitfinex; en noviembre de 2022 cayó FTX con un agujero de 8.000 millones de dólares. Tras el robo de Bitfinex, Andreas Antonopoulos lo resumió así: «Your keys, your Bitcoin. Not your keys, not your Bitcoin». Retirar a tu propio monedero cuesta una comisión y te obliga a cuidar tú la copia de seguridad.", "A bitcoin belongs to whoever can sign with its private key. In June 2011 Mt. Gox was hacked and the price sank to one cent; in 2014 it went bankrupt with 850,000 BTC missing; in August 2016 119,756 BTC were stolen from Bitfinex; in November 2022 FTX collapsed with an 8 billion dollar hole. After the Bitfinex theft, Andreas Antonopoulos put it this way: “Your keys, your Bitcoin. Not your keys, not your Bitcoin.” Withdrawing to your own wallet costs a fee and makes you the one who looks after the backup.")),
    ("tetherpay", l!("Tether nació sobre Bitcoin en octubre de 2014, en la capa Omni, que escribía los datos del token dentro de transacciones de bitcoin. En noviembre de 2017 llegó a Ethereum y después a Tron, donde mover dólares era más barato, y allí se fue casi todo. El 17 de agosto de 2023 Tether dejó de emitir en Omni por falta de uso; quedaban unos 240 millones de dólares, frente a los más de 3.000 millones de mediados de 2018. Un USDT es una promesa de su emisor de devolver un dólar: sirve para pagar, y depende de que el emisor cumpla.", "Tether was born on Bitcoin in October 2014, on the Omni layer, which wrote the token's data inside bitcoin transactions. In November 2017 it reached Ethereum and later Tron, where moving dollars was cheaper, and nearly all of it went there. On August 17, 2023 Tether stopped issuing on Omni for lack of use; some 240 million dollars were left, against over 3 billion in mid 2018. One USDT is its issuer's promise to give back a dollar: it is useful for paying, and it depends on the issuer keeping its word.")),
    ("atomicswap", l!("Tier Nolan describió la idea en el foro el 21 de mayo de 2013. Cada parte bloquea sus monedas en un contrato que solo paga a quien muestre un secreto, con un plazo para devolverlas si nadie lo hace. Cuando uno cobra, el secreto queda a la vista en la cadena y el otro lo usa para cobrar en la suya: «Esto es atómico (con caducidad)», escribió. El candado de tiempo que lo hace sencillo, OP_CHECKLOCKTIMEVERIFY, se activó en el bloque 388.381 (diciembre de 2015). Los primeros intercambios entre cadenas se hicieron en septiembre de 2017. Sigue siendo más lento que un exchange, y por eso se usa poco.", "Tier Nolan described the idea on the forum on May 21, 2013. Each party locks their coins in a contract that only pays whoever reveals a secret, with a deadline to return them if nobody does. When one collects, the secret is left in plain view on the chain and the other uses it to collect on theirs: “This is atomic (with timeout)”, he wrote. The time lock that makes it simple, OP_CHECKLOCKTIMEVERIFY, activated at block 388,381 (December 2015). The first cross-chain swaps were done in September 2017. It is still slower than an exchange, which is why it is little used.")),
    ("usdtrgb", l!("En enero de 2025 Tether anunció USDT sobre Bitcoin y Lightning con Taproot Assets, y en agosto de 2025 sobre RGB. RGB no escribe el token en la cadena, como hacía Omni: los datos los guardan y comprueban los propios usuarios, y la transacción de Bitcoin solo lleva un compromiso criptográfico. La empresa Utexo, que cerró una ronda de 7,5 millones de dólares en marzo de 2026 con Tether entre los inversores, construye el puente: se bloquea USDT en otra cadena y se emite la misma cantidad sobre RGB. El estreno público estaba previsto para el 28 de noviembre de 2026 y se aplazó el día anterior. Cuando se escribió este juego seguía en una red de pruebas.", "In January 2025 Tether announced USDT on Bitcoin and Lightning through Taproot Assets, and in August 2025 on RGB. RGB does not write the token on the chain, as Omni did: the data is kept and checked by the users themselves, and the Bitcoin transaction carries only a cryptographic commitment. The company Utexo, which closed a 7.5 million dollar round in March 2026 with Tether among the investors, builds the bridge: USDT is locked on another chain and the same amount is issued on RGB. The public launch was set for November 28, 2026 and was postponed the day before. When this game was written it was still on a test network.")),
    ("relay", l!("Un bloque tarda en propagarse de nodo en nodo, y cada segundo de retraso es una ocasión de que otro minero encuentre un bloque rival. Los mineros empezaron conectándose directamente entre sí; después nacieron redes dedicadas como Bitcoin Relay Network y FIBRE, que envían los bloques por rutas rápidas.", "A block takes time to spread from node to node, and every second of delay is a chance for another miner to find a rival block. Miners began by connecting directly to one another; later came dedicated networks such as the Bitcoin Relay Network and FIBRE, which send blocks over fast routes.")),
    ("undervolt", l!("El consumo de un chip crece aproximadamente con el cuadrado del voltaje. Bajarlo un poco reduce mucho el gasto y algo la velocidad: cada hash sale más barato. Cuando el límite es la electricidad disponible, eso significa más máquinas en el mismo enchufe.", "A chip's power use grows roughly with the square of its voltage. Lowering it a little cuts consumption a lot and speed a little: each hash gets cheaper. When the limit is the electricity available, that means more machines on the same supply.")),
    ("merged", l!("La idea es de diciembre de 2010. En el foro se discutía BitDNS, un registro de nombres en una cadena aparte, y Satoshi propuso que los mineros pudieran trabajar para las dos cadenas a la vez con el mismo esfuerzo, en lugar de repartirlo. Namecoin nació en abril de 2011 y activó la minería fusionada en octubre de ese año. El minero mete en su transacción de recompensa de Bitcoin el hash de un bloque de la otra cadena. Así un mismo intento sirve de prueba de trabajo para las dos: la otra cadena acepta «hay una cabecera candidata de Bitcoin que me menciona y cuyo hash cumple mi objetivo». No cuesta electricidad extra ni le quita un solo hash a Bitcoin. Como la cadena pequeña tiene menos dificultad, muchos hashes que no valen para Bitcoin sí valen para ella.", "The idea dates from December 2010. The forum was discussing BitDNS, a name registry on a separate chain, and Satoshi proposed that miners could work for both chains at once with the same effort, instead of splitting it. Namecoin was born in April 2011 and switched merged mining on in October of that year. The miner puts the hash of a block of the other chain inside their Bitcoin reward transaction. One attempt then serves as proof of work for both: the other chain accepts “there is a candidate Bitcoin header that commits to me and whose hash meets my target”. It costs no extra electricity and takes not one hash away from Bitcoin. Since the small chain has a lower difficulty, many hashes that fail for Bitcoin still count for it.")),
    ("auxnodes", l!("Para minar una cadena auxiliar necesitas conocer y validar sus reglas, construir un bloque candidato y enviar la prueba cuando encuentras un hash válido. Un nodo podado valida la cadena, pero borra bloques antiguos para ahorrar disco: no evita la descarga y validación iniciales. En pool esa infraestructura la mantiene el operador. En este juego compras una instalación administrada para todas las cadenas auxiliares, con reinicio automático mediante watchdog y sin tareas de reparación. Que esté disponible desde Namecoin es una simplificación jugable, no una afirmación sobre el software de 2011.", "Mining an auxiliary chain requires knowing and validating its rules, constructing a candidate block and submitting the proof when a valid hash is found. A pruned node validates the chain but deletes old blocks to save disk space: it does not avoid initial download and validation. In a pool, the operator maintains this infrastructure. In this game you buy a managed installation for all auxiliary chains, with automatic watchdog restarts and no repair tasks. Availability from Namecoin is a gameplay simplification, not a claim about the software of 2011.")),
    ("autodump", l!("Las monedas pequeñas suelen perder valor frente a bitcoin con el paso del tiempo: muchas nacen con expectación y se apagan. Por eso tantos mineros no las guardan: un programa las envía a un exchange y las cambia por BTC en cuanto llegan. El criterio de este juego es ese: se minan porque salen gratis, y se venden.", "Small coins tend to lose value against bitcoin over time: many are born with hype and fade away. That is why so many miners do not hold them: a program sends them to an exchange and swaps them for BTC as soon as they arrive. That is this game's stance: you mine them because they are free, and you sell.")),
    ("downgrade", l!("La versión 0.8 cambió la base de datos interna, y sin querer aceptaba bloques que la 0.7 no podía procesar. Volver a la 0.7 no era ir hacia atrás: era elegir las reglas que todos los nodos compartían. Una regla temporal mantuvo los bloques pequeños hasta el 15 de mayo, y el 16 de agosto de 2013, en el bloque 252.451, los nodos que seguían sin actualizar quedaron fuera (BIP 50 lo documenta).", "Version 0.8 changed the internal database, and by accident accepted blocks that 0.7 could not process. Going back to 0.7 was not a step backwards: it was choosing the rules every node shared. A temporary rule kept blocks small until May 15, and on August 16, 2013, at block 252,451, the nodes that had still not upgraded were left out (BIP 50 documents it).")),
    ("firmware", l!("No todos los chips de una máquina salen iguales de fábrica. Un firmware con autoajuste prueba cada chip por separado y le da la frecuencia y el voltaje que mejor aguanta, en vez de usar el mismo valor prudente para todos. Se gana rendimiento y eficiencia sin tocar el hardware.", "Not all chips in a machine leave the factory equal. Autotuning firmware tests each chip separately and gives it the frequency and voltage it handles best, instead of one cautious value for all. Performance and efficiency improve without touching the hardware.")),
    ("compact", l!("Cuando se mina un bloque, casi todos los nodos ya tienen sus transacciones en la mempool. Con BIP 152 se envía la cabecera y unos identificadores cortos, y cada nodo reconstruye el bloque con lo que ya tenía. Un bloque de 1 MB viaja en unos pocos kilobytes.", "When a block is mined, almost every node already has its transactions in the mempool. With BIP 152 only the header and some short identifiers are sent, and each node rebuilds the block from what it already had. A 1 MB block travels in a few kilobytes.")),
    ("segwit", l!("El minero construye una «plantilla»: elige de la mempool las transacciones que más pagan por unidad de peso hasta llenar el bloque. Las transacciones SegWit pesan menos por lo que mueven, así que un minero que las incluye mete más transacciones, y más comisiones, en el mismo bloque.", "The miner builds a “template”: it picks from the mempool the transactions paying the most per weight unit until the block is full. SegWit transactions weigh less for what they move, so a miner who includes them fits more transactions, and more fees, into the same block.")),
    ("immersion", l!("En vez de enfriar con ventiladores, las máquinas se sumergen en un líquido que no conduce la electricidad y se lleva el calor mucho mejor que el aire. Sin ventiladores se ahorra energía, hay menos averías por polvo, y los chips admiten más frecuencia sin sobrecalentarse.", "Instead of cooling with fans, the machines are submerged in a liquid that does not conduct electricity and carries heat away far better than air. Without fans you save energy, dust causes fewer failures, and the chips take higher frequencies without overheating.")),
    ("taproot", l!("La cabecera de cada bloque tiene un campo de versión. Con el sistema de «bits de versión» (BIP 9), cada mejora propuesta usa un bit: el minero lo pone a 1 para decir «mi nodo ya entiende estas reglas». Señalizar no activa nada por sí solo; sirve para que la red sepa que es seguro activarlas.", "Each block header has a version field. Under “version bits” (BIP 9), each proposed upgrade uses one bit: the miner sets it to 1 to say “my node already understands these rules”. Signalling activates nothing by itself; it lets the network know it is safe to activate them.")),
    ("sv2", l!("Stratum es el protocolo con el que un pool reparte trabajo a sus mineros. En la versión original el pool elige las transacciones de cada bloque. Stratum V2 permite que cada minero construya su propia plantilla y además cifra la conexión: reparte entre más manos la decisión de qué entra en los bloques.", "Stratum is the protocol a pool uses to hand out work to its miners. In the original version the pool chooses each block's transactions. Stratum V2 lets each miner build its own template and also encrypts the connection: it spreads the decision of what goes into blocks across more hands.")),
    // Hardware.
    ("cpu", l!("Los primeros bloques se minaron con procesadores normales: el propio programa de Bitcoin traía un botón para «generar monedas». Un PC de 2009 hacía en torno a uno o dos millones de hashes por segundo, y eso bastaba para encontrar varios bloques al día.", "The first blocks were mined on ordinary processors: the Bitcoin program itself had a button to “generate coins”. A 2009 PC made around one or two million hashes per second, and that was enough to find several blocks a day.")),
    ("quad", l!("Cada núcleo de un procesador puede buscar por su cuenta en un rango distinto de nonces. Cuatro núcleos son casi cuatro veces más intentos con el mismo equipo. Fue la primera carrera de la minería: más núcleos y mejores instrucciones.", "Each core of a processor can search a different nonce range on its own. Four cores are almost four times the tries from the same machine. It was mining's first race: more cores and better instructions.")),
    ("gpu", l!("Una tarjeta gráfica está hecha para repetir la misma operación sencilla sobre millones de píxeles a la vez. Eso es justo lo que pide la minería: la misma función con miles de nonces distintos. En 2010 las primeras GPU multiplicaron por diez o más lo que hacía una CPU.", "A graphics card is built to repeat the same simple operation on millions of pixels at once. That is exactly what mining asks for: the same function with thousands of different nonces. In 2010 the first GPUs did ten times or more what a CPU could.")),
    ("gpurig", l!("Varias tarjetas gráficas en un bastidor abierto, conectadas a una placa base con alargadores y refrigeradas con ventiladores domésticos. Fue la imagen de la minería casera de 2011: más potencia por equipo, pero también más calor, más ruido y más electricidad.", "Several graphics cards on an open frame, wired to one motherboard with risers and cooled by household fans. It was the picture of home mining in 2011: more power per rig, but also more heat, more noise and more electricity.")),
    ("fpga", l!("Una FPGA es un chip cuyas conexiones internas se pueden reprogramar. Configurada como un circuito que solo calcula SHA-256, hace un trabajo parecido al de una GPU con una fracción de la electricidad. No ganó por velocidad sino por eficiencia, y duró poco: enseguida llegaron los ASIC.", "An FPGA is a chip whose internal wiring can be reprogrammed. Configured as a circuit that only computes SHA-256, it does work similar to a GPU's for a fraction of the electricity. It won not on speed but on efficiency, and it did not last: ASICs arrived soon after.")),
    ("asic1", l!("Un ASIC es un chip diseñado desde cero para una sola tarea. Los primeros de Bitcoin, en 2013, usaban procesos de fabricación ya anticuados (130 y 110 nm) y aun así dejaron obsoleto todo lo anterior en meses. Desde entonces solo se mina con ASIC.", "An ASIC is a chip designed from scratch for a single task. Bitcoin's first ones, in 2013, used already dated manufacturing processes (130 and 110 nm) and still made everything before them obsolete within months. Since then mining is done only with ASICs.")),
    ("asic16", l!("Cuanto más pequeños son los transistores, más caben en un chip y menos energía gasta cada uno. Con el proceso de 16 nm, hacia 2016, una sola máquina rondaba los 14 TH/s con poco más de un kilovatio. Fue el caballo de batalla de la minería durante años.", "The smaller the transistors, the more fit on a chip and the less energy each one uses. On the 16 nm process, around 2016, a single machine reached about 14 TH/s on little more than a kilowatt. It was mining's workhorse for years.")),
    ("asic7", l!("Con chips de 7 nm, hacia 2019-2020, una máquina se acerca a los 100 TH/s con unos 3 kW. La minería ya es una industria: naves con miles de máquinas, contratos eléctricos propios y márgenes que dependen de céntimos por kilovatio hora.", "With 7 nm chips, around 2019-2020, one machine approaches 100 TH/s on about 3 kW. Mining is now an industry: halls with thousands of machines, their own power contracts and margins that hinge on cents per kilowatt hour.")),
    ("asic5", l!("Los chips de 5 nm llevan una máquina a unos 200 TH/s con un consumo parecido al de la generación anterior: el doble de hashes por vatio. Tras cada halving, las máquinas menos eficientes dejan de ser rentables y se apagan.", "5 nm chips take a machine to about 200 TH/s on power similar to the previous generation: twice the hashes per watt. After each halving, the least efficient machines stop being profitable and are switched off.")),
    ("asic3", l!("La generación de 3 nm ronda los 300 TH/s por máquina. Las mejoras de eficiencia se van haciendo más pequeñas y más caras con cada salto, así que la ventaja se busca cada vez más fuera del chip: electricidad barata, refrigeración y escala.", "The 3 nm generation is around 300 TH/s per machine. Efficiency gains get smaller and costlier with each step, so the edge is sought more and more outside the chip: cheap electricity, cooling and scale.")),
];
pub fn learn(id: &str) -> Option<L> {
    LEARN.iter().find(|(k, _)| *k == id).map(|(_, l)| *l)
}

// ---------------------------------------------------------------------------
// Merged mining: other SHA-256 chains that accept Bitcoin's proof of work.
// The same hashing work can find auxiliary blocks independently of BTC.
// Their rewards are valued in satoshis for the game's shared inventory.
// ---------------------------------------------------------------------------
pub struct MergedDef {
    pub id: &'static str,
    pub name: &'static str,
    pub year: &'static str,
    /// Bitcoin height from which it can be merge-mined.
    pub start: u64,
    /// Extra income at launch, as a fraction of your block rewards.
    pub peak: f64,
    /// Bitcoin blocks for that extra to halve.
    pub half_life: f64,
    /// Modeled auxiliary finds per BTC-equivalent work unit, not live difficulty data.
    pub work_factor: f64,
    pub about: L,
}
pub static MERGED: &[MergedDef] = &[
    MergedDef { id: "namecoin", name: "Namecoin", year: "2011", start: 150_000, peak: 0.08, half_life: 90_000.0, work_factor: 8.0,
        about: l!("Sale de BitDNS, una idea debatida en el foro de Bitcoin en 2010: un registro de nombres en una cadena aparte. Satoshi propuso que compartiera el trabajo de los mineros de Bitcoin en lugar de competir por él. Fue la primera cadena con minería fusionada.",
                  "It grew out of BitDNS, an idea debated on the Bitcoin forum in 2010: a name registry on a separate chain. Satoshi proposed that it share the work of Bitcoin's miners instead of competing for it. It was the first chain with merged mining.") },
    MergedDef { id: "syscoin", name: "Syscoin", year: "2014", start: 300_000, peak: 0.01, half_life: 150_000.0, work_factor: 12.0,
        about: l!("Una cadena auxiliar SHA-256. Sus bloques y sus recompensas son distintos de los de Bitcoin.", "An auxiliary SHA-256 chain. Its blocks and rewards are separate from Bitcoin's.") },
    MergedDef { id: "elastos", name: "Elastos", year: "2018", start: 550_000, peak: 0.01, half_life: 150_000.0, work_factor: 10.0,
        about: l!("Reutiliza trabajo de Bitcoin mediante AuxPoW. Encontrar un bloque de Elastos no requiere encontrar uno de BTC.", "Reuses Bitcoin work through AuxPoW. Finding an Elastos block does not require finding a BTC block.") },
    MergedDef { id: "hathor", name: "Hathor", year: "2020", start: 620_000, peak: 0.01, half_life: 150_000.0, work_factor: 20.0,
        about: l!("Otra red que admite minería fusionada. El pool decide si reparte sus recompensas a los participantes.", "Another network supporting merged mining. The pool decides whether to distribute its rewards to participants.") },
    MergedDef { id: "rsk", name: "Rootstock (RSK)", year: "2018", start: 503_000, peak: 0.02, half_life: 500_000.0, work_factor: 20.0,
        about: l!("Una cadena lateral con contratos compatibles con Ethereum. No crea moneda nueva: usa bitcoin anclado, custodiado por una federación. Paga a los mineros comisiones pequeñas pero bastante constantes.",
                  "A sidechain with Ethereum-compatible contracts. It creates no new coin: it uses pegged bitcoin held by a federation. It pays miners small but fairly steady fees.") },
    MergedDef { id: "fractal", name: "Fractal Bitcoin", year: "2024", start: 860_000, peak: 0.10, half_life: 12_000.0, work_factor: 600.0 / 90.0,
        about: l!("Una copia del código de Bitcoin con bloques cada 30 segundos; al lanzarse, uno de cada tres se minaba en fusión. Llegó con mucho ruido en septiembre de 2024 y su precio se hundió en pocas semanas.",
                  "A copy of Bitcoin's code with a block every 30 seconds; at launch, one out of three was merge-mined. It arrived with a lot of noise in September 2024 and its price collapsed within weeks.") },
];
/// Payouts represented in the campaign, not a complete live pool catalogue.
/// Sources and deliberate omissions: docs/MERGED-MINING.md.
pub fn pool_merged_chains(name: &str) -> &'static [&'static str] {
    match name {
        "Slush" | "BitMinter" | "AntPool" => &["namecoin"],
        "F2Pool" => &["namecoin", "elastos", "hathor", "fractal"],
        "ViaBTC" => &["namecoin", "syscoin", "elastos", "fractal"],
        _ => &[],
    }
}
pub fn pool_merged_label(name: &str, en: bool) -> String {
    let ids = pool_merged_chains(name);
    if ids.is_empty() {
        return if en { "In this game: no auxiliary payouts" } else { "En este juego: sin reparto auxiliar" }.into();
    }
    let names: Vec<_> = MERGED.iter().filter(|m| ids.contains(&m.id)).map(|m| m.name).collect();
    format!("{} {}", if en { "Auxiliary payouts in this game:" } else { "Reparto auxiliar en este juego:" }, names.join(", "))
}
/// Unsold merged-mining coins lose half their value in this many simulated days.
pub const BAG_HALF_LIFE_DAYS: f64 = 3.0;

// ---------------------------------------------------------------------------
// Historical network hash-rate drops: miners switch off rigs after a retarget,
// slowing blocks and stretching the estimated time to the next adjustment until
// difficulty retargets downward.
// ---------------------------------------------------------------------------
pub struct HashDrop {
    pub id: &'static str,
    /// Retarget boundary where miners shut off rigs (`start % 2016 == 0`).
    pub start: u64,
    /// Retarget height where difficulty drops (`start + 2016`).
    pub end: u64,
    /// Blocks after `end` over which hash rate recovers smoothly back to 1.0.
    pub recover: u64,
    /// Fraction of other miners' hash rate remaining during `[start, end)`.
    pub factor: f64,
    pub label: L,
}
pub static HASH_DROPS: &[HashDrop] = &[
    HashDrop {
        id: "crash2011", start: 165_312, end: 167_328, recover: 2016, factor: 0.82,
        label: l!("Apagón de mineros (−18 % hash): muchos apagan equipos y los bloques se ralentizan", "Miners shut off rigs (−18% hash): blocks slow down until retarget"),
    },
    HashDrop {
        id: "covid2020", start: 620_928, end: 622_944, recover: 2016, factor: 0.84,
        label: l!("Desplome COVID-19 (−16 % hash): muchos equipos se apagan y los bloques se ralentizan", "COVID-19 crash (−16% hash): many rigs shut off and blocks slow down"),
    },
    HashDrop {
        id: "sichuan2020", start: 653_184, end: 655_200, recover: 2016, factor: 0.84,
        label: l!("Fin de lluvias en Sichuan (−16 % hash): granjas desconectadas hasta el reajuste", "End of Sichuan rainy season (−16% hash): farms go offline until retarget"),
    },
    HashDrop {
        id: "china1", start: 683_424, end: 685_440, recover: 2016, factor: 0.84,
        label: l!("Prohibición minera en China, 1.ª ola (−16 % hash): los bloques se frenan", "China mining ban, wave 1 (−16% hash): blocks slow down"),
    },
    HashDrop {
        id: "china2", start: 687_456, end: 689_472, recover: 4032, factor: 0.72,
        label: l!("Éxodo minero de China (−28 % hash): bloques lentos y reajuste alargándose", "China miner exodus (−28% hash): slow blocks and retarget stretching out"),
    },
    HashDrop {
        id: "storm2026", start: 933_408, end: 935_424, recover: 1008, factor: 0.89,
        label: l!("Ola de frío en EE. UU. (−11 % hash): granjas apagadas hasta el reajuste", "U.S. winter storm (−11% hash): farms curtailed until retarget"),
    },
];
pub fn hash_drop_at(height: u64) -> f64 {
    let mut m = 1.0f64;
    for d in HASH_DROPS {
        if height >= d.start && height < d.end {
            m = m.min(d.factor);
        } else if d.recover > 0 && height >= d.end && height < d.end + d.recover {
            let t = (height - d.end) as f64 / d.recover as f64;
            m = m.min(d.factor + (1.0 - d.factor) * t);
        }
    }
    m
}
pub fn active_hash_drop(height: u64) -> Option<&'static HashDrop> {
    HASH_DROPS.iter().find(|d| height >= d.start && height < d.end)
}

// ---------------------------------------------------------------------------
// Explorer links for the milestone blocks and their featured transactions.
// Hashes and txids were checked against mempool.space. The game only hands
// the address to the phone's browser; it never connects by itself.
// ---------------------------------------------------------------------------
pub const EXPLORER: &str = "https://mempool.space";
/// (milestone id, block hash, featured transaction id or "").
pub static LINKS: &[(&str, &str, &str)] = &[
    ("firsttx", "00000000d1145790a8694403d4063f323d499e655c83426834d4ce2f8dd4a2ee", "f4184fc596403b9d638783cf57adfe4c75c605f6356fbc91338530e9831e9e16"),
    ("address", "00000000d14f2e97678951ad004d6699babd27e07ca722c46b30dc24c67eed7a", "6f7cf9580f1c2dfb3c4d5d043cdbb128c640e3f20161245aa7372e9666168516"),
    ("pizza", "00000000152340ca42227603908689183edc47355204e7aca59383b0aaac1fd8", "a1075db55d416d3ca199f55b6084e2115b9345e16c5cf302fc80e9d5fbf5d48d"),
    ("p2sh", "00000000000000ce80a7e057163a4db1d5ad7b20fb6f598c9597b9665c8fb0d4", ""),
    ("csv", "000000000000000004a1b34462cb8aeebd5799177f7a29cf28f2d1961716b5b5", ""),
    ("segwit", "0000000000000000001c8018d9cb3b742ef25114f27563e3fc4a1902167f9893", ""),
    ("taproot", "0000000000000000000687bca986194dc2c1f949318629b44bb54ec0a94d8244", ""),
    ("inscription", "000000000000000000029730547464f056f8b6e2e0a02eaf69c24389983a04f5", "6fb976ab49dcec017f1e201e84395983204ae1a7c2abf7ced0a85d692e442799"),
    ("rune", "0000000000000000000320283a032748cef8227873ff4872689bf23f1cda83a5", ""),
    ("lostsat", "0000000000004c78956f8643262f3622acf22486b120421f893c0553702ba7b5", ""),
    ("fee200", "0000000000000020c334379c4642537b5ab82f4a01e09216b438a55d90733d5e", "4ed20e0768124bc67dc684d57941be1482ccdaa45dadb64be12afba8c8554537"),
    ("fee291", "0000000000000000042450ad2be4f2b6439ed39f70716a7575440d462cf165d9", "cc455ae816e6cdafdb58d54e35d4f46d860047458eacf1c7405dc634631c570d"),
    ("attack51", "000000000000000000219f371994064c0827c1ee1f2de17da4ae4472b7a68216", ""),
    ("unclaimed", "0000000000000000004b27f9ee7ba33d6f048f684aaeb0eea4befd80f1701126", ""),
    ("bigblock", "0000000000000000000515e202c8ae73c8155fc472422d7593af87aa74f2cf3d", "0301e0480b374b32851a9462db29dc19fe830a7f7d7a88b81612b9d42099c0ae"),
    ("fee83", "0000000000000000000022d1fbfb5ea34357dc2c341b160abdf2e8c5a774f847", "b5a2af5845a8d3796308ff9840e567b14cf6bb158ff26c999e6f9a1f5448f9aa"),
    ("capitulation2011", "0000000000000b9746bae9c3dae632c01ecb831fc0a46097cb5575be4f895885", ""),
    ("chinaban", "000000000000000000124347f70edac39e58d972c79086d860929baf07e455aa", ""),
    ("storm", "00000000000000000001f7e8843ba6c103a3577503db97544a9b26072a0acb54", ""),
    ("twentym", "000000000000000000007e95c9885d9eb2d67a3b7027d678376bb487323004ca", ""),
    ("bip110", "00000000000000000000d1e01392faa65ceeaed307f0a3159144b84146ff24ba", ""),
    ("quantum", "000000000000000000003b7bf37c432278b472e4475b568b9eeb4c830cf8520a", ""),
    ("gox", "0000000000000000c74cec7b3145a745bf2b3ffbfee328148a161ddcd224f558", ""),
    ("tether", "00000000000000001e76250b3725547b5887329cfe3a8bb930a70e66747384d3", "5ed3694e8a4fa8d3ec5c75eb6789492c69e65511522b220e94ab51da2b6dd53f"),
    ("swap", "000000000000000000b35880e7c5a1f7482a7c627ff69056d69b8966366ba6b4", "0bb5a53a9c7e84e2c45d6a46a7b72afc2feffb8826b9aeb3848699c6fd856480"),
    ("babylon", "000000000000000000025c7d9798e97c8f5d8502b03f4bd6b99c365991c5f03b", ""),
];
pub fn block_url(id: &str) -> Option<String> {
    LINKS.iter().find(|l| l.0 == id).map(|l| format!("{EXPLORER}/block/{}", l.1))
}
pub fn tx_url(id: &str) -> Option<String> {
    LINKS.iter().find(|l| l.0 == id && !l.2.is_empty()).map(|l| format!("{EXPLORER}/tx/{}?mode=details", l.2))
}

// ---------------------------------------------------------------------------
// How big the player is. Until 2012 one person could hold a real slice of the
// network; from then on the game shrinks you towards an ordinary miner. A
// hardware lot is this fraction of the network, and prices follow.
// ---------------------------------------------------------------------------
pub const PLAYER_SCALE: [f64; 21] = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.6, 0.4, 0.4, 0.2, 0.1, 0.05, 0.03, 0.03, 0.015, 0.008, 0.004, 0.0025, 0.0015, 0.001, 0.0007];
pub fn player_scale(era: usize) -> f64 {
    PLAYER_SCALE[era.min(PLAYER_SCALE.len() - 1)]
}

// ---------------------------------------------------------------------------
// Mining pools. They appear at the height where each kind first existed.
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scheme {
    /// Paid when the pool finds a block, in proportion to your work.
    Prop,
    /// A fixed amount per share whether or not the pool finds blocks; subsidy only.
    Pps,
    /// Like PPS, plus the average transaction fees.
    Fpps,
    /// Paid from the block's own coinbase, miners may build the template.
    Tides,
}
pub struct PoolDef {
    pub id: &'static str,
    pub name: L,
    pub since: L,
    pub height: u64,
    pub scheme: Scheme,
    /// Pool fee (fraction of what you would get).
    pub fee: f64,
    /// Fraction of the other miners' hash rate that is in this pool.
    pub share: f64,
    pub pays: L,
    pub about: L,
}
impl PoolDef {
    /// Pays only when the pool finds a block (so its luck is your luck).
    pub fn lumpy(&self) -> bool {
        matches!(self.scheme, Scheme::Prop | Scheme::Tides)
    }
}
/// Pools are better connected than a lone node: this share of your solo
/// stale risk remains when you mine in one.
pub const POOL_STALE: f64 = 0.7;
/// Fee of the own-template pool once you build your own templates.
pub const TEMPLATE_FEE: f64 = 0.01;
/// Blocks the own-template pool spent on the minority chain in August 2026.
pub const SPLIT_BLOCK: u64 = 961_632;
pub const SPLIT_BLOCKS: u64 = 108;
pub static POOLS: &[PoolDef] = &[
    PoolDef { id: "prop", name: l!("Pool proporcional", "Proportional pool"), since: l!("dic 2010", "Dec 2010"), height: 97_834, scheme: Scheme::Prop, fee: 0.02, share: 0.12,
        pays: l!("Paga cuando el pool encuentra un bloque", "Pays when the pool finds a block"),
        about: l!("Como el primer pool, el de Slush: todos buscan el mismo bloque y, cuando sale, la recompensa y sus comisiones se reparten según el trabajo de cada uno. Si el pool tiene mala racha, tú también.", "Like the first pool, Slush's: everyone looks for the same block and, when it turns up, the reward and its fees are split by each one's work. If the pool has a bad run, so do you.") },
    PoolDef { id: "pps", name: l!("Pago por participación (PPS)", "Pay per share (PPS)"), since: l!("feb 2011", "Feb 2011"), height: 110_000, scheme: Scheme::Pps, fee: 0.05, share: 0.25,
        pays: l!("Paga en cada bloque de la red, pase lo que pase", "Pays on every network block, whatever happens"),
        about: l!("El pool te paga una cantidad fija por tu trabajo, encuentre bloques o no. La mala suerte la asume él y la cobra con una comisión alta. Solo reparte el subsidio: las comisiones de las transacciones se las queda.", "The pool pays you a fixed amount for your work whether it finds blocks or not. It takes on the bad luck and charges a high fee for it. It only shares the subsidy: it keeps the transaction fees.") },
    PoolDef { id: "fpps", name: l!("Pago completo por participación (FPPS)", "Full pay per share (FPPS)"), since: l!("feb 2017", "Feb 2017"), height: 453_000, scheme: Scheme::Fpps, fee: 0.025, share: 0.2,
        pays: l!("Paga en cada bloque de la red, con comisiones", "Pays on every network block, fees included"),
        about: l!("Como PPS, pero añade a tu pago la parte media de las comisiones de las transacciones. Es lo que usan los grandes pools: un ingreso estable y previsible, y el pool decide qué entra en cada bloque.", "Like PPS, but it adds the average transaction fees to your payment. It is what the big pools use: a steady, predictable income, and the pool decides what goes into each block.") },
    PoolDef { id: "tides", name: l!("Pool sin custodia y plantillas propias", "Non-custodial pool, own templates"), since: l!("dic 2023", "Dec 2023"), height: 819_242, scheme: Scheme::Tides, fee: 0.02, share: 0.01,
        pays: l!("Paga desde la coinbase cuando el pool encuentra un bloque", "Pays from the coinbase when the pool finds a block"),
        about: l!("Como OCEAN, que en 2024 publicó DATUM: un protocolo para que cada minero construya su propia plantilla con su nodo, la misma idea que persigue Stratum V2. La recompensa sale del bloque hacia los mineros sin que el pool guarde tu dinero. Es un pool pequeño, que sigue minando Bitcoin: encuentra pocos bloques y cobras a rachas.", "Like OCEAN, which in 2024 published DATUM: a protocol that lets each miner build their own template with their own node, the same idea Stratum V2 pursues. The reward goes from the block to the miners and the pool never holds your money. It is a small pool, still mining Bitcoin: it finds few blocks and you are paid in bursts.") },
];

// ---------------------------------------------------------------------------
// Voices: real forum posts, emails and tweets, shown as cards in the game's
// own style when the chain reaches the height of the day they were written.
// `en` is the original wording; `es` is a translation.
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VoiceKind {
    Forum,
    Tweet,
    Mail,
}
pub struct Voice {
    pub id: &'static str,
    pub height: u64,
    pub kind: VoiceKind,
    pub who: &'static str,
    /// Forum thread, mailing list or handle.
    pub place: &'static str,
    pub date: L,
    pub text: L,
    /// Why it matters, in the game's voice.
    pub context: L,
    pub url: &'static str,
}
include!("voices.rs");

// ---------------------------------------------------------------------------
// The two workshop chapters between the chain and the lab.
// ---------------------------------------------------------------------------
/// Seconds a block needs to reach the second computer of the workshop.
pub const RUSH_DELAY_S: f64 = 0.5;
/// Computers in the workshop network of the fast-machine chapter.
pub const RUSH_NODES: usize = 3;
/// Block intervals to try (seconds) and the time a block needs to cross a
/// worldwide network in that thought experiment.
pub const TEMPO_INTERVALS: [f64; 4] = [10.0, 60.0, 600.0, 3600.0];
pub const TEMPO_DELAY_S: f64 = 12.0;
/// Chance that a block collides with the previous one.
pub fn collision_chance(interval_s: f64, delay_s: f64) -> f64 {
    1.0 - (-delay_s / interval_s.max(1e-9)).exp()
}

// ---------------------------------------------------------------------------
// Transactions confirmed on the chain so far. Year-end totals of the real
// chain, rounded (approximate figures); between two rows the count grows
// evenly, and after the last one at the latest pace.
// ---------------------------------------------------------------------------
pub static TX_TOTALS: &[(u64, f64)] = &[
    (0, 1.0),
    (32_490, 32.7e3),
    (100_410, 216.0e3),
    (160_037, 2.1e6),
    (214_563, 10.6e6),
    (277_996, 30.2e6),
    (336_861, 55.5e6),
    (391_182, 101.0e6),
    (446_033, 184.0e6),
    (501_961, 288.0e6),
    (556_459, 369.0e6),
    (610_691, 489.0e6),
    (663_913, 601.0e6),
    (716_599, 698.0e6),
    (769_787, 792.0e6),
    (823_786, 946.0e6),
    (877_279, 1_138.0e6),
    (930_000, 1_290.0e6),
];
/// Roughly how many transactions the chain holds at `height`.
pub fn chain_txs(height: u64) -> f64 {
    let t = TX_TOTALS;
    let k = t.iter().rposition(|r| r.0 <= height).unwrap_or(0).min(t.len() - 2);
    let (h0, n0) = t[k];
    let (h1, n1) = t[k + 1];
    n0 + (n1 - n0) * (height as f64 - h0 as f64) / (h1 - h0) as f64
}

/// What is known about each pool that lends its name to a node, in a line
/// or two. Only what the sources state; a pool without an entry gets none.
pub fn pool_fact(name: &str) -> Option<L> {
    Some(match name {
        "Slush" => l!("El primer pool que se conoce, anunciado el 27 de noviembre de 2010. Sigue activo: hoy se llama Braiins Pool.", "The first pool known, announced on November 27, 2010. Still running: today it is called Braiins Pool."),
        "DeepBit" => l!("Abrió en febrero de 2011, obra de [Tycho]. Por poco tiempo llegó a tener más de la mitad del hash rate. Sus últimos bloques son de finales de 2013.", "It opened in February 2011, the work of [Tycho]. For a short time it held more than half of the hash rate. Its last blocks are from late 2013."),
        "BTC Guild" => l!("Fundado en mayo de 2011 por Eleuthria. Cerró el 30 de junio de 2015.", "Founded in May 2011 by Eleuthria. It closed on June 30, 2015."),
        "Eligius" => l!("Anunciado en abril de 2011 por Luke Dashjr. No cobraba comisión.", "Announced in April 2011 by Luke Dashjr. It charged no fee."),
        "OzCoin" => l!("Un pool australiano, fundado en junio de 2011.", "An Australian pool, founded in June 2011."),
        "50BTC" => l!("Un pool grande de su época, de pago por participación con un 3 % de comisión.", "A large pool of its time, pay-per-share with a 3% fee."),
        "EclipseMC" => l!("Eclipse Mining Consortium: abrió en junio de 2011, a cargo de Josh Zerlan.", "Eclipse Mining Consortium: it opened in June 2011, run by Josh Zerlan."),
        "GHash.IO" => l!("El pool de CEX.IO, de 2013. A mediados de 2014 rozó o superó la mitad del hash rate y prometió no pasar del 40 %. Ya no existe.", "CEX.IO's pool, from 2013. In mid 2014 it approached or exceeded half of the hash rate and pledged to stay under 40%. It no longer exists."),
        "BitMinter" => l!("Abrió en junio de 2011, obra de DrHaribo. Dejó de minar en julio de 2020.", "It opened in June 2011, the work of DrHaribo. It stopped mining in July 2020."),
        "F2Pool" => l!("Fundado en mayo de 2013, uno de los primeros pools de China. Sigue activo.", "Founded in May 2013, one of the first pools in China. Still running."),
        "AntPool" => l!("El pool de Bitmain, el fabricante de mineros. Fundado en 2014.", "The pool of Bitmain, the maker of miners. Founded in 2014."),
        "BW.COM" => l!("Un pool de China, ya cerrado.", "A pool from China, now closed."),
        "BTCC Pool" => l!("Lanzado en octubre de 2014; ya cerrado.", "Launched in October 2014; now closed."),
        "BTC.com" => l!("Lanzado en septiembre de 2016 bajo Bitmain. Vendido después, hoy se llama CloverPool.", "Launched in September 2016 under Bitmain. Sold later, today it is called CloverPool."),
        "Poolin" => l!("Empresa de pool y alojamiento de mineros. En septiembre de 2022 congeló las retiradas de sus clientes por falta de liquidez.", "A pool and miner-hosting company. In September 2022 it froze its customers' withdrawals in a liquidity crisis."),
        "OCEAN" => l!("Anunciado en noviembre de 2023; su primer bloque es el 819.242. Paga a los mineros en la propia coinbase del bloque y, con DATUM (2024), cada minero puede construir su plantilla.", "Announced in November 2023; its first block is 819,242. It pays miners in the block's own coinbase and, with DATUM (2024), each miner can build their own template."),
        "ViaBTC" => l!("Uno de los pools que popularizó el pago PPS+, que añade las comisiones al pago fijo por participación.", "One of the pools that made PPS+ popular, which adds the fees to the fixed pay per share."),
        "Foundry USA" => l!("Filial de Digital Currency Group. Desde 2021, uno de los mayores pools por hash rate.", "A subsidiary of Digital Currency Group. Since 2021, one of the largest pools by hash rate."),
        _ => return None,
    })
}

/// One way of being paid that a real pool offered: the game's scheme it
/// corresponds to, the pool's fee, the name the pool itself gave the
/// method, and whether the fee is a published figure.
pub struct Offer {
    pub scheme: Scheme,
    pub fee: f64,
    pub method: &'static str,
    pub exact: bool,
}
/// (A macro, so that the lists below are plain constants.)
macro_rules! offer {
    ($scheme:expr, $fee:expr, $method:expr) => {
        Offer { scheme: $scheme, fee: $fee, method: $method, exact: true }
    };
}
/// The four pools behind the core's four pool nodes in each era, most hash
/// rate first, and the payout methods each of them really offered then.
/// An empty name is a miner nobody can identify.
///
/// Methods and fees come from the dated revisions of the Bitcoin wiki's
/// "Comparison of mining pools" table and from the pools' own pages
/// (Braiins, F2Pool, ViaBTC, OCEAN). Score, proportional, PPLNS and DGM
/// all pay when the pool finds blocks: the game treats them as its
/// proportional scheme. SMPPS and CPPSRB (Eligius) pay per share while the
/// pool has funds: treated as PPS. PPS+ is treated as FPPS. Foundry USA
/// does not publish its fee tiers: the 2.5 % is the game's stand-in.
pub fn pool_roster(era_id: &str) -> [(&'static str, &'static [Offer]); 4] {
    use Scheme::*;
    const NONE: (&str, &[Offer]) = ("", &[]);
    match era_id {
        // December 2010: one pool exists, and it is small.
        "pools" => [NONE, NONE, NONE, ("Slush", &[offer!(Prop, 0.02, "Score")])],
        "handover" => [
            ("DeepBit", &[offer!(Pps, 0.10, "PPS"), offer!(Prop, 0.03, "Proporcional")]),
            ("BTC Guild", &[offer!(Prop, 0.0, "Proporcional")]),
            ("Slush", &[offer!(Prop, 0.02, "Score")]),
            ("Eligius", &[offer!(Pps, 0.0, "SMPPS")]),
        ],
        "fpga" => [
            ("DeepBit", &[offer!(Pps, 0.10, "PPS"), offer!(Prop, 0.03, "Proporcional")]),
            ("BTC Guild", &[offer!(Pps, 0.05, "PPS")]),
            ("Slush", &[offer!(Prop, 0.02, "Score")]),
            ("Eligius", &[offer!(Pps, 0.0, "SMPPS")]),
        ],
        "halving1" => [
            ("DeepBit", &[offer!(Pps, 0.10, "PPS"), offer!(Prop, 0.03, "Proporcional")]),
            ("BTC Guild", &[offer!(Pps, 0.05, "PPS")]),
            ("OzCoin", &[offer!(Prop, 0.02, "DGM"), offer!(Pps, 0.04, "PPS")]),
            ("Slush", &[offer!(Prop, 0.02, "Score")]),
        ],
        "fork2013" => [
            ("BTC Guild", &[offer!(Pps, 0.05, "PPS"), offer!(Prop, 0.03, "PPLNS")]),
            ("Slush", &[offer!(Prop, 0.02, "Score")]),
            ("50BTC", &[offer!(Pps, 0.03, "PPS")]),
            ("EclipseMC", &[offer!(Prop, 0.0, "DGM"), offer!(Pps, 0.05, "PPS")]),
        ],
        "asic" => [
            ("BTC Guild", &[offer!(Pps, 0.05, "PPS"), offer!(Prop, 0.03, "PPLNS")]),
            ("GHash.IO", &[offer!(Prop, 0.0, "PPLNS")]),
            ("Eligius", &[offer!(Pps, 0.0, "CPPSRB")]),
            ("BitMinter", &[offer!(Prop, 0.01, "PPLNS")]),
        ],
        "halving2" => [
            ("F2Pool", &[offer!(Pps, 0.03, "PPS")]),
            ("AntPool", &[offer!(Prop, 0.0, "PPLNS"), offer!(Pps, 0.025, "PPS")]),
            ("BTCC Pool", &[offer!(Pps, 0.02, "PPS")]),
            ("Slush", &[offer!(Prop, 0.02, "Score")]),
        ],
        "segwit" => [
            ("BTC.com", &[offer!(Fpps, 0.04, "FPPS")]),
            ("AntPool", &[offer!(Prop, 0.0, "PPLNS"), offer!(Pps, 0.025, "PPS")]),
            ("F2Pool", &[offer!(Pps, 0.03, "PPS")]),
            ("Slush", &[offer!(Prop, 0.02, "Score")]),
        ],
        "halving3" => [
            ("F2Pool", &[offer!(Fpps, 0.025, "PPS+")]),
            ("Poolin", &[offer!(Fpps, 0.025, "FPPS")]),
            ("BTC.com", &[offer!(Fpps, 0.04, "FPPS")]),
            ("AntPool", &[offer!(Prop, 0.0, "PPLNS"), offer!(Pps, 0.025, "PPS")]),
        ],
        "taproot" => [
            ("Foundry USA", &[offer!(Fpps, 0.0, "FPPS")]),
            ("AntPool", &[offer!(Prop, 0.0, "PPLNS"), offer!(Pps, 0.025, "PPS")]),
            ("F2Pool", &[offer!(Fpps, 0.025, "PPS+")]),
            ("Poolin", &[offer!(Fpps, 0.025, "FPPS")]),
        ],
        "halving4" => [
            ("Foundry USA", &[Offer { scheme: Fpps, fee: 0.025, method: "FPPS", exact: false }]),
            ("AntPool", &[offer!(Prop, 0.0, "PPLNS"), offer!(Pps, 0.025, "PPS")]),
            ("ViaBTC", &[offer!(Fpps, 0.04, "PPS+"), offer!(Prop, 0.02, "PPLNS")]),
            ("OCEAN", &[offer!(Tides, 0.02, "TIDES")]),
        ],
        "fees" => [
            ("Foundry USA", &[Offer { scheme: Fpps, fee: 0.025, method: "FPPS", exact: false }]),
            ("AntPool", &[offer!(Prop, 0.0, "PPLNS"), offer!(Pps, 0.025, "PPS")]),
            ("F2Pool", &[offer!(Fpps, 0.04, "FPPS"), offer!(Prop, 0.02, "PPLNS")]),
            ("OCEAN", &[offer!(Tides, 0.02, "TIDES")]),
        ],
        _ => [NONE, NONE, NONE, NONE],
    }
}
/// Names of the era's four pools (see `pool_roster`).
pub fn pool_names(era_id: &str) -> [&'static str; 4] {
    let r = pool_roster(era_id);
    [r[0].0, r[1].0, r[2].0, r[3].0]
}
