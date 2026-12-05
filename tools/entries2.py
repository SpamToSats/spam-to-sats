from entries1 import E, add

add(id="src_p2sh", era="fpga",
 title=("P2SH: un script escondido tras su hash", "P2SH: a script hidden behind its hash"),
 intro=("Desde abril de 2012 se puede pagar al hash de un script en vez de al script. Quien cobra enseña el script al gastar. Es la primera gran actualización hecha sin Satoshi, y está escrita para que un nodo antiguo no note nada.",
        "Since April 2012 one can pay to the hash of a script instead of to the script. Whoever is paid shows the script when spending. It is the first big upgrade made without Satoshi, and it is written so that an old node notices nothing."),
 source=("Bitcoin v0.6.0 (mar. 2012) · script.cpp, VerifyScript() · firma de la función abreviada", "Bitcoin v0.6.0 (Mar 2012) · script.cpp, VerifyScript() · function signature shortened"),
 code=r'''bool VerifyScript(const CScript& scriptSig,
                  const CScript& scriptPubKey, ...,
                  bool fValidatePayToScriptHash, ...)
{
    vector<vector<unsigned char> > stack, stackCopy;
    if (!EvalScript(stack, scriptSig, txTo, nIn, nHashType))
        return false;
    if (fValidatePayToScriptHash)
        stackCopy = stack;
    if (!EvalScript(stack, scriptPubKey, txTo, nIn, nHashType))
        return false;
    if (stack.empty())
        return false;
    if (CastToBool(stack.back()) == false)
        return false;

    // Additional validation for spend-to-script-hash
    // transactions:
    if (fValidatePayToScriptHash &&
        scriptPubKey.IsPayToScriptHash())
    {
        if (!scriptSig.IsPushOnly()) // must be literals-only
            return false;            // or validation fails

        const valtype& pubKeySerialized = stackCopy.back();
        CScript pubKey2(pubKeySerialized.begin(),
                        pubKeySerialized.end());
        popstack(stackCopy);

        if (!EvalScript(stackCopy, pubKey2, txTo, nIn,
                        nHashType))
            return false;
        if (stackCopy.empty())
            return false;
        return CastToBool(stackCopy.back());
    }
    return true;
}''',
 notes=[
  ("La primera mitad es la validación de siempre, de 2009: se ejecuta el script de quien gasta, luego el de quien cobró, sobre la misma pila, y tiene que quedar un valor verdadero arriba.",
   "The first half is the validation of always, from 2009: the spender's script runs, then the script of whoever was paid, on the same stack, and a true value has to be left on top."),
  ("Un pago P2SH tiene como script «OP_HASH160 <20 bytes> OP_EQUAL». Para un nodo antiguo eso solo pide un dato cuyo hash coincida: comprueba el hash, queda verdadero, y lo da por bueno.",
   "A P2SH payment has the script “OP_HASH160 <20 bytes> OP_EQUAL”. To an old node that only asks for a piece of data whose hash matches: it checks the hash, true is left, and it accepts."),
  ("El nodo nuevo hace lo mismo y además un segundo paso. IsPayToScriptHash() reconoce ese patrón exacto de 23 bytes; si lo es, toma el último dato que empujó quien gasta y lo interpreta como un script.",
   "The new node does the same plus a second step. IsPayToScriptHash() recognises that exact 23-byte pattern; if it is one, it takes the last item the spender pushed and interprets it as a script."),
  ("Para eso sirve stackCopy: es la pila tal como quedó tras el script de quien gasta, antes de que la comprobación del hash consumiera el dato. El script escondido se ejecuta sobre ella.",
   "That is what stackCopy is for: it is the stack as it was after the spender's script, before the hash check consumed the item. The hidden script runs on it."),
  ("IsPushOnly() exige que el script de quien gasta solo empuje datos. Sin eso, podría llevar operaciones que cambiaran la pila entre un paso y otro.",
   "IsPushOnly() requires the spender's script to push data only. Without that, it could carry operations that changed the stack between one step and the other."),
  ("Es una bifurcación blanda: todo lo que el nodo nuevo acepta lo acepta el antiguo, pero no al revés. Un gasto que supere el hash y falle el script escondido vale para el antiguo y no para el nuevo.",
   "It is a soft fork: everything the new node accepts the old one accepts, but not the other way round. A spend that passes the hash and fails the hidden script is valid for the old node and not for the new."),
  ("Por eso hacía falta que la mayoría del hash aplicara la regla nueva: para que un bloque con un gasto así no llegara lejos. Los mineros lo señalaron escribiendo «/P2SH/» en su coinbase.",
   "That is why most of the hash rate had to apply the new rule: so that a block with such a spend would not get far. Miners signalled it by writing “/P2SH/” in their coinbase."),
  ("Lo que se gana: quien paga no necesita conocer el script, y los 20 bytes caben en una dirección normal, las que empiezan por 3. El coste de un script largo lo paga quien lo usa, al gastar.",
   "What is gained: whoever pays does not need to know the script, and the 20 bytes fit in an ordinary address, those starting with 3. The cost of a long script is paid by whoever uses it, when spending."),
 ],
 link=("github.com/bitcoin/bitcoin · v0.6.0 script.cpp", "https://github.com/bitcoin/bitcoin/blob/v0.6.0/src/script.cpp"))

