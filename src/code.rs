//! "Código": the optional encyclopedia. Each entry takes one idea of the
//! campaign and shows the code behind it, a small bench to try it with real
//! numbers, and a couple of questions. Nothing here is needed to finish the
//! game, and it pays almost nothing: it is there for whoever wants to look
//! under the bonnet while the farm keeps running.
//!
//! The benches compute their figures with the functions in this file, which
//! are ports of the code shown on screen, so what the reader plays with is
//! what the snippet says.

use crate::data::L;

macro_rules! l {
    ($es:expr, $en:expr) => {
        L { es: $es, en: $en }
    };
}

pub struct Q {
    pub q: L,
    pub options: [L; 3],
    pub answer: u8,
    pub explain: L,
}

/// The interactive bench of an entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lab {
    None,
    Stamp,
    Header,
    Merkle,
    Pow,
    Attacker,
    Retarget,
    Compact,
    Coinbase,
    Overflow,
    Shares,
    Subsidy,
    Supply,
    Weight,
    Signal,
    Sha,
    Utxo,
    Work,
    Median,
    Script,
    Maturity,
    Template,
    Ordinal,
    Rigs,
    Where,
    Reuse,
    /// Who can do what in Bitcoin, case by case.
    Who,
    /// What a share of the hash rate buys.
    Majority,
}

pub struct Lesson {
    pub id: &'static str,
    /// Era that unlocks it.
    pub era: &'static str,
    pub title: L,
    pub intro: L,
    /// Where the code comes from.
    pub source: L,
    pub code: &'static str,
    /// What to notice in the code.
    pub notes: &'static [L],
    pub lab: Lab,
    pub link: Option<(&'static str, &'static str)>,
    pub qs: &'static [Q],
}

pub static LESSONS: &[Lesson] = &[
    Lesson {
        id: "stamp", era: "hashcash",
        title: l!("Un sello Hashcash", "A Hashcash stamp"),
        intro: l!("Un sello es una línea de texto. Vale si su hash empieza por suficientes ceros. Hashcash usa SHA-1, el hash corriente en 1997, y pedía 20 bits a cero: un millón de intentos de media. El capítulo 1 del juego calcula ese mismo SHA-1 en cada toque, pero pide solo 4 bits (1 de cada 16) para que se pueda encontrar a mano. Bitcoin, once años después, eligió SHA-256.", "A stamp is a line of text. It is valid if its hash starts with enough zeros. Hashcash uses SHA-1, the everyday hash of 1997, and asked for 20 zero bits: a million tries on average. Chapter 1 of the game computes that same SHA-1 on every tap, but asks for only 4 bits (1 in 16) so that one can be found by hand. Bitcoin, eleven years later, chose SHA-256."),
        source: l!("Python 3 · se puede ejecutar tal cual", "Python 3 · runs as it is"),
        code: "import hashlib\n\n# version:bits:date:resource:ext:rand:counter\nstamp = \"1:20:040806:foo::65f460d0726f420d:13a6b8\"\n\ndigest = hashlib.sha1(stamp.encode()).hexdigest()\nprint(digest)\n# 00000f91d51a9c213f9b7420c35c62b5e818c23e\n\n# 20 zero bits = 5 hex zeros at the front\nprint(digest.startswith(\"00000\"))   # True",
        notes: &[
            l!("El último campo es el contador: lo único que el remitente va cambiando hasta que el hash sale bien.", "The last field is the counter: the only thing the sender keeps changing until the hash comes out right."),
            l!("Comprobar el sello es una sola llamada a la función hash. Encontrarlo costó de media un millón de intentos (2^20).", "Checking the stamp is one call to the hash function. Finding it took about a million tries on average (2^20)."),
            l!("El recurso («foo») ata el sello a un destinatario, y la fecha impide guardarlo para siempre.", "The resource (“foo”) ties the stamp to one recipient, and the date stops it being kept for ever."),
            l!("SHA-1 da 160 bits (40 cifras hexadecimales); SHA-256, 256. En 2005 se le encontraron debilidades a SHA-1 y en 2017 se publicaron dos ficheros distintos con el mismo SHA-1. Para sellar correo en 1997 sobraba; para un dinero pensado para durar, Satoshi tomó la función más fuerte que había en 2008.", "SHA-1 gives 160 bits (40 hex digits); SHA-256 gives 256. In 2005 weaknesses were found in SHA-1, and in 2017 two different files with the same SHA-1 were published. For stamping mail in 1997 it was plenty; for money meant to last, Satoshi took the strongest function there was in 2008."),
            l!("En el juego: los sellos del capítulo 1 son SHA-1, como los de verdad. Desde el capítulo 2, cada toque es un doble SHA-256, como en Bitcoin.", "In the game: the stamps of chapter 1 are SHA-1, like the real ones. From chapter 2 on, every tap is a double SHA-256, as in Bitcoin."),
        ],
        lab: Lab::Stamp, link: Some(("hashcash.org", "http://www.hashcash.org/")),
        qs: &[
            Q { q: l!("¿Qué campo cambia el remitente para buscar un sello válido?", "Which field does the sender change to look for a valid stamp?"),
                options: [l!("La fecha", "The date"), l!("El contador", "The counter"), l!("El destinatario", "The recipient")], answer: 1,
                explain: l!("Fecha y destinatario tienen que ser los de verdad; el contador está ahí para variar el hash.", "Date and recipient have to be the real ones; the counter is there to vary the hash.") },
            Q { q: l!("Pedir un bit a cero más hace que encontrar el sello cueste…", "Asking for one more zero bit makes finding the stamp…"),
                options: [l!("un intento más", "one more try"), l!("el doble", "twice as hard"), l!("diez veces más", "ten times harder")], answer: 1,
                explain: l!("Cada bit parte por la mitad los hashes que valen: 20 bits son 1 de cada 1.048.576.", "Each bit halves the hashes that qualify: 20 bits is 1 in 1,048,576.") },
        ],
    },
    Lesson {
        id: "sha", era: "hashcash",
        title: l!("Una función hash: SHA-256", "A hash function: SHA-256"),
        intro: l!("Todo en Bitcoin descansa en esta pieza: una función que convierte cualquier texto en 256 bits, siempre los mismos para el mismo texto, y que no se puede recorrer hacia atrás. Cambia una letra y la mitad de los bits cambia.", "Everything in Bitcoin rests on this piece: a function that turns any text into 256 bits, always the same ones for the same text, and that cannot be run backwards. Change one letter and half the bits change."),
        source: l!("Python 3 · se puede ejecutar tal cual", "Python 3 · runs as it is"),
        code: "import hashlib\n\na = hashlib.sha256(b\"bitcoin\").hexdigest()\nb = hashlib.sha256(b\"bitcoim\").hexdigest()   # one letter off\nprint(a)\nprint(b)\n\n# how many of the 256 bits differ?\ndiff = bin(int(a, 16) ^ int(b, 16)).count(\"1\")\nprint(diff)    # 137 of 256: about half, as if at random",
        notes: &[
            l!("SHA-256 es de 2001. Hashcash (1997) usaba su antecesora, SHA-1; Bitcoin eligió SHA-256 y la aplica dos veces.", "SHA-256 dates from 2001. Hashcash (1997) used its predecessor, SHA-1; Bitcoin chose SHA-256 and applies it twice."),
            l!("De «bitcoin» a «bitcoim» cambia un solo bit de la entrada y cambian 137 de los 256 bits de la salida.", "From “bitcoin” to “bitcoim” a single input bit changes, and 137 of the 256 output bits change."),
            l!("No hay forma de elegir la salida: para conseguir un hash con cierta forma solo se puede probar entradas. Eso es minar.", "There is no way to choose the output: to get a hash of a certain shape, inputs can only be tried. That is mining."),
        ],
        lab: Lab::Sha, link: None,
        qs: &[
            Q { q: l!("Cambias una letra del texto. ¿Cuántos bits del hash cambian, más o menos?", "You change one letter of the text. Roughly how many bits of the hash change?"),
                options: [l!("Uno", "One"), l!("Ocho", "Eight"), l!("La mitad", "Half of them")], answer: 2,
                explain: l!("Cada bit de salida depende de todos los de entrada: de media cambian 128 de 256.", "Every output bit depends on every input bit: on average 128 of 256 change.") },
            Q { q: l!("Tienes un hash y quieres el texto que lo produjo. ¿Qué puedes hacer?", "You have a hash and want the text that produced it. What can you do?"),
                options: [l!("Aplicar la función al revés", "Run the function backwards"), l!("Probar textos hasta acertar", "Try texts until one matches"), l!("Pedírselo a un nodo", "Ask a node for it")], answer: 1,
                explain: l!("La función solo va en un sentido. Por eso un hash sirve de huella y de prueba de trabajo.", "The function only goes one way. That is why a hash works as a fingerprint and as proof of work.") },
        ],
    },
    Lesson {
        id: "header", era: "chain",
        title: l!("Los 80 bytes de un bloque", "The 80 bytes of a block"),
        intro: l!("Lo que se mina no es el bloque entero, sino su cabecera: seis campos, 80 bytes. El hash de esos 80 bytes es el identificador del bloque. Aquí está la cabecera real del bloque génesis.", "What gets mined is not the whole block but its header: six fields, 80 bytes. The hash of those 80 bytes is the block's identifier. This is the real header of the genesis block."),
        source: l!("Python 3 · datos reales del bloque 0", "Python 3 · real data of block 0"),
        code: "import hashlib\n\nheader = bytes.fromhex(\n  \"01000000\"            # version\n  + \"00\" * 32          # previous block: none\n  + \"3ba3edfd7a7b12b27ac72c3e67768f61\"\n  + \"7fc81bc3888a51323a9fb8aa4b1e5e4a\"  # merkle root\n  + \"29ab5f49\"          # time: 3 Jan 2009\n  + \"ffff001d\"          # bits (the target)\n  + \"1dac2b7c\")         # nonce: 2083236893\n\nh = hashlib.sha256(hashlib.sha256(header).digest())\nprint(h.digest()[::-1].hex())\n# 000000000019d6689c085ae165831e93\n# 4ff763ae46a2a6c172b3f1b60a8ce26f",
        notes: &[
            l!("El campo «bloque anterior» es el eslabón: aquí son 32 ceros porque antes del génesis no hay nada.", "The “previous block” field is the link: here it is 32 zeros because nothing comes before the genesis."),
            l!("Las transacciones no están en la cabecera: solo su resumen, la raíz de Merkle.", "The transactions are not in the header: only their digest, the Merkle root."),
            l!("Bitcoin aplica SHA-256 dos veces. Los números se guardan con los bytes al revés: por eso el [::-1] al imprimir.", "Bitcoin applies SHA-256 twice. Numbers are stored with their bytes reversed: hence the [::-1] when printing."),
        ],
        lab: Lab::Header, link: Some(("mempool.space · block 0", "https://mempool.space/block/000000000019d6689c085ae165831e934ff763ae46a2a6c172b3f1b60a8ce26f")),
        qs: &[
            Q { q: l!("Cambias un solo bit del nonce. ¿Qué le pasa al hash del bloque?", "You change a single bit of the nonce. What happens to the block's hash?"),
                options: [l!("Cambia un bit", "One bit changes"), l!("Cambia entero, sin relación con el anterior", "It changes completely, unrelated to the old one"), l!("Nada: el nonce no entra en el hash", "Nothing: the nonce is not hashed")], answer: 1,
                explain: l!("Es el efecto avalancha: por eso no hay atajo y solo queda probar nonces.", "That is the avalanche effect: it is why there is no shortcut and nonces can only be tried.") },
            Q { q: l!("¿Dónde están las transacciones dentro de la cabecera?", "Where are the transactions inside the header?"),
                options: [l!("Todas, una tras otra", "All of them, one after another"), l!("Solo la primera", "Only the first one"), l!("No están: solo su raíz de Merkle", "They are not: only their Merkle root")], answer: 2,
                explain: l!("Por eso la cabecera mide siempre 80 bytes, lleve el bloque una transacción o cuatro mil.", "That is why the header is always 80 bytes, whether the block carries one transaction or four thousand.") },
        ],
    },
    Lesson {
        id: "merkle", era: "chain",
        title: l!("La raíz de Merkle", "The Merkle root"),
        intro: l!("Los identificadores de las transacciones se emparejan y se resumen con un hash, y así otra vez, hasta que queda uno: la raíz. Tocar cualquier transacción cambia la raíz, y con ella la cabecera.", "Transaction identifiers are paired and hashed, and again, until one is left: the root. Touching any transaction changes the root, and the header with it."),
        source: l!("Python 3 · se puede ejecutar tal cual", "Python 3 · runs as it is"),
        code: "import hashlib\n\ndef sha256d(b):\n    return hashlib.sha256(hashlib.sha256(b).digest()).digest()\n\ndef merkle_root(txids):\n    level = list(txids)\n    while len(level) > 1:\n        if len(level) % 2:           # odd: repeat the last\n            level.append(level[-1])\n        level = [sha256d(level[i] + level[i + 1])\n                 for i in range(0, len(level), 2)]\n    return level[0]",
        notes: &[
            l!("Con una sola transacción (la de recompensa), la raíz es su propio identificador. Es el caso del bloque génesis.", "With a single transaction (the reward), the root is its own identifier. That is the genesis block's case."),
            l!("Para demostrar que una transacción está en un bloque bastan unos pocos hashes del árbol, no el bloque entero.", "To prove that a transaction is in a block a few hashes of the tree are enough, not the whole block."),
        ],
        lab: Lab::Merkle, link: None,
        qs: &[
            Q { q: l!("Un bloque tiene 1.024 transacciones. ¿Cuántos hashes hacen falta para demostrar que una está dentro?", "A block has 1,024 transactions. How many hashes does it take to prove one is inside?"),
                options: [l!("10", "10"), l!("512", "512"), l!("1.024", "1,024")], answer: 0,
                explain: l!("Uno por nivel del árbol: 2^10 = 1.024. Así funcionan las carteras ligeras.", "One per level of the tree: 2^10 = 1,024. That is how light wallets work.") },
            Q { q: l!("Alguien cambia el importe de una transacción ya minada. ¿Qué deja de cuadrar primero?", "Someone changes the amount of a mined transaction. What stops matching first?"),
                options: [l!("La raíz de Merkle de la cabecera", "The Merkle root in the header"), l!("La hora del bloque", "The block's time"), l!("Nada, hasta que se gaste", "Nothing, until it is spent")], answer: 0,
                explain: l!("Cambia el identificador, cambia la raíz, cambia el hash de la cabecera, y el bloque deja de valer.", "The identifier changes, the root changes, the header's hash changes, and the block stops being valid.") },
        ],
    },
    Lesson {
        id: "tx", era: "chain",
        title: l!("Una transacción, por dentro", "A transaction, inside"),
        intro: l!("Así definió Satoshi una transacción en 2009: una lista de entradas, que señalan monedas anteriores y aportan una firma, y una lista de salidas, cada una con un importe y la condición para gastarla. No hay cuentas ni saldos.", "This is how Satoshi defined a transaction in 2009: a list of inputs, which point at earlier coins and bring a signature, and a list of outputs, each with an amount and the condition to spend it. There are no accounts and no balances."),
        source: l!("Bitcoin v0.1.5 (2009) · main.h · C++ de Satoshi, fragmento con líneas partidas", "Bitcoin v0.1.5 (2009) · main.h · Satoshi's C++, excerpt, lines re-wrapped"),
        code: "class COutPoint\n{\npublic:\n    uint256 hash;\n    unsigned int n;\n    // ...\n};\n\n//\n// An input of a transaction.  It contains the location of the\n// previous transaction's output that it claims and a signature\n// that matches the output's public key.\n//\nclass CTxIn\n{\npublic:\n    COutPoint prevout;\n    CScript scriptSig;\n    unsigned int nSequence;\n    // ...\n};\n\n//\n// An output of a transaction.  It contains the public key that\n// the next input must be able to sign with to claim it.\n//\nclass CTxOut\n{\npublic:\n    int64 nValue;\n    CScript scriptPubKey;\n    // ...\n};\n\nclass CTransaction\n{\npublic:\n    int nVersion;\n    vector<CTxIn> vin;\n    vector<CTxOut> vout;\n    int nLockTime;\n    // ...\n};",
        notes: &[
            l!("COutPoint es la dirección de una moneda: el identificador de la transacción que la creó y el número de salida.", "COutPoint is the address of a coin: the identifier of the transaction that created it and the output number."),
            l!("nValue está en satoshis, en un entero de 64 bits. Un bitcoin son 100.000.000.", "nValue is in satoshis, in a 64-bit integer. One bitcoin is 100,000,000."),
            l!("scriptPubKey es un pequeño programa: la cerradura. scriptSig, en la entrada que la gaste, es la llave.", "scriptPubKey is a small program: the lock. scriptSig, in the input that spends it, is the key."),
            l!("Estos cuatro campos siguen siendo hoy los de toda transacción; SegWit añadió los testigos aparte.", "These four fields are still those of every transaction today; SegWit added the witnesses on the side."),
        ],
        lab: Lab::None, link: Some(("github.com/bitcoin/bitcoin · v0.1.5 main.h", "https://github.com/bitcoin/bitcoin/blob/v0.1.5/main.h")),
        qs: &[
            Q { q: l!("¿Qué contiene una entrada (CTxIn)?", "What does an input (CTxIn) contain?"),
                options: [l!("El saldo del que paga", "The payer's balance"), l!("La referencia a una salida anterior y la firma que la abre", "The reference to an earlier output and the signature that opens it"), l!("La dirección del que cobra", "The payee's address")], answer: 1,
                explain: l!("Una entrada no dice «tengo 50»: dice «gasto esa moneda de ahí, y esta es la prueba de que puedo».", "An input does not say “I have 50”: it says “I spend that coin there, and here is the proof that I may”.") },
            Q { q: l!("¿En qué unidad guarda nValue los importes?", "In which unit does nValue keep amounts?"),
                options: [l!("Bitcoins con decimales", "Bitcoins with decimals"), l!("Satoshis, enteros", "Satoshis, as integers"), l!("Dólares", "Dollars")], answer: 1,
                explain: l!("Enteros para que no haya errores de redondeo: el dinero no se calcula con decimales binarios.", "Integers so there are no rounding errors: money is not computed with binary fractions.") },
        ],
    },
    Lesson {
        id: "utxo", era: "chain",
        title: l!("No hay saldos: solo monedas sin gastar", "No balances: only unspent coins"),
        intro: l!("Un nodo no guarda cuánto tiene cada cual. Guarda el conjunto de salidas que nadie ha gastado todavía (UTXO). Una transacción borra unas y crea otras; lo que no reparte es la comisión del minero.", "A node does not keep how much each person has. It keeps the set of outputs nobody has spent yet (UTXO). A transaction deletes some and creates others; what it does not hand out is the miner's fee."),
        source: l!("Python 3 · se puede ejecutar tal cual", "Python 3 · runs as it is"),
        code: "# the whole state of Bitcoin: the coins nobody has spent yet\nutxo = {(\"tx_a\", 0): 50, (\"tx_b\", 1): 30}\n\ndef apply(tx):\n    spent = sum(utxo[i] for i in tx[\"in\"])   # KeyError: no coin\n    paid = sum(tx[\"out\"])\n    assert paid <= spent, \"it would create money\"\n    for i in tx[\"in\"]:\n        del utxo[i]                          # spent for ever\n    for n, value in enumerate(tx[\"out\"]):\n        utxo[(tx[\"id\"], n)] = value\n    return spent - paid                      # the fee\n\npay = {\"id\": \"tx_c\", \"in\": [(\"tx_a\", 0)], \"out\": [20, 29]}\nprint(apply(pay))    # 1\nprint(utxo)\napply(pay)           # KeyError: ('tx_a', 0) is gone",
        notes: &[
            l!("Una moneda se gasta entera. Para pagar 20 con una de 50 se crean dos salidas: 20 para el otro y el cambio para ti.", "A coin is spent whole. To pay 20 with a coin of 50 two outputs are made: 20 for the other party and the change for you."),
            l!("El doble gasto falla solo: la segunda vez la moneda ya no está en el conjunto.", "Double spending fails by itself: the second time the coin is no longer in the set."),
            l!("Tu «saldo» es una suma que hace tu cartera sobre las monedas que puede firmar.", "Your “balance” is a sum your wallet does over the coins it can sign for."),
        ],
        lab: Lab::Utxo, link: None,
        qs: &[
            Q { q: l!("Gastas una moneda de 50 con salidas de 20 y 29. ¿Adónde va el 1 que falta?", "You spend a coin of 50 with outputs of 20 and 29. Where does the missing 1 go?"),
                options: [l!("Se destruye", "It is destroyed"), l!("Al minero, como comisión", "To the miner, as the fee"), l!("Vuelve a ti en el siguiente bloque", "Back to you in the next block")], answer: 1,
                explain: l!("La comisión no se escribe en ningún campo: es entradas menos salidas.", "The fee is not written in any field: it is inputs minus outputs.") },
            Q { q: l!("¿Qué tiene que recordar un nodo para validar pagos nuevos?", "What must a node remember to validate new payments?"),
                options: [l!("El saldo de cada dirección", "The balance of every address"), l!("El conjunto de salidas sin gastar", "The set of unspent outputs"), l!("Solo el último bloque", "Only the last block")], answer: 1,
                explain: l!("Con ese conjunto basta para saber si una entrada gasta algo que existe y que nadie gastó antes.", "That set is enough to know whether an input spends something that exists and nobody spent before.") },
        ],
    },
    Lesson {
        id: "sha256d", era: "chain",
        title: l!("SHA-256 doble: dónde y por qué", "Double SHA-256: where and why"),
        intro: l!("Bitcoin casi nunca aplica SHA-256 una vez: aplica SHA-256 al resultado de SHA-256. Así se calculan el nombre de un bloque, el de una transacción, el árbol de Merkle y las comprobaciones de direcciones y mensajes. Satoshi nunca explicó por qué; esto es lo que se sabe.", "Bitcoin almost never applies SHA-256 once: it applies SHA-256 to the result of SHA-256. That is how the name of a block, that of a transaction, the Merkle tree and the checksums of addresses and messages are computed. Satoshi never explained why; this is what is known."),
        source: l!("Python 3 · datos reales del bloque génesis y de su dirección", "Python 3 · real data of the genesis block and its address"),
        code: "import hashlib\n\ndef sha256(b):\n    return hashlib.sha256(b).digest()\n\ndef sha256d(b):                   # \"hash256\" in Bitcoin's code\n    return sha256(sha256(b))\n\n# 1. the name of a block, and its proof of work\nheader = bytes.fromhex(\n    \"01000000\" + \"00\" * 32\n    + \"3ba3edfd7a7b12b27ac72c3e67768f61\"\n    + \"7fc81bc3888a51323a9fb8aa4b1e5e4a\"\n    + \"29ab5f49\" + \"ffff001d\" + \"1dac2b7c\")\nprint(sha256d(header)[::-1].hex()[:16])   # 000000000019d668\nprint(sha256(header)[::-1].hex()[:16])    # one pass: no zeros\n\n# 2. the checksum of a network message with no payload\nprint(sha256d(b\"\")[:4].hex())             # 5df6e0e2\n\n# 3. the four check bytes at the end of an address\npayload = bytes.fromhex(\n    \"0062e907b15cbf27d5425399ebf6f0fb50ebb88f18\")\nprint(sha256d(payload)[:4].hex())         # c29b7d93\n\n# what it costs: 64-byte pieces, each one a pass of 64 rounds\npieces = lambda n: (n + 9 + 63) // 64\nprint(pieces(80), \"+\", pieces(32))        # 2 + 1",
        notes: &[
            l!("La explicación más aceptada: SHA-256 tiene una debilidad llamada «extensión de longitud». Quien conoce el hash de un mensaje y su tamaño puede calcular el hash de ese mensaje con algo añadido detrás, sin conocer el mensaje.", "The most accepted explanation: SHA-256 has a weakness called “length extension”. Whoever knows the hash of a message and its size can compute the hash of that message with something appended, without knowing the message."),
            l!("Aplicar el hash dos veces la cierra: el resultado interno ya no está a la vista. Ferguson y Schneier lo recomendaban en un libro de 2003, «Practical Cryptography».", "Hashing twice closes it: the inner result is no longer in sight. Ferguson and Schneier recommended it in a 2003 book, “Practical Cryptography”."),
            l!("En los usos de Bitcoin no hay ningún secreto que ese ataque pueda aprovechar, así que parece una precaución: ante la duda, la opción más segura.", "In Bitcoin's uses there is no secret for that attack to exploit, so it looks like a precaution: when in doubt, the safer option."),
            l!("No lo hace más resistente a colisiones: dos mensajes que choquen en la primera pasada chocan también en la segunda.", "It does not make it more collision resistant: two messages that collide in the first pass also collide in the second."),
            l!("El coste: SHA-256 trabaja en bloques de 64 bytes. La cabecera de 80 bytes ocupa 2 bloques y el segundo hash 1 más: 3 en total. Como el primer bloque no cambia al variar el nonce, se calcula una sola vez y cada intento cuesta en realidad 2.", "The cost: SHA-256 works in blocks of 64 bytes. The 80-byte header takes 2 blocks and the second hash 1 more: 3 in all. As the first block does not change when the nonce varies, it is computed only once and each try really costs 2."),
            l!("Lo nuevo lo usa menos, pero no ha desaparecido. SegWit (2017) guarda el script de un pago con un solo SHA-256, aunque sus firmas y su wtxid siguen usando el doble. Taproot (2021) sí lo deja: un solo SHA-256 con una etiqueta delante.", "Newer parts use it less, but it has not gone. SegWit (2017) stores a payment's script with a single SHA-256, although its signatures and its wtxid still use the double one. Taproot (2021) does drop it: a single SHA-256 with a tag in front."),
            l!("La clave dentro de una dirección tampoco lo usa, y eso es de 2009: SHA-256 y luego RIPEMD-160. Son también dos hashes seguidos, así que la extensión de longitud tampoco sirve ahí. La comprobación final de una dirección Base58 sí es doble SHA-256.", "The key inside an address does not use it either, and that dates from 2009: SHA-256 and then RIPEMD-160. Those are also two hashes in a row, so length extension is no use there either. The checksum at the end of a Base58 address is double SHA-256."),
        ],
        lab: Lab::Where, link: None,
        qs: &[
            Q { q: l!("¿Qué permite la «extensión de longitud» de SHA-256?", "What does SHA-256's “length extension” allow?"),
                options: [l!("Encontrar el mensaje a partir del hash", "Finding the message from the hash"), l!("Calcular el hash del mensaje con algo añadido, sin conocerlo", "Computing the hash of the message plus something, without knowing it"), l!("Acortar el hash", "Shortening the hash")], answer: 1,
                explain: l!("No rompe el hash ni revela el mensaje: solo deja continuar la cuenta donde quedó.", "It does not break the hash or reveal the message: it only lets the computation go on where it stopped.") },
            Q { q: l!("¿Hace el doble SHA-256 más difícil encontrar dos mensajes con el mismo hash?", "Does double SHA-256 make it harder to find two messages with the same hash?"),
                options: [l!("Sí, el doble", "Yes, twice as hard"), l!("No: si chocan en la primera pasada, chocan en la segunda", "No: if they collide in the first pass, they collide in the second"), l!("Sí, lo hace imposible", "Yes, it makes it impossible")], answer: 1,
                explain: l!("La segunda pasada recibe la misma entrada en los dos casos.", "The second pass gets the same input in both cases.") },
        ],
    },
    Lesson {
        id: "pow", era: "rush",
        title: l!("Comprobar la prueba de trabajo", "Checking the proof of work"),
        intro: l!("Un bloque vale si el hash de su cabecera, leído como un número, no supera el objetivo. Esta función es todo lo que un nodo necesita para comprobarlo.", "A block is valid if the hash of its header, read as a number, does not exceed the target. This function is all a node needs to check it."),
        source: l!("Bitcoin Core v30.0 · src/pow.cpp (C++; líneas partidas para caber)", "Bitcoin Core v30.0 · src/pow.cpp (C++; lines re-wrapped to fit)"),
        code: "std::optional<arith_uint256> DeriveTarget(\n    unsigned int nBits, const uint256 pow_limit)\n{\n    bool fNegative;\n    bool fOverflow;\n    arith_uint256 bnTarget;\n\n    bnTarget.SetCompact(nBits, &fNegative, &fOverflow);\n\n    // Check range\n    if (fNegative || bnTarget == 0 || fOverflow ||\n        bnTarget > UintToArith256(pow_limit))\n        return {};\n\n    return bnTarget;\n}\n\nbool CheckProofOfWorkImpl(uint256 hash, unsigned int nBits,\n    const Consensus::Params& params)\n{\n    auto bnTarget{DeriveTarget(nBits, params.powLimit)};\n    if (!bnTarget) return false;\n\n    // Check proof of work matches claimed amount\n    if (UintToArith256(hash) > bnTarget)\n        return false;\n\n    return true;\n}",
        notes: &[
            l!("«Empezar por ceros» es una forma de hablar: lo que se compara es hash ≤ objetivo. Cuanto más pequeño el objetivo, más ceros delante.", "“Starting with zeros” is a manner of speaking: what is compared is hash ≤ target. The smaller the target, the more zeros in front."),
            l!("powLimit es el objetivo más fácil permitido: la dificultad 1.", "powLimit is the easiest target allowed: difficulty 1."),
            l!("No hay forma de calcular un nonce que cumpla. Solo se puede probar.", "There is no way to compute a nonce that passes. It can only be tried."),
        ],
        lab: Lab::Pow, link: Some(("github.com/bitcoin/bitcoin · pow.cpp (v30.0)", "https://github.com/bitcoin/bitcoin/blob/v30.0/src/pow.cpp")),
        qs: &[
            Q { q: l!("Para que minar sea más difícil, el objetivo tiene que…", "To make mining harder, the target has to…"),
                options: [l!("subir", "go up"), l!("bajar", "go down"), l!("quedarse igual: se cambia el nonce", "stay the same: the nonce is changed")], answer: 1,
                explain: l!("Un objetivo más pequeño deja pasar menos hashes.", "A smaller target lets fewer hashes through.") },
            Q { q: l!("¿Cuánto le cuesta a un nodo comprobar un bloque que costó trillones de intentos?", "How much does it cost a node to check a block that took quintillions of tries?"),
                options: [l!("Lo mismo que minarlo", "The same as mining it"), l!("Un doble hash y una comparación", "One double hash and one comparison"), l!("Depende de la dificultad", "It depends on the difficulty")], answer: 1,
                explain: l!("Ese desequilibrio es la idea de Hashcash, intacta.", "That imbalance is the Hashcash idea, intact.") },
        ],
    },
    Lesson {
        id: "keys", era: "rush",
        title: l!("Clave privada, clave pública", "Private key, public key"),
        intro: l!("Una clave privada es un número. La pública es un punto de una curva, secp256k1, que sale de sumar el punto G consigo mismo tantas veces como diga ese número. Ir en ese sentido es rápido; volver es inviable.", "A private key is a number. The public key is a point on a curve, secp256k1, obtained by adding the point G to itself as many times as that number says. Going that way is quick; coming back is not feasible."),
        source: l!("Python 3 · se puede ejecutar tal cual", "Python 3 · runs as it is"),
        code: "# secp256k1: y^2 = x^3 + 7 over the integers modulo p\np = 2**256 - 2**32 - 977\nG = (int(\"79BE667EF9DCBBAC55A06295CE870B07\"\n         \"029BFCDB2DCE28D959F2815B16F81798\", 16),\n     int(\"483ADA7726A3C4655DA4FBFC0E1108A8\"\n         \"FD17B448A68554199C47D08FFB10D4B8\", 16))\n\ndef add(P, Q):\n    if P is None: return Q\n    if Q is None: return P\n    if P[0] == Q[0] and (P[1] + Q[1]) % p == 0: return None\n    if P == Q:\n        m = 3 * P[0] * P[0] * pow(2 * P[1], -1, p)\n    else:\n        m = (Q[1] - P[1]) * pow(Q[0] - P[0], -1, p)\n    x = (m * m - P[0] - Q[0]) % p\n    return (x, (m * (P[0] - x) - P[1]) % p)\n\ndef mul(k, P):                 # double and add\n    R = None\n    while k:\n        if k & 1: R = add(R, P)\n        P, k = add(P, P), k >> 1\n    return R\n\nprivate_key = 2                # never use a key like this one\nx, y = mul(private_key, G)\nprint(\"02\" if y % 2 == 0 else \"03\", hex(x)[2:])\n# 02 c6047f9441ed7d6d3045406e95c07cd8\n#    5c778e4b8cef3ca7abac09b95c709ee5",
        notes: &[
            l!("Los números p y G son los de verdad: están en el estándar SEC 2 y en el código de Bitcoin.", "The numbers p and G are the real ones: they are in the SEC 2 standard and in Bitcoin's code."),
            l!("«Doblar y sumar» calcula k·G en unos 256 pasos aunque k tenga 77 cifras.", "“Double and add” computes k·G in about 256 steps even when k has 77 digits."),
            l!("02 o 03 delante de x es la forma comprimida: dice si y es par o impar. En 2009 se usaba la forma larga, 04 + x + y.", "02 or 03 before x is the compressed form: it tells whether y is even or odd. In 2009 the long form was used, 04 + x + y."),
            l!("Una firma demuestra que conoces k sin revelarlo. Con clave 2, como aquí, cualquiera te robaría: hay que elegirla al azar entre 2^256.", "A signature proves you know k without revealing it. With key 2, as here, anyone would rob you: it must be picked at random among 2^256."),
        ],
        lab: Lab::None, link: Some(("secg.org · SEC 2", "https://www.secg.org/sec2-v2.pdf")),
        qs: &[
            Q { q: l!("¿Qué es, en el fondo, una clave privada?", "What is a private key, deep down?"),
                options: [l!("Un fichero cifrado", "An encrypted file"), l!("Un número muy grande elegido al azar", "A very large number picked at random"), l!("Una contraseña que guarda la red", "A password kept by the network")], answer: 1,
                explain: l!("Un número entre 1 y casi 2^256. Quien lo sabe puede gastar las monedas; no hay nada más.", "A number between 1 and almost 2^256. Whoever knows it can spend the coins; there is nothing else.") },
            Q { q: l!("Conoces la clave pública de alguien. ¿Puedes calcular su clave privada?", "You know someone's public key. Can you compute their private key?"),
                options: [l!("Sí, dividiendo por G", "Yes, dividing by G"), l!("No: no se conoce forma viable de hacerlo", "No: no feasible way is known"), l!("Sí, con el hash de la clave", "Yes, with the hash of the key")], answer: 1,
                explain: l!("Es el problema del logaritmo discreto: multiplicar es fácil, deshacerlo no.", "That is the discrete logarithm problem: multiplying is easy, undoing it is not.") },
        ],
    },
    Lesson {
        id: "work", era: "rush",
        title: l!("La cadena con más trabajo", "The chain with the most work"),
        intro: l!("«La cadena más larga» es una simplificación. El programa de 2009 elegía de verdad la más alta, y eso tenía un agujero: muchos bloques fáciles ganarían a pocos difíciles. Desde julio de 2010 se suma el trabajo de cada bloque.", "“The longest chain” is a simplification. The program of 2009 really did choose the tallest one, and that had a hole: many easy blocks would beat a few hard ones. Since July 2010 the work of every block is added up."),
        source: l!("Bitcoin v0.1.5 · main.cpp y Bitcoin Core v30.0 · chain.cpp (líneas partidas)", "Bitcoin v0.1.5 · main.cpp and Bitcoin Core v30.0 · chain.cpp (lines re-wrapped)"),
        code: "// Bitcoin v0.1.5 (2009), main.cpp: the tallest chain wins\n    // New best\n    if (pindexNew->nHeight > nBestHeight)\n\n// Bitcoin Core v30.0, chain.cpp: the work of one block\narith_uint256 GetBlockProof(const CBlockIndex& block)\n{\n    arith_uint256 bnTarget;\n    bool fNegative;\n    bool fOverflow;\n    bnTarget.SetCompact(block.nBits, &fNegative, &fOverflow);\n    if (fNegative || fOverflow || bnTarget == 0)\n        return 0;\n    // We need to compute 2**256 / (bnTarget+1), but we can't\n    // represent 2**256 as it's too large for an arith_uint256.\n    // However, as 2**256 is at least as large as bnTarget+1,\n    // it is equal to ((2**256 - bnTarget - 1) / (bnTarget+1))\n    // + 1, or ~bnTarget / (bnTarget+1) + 1.\n    return (~bnTarget / (bnTarget + 1)) + 1;\n}",
        notes: &[
            l!("El trabajo de un bloque es cuántos hashes cuesta de media encontrarlo: 2^256 / (objetivo + 1).", "The work of a block is how many hashes it takes on average to find it: 2^256 / (target + 1)."),
            l!("Un bloque de dificultad 4 vale por cuatro de dificultad 1.", "A block of difficulty 4 counts as four of difficulty 1."),
            l!("El cambio a «más trabajo» llegó con la versión 0.3.3, en julio de 2010.", "The switch to “most work” came with version 0.3.3, in July 2010."),
        ],
        lab: Lab::Work, link: Some(("github.com/bitcoin/bitcoin · chain.cpp (v30.0)", "https://github.com/bitcoin/bitcoin/blob/v30.0/src/chain.cpp")),
        qs: &[
            Q { q: l!("Cadena A: 10 bloques de dificultad 1. Cadena B: 4 bloques de dificultad 4. ¿Cuál siguen hoy los nodos?", "Chain A: 10 blocks of difficulty 1. Chain B: 4 blocks of difficulty 4. Which do nodes follow today?"),
                options: [l!("A, es más larga", "A, it is longer"), l!("B, acumula más trabajo", "B, it has more work"), l!("La que llegó antes", "Whichever arrived first")], answer: 1,
                explain: l!("A suma 10 y B suma 16. Con la regla de 2009 habría ganado A.", "A adds up to 10 and B to 16. Under the 2009 rule A would have won.") },
            Q { q: l!("¿Qué mide el «trabajo» de un bloque?", "What does the “work” of a block measure?"),
                options: [l!("Su tamaño en bytes", "Its size in bytes"), l!("Los hashes que cuesta de media encontrarlo", "The hashes it takes on average to find it"), l!("Los minutos que tardó", "The minutes it took")], answer: 1,
                explain: l!("Depende solo del objetivo: cuanto más pequeño, más intentos hacen falta.", "It depends only on the target: the smaller it is, the more tries are needed.") },
        ],
    },
    Lesson {
        id: "vote", era: "rush",
        title: l!("Una CPU, un voto", "One CPU, one vote"),
        intro: l!("En una red sin jefe hay que decidir por mayoría qué historia es la buena. Pero ¿mayoría de qué? De personas no: nadie puede contarlas. De direcciones tampoco: se fabrican gratis. La sección 4 del libro blanco responde: de trabajo.", "In a network with no boss the good history must be decided by majority. But a majority of what? Not of people: nobody can count them. Not of addresses either: they are made for free. Section 4 of the white paper answers: of work."),
        source: l!("Cita del libro blanco de Bitcoin (2008) · Python 3", "Quote from the Bitcoin white paper (2008) · Python 3"),
        code: "# \"If the majority were based on one-IP-address-one-vote, it\n#  could be subverted by anyone able to allocate many IPs.\n#  Proof-of-work is essentially one-CPU-one-vote.\"\n#      Bitcoin: A Peer-to-Peer Electronic Cash System, section 4\n\nhonest = {\"addresses\": 1_000, \"hashes_per_second\": 1_000}\ncheat = {\"addresses\": 1_000_000, \"hashes_per_second\": 100}\n\nfor rule in (\"addresses\", \"hashes_per_second\"):\n    share = cheat[rule] / (cheat[rule] + honest[rule])\n    print(rule, round(share * 100, 1), \"% for the cheat\")\n# addresses 99.9 % for the cheat\n# hashes_per_second 9.1 % for the cheat",
        notes: &[
            l!("Inventarse un millón de direcciones no cuesta nada: es el «ataque Sybil». Un hash, en cambio, hay que calcularlo.", "Making up a million addresses costs nothing: that is the “Sybil attack”. A hash, though, has to be computed."),
            l!("«La decisión de la mayoría la representa la cadena más larga, la que tiene invertido el mayor esfuerzo de prueba de trabajo», sigue el texto.", "“The majority decision is represented by the longest chain, which has the greatest proof-of-work effort invested in it”, the text goes on."),
            l!("Satoshi pensaba en ordenadores corrientes. Con GPU y ASIC la frase pasó a ser, en la práctica, «un hash, un voto».", "Satoshi had ordinary computers in mind. With GPUs and ASICs the phrase became, in practice, “one hash, one vote”."),
            l!("El voto solo decide el orden de las transacciones válidas. Ninguna mayoría de mineros puede crear monedas de más o gastar las tuyas: los nodos rechazarían el bloque.", "The vote only decides the order of valid transactions. No majority of miners can create extra coins or spend yours: nodes would reject the block."),
        ],
        lab: Lab::None, link: Some(("bitcoin.org · bitcoin.pdf", "https://bitcoin.org/bitcoin.pdf")),
        qs: &[
            Q { q: l!("¿Por qué no sirve «una dirección IP, un voto»?", "Why does “one IP address, one vote” not work?"),
                options: [l!("Porque las direcciones se pueden fabricar a millones", "Because addresses can be made by the million"), l!("Porque las IP son privadas", "Because IPs are private"), l!("Porque sería lento", "Because it would be slow")], answer: 0,
                explain: l!("Quien controle muchas direcciones controlaría el resultado sin gastar nada.", "Whoever controls many addresses would control the result at no cost.") },
            Q { q: l!("Un minero tiene el 60 % de la potencia. ¿Qué NO puede hacer?", "A miner has 60% of the power. What can it NOT do?"),
                options: [l!("Reordenar pagos recientes", "Reorder recent payments"), l!("Crear bitcoins de más o gastar los de otro", "Create extra bitcoins or spend someone else's"), l!("Minar bloques vacíos", "Mine empty blocks")], answer: 1,
                explain: l!("Las reglas las comprueba cada nodo. La potencia decide el orden, no qué es válido.", "Every node checks the rules. Power decides the order, not what is valid.") },
        ],
    },
    Lesson {
        id: "attacker", era: "tempo",
        title: l!("¿Cuántas confirmaciones esperar?", "How many confirmations to wait for?"),
        intro: l!("El libro blanco termina con un programa en C: la probabilidad de que un atacante con una parte q de la potencia alcance a la cadena honrada cuando va z bloques por detrás.", "The white paper ends with a C program: the probability that an attacker with a share q of the hash rate catches up with the honest chain from z blocks behind."),
        source: l!("Satoshi Nakamoto · «Bitcoin: A Peer-to-Peer Electronic Cash System», sección 11 (C)", "Satoshi Nakamoto · “Bitcoin: A Peer-to-Peer Electronic Cash System”, section 11 (C)"),
        code: "#include <math.h>\ndouble AttackerSuccessProbability(double q, int z)\n{\n    double p = 1.0 - q;\n    double lambda = z * (q / p);\n    double sum = 1.0;\n    int i, k;\n    for (k = 0; k <= z; k++)\n    {\n        double poisson = exp(-lambda);\n        for (i = 1; i <= k; i++)\n            poisson *= lambda / i;\n        sum -= poisson * (1 - pow(q / p, z - k));\n    }\n    return sum;\n}",
        notes: &[
            l!("Con el 10 % de la potencia y 5 confirmaciones, la probabilidad baja de una entre mil.", "With 10% of the hash rate and 5 confirmations, the probability drops below one in a thousand."),
            l!("Cae de forma exponencial con cada bloque… salvo que el atacante tenga más de la mitad. Entonces siempre alcanza.", "It falls exponentially with each block… unless the attacker has more than half. Then he always catches up."),
        ],
        lab: Lab::Attacker, link: Some(("bitcoin.org/bitcoin.pdf", "https://bitcoin.org/bitcoin.pdf")),
        qs: &[
            Q { q: l!("Un atacante tiene el 10 % de la potencia. ¿Qué logra esperar 6 bloques en vez de 1?", "An attacker has 10% of the hash rate. What does waiting 6 blocks instead of 1 achieve?"),
                options: [l!("Nada: el 10 % es el 10 %", "Nothing: 10% is 10%"), l!("Que su probabilidad de éxito se hunda", "His chance of success collapses"), l!("Que la red le expulse", "The network expels him")], answer: 1,
                explain: l!("Tendría que ganar muchas carreras seguidas partiendo de atrás.", "He would have to win many races in a row from behind.") },
            Q { q: l!("¿Y si el atacante tiene el 51 %?", "And if the attacker has 51%?"),
                options: [l!("Con suficientes bloques sigue siendo seguro", "With enough blocks it is still safe"), l!("Ningún número de confirmaciones basta", "No number of confirmations is enough"), l!("Solo puede robar la recompensa", "He can only steal the reward")], answer: 1,
                explain: l!("Con más de la mitad, su cadena crece más rápido que la honrada: tarde o temprano la adelanta.", "With more than half, his chain grows faster than the honest one: sooner or later it overtakes.") },
        ],
    },
    Lesson {
        id: "spv", era: "tempo",
        title: l!("Comprobar un pago sin tener el bloque", "Checking a payment without the block"),
        intro: l!("La sección 8 del libro blanco: una cartera ligera guarda solo las cabeceras. Para saber que una transacción está en un bloque le basta el camino de hashes que la une a la raíz de Merkle.", "Section 8 of the white paper: a light wallet keeps only the headers. To know that a transaction is in a block, the path of hashes joining it to the Merkle root is enough."),
        source: l!("Python 3 · se puede ejecutar tal cual", "Python 3 · runs as it is"),
        code: "import hashlib\n\ndef sha256d(b):\n    return hashlib.sha256(hashlib.sha256(b).digest()).digest()\n\ndef verify(txid, index, branch, root):\n    h = txid\n    for sibling in branch:\n        if index & 1:                 # we are the right child\n            h = sha256d(sibling + h)\n        else:                         # we are the left child\n            h = sha256d(h + sibling)\n        index >>= 1\n    return h == root\n\n# four transactions; prove that number 2 is in the block\ntx = [sha256d(bytes([i])) for i in range(4)]\nab, cd = sha256d(tx[0] + tx[1]), sha256d(tx[2] + tx[3])\nroot = sha256d(ab + cd)\nprint(verify(tx[2], 2, [tx[3], ab], root))    # True\nprint(verify(tx[1], 2, [tx[3], ab], root))    # False",
        notes: &[
            l!("En cada nivel hay que saber si vas a la izquierda o a la derecha: lo dice un bit de la posición.", "At every level you need to know whether you go on the left or on the right: one bit of the position says so."),
            l!("Con cuatro transacciones hacen falta dos hashes. Con un millón, veinte.", "With four transactions two hashes are needed. With a million, twenty."),
            l!("La prueba dice que está en el bloque, no que el bloque sea válido: para eso la cartera confía en el trabajo acumulado encima.", "The proof says it is in the block, not that the block is valid: for that the wallet trusts the work piled on top."),
        ],
        lab: Lab::None, link: None,
        qs: &[
            Q { q: l!("¿Qué guarda una cartera ligera (SPV) de cada bloque?", "What does a light (SPV) wallet keep of each block?"),
                options: [l!("Todas las transacciones", "Every transaction"), l!("Solo la cabecera de 80 bytes", "Only the 80-byte header"), l!("Nada", "Nothing")], answer: 1,
                explain: l!("80 bytes por bloque: unos 4,2 MB al año. Así cabía en un teléfono.", "80 bytes per block: about 4.2 MB a year. That is how it fitted in a phone.") },
            Q { q: l!("Con la misma prueba intentas colar otra transacción. ¿Qué pasa?", "With the same proof you try to slip in another transaction. What happens?"),
                options: [l!("Pasa, si es del mismo bloque", "It passes, if it is from the same block"), l!("El hash final no coincide con la raíz", "The final hash does not match the root"), l!("Depende del minero", "It depends on the miner")], answer: 1,
                explain: l!("El ejemplo lo hace en su última línea: False.", "The example does it on its last line: False.") },
        ],
    },
    Lesson {
        id: "retarget", era: "lab",
        title: l!("El reajuste de dificultad", "The difficulty retarget"),
        intro: l!("Cada 2.016 bloques, cada nodo compara lo que tardó esa ventana con las dos semanas que debería haber tardado, y escala el objetivo en la misma proporción.", "Every 2,016 blocks, each node compares how long that window took with the two weeks it should have taken, and scales the target by the same proportion."),
        source: l!("Bitcoin Core v30.0 · src/pow.cpp, CalculateNextWorkRequired (C++, fragmento)", "Bitcoin Core v30.0 · src/pow.cpp, CalculateNextWorkRequired (C++, excerpt)"),
        code: "// Limit adjustment step\nint64_t nActualTimespan =\n    pindexLast->GetBlockTime() - nFirstBlockTime;\nif (nActualTimespan < params.nPowTargetTimespan/4)\n    nActualTimespan = params.nPowTargetTimespan/4;\nif (nActualTimespan > params.nPowTargetTimespan*4)\n    nActualTimespan = params.nPowTargetTimespan*4;\n\n// Retarget\nconst arith_uint256 bnPowLimit =\n    UintToArith256(params.powLimit);\narith_uint256 bnNew;\n\n// (a special rule for Testnet4 is left out here)\nbnNew.SetCompact(pindexLast->nBits);\n\nbnNew *= nActualTimespan;\nbnNew /= params.nPowTargetTimespan;\n\nif (bnNew > bnPowLimit)\n    bnNew = bnPowLimit;\n\nreturn bnNew.GetCompact();",
        notes: &[
            l!("Se escala el objetivo, no la dificultad: si la ventana tardó la mitad, el objetivo se divide entre dos y la dificultad se duplica.", "The target is scaled, not the difficulty: if the window took half as long, the target is halved and the difficulty doubles."),
            l!("Los dos «if» del principio son el tope: como mucho ×4 o ÷4 en un solo reajuste.", "The two “ifs” at the top are the cap: at most ×4 or ÷4 in one retarget."),
            l!("El último «if» es el suelo: el objetivo nunca es más fácil que powLimit. Por eso en 2009 la dificultad no bajó de 1.", "The last “if” is the floor: the target is never easier than powLimit. That is why in 2009 the difficulty did not go below 1."),
        ],
        lab: Lab::Retarget, link: Some(("github.com/bitcoin/bitcoin · pow.cpp (v30.0)", "https://github.com/bitcoin/bitcoin/blob/v30.0/src/pow.cpp")),
        qs: &[
            Q { q: l!("La red multiplica su potencia por 100 de un día para otro. ¿Cuánto sube la dificultad en el siguiente reajuste?", "The network's hash rate grows a hundredfold overnight. How much does the difficulty rise at the next retarget?"),
                options: [l!("×100", "×100"), l!("×4 como mucho", "×4 at most"), l!("Nada hasta el siguiente halving", "Nothing until the next halving")], answer: 1,
                explain: l!("El tope de ×4 por ventana hace que tarde varios reajustes en ponerse al día.", "The ×4 cap per window means it takes several retargets to catch up.") },
            Q { q: l!("¿Quién ejecuta este código?", "Who runs this code?"),
                options: [l!("Un servidor central de Bitcoin", "A central Bitcoin server"), l!("Los mineros más grandes", "The largest miners"), l!("Cada nodo, por su cuenta, y todos obtienen lo mismo", "Every node, on its own, and all get the same result")], answer: 2,
                explain: l!("Solo usa datos que están en la cadena: no hay nada que votar ni que anunciar.", "It only uses data that is in the chain: there is nothing to vote on or announce.") },
        ],
    },
    Lesson {
        id: "compact", era: "lab",
        title: l!("«bits»: el objetivo en 4 bytes", "“bits”: the target in 4 bytes"),
        intro: l!("El objetivo es un número de 256 bits, pero en la cabecera ocupa solo 4 bytes: un exponente y tres bytes de mantisa. La «dificultad» que se ve en todas partes sale de ahí.", "The target is a 256-bit number, but in the header it takes just 4 bytes: an exponent and three bytes of mantissa. The “difficulty” shown everywhere comes from that."),
        source: l!("Python 3 · se puede ejecutar tal cual", "Python 3 · runs as it is"),
        code: "def target_from_bits(bits):\n    exponent = bits >> 24\n    mantissa = bits & 0xffffff\n    return mantissa * 256 ** (exponent - 3)\n\ndef difficulty(bits):\n    easiest = target_from_bits(0x1d00ffff)\n    return easiest / target_from_bits(bits)\n\nprint(difficulty(0x1d00ffff))   # 1.0\nprint(difficulty(0x1b0404cb))   # 16307.42...\nprint(difficulty(0x1903a30c))   # 1180923195.25...",
        notes: &[
            l!("La dificultad no está escrita en ningún bloque: es cuántas veces más pequeño es el objetivo que el más fácil.", "The difficulty is not written in any block: it is how many times smaller the target is than the easiest one."),
            l!("0x1d00ffff es el objetivo del bloque génesis: dificultad 1.", "0x1d00ffff is the genesis block's target: difficulty 1."),
        ],
        lab: Lab::Compact, link: None,
        qs: &[
            Q { q: l!("Dificultad 16.307 significa que encontrar un bloque es…", "Difficulty 16,307 means that finding a block is…"),
                options: [l!("16.307 veces más difícil que con dificultad 1", "16,307 times harder than at difficulty 1"), l!("16.307 hashes", "16,307 hashes"), l!("16.307 segundos", "16,307 seconds")], answer: 0,
                explain: l!("Es una proporción entre objetivos. Con dificultad 1 hacen falta de media unos 4.295 millones de hashes (2^32).", "It is a ratio between targets. At difficulty 1 it takes about 4,295 million hashes on average (2^32).") },
            Q { q: l!("Si el exponente de «bits» baja en uno, el objetivo…", "If the exponent in “bits” goes down by one, the target…"),
                options: [l!("se divide entre 256", "is divided by 256"), l!("se divide entre 2", "is divided by 2"), l!("se divide entre 10", "is divided by 10")], answer: 0,
                explain: l!("El exponente cuenta bytes: un byte menos son 8 bits menos.", "The exponent counts bytes: one byte less is 8 bits less.") },
        ],
    },
    Lesson {
        id: "mtp", era: "lab",
        title: l!("La hora de un bloque", "The time of a block"),
        intro: l!("Nadie tiene un reloj fiable en una red sin jefe. Cada bloque lleva la hora que dice su minero, y solo se le exigen dos cosas: ser posterior a la mediana de los 11 bloques anteriores y no adelantarse más de 2 horas.", "Nobody has a trustworthy clock in a network with no boss. Each block carries the time its miner says, and only two things are asked of it: to be later than the median of the previous 11 blocks, and not more than 2 hours ahead."),
        source: l!("Bitcoin Core v30.0 · chain.h y Bitcoin v0.1.5 · main.cpp (líneas partidas)", "Bitcoin Core v30.0 · chain.h and Bitcoin v0.1.5 · main.cpp (lines re-wrapped)"),
        code: "// Bitcoin Core v30.0, chain.h\nstatic constexpr int nMedianTimeSpan = 11;\n\nint64_t GetMedianTimePast() const\n{\n    int64_t pmedian[nMedianTimeSpan];\n    int64_t* pbegin = &pmedian[nMedianTimeSpan];\n    int64_t* pend = &pmedian[nMedianTimeSpan];\n\n    const CBlockIndex* pindex = this;\n    for (int i = 0; i < nMedianTimeSpan && pindex;\n         i++, pindex = pindex->pprev)\n        *(--pbegin) = pindex->GetBlockTime();\n\n    std::sort(pbegin, pend);\n    return pbegin[(pend - pbegin) / 2];\n}\n\n// Bitcoin v0.1.5 (2009), main.cpp: the two rules\n    // Check timestamp\n    if (nTime > GetAdjustedTime() + 2 * 60 * 60)\n        return error(\"CheckBlock() : block timestamp too far\"\n                     \" in the future\");\n\n    // Check timestamp against prev\n    if (nTime <= pindexPrev->GetMedianTimePast())\n        return error(\"AcceptBlock() : block's timestamp is too\"\n                     \" early\");",
        notes: &[
            l!("Las dos reglas son de 2009 y siguen iguales. La mediana aguanta a cinco mineros mentirosos de once.", "Both rules date from 2009 and are unchanged. The median withstands five lying miners out of eleven."),
            l!("Por eso un bloque puede llevar una hora anterior a la del bloque que tiene debajo. Ocurre de verdad.", "That is why a block may carry a time earlier than the block under it. It really happens."),
            l!("Esa hora importa: con ella se calcula el reajuste de dificultad cada 2.016 bloques.", "That time matters: the difficulty retarget every 2,016 blocks is computed with it."),
        ],
        lab: Lab::Median, link: Some(("github.com/bitcoin/bitcoin · chain.h (v30.0)", "https://github.com/bitcoin/bitcoin/blob/v30.0/src/chain.h")),
        qs: &[
            Q { q: l!("¿Puede un bloque tener una hora anterior a la del bloque previo?", "Can a block have a time earlier than the previous block's?"),
                options: [l!("No, nunca", "No, never"), l!("Sí, mientras supere la mediana de los 11 anteriores", "Yes, as long as it beats the median of the previous 11"), l!("Solo en testnet", "Only on testnet")], answer: 1,
                explain: l!("La regla compara con la mediana, no con el último bloque.", "The rule compares with the median, not with the last block.") },
            Q { q: l!("¿Cuánto puede adelantarse un minero respecto a la hora de la red?", "How far ahead of network time can a miner go?"),
                options: [l!("10 minutos", "10 minutes"), l!("2 horas", "2 hours"), l!("Lo que quiera", "As far as it likes")], answer: 1,
                explain: l!("2 * 60 * 60 segundos, tal como lo escribió Satoshi.", "2 * 60 * 60 seconds, just as Satoshi wrote it.") },
        ],
    },
    Lesson {
        id: "coinbase", era: "genesis",
        title: l!("El mensaje del bloque génesis", "The message in the genesis block"),
        intro: l!("La transacción de recompensa tiene un campo libre donde el minero puede escribir lo que quiera. Satoshi dejó ahí un titular. Estos son los bytes reales.", "The reward transaction has a free field where the miner can write anything. Satoshi left a headline there. These are the real bytes."),
        source: l!("Python 3 · datos reales del bloque 0", "Python 3 · real data of block 0"),
        code: "script = bytes.fromhex(\n  \"04ffff001d0104455468652054696d6573\"\n  \"2030332f4a616e2f32303039204368616e\"\n  \"63656c6c6f72206f6e206272696e6b206f\"\n  \"66207365636f6e64206261696c6f757420\"\n  \"666f722062616e6b73\")\n\n# 4 bytes of bits, 1 of extra nonce, 1 of length...\nprint(script[8:].decode())\n# The Times 03/Jan/2009 Chancellor on brink\n# of second bailout for banks",
        notes: &[
            l!("Los primeros bytes son el objetivo (ffff001d, otra vez) y un contador, el «extra nonce», que el minero sube cuando agota el nonce de la cabecera.", "The first bytes are the target (ffff001d again) and a counter, the “extra nonce”, which the miner raises when the header's nonce runs out."),
            l!("Ese mismo campo es donde los pools escriben hoy su nombre: así se sabe quién minó un bloque.", "That same field is where pools write their name today: that is how it is known who mined a block."),
            l!("La recompensa de un bloque no se puede gastar hasta 100 bloques después (COINBASE_MATURITY = 100).", "A block's reward cannot be spent until 100 blocks later (COINBASE_MATURITY = 100)."),
        ],
        lab: Lab::Coinbase, link: Some(("mempool.space · coinbase del bloque 0", "https://mempool.space/tx/4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b?mode=details")),
        qs: &[
            Q { q: l!("¿Para qué sirve el titular del periódico?", "What is the newspaper headline for?"),
                options: [l!("Demuestra que el bloque no se creó antes de esa fecha", "It proves the block was not made before that date"), l!("Es la clave privada de Satoshi", "It is Satoshi's private key"), l!("Fija la dificultad inicial", "It sets the initial difficulty")], answer: 0,
                explain: l!("Nadie podía conocer ese titular antes del 3 de enero de 2009. Y de paso, dice algo.", "Nobody could have known that headline before 3 January 2009. And it says something, too.") },
            Q { q: l!("¿Qué hace un minero cuando ha probado los 4.295 millones de nonces de la cabecera sin éxito?", "What does a miner do after trying all 4,295 million header nonces without success?"),
                options: [l!("Espera al siguiente bloque", "Waits for the next block"), l!("Cambia el extra nonce de la recompensa, y vuelve a empezar", "Changes the extra nonce in the reward, and starts again"), l!("Baja la dificultad", "Lowers the difficulty")], answer: 1,
                explain: l!("Cambiar la recompensa cambia la raíz de Merkle, y con ella toda la cabecera: otros 4.295 millones de intentos nuevos.", "Changing the reward changes the Merkle root, and the whole header with it: another 4,295 million fresh tries.") },
        ],
    },
    Lesson {
        id: "patoshi", era: "genesis",
        title: l!("Patoshi: la huella del primer minero", "Patoshi: the first miner's fingerprint"),
        intro: l!("Cada bloque de 2009 paga a una clave distinta, así que mirando quién cobra no se puede agrupar nada. En 2013 Sergio Demian Lerner miró otra cosa: el extra nonce. Al dibujarlo bloque a bloque, miles de bloques forman rectas con la misma pendiente, como si los hubiera minado una sola máquina sin parar. A ese minero se le acabó llamando Patoshi, y se cree que era Satoshi. Es una deducción muy aceptada, no una prueba.", "Every block of 2009 pays a different key, so nothing can be grouped by looking at who gets paid. In 2013 Sergio Demian Lerner looked at something else: the extra nonce. Plotted block by block, thousands of blocks form straight lines with the same slope, as if one machine had mined them without stopping. That miner came to be called Patoshi, and is believed to have been Satoshi. It is a widely accepted inference, not a proof."),
        source: l!("Pseudocódigo · lo que hace el análisis", "Pseudocode · what the analysis does"),
        code: "for block in blocks_of_2009:\n    extra_nonce = read_extra_nonce(block.coinbase)\n    plot(block.height, extra_nonce)\n\n# A miner that never restarts leaves a line:\n# its counter only goes up, block after block,\n# until the program is started again.\n#\n# Many miners, each with its own counter,\n# leave many short lines with other slopes.",
        notes: &[
            l!("La huella está en cómo trabaja el programa, no en a quién paga: por eso funciona aunque cada bloque use una clave nueva.", "The fingerprint is in how the program works, not in whom it pays: that is why it works even though each block uses a new key."),
            l!("En 2013 Lerner estimó «a ojo» en torno a un millón de bitcoin. En 2019 afinó: unos 22.000 bloques y cerca de 1,1 millones. El propio autor avisa de que no puede estar seguro al cien por cien.", "In 2013 Lerner estimated “at eyesight” around a million bitcoin. In 2019 he refined it: about 22,000 blocks and close to 1.1 million. The author himself warns that he cannot be one hundred percent certain."),
            l!("Una segunda huella, publicada después: en esos bloques el último byte del nonce solo toma valores de 0 a 9 y de 19 a 58, algo que el programa normal no hace.", "A second fingerprint, published later: in those blocks the last byte of the nonce only takes values from 0 to 9 and from 19 to 58, which the ordinary program does not do."),
        ],
        lab: Lab::None, link: Some(("bitslog.com · Sergio D. Lerner", "https://bitslog.com/2013/04/17/the-well-deserved-fortune-of-satoshi-nakamoto/")),
        qs: &[
            Q { q: l!("¿Por qué no basta con mirar las direcciones para saber qué bloques minó Satoshi?", "Why is looking at the addresses not enough to know which blocks Satoshi mined?"),
                options: [l!("Porque cada bloque paga a una clave distinta", "Because each block pays a different key"), l!("Porque están cifradas", "Because they are encrypted"), l!("Porque se borraron", "Because they were deleted")], answer: 0,
                explain: l!("Nada en la cadena une esas claves entre sí. Hubo que buscar otra pista.", "Nothing in the chain ties those keys together. Another clue had to be found.") },
            Q { q: l!("¿Es seguro que Patoshi era Satoshi?", "Is it certain that Patoshi was Satoshi?"),
                options: [l!("Sí, lo firma la cadena", "Yes, the chain signs it"), l!("No: es una deducción razonable, sin prueba", "No: it is a reasonable inference, without proof"), l!("No: se demostró que era otra persona", "No: it was shown to be someone else")], answer: 1,
                explain: l!("Encaja con todo lo que se sabe, pero nadie ha firmado nada con esas claves para demostrarlo.", "It fits everything that is known, but nobody has signed anything with those keys to prove it.") },
        ],
    },
    Lesson {
        id: "miner", era: "genesis",
        title: l!("El minero de Satoshi", "Satoshi's miner"),
        intro: l!("Este es el bucle con el que se minaron los primeros bloques, dentro del propio programa y en una CPU. Hace lo mismo que el botón HASH: hash doble, comparar con el objetivo, sumar uno al nonce.", "This is the loop that mined the first blocks, inside the program itself and on a CPU. It does what the HASH button does: double hash, compare with the target, add one to the nonce."),
        source: l!("Bitcoin v0.1.5 (2009) · main.cpp · C++ de Satoshi, fragmento con líneas partidas", "Bitcoin v0.1.5 (2009) · main.cpp · Satoshi's C++, excerpt, lines re-wrapped"),
        code: "uint256 hashTarget =\n    CBigNum().SetCompact(pblock->nBits).getuint256();\nuint256 hash;\nloop\n{\n    BlockSHA256(&tmp.block, nBlocks0, &tmp.hash1);\n    BlockSHA256(&tmp.hash1, nBlocks1, &hash);\n\n    if (hash <= hashTarget)\n    {\n        pblock->nNonce = tmp.block.nNonce;\n        assert(hash == pblock->GetHash());\n        // ... save the key, process the block ...\n        break;\n    }\n\n    // Update nTime every few seconds\n    if ((++tmp.block.nNonce & 0x3ffff) == 0)\n    {\n        CheckForShutdown(3);\n        if (tmp.block.nNonce == 0)\n            break;\n        if (pindexPrev != pindexBest)\n            break;\n        // ...\n    }\n}",
        notes: &[
            l!("«loop» es una macro de Satoshi: for (;;). No hay más condición de salida que encontrar el bloque o que cambie algo.", "“loop” is a macro of Satoshi's: for (;;). There is no exit condition but finding the block or something changing."),
            l!("Cada 262.144 intentos (0x3ffff) mira si otro nodo ya encontró el bloque: pindexPrev != pindexBest. Entonces abandona y empieza sobre el nuevo.", "Every 262,144 tries (0x3ffff) it checks whether another node already found the block: pindexPrev != pindexBest. Then it gives up and starts on the new one."),
            l!("Si el nonce da la vuelta entera y vuelve a 0, también sale: hay que cambiar otra cosa de la cabecera para seguir.", "If the nonce wraps all the way round to 0 it also leaves: something else in the header must change to go on."),
            l!("Minar se quitó del programa en 2016 (versión 0.13): ya solo tenía sentido con hardware especializado.", "Mining was removed from the program in 2016 (version 0.13): by then it only made sense on specialised hardware."),
        ],
        lab: Lab::None, link: Some(("github.com/bitcoin/bitcoin · v0.1.5 main.cpp", "https://github.com/bitcoin/bitcoin/blob/v0.1.5/main.cpp")),
        qs: &[
            Q { q: l!("¿Qué hace el bucle si otro nodo encuentra el bloque antes?", "What does the loop do if another node finds the block first?"),
                options: [l!("Termina el suyo igualmente", "It finishes its own anyway"), l!("Abandona y empieza a minar encima del nuevo", "It gives up and starts mining on top of the new one"), l!("Se detiene hasta el día siguiente", "It stops until the next day")], answer: 1,
                explain: l!("Seguir sería trabajar para un bloque que casi seguro quedará huérfano.", "Going on would mean working for a block that will almost surely be orphaned.") },
            Q { q: l!("¿Cuál es la condición para haber encontrado un bloque?", "What is the condition for having found a block?"),
                options: [l!("hash == hashTarget", "hash == hashTarget"), l!("hash <= hashTarget", "hash <= hashTarget"), l!("nNonce == 0", "nNonce == 0")], answer: 1,
                explain: l!("Menor o igual que el objetivo. La misma línea, en esencia, sigue en Bitcoin Core.", "Less than or equal to the target. In essence the same line is still in Bitcoin Core.") },
        ],
    },
    Lesson {
        id: "script", era: "genesis",
        title: l!("Script: la cerradura es un programa", "Script: the lock is a program"),
        intro: l!("Cada salida lleva un programa diminuto, y gastarla es aportar los datos que lo hacen terminar en «verdadero». El lenguaje es una pila, sin bucles. Esta es la instrucción que más se ejecuta: comprobar una firma.", "Each output carries a tiny program, and spending it means supplying the data that make it end in “true”. The language is a stack, with no loops. This is the instruction that runs most: checking a signature."),
        source: l!("Bitcoin v0.1.5 (2009) · script.cpp · C++ de Satoshi, fragmento con líneas partidas", "Bitcoin v0.1.5 (2009) · script.cpp · Satoshi's C++, excerpt, lines re-wrapped"),
        code: "case OP_CHECKSIG:\ncase OP_CHECKSIGVERIFY:\n{\n    // (sig pubkey -- bool)\n    if (stack.size() < 2)\n        return false;\n\n    valtype& vchSig    = stacktop(-2);\n    valtype& vchPubKey = stacktop(-1);\n\n    // Subset of script starting at the most recent\n    // codeseparator\n    CScript scriptCode(pbegincodehash, pend);\n\n    // Drop the signature, since there's no way for a\n    // signature to sign itself\n    scriptCode.FindAndDelete(CScript(vchSig));\n\n    bool fSuccess = CheckSig(vchSig, vchPubKey, scriptCode,\n                             txTo, nIn, nHashType);\n\n    stack.pop_back();\n    stack.pop_back();\n    stack.push_back(fSuccess ? vchTrue : vchFalse);\n    // ...\n}",
        notes: &[
            l!("(sig pubkey -- bool): saca de la pila una firma y una clave pública, y deja verdadero o falso.", "(sig pubkey -- bool): it takes a signature and a public key off the stack and leaves true or false."),
            l!("Los primeros pagos eran «clave pública + OP_CHECKSIG». Pagar a una dirección añade OP_DUP OP_HASH160 … OP_EQUALVERIFY delante.", "The first payments were “public key + OP_CHECKSIG”. Paying to an address puts OP_DUP OP_HASH160 … OP_EQUALVERIFY in front."),
            l!("La firma cubre la transacción que gasta: por eso no vale para otra, y por eso no puede firmarse a sí misma.", "The signature covers the spending transaction: that is why it is no good for another one, and why it cannot sign itself."),
            l!("Sin bucles, todo programa termina. Fue una decisión de diseño, no una carencia.", "With no loops, every program ends. That was a design decision, not a shortcoming."),
        ],
        lab: Lab::Script, link: Some(("github.com/bitcoin/bitcoin · v0.1.5 script.cpp", "https://github.com/bitcoin/bitcoin/blob/v0.1.5/script.cpp")),
        qs: &[
            Q { q: l!("¿Qué deja OP_CHECKSIG en la pila?", "What does OP_CHECKSIG leave on the stack?"),
                options: [l!("La firma", "The signature"), l!("Verdadero o falso", "True or false"), l!("El importe", "The amount")], answer: 1,
                explain: l!("Consume firma y clave, y deja el resultado. Si al final hay «verdadero», la moneda se puede gastar.", "It consumes signature and key and leaves the result. If “true” is left at the end, the coin can be spent.") },
            Q { q: l!("¿Por qué Script no tiene bucles?", "Why does Script have no loops?"),
                options: [l!("Satoshi no sabía programarlos", "Satoshi could not program them"), l!("Para que validar siempre termine y cueste poco", "So that validating always ends and costs little"), l!("Porque ocupan mucho", "Because they take much room")], answer: 1,
                explain: l!("Todos los nodos ejecutan todos los programas: uno que no acabara pararía la red.", "Every node runs every program: one that never ended would halt the network.") },
        ],
    },
    Lesson {
        id: "address", era: "genesis",
        title: l!("De clave pública a dirección", "From public key to address"),
        intro: l!("Una dirección no es una clave: es el hash de una clave pública, con un byte de versión delante y cuatro de comprobación detrás, escrito en Base58. Este código convierte la clave del bloque génesis en la dirección más famosa.", "An address is not a key: it is the hash of a public key, with a version byte in front and four check bytes behind, written in Base58. This code turns the genesis block's key into the most famous address."),
        source: l!("Python 3 · datos reales (necesita ripemd160 en hashlib)", "Python 3 · real data (needs ripemd160 in hashlib)"),
        code: "import hashlib\n\nB58 = (\"123456789ABCDEFGHJKLMNPQRSTUVWXYZ\"\n       \"abcdefghijkmnopqrstuvwxyz\")\n\ndef sha256d(b):\n    return hashlib.sha256(hashlib.sha256(b).digest()).digest()\n\ndef base58check(payload):\n    data = payload + sha256d(payload)[:4]      # 4-byte checksum\n    n, out = int.from_bytes(data, \"big\"), \"\"\n    while n:\n        n, r = divmod(n, 58)\n        out = B58[r] + out\n    zeros = len(data) - len(data.lstrip(b\"\\0\"))\n    return \"1\" * zeros + out\n\n# the public key that the genesis block pays to\npubkey = bytes.fromhex(\n    \"04678afdb0fe5548271967f1a67130b7105cd6a828e03909a679\"\n    \"62e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384d\"\n    \"f7ba0b8d578a4c702b6bf11d5f\")\nh160 = hashlib.new(\"ripemd160\", hashlib.sha256(pubkey).digest())\nprint(base58check(b\"\\x00\" + h160.digest()))\n# 1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa",
        notes: &[
            l!("Dos hashes seguidos: SHA-256 y luego RIPEMD-160. Quedan 20 bytes.", "Two hashes in a row: SHA-256 and then RIPEMD-160. That leaves 20 bytes."),
            l!("Base58 quita 0, O, I y l para que no se confundan al copiar a mano.", "Base58 leaves out 0, O, I and l so they are not mixed up when copied by hand."),
            l!("Los cuatro bytes de comprobación hacen que una errata dé una dirección inválida y no un pago perdido.", "The four check bytes make a typo give an invalid address rather than a lost payment."),
            l!("El byte de versión 0 es el que hace que estas direcciones empiecen por 1.", "Version byte 0 is what makes these addresses start with 1."),
        ],
        lab: Lab::None, link: Some(("mempool.space · 1A1zP1…DivfNa", "https://mempool.space/address/1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa")),
        qs: &[
            Q { q: l!("¿Qué hay dentro de una dirección que empieza por 1?", "What is inside an address that starts with 1?"),
                options: [l!("La clave privada cifrada", "The encrypted private key"), l!("El hash de una clave pública y una comprobación", "The hash of a public key and a checksum"), l!("El saldo", "The balance")], answer: 1,
                explain: l!("20 bytes de hash, uno de versión y cuatro de comprobación.", "20 bytes of hash, one of version and four of checksum.") },
            Q { q: l!("Te equivocas en una letra al copiar una dirección. Lo normal es que…", "You get one letter wrong when copying an address. Normally…"),
                options: [l!("el dinero vaya a otra persona", "the money goes to someone else"), l!("la cartera la rechace: la comprobación no cuadra", "the wallet rejects it: the checksum does not match"), l!("se corrija sola", "it corrects itself")], answer: 1,
                explain: l!("La comprobación de 32 bits deja pasar un error de cada 4.000 millones.", "The 32-bit checksum lets through one error in 4,000 million.") },
        ],
    },
    Lesson {
        id: "firsttx", era: "genesis",
        title: l!("El primer pago: bloque 170", "The first payment: block 170"),
        intro: l!("El 12 de enero de 2009 Satoshi envió 10 BTC a Hal Finney. Estos son los 275 bytes de aquella transacción, leídos campo a campo.", "On 12 January 2009 Satoshi sent 10 BTC to Hal Finney. These are the 275 bytes of that transaction, read field by field."),
        source: l!("Python 3 · bytes reales de la transacción f4184fc5…", "Python 3 · real bytes of transaction f4184fc5…"),
        code: "raw = bytes.fromhex(\n    \"0100000001c997a5e56e104102fa209c6a852dd90660a20b2d9c3524\"\n    \"23edce25857fcd3704000000004847304402204e45e16932b8af5149\"\n    \"61a1d3a1a25fdf3f4f7732e9d624c6c61548ab5fb8cd410220181522\"\n    \"ec8eca07de4860a4acdd12909d831cc56cbbac4622082221a8768d1d\"\n    \"0901ffffffff0200ca9a3b00000000434104ae1a62fe09c5f51b1390\"\n    \"5f07f06b99a2f7159b2225f374cd378d71302fa28414e7aab37397f5\"\n    \"54a7df5f142c21c1b7303b8a0626f1baded5c72a704f7e6cd84cac00\"\n    \"286bee0000000043410411db93e1dcdb8a016b49840f8c53bc1eb68a\"\n    \"382e97b1482ecad7b148a6909a5cb2e0eaddfb84ccf9744464f82e16\"\n    \"0bfa9b8b64f9d4c03f999b8643f656b412a3ac00000000\")\n\ndef num(i, size):\n    return int.from_bytes(raw[i:i + size], \"little\")\n\nprint(num(0, 4))                  # version: 1\nprint(raw[4])                     # inputs: 1\nprint(raw[5:37][::-1].hex())      # coin spent: 0437cd7f...\nprint(num(37, 4))                 # ...its output number: 0\nsig = raw[41]                     # signature script length\nout = 41 + 1 + sig + 4            # skip it, and the sequence\nprint(raw[out])                   # outputs: 2\nprint(num(out + 1, 8) / 1e8)      # 10.0 BTC to Hal Finney\nprint(num(out + 77, 8) / 1e8)     # 40.0 BTC back to Satoshi",
        notes: &[
            l!("La moneda que gasta es la recompensa del bloque 9: 50 BTC enteros.", "The coin it spends is the reward of block 9: a whole 50 BTC."),
            l!("Dos salidas: 10 para Hal y 40 de cambio para Satoshi. 10 + 40 = 50: no pagó comisión.", "Two outputs: 10 for Hal and 40 in change for Satoshi. 10 + 40 = 50: he paid no fee."),
            l!("Los números van con el byte menos significativo delante: 00ca9a3b son 1.000.000.000 satoshis.", "Numbers go least significant byte first: 00ca9a3b is 1,000,000,000 satoshis."),
        ],
        lab: Lab::None, link: Some(("mempool.space · f4184fc5…", "https://mempool.space/tx/f4184fc596403b9d638783cf57adfe4c75c605f6356fbc91338530e9831e9e16?mode=details")),
        qs: &[
            Q { q: l!("Satoshi gastó una moneda de 50 BTC para pagar 10. ¿Qué pasó con los otros 40?", "Satoshi spent a 50 BTC coin to pay 10. What happened to the other 40?"),
                options: [l!("Se quedaron en la moneda vieja", "They stayed in the old coin"), l!("Volvieron a él en una segunda salida", "They went back to him in a second output"), l!("Fueron la comisión", "They were the fee")], answer: 1,
                explain: l!("Una moneda se gasta entera: el cambio es una salida más, a una clave tuya.", "A coin is spent whole: the change is one more output, to a key of yours.") },
            Q { q: l!("¿Qué comisión pagó aquella transacción?", "What fee did that transaction pay?"),
                options: [l!("0", "0"), l!("0,01 BTC", "0.01 BTC"), l!("1 BTC", "1 BTC")], answer: 0,
                explain: l!("Entradas 50, salidas 50. Con los bloques vacíos no hacía falta pagar por el sitio.", "Inputs 50, outputs 50. With empty blocks there was no need to pay for room.") },
        ],
    },
    Lesson {
        id: "p2p", era: "genesis",
        title: l!("Cómo se hablan dos nodos", "How two nodes talk"),
        intro: l!("Los nodos se conectan por TCP al puerto 8333 y se mandan mensajes con una cabecera fija: cuatro bytes mágicos, el nombre del mensaje, el tamaño y una comprobación. Este es un «verack» completo, el más corto que existe.", "Nodes connect over TCP to port 8333 and send each other messages with a fixed header: four magic bytes, the name of the message, the size and a checksum. This is a whole “verack”, the shortest there is."),
        source: l!("Python 3 · se puede ejecutar tal cual", "Python 3 · runs as it is"),
        code: "import hashlib, struct\n\ndef message(command, payload=b\"\"):\n    once = hashlib.sha256(payload).digest()\n    check = hashlib.sha256(once)\n    return (bytes.fromhex(\"f9beb4d9\")         # magic: mainnet\n            + command.ljust(12, b\"\\0\")         # name, 12 bytes\n            + struct.pack(\"<I\", len(payload))  # payload length\n            + check.digest()[:4]               # checksum\n            + payload)\n\nprint(message(b\"verack\").hex())\n# f9beb4d9 76657261636b000000000000 00000000 5df6e0e2",
        notes: &[
            l!("f9 be b4 d9 marca el principio de cada mensaje de la red principal. Está en el código de 2009.", "f9 be b4 d9 marks the start of every mainnet message. It is in the code of 2009."),
            l!("El saludo: cada lado manda «version» y contesta «verack». Después vienen inv, getdata, tx, block.", "The handshake: each side sends “version” and answers “verack”. Then come inv, getdata, tx, block."),
            l!("La cabecera de 2009 no tenía comprobación: se añadió en 2010.", "The header of 2009 had no checksum: it was added in 2010."),
            l!("Nadie da permiso para conectarse. Un nodo solo cree lo que puede comprobar por sí mismo.", "Nobody gives permission to connect. A node only believes what it can check for itself."),
        ],
        lab: Lab::None, link: None,
        qs: &[
            Q { q: l!("¿Para qué sirven los cuatro bytes f9beb4d9?", "What are the four bytes f9beb4d9 for?"),
                options: [l!("Son la contraseña de la red", "They are the network's password"), l!("Marcan dónde empieza un mensaje y de qué red es", "They mark where a message starts and which network it is from"), l!("Son la versión del programa", "They are the program's version")], answer: 1,
                explain: l!("Testnet usa otros: así un nodo no mezcla redes por error.", "Testnet uses different ones: that way a node does not mix networks by mistake.") },
            Q { q: l!("Un nodo recibe un bloque de un desconocido. ¿Qué hace?", "A node receives a block from a stranger. What does it do?"),
                options: [l!("Lo acepta si viene de muchos", "It accepts it if it comes from many"), l!("Lo comprueba entero él mismo", "It checks all of it itself"), l!("Pregunta a un servidor central", "It asks a central server")], answer: 1,
                explain: l!("No hay nodos de confianza: cada uno valida todas las reglas.", "There are no trusted nodes: each one validates every rule.") },
        ],
    },
    Lesson {
        id: "reuse", era: "genesis",
        title: l!("Una dirección, un solo uso", "One address, one use"),
        intro: l!("Una dirección se puede usar mil veces y funciona. Pero conviene no repetirla, por dos motivos: todo lo que cobres y pagues con ella queda enlazado a la vista de cualquiera, y cada vez que gastas enseñas tu clave pública y una firma más.", "An address can be used a thousand times and it works. But it is better not to repeat it, for two reasons: everything you receive and pay with it is linked in plain sight, and every time you spend you show your public key and one more signature."),
        source: l!("Cita del libro blanco (2008) · Python 3 · se puede ejecutar tal cual", "Quote from the white paper (2008) · Python 3 · runs as it is"),
        code: "# \"a new key pair should be used for each transaction to keep\n#  them from being linked to a common owner.\"\n#                           Bitcoin white paper, section 10\n\n# And one more reason. Spending shows your public key and a\n# signature. Two signatures made with the same secret number k\n# give away the private key. Arithmetic modulo n, the size of\n# the secp256k1 group:\nn = int(\"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFE\"\n        \"BAAEDCE6AF48A03BBFD25E8CD0364141\", 16)\nr = int(\"79BE667EF9DCBBAC55A06295CE870B07\"\n        \"029BFCDB2DCE28D959F2815B16F81798\", 16)   # x of 1*G\n\nkey = 0xC0FFEE                 # the private key (a secret)\nk = 1                          # the number that got repeated\n\ndef sign(z):                   # ECDSA: s = (z + r*key) / k\n    return (z + r * key) * pow(k, -1, n) % n\n\nz1, z2 = 1111, 2222            # two different messages\ns1, s2 = sign(z1), sign(z2)    # public, on the chain\n\n# anyone can now do this, knowing only z, r and s:\nk_found = (z1 - z2) * pow(s1 - s2, -1, n) % n\nkey_found = (s1 * k_found - z1) * pow(r, -1, n) % n\nprint(hex(key_found))          # 0xc0ffee",
        notes: &[
            l!("Privacidad: la cadena es pública. Quien sepa que una dirección es tuya ve todos sus cobros, su saldo y a quién pagas. Con una dirección nueva por cobro, cada pago queda suelto.", "Privacy: the chain is public. Whoever knows an address is yours sees everything it received, its balance and whom you pay. With a new address per payment, each one stands alone."),
            l!("También delatas a los demás: quien te paga ve tu saldo, y quien cobra de ti ve de dónde viene tu dinero.", "You give others away too: whoever pays you sees your balance, and whoever you pay sees where your money comes from."),
            l!("Seguridad: una dirección solo guarda el hash de tu clave pública. La clave no se ve hasta que gastas. Si no repites, cuando queda a la vista ya no protege nada.", "Security: an address only holds the hash of your public key. The key is not seen until you spend. If you do not repeat, once it is in sight it protects nothing any more."),
            l!("El ejemplo es un fallo real: en agosto de 2013 un error en el generador de números al azar de Android hizo que carteras repitieran k, y se robaron bitcoins así. Hoy k se calcula a partir de la clave y del mensaje (RFC 6979) y no se puede repetir por accidente.", "The example is a real failure: in August 2013 a bug in Android's random number generator made wallets repeat k, and bitcoins were stolen that way. Today k is computed from the key and the message (RFC 6979) and cannot be repeated by accident."),
            l!("Las carteras actuales te dan una dirección nueva en cada cobro, todas derivadas de la misma semilla: no hay que hacer copias nuevas.", "Today's wallets give you a new address for each payment, all derived from the same seed: no new backups are needed."),
            l!("Como minero: si cobras siempre en la misma dirección, todo el mundo ve cuánto has minado. Las pools lo hacen a propósito; tú no tienes por qué.", "As a miner: if you always get paid to the same address, everybody sees how much you have mined. Pools do it on purpose; you need not."),
        ],
        lab: Lab::Reuse, link: Some(("bitcoin.org · bitcoin.pdf", "https://bitcoin.org/bitcoin.pdf")),
        qs: &[
            Q { q: l!("Publicas una dirección para donaciones y la usas también para todo lo demás. ¿Qué ve cualquiera?", "You publish an address for donations and use it for everything else too. What does anyone see?"),
                options: [l!("Solo las donaciones", "Only the donations"), l!("Todos tus cobros, tu saldo y tus pagos desde ella", "Everything you receive, your balance and your payments from it"), l!("Nada: está cifrado", "Nothing: it is encrypted")], answer: 1,
                explain: l!("En la cadena no hay nada cifrado: solo faltan los nombres, y aquí lo has puesto tú.", "Nothing on the chain is encrypted: only names are missing, and here you supplied it.") },
            Q { q: l!("¿Cuándo queda a la vista la clave pública de una dirección normal?", "When does the public key of an ordinary address come into sight?"),
                options: [l!("Al crear la dirección", "When the address is created"), l!("Al cobrar", "When receiving"), l!("Al gastar desde ella", "When spending from it")], answer: 2,
                explain: l!("Hasta entonces solo se conoce su hash. Por eso lo ideal es que, al verse, la dirección ya esté vacía para siempre.", "Until then only its hash is known. That is why, ideally, by the time it shows the address is empty for good.") },
        ],
    },
    Lesson {
        id: "maturity", era: "difficulty",
        title: l!("100 bloques de espera", "A wait of 100 blocks"),
        intro: l!("La recompensa de un bloque no se puede gastar hasta que tiene 100 bloques encima. Si el bloque acabara huérfano, su recompensa desaparecería, y con ella todo pago hecho con esas monedas.", "The reward of a block cannot be spent until it has 100 blocks on top. If the block ended up orphaned its reward would vanish, and with it every payment made with those coins."),
        source: l!("Bitcoin v0.1.5 · main.h, main.cpp y Bitcoin Core v30.0 · tx_verify.cpp (líneas partidas)", "Bitcoin v0.1.5 · main.h, main.cpp and Bitcoin Core v30.0 · tx_verify.cpp (lines re-wrapped)"),
        code: "// Bitcoin v0.1.5 (2009), main.h and main.cpp\nstatic const int COINBASE_MATURITY = 100;\n\nint CMerkleTx::GetBlocksToMaturity() const\n{\n    if (!IsCoinBase())\n        return 0;\n    return max(0, (COINBASE_MATURITY+20)\n                  - GetDepthInMainChain());\n}\n\n// Bitcoin Core v30.0, consensus/tx_verify.cpp\n    // If prev is coinbase, check that it's matured\n    if (coin.IsCoinBase() &&\n        nSpendHeight - coin.nHeight < COINBASE_MATURITY) {\n        return state.Invalid(\n            TxValidationResult::TX_PREMATURE_SPEND,\n            \"bad-txns-premature-spend-of-coinbase\",\n            strprintf(\"tried to spend coinbase at depth %d\",\n                      nSpendHeight - coin.nHeight));\n    }",
        notes: &[
            l!("La constante es la misma desde 2009: 100.", "The constant has been the same since 2009: 100."),
            l!("La cartera de Satoshi esperaba 20 más, 120, antes de enseñar las monedas como disponibles.", "Satoshi's wallet waited 20 more, 120, before showing the coins as available."),
            l!("100 bloques son unas 16 horas y 40 minutos a 10 minutos por bloque.", "100 blocks are about 16 hours 40 minutes at 10 minutes a block."),
        ],
        lab: Lab::Maturity, link: Some(("github.com/bitcoin/bitcoin · tx_verify.cpp (v30.0)", "https://github.com/bitcoin/bitcoin/blob/v30.0/src/consensus/tx_verify.cpp")),
        qs: &[
            Q { q: l!("Minas un bloque. ¿Cuándo puedes gastar su recompensa?", "You mine a block. When can you spend its reward?"),
                options: [l!("En el bloque siguiente", "In the next block"), l!("Cuando tenga 100 bloques encima", "When it has 100 blocks on top"), l!("Tras el siguiente reajuste", "After the next retarget")], answer: 1,
                explain: l!("Hasta entonces la red rechaza cualquier transacción que la gaste.", "Until then the network rejects any transaction that spends it.") },
            Q { q: l!("¿Por qué existe esa espera?", "Why is that wait there?"),
                options: [l!("Para frenar a los mineros", "To slow miners down"), l!("Porque un bloque huérfano dejaría sin valor los pagos hechos con su recompensa", "Because an orphaned block would void the payments made with its reward"), l!("Para ahorrar disco", "To save disk")], answer: 1,
                explain: l!("Un pago normal sobrevive a una reorganización; una recompensa de un bloque descartado, no.", "An ordinary payment survives a reorganisation; the reward of a discarded block does not.") },
        ],
    },
    Lesson {
        id: "cpu", era: "difficulty",
        title: l!("Lo que hace una CPU: SHA-256 entero", "What a CPU does: all of SHA-256"),
        intro: l!("En 2009 se mina con el procesador del PC. Esto es lo que ejecuta, completo: trocear el mensaje en bloques de 64 bytes, estirar cada uno a 64 palabras y pasarlas por 64 rondas de sumas, rotaciones y mezclas de bits.", "In 2009 mining is done with the PC's processor. This is what it runs, all of it: cut the message into 64-byte pieces, stretch each to 64 words and put them through 64 rounds of additions, rotations and bit mixing."),
        source: l!("Python 3 · SHA-256 completo, comprobado contra hashlib", "Python 3 · complete SHA-256, checked against hashlib"),
        code: "import hashlib\n\nM = 0xffffffff\ndef rotr(x, n):\n    return (x >> n | x << (32 - n)) & M\n\ndef root(p, k):          # 32 bits after the point of p^(1/k)\n    r = 0\n    for b in range(40, -1, -1):\n        if (r | 1 << b) ** k <= p << 32 * k:\n            r |= 1 << b\n    return r & M\n\nprimes = [n for n in range(2, 312)\n          if all(n % d for d in range(2, n))]\nK = [root(p, 3) for p in primes]        # 64 round constants\nH = [root(p, 2) for p in primes[:8]]    # the starting state\n\ndef sha256(msg):\n    msg += b\"\\x80\" + bytes(-(len(msg) + 9) % 64) \\\n        + (len(msg) * 8).to_bytes(8, \"big\")\n    h = list(H)\n    for i in range(0, len(msg), 64):\n        w = [int.from_bytes(msg[i + 4 * j:i + 4 * j + 4], \"big\")\n             for j in range(16)]\n        for j in range(16, 64):         # stretch 16 words to 64\n            x, y = w[j - 15], w[j - 2]\n            s0 = rotr(x, 7) ^ rotr(x, 18) ^ x >> 3\n            s1 = rotr(y, 17) ^ rotr(y, 19) ^ y >> 10\n            w.append((w[j - 16] + s0 + w[j - 7] + s1) & M)\n        a, b, c, d, e, f, g, hh = h\n        for j in range(64):              # the 64 rounds\n            s1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25)\n            t1 = hh + s1 + (e & f ^ ~e & g) + K[j] + w[j]\n            s0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22)\n            t2 = s0 + (a & b ^ a & c ^ b & c)\n            a, b, c, d, e, f, g, hh = \\\n                (t1 + t2) & M, a, b, c, (d + t1) & M, e, f, g\n        new = (a, b, c, d, e, f, g, hh)\n        h = [(x + y) & M for x, y in zip(h, new)]\n    return b\"\".join(x.to_bytes(4, \"big\") for x in h)\n\nprint(sha256(b\"bitcoin\") == hashlib.sha256(b\"bitcoin\").digest())\n# True",
        notes: &[
            l!("Las constantes no son mágicas: son los primeros 32 bits decimales de las raíces cúbicas (K) y cuadradas (H) de los primeros números primos.", "The constants are not magic: they are the first 32 fractional bits of the cube roots (K) and square roots (H) of the first primes."),
            l!("Una CPU es una máquina de propósito general: hace una ronda tras otra, de una en una. Un núcleo de 2009 daba en torno a un millón de hashes dobles por segundo.", "A CPU is a general-purpose machine: it does one round after another, one at a time. A 2009 core gave around a million double hashes per second."),
            l!("No hay ni un «si…» dentro de las rondas: siempre las mismas operaciones, en el mismo orden. Por eso se deja copiar tan bien en miles de núcleos de GPU o en un circuito.", "There is not a single “if” inside the rounds: always the same operations, in the same order. That is why it copies so well onto thousands of GPU cores or into a circuit."),
            l!("Minar un bloque son dos SHA-256 seguidos sobre 80 bytes: tres pasadas de 64 rondas.", "Mining a block is two SHA-256 in a row over 80 bytes: three passes of 64 rounds."),
        ],
        lab: Lab::None, link: None,
        qs: &[
            Q { q: l!("¿De dónde salen las 64 constantes K de SHA-256?", "Where do the 64 constants K of SHA-256 come from?"),
                options: [l!("Las eligió la NSA en secreto", "The NSA chose them in secret"), l!("De las raíces cúbicas de los primeros 64 primos", "From the cube roots of the first 64 primes"), l!("Son aleatorias", "They are random")], answer: 1,
                explain: l!("Son números que cualquiera puede recalcular: así nadie puede haber escondido una trampa en ellos.", "They are numbers anyone can recompute: that way nobody can have hidden a trick in them.") },
            Q { q: l!("¿Por qué SHA-256 se presta tanto a hacerse en paralelo o en un chip?", "Why does SHA-256 lend itself so well to parallel hardware or a chip?"),
                options: [l!("Porque usa mucha memoria", "Because it uses much memory"), l!("Porque son siempre las mismas operaciones simples, sin decisiones", "Because it is always the same simple operations, with no decisions"), l!("Porque es corto", "Because it is short")], answer: 1,
                explain: l!("Sin ramas ni memoria, cada intento es idéntico e independiente de los demás.", "With no branches and no memory, each try is identical and independent of the others.") },
        ],
    },
    Lesson {
        id: "extranonce", era: "gpu",
        title: l!("El nonce se queda corto", "The nonce runs out"),
        intro: l!("El nonce ocupa 4 bytes: 4.294.967.296 valores. Una CPU de 2009 tardaba más de media hora en probarlos todos; una GPU, segundos. Cuando se acaban, el minero cambia un contador dentro de la transacción de recompensa, el «extranonce», y vuelve a empezar.", "The nonce takes 4 bytes: 4,294,967,296 values. A CPU of 2009 took over half an hour to try them all; a GPU, seconds. When they run out the miner changes a counter inside the reward transaction, the “extranonce”, and starts again."),
        source: l!("Python 3 · se puede ejecutar tal cual", "Python 3 · runs as it is"),
        code: "NONCES = 2**32            # the header's nonce is 4 bytes\n\nfor name, rate in [(\"CPU 2009\", 2e6), (\"GPU 2010\", 4e8),\n                   (\"ASIC 2013\", 6e10), (\"ASIC 2024\", 2e14)]:\n    print(name, NONCES / rate, \"seconds to try them all\")",
        notes: &[
            l!("Cambiar el extranonce cambia la transacción de recompensa, luego la raíz de Merkle, luego la cabecera: 4.000 millones de nonces nuevos.", "Changing the extranonce changes the reward transaction, then the Merkle root, then the header: 4,000 million fresh nonces."),
            l!("Es el mismo contador que Satoshi dejó en 4 en el bloque génesis.", "It is the same counter Satoshi left at 4 in the genesis block."),
            l!("Un ASIC moderno agota el nonce en veinte millonésimas de segundo: por eso también varía la hora y bits de la versión.", "A modern ASIC uses up the nonce in twenty millionths of a second: that is why it also varies the time and bits of the version."),
        ],
        lab: Lab::None, link: None,
        qs: &[
            Q { q: l!("¿Cuántos valores distintos tiene el nonce de la cabecera?", "How many different values does the header's nonce have?"),
                options: [l!("65.536", "65,536"), l!("Unos 4.300 millones", "About 4,300 million"), l!("Infinitos", "Infinitely many")], answer: 1,
                explain: l!("2^32. Suficiente en 2009, nada desde las GPU.", "2^32. Enough in 2009, nothing since GPUs.") },
            Q { q: l!("Se han probado todos los nonces sin éxito. ¿Qué hace el minero?", "Every nonce has been tried without luck. What does the miner do?"),
                options: [l!("Espera al bloque siguiente", "It waits for the next block"), l!("Cambia el extranonce de la coinbase y vuelve a empezar", "It changes the coinbase extranonce and starts again"), l!("Baja la dificultad", "It lowers the difficulty")], answer: 1,
                explain: l!("Cualquier cambio en la cabecera da 2^32 intentos nuevos.", "Any change to the header gives 2^32 new tries.") },
        ],
    },
    Lesson {
        id: "gpucode", era: "gpu",
        title: l!("Lo que hace una GPU: miles de nonces a la vez", "What a GPU does: thousands of nonces at once"),
        intro: l!("Una tarjeta gráfica tiene cientos o miles de núcleos pequeños pensados para hacer la misma cuenta sobre muchos píxeles. En 2010 alguien les dio otra cuenta: cada núcleo prueba su propio nonce. Este es el programa que usó medio mundo.", "A graphics card has hundreds or thousands of small cores meant to do the same sum over many pixels. In 2010 somebody gave them another sum: each core tries its own nonce. This is the program half the world used."),
        source: l!("poclbm / Phoenix · phatk.cl (OpenCL, dominio público, 2011) · fragmentos", "poclbm / Phoenix · phatk.cl (OpenCL, public domain, 2011) · excerpts"),
        code: "#ifdef VECTORS\n    typedef uint2 u;\n#else\n    typedef uint u;\n#endif\n\n#ifdef BFI_INT\n    #define Ch(x, y, z) amd_bytealign(x, y, z)\n#else\n    #define Ch(x, y, z) bitselect(z, y, x)\n#endif\n\n__kernel void search(\n    const uint state0, const uint state1, /* ... */\n    const uint base,\n    /* ... */\n    __global uint * output)\n{\n    u W[124];\n    u Vals[8];\n    // ...\n    Vals[4] = (W[3] = base + get_global_id(0)) + PreVal4;\n    // ... the rounds of both hashes ...\n    if(Vals[7] == -H[7])\n    {\n        output[OUTPUT_SIZE] =\n            output[(W[3] >> 2) & OUTPUT_MASK] = W[3];\n    }\n}",
        notes: &[
            l!("get_global_id(0) es el número de este núcleo entre todos los que corren a la vez. Su nonce es base + ese número: nadie repite trabajo.", "get_global_id(0) is the number of this core among all those running at once. Its nonce is base + that number: nobody repeats work."),
            l!("Con VECTORS cada núcleo lleva dos nonces a la vez (uint2).", "With VECTORS each core carries two nonces at once (uint2)."),
            l!("BFI_INT: una instrucción de las Radeon que hace la función Ch en un solo paso. Aquel truco dio en torno a un 10-20 % más y explica por qué se minaba con AMD.", "BFI_INT: a Radeon instruction that does the Ch function in a single step. That trick gave around 10-20% more, and explains why AMD cards were used for mining."),
            l!("El programa recibe el estado ya calculado de la primera mitad de la cabecera, y al final solo compara una palabra: los candidatos los comprueba después la CPU.", "The program receives the state already computed for the first half of the header, and at the end compares a single word: candidates are then checked by the CPU."),
        ],
        lab: Lab::None, link: Some(("github.com/m0mchil/poclbm · phatk.cl", "https://github.com/m0mchil/poclbm/blob/master/phatk.cl")),
        qs: &[
            Q { q: l!("¿Cómo se reparten los nonces entre los núcleos de la GPU?", "How are nonces shared out among the GPU's cores?"),
                options: [l!("Cada uno elige uno al azar", "Each picks one at random"), l!("Cada uno prueba base + su propio número", "Each tries base + its own number"), l!("Todos prueban el mismo", "They all try the same one")], answer: 1,
                explain: l!("Así cubren un tramo seguido de nonces sin pisarse.", "That way they cover a run of nonces without overlapping.") },
            Q { q: l!("¿Por qué una GPU minaba cientos de veces más que una CPU?", "Why did a GPU mine hundreds of times more than a CPU?"),
                options: [l!("Tiene más memoria", "It has more memory"), l!("Tiene muchísimos núcleos sencillos haciendo lo mismo a la vez", "It has a great many simple cores doing the same thing at once"), l!("Va a más voltaje", "It runs at a higher voltage")], answer: 1,
                explain: l!("Minar es repetir una cuenta fija: justo para lo que se diseñó una GPU.", "Mining is repeating a fixed sum: exactly what a GPU was designed for.") },
        ],
    },
    Lesson {
        id: "overflow", era: "overflow",
        title: l!("El fallo de los 184.000 millones", "The 184 billion bug"),
        intro: l!("Los importes son enteros de 64 bits, en satoshis. En agosto de 2010 una transacción tenía dos salidas tan grandes que su suma se salió del rango, dio la vuelta y quedó negativa. Así es la comprobación hoy.", "Amounts are 64-bit integers, in satoshis. In August 2010 a transaction had two outputs so large that their sum left the range, wrapped around and came out negative. This is the check today."),
        source: l!("Bitcoin Core v30.0 · consensus/amount.h y tx_check.cpp (C++; «...» abrevia un argumento)", "Bitcoin Core v30.0 · consensus/amount.h and tx_check.cpp (C++; “...” shortens one argument)"),
        code: "static constexpr CAmount MAX_MONEY = 21000000 * COIN;\ninline bool MoneyRange(const CAmount& nValue) {\n    return (nValue >= 0 && nValue <= MAX_MONEY);\n}\n\n// Check for negative or overflow output values\n// (see CVE-2010-5139)\nCAmount nValueOut = 0;\nfor (const auto& txout : tx.vout)\n{\n    if (txout.nValue < 0)\n        return state.Invalid(..., \"bad-txns-vout-negative\");\n    if (txout.nValue > MAX_MONEY)\n        return state.Invalid(..., \"bad-txns-vout-toolarge\");\n    nValueOut += txout.nValue;\n    if (!MoneyRange(nValueOut))\n        return state.Invalid(...,\n            \"bad-txns-txouttotal-toolarge\");\n}",
        notes: &[
            l!("En 2010 solo se comprobaba que cada salida no fuera negativa. Faltaban el tope por salida y el de la suma.", "In 2010 only each output being non-negative was checked. The cap per output and the cap on the sum were missing."),
            l!("La suma negativa pasaba luego por «pequeña»: las entradas (0,5 BTC) eran mayores que −0,01 BTC.", "The negative sum then passed as “small”: the inputs (0.5 BTC) were greater than −0.01 BTC."),
            l!("Tres líneas. El arreglo de la versión 0.3.10 era eso, más convencer a todo el mundo de instalarlo.", "Three lines. The fix in version 0.3.10 was that, plus convincing everyone to install it."),
        ],
        lab: Lab::Overflow, link: Some(("github.com/bitcoin/bitcoin · tx_check.cpp (v30.0)", "https://github.com/bitcoin/bitcoin/blob/v30.0/src/consensus/tx_check.cpp")),
        qs: &[
            Q { q: l!("¿Por qué la suma de dos números positivos enormes salió negativa?", "Why did the sum of two huge positive numbers come out negative?"),
                options: [l!("Por un error de redondeo", "A rounding error"), l!("Porque no cabía en 64 bits y dio la vuelta", "It did not fit in 64 bits and wrapped around"), l!("Porque una salida era negativa", "One output was negative")], answer: 1,
                explain: l!("Un entero con signo de 64 bits llega hasta 9,2 trillones. Pasado ese límite, vuelve a empezar por el extremo negativo.", "A signed 64-bit integer goes up to 9.2 quintillion. Past that limit it starts again from the negative end.") },
            Q { q: l!("Con la comprobación de hoy, ¿en qué línea se rechaza aquella transacción?", "With today's check, on which line is that transaction rejected?"),
                options: [l!("En «vout-negative»", "At “vout-negative”"), l!("En «vout-toolarge»: cada salida ya supera los 21 millones", "At “vout-toolarge”: each output already exceeds 21 million"), l!("No se rechaza", "It is not rejected")], answer: 1,
                explain: l!("Ni llega a sumarse: la primera salida, sola, ya es mayor que todo el bitcoin que puede existir.", "It never gets as far as the sum: the first output alone is already larger than all the bitcoin that can exist.") },
        ],
    },
    Lesson {
        id: "opcodes", era: "overflow",
        title: l!("Las instrucciones que Satoshi apagó", "The instructions Satoshi switched off"),
        intro: l!("En agosto de 2010, el mismo mes del fallo del desbordamiento, Satoshi desactivó quince instrucciones de Script que podían tumbar nodos o inflar la memoria. Siguen apagadas, y la lista sigue en el código.", "In August 2010, the same month as the overflow bug, Satoshi disabled fifteen Script instructions that could crash nodes or blow up memory. They are still off, and the list is still in the code."),
        source: l!("Bitcoin Core v30.0 · src/script/interpreter.cpp (C++; líneas partidas para caber)", "Bitcoin Core v30.0 · src/script/interpreter.cpp (C++; lines re-wrapped to fit)"),
        code: "if (opcode == OP_CAT ||\n    opcode == OP_SUBSTR ||\n    opcode == OP_LEFT ||\n    opcode == OP_RIGHT ||\n    opcode == OP_INVERT ||\n    opcode == OP_AND ||\n    opcode == OP_OR ||\n    opcode == OP_XOR ||\n    opcode == OP_2MUL ||\n    opcode == OP_2DIV ||\n    opcode == OP_MUL ||\n    opcode == OP_DIV ||\n    opcode == OP_MOD ||\n    opcode == OP_LSHIFT ||\n    opcode == OP_RSHIFT)\n    // Disabled opcodes (CVE-2010-5137).\n    return set_error(serror, SCRIPT_ERR_DISABLED_OPCODE);",
        notes: &[
            l!("OP_LSHIFT podía colgar un nodo: es el fallo CVE-2010-5137 que cita el comentario.", "OP_LSHIFT could crash a node: that is the CVE-2010-5137 the comment cites."),
            l!("OP_CAT une dos datos. Repetido, duplica el tamaño cada vez: 2^n bytes con n instrucciones.", "OP_CAT joins two pieces of data. Repeated, it doubles the size each time: 2^n bytes with n instructions."),
            l!("Un script que contenga una de ellas es inválido aunque esa rama no llegue a ejecutarse.", "A script containing one of them is invalid even if that branch never runs."),
            l!("Reactivar OP_CAT se sigue debatiendo hoy (BIP 347).", "Re-enabling OP_CAT is still debated today (BIP 347)."),
        ],
        lab: Lab::None, link: Some(("github.com/bitcoin/bitcoin · interpreter.cpp (v30.0)", "https://github.com/bitcoin/bitcoin/blob/v30.0/src/script/interpreter.cpp")),
        qs: &[
            Q { q: l!("¿Por qué se desactivaron estas instrucciones?", "Why were these instructions disabled?"),
                options: [l!("Nadie las usaba", "Nobody used them"), l!("Permitían atacar a los nodos", "They allowed attacks on nodes"), l!("Eran lentas de minar", "They were slow to mine")], answer: 1,
                explain: l!("Ante la duda, en 2010 se optó por quitar superficie de ataque.", "When in doubt, in 2010 the choice was to remove attack surface.") },
            Q { q: l!("Un script lleva OP_MUL en una rama que nunca se ejecuta. ¿Es válido?", "A script has OP_MUL in a branch that never runs. Is it valid?"),
                options: [l!("Sí", "Yes"), l!("No", "No"), l!("Solo si el minero quiere", "Only if the miner wants")], answer: 1,
                explain: l!("La comprobación se hace al leer cada instrucción, se ejecute o no.", "The check is made when each instruction is read, whether it runs or not.") },
        ],
    },
    Lesson {
        id: "blocksize", era: "overflow",
        title: l!("Un megabyte", "One megabyte"),
        intro: l!("En 2010 Satoshi añadió un tope al tamaño del bloque: un millón de bytes. Entonces los bloques ocupaban unos cientos de bytes y nadie lo discutió; siete años después esa línea partió a la comunidad.", "In 2010 Satoshi added a cap on block size: one million bytes. Blocks were then a few hundred bytes and nobody argued; seven years later that line split the community."),
        source: l!("Bitcoin v0.3.19 · main.h y Bitcoin Core v30.0 · consensus.h (C++)", "Bitcoin v0.3.19 · main.h and Bitcoin Core v30.0 · consensus.h (C++)"),
        code: "// Bitcoin v0.3.19 (December 2010), main.h\nstatic const unsigned int MAX_BLOCK_SIZE = 1000000;\nstatic const unsigned int MAX_BLOCK_SIZE_GEN = MAX_BLOCK_SIZE/2;\nstatic const int MAX_BLOCK_SIGOPS = MAX_BLOCK_SIZE/50;\nstatic const int64 COIN = 100000000;\nstatic const int64 CENT = 1000000;\nstatic const int64 MAX_MONEY = 21000000 * COIN;\n\n// Bitcoin Core v30.0, consensus/consensus.h\n/** The maximum allowed weight for a block, see BIP 141\n *  (network rule) */\nstatic const unsigned int MAX_BLOCK_WEIGHT = 4000000;",
        notes: &[
            l!("MAX_BLOCK_SIZE_GEN: el propio programa generaba bloques de medio megabyte como mucho.", "MAX_BLOCK_SIZE_GEN: the program itself produced blocks of half a megabyte at most."),
            l!("MAX_MONEY, en la misma lista, es el arreglo del desbordamiento de agosto de 2010.", "MAX_MONEY, in the same list, is the fix for the overflow of August 2010."),
            l!("Desde 2017 el límite se mide en peso: 4.000.000 de unidades. Un bloque sin testigos sigue topando en 1 MB.", "Since 2017 the limit is measured in weight: 4,000,000 units. A block with no witnesses still tops out at 1 MB."),
        ],
        lab: Lab::None, link: Some(("github.com/bitcoin/bitcoin · v0.3.19 main.h", "https://github.com/bitcoin/bitcoin/blob/v0.3.19/main.h")),
        qs: &[
            Q { q: l!("¿Cuánto ocupaba un bloque típico cuando se puso el tope de 1 MB?", "How big was a typical block when the 1 MB cap was set?"),
                options: [l!("Casi 1 MB", "Almost 1 MB"), l!("Unos cientos de bytes", "A few hundred bytes"), l!("10 MB", "10 MB")], answer: 1,
                explain: l!("El tope era una protección contra bloques gigantes de relleno, no un límite que se notara.", "The cap was protection against giant padding blocks, not a limit anyone felt.") },
            Q { q: l!("¿Cómo se limita hoy el tamaño de un bloque?", "How is block size limited today?"),
                options: [l!("No tiene límite", "It has no limit"), l!("Por peso: 4 millones de unidades", "By weight: 4 million units"), l!("Por número de transacciones", "By number of transactions")], answer: 1,
                explain: l!("El peso cuenta por cuatro los datos normales y por uno los testigos.", "Weight counts ordinary data four times and witnesses once.") },
        ],
    },
    Lesson {
        id: "whopool", era: "pools",
        title: l!("¿Quién minó este bloque?", "Who mined this block?"),
        intro: l!("Un bloque no dice quién lo encontró. Lo que se ve en un explorador como mempool.space es una deducción a partir de dos pistas que el pool deja porque quiere: un texto en el campo libre de la recompensa, y la dirección a la que cobra. El explorador las compara con una lista pública de pools conocidos.", "A block does not say who found it. What an explorer like mempool.space shows is deduced from two clues the pool leaves because it wants to: a text in the reward's free field, and the address it is paid to. The explorer compares them with a public list of known pools."),
        source: l!("Python 3 · lo que hace mempool.space, simplificado (el pool del ejemplo es inventado)", "Python 3 · what mempool.space does, simplified (the example pool is made up)"),
        code: "# pools-v2.json: one entry per known pool\nPOOLS = [\n  {\"name\": \"Example Pool\",\n   \"addresses\": [\"bc1q...its payout address\"],\n   \"tags\": [\"/ExamplePool/\"]},\n]\n\ndef who_mined(coinbase_script, payout_address):\n    text = coinbase_script.decode(errors=\"ignore\")\n    for pool in POOLS:              # 1. the address it pays\n        if payout_address in pool[\"addresses\"]:\n            return pool[\"name\"]\n    for pool in POOLS:              # 2. its tag, as a pattern\n        if any(re.search(tag, text, re.I)\n               for tag in pool[\"tags\"]):\n            return pool[\"name\"]\n    return \"Unknown\"",
        notes: &[
            l!("Si un pool no firma y cobra en una dirección nueva, el bloque sale como «Unknown». Nadie está obligado a identificarse.", "If a pool does not sign and is paid to a fresh address, the block shows as “Unknown”. Nobody is obliged to identify themselves."),
            l!("Por eso antes de los pools todos los bloques son «de alguien»: un minero solitario no tenía motivo para firmar.", "That is why before pools every block is “somebody's”: a lone miner had no reason to sign."),
            l!("La lista real es un archivo público, pools-v2.json: para cada pool, sus direcciones de cobro y sus etiquetas. Primero se mira la dirección; si no coincide, se busca la etiqueta en el texto de la recompensa.", "The real list is a public file, pools-v2.json: for each pool, its payout addresses and its tags. The address is checked first; if it does not match, the tag is looked for in the reward's text."),
        ],
        lab: Lab::None, link: Some(("github.com/mempool/mining-pools", "https://github.com/mempool/mining-pools")),
        qs: &[
            Q { q: l!("Un explorador dice que un bloque es de «F2Pool». ¿Cómo lo sabe?", "An explorer says a block is “F2Pool's”. How does it know?"),
                options: [l!("Lo dice el protocolo de Bitcoin", "The Bitcoin protocol says so"), l!("Por el texto y la dirección que el propio pool puso en la recompensa", "From the text and address the pool itself put in the reward"), l!("Por la dirección IP del minero", "From the miner's IP address")], answer: 1,
                explain: l!("Es información voluntaria. Un pool podría firmar con otro nombre, o no firmar.", "It is voluntary information. A pool could sign with another name, or not sign at all.") },
            Q { q: l!("¿Qué pasa si un minero no deja ninguna pista?", "What happens if a miner leaves no clue?"),
                options: [l!("El bloque se rechaza", "The block is rejected"), l!("El bloque vale igual; el explorador pone «desconocido»", "The block is just as valid; the explorer says “unknown”"), l!("Pierde la recompensa", "He loses the reward")], answer: 1,
                explain: l!("Para la red, un bloque válido es un bloque válido, lo mine quien lo mine.", "For the network a valid block is a valid block, whoever mines it.") },
        ],
    },
    Lesson {
        id: "shares", era: "pools",
        title: l!("Participaciones: cómo cuenta el pool tu trabajo", "Shares: how the pool counts your work"),
        intro: l!("El pool te pide lo mismo que la red, pero con un objetivo mucho más fácil. Cada hash que lo cumple es una «participación»: prueba que estabas trabajando. De vez en cuando, una de ellas cumple también el objetivo de la red, y eso es un bloque.", "The pool asks of you what the network does, but with a far easier target. Each hash that meets it is a “share”: proof that you were working. Now and then one of them also meets the network's target, and that is a block."),
        source: l!("Python 3 · se puede ejecutar tal cual", "Python 3 · runs as it is"),
        code: "def classify(hash_value, share_target, block_target):\n    if hash_value <= block_target:\n        return \"block\"      # everyone gets paid\n    if hash_value <= share_target:\n        return \"share\"      # counted as your work\n    return \"nothing\"\n\ndef shares_per_block(block_difficulty, share_difficulty):\n    return block_difficulty / share_difficulty",
        notes: &[
            l!("Una participación no vale nada por sí misma: es un recibo. El pool reparte la recompensa según los recibos de cada uno.", "A share is worth nothing by itself: it is a receipt. The pool splits the reward by each member's receipts."),
            l!("No se puede hacer trampa enviando solo las participaciones y guardándose el bloque: el bloque paga al pool, no a ti, porque esa dirección ya va dentro de lo que estás minando.", "You cannot cheat by sending only shares and keeping the block: the block pays the pool, not you, because that address is already inside what you are hashing."),
        ],
        lab: Lab::Shares, link: None,
        qs: &[
            Q { q: l!("¿Por qué el pool usa un objetivo más fácil que el de la red?", "Why does the pool use an easier target than the network's?"),
                options: [l!("Para encontrar más bloques", "To find more blocks"), l!("Para poder medir a menudo el trabajo de cada minero", "To be able to measure each miner's work often"), l!("Para gastar menos electricidad", "To use less electricity")], answer: 1,
                explain: l!("Los bloques salen igual de despacio. Las participaciones solo sirven para llevar la cuenta.", "Blocks come just as slowly. Shares are only for keeping count.") },
            Q { q: l!("¿Puede un minero quedarse un bloque que encuentra para el pool?", "Can a miner keep a block it finds for the pool?"),
                options: [l!("Sí, si no envía la participación", "Yes, by not sending the share"), l!("No: la recompensa ya va a la dirección del pool", "No: the reward already goes to the pool's address"), l!("Sí, cambiando la dirección después", "Yes, by changing the address afterwards")], answer: 1,
                explain: l!("Cambiar la dirección cambiaría el hash, y el bloque dejaría de valer.", "Changing the address would change the hash, and the block would stop being valid.") },
        ],
    },
    Lesson {
        id: "alert", era: "handover",
        title: l!("La clave de alerta", "The alert key"),
        intro: l!("Tras el fallo de agosto de 2010, Satoshi añadió un sistema de avisos: un mensaje firmado con una clave concreta aparecía en todos los nodos. Es lo más parecido a un mando central que tuvo Bitcoin. Esta es la comprobación en la última versión que publicó él.", "After the bug of August 2010, Satoshi added a warning system: a message signed with one particular key appeared on every node. It is the closest thing to a central control Bitcoin ever had. This is the check in the last release he published."),
        source: l!("Bitcoin v0.3.19 (dic. 2010) · main.h (C++; clave abreviada y líneas largas partidas)", "Bitcoin v0.3.19 (Dec 2010) · main.h (C++; key shortened and long lines split)"),
        code: "// Bitcoin v0.3.19 (2010), main.h: class CAlert\nbool CheckSignature()\n{\n    CKey key;\n    if (!key.SetPubKey(ParseHex(\"04fc9702847840aaf1...\")))\n        return error(\"CAlert::CheckSignature() : \"\n                     \"SetPubKey failed\");\n    if (!key.Verify(Hash(vchMsg.begin(), vchMsg.end()),\n                    vchSig))\n        return error(\"CAlert::CheckSignature() : \"\n                     \"verify signature failed\");\n\n    // Now unserialize the data\n    CDataStream sMsg(vchMsg);\n    sMsg >> *(CUnsignedAlert*)this;\n    return true;\n}",
        notes: &[
            l!("La clave pública va escrita dentro del programa: solo quien tenga la privada puede firmar un aviso que los nodos acepten.", "The public key is written into the program: only whoever has the private one can sign a warning the nodes accept."),
            l!("La tuvieron Satoshi, Gavin Andresen y theymos, según la wiki de Bitcoin. Satoshi nunca llegó a usar el sistema.", "Satoshi, Gavin Andresen and theymos held it, according to the Bitcoin wiki. Satoshi never actually used the system."),
            l!("Un aviso mostraba un texto y poco más. No podía mover monedas ni cambiar una regla: eso lo comprueba cada nodo por su cuenta.", "A warning showed a text and little else. It could not move coins or change a rule: every node checks that by itself."),
            l!("Aun así era un punto único de fallo. Se retiró en 2016, el último aviso se emitió en enero de 2017 y el código desapareció del programa.", "Even so it was a single point of failure. It was retired in 2016, the final alert went out in January 2017, and the code left the program."),
        ],
        lab: Lab::Who, link: Some(("bitcoin.org · Alert system retirement", "https://bitcoin.org/en/alert/2016-11-01-alert-retirement")),
        qs: &[
            Q { q: l!("¿Qué podía hacer quien tenía la clave de alerta?", "What could the holder of the alert key do?"),
                options: [l!("Mostrar un aviso en todos los nodos", "Show a warning on every node"), l!("Congelar monedas", "Freeze coins"), l!("Cambiar la recompensa del bloque", "Change the block reward")], answer: 0,
                explain: l!("Firmaba un mensaje y los nodos lo mostraban. Las monedas y las reglas no dependían de esa clave.", "They signed a message and nodes displayed it. Coins and rules did not depend on that key.") },
            Q { q: l!("¿Por qué acabó retirándose el sistema?", "Why was the system eventually retired?"),
                options: [l!("Porque Satoshi se llevó la clave", "Because Satoshi took the key away"), l!("Porque una sola clave para todos es un punto único de fallo", "Because one key for everyone is a single point of failure"), l!("Porque los avisos gastaban demasiado", "Because warnings cost too much")], answer: 1,
                explain: l!("Si esa clave se perdía o se robaba, alguien podía asustar o confundir a toda la red. Un sistema sin jefe no debería tener un botón así.", "If that key were lost or stolen, someone could scare or confuse the whole network. A system with no boss should not have a button like that.") },
        ],
    },
    Lesson {
        id: "majority", era: "handover",
        title: l!("Lo que no compra la mitad del hash", "What half the hash rate cannot buy"),
        intro: l!("En 2011 un pool, Deepbit, creció hasta tener en su punto más alto más de la mitad del hash rate. Con mayoría, un minero acaba teniendo siempre la cadena más larga. Pero «más larga» no es «válida»: cada nodo comprueba cada bloque, venga de quien venga. Esta es una de esas comprobaciones.", "In 2011 one pool, Deepbit, grew until at its peak it held more than half of the hash rate. With a majority, a miner always ends up with the longest chain. But “longest” is not “valid”: every node checks every block, whoever it comes from. This is one of those checks."),
        source: l!("Bitcoin Core v30.0 · validation.cpp, ConnectBlock (C++; líneas largas partidas, «...» abrevia los argumentos)", "Bitcoin Core v30.0 · validation.cpp, ConnectBlock (C++; long lines split, “...” shortens the arguments)"),
        code: "// Bitcoin Core v30.0, validation.cpp (ConnectBlock)\nCAmount blockReward = nFees +\n    GetBlockSubsidy(pindex->nHeight, params.GetConsensus());\nif (block.vtx[0]->GetValueOut() > blockReward &&\n    state.IsValid()) {\n    state.Invalid(BlockValidationResult::BLOCK_CONSENSUS,\n        \"bad-cb-amount\",\n        strprintf(\"coinbase pays too much \"\n                  \"(actual=%d vs limit=%d)\", ...));\n}",
        notes: &[
            l!("Si el minero se paga más que el subsidio y las comisiones, el bloque es inválido. No importa cuánto hash rate haya detrás.", "If the miner pays itself more than the subsidy and the fees, the block is invalid. It does not matter how much hash rate is behind it."),
            l!("Lo que sí da la mayoría: decidir qué transacciones entran y, minando en secreto una cadena más larga, deshacer pagos propios.", "What a majority does give: deciding which transactions get in and, by secretly mining a longer chain, undoing payments of its own."),
            l!("Lo que no da: gastar monedas sin la firma de su dueño, crear monedas de más o cambiar las reglas.", "What it does not give: spending coins without their owner's signature, creating extra coins or changing the rules."),
            l!("El hash rate de un pool no es suyo: es de los mineros que apuntan a él, y pueden irse cambiando una línea de configuración.", "A pool's hash rate is not its own: it belongs to the miners pointing at it, and they can leave by changing one line of configuration."),
            l!("Según la wiki de Bitcoin, un ataque de mayoría nunca se ha ejecutado con éxito en la red.", "According to the Bitcoin wiki, a majority attack has never been successfully executed on the network."),
        ],
        lab: Lab::Majority, link: Some(("Bitcoin Wiki · Majority attack", "https://en.bitcoin.it/wiki/Majority_attack")),
        qs: &[
            Q { q: l!("Un pool con el 60 % del hash mina un bloque que se paga 100 BTC de más. ¿Qué pasa?", "A pool with 60% of the hash rate mines a block that pays itself 100 BTC too much. What happens?"),
                options: [l!("Gana: tiene la cadena más larga", "It wins: it has the longest chain"), l!("Todos los nodos rechazan el bloque", "Every node rejects the block"), l!("Depende de las confirmaciones", "It depends on the confirmations")], answer: 1,
                explain: l!("«bad-cb-amount»: el bloque no cumple las reglas, así que para los nodos ni siquiera existe. El pool ha tirado su electricidad.", "“bad-cb-amount”: the block breaks the rules, so for the nodes it does not even exist. The pool has thrown its electricity away.") },
            Q { q: l!("¿Cuál es la defensa de los mineros frente a un pool demasiado grande?", "What is the miners' defence against a pool that is too big?"),
                options: [l!("Una ley que lo prohíbe", "A law that forbids it"), l!("Irse: el hash rate es de ellos, no del pool", "Leaving: the hash rate is theirs, not the pool's"), l!("Pedirle permiso a quien mantiene el código", "Asking permission from whoever maintains the code")], answer: 1,
                explain: l!("Un pool solo coordina máquinas ajenas. Si sus mineros se van a otro, o a minar por su cuenta, la mayoría desaparece.", "A pool only coordinates other people's machines. If its miners move to another one, or mine on their own, the majority vanishes.") },
        ],
    },
    Lesson {
        id: "p2sh", era: "fpga",
        title: l!("Pagar a un programa: P2SH", "Paying to a program: P2SH"),
        intro: l!("Desde abril de 2012 se puede pagar al hash de un programa en vez de al programa: el que cobra enseña el programa al gastar. Así nacieron las direcciones que empiezan por 3 y las firmas múltiples cómodas. Un nodo las reconoce por su forma exacta.", "Since April 2012 one can pay to the hash of a program instead of the program: the payee shows the program when spending. That gave addresses starting with 3 and convenient multisignatures. A node recognises them by their exact shape."),
        source: l!("Bitcoin Core v30.0 · src/script/script.cpp (C++; líneas partidas para caber)", "Bitcoin Core v30.0 · src/script/script.cpp (C++; lines re-wrapped to fit)"),
        code: "bool CScript::IsPayToScriptHash() const\n{\n    // Extra-fast test for pay-to-script-hash CScripts:\n    return (this->size() == 23 &&\n            (*this)[0] == OP_HASH160 &&\n            (*this)[1] == 0x14 &&\n            (*this)[22] == OP_EQUAL);\n}",
        notes: &[
            l!("23 bytes justos: OP_HASH160, el tamaño 0x14 (20), los 20 bytes del hash y OP_EQUAL.", "Exactly 23 bytes: OP_HASH160, the size 0x14 (20), the 20 bytes of the hash and OP_EQUAL."),
            l!("Fue un soft fork (BIP 16): los nodos viejos solo veían «el hash coincide» y lo daban por bueno.", "It was a soft fork (BIP 16): old nodes only saw “the hash matches” and took it as good."),
            l!("El coste del programa largo lo paga quien gasta, no quien envía.", "The cost of the long program is paid by the spender, not the sender."),
        ],
        lab: Lab::None, link: Some(("BIP 16", "https://github.com/bitcoin/bips/blob/master/bip-0016.mediawiki")),
        qs: &[
            Q { q: l!("¿Qué contiene la salida de un pago P2SH?", "What does the output of a P2SH payment contain?"),
                options: [l!("El programa completo", "The whole program"), l!("Solo el hash de 20 bytes del programa", "Only the 20-byte hash of the program"), l!("Dos claves públicas", "Two public keys")], answer: 1,
                explain: l!("El programa aparece en la cadena solo cuando se gasta.", "The program shows up on the chain only when it is spent.") },
            Q { q: l!("¿Cómo distingue un nodo una salida P2SH?", "How does a node tell a P2SH output apart?"),
                options: [l!("Por un campo «tipo»", "By a “type” field"), l!("Porque el script tiene exactamente esa forma de 23 bytes", "Because the script has exactly that 23-byte shape"), l!("Por la dirección", "By the address")], answer: 1,
                explain: l!("No hay campo de tipo en una salida: solo el script, y se mira su forma.", "There is no type field in an output: only the script, and its shape is looked at.") },
        ],
    },
    Lesson {
        id: "fpgacode", era: "fpga",
        title: l!("Lo que hace una FPGA: el hash hecho circuito", "What an FPGA does: the hash as a circuit"),
        intro: l!("Una FPGA no ejecuta instrucciones: es un chip cuyo cableado se describe en un lenguaje como Verilog. Aquí cada ronda de SHA-256 es un bloque de puertas, y se ponen 64 seguidos: en cada tic de reloj entra un intento por un extremo y sale un hash por el otro.", "An FPGA does not run instructions: it is a chip whose wiring is described in a language like Verilog. Here every round of SHA-256 is a block of gates, and 64 are put in a row: at each clock tick one try goes in at one end and a hash comes out at the other."),
        source: l!("Open-Source FPGA Bitcoin Miner · sha256_transform.v (Verilog, 2011) · fragmentos", "Open-Source FPGA Bitcoin Miner · sha256_transform.v (Verilog, 2011) · excerpts"),
        code: "// Perform a SHA-256 transformation on the given 512-bit data,\n// and 256-bit initial state,\n// Outputs one 256-bit hash every LOOP cycle(s).\n//\n// The LOOP parameter determines both the size and speed of\n// this module. A value of 1 implies a fully unrolled SHA-256\n// calculation spanning 64 round modules and calculating a full\n// SHA-256 hash every clock cycle.\n\n// one round (module sha256_digester):\n    wire [31:0] t1 = rx_state[`IDX(7)] + e1_w + ch_w\n                     + rx_w[31:0] + k;\n    wire [31:0] t2 = e0_w + maj_w;\n\n    always @ (posedge clk)\n    begin\n        // ...\n        tx_state[`IDX(7)] <= rx_state[`IDX(6)];\n        tx_state[`IDX(6)] <= rx_state[`IDX(5)];\n        tx_state[`IDX(5)] <= rx_state[`IDX(4)];\n        tx_state[`IDX(4)] <= rx_state[`IDX(3)] + t1;\n        tx_state[`IDX(3)] <= rx_state[`IDX(2)];\n        tx_state[`IDX(2)] <= rx_state[`IDX(1)];\n        tx_state[`IDX(1)] <= rx_state[`IDX(0)];\n        tx_state[`IDX(0)] <= t1 + t2;\n    end",
        notes: &[
            l!("«wire» es un cable: t1 y t2 no se calculan «después» de nada, existen a la vez, como sumadores soldados.", "“wire” is a wire: t1 and t2 are not computed “after” anything, they exist at once, like soldered adders."),
            l!("«always @ (posedge clk)»: en cada flanco del reloj, los ocho registros pasan su valor al siguiente. Es la misma ronda que en la entrada de la CPU.", "“always @ (posedge clk)”: on every clock edge the eight registers hand their value to the next. It is the same round as in the CPU entry."),
            l!("LOOP = 1 son 64 rondas en fila («desenrollado»): hay 64 intentos distintos en la tubería a la vez.", "LOOP = 1 is 64 rounds in a row (“unrolled”): 64 different tries are in the pipeline at once."),
            l!("Una placa FPGA de 2011 daba en torno a la mitad de hashes que una buena GPU, con menos de una décima parte de la luz. Por eso esta era va de vatios.", "A 2011 FPGA board gave around half the hashes of a good GPU on less than a tenth of the power. That is why this era is about watts."),
        ],
        lab: Lab::None, link: Some(("github.com/progranism/Open-Source-FPGA-Bitcoin-Miner", "https://github.com/progranism/Open-Source-FPGA-Bitcoin-Miner")),
        qs: &[
            Q { q: l!("¿Qué significa «desenrollar» las 64 rondas?", "What does “unrolling” the 64 rounds mean?"),
                options: [l!("Hacerlas más despacio", "Doing them more slowly"), l!("Poner 64 circuitos en fila en vez de reutilizar uno 64 veces", "Putting 64 circuits in a row instead of reusing one 64 times"), l!("Quitar rondas", "Removing rounds")], answer: 1,
                explain: l!("Ocupa 64 veces más chip, pero sale un hash en cada tic de reloj.", "It takes 64 times more chip, but a hash comes out at every clock tick.") },
            Q { q: l!("¿Cuál era la ventaja de una FPGA frente a una GPU?", "What was the advantage of an FPGA over a GPU?"),
                options: [l!("Más hashes por segundo", "More hashes per second"), l!("Muchos menos vatios por hash", "Far fewer watts per hash"), l!("Era más barata", "It was cheaper")], answer: 1,
                explain: l!("Un circuito hecho a medida no gasta en nada que no sea el hash.", "A circuit made to measure spends on nothing but the hash.") },
        ],
    },
    Lesson {
        id: "subsidy", era: "halving1",
        title: l!("El halving en siete líneas", "The halving in seven lines"),
        intro: l!("Toda la política monetaria de Bitcoin está en esta función: 50 bitcoin, desplazados un bit a la derecha por cada 210.000 bloques.", "Bitcoin's whole monetary policy is in this function: 50 bitcoin, shifted one bit to the right for every 210,000 blocks."),
        source: l!("Bitcoin Core v30.0 · src/validation.cpp (C++; líneas partidas para caber)", "Bitcoin Core v30.0 · src/validation.cpp (C++; lines re-wrapped to fit)"),
        code: "CAmount GetBlockSubsidy(int nHeight,\n    const Consensus::Params& consensusParams)\n{\n    int halvings =\n        nHeight / consensusParams.nSubsidyHalvingInterval;\n    // Force block reward to zero when right shift is undefined.\n    if (halvings >= 64)\n        return 0;\n\n    CAmount nSubsidy = 50 * COIN;\n    // Subsidy is cut in half every 210,000 blocks which will\n    // occur approximately every 4 years.\n    nSubsidy >>= halvings;\n    return nSubsidy;\n}",
        notes: &[
            l!("«>>=» desplaza los bits: dividir entre dos, sin decimales. Por eso algún día sale cero.", "“>>=” shifts the bits: dividing by two, with no decimals. That is why one day it gives zero."),
            l!("COIN son 100.000.000 satoshis. Todo se cuenta en enteros.", "COIN is 100,000,000 satoshis. Everything is counted in integers."),
            l!("No depende de la fecha ni del precio: solo de la altura del bloque.", "It does not depend on the date or the price: only on the block height."),
        ],
        lab: Lab::Subsidy, link: Some(("github.com/bitcoin/bitcoin · validation.cpp (v30.0)", "https://github.com/bitcoin/bitcoin/blob/v30.0/src/validation.cpp")),
        qs: &[
            Q { q: l!("¿De qué depende la recompensa de un bloque?", "What does a block's reward depend on?"),
                options: [l!("De la fecha", "On the date"), l!("De su altura", "On its height"), l!("De cuántos mineros hay", "On how many miners there are")], answer: 1,
                explain: l!("Si los bloques salieran más rápido, los halvings llegarían antes. Por eso existe el reajuste de dificultad.", "If blocks came faster, halvings would come sooner. That is why the difficulty retarget exists.") },
            Q { q: l!("¿Cuándo llega el subsidio a cero?", "When does the subsidy reach zero?"),
                options: [l!("Nunca: siempre queda la mitad", "Never: half always remains"), l!("Tras 33 halvings: un satoshi partido entre dos es cero", "After 33 halvings: one satoshi halved is zero"), l!("En el halving número 21", "At the 21st halving")], answer: 1,
                explain: l!("Con enteros no hay medio satoshi. Ocurre hacia el año 2140.", "With integers there is no half satoshi. It happens around the year 2140.") },
        ],
    },
    Lesson {
        id: "supply", era: "halving1",
        title: l!("De dónde salen los 21 millones", "Where the 21 million come from"),
        intro: l!("Nadie escribió «21.000.000» como límite de emisión: es lo que suma el calendario de halvings. Y no llega del todo.", "Nobody wrote “21,000,000” as the issuance limit: it is what the halving schedule adds up to. And it does not quite get there."),
        source: l!("Python 3 · se puede ejecutar tal cual", "Python 3 · runs as it is"),
        code: "COIN = 100_000_000\n\nsubsidy, total = 50 * COIN, 0\nwhile subsidy > 0:\n    total += 210_000 * subsidy\n    subsidy >>= 1\n\nprint(total / COIN)\n# 20999999.9769",
        notes: &[
            l!("50 + 25 + 12,5 + … se acerca a 100, y 100 × 210.000 son 21 millones. Los decimales que se pierden al partir satoshis dejan el total un poco por debajo.", "50 + 25 + 12.5 + … approaches 100, and 100 × 210,000 is 21 million. The decimals lost when halving satoshis leave the total slightly below."),
            l!("Tras el primer halving ya se había emitido la mitad; tras el cuarto, más del 93 %.", "After the first halving half had already been issued; after the fourth, more than 93%."),
        ],
        lab: Lab::Supply, link: None,
        qs: &[
            Q { q: l!("¿Dónde está escrito el límite de 21 millones en la emisión?", "Where is the 21 million limit written in the issuance?"),
                options: [l!("En una constante que corta la emisión", "In a constant that stops issuance"), l!("En ningún sitio: es la suma de los halvings", "Nowhere: it is the sum of the halvings"), l!("En el bloque génesis", "In the genesis block")], answer: 1,
                explain: l!("MAX_MONEY existe, pero es un control de cordura para importes, no lo que limita la emisión.", "MAX_MONEY exists, but it is a sanity check on amounts, not what limits issuance.") },
            Q { q: l!("¿Cuánto bitcoin se emitió en los primeros 210.000 bloques?", "How much bitcoin was issued in the first 210,000 blocks?"),
                options: [l!("5,25 millones", "5.25 million"), l!("10,5 millones", "10.5 million"), l!("21 millones", "21 million")], answer: 1,
                explain: l!("210.000 × 50. La mitad del total, en los cuatro primeros años.", "210,000 × 50. Half of the total, in the first four years.") },
        ],
    },
    Lesson {
        id: "hd", era: "halving1",
        title: l!("Una semilla, todas las claves", "One seed, every key"),
        intro: l!("Las primeras carteras guardaban claves sueltas elegidas al azar y había que hacer copia cada poco. BIP 32 (2012) las deriva todas de una sola semilla: con ella se rehace la cartera entera. Este es su primer paso, con el vector de prueba oficial.", "The first wallets kept separate keys picked at random and needed backing up every so often. BIP 32 (2012) derives them all from a single seed: with it the whole wallet is rebuilt. This is its first step, with the official test vector."),
        source: l!("Python 3 · vector de prueba 1 de BIP 32", "Python 3 · BIP 32 test vector 1"),
        code: "import hmac, hashlib\n\n# test vector 1 of BIP 32\nseed = bytes.fromhex(\"000102030405060708090a0b0c0d0e0f\")\nI = hmac.new(b\"Bitcoin seed\", seed, hashlib.sha512).digest()\nmaster_key, chain_code = I[:32], I[32:]\nprint(master_key.hex())    # e8f32e72...c8436b35\nprint(chain_code.hex())    # 873dff81...ed37d508",
        notes: &[
            l!("HMAC-SHA512 da 64 bytes: la mitad es la clave maestra y la otra mitad el «código de cadena».", "HMAC-SHA512 gives 64 bytes: half is the master key and the other half the “chain code”."),
            l!("Cada clave hija sale de repetir el paso con la clave madre, su código de cadena y un número.", "Each child key comes from repeating the step with the parent key, its chain code and a number."),
            l!("Las 12 o 24 palabras de una cartera (BIP 39) son una forma de escribir esa semilla.", "The 12 or 24 words of a wallet (BIP 39) are a way of writing that seed down."),
        ],
        lab: Lab::None, link: Some(("BIP 32", "https://github.com/bitcoin/bips/blob/master/bip-0032.mediawiki")),
        qs: &[
            Q { q: l!("¿Qué hace falta para recuperar todas las claves de una cartera jerárquica?", "What is needed to recover every key of a hierarchical wallet?"),
                options: [l!("Una copia de cada clave", "A copy of each key"), l!("Solo la semilla", "Only the seed"), l!("El historial de transacciones", "The transaction history")], answer: 1,
                explain: l!("Todas se vuelven a calcular, en el mismo orden, a partir de ella.", "They are all computed again, in the same order, from it.") },
            Q { q: l!("¿Qué produce HMAC-SHA512 en el primer paso?", "What does HMAC-SHA512 produce in the first step?"),
                options: [l!("Una dirección", "An address"), l!("La clave maestra y el código de cadena", "The master key and the chain code"), l!("Las 24 palabras", "The 24 words")], answer: 1,
                explain: l!("32 bytes para cada cosa.", "32 bytes for each.") },
        ],
    },
    Lesson {
        id: "bip34", era: "fork2013",
        title: l!("La altura, dentro del bloque", "The height, inside the block"),
        intro: l!("Desde marzo de 2013 (bloque 227.931) la transacción de recompensa tiene que empezar por la altura del bloque. Antes, dos recompensas podían ser idénticas byte a byte y tener el mismo identificador; ocurrió dos veces en 2010.", "Since March 2013 (block 227,931) the reward transaction must start with the block's height. Before that, two rewards could be identical byte for byte and share an identifier; it happened twice in 2010."),
        source: l!("Bitcoin Core v30.0 · src/validation.cpp (C++; líneas partidas para caber)", "Bitcoin Core v30.0 · src/validation.cpp (C++; lines re-wrapped to fit)"),
        code: "// Enforce rule that the coinbase starts with serialized\n// block height\nif (DeploymentActiveAfter(pindexPrev, chainman,\n        Consensus::DEPLOYMENT_HEIGHTINCB))\n{\n    CScript expect = CScript() << nHeight;\n    if (block.vtx[0]->vin[0].scriptSig.size() < expect.size() ||\n        !std::equal(expect.begin(), expect.end(),\n                    block.vtx[0]->vin[0].scriptSig.begin())) {\n        return state.Invalid(\n            BlockValidationResult::BLOCK_CONSENSUS,\n            \"bad-cb-height\",\n            \"block height mismatch in coinbase\");\n    }\n}",
        notes: &[
            l!("«CScript() << nHeight» escribe el número como dato: para 227.931 son los bytes 03 5b 7a 03.", "“CScript() << nHeight” writes the number as data: for 227,931 these are the bytes 03 5b 7a 03."),
            l!("El resto del campo sigue libre: ahí firman las pools y ahí va el extranonce.", "The rest of the field stays free: that is where pools sign and where the extranonce goes."),
            l!("Fue el primer cambio activado contando bloques de mineros: versión 2 en 950 de los últimos 1.000.", "It was the first change activated by counting miners' blocks: version 2 in 950 of the last 1,000."),
        ],
        lab: Lab::None, link: Some(("BIP 34", "https://github.com/bitcoin/bips/blob/master/bip-0034.mediawiki")),
        qs: &[
            Q { q: l!("¿Qué problema arregla poner la altura en la coinbase?", "What problem does putting the height in the coinbase fix?"),
                options: [l!("Los bloques huérfanos", "Orphaned blocks"), l!("Que dos recompensas tengan el mismo identificador", "Two rewards having the same identifier"), l!("Las comisiones altas", "High fees")], answer: 1,
                explain: l!("Con alturas distintas, dos coinbases ya no pueden ser iguales.", "With different heights, two coinbases can no longer be equal.") },
            Q { q: l!("¿Dónde tiene que aparecer la altura?", "Where must the height appear?"),
                options: [l!("En la cabecera", "In the header"), l!("Al principio del script de la coinbase", "At the start of the coinbase script"), l!("En la última salida", "In the last output")], answer: 1,
                explain: l!("El código compara el principio de scriptSig con la altura esperada.", "The code compares the start of scriptSig with the expected height.") },
        ],
    },
    Lesson {
        id: "asiccode", era: "asic",
        title: l!("Lo que hace un ASIC: julios por terahash", "What an ASIC does: joules per terahash"),
        intro: l!("Un ASIC es el circuito de la FPGA grabado en silicio para siempre: sin nada reprogramable, con los transistores justos y tan pequeños como permita la fábrica. Desde 2013 la carrera ya no es de ideas, sino de eficiencia: cuánta energía cuesta cada hash.", "An ASIC is the FPGA's circuit etched into silicon for good: nothing reprogrammable, just the transistors needed, as small as the foundry allows. Since 2013 the race is no longer about ideas but about efficiency: how much energy each hash costs."),
        source: l!("Python 3 · potencia y consumo de fábrica de máquinas reales", "Python 3 · factory hash rate and power draw of real machines"),
        code: "machines = [                    # hashes per second, watts\n    (\"2009 desktop CPU\",       2e6,     90),\n    (\"2010 Radeon HD 5870\",    4e8,    200),\n    (\"2012 BFL Single (FPGA)\", 8.32e8,  80),\n    (\"2013 Avalon 1\",          6.6e10, 620),\n    (\"2016 Antminer S9\",       1.4e13, 1372),\n    (\"2020 Antminer S19 Pro\",  1.1e14, 3250),\n    (\"2023 Antminer S21\",      2e14,   3500),\n    (\"2024 Antminer S21 XP\",   2.7e14, 3645),\n    (\"2026 Antminer S23\",      3.18e14, 3498),\n    (\"2026 Antminer S23 Hyd\",  5.8e14, 5510),\n]\nfor name, rate, watts in machines:\n    joules_per_th = watts / rate * 1e12\n    print(f\"{name:24} {joules_per_th:>14,.1f} J/TH\")\n# 2009 desktop CPU         45,000,000.0 J/TH\n# 2010 Radeon HD 5870         500,000.0 J/TH\n# 2012 BFL Single (FPGA)       96,153.8 J/TH\n# 2013 Avalon 1                 9,393.9 J/TH\n# 2016 Antminer S9                 98.0 J/TH\n# 2020 Antminer S19 Pro            29.5 J/TH\n# 2023 Antminer S21                17.5 J/TH\n# 2024 Antminer S21 XP             13.5 J/TH\n# 2026 Antminer S23                11.0 J/TH\n# 2026 Antminer S23 Hyd             9.5 J/TH",
        notes: &[
            l!("De la CPU de 2009 al mejor ASIC de 2026 el coste de un hash baja unos 4,7 millones de veces.", "From the 2009 CPU to the best ASIC of 2026 the cost of a hash falls about 4.7 million times."),
            l!("El S23 Hyd se refrigera con agua: su cifra no cuenta las bombas ni los enfriadores que necesita, así que en la instalación real gasta algo más. Las cifras posteriores al S21 salen de prensa especializada, no de la hoja del fabricante.", "The S23 Hyd is water-cooled: its figure leaves out the pumps and coolers it needs, so on a real site it uses somewhat more. The figures after the S21 come from the trade press, not from the maker's sheet."),
            l!("El primer salto (CPU → GPU → FPGA → ASIC) fue cambiar de tipo de máquina. Desde 2013 las mejoras vienen de transistores más pequeños: de 110 nm en el Avalon 1 a 5 nm.", "The first leap (CPU → GPU → FPGA → ASIC) was a change of kind of machine. Since 2013 gains come from smaller transistors: from 110 nm in the Avalon 1 to 5 nm."),
            l!("Un ASIC de Bitcoin solo sabe hacer SHA-256 doble. Cuando deja de pagar su luz no sirve para otra cosa.", "A Bitcoin ASIC can only do double SHA-256. When it no longer pays for its power it is good for nothing else."),
            l!("La dificultad se ajusta a lo que hay: una máquina mejor no encuentra más bitcoins para todos, solo le quita parte a las demás.", "Difficulty adjusts to what is there: a better machine does not find more bitcoins for everyone, it only takes share from the rest."),
        ],
        lab: Lab::Rigs, link: None,
        qs: &[
            Q { q: l!("¿Qué mide «J/TH»?", "What does “J/TH” measure?"),
                options: [l!("La velocidad de la máquina", "The machine's speed"), l!("La energía que cuesta hacer un billón de hashes", "The energy it costs to do a trillion hashes"), l!("Su precio", "Its price")], answer: 1,
                explain: l!("Julios por terahash. Cuanto más bajo, más barato sale cada intento.", "Joules per terahash. The lower, the cheaper each try.") },
            Q { q: l!("Toda la red cambia a máquinas el doble de eficientes. ¿Se minan más bitcoins?", "The whole network moves to machines twice as efficient. Are more bitcoins mined?"),
                options: [l!("Sí, el doble", "Yes, twice as many"), l!("No: sube la dificultad y sale lo mismo", "No: difficulty rises and the same comes out"), l!("Sí, hasta el halving", "Yes, until the halving")], answer: 1,
                explain: l!("La emisión la fija el calendario de bloques, no la potencia.", "Issuance is set by the block schedule, not by hash power.") },
        ],
    },
    Lesson {
        id: "locktime", era: "halving2",
        title: l!("Dinero con fecha", "Money with a date"),
        intro: l!("nLockTime está en toda transacción desde 2009: «no me incluyas antes de este bloque, o de esta hora». Con OP_CHECKLOCKTIMEVERIFY (2015) y los bloqueos relativos (2016) se convirtió en la base de los canales de pago.", "nLockTime has been in every transaction since 2009: “do not include me before this block, or this time”. With OP_CHECKLOCKTIMEVERIFY (2015) and relative locks (2016) it became the basis of payment channels."),
        source: l!("Bitcoin Core v30.0 · src/consensus/tx_verify.cpp (C++; líneas partidas para caber)", "Bitcoin Core v30.0 · src/consensus/tx_verify.cpp (C++; lines re-wrapped to fit)"),
        code: "bool IsFinalTx(const CTransaction &tx, int nBlockHeight,\n               int64_t nBlockTime)\n{\n    if (tx.nLockTime == 0)\n        return true;\n    if ((int64_t)tx.nLockTime <\n        ((int64_t)tx.nLockTime < LOCKTIME_THRESHOLD\n             ? (int64_t)nBlockHeight : nBlockTime))\n        return true;\n\n    // Even if tx.nLockTime isn't satisfied by\n    // nBlockHeight/nBlockTime, a transaction is still\n    // considered final if all inputs' nSequence ==\n    // SEQUENCE_FINAL (0xffffffff), in which case nLockTime\n    // is ignored.\n    for (const auto& txin : tx.vin) {\n        if (!(txin.nSequence == CTxIn::SEQUENCE_FINAL))\n            return false;\n    }\n    return true;\n}",
        notes: &[
            l!("LOCKTIME_THRESHOLD es 500.000.000: por debajo el número es una altura de bloque; por encima, una hora Unix.", "LOCKTIME_THRESHOLD is 500,000,000: below it the number is a block height; above it, a Unix time."),
            l!("Si todas las entradas llevan nSequence a ffffffff, el bloqueo se ignora. Es herencia del diseño de 2009.", "If every input has nSequence at ffffffff the lock is ignored. That is inherited from the 2009 design."),
            l!("Un minero no puede incluir antes de tiempo una transacción bloqueada: el bloque sería inválido.", "A miner cannot include a locked transaction early: the block would be invalid."),
        ],
        lab: Lab::None, link: Some(("BIP 65", "https://github.com/bitcoin/bips/blob/master/bip-0065.mediawiki")),
        qs: &[
            Q { q: l!("Una transacción lleva nLockTime = 900.000. ¿Qué significa?", "A transaction has nLockTime = 900,000. What does it mean?"),
                options: [l!("900.000 segundos de espera", "A wait of 900,000 seconds"), l!("No puede minarse antes del bloque 900.000", "It cannot be mined before block 900,000"), l!("Caduca en el bloque 900.000", "It expires at block 900,000")], answer: 1,
                explain: l!("Es menor que 500 millones: se lee como altura.", "It is under 500 million: it is read as a height.") },
            Q { q: l!("¿Desde cuándo existe el campo nLockTime?", "Since when has the nLockTime field existed?"),
                options: [l!("Desde 2009", "Since 2009"), l!("Desde SegWit", "Since SegWit"), l!("Desde Lightning", "Since Lightning")], answer: 0,
                explain: l!("Está en la clase CTransaction de Satoshi. Lo nuevo fueron las instrucciones que lo comprueban desde Script.", "It is in Satoshi's CTransaction class. What was new were the instructions that check it from Script.") },
        ],
    },
    Lesson {
        id: "weight", era: "segwit",
        title: l!("El peso de una transacción", "The weight of a transaction"),
        intro: l!("Desde SegWit los bloques no se limitan por bytes sino por peso. Los datos de firma (el «testigo») cuentan una vez; todo lo demás, cuatro.", "Since SegWit blocks are limited by weight, not bytes. Signature data (the “witness”) counts once; everything else, four times."),
        source: l!("Bitcoin Core v30.0 · consensus/consensus.h y validation.h (C++; líneas partidas)", "Bitcoin Core v30.0 · consensus/consensus.h and validation.h (C++; lines re-wrapped)"),
        code: "/** The maximum allowed weight for a block, see BIP 141\n *  (network rule) */\nstatic const unsigned int MAX_BLOCK_WEIGHT = 4000000;\n\nstatic const int WITNESS_SCALE_FACTOR = 4;\n\nstatic inline int32_t GetTransactionWeight(\n    const CTransaction& tx)\n{\n    return ::GetSerializeSize(TX_NO_WITNESS(tx))\n               * (WITNESS_SCALE_FACTOR - 1)\n         + ::GetSerializeSize(TX_WITH_WITNESS(tx));\n}",
        notes: &[
            l!("Sin testigo × 3, más el tamaño completo × 1: es lo mismo que «lo que no es testigo × 4 + testigo × 1».", "Without witness × 3, plus the full size × 1: the same as “non-witness × 4 + witness × 1”."),
            l!("Las comisiones se comparan por «byte virtual»: peso ÷ 4.", "Fees are compared per “virtual byte”: weight ÷ 4."),
            l!("Un nodo antiguo, que no ve el testigo, sigue viendo bloques de menos de 1 MB: por eso el cambio fue compatible.", "An old node, which does not see the witness, still sees blocks under 1 MB: that is why the change was compatible."),
        ],
        lab: Lab::Weight, link: Some(("github.com/bitcoin/bitcoin · consensus.h (v30.0)", "https://github.com/bitcoin/bitcoin/blob/v30.0/src/consensus/consensus.h")),
        qs: &[
            Q { q: l!("Dos transacciones ocupan 400 bytes. Una tiene 200 de testigo y la otra ninguno. ¿Cuál pesa menos?", "Two transactions take 400 bytes. One has 200 of witness and the other none. Which weighs less?"),
                options: [l!("La que tiene testigo", "The one with witness"), l!("La que no tiene", "The one without"), l!("Pesan igual", "They weigh the same")], answer: 0,
                explain: l!("200×4 + 200×1 = 1.000, frente a 400×4 = 1.600.", "200×4 + 200×1 = 1,000, against 400×4 = 1,600.") },
            Q { q: l!("Como minero, ¿qué transacciones metes primero en tu bloque?", "As a miner, which transactions do you put in your block first?"),
                options: [l!("Las más antiguas", "The oldest"), l!("Las que pagan más por unidad de peso", "Those paying most per unit of weight"), l!("Las de mayor importe", "Those moving the most money")], answer: 1,
                explain: l!("El peso es lo escaso. Se maximiza la comisión por cada unidad que se gasta.", "Weight is what is scarce. You maximise the fee for each unit you spend.") },
        ],
    },
    Lesson {
        id: "bech32", era: "segwit",
        title: l!("Direcciones bc1", "bc1 addresses"),
        intro: l!("SegWit trajo un formato nuevo de dirección, Bech32: solo minúsculas, 32 símbolos y un código que detecta erratas mucho mejor que el de 2009. Este es el algoritmo de BIP 173, con su ejemplo oficial.", "SegWit brought a new address format, Bech32: lower case only, 32 symbols and a code that catches typos far better than the 2009 one. This is the algorithm of BIP 173, with its official example."),
        source: l!("Python 3 · algoritmo y ejemplo de BIP 173", "Python 3 · algorithm and example from BIP 173"),
        code: "CHARSET = \"qpzry9x8gf2tvdw0s3jn54khce6mua7l\"\n\ndef polymod(values):\n    GEN = [0x3b6a57b2, 0x26508e6d, 0x1ea119fa,\n           0x3d4233dd, 0x2a1462b3]\n    chk = 1\n    for v in values:\n        b = chk >> 25\n        chk = (chk & 0x1ffffff) << 5 ^ v\n        for i in range(5):\n            chk ^= GEN[i] if ((b >> i) & 1) else 0\n    return chk\n\ndef expand(hrp):\n    return [ord(c) >> 5 for c in hrp] + [0] + \\\n           [ord(c) & 31 for c in hrp]\n\ndef to5(data):               # 8-bit bytes to 5-bit groups\n    acc, bits, out = 0, 0, []\n    for b in data:\n        acc, bits = acc << 8 | b, bits + 8\n        while bits >= 5:\n            bits -= 5\n            out.append(acc >> bits & 31)\n    if bits:\n        out.append(acc << (5 - bits) & 31)\n    return out\n\ndef segwit_address(hrp, version, program):\n    data = [version] + to5(program)\n    pm = polymod(expand(hrp) + data + [0] * 6) ^ 1\n    check = [pm >> 5 * (5 - i) & 31 for i in range(6)]\n    body = \"\".join(CHARSET[d] for d in data + check)\n    return hrp + \"1\" + body\n\nh160 = bytes.fromhex(\"751e76e8199196d454941c45d1b3a323f1433bd6\")\nprint(segwit_address(\"bc\", 0, h160))\n# bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4",
        notes: &[
            l!("«bc» es la red, «1» el separador y «q» la versión 0 del testigo.", "“bc” is the network, “1” the separator and “q” witness version 0."),
            l!("polymod es un código BCH: garantiza detectar hasta cuatro erratas en una dirección.", "polymod is a BCH code: it is guaranteed to catch up to four typos in an address."),
            l!("Taproot usa la variante Bech32m (BIP 350) y sus direcciones empiezan por bc1p.", "Taproot uses the Bech32m variant (BIP 350) and its addresses start with bc1p."),
        ],
        lab: Lab::None, link: Some(("BIP 173", "https://github.com/bitcoin/bips/blob/master/bip-0173.mediawiki")),
        qs: &[
            Q { q: l!("¿Qué indica la «q» después de «bc1»?", "What does the “q” after “bc1” indicate?"),
                options: [l!("Que es de testnet", "That it is testnet"), l!("La versión 0 del testigo (SegWit)", "Witness version 0 (SegWit)"), l!("Nada, es relleno", "Nothing, it is padding")], answer: 1,
                explain: l!("«q» es el símbolo de valor 0 en el alfabeto de Bech32.", "“q” is the symbol with value 0 in the Bech32 alphabet.") },
            Q { q: l!("¿Qué ventaja tiene Bech32 sobre Base58?", "What advantage does Bech32 have over Base58?"),
                options: [l!("Direcciones más cortas", "Shorter addresses"), l!("Detecta mejor las erratas y no mezcla mayúsculas", "It catches typos better and does not mix cases"), l!("Es compatible con 2009", "It is compatible with 2009")], answer: 1,
                explain: l!("Son algo más largas, pero más fáciles de dictar y de comprobar.", "They are a little longer, but easier to read out and to check.") },
        ],
    },
    Lesson {
        id: "template", era: "segwit",
        title: l!("Elegir qué entra en el bloque", "Choosing what goes in the block"),
        intro: l!("Cuando hay más transacciones esperando que sitio, el minero elige. La regla básica: ordenar por comisión por unidad de peso y llenar el bloque. Así se forma el mercado de comisiones.", "When more transactions are waiting than there is room, the miner chooses. The basic rule: sort by fee per unit of weight and fill the block. That is how the fee market forms."),
        source: l!("Python 3 · se puede ejecutar tal cual", "Python 3 · runs as it is"),
        code: "MAX_WEIGHT = 4_000_000 - 4_000     # room left for the coinbase\n\ndef template(mempool):\n    block, weight, fees = [], 0, 0\n    rate = lambda t: t[\"fee\"] / t[\"weight\"]\n    by_rate = sorted(mempool, key=rate, reverse=True)\n    for tx in by_rate:\n        if weight + tx[\"weight\"] <= MAX_WEIGHT:\n            block.append(tx[\"id\"])\n            weight += tx[\"weight\"]\n            fees += tx[\"fee\"]\n    return block, fees\n\nmempool = [\n    {\"id\": \"a\", \"fee\": 50_000, \"weight\": 2_000_000},\n    {\"id\": \"b\", \"fee\": 30_000, \"weight\":   600_000},\n    {\"id\": \"c\", \"fee\": 90_000, \"weight\": 3_000_000},\n    {\"id\": \"d\", \"fee\":  8_000, \"weight\":   400_000},\n]\nprint(template(mempool))    # ([\"b\", \"c\"], 120000)",
        notes: &[
            l!("«c» paga la comisión más alta, pero «b» paga más por cada unidad de peso: entra primero.", "“c” pays the highest fee, but “b” pays more per unit of weight: it goes in first."),
            l!("Bitcoin Core hace esto mismo teniendo en cuenta además las transacciones que dependen de otras.", "Bitcoin Core does this while also accounting for transactions that depend on others."),
            l!("La que se queda fuera no se pierde: espera en la mempool al siguiente bloque.", "The one left out is not lost: it waits in the mempool for the next block."),
        ],
        lab: Lab::Template, link: None,
        qs: &[
            Q { q: l!("¿Con qué criterio ordena un minero las transacciones?", "By what does a miner sort transactions?"),
                options: [l!("Por orden de llegada", "By arrival order"), l!("Por comisión por unidad de peso", "By fee per unit of weight"), l!("Por importe enviado", "By amount sent")], answer: 1,
                explain: l!("El sitio es lo escaso: se vende al que más paga por cada unidad.", "Room is what is scarce: it is sold to whoever pays most per unit.") },
            Q { q: l!("Tu transacción no entra en el bloque. ¿Qué le pasa?", "Your transaction does not make the block. What happens to it?"),
                options: [l!("Se anula", "It is cancelled"), l!("Sigue esperando en la mempool", "It keeps waiting in the mempool"), l!("Pierdes la comisión", "You lose the fee")], answer: 1,
                explain: l!("Puede entrar más tarde, o puedes sustituirla por otra que pague más.", "It may get in later, or you may replace it with one paying more.") },
        ],
    },
    Lesson {
        id: "lnchannel", era: "segwit",
        title: l!("Lightning: un canal son dos firmas", "Lightning: a channel is two signatures"),
        intro: l!("Joseph Poon y Thaddeus Dryja lo plantearon así en 2015: «si solo a dos participantes les importa una transacción cotidiana y recurrente, no hace falta que todos los demás nodos de la red la conozcan». Un canal es eso. Dos personas bloquean bitcoin en una salida que solo se mueve con las dos firmas, y a partir de ahí se pagan firmándose repartos nuevos que no publican. La cadena ve la apertura y, algún día, el cierre. Estos son los dos scripts que lo hacen posible, tal como están en la especificación.", "Joseph Poon and Thaddeus Dryja put it this way in 2015: “if only two participants care about an everyday recurring transaction, it's not necessary for all other nodes in the bitcoin network to know about that transaction”. That is a channel. Two people lock bitcoin in an output that moves only with both signatures, and from then on they pay each other by signing new splits they do not publish. The chain sees the opening and, some day, the closing. These are the two scripts that make it possible, as they stand in the specification."),
        source: l!("BOLT 3 · salida de apertura y salida «to_local» de una transacción de compromiso (Bitcoin Script)", "BOLT 3 · funding output and “to_local” output of a commitment transaction (Bitcoin Script)"),
        code: "# Apertura: dos de dos\n2 <pubkey1> <pubkey2> 2 OP_CHECKMULTISIG\n\n# Lo tuyo, en tu version del reparto\nOP_IF\n    # Penalty transaction\n    <revocationpubkey>\nOP_ELSE\n    `to_self_delay`\n    OP_CHECKSEQUENCEVERIFY\n    OP_DROP\n    <local_delayedpubkey>\nOP_ENDIF\nOP_CHECKSIG",
        notes: &[
            l!("La primera línea es todo el canal visto desde la cadena: una salida que pide dos firmas de dos claves. Va envuelta en un hash (P2WSH), así que hasta que se gasta nadie sabe que es un canal.", "The first line is the whole channel as the chain sees it: an output asking for two signatures from two keys. It is wrapped in a hash (P2WSH), so until it is spent nobody knows it is a channel."),
            l!("Cada pago es una «transacción de compromiso» nueva que gasta esa salida y reparte el saldo de otra manera. Las dos partes tienen la suya firmada por la otra. Ninguna se publica mientras el canal siga abierto.", "Each payment is a new “commitment transaction” that spends that output and splits the balance differently. Each party holds its own, signed by the other. None is published while the channel stays open."),
            l!("El problema es obvio: ¿qué me impide publicar un reparto antiguo en el que yo tenía más? El segundo script. Mi parte no la cobro al momento: debo esperar «to_self_delay» bloques (OP_CHECKSEQUENCEVERIFY mide bloques desde que la transacción se confirma).", "The problem is obvious: what stops me publishing an old split in which I had more? The second script. I do not collect my share at once: I must wait “to_self_delay” blocks (OP_CHECKSEQUENCEVERIFY counts blocks from when the transaction confirms)."),
            l!("Durante ese plazo manda la rama de arriba. Al firmar cada reparto nuevo, le entrego a la otra parte el secreto que revoca el anterior. Si publico uno viejo, ella tiene la clave de revocación y se lleva todo: es la «transacción de castigo».", "During that delay the top branch rules. On signing each new split, I hand the other party the secret that revokes the previous one. If I publish an old one, they hold the revocation key and take everything: the “penalty transaction”."),
            l!("Por eso un canal exige estar atento. El castigo solo se puede cobrar dentro del plazo: si estás desconectado más tiempo, un estado antiguo puede colar. Para eso existen las torres de vigilancia, que miran la cadena por ti (lnd las trae desde julio de 2019).", "That is why a channel demands attention. The penalty can only be claimed within the delay: if you are offline longer, an old state can slip through. That is what watchtowers are for, watching the chain for you (lnd has shipped them since July 2019)."),
            l!("Nada de esto funcionaba antes de SegWit. La transacción de compromiso se firma antes de que la apertura esté confirmada, y por tanto depende de su identificador. Antes de 2017 un tercero podía alterar ese identificador sin tocar las firmas, y el reparto firmado dejaba de valer.", "None of this worked before SegWit. The commitment transaction is signed before the opening is confirmed, and so depends on its identifier. Before 2017 a third party could alter that identifier without touching the signatures, and the signed split stopped being valid."),
            l!("Hay tres formas de cerrar: de mutuo acuerdo (una transacción sencilla, firmada por los dos), unilateral (publicas tu último reparto y esperas el plazo) o con trampa (alguien publica uno revocado y pierde todo).", "There are three ways to close: by mutual agreement (one simple transaction, signed by both), unilaterally (you publish your latest split and wait out the delay) or by cheating (someone publishes a revoked one and loses everything)."),
            l!("Los primeros programas para la red principal salieron en 2018: lnd el 15 de marzo, eclair el 28 de marzo, c-lightning el 25 de junio. Hasta 2020 un canal no podía pasar de 0,16777216 BTC, un límite que la propia especificación llama «temporal y autoimpuesto».", "The first implementations for mainnet shipped in 2018: lnd on 15 March, eclair on 28 March, c-lightning on 25 June. Until 2020 a channel could not exceed 0.16777216 BTC, a limit the specification itself calls “temporary” and “self-imposed”."),
        ],
        lab: Lab::None, link: Some(("BOLT 3", "https://github.com/lightning/bolts/blob/master/03-transactions.md")),
        qs: &[
            Q { q: l!("¿Qué ve la cadena de un canal con diez mil pagos?", "What does the chain see of a channel with ten thousand payments?"),
                options: [l!("Diez mil transacciones", "Ten thousand transactions"), l!("La apertura y el cierre", "The opening and the closing"), l!("Un resumen diario", "A daily summary")], answer: 1,
                explain: l!("Los repartos intermedios son transacciones válidas y firmadas que nunca se publican.", "The splits in between are valid, signed transactions that are never published.") },
            Q { q: l!("¿Para qué sirve el plazo «to_self_delay»?", "What is the “to_self_delay” for?"),
                options: [l!("Para dar tiempo a castigar a quien publica un estado antiguo", "To give time to punish whoever publishes an old state"), l!("Para ahorrar comisiones", "To save on fees"), l!("Para que los mineros lo confirmen antes", "So miners confirm it sooner")], answer: 0,
                explain: l!("Mientras quien publicó espera, la otra parte puede gastar la salida con la clave de revocación.", "While the publisher waits, the other party can spend the output with the revocation key.") },
            Q { q: l!("¿Qué riesgo corre quien deja su nodo Lightning apagado un mes?", "What risk does someone run by leaving their Lightning node off for a month?"),
                options: [l!("Ninguno", "None"), l!("Que le cierren el canal con un estado antiguo y se le pase el plazo para castigarlo", "That the channel is closed with an old state and the deadline to punish it passes"), l!("Que sus bitcoin caduquen", "That their bitcoin expire")], answer: 1,
                explain: l!("La seguridad de un canal depende de que alguien mire la cadena dentro del plazo: tú o una torre de vigilancia.", "A channel's safety depends on someone watching the chain within the delay: you or a watchtower.") },
        ],
    },
    Lesson {
        id: "htlc", era: "segwit",
        title: l!("HTLC: pagar a través de desconocidos", "HTLC: paying through strangers"),
        intro: l!("Con un canal solo pagas a quien está al otro lado. La red aparece cuando un pago salta de canal en canal: Ana paga a Carlos a través de Berta sin tener canal con Carlos. Para que Berta no pueda quedarse el dinero por el camino, cada tramo es un contrato con dos condiciones, un hash y un plazo: «te pago si me enseñas el secreto antes de tal bloque». Este es el contrato, copiado de la especificación.", "With one channel you can only pay whoever is at the other end. The network appears when a payment hops from channel to channel: Ana pays Carlos through Berta without having a channel with Carlos. So that Berta cannot keep the money on the way, each leg is a contract with two conditions, a hash and a deadline: “I pay you if you show me the secret before such a block”. This is the contract, copied from the specification."),
        source: l!("BOLT 3 · salida de un HTLC ofrecido (Bitcoin Script, sin anclas)", "BOLT 3 · offered HTLC output (Bitcoin Script, without anchors)"),
        code: "# To remote node with revocation key\nOP_DUP OP_HASH160\n<RIPEMD160(SHA256(revocationpubkey))>\nOP_EQUAL\nOP_IF\n    OP_CHECKSIG\nOP_ELSE\n    <remote_htlcpubkey> OP_SWAP\n    OP_SIZE 32 OP_EQUAL\n    OP_NOTIF\n        # To local node via HTLC-timeout\n        OP_DROP 2 OP_SWAP\n        <local_htlcpubkey> 2 OP_CHECKMULTISIG\n    OP_ELSE\n        # To remote node with preimage.\n        OP_HASH160 <RIPEMD160(payment_hash)>\n        OP_EQUALVERIFY\n        OP_CHECKSIG\n    OP_ENDIF\nOP_ENDIF",
        notes: &[
            l!("Carlos inventa un secreto de 32 bytes (la «preimagen») y le da a Ana solo su hash, dentro de la factura. Ana ofrece el pago a Berta con ese hash; Berta se lo ofrece a Carlos con el mismo hash.", "Carlos makes up a 32-byte secret (the “preimage”) and gives Ana only its hash, inside the invoice. Ana offers the payment to Berta with that hash; Berta offers it to Carlos with the same hash."),
            l!("Mira la rama de abajo: quien presente un dato cuyo hash coincida con «payment_hash» cobra con su firma. Carlos enseña el secreto para cobrar de Berta, y al hacerlo Berta lo aprende y cobra de Ana. El pago se completa hacia atrás.", "Look at the bottom branch: whoever presents data whose hash matches “payment_hash” collects with their signature. Carlos shows the secret to collect from Berta, and in doing so Berta learns it and collects from Ana. The payment completes backwards."),
            l!("«OP_SIZE 32 OP_EQUAL» comprueba que lo presentado mide 32 bytes: es lo que distingue «traigo el secreto» de «no lo traigo», y decide por qué rama se sigue.", "“OP_SIZE 32 OP_EQUAL” checks that what is presented is 32 bytes long: it is what tells “I bring the secret” from “I do not”, and decides which branch runs."),
            l!("Si el secreto no llega, la rama del medio devuelve el dinero a quien lo ofreció, pasado el plazo. Los plazos van acortándose en cada salto para que cada intermediario tenga tiempo de reclamar hacia atrás lo que le reclamaron hacia delante.", "If the secret never arrives, the middle branch returns the money to whoever offered it, once the deadline passes. The deadlines get shorter at every hop so that each intermediary has time to claim backwards what was claimed from them forwards."),
            l!("La primera rama es la del castigo, igual que en el canal: si este reparto ya estaba revocado, la otra parte se queda también con el pago en vuelo.", "The first branch is the penalty, as in the channel: if this split had already been revoked, the other party keeps the payment in flight too."),
            l!("Berta no sabe quién paga ni quién cobra. La ruta va cifrada por capas (enrutamiento cebolla, construcción Sphinx): cada nodo solo ve de quién le llega y a quién se lo pasa. El paquete mide siempre 1.300 bytes, para que su tamaño no delate cuántos saltos quedan.", "Berta does not know who pays or who is paid. The route is encrypted in layers (onion routing, the Sphinx construction): each node sees only whom it comes from and whom to pass it to. The packet is always 1,300 bytes, so its size does not give away how many hops remain."),
            l!("Lo que falla en la práctica es la liquidez. Para que el pago pase, cada canal de la ruta necesita saldo suficiente en el lado correcto. Por eso para cobrar necesitas «liquidez entrante»: que alguien tenga saldo de su lado en un canal contigo.", "What fails in practice is liquidity. For the payment to pass, every channel on the route needs enough balance on the right side. That is why to be paid you need “inbound liquidity”: someone with balance on their side of a channel with you."),
            l!("Un reparto admite como mucho 483 pagos en vuelo. No es un número caprichoso: es lo que cabe en una sola transacción de castigo sin pasar del tamaño que los nodos retransmiten.", "A split admits at most 483 payments in flight. It is not an arbitrary number: it is what fits in a single penalty transaction without exceeding the size nodes relay."),
            l!("«¿Cuál es la preimagen?», le preguntó el repartidor a Laszlo Hanyecz el 25 de febrero de 2018, cuando pagó dos pizzas por Lightning. Era la prueba de que había pagado.", "“What is the preimage?”, the driver asked Laszlo Hanyecz on 25 February 2018, when he paid for two pizzas over Lightning. It was the proof that he had paid."),
        ],
        lab: Lab::None, link: Some(("BOLT 3 · HTLC", "https://github.com/lightning/bolts/blob/master/03-transactions.md#offered-htlc-outputs")),
        qs: &[
            Q { q: l!("¿Por qué Berta no puede quedarse el pago que pasa por ella?", "Why can Berta not keep the payment passing through her?"),
                options: [l!("Porque es honrada", "Because she is honest"), l!("Porque solo cobra de Ana con el secreto, y lo obtiene al pagar a Carlos", "Because she only collects from Ana with the secret, and gets it by paying Carlos"), l!("Porque los mineros la vigilan", "Because miners watch her")], answer: 1,
                explain: l!("El mismo hash ata los dos tramos: o se completan los dos, o ninguno.", "The same hash ties both legs: either both complete, or neither.") },
            Q { q: l!("¿Qué pasa si el secreto no aparece nunca?", "What happens if the secret never shows up?"),
                options: [l!("El dinero se pierde", "The money is lost"), l!("Pasado el plazo, vuelve a quien lo ofreció", "After the deadline, it goes back to whoever offered it"), l!("Se lo queda el minero", "The miner keeps it")], answer: 1,
                explain: l!("Es la mitad «con plazo» del contrato: sin secreto a tiempo, el pago se deshace.", "It is the “time-locked” half of the contract: no secret in time, and the payment unwinds.") },
            Q { q: l!("Tienes un canal con 1 BTC, todo de tu lado. ¿Puedes cobrar por él?", "You have a channel with 1 BTC, all on your side. Can you be paid through it?"),
                options: [l!("Sí, hasta 1 BTC", "Yes, up to 1 BTC"), l!("No: no hay saldo del otro lado que pueda pasar al tuyo", "No: there is no balance on the other side to move to yours"), l!("Sí, sin límite", "Yes, with no limit")], answer: 1,
                explain: l!("Cobrar es mover saldo del otro lado al tuyo. Si el otro lado está a cero, no hay nada que mover: te falta liquidez entrante.", "Being paid means moving balance from the other side to yours. If the other side is at zero, there is nothing to move: you lack inbound liquidity.") },
        ],
    },
    Lesson {
        id: "boost", era: "halving3",
        title: l!("AsicBoost: no repetir medio trabajo", "AsicBoost: not repeating half the work"),
        intro: l!("La cabecera mide 80 bytes y SHA-256 la traga en dos trozos: 64 y 16. El nonce está en el segundo. AsicBoost busca varias cabeceras con primeros trozos distintos y el mismo segundo trozo: así parte de la cuenta del segundo se hace una vez y vale para todas.", "The header is 80 bytes and SHA-256 takes it in two pieces: 64 and 16. The nonce is in the second. AsicBoost looks for several headers with different first pieces and the same second piece: that way part of the second piece's work is done once and serves them all."),
        source: l!("Python 3 · con la cabecera real del bloque génesis", "Python 3 · with the real header of the genesis block"),
        code: "header = bytes.fromhex(\n    \"01000000\" + \"00\" * 32            # version, previous block\n    + \"3ba3edfd7a7b12b27ac72c3e67768f61\"\n    + \"7fc81bc3888a51323a9fb8aa4b1e5e4a\"  # merkle root\n    + \"29ab5f49\" + \"ffff001d\"         # time, bits\n    + \"1dac2b7c\")                     # nonce\n\n# SHA-256 eats the message in pieces of 64 bytes\nfirst, second = header[:64], header[64:]\nprint(len(first), len(second))        # 64 16\nprint(second[:4].hex())               # 4b1e5e4a: root, end\nprint(second[12:].hex())              # 1dac2b7c: the nonce\n\n# another version field: the first piece changes...\nother = bytes.fromhex(\"00e0ff3f\") + header[4:]\nprint(other[:64] == first)            # False\n# ...and the second one, where the nonce lives, does not\nprint(other[64:] == second)           # True",
        notes: &[
            l!("En el segundo trozo van el final de la raíz de Merkle, la hora, los bits y el nonce. La versión está en el primero.", "In the second piece go the end of the Merkle root, the time, the bits and the nonce. The version is in the first."),
            l!("Variante abierta: cambiar bits del campo de versión. El segundo trozo no se toca, como muestra el ejemplo. BIP 320 reservó 16 bits para eso en 2018.", "Overt variant: change bits of the version field. The second piece is untouched, as the example shows. BIP 320 set 16 bits aside for it in 2018."),
            l!("Variante encubierta: barajar transacciones hasta que dos raíces de Merkle acaben en los mismos 4 bytes. No se ve desde fuera y estuvo en el centro de la disputa de 2017.", "Covert variant: shuffle transactions until two Merkle roots end in the same 4 bytes. It cannot be seen from outside and was at the heart of the 2017 dispute."),
            l!("El ahorro ronda el 20 % de la energía. La idea es de Timo Hanke y Sergio Lerner (2016).", "The saving is around 20% of the energy. The idea is Timo Hanke's and Sergio Lerner's (2016)."),
        ],
        lab: Lab::None, link: Some(("BIP 320", "https://github.com/bitcoin/bips/blob/master/bip-0320.mediawiki")),
        qs: &[
            Q { q: l!("¿En qué trozo de la cabecera está el nonce?", "In which piece of the header is the nonce?"),
                options: [l!("En el primero (64 bytes)", "In the first (64 bytes)"), l!("En el segundo (16 bytes)", "In the second (16 bytes)"), l!("En los dos", "In both")], answer: 1,
                explain: l!("Por eso el primer trozo se calcula una sola vez por cada 4.000 millones de nonces.", "That is why the first piece is computed once per 4,000 million nonces.") },
            Q { q: l!("¿Qué hace la variante abierta de AsicBoost?", "What does the overt variant of AsicBoost do?"),
                options: [l!("Cambia bits de la versión del bloque", "It changes bits of the block's version"), l!("Sube el voltaje del chip", "It raises the chip's voltage"), l!("Reordena transacciones en secreto", "It reorders transactions in secret")], answer: 0,
                explain: l!("Está a la vista en cada bloque, y hoy la usa casi toda la red.", "It is in plain sight in every block, and almost the whole network uses it today.") },
        ],
    },
    Lesson {
        id: "lnminer", era: "halving3",
        title: l!("Lightning visto desde la mina", "Lightning seen from the mine"),
        intro: l!("Lightning saca pagos de la cadena, y de las comisiones viven los mineros. ¿Es un competidor? Los números dicen otra cosa. Todo canal nace y muere en la cadena con transacciones que pagan comisión, el documento original ya calculaba que haría falta más espacio de bloque y no menos, y hasta ahora los cierres de canal han sido una parte mínima de lo que mina un bloque. Esto es lo que pesa cada cosa.", "Lightning takes payments off the chain, and miners live off fees. Is it a competitor? The numbers say otherwise. Every channel is born and dies on-chain with fee-paying transactions, the original paper already reckoned more block space would be needed rather than less, and so far channel closes have been a tiny part of what a block mines. This is what each thing weighs."),
        source: l!("BOLT 3, apéndice A · pesos esperados (en unidades de peso; 4 = 1 byte virtual)", "BOLT 3, appendix A · expected weights (in weight units; 4 = 1 virtual byte)"),
        code: "Commitment weight (no option_anchors):\n    724 + 172 * num-untrimmed-htlc-outputs\nCommitment weight (option_anchors):\n   1124 + 172 * num-untrimmed-htlc-outputs\nHTLC-timeout weight (option_anchors): 666\nHTLC-success weight (option_anchors): 706",
        notes: &[
            l!("Un cierre unilateral sin pagos en vuelo pesa 724 unidades (181 bytes virtuales); con salidas ancla, 1.124 (281). Cada pago en vuelo añade 172 (43 bytes virtuales) y, después, otra transacción de unos 170 para resolverlo.", "A unilateral close with no payments in flight weighs 724 units (181 virtual bytes); with anchor outputs, 1,124 (281). Each payment in flight adds 172 (43 virtual bytes) and, later, another transaction of about 170 to resolve it."),
            l!("Las anclas (dos salidas de 330 satoshis) existen por un problema de comisiones: la del cierre se firmó hace tiempo y puede haberse quedado corta. Con el ancla, una transacción hija paga por el padre. La especificación lo dice así: están «para dar un incentivo a minar la transacción».", "Anchors (two 330-satoshi outputs) exist because of a fee problem: the close's fee was signed long ago and may have fallen short. With the anchor, a child transaction pays for the parent. The specification says so: they are there “to provide incentive to mine the transaction”."),
            l!("Según un estudio de noviembre de 2026 sobre 973.581 cierres, un cierre de mutuo acuerdo ocupa de 168 a 192 bytes virtuales; uno forzoso con anclas, contando lo que hay que barrer después, 639. Cerrar a la fuerza cuesta de dos a seis veces más en comisiones y deja el saldo bloqueado días.", "According to a November 2026 study of 973,581 closes, a cooperative close takes 168 to 192 virtual bytes; a forced one with anchors, counting what must be swept afterwards, 639. Force-closing costs two to six times more in fees and leaves the balance locked for days."),
            l!("Y aun así es poco. El mismo estudio calcula que todos los cierres y sus barridos fueron, cada año de 2019 a 2026, entre el 0,03 % y el 0,18 % de las comisiones y como mucho el 0,12 % del espacio de bloque. Hoy Lightning ni te quita el negocio ni te lo da.", "And still it is little. The same study reckons that all closes and their sweeps were, every year from 2019 to 2026, between 0.03% and 0.18% of fees and at most 0.12% of block space. Today Lightning neither takes your business nor gives it to you."),
            l!("El tamaño de la red: unos 800 BTC en canales públicos a finales de 2020, 5.157 a finales de 2022 y un máximo en torno a 5.600 en diciembre de 2025 (los canales privados no se cuentan). El número de canales tocó techo en marzo de 2022, con 82.825, y bajó a la mitad: menos canales, más grandes.", "The size of the network: about 800 BTC in public channels at the end of 2020, 5,157 at the end of 2022 and a peak around 5,600 in December 2025 (private channels are not counted). The number of channels peaked in March 2022, at 82,825, and halved: fewer channels, bigger ones."),
            l!("El documento de 2016 no prometía prescindir de la cadena. Para que 7.000 millones de personas abran dos canales al año, con transacciones ilimitadas dentro, calculaba bloques de 133 MB. Sin canales, para dos transacciones al día por persona: 24 GB cada diez minutos.", "The 2016 paper did not promise to do without the chain. For 7 billion people to open two channels a year, with unlimited transactions inside, it reckoned 133 MB blocks. Without channels, for two transactions a day per person: 24 GB every ten minutes."),
            l!("También avisaba del mayor riesgo, y te toca de cerca: si muchos canales tienen que cerrarse a la vez, sus transacciones «pueden desbordar la capacidad de los bloques» y a algunos se les pasará el plazo. El día que eso ocurra, tus bloques irán llenos y las comisiones altas.", "It also warned of the greatest risk, and it concerns you: if many channels have to close at once, their transactions “may overwhelm block data capacity” and some will miss their deadline. The day that happens, your blocks will be full and fees high."),
            l!("Lo último, de mayo de 2026: los canales Taproot, cuya apertura y cierre amistoso parecen en la cadena un pago corriente de una sola firma, y los compromisos «sin comisión», que dejan toda la comisión a la transacción hija y dependen de que los nodos retransmitan padre e hijo juntos.", "The latest, from May 2026: Taproot channels, whose opening and friendly close look on-chain like an ordinary single-signature payment, and “zero-fee” commitments, which leave the whole fee to the child transaction and depend on nodes relaying parent and child together."),
        ],
        lab: Lab::None, link: Some(("Poon y Dryja · The Bitcoin Lightning Network", "https://lightning.network/lightning-network-paper.pdf")),
        qs: &[
            Q { q: l!("¿Qué parte de Lightning paga comisiones a los mineros?", "Which part of Lightning pays fees to miners?"),
                options: [l!("Cada pago dentro de un canal", "Every payment inside a channel"), l!("Abrir y cerrar canales", "Opening and closing channels"), l!("Ninguna", "None")], answer: 1,
                explain: l!("Los pagos dentro del canal no tocan la cadena. La apertura, el cierre y lo que haya que resolver en un cierre forzoso, sí.", "Payments inside the channel never touch the chain. The opening, the closing and whatever must be resolved in a forced close do.") },
            Q { q: l!("¿Para qué sirve una salida ancla?", "What is an anchor output for?"),
                options: [l!("Para guardar el saldo del canal", "To hold the channel balance"), l!("Para que una transacción hija pague la comisión del cierre", "So a child transaction can pay the close's fee"), l!("Para identificar al minero", "To identify the miner")], answer: 1,
                explain: l!("La comisión del cierre se firmó en su día. Si se ha quedado corta, el ancla permite añadir más sin volver a firmar el cierre.", "The close's fee was signed back then. If it has fallen short, the anchor lets more be added without re-signing the close.") },
            Q { q: l!("Según el propio documento de Lightning, ¿haría falta menos espacio de bloque?", "According to the Lightning paper itself, would less block space be needed?"),
                options: [l!("Sí: bastaría con bloques de 1 MB para siempre", "Yes: 1 MB blocks would do forever"), l!("No: para todo el mundo calculaba bloques de 133 MB", "No: for the whole world it reckoned 133 MB blocks"), l!("No habla de ello", "It does not say")], answer: 1,
                explain: l!("Dos canales al año para 7.000 millones de personas ya son muchas transacciones. Lightning multiplica lo que cabe en un bloque; no lo hace innecesario.", "Two channels a year for 7 billion people is already a lot of transactions. Lightning multiplies what fits in a block; it does not make the block unnecessary.") },
        ],
    },
    Lesson {
        id: "signal", era: "taproot",
        title: l!("Fijar una mejora: 1.815 de 2.016", "Locking in an upgrade: 1,815 of 2,016"),
        intro: l!("Para Taproot los mineros marcaban un bit en sus bloques. Si en una ventana de 2.016 lo llevaban al menos 1.815, la mejora quedaba fijada.", "For Taproot miners set a bit in their blocks. If at least 1,815 in a 2,016-block window carried it, the upgrade locked in."),
        source: l!("Bitcoin Core v0.21.1 · src/chainparams.cpp, mainnet (C++; comentarios en línea aparte)", "Bitcoin Core v0.21.1 · src/chainparams.cpp, mainnet (C++; comments moved to their own line)"),
        code: "consensus.nRuleChangeActivationThreshold = 1815;\n                                      // 90% of 2016\nconsensus.nMinerConfirmationWindow = 2016;\n            // nPowTargetTimespan / nPowTargetSpacing",
        notes: &[
            l!("Señalizar no es votar las reglas: es decir «mi software está listo».", "Signalling is not voting on the rules: it is saying “my software is ready”."),
            l!("La ventana es la misma que la del reajuste de dificultad: 2.016 bloques.", "The window is the same as the difficulty retarget's: 2,016 blocks."),
            l!("Entre fijarse y activarse pasaron meses: tiempo para que los nodos se actualizaran.", "Months passed between lock-in and activation: time for nodes to upgrade."),
        ],
        lab: Lab::Signal, link: Some(("github.com/bitcoin/bitcoin · chainparams.cpp (v0.21.1)", "https://github.com/bitcoin/bitcoin/blob/v0.21.1/src/chainparams.cpp")),
        qs: &[
            Q { q: l!("En una ventana señalizan 1.800 bloques de 2.016. ¿Se fija la mejora?", "In one window 1,800 blocks of 2,016 signal. Does the upgrade lock in?"),
                options: [l!("Sí, es más del 89 %", "Yes, it is over 89%"), l!("No: faltan 15", "No: 15 short"), l!("Depende de quién los minara", "It depends on who mined them")], answer: 1,
                explain: l!("El umbral es un número entero de bloques. La ventana siguiente empieza la cuenta de cero.", "The threshold is a whole number of blocks. The next window starts counting from zero.") },
            Q { q: l!("¿Por qué se exige un 90 % y no un 51 %?", "Why is 90% required and not 51%?"),
                options: [l!("Para que casi nadie mine con las reglas viejas cuando cambien", "So that almost nobody mines on the old rules when they change"), l!("Porque lo exige la ley", "Because the law requires it"), l!("Para que tarde más", "To make it take longer")], answer: 0,
                explain: l!("Si muchos mineros no estuvieran listos, habría bloques inválidos y la cadena podría partirse, como en 2013.", "If many miners were not ready there would be invalid blocks and the chain could split, as in 2013.") },
        ],
    },
    Lesson {
        id: "taptweak", era: "taproot",
        title: l!("Una clave que esconde programas", "A key that hides programs"),
        intro: l!("En Taproot todo pago es a una clave. Esa clave puede llevar escondido un árbol de programas: se le suma un número que sale de un hash de la clave y del árbol. Si se gasta firmando, nadie sabe si había programas detrás.", "In Taproot every payment is to a key. That key may have a tree of programs hidden in it: a number from a hash of the key and the tree is added to it. If it is spent by signing, nobody knows whether programs were behind it."),
        source: l!("Python 3 · vector de prueba de BIP 341 / BIP 86", "Python 3 · test vector from BIP 341 / BIP 86"),
        code: "import hashlib\n\ndef tagged_hash(tag, msg):\n    t = hashlib.sha256(tag.encode()).digest()\n    return hashlib.sha256(t + t + msg).digest()\n\n# the internal key x, with no scripts: the tweak is H(x)\nx = bytes.fromhex(\n    \"d6889cb081036e0faefa3a35157ad710\"\n    \"86b123b2b144b649798b494c300a961d\")\nprint(tagged_hash(\"TapTweak\", x).hex())\n# b86e7be8f39bab32a6f2c0443abbc210\n# f0edac0e2c53d501b36b64437d9c6c70",
        notes: &[
            l!("El hash «con etiqueta» mezcla el nombre del uso («TapTweak») para que un hash hecho para una cosa no valga para otra.", "The “tagged” hash mixes in the name of the use (“TapTweak”) so that a hash made for one thing is no good for another."),
            l!("Clave final = clave interna + ajuste·G. Quien conoce la clave interna puede firmar por la final.", "Final key = internal key + tweak·G. Whoever knows the internal key can sign for the final one."),
            l!("Las firmas son Schnorr (BIP 340): 64 bytes, y varias pueden sumarse en una sola.", "The signatures are Schnorr (BIP 340): 64 bytes, and several can be added into one."),
        ],
        lab: Lab::None, link: Some(("BIP 341", "https://github.com/bitcoin/bips/blob/master/bip-0341.mediawiki")),
        qs: &[
            Q { q: l!("Gastas una salida Taproot con una firma normal. ¿Qué ve el resto del mundo?", "You spend a Taproot output with a plain signature. What does the rest of the world see?"),
                options: [l!("Todos los programas posibles", "Every possible program"), l!("Una clave y una firma, como cualquier otro pago", "A key and a signature, like any other payment"), l!("El árbol entero", "The whole tree")], answer: 1,
                explain: l!("Los programas que no se usan no se publican nunca.", "Programs that are not used are never published.") },
            Q { q: l!("¿Para qué sirve la etiqueta de un hash etiquetado?", "What is the tag of a tagged hash for?"),
                options: [l!("Para hacerlo más rápido", "To make it faster"), l!("Para que no pueda reutilizarse en otro contexto", "So it cannot be reused in another context"), l!("Para comprimirlo", "To compress it")], answer: 1,
                explain: l!("Separa los usos: el mismo dato da hashes distintos según para qué sea.", "It separates uses: the same data gives different hashes depending on what it is for.") },
        ],
    },
    Lesson {
        id: "ordinals", era: "halving4",
        title: l!("Numerar cada satoshi", "Numbering every satoshi"),
        intro: l!("En 2023 alguien propuso numerar los satoshis por el orden en que se minaron. No cambia ninguna regla: es una forma de mirar la cadena. Con ella llegaron las inscripciones y bloques llenos como no se veían desde 2017.", "In 2023 someone proposed numbering satoshis in the order they were mined. It changes no rule: it is a way of looking at the chain. With it came inscriptions and blocks as full as had not been seen since 2017."),
        source: l!("Python 3 · el cálculo de la teoría de ordinales", "Python 3 · the calculation of ordinal theory"),
        code: "COIN = 100_000_000\n\ndef subsidy(height):\n    return 50 * COIN >> min(height // 210_000, 63)\n\ndef first_ordinal(height):\n    start, epoch = 0, 0\n    while (epoch + 1) * 210_000 <= height:\n        start += 210_000 * subsidy(epoch * 210_000)\n        epoch += 1\n    return start + (height - epoch * 210_000) * subsidy(height)\n\nprint(first_ordinal(0))          # 0\nprint(first_ordinal(1))          # 5000000000\nprint(first_ordinal(210_000))    # 1050000000000000\nprint(first_ordinal(840_000))    # 1968750000000000",
        notes: &[
            l!("El primer satoshi del bloque 1 es el número 5.000.000.000: los del génesis van delante.", "The first satoshi of block 1 is number 5,000,000,000: the genesis ones come first."),
            l!("Los nodos no saben nada de esto. Para Bitcoin un satoshi es igual a otro.", "Nodes know nothing of this. To Bitcoin one satoshi is the same as another."),
            l!("Las inscripciones guardan datos en el testigo de una transacción Taproot, donde el peso cuenta la cuarta parte.", "Inscriptions store data in the witness of a Taproot transaction, where weight counts a quarter."),
        ],
        lab: Lab::Ordinal, link: Some(("docs.ordinals.com", "https://docs.ordinals.com/")),
        qs: &[
            Q { q: l!("¿Qué regla de Bitcoin cambiaron los ordinales?", "Which Bitcoin rule did ordinals change?"),
                options: [l!("El límite de bloque", "The block limit"), l!("Ninguna: es una convención para numerar", "None: it is a numbering convention"), l!("La recompensa", "The reward")], answer: 1,
                explain: l!("Por eso no hizo falta ningún fork.", "That is why no fork was needed.") },
            Q { q: l!("¿Qué número lleva el primer satoshi del bloque 1?", "What number does the first satoshi of block 1 carry?"),
                options: [l!("1", "1"), l!("5.000.000.000", "5,000,000,000"), l!("21.000.000", "21,000,000")], answer: 1,
                explain: l!("Los 50 BTC del génesis ocupan del 0 al 4.999.999.999.", "The 50 BTC of the genesis take 0 to 4,999,999,999.") },
        ],
    },
    Lesson {
        id: "brc20", era: "halving4",
        title: l!("BRC-20: un token hecho de texto", "BRC-20: a token made of text"),
        intro: l!("En marzo de 2023 alguien con el seudónimo domo propuso un experimento: usar inscripciones para llevar la cuenta de un token. Nada de esto lo entiende un nodo de Bitcoin. Son tres pequeños textos JSON grabados en la cadena, y programas aparte que los leen todos para saber quién tiene qué. Su propia especificación avisa: «esto es solo un estándar experimental y divertido» y «no valdrán nada».", "In March 2023 someone under the pseudonym domo proposed an experiment: using inscriptions to keep track of a token. A Bitcoin node understands none of it. It is three small JSON texts written to the chain, and separate programs that read them all to know who owns what. Its own specification warns: “this is just a fun experimental standard” and “these will be worthless”."),
        source: l!("Especificación BRC-20 de domo · las tres operaciones, tal cual (JSON)", "domo's BRC-20 specification · the three operations, as written (JSON)"),
        code: "{ \"p\": \"brc-20\", \"op\": \"deploy\",\n  \"tick\": \"ordi\", \"max\": \"21000000\",\n  \"lim\": \"1000\" }\n\n{ \"p\": \"brc-20\", \"op\": \"mint\",\n  \"tick\": \"ordi\", \"amt\": \"1000\" }\n\n{ \"p\": \"brc-20\", \"op\": \"transfer\",\n  \"tick\": \"ordi\", \"amt\": \"100\" }",
        notes: &[
            l!("«deploy» crea el token: nombre de cuatro letras, cantidad máxima y cuánto se puede acuñar de una vez. «mint» acuña. Quien inscribe primero, acuña: por eso cada lanzamiento fue una carrera de miles de transacciones casi idénticas.", "“deploy” creates the token: a four-letter name, a maximum supply and how much one mint may take. “mint” mints. Whoever inscribes first, mints: which is why every launch was a race of thousands of nearly identical transactions."),
            l!("Cada operación es una inscripción, y una inscripción son dos transacciones: una que se compromete (commit) y otra que revela los datos (reveal).", "Every operation is an inscription, and an inscription is two transactions: one that commits and one that reveals the data."),
            l!("Transferir es peor. Primero inscribes «transfer» en tu propia dirección; después envías esa inscripción al destinatario. Cada inscripción de transferencia sirve una sola vez. En total, tres transacciones para mover un saldo.", "Transferring is worse. First you inscribe “transfer” to your own address; then you send that inscription to the recipient. Each transfer inscription can be used once. Three transactions in all to move a balance."),
            l!("El saldo no está en ninguna parte de Bitcoin. La especificación dice que se obtiene «agregando la actividad de todas estas funciones»: lo calcula un indexador fuera de la cadena. Si dos indexadores discrepan, ninguna regla de consenso decide cuál acierta.", "The balance is nowhere in Bitcoin. The specification says it is found “by aggregating all of these function's activity together”: an off-chain indexer computes it. If two indexers disagree, no consensus rule says which one is right."),
            l!("Los datos útiles son unos 50 bytes. Peter Todd lo midió: unas 50 unidades de peso de datos en una transacción de unas 600. Casi todo lo que se paga es el envoltorio.", "The useful data is about 50 bytes. Peter Todd measured it: roughly 50 weight units of data in a transaction of about 600. Nearly everything paid for is wrapping."),
            l!("Cada inscripción vive en una salida diminuta que todos los nodos deben guardar. Glassnode contó en septiembre de 2023 que el conjunto UTXO había crecido en 46,2 millones de salidas (+33,8 %) desde febrero, y que un solo token, «sats», era responsable de al menos 21 millones.", "Each inscription lives in a tiny output every node must keep. Glassnode counted in September 2023 that the UTXO set had grown by 46.2 million outputs (+33.8%) since February, and that a single token, “sats”, accounted for at least 21 million."),
            l!("El 7 de mayo de 2023, en plena fiebre, el bloque 788.695 llevó 6,70 BTC de comisiones: más que su subsidio de 6,25. No pasaba desde 2017. Para un minero, eso es ingreso.", "On 7 May 2023, at the height of the craze, block 788,695 carried 6.70 BTC in fees: more than its 6.25 subsidy. It had not happened since 2017. For a miner, that is income."),
            l!("La misma página de la especificación reconoce que hay diseños mejores. Las runas, de 2024, son la respuesta a estas ineficiencias: la entrada siguiente.", "The specification page itself admits that better designs exist. Runes, from 2024, are the answer to these inefficiencies: see the next entry."),
        ],
        lab: Lab::None, link: Some(("BRC-20 · domo", "https://domo-2.gitbook.io/brc-20-experiment/")),
        qs: &[
            Q { q: l!("¿Quién comprueba que no gastas más BRC-20 de los que tienes?", "Who checks that you do not spend more BRC-20 than you own?"),
                options: [l!("Los nodos de Bitcoin, como con los bitcoins", "Bitcoin nodes, as with bitcoins"), l!("Programas aparte (indexadores) que leen las inscripciones", "Separate programs (indexers) that read the inscriptions"), l!("Los mineros al construir el bloque", "Miners when they build the block")], answer: 1,
                explain: l!("Para un nodo, una inscripción «transfer» sin saldo es una transacción perfectamente válida. Solo el indexador la ignora.", "To a node, a “transfer” inscription with no balance behind it is a perfectly valid transaction. Only the indexer ignores it.") },
            Q { q: l!("¿Cuántas transacciones hacen falta para transferir un saldo BRC-20?", "How many transactions does it take to transfer a BRC-20 balance?"),
                options: [l!("Una", "One"), l!("Dos", "Two"), l!("Tres: commit, reveal y el envío de la inscripción", "Three: commit, reveal and sending the inscription")], answer: 2,
                explain: l!("Inscribir «transfer» ya son dos (commit y reveal), y luego hay que mandar esa inscripción al destinatario.", "Inscribing “transfer” is already two (commit and reveal), and then that inscription has to be sent to the recipient.") },
            Q { q: l!("¿Por qué molesta a quien tiene un nodo, aunque no use tokens?", "Why does it bother node operators, even those who use no tokens?"),
                options: [l!("Porque las salidas diminutas se quedan en el conjunto UTXO, que todo nodo guarda", "Because the tiny outputs stay in the UTXO set, which every node keeps"), l!("Porque cambia las reglas de consenso", "Because it changes the consensus rules"), l!("Porque los bloques pasan de 4 MB", "Because blocks exceed 4 MB")], answer: 0,
                explain: l!("Nada cambia en las reglas ni en el tamaño máximo. El coste es el de siempre: más datos que guardar y consultar en cada validación.", "Nothing changes in the rules or in the maximum size. The cost is the usual one: more data to store and look up on every validation.") },
        ],
    },
    Lesson {
        id: "runes", era: "halving4",
        title: l!("Runas: el token dentro de la UTXO", "Runes: the token inside the UTXO"),
        intro: l!("Casey Rodarmor, el autor de los ordinales, publicó la idea en septiembre de 2023, y empezó diciendo que no estaba seguro de que fuera buena: «los tokens fungibles son en un 99,9 % estafas y memes». Pero ya que iban a existir, propuso un diseño con poca huella en la cadena, como «reducción de daños» frente a BRC-20, que tiene «la consecuencia indeseable de la proliferación de UTXO». Se activó en el bloque 840.000, el del cuarto halving.", "Casey Rodarmor, the author of ordinals, published the idea in September 2023, and began by saying he was not sure it was a good one: “fungible tokens are 99.9% scams and memes”. But since they were going to exist, he proposed a design with a small on-chain footprint, as “harm reduction” compared with BRC-20, which has “the undesirable consequence of UTXO proliferation”. It went live at block 840,000, the fourth halving."),
        source: l!("docs.ordinals.com · forma de una piedra rúnica (esquema, no código ejecutable)", "docs.ordinals.com · shape of a runestone (outline, not runnable code)"),
        code: "# Una salida de la transaccion:\nOP_RETURN OP_13 <datos> <datos> ...\n\n# Dentro de los datos, los edictos:\n#   (id de la runa, cantidad, n.o de salida)\nedicto: (840000:1, 500, salida 1)\nedicto: (840000:1, 250, salida 2)\n\n# Lo que no se asigna va a la primera\n# salida que no sea OP_RETURN.",
        notes: &[
            l!("El saldo vive en la UTXO: «una UTXO puede contener cualquier cantidad de cualquier número de runas». Gastas la salida, mueves las runas. Es el mismo modelo que usa Bitcoin para sus propias monedas.", "The balance lives in the UTXO: “a UTXO can contain any amount of any number of runes”. Spend the output, move the runes. It is the same model Bitcoin uses for its own coins."),
            l!("El mensaje (la «piedra rúnica») va en una salida cuyo script empieza por OP_RETURN y OP_13. Una transacción lleva como mucho una.", "The message (the “runestone”) goes in an output whose script begins with OP_RETURN and OP_13. A transaction carries at most one."),
            l!("Una salida OP_RETURN no se puede gastar nunca, así que los nodos no la guardan en el conjunto UTXO. Ese es el arreglo principal frente a BRC-20: los datos quedan en el bloque, pero no en la memoria de trabajo de cada nodo.", "An OP_RETURN output can never be spent, so nodes do not keep it in the UTXO set. That is the main fix over BRC-20: the data stays in the block, but not in every node's working memory."),
            l!("Transferir es una sola transacción, sin commit ni reveal, y varios edictos pueden repartir varias runas a varias salidas a la vez.", "A transfer is a single transaction, with no commit or reveal, and several edicts can hand several runes to several outputs at once."),
            l!("Una piedra mal formada (un «cenotafio») quema las runas que entraban. Es deliberado: el protocolo prefiere destruirlas a adivinar qué quería decir un mensaje que no entiende.", "A malformed runestone (a “cenotaph”) burns the runes that came in. It is deliberate: the protocol would rather destroy them than guess what a message it does not understand meant."),
            l!("Los nodos siguen sin validar runas: hace falta un indexador para leer los saldos. Pero, como escribió su autor, el protocolo «no depende de datos fuera de la cadena»: todo lo que el indexador necesita está en los bloques.", "Nodes still do not validate runes: an indexer is needed to read balances. But, as its author wrote, the protocol “does not rely on off-chain data”: everything the indexer needs is in the blocks."),
            l!("El estreno fue una avalancha. El bloque 840.000 llevó 37,63 BTC de comisiones con un subsidio de 3,125; lo minó ViaBTC. El 20 de abril de 2024 las runas fueron el 57,7 % de las transacciones del día.", "The launch was an avalanche. Block 840,000 carried 37.63 BTC in fees against a 3.125 subsidy; ViaBTC mined it. On 20 April 2024 runes were 57.7% of the day's transactions."),
            l!("Y se apagó pronto: un mes después, el 20 de mayo, eran el 17,8 % de las transacciones y el 8,7 % de las comisiones (datos de Dune recogidos por CryptoSlate). Un minero no puede contar con estas olas: llegan y se van.", "And it faded fast: a month later, on 20 May, they were 17.8% of transactions and 8.7% of fees (Dune data reported by CryptoSlate). A miner cannot count on these waves: they come and go."),
        ],
        lab: Lab::None, link: Some(("docs.ordinals.com · Runes", "https://docs.ordinals.com/runes.html")),
        qs: &[
            Q { q: l!("¿Dónde está el saldo de una runa?", "Where is a rune balance held?"),
                options: [l!("En una inscripción JSON", "In a JSON inscription"), l!("En una UTXO, como los propios bitcoins", "In a UTXO, like bitcoins themselves"), l!("En una base de datos del emisor", "In a database run by the issuer")], answer: 1,
                explain: l!("Gastar la salida mueve las runas que contiene; los edictos dicen a qué salidas nuevas van.", "Spending the output moves the runes it holds; the edicts say which new outputs they go to.") },
            Q { q: l!("¿Por qué una salida OP_RETURN pesa menos a los nodos que una salida de inscripción?", "Why does an OP_RETURN output weigh less on nodes than an inscription output?"),
                options: [l!("Porque no ocupa sitio en el bloque", "Because it takes no room in the block"), l!("Porque nunca se puede gastar y no entra en el conjunto UTXO", "Because it can never be spent and stays out of the UTXO set"), l!("Porque no paga comisión", "Because it pays no fee")], answer: 1,
                explain: l!("Ocupa bloque y paga comisión como cualquier dato. La diferencia es que nadie tiene que tenerla a mano para validar gastos futuros.", "It takes block space and pays a fee like any data. The difference is that nobody has to keep it at hand to validate future spends.") },
            Q { q: l!("¿Qué decía su propio autor de los tokens fungibles?", "What did its own author say about fungible tokens?"),
                options: [l!("Que son el futuro de Bitcoin", "That they are Bitcoin's future"), l!("Que en un 99,9 % son estafas y memes", "That 99.9% of them are scams and memes"), l!("Que sustituirán a las comisiones", "That they will replace fees")], answer: 1,
                explain: l!("Lo propuso como reducción de daños: si van a existir de todos modos, que ensucien lo menos posible.", "He proposed it as harm reduction: if they are going to exist anyway, let them litter as little as possible.") },
        ],
    },
    Lesson {
        id: "spam", era: "fees",
        title: l!("¿Spam? Filtrar o cobrar", "Spam? Filter it or charge for it"),
        intro: l!("Casi nadie entre quienes desarrollan Bitcoin defiende llenar los bloques de imágenes y tokens. Pieter Wuille llamó a esa demanda de espacio «enormemente equivocada»; Luke Dashjr, directamente spam. Donde no hay acuerdo es en qué hacer. Unos quieren que los nodos se nieguen a retransmitir esas transacciones. Otros responden que eso no las detiene, solo las aparta de la vista, y que la única defensa real es la de siempre: el espacio es escaso y se paga. Bitcoin Core 30, en octubre de 2025, tomó partido con una opción de configuración.", "Almost nobody among those who develop Bitcoin defends filling blocks with images and tokens. Pieter Wuille called that demand for block space “grossly misguided”; Luke Dashjr, plainly spam. Where there is no agreement is on what to do. Some want nodes to refuse to relay those transactions. Others answer that this does not stop them, it only hides them, and that the one real defence is the usual one: space is scarce and paid for. Bitcoin Core 30, in October 2025, took sides with a configuration option."),
        source: l!("bitcoin.conf · la opción en disputa, con los valores de las notas de la versión 30.0", "bitcoin.conf · the disputed option, with the values from the 30.0 release notes"),
        code: "# Bitcoin Core 30.0: valor por defecto.\n# \"Efectivamente sin limite\": antes se\n# alcanza el tamano maximo de transaccion.\ndatacarriersize=100000\n\n# Para volver al limite que aplicaban\n# las versiones anteriores:\ndatacarriersize=83",
        notes: &[
            l!("La opción limita cuántos datos puede llevar un OP_RETURN para que tu nodo retransmita o mine la transacción. Es política del nodo, no consenso: un bloque que se la salte sigue siendo válido para todos.", "The option limits how much data an OP_RETURN may carry for your node to relay or mine the transaction. It is node policy, not consensus: a block that ignores it is still valid for everyone."),
            l!("El bando del filtro. Luke Dashjr, diciembre de 2023: las inscripciones «explotan una vulnerabilidad de Bitcoin Core para hacer spam en la cadena», porque disfrazan sus datos de código y esquivan ese límite. Se registró como CVE-2023-50428. Su cliente, Bitcoin Knots, las filtra, y el pool OCEAN ofreció plantillas con ese filtro.", "The filter side. Luke Dashjr, December 2023: inscriptions “are exploiting a vulnerability in Bitcoin Core to spam the blockchain”, because they disguise their data as code and dodge that limit. It was filed as CVE-2023-50428. His client, Bitcoin Knots, filters them, and the OCEAN pool offered templates with that filter."),
            l!("El bando de las comisiones. Peter Todd: «no hay forma de que los mineros ejecuten código que tira millones de dólares en comisiones». Si los nodos no retransmiten, quien paga manda la transacción directamente al minero: nacen canales privados que perjudican a los mineros pequeños.", "The fee side. Peter Todd: “there is no way miners are going to run code that throws away millions of dollars in fee revenue”. If nodes do not relay, the payer sends the transaction straight to the miner: private channels appear, and they hurt small miners."),
            l!("Wuille, enero de 2024: la demanda de espacio de muchas de esas transacciones es enormemente equivocada, «pero elegir no verlas es esconder la cabeza en la arena». La propuesta de filtrarlas en Core se cerró ese mes sin acuerdo.", "Wuille, January 2024: the demand for block space of many of those transactions is grossly misguided, “but choosing to not see them is burying your head in the sand”. The proposal to filter them in Core was closed that month without agreement."),
            l!("Greg Maxwell, mayo de 2025: un límite de política que los mineros ya se están saltando es «meramente una actuación». Antoine Poinsot, en el mismo hilo, matizó: estas reglas no frenan una demanda sostenida, pero sí pueden estorbar que nazca.", "Greg Maxwell, May 2025: a policy limit that miners are already bypassing is “merely performative”. Antoine Poinsot, in the same thread, added a nuance: these rules do not deter sustained demand, but they can be a barrier to it getting started."),
            l!("La declaración de Bitcoin Core de junio de 2025 dice las dos cosas a la vez: esto «no es aprobar ni consentir el uso para datos no financieros», sino aceptar que un sistema resistente a la censura se usará para cosas con las que no todos están de acuerdo.", "Bitcoin Core's statement of June 2025 says both things at once: this is “not endorsing or condoning non-financial data usage”, but accepting that a censorship-resistant system will be used for things not everyone agrees with."),
            l!("Quienes filtran llaman a lo suyo higiene; sus críticos, censura. Quienes no filtran llaman a lo suyo neutralidad; sus críticos, rendición. Lo que nadie discute es el mecanismo de fondo: un bloque tiene 4 millones de unidades de peso cada diez minutos, y quien quiera un trozo puja por él.", "Those who filter call it hygiene; their critics, censorship. Those who do not filter call it neutrality; their critics, surrender. What nobody disputes is the underlying mechanism: a block has 4 million weight units every ten minutes, and whoever wants a piece bids for it."),
            l!("Es la idea con la que empezó este juego. Hashcash, 1997: no hace falta juzgar el mensaje si enviarlo cuesta.", "It is the idea this game began with. Hashcash, 1997: there is no need to judge the message if sending it costs something."),
        ],
        lab: Lab::None, link: Some(("Bitcoin Core 30.0 · notas de versión", "https://bitcoincore.org/en/releases/30.0/")),
        qs: &[
            Q { q: l!("Tu nodo filtra una transacción y un minero la incluye en un bloque. ¿Qué hace tu nodo con ese bloque?", "Your node filters a transaction and a miner includes it in a block. What does your node do with that block?"),
                options: [l!("Lo rechaza", "It rejects it"), l!("Lo acepta: el filtro es política, no consenso", "It accepts it: the filter is policy, not consensus"), l!("Lo acepta, pero borra esa transacción", "It accepts it, but deletes that transaction")], answer: 1,
                explain: l!("La política decide qué retransmites y qué minas tú. Qué es un bloque válido lo decide el consenso, y es igual para todos.", "Policy decides what you relay and what you mine. What a valid block is belongs to consensus, the same for everyone.") },
            Q { q: l!("¿En qué coinciden los dos bandos?", "What do both sides agree on?"),
                options: [l!("En que los filtros funcionan", "That filters work"), l!("En que ese uso del espacio es, como poco, indeseable", "That this use of block space is, at the least, unwanted"), l!("En que hay que subir el tamaño del bloque", "That the block size must be raised")], answer: 1,
                explain: l!("El desacuerdo no es sobre el diagnóstico, sino sobre el remedio: filtrar en los nodos o dejar que decida el precio del espacio.", "The disagreement is not about the diagnosis but about the remedy: filtering at the nodes, or letting the price of space decide.") },
            Q { q: l!("Según quienes se oponen al filtro, ¿qué pasa si los nodos dejan de retransmitir transacciones que los mineros sí aceptan?", "According to those against filtering, what happens if nodes stop relaying transactions that miners do accept?"),
                options: [l!("Desaparecen", "They disappear"), l!("Llegan al minero por canales privados, lo que favorece a los pools grandes", "They reach the miner through private channels, which favours big pools"), l!("Pagan menos comisión", "They pay a lower fee")], answer: 1,
                explain: l!("Un pool grande puede montar su propia ventanilla y cobrar esas comisiones; un minero pequeño no. El filtro acabaría centralizando.", "A big pool can open its own counter and collect those fees; a small miner cannot. The filter would end up centralising.") },
        ],
    },
    Lesson {
        id: "subsat", era: "fees",
        title: l!("La décima de satoshi", "A tenth of a satoshi"),
        intro: l!("Durante años el mínimo para que un nodo retransmitiera una transacción fue 1 satoshi por byte virtual. Nunca fue una regla de consenso: era un valor por defecto. En 2025 sobraba tanto espacio en los bloques que los mineros empezaron a aceptar menos, y el programa acabó siguiendo a los mineros. Estas son las tres líneas que cambiaron.", "For years the minimum for a node to relay a transaction was 1 satoshi per virtual byte. It was never a consensus rule: it was a default. In 2025 there was so much room to spare in blocks that miners began accepting less, and the software ended up following the miners. These are the three lines that changed."),
        source: l!("bitcoin.conf · valores por defecto de Bitcoin Core 29.1 y 30.0 (en BTC por kvB)", "bitcoin.conf · Bitcoin Core 29.1 and 30.0 defaults (in BTC per kvB)"),
        code: "# Desde Bitcoin Core 29.1 (4 sep 2025)\nminrelaytxfee=0.000001\n#   = 0,1 sat/vB  (antes 1 sat/vB)\nincrementalrelayfee=0.000001\n#   = 0,1 sat/vB  (antes 1 sat/vB)\nblockmintxfee=0.00000001\n#   = 0,001 sat/vB (antes 1 sat/vB)",
        notes: &[
            l!("«minrelaytxfee» es lo mínimo que debe pagar una transacción para que tu nodo la acepte y la pase a otros. Baja a la décima parte. «incrementalrelayfee» es lo que hay que añadir para sustituir una transacción por otra.", "“minrelaytxfee” is the least a transaction must pay for your node to accept it and pass it on. It falls to a tenth. “incrementalrelayfee” is what must be added to replace one transaction with another."),
            l!("«blockmintxfee» es lo mínimo que tu nodo mete en una plantilla de bloque. Baja mil veces: el minero ya casi no descarta nada por barato.", "“blockmintxfee” is the least your node puts into a block template. It falls a thousandfold: the miner now discards almost nothing for being cheap."),
            l!("Fueron los pools los que se movieron primero, en julio de 2025. La propuesta de cambio en Core lo dice sin rodeos: los mineros («algunos dicen que hasta el 85 %») «están eligiendo minar estas transacciones de comisión baja en vez de dejar espacio del bloque sin llenar».", "The pools moved first, in July 2025. The pull request in Core says it plainly: miners (“some say up to 85%”) “are choosing to mine these low feerate transactions instead of leaving block space unfilled”."),
            l!("Un nodo que no retransmite lo que los mineros sí minan no protege a nadie: solo ve peor. No sabe qué habrá en el próximo bloque, estima mal las comisiones y valida los bloques más despacio.", "A node that does not relay what miners do mine protects nobody: it just sees worse. It does not know what the next block will hold, estimates fees badly and validates blocks more slowly."),
            l!("El motivo de fondo son las cifras. Según Crypto Briefing, todas las comisiones de 2024 sumaron unos 15.200 BTC; las de 2025, 1.720; las de 2026, hasta mediados de noviembre, 912. Menos del 1 % de lo que ingresan los mineros.", "The underlying reason is the figures. According to Crypto Briefing, all the fees of 2024 came to about 15,200 BTC; those of 2025, 1,720; those of 2026, up to mid-November, 912. Under 1% of what miners take in."),
            l!("En abril de 2026 las comisiones fueron el 0,52 % del ingreso minero, el mínimo en diez años (Glassnode). «Bitcoin estaba por debajo de 400 dólares la última vez que la proporción fue tan baja.»", "In April 2026 fees were 0.52% of miner revenue, a ten-year low (Glassnode). “Bitcoin was below $400 the last time fee share was this low.”"),
            l!("Y sin embargo los bloques volvieron a llenarse. En junio de 2026 hubo más de 820.000 transacciones al día, el máximo en dos años; cerca del 80 % movían menos de 0,01 BTC. Cuando el suelo baja, aparece demanda que antes no pagaba la entrada: runas, inscripciones, consolidaciones.", "And yet blocks filled up again. In June 2026 there were more than 820,000 transactions a day, a two-year high; about 80% moved less than 0.01 BTC. When the floor drops, demand shows up that would not pay the entrance fee before: runes, inscriptions, consolidations."),
            l!("La primera runa, UNCOMMON•GOODS, quedó escrita en el propio protocolo con una acuñación abierta desde el bloque 840.000 hasta el 1.050.000: cuatro años enteros, de halving a halving, para quien quiera pagar la comisión.", "The first rune, UNCOMMON•GOODS, was written into the protocol itself with an open mint from block 840,000 to block 1,050,000: four whole years, from halving to halving, for anyone willing to pay the fee."),
            l!("Bloques llenos y comisiones mínimas no se contradicen. El precio del espacio lo pone la cola: si todo lo que espera cabe en el siguiente bloque, nadie tiene que pujar.", "Full blocks and minimal fees do not contradict each other. The price of space is set by the queue: if everything waiting fits in the next block, nobody has to bid."),
        ],
        lab: Lab::None, link: Some(("Bitcoin Core 29.1 · notas de versión", "https://bitcoincore.org/en/releases/29.1/")),
        qs: &[
            Q { q: l!("¿Qué tipo de cambio fue bajar el mínimo a 0,1 sat/vB?", "What kind of change was lowering the minimum to 0.1 sat/vB?"),
                options: [l!("Un soft fork", "A soft fork"), l!("Un valor por defecto del nodo: política, no consenso", "A node default: policy, not consensus"), l!("Un hard fork", "A hard fork")], answer: 1,
                explain: l!("Una transacción de 0,1 sat/vB siempre fue válida en un bloque. Lo que cambió es si tu nodo la retransmite sin que se lo pidas.", "A 0.1 sat/vB transaction was always valid in a block. What changed is whether your node relays it unasked.") },
            Q { q: l!("¿Quién se movió primero?", "Who moved first?"),
                options: [l!("Los mineros, por no dejar bloques a medio llenar", "Miners, rather than leave blocks half empty"), l!("Los desarrolladores de Core", "The Core developers"), l!("Los exchanges", "The exchanges")], answer: 0,
                explain: l!("El programa cambió sus valores cuando la mayor parte del hash ya minaba esas transacciones.", "The software changed its defaults when most of the hash rate was already mining those transactions.") },
            Q { q: l!("Los bloques van llenos y las comisiones están en mínimos. ¿Cómo es posible?", "Blocks are full and fees are at record lows. How can that be?"),
                options: [l!("Es un error de los exploradores", "It is an explorer bug"), l!("Lo que espera cabe en el siguiente bloque, así que nadie puja", "What is waiting fits in the next block, so nobody bids"), l!("Los mineros devuelven las comisiones", "Miners refund the fees")], answer: 1,
                explain: l!("La comisión es una subasta por entrar antes. Sin cola no hay subasta, aunque el bloque salga lleno.", "The fee is an auction to get in sooner. With no queue there is no auction, even if the block comes out full.") },
        ],
    },
    Lesson {
        id: "corework", era: "fees",
        title: l!("Lo que mejoró mientras discutían", "What improved while they argued"),
        intro: l!("De 2024 a 2026 las noticias de Bitcoin fueron el spam, los filtros y el precio. Mientras tanto, el programa que ejecuta la mayoría de los nodos publicó seis versiones. Ninguna cambió una sola regla de consenso: la última vez fue Taproot, en 2021. Todo lo que sigue es cómo viajan las transacciones, cómo se eligen para un bloque y cómo habla el nodo con el minero.", "From 2024 to 2026 the Bitcoin news was spam, filters and the price. Meanwhile the software most nodes run shipped six releases. None changed a single consensus rule: the last time was Taproot, in 2021. Everything below is about how transactions travel, how they are chosen for a block and how the node talks to the miner."),
        source: l!("bitcoincore.org · notas de versión (resumen, no código)", "bitcoincore.org · release notes (summary, not code)"),
        code: "28.0  2 oct 2024   testnet4, TRUC, 1p1c, P2A\n29.0  14 abr 2025  polvo efimero, RBF total\n29.1  4 sep 2025   minimo 0,1 sat/vB\n30.0  10 oct 2025  OP_RETURN, IPC de mineria\n31.0  19 abr 2026  cluster mempool\n32.1  27 oct 2026  estimador por mempool",
        notes: &[
            l!("28.0: retransmisión de paquetes «un padre, un hijo» (1p1c) y transacciones TRUC. Un hijo puede pagar la comisión de su padre aunque el padre, solo, no llegue al mínimo. Es lo que necesita Lightning para cerrar canales cuando las comisiones suben de golpe.", "28.0: “one parent, one child” (1p1c) package relay and TRUC transactions. A child can pay its parent's fee even if the parent alone is below the minimum. It is what Lightning needs to close channels when fees jump."),
            l!("29.0: el reemplazo por comisión (RBF) queda siempre activo: una transacción sin confirmar se puede sustituir por otra que pague más. Para un minero es sencillo: gana la que más paga.", "29.0: replace-by-fee is always on: an unconfirmed transaction can be replaced by one paying more. For a miner it is simple: the one that pays more wins."),
            l!("30.0: además del cambio en OP_RETURN, desaparece el monedero antiguo (ya no se puede crear ni cargar) y llega una interfaz experimental para que un programa externo pida plantillas de bloque al nodo. Es la pieza que necesita Stratum V2 para que el minero, y no el pool, elija las transacciones.", "30.0: besides the OP_RETURN change, the legacy wallet is gone (it can no longer be created or loaded) and an experimental interface arrives for an external program to request block templates from the node. It is the piece Stratum V2 needs for the miner, not the pool, to choose the transactions."),
            l!("31.0: «cluster mempool». La mempool agrupa las transacciones que dependen unas de otras (hasta 64 por grupo) y las ordena por lo que pagan en conjunto. La plantilla del minero se acerca más a la mejor posible, y decidir si una sustitución compensa deja de ser una regla a ojo.", "31.0: “cluster mempool”. The mempool groups transactions that depend on one another (up to 64 per cluster) and orders them by what they pay together. The miner's template gets closer to the best possible one, and deciding whether a replacement is worth it stops being a rule of thumb."),
            l!("31.0 también permite emitir tus transacciones solo por Tor o I2P («-privatebroadcast»), para que nadie relacione la transacción con tu dirección IP.", "31.0 also lets you broadcast your transactions only over Tor or I2P (“-privatebroadcast”), so nobody can link the transaction to your IP address."),
            l!("32.1: estimador de comisiones basado en la mempool, hasta 200 conexiones en vez de 125 y un índice de transacciones de menos de la mitad de tamaño. Sus notas admiten que la 32.0 «nunca llegó a anunciarse ni publicarse del todo» por problemas de última hora.", "32.1: a mempool-based fee estimator, up to 200 connections instead of 125 and a transaction index less than half the size. Its notes admit that 32.0 “was never fully announced or released” because of last-minute issues."),
            l!("Nada de esto salió en los titulares, y casi todo beneficia a quien mina: plantillas mejores, bloques que se validan antes y menos sorpresas con las comisiones.", "None of this made headlines, and nearly all of it benefits whoever mines: better templates, blocks that validate sooner and fewer surprises with fees."),
        ],
        lab: Lab::None, link: Some(("Bitcoin Core · versiones", "https://bitcoincore.org/en/releases/")),
        qs: &[
            Q { q: l!("¿Cuántas reglas de consenso cambiaron estas seis versiones?", "How many consensus rules did these six releases change?"),
                options: [l!("Ninguna", "None"), l!("Una por versión", "One per release"), l!("Dos: OP_RETURN y la comisión mínima", "Two: OP_RETURN and the minimum fee")], answer: 0,
                explain: l!("OP_RETURN y la comisión mínima son política del nodo. Qué bloque es válido sigue igual desde Taproot.", "OP_RETURN and the minimum fee are node policy. Which block is valid is unchanged since Taproot.") },
            Q { q: l!("¿Qué gana un minero con el «cluster mempool»?", "What does a miner gain from “cluster mempool”?"),
                options: [l!("Bloques más grandes", "Bigger blocks"), l!("Plantillas más cercanas a la que más comisiones da", "Templates closer to the one that pays the most fees"), l!("Un subsidio mayor", "A larger subsidy")], answer: 1,
                explain: l!("Ordena las transacciones por lo que pagan en grupo, contando las que dependen de otras.", "It orders transactions by what they pay as a group, counting the ones that depend on others.") },
        ],
    },
    Lesson {
        id: "bip110", era: "fees",
        title: l!("BIP-110: el filtro en las reglas", "BIP-110: the filter in the rules"),
        intro: l!("Filtrar en tu nodo es política: decides qué retransmites. BIP-110 quiso ir un paso más allá y convertir el filtro en regla de consenso durante un año: un bloque con ciertos datos sería inválido. Lo firmó un seudónimo, Dathon Ohm, en octubre de 2025, y lo implementó Bitcoin Knots, el programa que mantiene Luke Dashjr. Sus partidarios lo llamaban filtro contra el spam; sus críticos, censura. Esto es lo que proponía, y lo que pasó el 8 de agosto de 2026.", "Filtering on your node is policy: you decide what you relay. BIP-110 tried to go one step further and turn the filter into a consensus rule for a year: a block with certain data would be invalid. It was signed by a pseudonym, Dathon Ohm, in October 2025, and implemented by Bitcoin Knots, the software Luke Dashjr maintains. Its supporters called it a spam filter; its critics, censorship. This is what it proposed, and what happened on 8 August 2026."),
        source: l!("BIP-110 · «Reduced Data Temporary Softfork» (resumen de sus reglas, no código)", "BIP-110 · “Reduced Data Temporary Softfork” (summary of its rules, not code)"),
        code: "# En salidas nuevas, durante 52.416 bloques\nscriptPubKey        <= 34 bytes\nOP_RETURN           <= 83 bytes\ndato o testigo      <= 256 bytes\nannex de Taproot    prohibido\nOP_SUCCESS          prohibido\nOP_IF en tapscript  prohibido\n\n# Activacion\nbit 4 · 55 % · 1.109 de 2.016 bloques\nsenal obligatoria desde el 961.632",
        notes: &[
            l!("Las reglas no señalan a nadie: limitan tamaños y funciones del lenguaje de scripts. Por eso «censura» es la palabra de sus críticos, no un hecho. Pero el efecto buscado era el mismo que el del filtro: que inscripciones y tokens no cupieran.", "The rules single nobody out: they limit sizes and features of the script language. That is why “censorship” is its critics' word, not a fact. But the intended effect was the filter's: that inscriptions and tokens would not fit."),
            l!("El coste era romper cosas legítimas que usan esas mismas funciones, y hacerlo por consenso. Adam Back lo llamó un intento de imponer cambios para los que no hay acuerdo.", "The cost was breaking legitimate things that use those same features, and doing it by consensus. Adam Back called it an attempt to push changes there is no agreement for."),
            l!("Knots creció mucho en nodos: de alrededor del 1 % en 2024 a un 25 % en septiembre de 2025, según Coin Dance (21 % en agosto de 2026). Pero un nodo es fácil de montar, y diez nodos en la misma nube cuentan como diez.", "Knots grew a lot in nodes: from around 1% in 2024 to 25% in September 2025, according to Coin Dance (21% in August 2026). But a node is easy to spin up, and ten nodes in the same cloud count as ten."),
            l!("Lo que no creció fue el hash. La señal de los mineros nunca pasó del 2,53 %: 51 bloques de 2.016, todos del pool OCEAN. Hacía falta el 55 %.", "What did not grow was hash rate. Miner signalling never passed 2.53%: 51 blocks out of 2,016, all from the OCEAN pool. It needed 55%."),
            l!("El texto hacía obligatoria la señal desde el bloque 961.632. Ese bloque lo minó AntPool, sin señal. Los nodos de Knots que aplicaban la regla lo rechazaron y se quedaron en su propia rama, que se paró a los pocos bloques. La cadena de Bitcoin no sufrió ninguna reorganización.", "The text made signalling mandatory from block 961,632. That block was mined by AntPool, without the signal. The Knots nodes enforcing the rule rejected it and were left on their own branch, which stalled within a few blocks. The Bitcoin chain suffered no reorganisation."),
            l!("Tres días antes, Dashjr había escrito: «Si BIP110 no sale adelante, la única opción es un cambio de prueba de trabajo». El 30 de agosto Knots pasó a BLAKE2b. Sus notas de versión describen el 8 de agosto como «el mayor ataque a la red Bitcoin hasta la fecha»; para el resto de la red fue un sábado normal.", "Three days earlier, Dashjr had written: “If BIP110 doesn't pan out, the only option is a PoW change.” On 30 August Knots moved to BLAKE2b. Its release notes describe 8 August as “the biggest attack on the Bitcoin network to date”; for the rest of the network it was an ordinary Saturday."),
            l!("Cambiar la prueba de trabajo es dejar de ser Bitcoin para todo el que no te siga: otra cadena, que ningún ASIC de SHA-256 puede minar. Según Decrypt, Dashjr fue apartado como editor de BIP el 10 de agosto.", "Changing the proof of work means ceasing to be Bitcoin for everyone who does not follow: another chain, which no SHA-256 ASIC can mine. According to Decrypt, Dashjr was removed as a BIP editor on 10 August."),
            l!("La lección es la del capítulo de la guerra del tamaño del bloque, al revés. En 2017 la mayoría del hash no pudo imponer un cambio a los nodos. En 2026 una minoría de nodos no pudo imponérselo al hash. Hacen falta los dos.", "The lesson is that of the block size war chapter, reversed. In 2017 most of the hash rate could not force a change on the nodes. In 2026 a minority of nodes could not force one on the hash rate. It takes both."),
        ],
        lab: Lab::None, link: Some(("BIP-110", "https://github.com/bitcoin/bips/blob/master/bip-0110.mediawiki")),
        qs: &[
            Q { q: l!("¿En qué se diferencia BIP-110 de filtrar en tu nodo?", "How does BIP-110 differ from filtering on your node?"),
                options: [l!("En nada", "It does not"), l!("El filtro decide qué retransmites; BIP-110 declaraba inválidos los bloques", "The filter decides what you relay; BIP-110 declared blocks invalid"), l!("BIP-110 solo afectaba a los monederos", "BIP-110 only affected wallets")], answer: 1,
                explain: l!("Política contra consenso. Con la primera sigues en la misma cadena que todos; con la segunda, solo si los demás te siguen.", "Policy versus consensus. With the first you stay on the same chain as everyone; with the second, only if the others follow.") },
            Q { q: l!("Knots llegó a rondar el 25 % de los nodos y BIP-110 fracasó. ¿Por qué?", "Knots reached around 25% of nodes and BIP-110 failed. Why?"),
                options: [l!("Porque los bloques los producen los mineros, y no pasó del 2,5 % del hash", "Because blocks are produced by miners, and it never passed 2.5% of the hash rate"), l!("Porque los exchanges lo prohibieron", "Because exchanges banned it"), l!("Porque tenía un fallo de programación", "Because it had a bug")], answer: 0,
                explain: l!("Una cadena sin hash no produce bloques. Los nodos pueden rechazar los bloques ajenos, pero no fabricar los propios.", "A chain without hash rate produces no blocks. Nodes can reject other people's blocks, but cannot make their own.") },
            Q { q: l!("¿Qué supone cambiar la prueba de trabajo?", "What does changing the proof of work mean?"),
                options: [l!("Una actualización compatible", "A compatible upgrade"), l!("Otra cadena: las máquinas de Bitcoin no pueden minarla", "Another chain: Bitcoin machines cannot mine it"), l!("Bloques más rápidos", "Faster blocks")], answer: 1,
                explain: l!("Es un hard fork. Quien no cambie de programa ni siquiera ve esos bloques como válidos.", "It is a hard fork. Whoever does not change software does not even see those blocks as valid.") },
        ],
    },
    Lesson {
        id: "mara", era: "fees",
        title: l!("MARA: un pool, cuatro polémicas", "MARA: one pool, four controversies"),
        intro: l!("Marathon (hoy MARA) es una de las mayores mineras cotizadas, con pool propio. Su historia sirve de resumen de todo lo que un pool puede decidir por su cuenta: qué deja fuera, qué deja entrar, cuánto cobra y qué hace con lo que mina. Y de lo único que no puede decidir: qué es un bloque válido.", "Marathon (now MARA) is one of the largest listed miners, with a pool of its own. Its story sums up everything a pool can decide by itself: what it leaves out, what it lets in, what it charges and what it does with what it mines. And the one thing it cannot decide: what a valid block is."),
        source: l!("Bloque 809.478, 27 de septiembre de 2023 (esquema del fallo, no código)", "Block 809,478, 27 September 2023 (outline of the fault, not code)"),
        code: "# Bloque 809.478 de MARA: INVALIDO\n\n  posicion n:    tx A\n                 gasta una salida de tx B\n  posicion n+k:  tx B\n\n# Regla de consenso: en un bloque, una\n# transaccion solo puede gastar salidas\n# que ya existen. B debia ir antes que A.",
        notes: &[
            l!("2021, filtrar. En mayo MARA minó un bloque «conforme con la OFAC», dejando fuera transacciones de direcciones sancionadas por Estados Unidos. La reacción fue tal que a finales de mes anunció, según se publicó, que dejaba de filtrar y validaría como los demás mineros.", "2021, filtering. In May MARA mined an “OFAC-compliant” block, leaving out transactions from addresses sanctioned by the United States. The backlash was such that at the end of the month it announced, according to reports, that it would stop filtering and validate like other miners."),
            l!("2023, un bloque inválido. El 27 de septiembre su bloque 809.478 ordenó mal dos transacciones. Todos los nodos lo rechazaron, y el bloque válido de esa altura lo minó Foundry. MARA lo atribuyó a un fallo en un experimento. Da igual el tamaño del minero: la recompensa de un bloque inválido es cero.", "2023, an invalid block. On 27 September its block 809,478 put two transactions in the wrong order. Every node rejected it, and the valid block at that height was mined by Foundry. MARA blamed a bug in an experiment. The miner's size does not matter: the reward of an invalid block is zero."),
            l!("2024, dejar entrar. En febrero abrió Slipstream, una ventanilla para enviarle directamente transacciones grandes o «no estándar», de las que los nodos no retransmiten. En marzo minó así un bloque de 3,99 MB ocupado por una sola inscripción. Es justo el canal privado del que avisan quienes se oponen a los filtros.", "2024, letting in. In February it opened Slipstream, a counter for sending it large or “non-standard” transactions directly, the kind nodes do not relay. In March it mined that way a 3.99 MB block taken up by a single inscription. It is exactly the private channel that opponents of filters warn about."),
            l!("2025, cobrar menos. En julio estuvo entre los primeros pools en minar transacciones por debajo de 1 sat/vB. Dos meses después, Bitcoin Core bajó su mínimo.", "2025, charging less. In July it was among the first pools to mine transactions below 1 sat/vB. Two months later, Bitcoin Core lowered its minimum."),
            l!("2026, vender. Según CoinDesk, en el primer trimestre vendió 20.880 BTC, unos 1.500 millones de dólares, para recomprar deuda; recortó plantilla y anunció que hasta el 90 % de su capacidad propia podría pasar a centros de datos de inteligencia artificial.", "2026, selling. According to CoinDesk, in the first quarter it sold 20,880 BTC, about 1.5 billion dollars, to buy back debt; it cut staff and said up to 90% of its own capacity could move to artificial intelligence data centres."),
            l!("En octubre de 2026 Peter Todd, uno de los desarrolladores más contrarios a los filtros, se incorporó a la fundación de MARA para llevar Slipstream.", "In October 2026 Peter Todd, one of the developers most opposed to filters, joined MARA's foundation to lead Slipstream."),
            l!("Filtrar en 2021 y aceptarlo todo en 2024 son la misma libertad: el minero elige qué mete en su bloque. Ninguna de las dos cosas cambió una regla. La que sí es una regla la aprendió en 2023.", "Filtering in 2021 and accepting everything in 2024 are the same freedom: the miner chooses what goes into its block. Neither changed a rule. The one that is a rule, it learned in 2023."),
        ],
        lab: Lab::None, link: Some(("b10c · el bloque inválido 809.478", "https://b10c.me/observations/07-invalid-block-809478")),
        qs: &[
            Q { q: l!("¿Qué le pasó al bloque 809.478 de MARA?", "What happened to MARA's block 809,478?"),
                options: [l!("Se aceptó por ser de un minero grande", "It was accepted for coming from a big miner"), l!("Todos los nodos lo rechazaron y no cobró nada", "Every node rejected it and it earned nothing"), l!("Se corrigió después", "It was fixed afterwards")], answer: 1,
                explain: l!("Un bloque no se arregla: o cumple las reglas o no existe. Otro minero encontró el bloque válido de esa altura.", "A block is not fixed: it either follows the rules or does not exist. Another miner found the valid block at that height.") },
            Q { q: l!("¿Qué tienen en común filtrar transacciones y aceptar las «no estándar»?", "What do filtering transactions and accepting “non-standard” ones have in common?"),
                options: [l!("Las dos son decisiones del minero, no reglas de consenso", "Both are the miner's decisions, not consensus rules"), l!("Las dos invalidan el bloque", "Both make the block invalid"), l!("Las dos necesitan un soft fork", "Both need a soft fork")], answer: 0,
                explain: l!("El minero elige el contenido de su bloque entre todo lo que es válido.", "The miner chooses the content of its block from everything that is valid.") },
        ],
    },
    Lesson {
        id: "quantum", era: "fees",
        title: l!("Cuántica: qué se rompe y cómo se arregla", "Quantum: what breaks and how it gets fixed"),
        intro: l!("Un ordenador cuántico lo bastante grande podría, con el algoritmo de Shor, calcular una clave privada a partir de su clave pública. Eso rompería las firmas de Bitcoin, no su minería: a SHA-256 solo le afecta un atajo mucho menor. No se ha demostrado ese ataque. Los avisos de diciembre de 2026 sobre criptografía no prueban que Bitcoin ya esté roto: presentar esa conclusión como un hecho es FUD. Conviene separar tres cosas: qué está expuesto, cuánto falta y qué se propone hacer.", "A large enough quantum computer could, with Shor's algorithm, work out a private key from its public key. That would break Bitcoin's signatures, not its mining: SHA-256 is only affected by a far smaller shortcut. That attack has not been demonstrated. The December 2026 cryptography warnings do not prove that Bitcoin is already broken: presenting that conclusion as fact is FUD. It helps to separate three things: what is exposed, how far off it is and what is being proposed."),
        source: l!("Dos formas de salida: Taproot y BIP-360 (borrador) · esquema", "Two output shapes: Taproot and BIP-360 (draft) · outline"),
        code: "# Taproot (2021) · direcciones bc1p\nOP_1 <clave publica, 32 bytes>\n#   la clave esta a la vista\n#   desde que recibes\n\n# BIP-360, P2MR (borrador) · bc1z\nOP_2 <raiz Merkle, 32 bytes>\n#   solo un hash: no hay clave\n#   que atacar hasta que gastas",
        notes: &[
            l!("Qué está expuesto. Para atacar hace falta la clave pública. Está a la vista para siempre en las salidas antiguas P2PK (las de 2009 y 2010, las de Satoshi entre ellas), en toda dirección reutilizada y en Taproot. BIP-361 calcula que más del 34 % de los bitcoin han revelado su clave en la cadena; otras estimaciones hablan de unos 6 millones de BTC.", "What is exposed. An attack needs the public key. It is visible forever in old P2PK outputs (those of 2009 and 2010, Satoshi's among them), in every reused address and in Taproot. BIP-361 reckons that over 34% of all bitcoin have revealed their key on-chain; other estimates speak of about 6 million BTC."),
            l!("Qué no. Una dirección con hash (las que empiezan por 1, 3 o bc1q) solo enseña el hash de la clave. La clave aparece cuando gastas, y solo queda expuesta el rato que la transacción espera en la mempool. Reutilizar la dirección convierte ese rato en para siempre. Por eso no reutilizar es la defensa que ya tienes.", "What is not. A hashed address (those starting with 1, 3 or bc1q) shows only the hash of the key. The key appears when you spend, and is exposed only while the transaction waits in the mempool. Reusing the address turns that while into forever. That is why not reusing is the defence you already have."),
            l!("Cuánto falta. Google estimó en marzo de 2026 que romper una clave de 256 bits exigiría unos 1.200 a 1.450 cúbits lógicos, menos de medio millón de cúbits físicos: veinte veces menos que los cálculos anteriores. Las máquinas reales tenían a finales de 2026 decenas de cúbits lógicos. Con Shor, en hardware de verdad, solo se han factorizado números como 21.", "How far off. Google estimated in March 2026 that breaking a 256-bit key would take about 1,200 to 1,450 logical qubits, under half a million physical ones: twenty times fewer than earlier estimates. Real machines in late 2026 had tens of logical qubits. With Shor, on real hardware, only numbers like 21 have been factored."),
            l!("Nadie sabe la fecha, y quien dice saberla exagera en un sentido o en otro. Adam Back hablaba en 2025 de veinte a cuarenta años; Vitalik Buterin, de un 20 % de probabilidad antes de 2030. Lo sensato no es acertar el año, sino tener la salida preparada antes.", "Nobody knows the date, and whoever claims to is exaggerating one way or the other. Adam Back spoke in 2025 of twenty to forty years; Vitalik Buterin, of a 20% chance before 2030. The sensible thing is not to guess the year but to have the exit ready beforehand."),
            l!("Solución 1, esconder la clave: BIP-360 (P2MR). Es Taproot sin la clave a la vista. No añade ninguna firma nueva y solo protege de la exposición larga, pero es un cambio pequeño.", "Solution 1, hide the key: BIP-360 (P2MR). It is Taproot without the key in plain sight. It adds no new signature and only protects against long exposure, but it is a small change."),
            l!("Solución 2, firmas poscuánticas. El problema es el tamaño: una firma Schnorr ocupa 64 bytes; ML-DSA, unos 2.420; SLH-DSA, unos 7.856. Las basadas en hash que estudia Blockstream bajan a 324. En un bloque de tamaño fijo, firmas más grandes son menos transacciones y comisiones más caras.", "Solution 2, post-quantum signatures. The problem is size: a Schnorr signature takes 64 bytes; ML-DSA, about 2,420; SLH-DSA, about 7,856. The hash-based ones Blockstream is studying come down to 324. In a block of fixed size, bigger signatures mean fewer transactions and dearer fees."),
            l!("Solución 3, qué hacer con quien no migre. BIP-361 propone dejar de aceptar las firmas antiguas pasado un plazo, lo que congelaría esas monedas: «las monedas recuperadas con un ordenador cuántico solo hacen que las de los demás valgan menos». Sus críticos responden que congelar monedas ajenas es confiscar. Otra propuesta, Hourglass, solo limitaría cuántas se pueden mover por bloque. Es la parte sin acuerdo.", "Solution 3, what to do with those who do not migrate. BIP-361 proposes to stop accepting the old signatures after a deadline, which would freeze those coins: “quantum recovered coins only make everyone else's coins worth less”. Its critics answer that freezing other people's coins is confiscation. Another proposal, Hourglass, would only limit how many can move per block. This is the part with no agreement."),
            l!("Cuál es la mejor. La que más apoyo reúne es la menos dramática: añadir primero la opción y dejar que cada uno migre. El 3 de diciembre de 2026 nueve colaboradores de Core hicieron de las firmas poscuánticas su máxima prioridad, con borradores para enero de 2027 y preferencia por un esquema basado en hash, que solo depende de funciones en las que Bitcoin ya confía. El informe de Chaincode calcula unos dos años para un arreglo de urgencia y unos siete para la migración completa.", "Which is best. The one with the most support is the least dramatic: add the option first and let everyone migrate. On 3 December 2026 nine Core contributors made post-quantum signatures their top priority, with drafts due in January 2027 and a preference for a hash-based scheme, which relies only on functions Bitcoin already trusts. The Chaincode report reckons about two years for an emergency fix and about seven for the full migration."),
            l!("La minería no cambia. Tus máquinas calculan SHA-256, y contra un hash un ordenador cuántico solo consigue, en teoría, una ventaja que la dificultad absorbería como absorbió las GPU y los ASIC.", "Mining does not change. Your machines compute SHA-256, and against a hash a quantum computer only gets, in theory, an edge that difficulty would absorb as it absorbed GPUs and ASICs."),
        ],
        lab: Lab::None, link: Some(("BIP-360 · P2MR", "https://github.com/bitcoin/bips/blob/master/bip-0360.mediawiki")),
        qs: &[
            Q { q: l!("¿Qué necesita un atacante cuántico para robar unas monedas?", "What does a quantum attacker need to steal some coins?"),
                options: [l!("La dirección", "The address"), l!("La clave pública", "The public key"), l!("El hash del bloque", "The block hash")], answer: 1,
                explain: l!("Shor va de clave pública a clave privada. Con solo el hash de la clave no tiene por dónde empezar.", "Shor goes from public key to private key. With only the hash of the key there is nowhere to start.") },
            Q { q: l!("¿Por qué importa no reutilizar direcciones?", "Why does not reusing addresses matter?"),
                options: [l!("Porque al gastar se publica la clave, y lo que quede en esa dirección queda expuesto para siempre", "Because spending publishes the key, and whatever stays at that address stays exposed forever"), l!("Porque las direcciones caducan", "Because addresses expire"), l!("Porque cuesta más comisión", "Because it costs a higher fee")], answer: 0,
                explain: l!("Con una dirección por pago, la clave solo se ve cuando ya no guarda nada.", "With one address per payment, the key is seen only once it guards nothing.") },
            Q { q: l!("¿Cuál es el coste principal de una firma poscuántica?", "What is the main cost of a post-quantum signature?"),
                options: [l!("Que es más lenta de minar", "That it is slower to mine"), l!("Que ocupa de 5 a más de 100 veces lo que una firma Schnorr", "That it takes 5 to over 100 times the space of a Schnorr signature"), l!("Que necesita un ordenador cuántico", "That it needs a quantum computer")], answer: 1,
                explain: l!("324 bytes en el mejor caso frente a 64; miles en otros esquemas. Menos transacciones por bloque.", "324 bytes in the best case against 64; thousands in other schemes. Fewer transactions per block.") },
            Q { q: l!("¿Afecta esto a tus máquinas de minar?", "Does this affect your mining machines?"),
                options: [l!("Sí: quedan obsoletas", "Yes: they become obsolete"), l!("No: lo amenazado son las firmas, no SHA-256", "No: what is threatened is signatures, not SHA-256"), l!("Solo a las de 7 nm", "Only the 7 nm ones")], answer: 1,
                explain: l!("Contra un hash la ventaja cuántica teórica es mucho menor, y la dificultad se ajustaría.", "Against a hash the theoretical quantum edge is far smaller, and difficulty would adjust.") },
        ],
    },
    Lesson {
        id: "budget", era: "fees",
        title: l!("Cuando la recompensa se acaba", "When the reward runs out"),
        intro: l!("Cada cuatro años la parte nueva de la recompensa se divide por dos. Lo que paga a los mineros, y con ello la seguridad de la cadena, tiene que venir cada vez más de las comisiones. Es la pregunta abierta de esta era.", "Every four years the new part of the reward is halved. What pays the miners, and with it the security of the chain, has to come more and more from fees. That is the open question of this era."),
        source: l!("Python 3 · se puede ejecutar tal cual", "Python 3 · runs as it is"),
        code: "COIN = 100_000_000\n\ndef subsidy(height):\n    return 50 * COIN >> min(height // 210_000, 63)\n\nfor halving in range(4, 10):\n    h = halving * 210_000\n    year = 2008 + halving * 4\n    print(year, subsidy(h) / COIN)\n# 2024 3.125 · 2028 1.5625 · 2032 0.78125 ...",
        notes: &[
            l!("En 2032 la recompensa nueva baja de 1 BTC por bloque por primera vez.", "In 2032 the new reward falls under 1 BTC a block for the first time."),
            l!("Hacia 2140 llega a cero: el desplazamiento de bits deja el último satoshi sin mitad.", "Around 2140 it reaches zero: the bit shift leaves the last satoshi with no half."),
            l!("Nadie sabe si las comisiones bastarán. Satoshi lo dio por hecho en el libro blanco; el debate sigue.", "Nobody knows whether fees will be enough. Satoshi took it for granted in the white paper; the debate goes on."),
        ],
        lab: Lab::None, link: None,
        qs: &[
            Q { q: l!("Sin recompensa nueva, ¿qué cobra un minero por un bloque?", "With no new reward, what does a miner earn for a block?"),
                options: [l!("Nada", "Nothing"), l!("Solo las comisiones de sus transacciones", "Only the fees of its transactions"), l!("Una cantidad fija de la red", "A fixed amount from the network")], answer: 1,
                explain: l!("Es lo que el juego te hace vivir en esta última era.", "That is what the game has you live through in this last era.") },
            Q { q: l!("¿En qué año la recompensa nueva baja de 1 BTC por bloque?", "In which year does the new reward fall under 1 BTC a block?"),
                options: [l!("2028", "2028"), l!("2032", "2032"), l!("2140", "2140")], answer: 1,
                explain: l!("2028: 1,5625. 2032: 0,78125.", "2028: 1.5625. 2032: 0.78125.") },
        ],
    },
];

// ---------------------------------------------------------------------------
// The functions behind the benches: ports of the code shown on screen.
// ---------------------------------------------------------------------------
pub const COIN: i64 = 100_000_000;
pub const MAX_MONEY: i64 = 21_000_000 * COIN;

/// `GetBlockSubsidy`.
pub fn block_subsidy(height: u64) -> i64 {
    let halvings = height / 210_000;
    if halvings >= 64 {
        return 0;
    }
    (50 * COIN) >> halvings
}
/// `MoneyRange`.
pub fn money_range(v: i64) -> bool {
    (0..=MAX_MONEY).contains(&v)
}
/// The white paper's `AttackerSuccessProbability`.
pub fn attacker_success(q: f64, z: u32) -> f64 {
    let p = 1.0 - q;
    let lambda = z as f64 * (q / p);
    let mut sum = 1.0;
    for k in 0..=z {
        let mut poisson = (-lambda).exp();
        for i in 1..=k {
            poisson *= lambda / i as f64;
        }
        sum -= poisson * (1.0 - (q / p).powi((z - k) as i32));
    }
    sum
}
/// Difficulty of a compact target.
pub fn difficulty_from_bits(bits: u32) -> f64 {
    let (e, m) = ((bits >> 24) as i32, (bits & 0xff_ffff) as f64);
    (0xffff as f64 * 256f64.powi(0x1d - 3)) / (m * 256f64.powi(e - 3))
}
/// The 64 hex digits of a compact target.
pub fn target_hex(bits: u32) -> String {
    let (e, m) = ((bits >> 24) as usize, bits & 0xff_ffff);
    let mut bytes = [0u8; 32];
    for k in 0..3 {
        let pos = e as isize - 3 + k as isize;
        if (0..32).contains(&pos) {
            bytes[31 - pos as usize] = (m >> (8 * k)) as u8;
        }
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
/// Timespan a retarget uses, after its ×4 / ÷4 cap (seconds).
pub fn clamp_timespan(actual: i64) -> i64 {
    const TARGET: i64 = 14 * 24 * 60 * 60;
    actual.clamp(TARGET / 4, TARGET * 4)
}
/// `GetTransactionWeight`.
pub fn tx_weight(non_witness: u64, witness: u64) -> u64 {
    non_witness * 3 + (non_witness + witness)
}
/// The real header of block 0, with `add` added to its nonce.
pub fn genesis_header(add: u32) -> [u8; 80] {
    let mut h = [0u8; 80];
    h[0] = 1;
    let root = "3ba3edfd7a7b12b27ac72c3e67768f617fc81bc3888a51323a9fb8aa4b1e5e4a";
    for k in 0..32 {
        h[36 + k] = u8::from_str_radix(&root[k * 2..k * 2 + 2], 16).unwrap_or(0);
    }
    h[68..72].copy_from_slice(&0x495f_ab29u32.to_le_bytes());
    h[72..76].copy_from_slice(&0x1d00_ffffu32.to_le_bytes());
    h[76..80].copy_from_slice(&2_083_236_893u32.wrapping_add(add).to_le_bytes());
    h
}
/// A block hash the way it is written: double SHA-256, bytes reversed.
pub fn block_hash(header: &[u8]) -> String {
    atlas_core::sha256d(header).iter().rev().map(|b| format!("{b:02x}")).collect()
}
pub fn merkle_root(leaves: &[[u8; 32]]) -> [u8; 32] {
    let mut level = leaves.to_vec();
    while level.len() > 1 {
        if level.len() % 2 == 1 {
            level.push(*level.last().unwrap());
        }
        level = level.chunks(2).map(|p| atlas_core::sha256d(&[p[0], p[1]].concat())).collect();
    }
    level.first().copied().unwrap_or([0; 32])
}
pub const GENESIS_COINBASE: &str = "04ffff001d0104455468652054696d65732030332f4a616e2f32303039204368616e63656c6c6f72206f6e206272696e6b206f66207365636f6e64206261696c6f757420666f722062616e6b73";

// ---------------------------------------------------------------------------
// Benches. Each has up to four numbers of state, a few buttons, and a list
// of rows to show.
// ---------------------------------------------------------------------------
pub type State = [i64; 4];

pub struct Row {
    pub label: String,
    pub value: String,
    /// 0 plain, 1 good, 2 bad, 3 highlight.
    pub tone: u8,
}
pub struct View {
    pub title: String,
    pub rows: Vec<Row>,
    pub buttons: Vec<String>,
    /// The line that sums it up, and whether it is good news.
    pub verdict: Option<(String, bool)>,
}

fn row(label: &str, value: String, tone: u8) -> Row {
    Row { label: label.to_string(), value, tone }
}
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn btc(sat: i64, en: bool) -> String {
    let s = format!("{}{}.{:08}", if sat < 0 { "-" } else { "" }, sat.unsigned_abs() / COIN as u64, sat.unsigned_abs() % COIN as u64);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    format!("{} BTC", if en { s } else { s.replace('.', ",") })
}
fn num(n: i64, en: bool) -> String {
    crate::game::fmt_int(n.max(0) as u64, en)
}

const OVERFLOW_AMOUNTS: [i64; 3] = [50 * COIN, MAX_MONEY, 9_223_372_036_854_277_039];
const COMPACT_BITS: [(u32, &str); 3] = [(0x1d00_ffff, "#0"), (0x1b04_04cb, "2010"), (0x1903_a30c, "#277,316")];
const RETARGET_DAYS: [f64; 8] = [1.0, 3.5, 7.0, 10.0, 14.0, 21.0, 56.0, 100.0];
const SHARE_DIFF: [f64; 4] = [1.0, 16.0, 1024.0, 65_536.0];
const BLOCK_DIFF: f64 = 1_180_923_195.0;
const SHA_TEXTS: [&str; 5] = ["bitcoin", "bitcoim", "Bitcoin", "bitcoin ", "bitcoin!"];
/// Paying to an address, step by step: what runs next, and the stack after it.
const SCRIPT_STEPS: [(&str, &str); 8] = [
    ("—", ""),
    ("<sig>", "sig"),
    ("<pubkey>", "sig · pubkey"),
    ("OP_DUP", "sig · pubkey · pubkey"),
    ("OP_HASH160", "sig · pubkey · hash(pubkey)"),
    ("<hash>", "sig · pubkey · hash(pubkey) · hash"),
    ("OP_EQUALVERIFY", "sig · pubkey"),
    ("OP_CHECKSIG", "true"),
];
/// The mempool of the template bench: fee (sat) and weight.
const TEMPLATE_TXS: [(&str, i64, i64); 4] = [("a", 50_000, 2_000_000), ("b", 30_000, 600_000), ("c", 90_000, 3_000_000), ("d", 8_000, 400_000)];
const TEMPLATE_ROOM: i64 = 4_000_000 - 4_000;
/// Where Bitcoin hashes, and with what: (place es, en, function, since, doubled).
/// The year halving number `k` happened, or is expected at ten minutes a
/// block (k = 0 is the start, in 2009).
pub fn halving_year(k: u64, en: bool) -> String {
    const REAL: [u32; 5] = [2009, 2012, 2016, 2020, 2024];
    match REAL.get(k as usize) {
        Some(y) => y.to_string(),
        None => format!("≈ {} ({})", 2024 + 4 * (k - 4), if en { "expected" } else { "previsto" }),
    }
}
/// Who can do it? (what, who, whether anybody can at all, why).
pub const WHO_CASES: [(L, L, bool, L); 7] = [
    (l!("Crear más de 21 millones de bitcoin", "Create more than 21 million bitcoin"), l!("Nadie", "Nobody"), false,
        l!("Cada nodo comprueba cada bloque por su cuenta y tira el que pague de más, lo firme quien lo firme.", "Every node checks every block by itself and throws away one that pays too much, whoever signs it.")),
    (l!("Publicar una versión nueva del programa", "Publish a new version of the program"), l!("Quien mantiene el código", "Whoever maintains the code"), true,
        l!("Pero publicar no es instalar: cada persona decide qué programa ejecuta su nodo.", "But publishing is not installing: each person decides which program their node runs.")),
    (l!("Mandar un aviso a todos los nodos (2010-2016)", "Send a warning to every node (2010-2016)"), l!("Quien tenía la clave de alerta", "Whoever held the alert key"), true,
        l!("La única palanca central que tuvo Bitcoin. Solo mostraba un texto; no podía mover monedas ni cambiar reglas. Se retiró en 2016.", "The only central lever Bitcoin ever had. It only showed a text; it could not move coins or change rules. It was retired in 2016.")),
    (l!("Gastar las monedas de otra persona", "Spend someone else's coins"), l!("Nadie sin su clave privada", "Nobody without their private key"), false,
        l!("Ni Satoshi, ni un pool con todo el hash rate: sin la firma, la transacción no es válida.", "Not Satoshi, nor a pool with all the hash rate: without the signature the transaction is not valid.")),
    (l!("Elegir qué transacciones entran en un bloque", "Choose which transactions go into a block"), l!("El minero o el pool que lo encuentra", "The miner or pool that finds it"), true,
        l!("Puede dejar fuera la tuya, pero no para siempre: el siguiente bloque lo encontrará otro.", "It can leave yours out, but not for ever: someone else will find the next block.")),
    (l!("Deshacer un pago propio ya confirmado", "Undo a confirmed payment of one's own"), l!("Quien tenga más de la mitad del hash", "Whoever has over half the hash rate"), true,
        l!("Y solo mientras la tenga, gastando electricidad de verdad, y a la vista de todos.", "And only while they have it, spending real electricity, and in plain view.")),
    (l!("Cambiar una regla de Bitcoin", "Change one of Bitcoin's rules"), l!("Nadie por sí solo", "Nobody on their own"), false,
        l!("Hace falta que casi todos ejecuten la regla nueva. Por eso Bitcoin siguió igual cuando Satoshi se fue.", "Nearly everyone has to run the new rule. That is why Bitcoin stayed the same when Satoshi left.")),
];
/// Shares of the hash rate to try, and confirmations to wait for.
pub const MAJORITY_SHARES: [f64; 6] = [0.10, 0.25, 0.40, 0.45, 0.51, 0.60];
pub const MAJORITY_CONFS: [u32; 4] = [1, 3, 6, 12];
/// Chance that a miner with share `q` ever gets ahead of a chain that is
/// `z` blocks ahead of his (the white paper's calculation; certain from
/// one half upwards).
pub fn majority_success(q: f64, z: u32) -> f64 {
    if q >= 0.5 { 1.0 } else { attacker_success(q, z) }
}
pub const HASH_USES: [(&str, &str, &str, &str, bool); 10] = [
    ("nombre del bloque y prueba de trabajo", "block name and proof of work", "SHA-256(SHA-256(x))", "2009", true),
    ("identificador de transacción (txid)", "transaction identifier (txid)", "SHA-256(SHA-256(x))", "2009", true),
    ("nodos del árbol de Merkle", "nodes of the Merkle tree", "SHA-256(SHA-256(x))", "2009", true),
    ("lo que firma una transacción", "what a transaction signs", "SHA-256(SHA-256(x))", "2009", true),
    ("comprobación de una dirección Base58", "checksum of a Base58 address", "SHA-256(SHA-256(x))[:4]", "2009", true),
    ("comprobación de un mensaje de red", "checksum of a network message", "SHA-256(SHA-256(x))[:4]", "2010", true),
    ("hash de la clave en una dirección", "hash of the key in an address", "RIPEMD-160(SHA-256(x))", "2009", false),
    ("programa de un pago SegWit (P2WSH)", "program of a SegWit payment (P2WSH)", "SHA-256(x)", "2017", false),
    ("Taproot: firmas, árbol y ajuste", "Taproot: signatures, tree and tweak", "SHA-256(tag ‖ tag ‖ x)", "2021", false),
    ("un sello Hashcash", "a Hashcash stamp", "SHA-1(x)", "1997", false),
];
/// Real machines: name, hashes per second, watts (factory figures).
pub const RIGS: [(&str, f64, f64); 10] = [
    ("2009 · CPU", 2e6, 90.0),
    ("2010 · Radeon HD 5870", 4e8, 200.0),
    ("2012 · BFL Single (FPGA)", 8.32e8, 80.0),
    ("2013 · Avalon 1", 6.6e10, 620.0),
    ("2016 · Antminer S9", 1.4e13, 1372.0),
    ("2020 · Antminer S19 Pro", 1.1e14, 3250.0),
    ("2023 · Antminer S21", 2e14, 3500.0),
    ("2024 · Antminer S21 XP", 2.7e14, 3645.0),
    ("2026 · Antminer S23", 3.18e14, 3498.0),
    ("2026 · Antminer S23 Hyd (agua)", 5.8e14, 5510.0),
];
/// Joules a machine spends per terahash.
pub fn joules_per_th(rate: f64, watts: f64) -> f64 {
    watts / rate * 1e12
}

/// Number of the first satoshi mined in block `height` (ordinal theory).
pub fn first_ordinal(height: u64) -> i64 {
    let (mut start, mut epoch) = (0i64, 0u64);
    while (epoch + 1) * 210_000 <= height {
        start += 210_000 * block_subsidy(epoch * 210_000);
        epoch += 1;
    }
    start + (height - epoch * 210_000) as i64 * block_subsidy(height)
}
/// Bits that differ between two hashes.
pub fn bits_apart(a: &[u8], b: &[u8]) -> u32 {
    a.iter().zip(b).map(|(x, y)| (x ^ y).count_ones()).sum()
}
/// The best the template bench allows: every subset of the four is tried.
pub fn best_template() -> i64 {
    (0..16).filter_map(|m| template_of(m).filter(|t| t.0 <= TEMPLATE_ROOM).map(|t| t.1)).max().unwrap_or(0)
}
/// Weight and fees of the chosen transactions.
fn template_of(mask: i64) -> Option<(i64, i64)> {
    Some(TEMPLATE_TXS.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).fold((0, 0), |a, (_, t)| (a.0 + t.2, a.1 + t.1)))
}

pub fn initial(lab: Lab) -> State {
    match lab {
        Lab::Pow => [0, 8, 0, 0],
        Lab::Attacker => [10, 1, 0, 0],
        Lab::Retarget => [4, 0, 0, 0],
        Lab::Overflow => [0, 2, 0, 0],
        Lab::Subsidy => [0, 0, 0, 0],
        Lab::Weight => [200, 0, 0, 0],
        Lab::Signal => [1512, 0, 0, 0],
        Lab::Coinbase => [8, 0, 0, 0],
        Lab::Work => [3, 1, 0, 0],
        Lab::Median => [0, 0, 0, 0],
        Lab::Maturity => [1, 0, 0, 0],
        Lab::Reuse => [3, 1, 0, 0],
        Lab::Who => [0, 0, 0, 0],
        Lab::Majority => [1, 2, 0, 0],
        _ => [0; 4],
    }
}

/// Press button `k` of a bench.
pub fn act(lab: Lab, s: &mut State, k: usize) {
    match (lab, k) {
        (Lab::Stamp, 0) => s[0] += 1,
        (Lab::Stamp, 1) => {
            // Try up to 64 counters, stopping at the first valid stamp.
            for _ in 0..64 {
                s[0] += 1;
                if stamp_bits(s[0]) >= 8 {
                    break;
                }
            }
        }
        (Lab::Header, 0) => s[0] += 1,
        (Lab::Header, 1) => s[0] = 0,
        (Lab::Merkle, 0..=3) => s[0] ^= 1 << k,
        (Lab::Merkle, 4) => s[0] = 0,
        (Lab::Pow, 0) => s[0] += 1,
        (Lab::Pow, 1) => {
            for _ in 0..256 {
                s[0] += 1;
                if pow_bits(s[0]) >= s[1] as u32 {
                    break;
                }
            }
        }
        (Lab::Pow, 2) => s[1] = if s[1] >= 16 { 4 } else { s[1] + 4 },
        (Lab::Attacker, 0) => s[0] = if s[0] >= 45 { 5 } else { s[0] + 5 },
        (Lab::Attacker, 1) => s[1] = (s[1] - 1).max(0),
        (Lab::Attacker, 2) => s[1] = (s[1] + 1).min(30),
        (Lab::Retarget, 0) => s[0] = (s[0] - 1).max(0),
        (Lab::Retarget, 1) => s[0] = (s[0] + 1).min(RETARGET_DAYS.len() as i64 - 1),
        (Lab::Compact, 0) => s[0] = (s[0] + 1) % COMPACT_BITS.len() as i64,
        (Lab::Coinbase, 0) => s[0] = (s[0] + 8).min(GENESIS_COINBASE.len() as i64 / 2),
        (Lab::Coinbase, 1) => s[0] = 8,
        (Lab::Overflow, 0) => s[0] = (s[0] + 1) % OVERFLOW_AMOUNTS.len() as i64,
        (Lab::Overflow, 1) => s[1] = if s[1] >= 3 { 1 } else { s[1] + 1 },
        (Lab::Shares, 0) => s[0] = (s[0] + 1) % SHARE_DIFF.len() as i64,
        (Lab::Subsidy, 0) => s[0] = (s[0] - 210_000).max(0),
        (Lab::Subsidy, 1) => s[0] = (s[0] + 210_000).min(64 * 210_000),
        (Lab::Subsidy, 2) => s[0] = (s[0] / 210_000 + 1) * 210_000 - 1,
        (Lab::Supply, 0) => s[0] = (s[0] - 1).max(0),
        (Lab::Supply, 1) => s[0] = (s[0] + 1).min(33),
        (Lab::Weight, 0) => s[0] = if s[0] >= 400 { 100 } else { s[0] + 50 },
        (Lab::Weight, 1) => s[1] = if s[1] >= 400 { 0 } else { s[1] + 100 },
        (Lab::Signal, 0) => s[0] = (s[0] - 101).max(0),
        (Lab::Signal, 1) => s[0] = (s[0] + 101).min(2016),
        (Lab::Signal, 2) => s[0] = (s[0] + 1).min(2016),
        (Lab::Sha, 0) => s[0] = (s[0] + 1) % SHA_TEXTS.len() as i64,
        (Lab::Sha, 1) => s[0] = 0,
        // Utxo: s[0] 1 once the payment is made, s[1] 1 after a refused second try.
        (Lab::Utxo, 0) => {
            if s[0] == 0 {
                s[0] = 1;
                s[1] = 0;
            } else {
                s[1] = 1;
            }
        }
        (Lab::Utxo, 1) => *s = [0; 4],
        (Lab::Work, 0) => s[0] = (s[0] + 1).min(40),
        (Lab::Work, 1) => s[1] = (s[1] + 1).min(40),
        (Lab::Work, 2) => *s = initial(Lab::Work),
        (Lab::Median, 0) => s[0] = (s[0] - 1).max(-3),
        (Lab::Median, 1) => s[0] = (s[0] + 1).min(6),
        (Lab::Script, 0) => s[0] = (s[0] + 1).min(SCRIPT_STEPS.len() as i64 - 1),
        (Lab::Script, 1) => s[0] = 0,
        (Lab::Maturity, 0) => s[0] = (s[0] + 1).min(130),
        (Lab::Maturity, 1) => s[0] = (s[0] + 20).min(130),
        (Lab::Maturity, 2) => s[0] = 1,
        (Lab::Template, 0..=3) => s[0] ^= 1 << k,
        (Lab::Ordinal, 0) => s[0] = (s[0] - 210_000).max(0),
        (Lab::Ordinal, 1) => s[0] = (s[0] + 210_000).min(32 * 210_000),
        (Lab::Ordinal, 2) => s[0] += 1,
        (Lab::Rigs, 0) => s[0] = (s[0] + 1) % RIGS.len() as i64,
        // Reuse: s[0] payments received, s[1] 1 while one address is reused, s[2] 1 once you have spent.
        (Lab::Who, 0) => s[0] = (s[0] + 1) % WHO_CASES.len() as i64,
        (Lab::Who, 1) => s[0] = (s[0] + WHO_CASES.len() as i64 - 1) % WHO_CASES.len() as i64,
        (Lab::Majority, 0) => s[0] = (s[0] + 1) % MAJORITY_SHARES.len() as i64,
        (Lab::Majority, 1) => s[1] = (s[1] + 1) % MAJORITY_CONFS.len() as i64,
        (Lab::Reuse, 0) => s[0] = if s[0] >= 6 { 1 } else { s[0] + 1 },
        (Lab::Reuse, 1) => s[1] ^= 1,
        (Lab::Reuse, 2) => s[2] ^= 1,
        (Lab::Where, 0) => s[0] = (s[0] + 1) % HASH_USES.len() as i64,
        (Lab::Where, 1) => s[0] = (s[0] + HASH_USES.len() as i64 - 1) % HASH_USES.len() as i64,
        (Lab::Rigs, 1) => s[0] = (s[0] + RIGS.len() as i64 - 1) % RIGS.len() as i64,
        _ => {}
    }
}

fn stamp_text(counter: i64) -> String {
    format!("1:8:970328:alice@mit.edu::{counter}")
}
fn stamp_bits(counter: i64) -> u32 {
    atlas_core::leading_zero_bits(&atlas_core::sha1_wide(stamp_text(counter).as_bytes()))
}
fn pow_text(nonce: i64) -> String {
    format!("hash-atlas|{nonce}")
}
fn pow_bits(nonce: i64) -> u32 {
    atlas_core::leading_zero_bits(&atlas_core::sha256d(pow_text(nonce).as_bytes()))
}

pub fn view(lab: Lab, s: &State, en: bool) -> View {
    let t = |es: &str, e: &str| if en { e.to_string() } else { es.to_string() };
    let dec = |x: f64, d: usize| if en { format!("{x:.d$}") } else { format!("{x:.d$}").replace('.', ",") };
    match lab {
        Lab::None => View { title: String::new(), rows: Vec::new(), buttons: Vec::new(), verdict: None },
        Lab::Sha => {
            let text = SHA_TEXTS[s[0] as usize % SHA_TEXTS.len()];
            let (h, base) = (atlas_core::sha256(text.as_bytes()), atlas_core::sha256(SHA_TEXTS[0].as_bytes()));
            let apart = bits_apart(&h, &base);
            View {
                title: t("Cambia el texto y mira el hash", "Change the text and watch the hash"),
                rows: vec![row(&t("texto", "text"), format!("«{text}»"), 3), row("sha256", hex(&h[..12]) + "…", 0), row(&t("de «bitcoin»", "of “bitcoin”"), hex(&base[..12]) + "…", 0), row(&t("bits distintos", "bits that differ"), format!("{apart} / 256"), if apart > 0 { 3 } else { 0 })],
                buttons: vec![t("Otro texto", "Another text"), t("Volver a «bitcoin»", "Back to “bitcoin”")],
                verdict: Some((if apart == 0 { t("El mismo texto da siempre el mismo hash.", "The same text always gives the same hash.") } else { t("Un cambio mínimo y cambia cerca de la mitad de los bits.", "A tiny change and about half of the bits change.") }, true)),
            }
        }
        Lab::Utxo => {
            let paid = s[0] == 1;
            let mut rows = if paid {
                vec![row(&t("moneda A · 50", "coin A · 50"), t("gastada: ya no existe", "spent: it no longer exists"), 2), row(&t("moneda B · 20", "coin B · 20"), t("de la tienda", "the shop's"), 1), row(&t("moneda C · 29", "coin C · 29"), t("tuya (el cambio)", "yours (the change)"), 1), row(&t("comisión", "fee"), "50 − 20 − 29 = 1".to_string(), 3)]
            } else {
                vec![row(&t("moneda A · 50", "coin A · 50"), t("tuya, sin gastar", "yours, unspent"), 1)]
            };
            rows.push(row(&t("monedas sin gastar", "unspent coins"), if paid { "B, C" } else { "A" }.to_string(), 0));
            View {
                title: t("Paga 20 con una moneda de 50", "Pay 20 with a coin of 50"),
                rows,
                buttons: vec![if paid { t("Gastar A otra vez", "Spend A again") } else { t("Pagar 20 a la tienda", "Pay 20 to the shop") }, t("Empezar de nuevo", "Start again")],
                verdict: Some(if s[1] == 1 { (t("Rechazada: la moneda A ya no está en el conjunto. Eso es un doble gasto.", "Rejected: coin A is no longer in the set. That is a double spend."), false) } else if paid { (t("A desaparece; nacen B y C. Lo que falta es del minero.", "A is gone; B and C are born. What is missing is the miner's."), true) } else { (t("Todo lo que tienes es una moneda de 50.", "All you have is one coin of 50."), true) }),
            }
        }
        Lab::Work => {
            let (a, b) = (s[0], s[1]);
            let (wa, wb) = (a, b * 4);
            let old = if a > b { "A" } else if b > a { "B" } else { "=" };
            let new = if wa > wb { "A" } else if wb > wa { "B" } else { "=" };
            View {
                title: t("Dos cadenas compiten", "Two chains compete"),
                rows: vec![row(&t("A · dificultad 1", "A · difficulty 1"), format!("{a} {} · {} {wa}", t("bloques", "blocks"), t("trabajo", "work")), 0), row(&t("B · dificultad 4", "B · difficulty 4"), format!("{b} {} · {} {wb}", t("bloques", "blocks"), t("trabajo", "work")), 0), row(&t("regla de 2009 (altura)", "2009 rule (height)"), old.to_string(), if old != new { 2 } else { 0 }), row(&t("regla de hoy (trabajo)", "today's rule (work)"), new.to_string(), 1)],
                buttons: vec![t("A +1 bloque", "A +1 block"), t("B +1 bloque", "B +1 block"), t("Reiniciar", "Reset")],
                verdict: Some(if old != new { (t("Las dos reglas no coinciden: en 2009 habría ganado la cadena fácil.", "The two rules disagree: in 2009 the easy chain would have won."), false) } else { (t("Aquí las dos reglas eligen lo mismo.", "Here both rules pick the same."), true) }),
            }
        }
        Lab::Median => {
            // Previous 11 blocks stamped 11:10 … 12:50 (median 12:00); the network says 13:00.
            let stamp = 13 * 60 + s[0] * 30;
            let clock = |m: i64| format!("{:02}:{:02}", m / 60, m % 60);
            let (late, soon) = (stamp > 12 * 60, stamp <= 15 * 60);
            View {
                title: t("¿Qué hora puede poner el minero?", "What time may the miner put?"),
                rows: vec![row(&t("mediana de los 11 anteriores", "median of the previous 11"), "12:00".to_string(), 0), row(&t("hora de la red", "network time"), "13:00".to_string(), 0), row(&t("hora del bloque", "the block's time"), clock(stamp), 3), row(&t("posterior a la mediana", "later than the median"), t(if late { "sí" } else { "no" }, if late { "yes" } else { "no" }), if late { 1 } else { 2 }), row(&t("no más de 2 h adelantada", "no more than 2 h ahead"), t(if soon { "sí" } else { "no" }, if soon { "yes" } else { "no" }), if soon { 1 } else { 2 })],
                buttons: vec![t("−30 min", "−30 min"), t("+30 min", "+30 min")],
                verdict: Some(if late && soon { (t("Bloque aceptado: cabe cualquier hora entre 12:01 y 15:00.", "Block accepted: any time from 12:01 to 15:00 fits."), true) } else if !late { (t("Rechazado: la hora es demasiado antigua.", "Rejected: the time is too early."), false) } else { (t("Rechazado: demasiado en el futuro.", "Rejected: too far in the future."), false) }),
            }
        }
        Lab::Script => {
            let i = (s[0] as usize).min(SCRIPT_STEPS.len() - 1);
            let done = i == SCRIPT_STEPS.len() - 1;
            let next = if done { "—".to_string() } else { SCRIPT_STEPS[i + 1].0.to_string() };
            View {
                title: t("Gastar un pago a una dirección", "Spending a payment to an address"),
                rows: vec![row(&t("llave (scriptSig)", "key (scriptSig)"), "<sig> <pubkey>".to_string(), 0), row(&t("cerradura", "lock"), "DUP HASH160 <hash> EQUALVERIFY CHECKSIG".to_string(), 0), row(&t("ejecutado", "just run"), SCRIPT_STEPS[i].0.to_string(), 3), row(&t("pila", "stack"), if SCRIPT_STEPS[i].1.is_empty() { t("(vacía)", "(empty)") } else { SCRIPT_STEPS[i].1.to_string() }, if done { 1 } else { 0 }), row(&t("siguiente", "next"), next, 0)],
                buttons: vec![t("Paso siguiente", "Next step"), t("Reiniciar", "Reset")],
                verdict: Some(if done { (t("Queda «true» en la pila: la moneda se puede gastar.", "“true” is left on the stack: the coin can be spent."), true) } else if i == 6 { (t("Los dos hashes coincidían: EQUALVERIFY los retira y sigue.", "The two hashes matched: EQUALVERIFY removes them and goes on."), true) } else { (t("Cada instrucción toma datos de la pila y deja su resultado.", "Each instruction takes data off the stack and leaves its result."), true) }),
            }
        }
        Lab::Maturity => {
            let depth = s[0];
            let (rule, wallet) = (depth >= 100, depth >= 120);
            View {
                title: t("Tu recompensa, bloque a bloque", "Your reward, block by block"),
                rows: vec![row(&t("profundidad del bloque", "depth of the block"), format!("{depth}"), 3), row(&t("tiempo a 10 min/bloque", "time at 10 min a block"), format!("{} h {:02} min", depth * 10 / 60, depth * 10 % 60), 0), row(&t("la red deja gastarla (100)", "the network lets you spend it (100)"), t(if rule { "sí" } else { "no" }, if rule { "yes" } else { "no" }), if rule { 1 } else { 2 }), row(&t("cartera de 2009 (120)", "2009 wallet (120)"), t(if wallet { "disponible" } else { "inmadura" }, if wallet { "available" } else { "immature" }), if wallet { 1 } else { 2 })],
                buttons: vec![t("+1 bloque", "+1 block"), t("+20 bloques", "+20 blocks"), t("Reiniciar", "Reset")],
                verdict: Some(if rule { (t("Madura: ya se puede gastar.", "Mature: it can now be spent."), true) } else { (t(&format!("Faltan {} bloques.", 100 - depth), &format!("{} blocks to go.", 100 - depth)), false) }),
            }
        }
        Lab::Template => {
            let (weight, fees) = template_of(s[0]).unwrap_or((0, 0));
            let fits = weight <= TEMPLATE_ROOM;
            let best = best_template();
            let mut rows: Vec<Row> = TEMPLATE_TXS.iter().enumerate().map(|(i, (id, fee, w))| {
                let inside = s[0] >> i & 1 == 1;
                row(&format!("{id} · {} sat · {} WU", num(*fee, en), num(*w, en)), format!("{} sat/kWU{}", fee * 1000 / w, if inside { t(" · dentro", " · in") } else { String::new() }), if inside { 3 } else { 0 })
            }).collect();
            rows.push(row(&t("peso", "weight"), format!("{} / {}", num(weight, en), num(TEMPLATE_ROOM, en)), if fits { 0 } else { 2 }));
            rows.push(row(&t("comisiones", "fees"), format!("{} sat", num(fees, en)), if fits && fees == best { 1 } else { 0 }));
            View {
                title: t("Llena tu bloque", "Fill your block"),
                rows,
                buttons: TEMPLATE_TXS.iter().map(|x| x.0.to_string()).collect(),
                verdict: Some(if !fits { (t("No cabe: el bloque sería inválido.", "It does not fit: the block would be invalid."), false) } else if fees == best { (t("La mejor plantilla posible: 120.000 sat.", "The best possible template: 120,000 sat."), true) } else { (t(&format!("Válido, pero se puede cobrar más: hasta {} sat.", num(best, en)), &format!("Valid, but more can be earned: up to {} sat.", num(best, en))), false) }),
            }
        }
        Lab::Reuse => {
            let (n, reuse, spent) = (s[0].clamp(1, 6), s[1] == 1, s[2] == 1);
            let total = n * 2;
            let yes_no = |b: bool| t(if b { "sí" } else { "no" }, if b { "yes" } else { "no" });
            View {
                title: t("Lo que ve quien te paga una vez", "What someone who pays you once sees"),
                rows: vec![
                    row(&t("cobros recibidos", "payments received"), format!("{n} × 2 BTC"), 0),
                    row(&t("direcciones usadas", "addresses used"), if reuse { "1".to_string() } else { format!("{n}") }, 3),
                    row(&t("cobros tuyos que puede ver", "payments of yours it can see"), if reuse { format!("{n}") } else { "1".to_string() }, if reuse && n > 1 { 2 } else { 1 }),
                    row(&t("saldo que te conoce", "balance it knows you have"), format!("{} BTC", if reuse { total } else { 2 }), if reuse && n > 1 { 2 } else { 1 }),
                    row(&t("has gastado ya", "you have spent already"), yes_no(spent), 0),
                    row(&t("clave a la vista con saldo", "key in sight holding funds"), yes_no(spent && reuse), if spent && reuse { 2 } else { 1 }),
                ],
                buttons: vec![t("Un cobro más", "One more payment"), if reuse { t("Dirección nueva cada vez", "A new address each time") } else { t("Repetir la misma dirección", "Reuse the same address") }, if spent { t("Deshacer el gasto", "Undo the spend") } else { t("Gastar una vez", "Spend once") }],
                verdict: Some(if reuse { (t("Todo enlazado; tras gastar, la clave queda a la vista.", "All linked; after spending, the key is in sight."), false) } else { (t("Cada cobro va suelto y ninguna clave vista guarda saldo.", "Each payment stands alone; no exposed key holds funds."), true) }),
            }
        }
        Lab::Who => {
            let i = s[0].rem_euclid(WHO_CASES.len() as i64) as usize;
            let (what, who, can, why) = &WHO_CASES[i];
            View {
                title: t("¿Quién puede hacerlo?", "Who can do it?"),
                // Full-width rows: the case, and who can do it.
                rows: vec![row(&format!("{} / {}", i + 1, WHO_CASES.len()), String::new(), 0), row("", what.get(en).to_string(), 3), row("", format!("→ {}", who.get(en)), if *can { 1 } else { 2 })],
                buttons: vec![t("Siguiente", "Next"), t("Anterior", "Previous")],
                verdict: Some((why.get(en).to_string(), !*can)),
            }
        }
        Lab::Majority => {
            let q = MAJORITY_SHARES[s[0].rem_euclid(MAJORITY_SHARES.len() as i64) as usize];
            let z = MAJORITY_CONFS[s[1].rem_euclid(MAJORITY_CONFS.len() as i64) as usize];
            let p = majority_success(q, z);
            let pct = |x: f64| if x >= 0.9995 { "100 %".to_string() } else if x < 0.0001 { format!("{} %", dec(x * 100.0, 5)) } else { format!("{} %", dec(x * 100.0, 2)) };
            View {
                title: t("¿Qué compra una parte del hash?", "What does a share of the hash rate buy?"),
                rows: vec![
                    row(&t("su parte del hash", "its share of the hash rate"), format!("{:.0} %", q * 100.0), 3),
                    row(&t("bloques que encuentra", "blocks it finds"), t(&format!("{:.0} de cada 100", q * 100.0), &format!("{:.0} in every 100", q * 100.0)), 0),
                    row(&t("confirmaciones del pago", "confirmations of the payment"), z.to_string(), 3),
                    row(&t("logra deshacerlo", "manages to undo it"), pct(p), if p >= 0.5 { 2 } else { 1 }),
                    row(&t("crear monedas o robarlas", "create coins or steal them"), t("nunca", "never"), 1),
                ],
                buttons: vec![t("Cambiar su parte", "Change its share"), t("Cambiar confirmaciones", "Change confirmations")],
                verdict: Some(if q >= 0.5 { (t("Con más de la mitad lo consigue siempre, tarde o temprano. Lo demás sigue sin poder hacerlo.", "With more than half it always succeeds, sooner or later. It still cannot do the rest."), false) } else { (t("Puede intentarlo, pero cada confirmación lo hace más improbable y cada intento fallido es electricidad perdida.", "It can try, but each confirmation makes it less likely and each failed attempt is electricity lost."), true) }),
            }
        }
        Lab::Where => {
            let i = s[0].rem_euclid(HASH_USES.len() as i64) as usize;
            let (es, e, func, since, doubled) = HASH_USES[i];
            let n = HASH_USES.iter().filter(|u| u.4).count();
            View {
                title: t("¿Qué hash se usa aquí?", "Which hash is used here?"),
                rows: vec![
                    row(&format!("{} / {}", i + 1, HASH_USES.len()), t(es, e), 3),
                    row(&t("función", "function"), func.to_string(), if doubled { 1 } else { 0 }),
                    row(&t("desde", "since"), since.to_string(), 0),
                    row(&t("¿doble SHA-256?", "double SHA-256?"), t(if doubled { "sí" } else { "no" }, if doubled { "yes" } else { "no" }), if doubled { 1 } else { 2 }),
                ],
                buttons: vec![t("Siguiente", "Next"), t("Anterior", "Previous")],
                verdict: Some(if doubled { (t(&format!("Uno de los {n} usos del doble SHA-256, todos de la primera época."), &format!("One of the {n} uses of double SHA-256, all from the first years.")), true) } else { (match since {
                    "1997" => t("Aquí no: es anterior a Bitcoin.", "Not here: it predates Bitcoin."),
                    "2009" => t("Aquí no, y es de 2009: otro hash doble, pero el segundo es RIPEMD-160, que da 20 bytes en vez de 32.", "Not here, and it dates from 2009: another double hash, but the second one is RIPEMD-160, which gives 20 bytes instead of 32."),
                    _ => t("Aquí no: se diseñó más tarde.", "Not here: it was designed later."),
                }, false) }),
            }
        }
        Lab::Rigs => {
            let (name, rate, watts) = RIGS[s[0].rem_euclid(RIGS.len() as i64) as usize];
            // The yardstick stays the S21, the machine the game's last years run on.
            let best = RIGS[6];
            let jth = joules_per_th(rate, watts);
            let many = best.1 / rate;
            let power = many * watts;
            let big = |x: f64| num(x.round() as i64, en);
            View {
                title: t("De la CPU al ASIC", "From the CPU to the ASIC"),
                rows: vec![
                    row(&t("máquina", "machine"), name.to_string(), 3),
                    row(&t("potencia", "hash rate"), crate::game::fmt_rate(rate), 0),
                    row(&t("consumo", "power draw"), format!("{} W", big(watts)), 0),
                    row(&t("energía por terahash", "energy per terahash"), format!("{} J/TH", if jth < 100.0 { dec(jth, 1) } else { big(jth) }), 1),
                    row(&t("para igualar un S21", "to match one S21"), format!("{} {}", big(many), t("máquinas", "machines")), 0),
                    row(&t("y gastarían", "and they would draw"), if power >= 1e6 { format!("{} MW", dec(power / 1e6, 1)) } else { format!("{} kW", dec(power / 1e3, 1)) }, if many > 1.5 { 2 } else { 0 }),
                ],
                buttons: vec![t("Máquina siguiente", "Next machine"), t("Anterior", "Previous")],
                verdict: Some(if many > 1.5 { (t("El S21 hace ese mismo trabajo con 3,5 kW.", "The S21 does that same work on 3.5 kW."), false) } else { (t("La más eficiente de la lista: 17,5 J/TH.", "The most efficient on the list: 17.5 J/TH."), true) }),
            }
        }
        Lab::Ordinal => {
            let h = s[0].max(0) as u64;
            let sub = block_subsidy(h);
            View {
                title: t("El primer satoshi de un bloque", "The first satoshi of a block"),
                rows: vec![row(&t("altura", "height"), num(h as i64, en), 3), row(&t("recompensa nueva", "new reward"), btc(sub, en), 0), row(&t("primer satoshi", "first satoshi"), format!("#{}", num(first_ordinal(h), en)), 1), row(&t("satoshis en el bloque", "satoshis in the block"), num(sub, en), 0)],
                buttons: vec![t("−210.000", "−210,000"), t("+210.000", "+210,000"), t("+1 bloque", "+1 block")],
                verdict: Some((if h == 0 { t("El satoshi #0 es el primero del bloque génesis.", "Satoshi #0 is the first of the genesis block.") } else { t("Cada bloque empieza donde acabó el anterior.", "Each block starts where the previous one ended.") }, true)),
            }
        }
        Lab::Stamp => {
            let text = stamp_text(s[0]);
            let h = atlas_core::sha1_wide(text.as_bytes());
            let bits = atlas_core::leading_zero_bits(&h);
            View {
                title: t("Busca un sello (SHA-1, 8 bits a cero)", "Find a stamp (SHA-1, 8 zero bits)"),
                rows: vec![row(&t("sello", "stamp"), text, 0), row("sha1", hex(&h[..12]) + "…", if bits >= 8 { 1 } else { 0 }), row(&t("bits a cero", "zero bits"), format!("{bits} / 8"), if bits >= 8 { 1 } else { 2 })],
                buttons: vec![t("Contador +1", "Counter +1"), t("Probar hasta 64", "Try up to 64")],
                verdict: Some((if bits >= 8 { t("Sello válido: el hash empieza por 00.", "Valid stamp: the hash starts with 00.") } else { t("No vale todavía. Sigue probando.", "Not valid yet. Keep trying.") }, bits >= 8)),
            }
        }
        Lab::Header => {
            let hash = block_hash(&genesis_header(s[0] as u32));
            let real = s[0] == 0;
            View {
                title: t("La cabecera del génesis, y su nonce", "The genesis header, and its nonce"),
                rows: vec![row("nonce", num(2_083_236_893 + s[0], en), if real { 1 } else { 3 }), row("hash", hash[..32].to_string(), if real { 1 } else { 2 }), row("", hash[32..].to_string(), if real { 1 } else { 2 })],
                buttons: vec![t("Nonce +1", "Nonce +1"), t("El nonce real", "The real nonce")],
                verdict: Some((if real { t("Es el hash real del bloque 0: empieza por 10 ceros.", "This is the real hash of block 0: it starts with 10 zeros.") } else { t("Un nonce distinto: otro hash, y ya no cumple el objetivo.", "A different nonce: another hash, and it no longer meets the target.") }, real)),
            }
        }
        Lab::Merkle => {
            let leaves: Vec<[u8; 32]> = (0..4).map(|k| atlas_core::sha256d(format!("tx{}{}", k + 1, if s[0] >> k & 1 == 1 { "*" } else { "" }).as_bytes())).collect();
            let ab = atlas_core::sha256d(&[leaves[0], leaves[1]].concat());
            let cd = atlas_core::sha256d(&[leaves[2], leaves[3]].concat());
            let root = merkle_root(&leaves);
            let mut rows: Vec<Row> = (0..4).map(|k| row(&format!("tx {}", k + 1), hex(&leaves[k][..6]) + "…", if s[0] >> k & 1 == 1 { 2 } else { 0 })).collect();
            rows.push(row("1 + 2", hex(&ab[..6]) + "…", if s[0] & 3 != 0 { 2 } else { 0 }));
            rows.push(row("3 + 4", hex(&cd[..6]) + "…", if s[0] & 12 != 0 { 2 } else { 0 }));
            rows.push(row(&t("raíz", "root"), hex(&root[..10]) + "…", if s[0] != 0 { 2 } else { 1 }));
            View {
                title: t("Cuatro transacciones y su raíz", "Four transactions and their root"),
                rows,
                buttons: vec![t("Alterar tx 1", "Alter tx 1"), t("Alterar tx 2", "Alter tx 2"), t("Alterar tx 3", "Alter tx 3"), t("Alterar tx 4", "Alter tx 4"), t("Restaurar", "Restore")],
                verdict: Some((if s[0] == 0 { t("Toca una transacción y sigue el cambio hasta la raíz.", "Touch a transaction and follow the change up to the root.") } else { t("Lo rojo es lo que ha cambiado: llega siempre a la raíz.", "What is red is what changed: it always reaches the root.") }, s[0] == 0)),
            }
        }
        Lab::Pow => {
            let h = atlas_core::sha256d(pow_text(s[0]).as_bytes());
            let bits = atlas_core::leading_zero_bits(&h);
            let ok = bits >= s[1] as u32;
            View {
                title: t("Mina a mano: hash ≤ objetivo", "Mine by hand: hash ≤ target"),
                rows: vec![row("nonce", num(s[0], en), 0), row("sha256d", hex(&h[..12]) + "…", if ok { 1 } else { 0 }), row(&t("objetivo", "target"), format!("{} {}", s[1], t("bits a cero (1 de cada", "zero bits (1 in")) + &format!(" {})", num(1i64 << s[1], en)), 3)],
                buttons: vec![t("Nonce +1", "Nonce +1"), t("Probar hasta 256", "Try up to 256"), t("Cambiar objetivo", "Change target")],
                verdict: Some((if ok { t("Cumple: esto sería un bloque.", "It passes: this would be a block.") } else { t("No cumple. No hay atajo: otro nonce.", "It fails. There is no shortcut: another nonce.") }, ok)),
            }
        }
        Lab::Attacker => {
            let q = s[0] as f64 / 100.0;
            let p = attacker_success(q, s[1] as u32);
            let odds = if p > 0.0 { format!("1 {} {}", t("entre", "in"), num((1.0 / p).round() as i64, en)) } else { "0".to_string() };
            View {
                title: t("El atacante contra z confirmaciones", "The attacker against z confirmations"),
                rows: vec![row(&t("potencia del atacante (q)", "attacker's hash rate (q)"), format!("{} %", s[0]), 3), row(&t("confirmaciones (z)", "confirmations (z)"), s[1].to_string(), 3), row(&t("probabilidad de alcanzar", "chance of catching up"), format!("{} %", dec(p * 100.0, 4)), if p < 0.001 { 1 } else { 2 }), row("", odds, 0)],
                buttons: vec![t("Cambiar q", "Change q"), "z −1".to_string(), "z +1".to_string()],
                verdict: Some((if p < 0.001 { t("Menos de una entre mil: el criterio del libro blanco.", "Under one in a thousand: the white paper's yardstick.") } else { t("Todavía es arriesgado dar el pago por firme.", "Calling the payment final is still risky.") }, p < 0.001)),
            }
        }
        Lab::Retarget => {
            let days = RETARGET_DAYS[s[0] as usize % RETARGET_DAYS.len()];
            let actual = (days * 86_400.0) as i64;
            let used = clamp_timespan(actual);
            let factor = (14.0 * 86_400.0) / used as f64;
            let capped = used != actual;
            View {
                title: t("La ventana tardó… ¿y ahora?", "The window took… now what?"),
                rows: vec![row(&t("2.016 bloques tardaron", "2,016 blocks took"), format!("{} {}", dec(days, 1), t("días", "days")), 3), row(&t("tiempo que se usa", "timespan used"), format!("{} {}", dec(used as f64 / 86_400.0, 1), t("días", "days")), if capped { 2 } else { 0 }), row(&t("la dificultad se multiplica por", "difficulty is multiplied by"), dec(factor, 3), if factor > 1.0 { 3 } else { 0 })],
                buttons: vec![t("Más rápido", "Faster"), t("Más lento", "Slower")],
                verdict: Some((if capped { t("Ha saltado el tope de ×4 o ÷4.", "The ×4 or ÷4 cap has kicked in.") } else if (factor - 1.0).abs() < 1e-9 { t("Justo dos semanas: no cambia nada.", "Exactly two weeks: nothing changes.") } else { t("Se corrige en proporción a lo que se desvió.", "It corrects in proportion to how far it drifted.") }, !capped)),
            }
        }
        Lab::Compact => {
            let (bits, tag) = COMPACT_BITS[s[0] as usize % COMPACT_BITS.len()];
            let hx = target_hex(bits);
            View {
                title: t("De «bits» al objetivo", "From “bits” to the target"),
                rows: vec![row("bits", format!("0x{bits:08x} · {tag}"), 3), row(&t("exponente · mantisa", "exponent · mantissa"), format!("0x{:02x} · 0x{:06x}", bits >> 24, bits & 0xff_ffff), 0), row(&t("objetivo", "target"), hx[..32].to_string(), 0), row("", hx[32..].to_string(), 0), row(&t("dificultad", "difficulty"), dec(difficulty_from_bits(bits), 2), 1)],
                buttons: vec![t("Otro bloque", "Another block")],
                verdict: None,
            }
        }
        Lab::Coinbase => {
            let bytes: Vec<u8> = (0..GENESIS_COINBASE.len() / 2).map(|k| u8::from_str_radix(&GENESIS_COINBASE[k * 2..k * 2 + 2], 16).unwrap_or(0)).collect();
            let n = (s[0] as usize).clamp(8, bytes.len());
            let text: String = bytes[8..n].iter().map(|b| *b as char).collect();
            let done = n >= bytes.len();
            let mut rows = vec![row(&t("bytes leídos", "bytes read"), format!("{n} / {}", bytes.len()), 0), row("hex", hex(&bytes[n.saturating_sub(8)..n]), 0)];
            for (k, chunk) in text.as_bytes().chunks(36).enumerate() {
                rows.push(row(if k == 0 { "ascii" } else { "" }, String::from_utf8_lossy(chunk).to_string(), 1));
            }
            View {
                title: t("Lee el mensaje byte a byte", "Read the message byte by byte"),
                rows,
                buttons: vec![t("Leer 8 bytes más", "Read 8 more bytes"), t("Volver al principio", "Back to the start")],
                verdict: Some((if done { t("Completo. Sigue ahí, en el primer bloque de la cadena.", "Complete. It is still there, in the first block of the chain.") } else { t("Sigue leyendo.", "Keep reading.") }, done)),
            }
        }
        Lab::Overflow => {
            let v = OVERFLOW_AMOUNTS[s[0] as usize % OVERFLOW_AMOUNTS.len()];
            let n = s[1].clamp(1, 3);
            let mut sum: i64 = 0;
            for _ in 0..n {
                sum = sum.wrapping_add(v);
            }
            // What the transaction spends: enough to cover an honest sum, or
            // the 0.5 BTC the real one of 2010 had.
            let inputs = if v <= MAX_MONEY { sum } else { COIN / 2 };
            // 2010: each output non-negative, and the inputs cover the sum.
            let old_ok = v >= 0 && inputs >= sum;
            let new_ok = money_range(v) && (1..=n).all(|k| money_range(v.checked_mul(k).unwrap_or(-1)));
            View {
                title: t("Suma salidas con enteros de 64 bits", "Add up outputs with 64-bit integers"),
                rows: vec![row(&t("cada salida", "each output"), btc(v, en), 3), row(&t("número de salidas", "number of outputs"), n.to_string(), 3), row(&t("suma (int64)", "sum (int64)"), btc(sum, en), if sum < 0 { 2 } else { 0 }), row(&t("entradas", "inputs"), btc(inputs, en), 0), row(&t("regla de 2010", "the 2010 rule"), if old_ok { t("pasa", "passes") } else { t("rechazada", "rejected") }, if old_ok { 3 } else { 0 }), row(&t("regla de hoy", "today's rule"), if new_ok { t("pasa", "passes") } else { t("rechazada", "rejected") }, if new_ok { 0 } else { 1 })],
                buttons: vec![t("Cambiar importe", "Change amount"), t("Cambiar nº de salidas", "Change no. of outputs")],
                verdict: Some((if sum < 0 { t("La suma ha dado la vuelta: es negativa, y en 2010 coló.", "The sum has wrapped: it is negative, and in 2010 it got through.") } else if !new_ok { t("En 2010 pasaba; hoy se rechaza: supera los 21 millones.", "It passed in 2010; today it is rejected: over 21 million.") } else { t("Una transacción normal: pasa las dos reglas.", "An ordinary transaction: it passes both rules.") }, sum >= 0 && new_ok)),
            }
        }
        Lab::Shares => {
            let d = SHARE_DIFF[s[0] as usize % SHARE_DIFF.len()];
            let per = BLOCK_DIFF / d;
            View {
                title: t("Participaciones por bloque", "Shares per block"),
                rows: vec![row(&t("dificultad de la red", "network difficulty"), num(BLOCK_DIFF as i64, en), 0), row(&t("dificultad de participación", "share difficulty"), num(d as i64, en), 3), row(&t("de media, 1 de cada", "on average, 1 in"), format!("{} {}", num(per as i64, en), t("es un bloque", "is a block")), 1), row(&t("hashes por participación", "hashes per share"), num((d * 4_294_967_296.0) as i64, en), 0)],
                buttons: vec![t("Cambiar dificultad de participación", "Change share difficulty")],
                verdict: None,
            }
        }
        Lab::Subsidy => {
            let h = s[0].max(0) as u64;
            let sub = block_subsidy(h);
            View {
                title: t("Prueba alturas en GetBlockSubsidy", "Try heights in GetBlockSubsidy"),
                rows: vec![row(&t("altura", "height"), num(h as i64, en), 3), row("halvings", (h / 210_000).to_string(), 0), row(&t("año de ese halving", "year of that halving"), halving_year(h / 210_000, en), 0), row(&t("subsidio", "subsidy"), btc(sub, en), if sub == 0 { 2 } else { 1 }), row(&t("en satoshis", "in satoshis"), num(sub, en), 0)],
                buttons: vec!["−210.000".to_string(), "+210.000".to_string(), t("Último antes del halving", "Last before the halving")],
                verdict: Some((if sub == 0 { t("Cero: desde aquí solo quedan las comisiones.", "Zero: from here on only fees remain.") } else { t("Solo depende de la altura.", "It depends on the height alone.") }, sub != 0)),
            }
        }
        Lab::Supply => {
            let k = s[0].clamp(0, 33) as u64;
            let (mut total, mut sub) = (0i64, 50 * COIN);
            for _ in 0..=k {
                total += 210_000 * sub;
                sub >>= 1;
            }
            let era = (50 * COIN) >> k;
            View {
                title: t("Suma el calendario, era a era", "Add up the schedule, era by era"),
                rows: vec![row(&t("eras sumadas", "eras added"), (k + 1).to_string(), 3), row(&t("subsidio de esta era", "this era's subsidy"), btc(era, en), 0), row(&t("emitido hasta aquí", "issued so far"), btc(total, en), 1), row(&t("del total", "of the total"), format!("{} %", dec(total as f64 / 2_099_999_997_690_000.0 * 100.0, 4)), 0)],
                buttons: vec![t("Una era menos", "One era fewer"), t("Una era más", "One era more")],
                verdict: Some((if k >= 32 { t("20.999.999,9769 BTC. Nunca llega a 21 millones.", "20,999,999.9769 BTC. It never reaches 21 million.") } else { t("Cada era añade la mitad que la anterior.", "Each era adds half as much as the one before.") }, true)),
            }
        }
        Lab::Weight => {
            let (nw, w) = (s[0].max(0) as u64, s[1].max(0) as u64);
            let weight = tx_weight(nw, w);
            View {
                title: t("Pesa una transacción", "Weigh a transaction"),
                rows: vec![row(&t("bytes sin testigo", "non-witness bytes"), nw.to_string(), 3), row(&t("bytes de testigo", "witness bytes"), w.to_string(), 3), row(&t("peso", "weight"), num(weight as i64, en), 1), row(&t("bytes virtuales", "virtual bytes"), num(weight.div_ceil(4) as i64, en), 0), row(&t("caben en un bloque", "fit in one block"), num((4_000_000 / weight.max(1)) as i64, en), 0)],
                buttons: vec![t("Cambiar lo que no es testigo", "Change non-witness"), t("Cambiar testigo", "Change witness")],
                verdict: None,
            }
        }
        Lab::Signal => {
            let n = s[0].clamp(0, 2016);
            let ok = n >= 1815;
            View {
                title: t("Cuenta los bloques que señalizan", "Count the signalling blocks"),
                rows: vec![row(&t("señalizan", "signalling"), format!("{} / 2.016", num(n, en)), 3), row("%", dec(n as f64 / 2016.0 * 100.0, 2), 0), row(&t("umbral", "threshold"), "1.815 (90 %)".to_string(), 0), row(&t("faltan", "short by"), num((1815 - n).max(0), en), if ok { 1 } else { 2 })],
                buttons: vec!["−5 %".to_string(), "+5 %".to_string(), "+1".to_string()],
                verdict: Some((if ok { t("Fijada: se activará tras el plazo previsto.", "Locked in: it will activate after the set delay.") } else { t("No llega. La siguiente ventana empieza de cero.", "Not enough. The next window starts from zero.") }, ok)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_benches_compute_what_the_snippets_say() {
        // Subsidy and supply.
        assert_eq!(block_subsidy(0), 50 * COIN);
        assert_eq!(block_subsidy(209_999), 50 * COIN);
        assert_eq!(block_subsidy(210_000), 25 * COIN);
        assert_eq!(block_subsidy(840_000), 312_500_000);
        assert_eq!(block_subsidy(33 * 210_000), 0);
        let (mut total, mut sub) = (0i64, 50 * COIN);
        while sub > 0 {
            total += 210_000 * sub;
            sub >>= 1;
        }
        assert_eq!(total, 2_099_999_997_690_000);
        // The white paper's table.
        assert!((attacker_success(0.1, 5) - 0.0009137).abs() < 1e-6);
        assert!((attacker_success(0.3, 10) - 0.0416605).abs() < 1e-6);
        assert_eq!(attacker_success(0.1, 0), 1.0);
        // Compact targets.
        assert_eq!(difficulty_from_bits(0x1d00_ffff), 1.0);
        assert!((difficulty_from_bits(0x1b04_04cb) - 16_307.420_938_5).abs() < 1e-3);
        assert!((difficulty_from_bits(0x1903_a30c) - 1_180_923_195.258).abs() < 1.0);
        assert_eq!(target_hex(0x1d00_ffff), format!("00000000ffff{}", "0".repeat(52)));
        // The real genesis block.
        assert_eq!(block_hash(&genesis_header(0)), "000000000019d6689c085ae165831e934ff763ae46a2a6c172b3f1b60a8ce26f");
        assert_ne!(block_hash(&genesis_header(1)), block_hash(&genesis_header(0)));
        // The overflow of 2010: two outputs that sum to a negative number.
        let v = OVERFLOW_AMOUNTS[2];
        assert_eq!(v.wrapping_add(v), -997_538);
        assert!(!money_range(v) && money_range(50 * COIN) && money_range(MAX_MONEY) && !money_range(MAX_MONEY + 1));
        // The bench: an ordinary transaction passes both rules, the real one
        // of 2010 passed only the old one.
        let verdicts = |amount: i64| {
            let v = view(Lab::Overflow, &[amount, 2, 0, 0], false);
            (v.rows[4].value.clone(), v.rows[5].value.clone())
        };
        assert_eq!(verdicts(0), ("pasa".to_string(), "pasa".to_string()));
        assert_eq!(verdicts(1), ("pasa".to_string(), "rechazada".to_string()));
        assert_eq!(verdicts(2), ("pasa".to_string(), "rechazada".to_string()));
        // Retarget cap and weight.
        assert_eq!(clamp_timespan(86_400), 14 * 86_400 / 4);
        assert_eq!(clamp_timespan(100 * 86_400), 14 * 86_400 * 4);
        assert_eq!(tx_weight(200, 200), 1000);
        assert_eq!(tx_weight(400, 0), 1600);
        // Ordinals: the figures printed by the snippet.
        assert_eq!(first_ordinal(0), 0);
        assert_eq!(first_ordinal(1), 5_000_000_000);
        assert_eq!(first_ordinal(210_000), 1_050_000_000_000_000);
        assert_eq!(first_ordinal(840_000), 1_968_750_000_000_000);
        // The avalanche the snippet prints: 137 bits between two words.
        assert_eq!(bits_apart(&atlas_core::sha256(b"bitcoin"), &atlas_core::sha256(b"bitcoim")), 137);
        // The template the snippet finds greedily is the best there is.
        assert_eq!(best_template(), 120_000);
        assert_eq!(template_of(0b0110), Some((3_600_000, 120_000)));
        // Double SHA-256 on the genesis header gives its name; one pass does not.
        let header = genesis_header(0);
        assert!(block_hash(&header).starts_with("000000000019d668"));
        assert_ne!(atlas_core::sha256(&header), atlas_core::sha256d(&header));
        assert_eq!(hex(&atlas_core::sha256d(b"")[..4]), "5df6e0e2");
        assert_eq!(HASH_USES.iter().filter(|u| u.4).count(), 6);
        // The efficiency table the ASIC snippet prints.
        assert!((joules_per_th(RIGS[0].1, RIGS[0].2) - 45_000_000.0).abs() < 1.0);
        assert!((joules_per_th(RIGS[4].1, RIGS[4].2) - 98.0).abs() < 0.01);
        assert!((joules_per_th(RIGS[6].1, RIGS[6].2) - 17.5).abs() < 0.01);
        assert!((joules_per_th(RIGS[7].1, RIGS[7].2) - 13.5).abs() < 0.01);
        assert!((joules_per_th(RIGS[8].1, RIGS[8].2) - 11.0).abs() < 0.01);
        assert!((joules_per_th(RIGS[9].1, RIGS[9].2) - 9.5).abs() < 0.01);
        // A lone transaction is its own Merkle root.
        let leaf = atlas_core::sha256d(b"only");
        assert_eq!(merkle_root(&[leaf]), leaf);
    }

    #[test]
    fn every_bench_answers_its_buttons() {
        // Dense from the start: by 2009 a third of it is open, and every
        // later stretch of history adds something.
        let eras = |ids: &[&str]| LESSONS.iter().filter(|l| ids.contains(&l.era)).count();
        assert!(eras(&["hashcash", "chain", "rush", "tempo", "lab", "genesis", "difficulty"]) >= 18);
        assert!(eras(&["gpu", "overflow", "pools", "handover", "fpga"]) >= 8);
        assert!(eras(&["halving1", "fork2013", "asic", "halving2"]) >= 4);
        assert!(eras(&["segwit", "halving3", "taproot", "halving4", "fees"]) >= 6);
        let order: Vec<usize> = LESSONS.iter().map(|l| crate::data::era_index(l.era).expect(l.id)).collect();
        assert!(order.windows(2).all(|w| w[0] <= w[1]), "entries go in the order of the eras");
        let top = crate::data::ACHIEVEMENTS.iter().filter_map(|a| if let crate::data::Ach::Code(n) = a.kind { Some(n as usize) } else { None }).max();
        assert_eq!(top, Some(LESSONS.len()), "the last Code achievement asks for every entry");
        for l in LESSONS {
            assert!(l.qs.len() >= 2, "{} needs questions", l.id);
            assert!(l.code.lines().all(|line| line.chars().count() <= 64), "{}: a code line is too long for the screen", l.id);
            for q in l.qs {
                assert!(q.answer < 3);
            }
            let mut s = initial(l.lab);
            for en in [false, true] {
                let v = view(l.lab, &s, en);
                assert_eq!(v.rows.is_empty(), l.lab == Lab::None, "{}", l.id);
                for k in 0..v.buttons.len() {
                    act(l.lab, &mut s, k);
                    let after = view(l.lab, &s, en);
                    assert_eq!(after.buttons.len(), v.buttons.len());
                }
            }
        }
        // The stamp and proof-of-work benches really find something.
        let mut s = initial(Lab::Stamp);
        for _ in 0..40 {
            act(Lab::Stamp, &mut s, 1);
            if view(Lab::Stamp, &s, false).verdict.unwrap().1 {
                break;
            }
        }
        assert!(view(Lab::Stamp, &s, false).verdict.unwrap().1);
        // Reading the genesis message to the end gives the headline.
        let mut s = initial(Lab::Coinbase);
        for _ in 0..12 {
            act(Lab::Coinbase, &mut s, 0);
        }
        let v = view(Lab::Coinbase, &s, true);
        let text: String = v.rows.iter().skip(2).map(|r| r.value.clone()).collect();
        assert_eq!(text, "The Times 03/Jan/2009 Chancellor on brink of second bailout for banks");
    }
}