add(id="src_subsidy", era="halving1",
 title=("El halving en una línea", "The halving in one line"),
 intro=("La política monetaria entera de Bitcoin son cuatro líneas de 2009. El primer halving, en noviembre de 2012, fue la primera vez que la tercera hizo algo.",
        "Bitcoin's whole monetary policy is four lines from 2009. The first halving, in November 2012, was the first time the third one did anything."),
 source=("Bitcoin v0.1.5 (2009) · main.cpp, GetBlockValue()", "Bitcoin v0.1.5 (2009) · main.cpp, GetBlockValue()"),
 code=r'''int64 GetBlockValue(int64 nFees)
{
    int64 nSubsidy = 50 * COIN;

    // Subsidy is cut in half every 4 years
    nSubsidy >>= (nBestHeight / 210000);

    return nSubsidy + nFees;
}''',
 notes=[
  ("nBestHeight / 210000 es una división entera: vale 0 durante los primeros 210.000 bloques, 1 durante los siguientes, y así. No hay fechas: el comentario dice «4 años» porque 210.000 bloques de diez minutos son 3,99 años.",
   "nBestHeight / 210000 is an integer division: it is 0 for the first 210,000 blocks, 1 for the next, and so on. There are no dates: the comment says “4 years” because 210,000 ten-minute blocks are 3.99 years."),
  ("«>>=» desplaza los bits a la derecha: dividir entre dos, tirando el resto. 50 BTC son 5.000.000.000 satoshis; el décimo halving ya deja un número impar (4.882.812) y se pierde medio satoshi por bloque.",
   "“>>=” shifts the bits to the right: dividing by two, dropping the remainder. 50 BTC are 5,000,000,000 satoshis; the tenth halving already leaves an odd number (4,882,812) and half a satoshi per block is lost."),
  ("Por esos restos el total no llega a 21 millones: suma 20.999.999,9769 BTC. Los 21 millones no están escritos aquí; salen de la serie 50 + 25 + 12,5 + … multiplicada por 210.000.",
   "Because of those remainders the total does not reach 21 million: it adds up to 20,999,999.9769 BTC. The 21 million are not written here; they come out of the series 50 + 25 + 12.5 + … times 210,000."),
  ("Tras 33 halvings el subsidio es cero. En C++ desplazar un entero de 64 bits 64 posiciones o más no está definido, así que el código actual lo corta antes a mano: «if (halvings >= 64) return 0».",
   "After 33 halvings the subsidy is zero. In C++ shifting a 64-bit integer by 64 places or more is undefined, so today's code cuts it off earlier by hand: “if (halvings >= 64) return 0”."),
  ("La función devuelve el máximo que la coinbase puede cobrar, no lo que cobra. Un minero puede pedir menos, y esos satoshis no los emite nadie nunca.",
   "The function returns the most the coinbase may claim, not what it claims. A miner can ask for less, and those satoshis are never issued by anyone."),
  ("nFees se suma aparte: es la diferencia entre entradas y salidas de todas las transacciones del bloque. Cuando el subsidio sea cero, será lo único que quede en esa línea.",
   "nFees is added separately: it is the difference between inputs and outputs of all the block's transactions. When the subsidy is zero, it will be all that is left on that line."),
  ("Cambiar el 210000 o el 50 es trivial en el código y casi imposible en la red: cada nodo ejecuta esta cuenta y rechaza el bloque que pague de más.",
   "Changing the 210000 or the 50 is trivial in the code and nearly impossible on the network: every node runs this sum and rejects the block that pays too much."),
 ],
 link=("github.com/bitcoin/bitcoin · v0.1.5 main.cpp", "https://github.com/bitcoin/bitcoin/blob/v0.1.5/main.cpp"))

add(id="src_bdb", era="fork2013",
 title=("La regla que nadie había escrito", "The rule nobody had written"),
 intro=("El 11 de marzo de 2013 la cadena se partió por una línea de configuración de una base de datos. Arriba, la línea de la versión 0.7. Abajo, la regla temporal con la que la 0.8.1 evitó que se repitiera.",
        "On March 11, 2013 the chain split because of one configuration line of a database. Above, the line in version 0.7. Below, the temporary rule with which 0.8.1 kept it from happening again."),
 source=("Bitcoin v0.7.2 · db.cpp, y v0.8.1 · main.cpp, CBlock::CheckBlock()", "Bitcoin v0.7.2 · db.cpp, and v0.8.1 · main.cpp, CBlock::CheckBlock()"),
 code=r'''// v0.7.2, db.cpp: opening the Berkeley DB environment
dbenv.set_lk_max_locks(10000);
dbenv.set_lk_max_objects(10000);

// v0.8.1, main.cpp: CheckBlock()
// Special short-term limits to avoid 10,000 BDB lock limit:
if (GetBlockTime() >= 1363867200 && // start enforcing
                                    // 21 March 2013, noon GMT
    GetBlockTime() < 1368576000)    // stop enforcing
                                    // 15 May 2013 00:00:00
{
    // Rule is: #unique txids referenced <= 4,500
    // ... to prevent 10,000 BDB lock exhaustion on old clients
    set<uint256> setTxIn;
    for (size_t i = 0; i < vtx.size(); i++)
    {
        setTxIn.insert(vtx[i].GetHash());
        if (i == 0) continue; // skip coinbase txin
        BOOST_FOREACH(const CTxIn& txin, vtx[i].vin)
            setTxIn.insert(txin.prevout.hash);
    }
    size_t nTxids = setTxIn.size();
    if (nTxids > 4500)
        return error("15 May maxlocks violation");
}''',
 notes=[
  ("Hasta la 0.7, Bitcoin guardaba el índice de transacciones en Berkeley DB. Al conectar un bloque, la base de datos bloquea cada registro que toca hasta terminar, y tenía un tope: 10.000 bloqueos.",
   "Up to 0.7, Bitcoin kept its transaction index in Berkeley DB. When connecting a block, the database locks every record it touches until it finishes, and it had a ceiling: 10,000 locks."),
  ("Nadie lo pensó como una regla. Era un ajuste de rendimiento. Pero un bloque que tocara demasiados registros hacía fallar la base de datos, y el nodo lo rechazaba: en la práctica, una regla de consenso que no estaba en ningún documento.",
   "Nobody thought of it as a rule. It was a performance setting. But a block touching too many records made the database fail, and the node rejected it: in practice, a consensus rule that was in no document."),
  ("La 0.8 cambió de base de datos, a LevelDB, que no tiene ese tope. Aceptó sin problemas un bloque de casi 1 MB con más de 1.700 transacciones que la 0.7 no podía procesar. Dos versiones, dos cadenas.",
   "0.8 changed database, to LevelDB, which has no such ceiling. It accepted without trouble a block of nearly 1 MB with over 1,700 transactions that 0.7 could not process. Two versions, two chains."),
  ("Lo peor: el fallo de la 0.7 no era determinista. Dependía del estado del disco y de qué más había procesado ese nodo, así que dos nodos con la 0.7 podían discrepar sobre el mismo bloque.",
   "The worst part: 0.7's failure was not deterministic. It depended on the state of the disk and on what else that node had processed, so two nodes on 0.7 could disagree about the same block."),
  ("La 0.8.1 convierte el accidente en una regla escrita y temporal. Cuenta los identificadores distintos que toca el bloque, los de sus transacciones y los de las que gastan, y lo rechaza si pasan de 4.500, muy por debajo de lo que rompía la 0.7.",
   "0.8.1 turns the accident into a written, temporary rule. It counts the distinct identifiers the block touches, those of its transactions and of the ones they spend, and rejects it if they exceed 4,500, well below what broke 0.7."),
  ("Las dos fechas van dentro del código, como segundos Unix. La regla empieza el 21 de marzo y deja de aplicarse el 15 de mayo: dos meses para que todo el mundo actualizara o subiera el tope a mano.",
   "Both dates are inside the code, as Unix seconds. The rule starts on March 21 and stops applying on May 15: two months for everyone to upgrade or raise the ceiling by hand."),
  ("Dejar de aplicarla era, esa vez sí, una bifurcación dura anunciada: desde entonces podían llegar bloques que la 0.7 sin retocar no entendía. Pasó el 16 de agosto de 2013, en el bloque 252.451.",
   "Ceasing to apply it was, this time, an announced hard fork: from then on blocks could arrive that an unmodified 0.7 did not understand. It happened on August 16, 2013, at block 252,451."),
  ("La lección que quedó: el consenso no es lo que dice la documentación, es lo que hace el programa que ejecuta la mayoría, fallos incluidos.",
   "The lesson that stayed: consensus is not what the documentation says, it is what the program most people run does, bugs included."),
 ],
 link=("BIP 50 · March 2013 chain fork post-mortem", "https://github.com/bitcoin/bips/blob/master/bip-0050.mediawiki"))

add(id="src_cltv", era="halving2",
 title=("OP_CHECKLOCKTIMEVERIFY: un NOP reciclado", "OP_CHECKLOCKTIMEVERIFY: a recycled NOP"),
 intro=("Satoshi dejó diez instrucciones que no hacían nada, OP_NOP1 a OP_NOP10. En 2015 una de ellas pasó a significar «este dinero no se mueve antes de tal fecha». Es la base de los canales de pago y de los intercambios atómicos.",
        "Satoshi left ten instructions that did nothing, OP_NOP1 to OP_NOP10. In 2015 one of them came to mean “this money does not move before such a date”. It is the basis of payment channels and atomic swaps."),
 source=("Bitcoin Core v0.12.1 (2016) · script/interpreter.cpp, EvalScript() · comentarios resumidos", "Bitcoin Core v0.12.1 (2016) · script/interpreter.cpp, EvalScript() · comments abridged"),
 code=r'''case OP_CHECKLOCKTIMEVERIFY:
{
    if (!(flags & SCRIPT_VERIFY_CHECKLOCKTIMEVERIFY)) {
        // not enabled; treat as a NOP2
        ...
        break;
    }

    if (stack.size() < 1)
        return set_error(serror,
            SCRIPT_ERR_INVALID_STACK_OPERATION);

    // ... we tell CScriptNum to accept up to 5-byte bignums,
    // which are good until 2**39-1, well beyond the 2**32-1
    // limit of the nLockTime field itself.
    const CScriptNum nLockTime(stacktop(-1),
                               fRequireMinimal, 5);

    if (nLockTime < 0)
        return set_error(serror,
            SCRIPT_ERR_NEGATIVE_LOCKTIME);

    // Actually compare the specified lock time with the
    // transaction.
    if (!checker.CheckLockTime(nLockTime))
        return set_error(serror,
            SCRIPT_ERR_UNSATISFIED_LOCKTIME);

    break;
}''',
 notes=[
  ("Para un nodo antiguo esta instrucción sigue siendo OP_NOP2: no hace nada y el script continúa. Para uno nuevo puede hacer fallar el script. Más estricto, nunca más laxo: bifurcación blanda.",
   "To an old node this instruction is still OP_NOP2: it does nothing and the script goes on. To a new one it can make the script fail. Stricter, never looser: a soft fork."),
  ("Por eso no quita nada de la pila. Si lo hiciera, el nodo antiguo y el nuevo acabarían con pilas distintas y dejarían de estar de acuerdo. El script tiene que añadir un OP_DROP después.",
   "That is why it removes nothing from the stack. If it did, the old node and the new one would end up with different stacks and stop agreeing. The script has to add an OP_DROP afterwards."),
  ("La instrucción no mira el reloj. Compara el número del script con el campo nLockTime de la transacción que gasta, y ese campo ya impedía, desde 2009, que la transacción entrara en un bloque antes de tiempo.",
   "The instruction does not look at the clock. It compares the number in the script with the nLockTime field of the spending transaction, and that field already kept, since 2009, the transaction out of a block before its time."),
  ("Así una condición del script se convierte en una regla que ya comprobaban todos los nodos. Un script no puede preguntar la hora, pero sí exigir que la transacción diga una.",
   "That way a condition in the script becomes a rule every node was already checking. A script cannot ask the time, but it can require the transaction to state one."),
  ("nLockTime por debajo de 500.000.000 es una altura de bloque; por encima, segundos Unix. CheckLockTime rechaza comparar uno con otro: el script y la transacción deben hablar en la misma unidad.",
   "nLockTime below 500,000,000 is a block height; above, Unix seconds. CheckLockTime refuses to compare one with the other: the script and the transaction must speak in the same unit."),
  ("El comentario sobre los 5 bytes evita un problema del año 2038: los números de script son de 4 bytes con signo, y una fecha en segundos dejaría de caber.",
   "The comment about 5 bytes avoids a year 2038 problem: script numbers are 4 bytes signed, and a date in seconds would stop fitting."),
  ("Con esto se escribe «o me pagas con este secreto, o recupero mi dinero pasada esta fecha»: el contrato de un intercambio atómico. Se activó en el bloque 388.381, en diciembre de 2015.",
   "With this one writes “either you pay me with this secret, or I get my money back after this date”: the contract of an atomic swap. It activated at block 388,381, in December 2015."),
 ],
 link=("BIP 65 · OP_CHECKLOCKTIMEVERIFY", "https://github.com/bitcoin/bips/blob/master/bip-0065.mediawiki"))

add(id="src_weight", era="segwit",
 title=("SegWit por dentro: peso y compromiso", "SegWit inside: weight and commitment"),
 intro=("Dos piezas de la validación de bloques que llegaron con SegWit. La primera sustituye el megabyte por el peso. La segunda ata las firmas al bloque sin tocar lo que ve un nodo antiguo.",
        "Two pieces of block validation that came with SegWit. The first replaces the megabyte with weight. The second ties the signatures to the block without touching what an old node sees."),
 source=("Bitcoin Core v0.14.0 (2017) · primitives/block.cpp y validation.cpp · líneas largas partidas, errores abreviados", "Bitcoin Core v0.14.0 (2017) · primitives/block.cpp and validation.cpp · long lines split, errors shortened"),
 code=r'''int64_t GetBlockWeight(const CBlock& block)
{
    // weight = (stripped_size * 4) + witness_size ... is
    // identical to: weight = (stripped_size * 3) + total_size.
    return ::GetSerializeSize(block, SER_NETWORK,
               PROTOCOL_VERSION | SERIALIZE_TRANSACTION_NO_WITNESS)
           * (WITNESS_SCALE_FACTOR - 1)
         + ::GetSerializeSize(block, SER_NETWORK,
               PROTOCOL_VERSION);
}

// validation.cpp, ContextualCheckBlock()
int commitpos = GetWitnessCommitmentIndex(block);
if (commitpos != -1) {
    uint256 hashWitness =
        BlockWitnessMerkleRoot(block, &malleated);
    ...
    CHash256().Write(hashWitness.begin(), 32)
        .Write(&block.vtx[0]->vin[0]
                   .scriptWitness.stack[0][0], 32)
        .Finalize(hashWitness.begin());
    if (memcmp(hashWitness.begin(),
            &block.vtx[0]->vout[commitpos].scriptPubKey[6], 32))
        return state.DoS(100, false, REJECT_INVALID,
                         "bad-witness-merkle-match", ...);
    fHaveWitness = true;
}
...
if (GetBlockWeight(block) > MAX_BLOCK_WEIGHT)
    return state.DoS(100, false, REJECT_INVALID,
                     "bad-blk-weight", ...);''',
 notes=[
  ("El bloque se serializa dos veces: sin los testigos (las firmas) y con ellos. El primer tamaño cuenta tres veces y el total una. Un byte normal pesa 4; un byte de firma, 1.",
   "The block is serialised twice: without the witnesses (the signatures) and with them. The first size counts three times and the total once. An ordinary byte weighs 4; a signature byte, 1."),
  ("MAX_BLOCK_WEIGHT es 4.000.000. Un bloque sin ningún testigo pesa cuatro veces su tamaño, así que su tope sigue siendo exactamente 1 MB: la regla antigua es un caso particular de la nueva.",
   "MAX_BLOCK_WEIGHT is 4,000,000. A block with no witnesses weighs four times its size, so its ceiling is still exactly 1 MB: the old rule is a special case of the new one."),
  ("El nodo antiguo pide los bloques sin testigos, y eso es lo que recibe. La parte que ve nunca pasa de 1 MB, de modo que su comprobación de tamaño sigue cumpliéndose sin que nadie la haya tocado.",
   "The old node asks for blocks without witnesses, and that is what it receives. The part it sees never exceeds 1 MB, so its size check keeps passing without anyone having touched it."),
  ("Pero entonces las firmas no están cubiertas por el hash de la cabecera, que solo resume las transacciones sin testigos. Hace falta atarlas de otro modo, y eso hace la segunda mitad.",
   "But then the signatures are not covered by the header's hash, which only summarises the transactions without witnesses. They have to be tied down some other way, and that is what the second half does."),
  ("Se construye un segundo árbol de Merkle con los hashes que sí incluyen los testigos. Su raíz, combinada con 32 bytes reservados, debe aparecer en una salida de la coinbase que empieza por 6a24aa21a9ed.",
   "A second Merkle tree is built with the hashes that do include the witnesses. Its root, combined with 32 reserved bytes, must appear in an output of the coinbase that starts with 6a24aa21a9ed."),
  ("0x6a es OP_RETURN: una salida que nadie puede gastar. Para un nodo antiguo es un dato sin significado dentro de una transacción corriente. Como la coinbase sí está en el árbol normal, la cabecera acaba comprometiéndose con todo.",
   "0x6a is OP_RETURN: an output nobody can spend. To an old node it is meaningless data inside an ordinary transaction. As the coinbase is in the normal tree, the header ends up committing to everything."),
  ("scriptPubKey[6]: los seis primeros bytes son el prefijo, y el compromiso son los 32 siguientes. Esos 32 bytes reservados de la coinbase se dejaron para futuras ampliaciones.",
   "scriptPubKey[6]: the first six bytes are the prefix, and the commitment is the next 32. Those 32 reserved bytes in the coinbase were left for future extensions."),
  ("El descuento de las firmas no es un regalo. Una salida sin gastar la guardan todos los nodos para siempre; una firma se comprueba una vez y puede olvidarse. El peso cobra más por lo que más cuesta a la red.",
   "The signature discount is not a gift. An unspent output is stored by every node for ever; a signature is checked once and can be forgotten. Weight charges more for what costs the network more."),
 ],
 link=("BIP 141 · Segregated Witness", "https://github.com/bitcoin/bips/blob/master/bip-0141.mediawiki"))

add(id="src_versionbits", era="segwit",
 title=("BIP 9: la máquina de estados de una activación", "BIP 9: the state machine of an activation"),
 intro=("Cómo decide un nodo, mirando solo la cadena, si una regla nueva está en vigor. Es el mecanismo que usó SegWit, y el que la tuvo bloqueada durante meses al 30 %.",
        "How a node decides, looking only at the chain, whether a new rule is in force. It is the mechanism SegWit used, and the one that kept it stuck for months at 30%."),
 source=("Bitcoin Core v0.14.0 (2017) · versionbits.cpp, GetStateFor() · resumido", "Bitcoin Core v0.14.0 (2017) · versionbits.cpp, GetStateFor() · abridged"),
 code=r'''switch (state) {
    case THRESHOLD_DEFINED: {
        if (pindexPrev->GetMedianTimePast() >= nTimeTimeout) {
            stateNext = THRESHOLD_FAILED;
        } else if (pindexPrev->GetMedianTimePast()
                       >= nTimeStart) {
            stateNext = THRESHOLD_STARTED;
        }
        break;
    }
    case THRESHOLD_STARTED: {
        if (pindexPrev->GetMedianTimePast() >= nTimeTimeout) {
            stateNext = THRESHOLD_FAILED;
            break;
        }
        // We need to count
        const CBlockIndex* pindexCount = pindexPrev;
        int count = 0;
        for (int i = 0; i < nPeriod; i++) {
            if (Condition(pindexCount, params)) {
                count++;
            }
            pindexCount = pindexCount->pprev;
        }
        if (count >= nThreshold) {
            stateNext = THRESHOLD_LOCKED_IN;
        }
        break;
    }
    case THRESHOLD_LOCKED_IN: {
        // Always progresses into ACTIVE.
        stateNext = THRESHOLD_ACTIVE;
        break;
    }
    case THRESHOLD_FAILED:
    case THRESHOLD_ACTIVE: {
        // Nothing happens, these are terminal states.
        break;
    }
}''',
 notes=[
  ("Cinco estados: definida, iniciada, fijada, activa y fallida. El estado solo cambia en las fronteras de periodo, cada 2016 bloques, las mismas ventanas del reajuste de dificultad.",
   "Five states: defined, started, locked in, active and failed. The state only changes at period boundaries, every 2016 blocks, the same windows as the difficulty retarget."),
  ("Las fechas se comparan con GetMedianTimePast(), la mediana de los once últimos bloques, no con la hora de un bloque ni con el reloj del nodo. Un solo minero no puede adelantar ni retrasar el calendario.",
   "Dates are compared with GetMedianTimePast(), the median of the last eleven blocks, not with one block's time nor with the node's clock. A single miner cannot move the calendar forward or back."),
  ("En el estado «iniciada» se cuentan los bloques del periodo cuya versión lleva encendido el bit de la propuesta. Para SegWit, el bit 1, y nThreshold era 1.916 de 2.016: el 95 %.",
   "In the “started” state the blocks of the period whose version has the proposal's bit set are counted. For SegWit, bit 1, and nThreshold was 1,916 of 2,016: 95%."),
  ("Señalizar no es aplicar la regla: es un minero diciendo «estoy preparado». Lo que da fuerza a la regla son los nodos que la ejecutan cuando el estado pasa a activo.",
   "Signalling is not enforcing the rule: it is a miner saying “I am ready”. What gives the rule force is the nodes that run it once the state becomes active."),
  ("Entre «fijada» y «activa» pasa un periodo entero, dos semanas, sin condiciones. Es el aviso: todo el mundo sabe ya la altura exacta en que cambian las reglas.",
   "Between “locked in” and “active” a whole period passes, two weeks, unconditionally. It is the notice: everyone already knows the exact height at which the rules change."),
  ("El punto débil está en la rama de la cuenta. Con un umbral del 95 %, un 6 % del hash rate basta para que una propuesta no avance, y eso pasó con SegWit durante medio año.",
   "The weak point is in the counting branch. With a 95% threshold, 6% of the hash rate is enough to stop a proposal advancing, and that happened with SegWit for half a year."),
  ("La salida no fue tocar este código, sino añadir otra regla alrededor: nodos que desde cierta fecha rechazaban los bloques sin la señal. Los mineros, para no perder bloques, señalizaron, y el contador llegó al 100 %.",
   "The way out was not to touch this code but to add another rule around it: nodes that from a certain date rejected blocks without the signal. Miners, so as not to lose blocks, signalled, and the counter reached 100%."),
  ("Taproot, en 2021, usó una variante con el umbral en el 90 % y una fecha mínima de activación. Es lo que señalizas tú en ese capítulo.",
   "Taproot, in 2021, used a variant with the threshold at 90% and a minimum activation date. It is what you signal yourself in that chapter."),
 ],
 link=("BIP 9 · Version bits with timeout and delay", "https://github.com/bitcoin/bips/blob/master/bip-0009.mediawiki"))

add(id="src_taproot", era="taproot",
 title=("Taproot: comprobar una rama que nadie más ve", "Taproot: checking a branch nobody else sees"),
 intro=("Una salida Taproot es una sola clave pública de 32 bytes. Puede gastarse con una firma, o enseñando un script escondido dentro de la clave. Esta función comprueba que el script que alguien enseña estaba de verdad ahí.",
        "A Taproot output is a single 32-byte public key. It can be spent with one signature, or by showing a script hidden inside the key. This function checks that the script someone shows really was in there."),
 source=("Bitcoin Core v0.21.1 (2021) · script/interpreter.cpp · líneas largas partidas", "Bitcoin Core v0.21.1 (2021) · script/interpreter.cpp · long lines split"),
 code=r'''static bool VerifyTaprootCommitment(
    const std::vector<unsigned char>& control,
    const std::vector<unsigned char>& program,
    const CScript& script, uint256& tapleaf_hash)
{
    const int path_len = (control.size() -
        TAPROOT_CONTROL_BASE_SIZE) / TAPROOT_CONTROL_NODE_SIZE;
    const XOnlyPubKey p{uint256(std::vector<unsigned char>(
        control.begin() + 1,
        control.begin() + TAPROOT_CONTROL_BASE_SIZE))};
    const XOnlyPubKey q{uint256(program)};
    tapleaf_hash = (CHashWriter(HASHER_TAPLEAF)
        << uint8_t(control[0] & TAPROOT_LEAF_MASK)
        << script).GetSHA256();
    uint256 k = tapleaf_hash;
    for (int i = 0; i < path_len; ++i) {
        CHashWriter ss_branch{HASHER_TAPBRANCH};
        Span<const unsigned char> node(control.data() +
            TAPROOT_CONTROL_BASE_SIZE +
            TAPROOT_CONTROL_NODE_SIZE * i,
            TAPROOT_CONTROL_NODE_SIZE);
        if (std::lexicographical_compare(k.begin(), k.end(),
                node.begin(), node.end())) {
            ss_branch << k << node;
        } else {
            ss_branch << node << k;
        }
        k = ss_branch.GetSHA256();
    }
    k = (CHashWriter(HASHER_TAPTWEAK)
        << MakeSpan(p) << k).GetSHA256();
    return q.CheckPayToContract(p, k, control[0] & 1);
}''',
 notes=[
  ("Entran tres cosas. «program» son los 32 bytes de la salida: la clave q, a la vista en la cadena. «script» es la rama que se quiere usar. «control» es la prueba: un byte, la clave interna p y los hashes hermanos del árbol.",
   "Three things come in. “program” is the output's 32 bytes: the key q, in plain view on the chain. “script” is the branch to be used. “control” is the proof: one byte, the internal key p and the sibling hashes of the tree."),
  ("El bloque de control mide 33 bytes más 32 por cada nivel del árbol. De ahí path_len: cuántos hashes hermanos trae. Con cero, el script es el árbol entero.",
   "The control block is 33 bytes plus 32 for each level of the tree. Hence path_len: how many sibling hashes it carries. With zero, the script is the whole tree."),
  ("Primero se calcula el hash de la hoja: la versión de hoja y el script. Luego se sube nivel a nivel, juntando cada vez con el hermano. Es una prueba de Merkle como las de 2009.",
   "First the leaf hash is computed: the leaf version and the script. Then it climbs level by level, each time joining with the sibling. It is a Merkle proof like those of 2009."),
  ("La comparación lexicográfica ordena cada pareja antes de hashearla, menor primero. Así la prueba no tiene que decir si el hermano va a la izquierda o a la derecha.",
   "The lexicographical comparison orders each pair before hashing it, smaller first. That way the proof need not say whether the sibling goes on the left or on the right."),
  ("HASHER_TAPLEAF, TAPBRANCH y TAPTWEAK son SHA-256 con una etiqueta delante, distinta para cada uso. Un hash de hoja nunca puede confundirse con uno de rama, ni con un hash de otro protocolo.",
   "HASHER_TAPLEAF, TAPBRANCH and TAPTWEAK are SHA-256 with a tag in front, a different one for each use. A leaf hash can never be mistaken for a branch hash, nor for a hash of another protocol."),
  ("La última línea es la clave del diseño. Comprueba que q = p + H(p, raíz)·G: la clave pública de la salida es la clave interna desplazada por un número que depende del árbol de scripts.",
   "The last line is the heart of the design. It checks that q = p + H(p, root)·G: the output's public key is the internal key shifted by a number that depends on the tree of scripts."),
  ("Consecuencia: quien gasta con una firma normal no revela que hubiera scripts, y quien usa un script revela solo ese y no los demás. En la cadena todas las salidas Taproot parecen iguales.",
   "Consequence: whoever spends with an ordinary signature does not reveal that there were scripts, and whoever uses a script reveals only that one and not the rest. On the chain all Taproot outputs look alike."),
  ("control[0] & 1 es la paridad de la coordenada y de q. Las claves de Taproot guardan solo la x, 32 bytes en vez de 33, y ese bit dice cuál de los dos puntos posibles es.",
   "control[0] & 1 is the parity of q's y coordinate. Taproot keys store only x, 32 bytes instead of 33, and that bit says which of the two possible points it is."),
 ],
 link=("BIP 341 · Taproot: SegWit version 1 spending rules", "https://github.com/bitcoin/bips/blob/master/bip-0341.mediawiki"))

add(id="src_template", era="halving4",
 title=("Cómo se llena un bloque hoy", "How a block is filled today"),
 intro=("El bucle con el que Bitcoin Core elige qué transacciones entran en la plantilla de un bloque. Es el código que decide los ingresos por comisiones de un minero, y el que un pool ejecuta por ti si no construyes tus plantillas.",
        "The loop with which Bitcoin Core chooses which transactions go into a block's template. It is the code that decides a miner's fee income, and the one a pool runs for you if you do not build your own templates."),
 source=("Bitcoin Core v30.0 (2025) · node/miner.cpp, BlockAssembler::addPackageTxs() · muy resumido", "Bitcoin Core v30.0 (2025) · node/miner.cpp, BlockAssembler::addPackageTxs() · heavily abridged"),
 code=r'''auto mi = mempool.mapTx.get<ancestor_score>().begin();
...
while (mi != mempool.mapTx.get<ancestor_score>().end() ||
       !mapModifiedTx.empty()) {
    ...
    uint64_t packageSize = iter->GetSizeWithAncestors();
    CAmount packageFees = iter->GetModFeesWithAncestors();
    int64_t packageSigOpsCost =
        iter->GetSigOpCostWithAncestors();
    ...
    if (packageFees <
        m_options.blockMinFeeRate.GetFee(packageSize)) {
        // Everything else we might consider has a lower
        // fee rate
        return;
    }

    if (!TestPackage(packageSize, packageSigOpsCost)) {
        ...
        ++nConsecutiveFailed;
        if (nConsecutiveFailed > MAX_CONSECUTIVE_FAILURES &&
            nBlockWeight + BLOCK_FULL_ENOUGH_WEIGHT_DELTA >
                m_options.nBlockMaxWeight) {
            // Give up if we're close to full and haven't
            // succeeded in a while
            break;
        }
        continue;
    }
    ...
}''',
 notes=[
  ("mapTx es la mempool, y ancestor_score uno de sus índices: las transacciones ordenadas por comisión por unidad de tamaño, contando a sus antepasados sin confirmar. El bucle empieza por la mejor.",
   "mapTx is the mempool, and ancestor_score one of its indexes: transactions sorted by fee per unit of size, counting their unconfirmed ancestors. The loop starts with the best."),
  ("Se evalúan paquetes, no transacciones sueltas. Una transacción no puede entrar sin las que gasta, así que se mira el tamaño y la comisión del conjunto: ella y todos sus antepasados pendientes.",
   "Packages are evaluated, not single transactions. A transaction cannot go in without the ones it spends, so the size and fee of the set are looked at: it and all its pending ancestors."),
  ("Eso hace posible «el hijo paga por el padre»: una transacción atascada por comisión baja sube en la cola si alguien gasta su salida con una comisión alta. El paquete entero se vuelve rentable.",
   "That makes “child pays for parent” possible: a transaction stuck on a low fee moves up the queue if someone spends its output with a high fee. The whole package becomes worth it."),
  ("mapModifiedTx existe por lo mismo. Cuando un antepasado ya entró en el bloque, la puntuación de sus descendientes queda anticuada: se recalculan aparte y compiten con el resto.",
   "mapModifiedTx exists for the same reason. Once an ancestor is already in the block, its descendants' score is out of date: they are recalculated separately and compete with the rest."),
  ("El primer «return» es el final normal: como la lista está ordenada, si el mejor candidato que queda no llega a la comisión mínima, ninguno de los siguientes llegará.",
   "The first “return” is the normal ending: as the list is sorted, if the best candidate left does not reach the minimum fee, none of the following will."),
  ("TestPackage mira si el paquete cabe: peso y operaciones de firma. Si no cabe se prueba el siguiente, y tras mil fallos seguidos con el bloque a menos de 4.000 unidades de peso del tope, se da por lleno.",
   "TestPackage checks whether the package fits: weight and signature operations. If it does not, the next is tried, and after a thousand failures in a row with the block within 4,000 weight units of the ceiling, it is taken as full."),
  ("Es un algoritmo voraz: coge lo mejor disponible en cada paso. No garantiza el bloque óptimo, que es un problema de la mochila, pero se acerca mucho y termina en milisegundos.",
   "It is a greedy algorithm: it takes the best available at each step. It does not guarantee the optimal block, which is a knapsack problem, but it comes very close and finishes in milliseconds."),
  ("Nada de esto es consenso. Un minero puede llenar su bloque como quiera, dejar fuera lo que quiera o minar uno vacío. Las reglas dicen qué bloque es válido, no cuál conviene.",
   "None of this is consensus. A miner can fill its block as it likes, leave out what it likes or mine an empty one. The rules say which block is valid, not which one pays best."),
  ("Por eso importa quién ejecuta este bucle. En un pool lo ejecuta el pool. Con plantillas propias lo ejecuta tu nodo, con tu mempool y tus criterios.",
   "That is why it matters who runs this loop. In a pool the pool runs it. With your own templates your node runs it, with your mempool and your criteria."),
 ],
 link=("github.com/bitcoin/bitcoin · v30.0 node/miner.cpp", "https://github.com/bitcoin/bitcoin/blob/v30.0/src/node/miner.cpp"))
