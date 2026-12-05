# Source-code entries, part 1. Each: id, era, title(es,en), intro(es,en),
# source(es,en), code, notes[(es,en)], link(label,url)
E = []
def add(**k): E.append(k)

add(id="src_genesis", era="genesis",
 title=("El bloque génesis, escrito a mano", "The genesis block, written by hand"),
 intro=("El primer bloque no se minó como los demás: viene escrito dentro del programa. Esta es la función que lo reconstruye en cada nodo al arrancar por primera vez.",
        "The first block was not mined like the rest: it is written inside the program. This is the function that rebuilds it on every node the first time it starts."),
 source=("Bitcoin v0.1.5 (2009) · main.cpp, LoadBlockIndex() · líneas largas partidas, clave abreviada", "Bitcoin v0.1.5 (2009) · main.cpp, LoadBlockIndex() · long lines split, key shortened"),
 code=r'''// Genesis block
char* pszTimestamp = "The Times 03/Jan/2009 Chancellor "
                     "on brink of second bailout for banks";
CTransaction txNew;
txNew.vin.resize(1);
txNew.vout.resize(1);
txNew.vin[0].scriptSig = CScript() << 486604799
    << CBigNum(4)
    << vector<unsigned char>((unsigned char*)pszTimestamp,
           (unsigned char*)pszTimestamp + strlen(pszTimestamp));
txNew.vout[0].nValue       = 50 * COIN;
txNew.vout[0].scriptPubKey = CScript()
    << CBigNum("0x5F1DF16B2B704C8A578D0B...") << OP_CHECKSIG;
CBlock block;
block.vtx.push_back(txNew);
block.hashPrevBlock = 0;
block.hashMerkleRoot = block.BuildMerkleTree();
block.nVersion = 1;
block.nTime    = 1231006505;
block.nBits    = 0x1d00ffff;
block.nNonce   = 2083236893;

assert(block.GetHash() == hashGenesisBlock);''',
 notes=[
  ("La transacción tiene una entrada y una salida. La entrada no gasta nada: es una coinbase, y su scriptSig es espacio libre. Satoshi mete ahí tres cosas: 486604799 (es 0x1d00ffff, la dificultad, en decimal), el número 4 y el titular del Times.",
   "The transaction has one input and one output. The input spends nothing: it is a coinbase, and its scriptSig is free space. Satoshi puts three things there: 486604799 (that is 0x1d00ffff, the difficulty, in decimal), the number 4 and the Times headline."),
  ("El titular es una marca de tiempo: demuestra que el bloque no pudo crearse antes del 3 de enero de 2009. No hace falta fiarse de nadie; basta con comprobar que el hash contiene ese texto.",
   "The headline is a timestamp: it proves the block could not have been made before January 3, 2009. Nobody needs to be trusted; checking that the hash covers that text is enough."),
  ("La salida paga 50 * COIN a un script «<clave pública> OP_CHECKSIG»: pago directo a clave pública (P2PK), sin dirección. Las direcciones que empiezan por 1 son un hash de esa clave y llegaron como comodidad.",
   "The output pays 50 * COIN to a script “<public key> OP_CHECKSIG”: pay to public key (P2PK), no address. Addresses starting with 1 are a hash of that key and came as a convenience."),
  ("hashPrevBlock = 0: no hay bloque anterior. El resto de la cabecera es la de cualquier bloque: versión, raíz de Merkle (aquí, el hash de la única transacción), hora en segundos Unix, nBits y nonce.",
   "hashPrevBlock = 0: there is no previous block. The rest of the header is that of any block: version, Merkle root (here, the hash of the only transaction), time in Unix seconds, nBits and nonce."),
  ("nNonce = 2083236893 es el intento que funcionó. El hash resultante tiene más ceros de los que pedía nBits: empieza por 000000000019d6…, diez ceros hexadecimales cuando bastaban ocho.",
   "nNonce = 2083236893 is the try that worked. The resulting hash has more zeros than nBits asked for: it starts 000000000019d6…, ten hex zeros where eight were enough."),
  ("El assert final es la regla más dura de Bitcoin: un nodo cuyo bloque 0 no tenga exactamente ese hash no arranca. Toda la cadena cuelga de este punto fijo.",
   "The final assert is Bitcoin's hardest rule: a node whose block 0 does not have exactly that hash does not start. The whole chain hangs from this fixed point."),
  ("Una rareza: por cómo se escribió el programa, los 50 BTC de este bloque no están en la base de datos de monedas y no se pueden gastar.",
   "An oddity: because of how the program was written, this block's 50 BTC are not in the database of coins and cannot be spent."),
 ],
 link=("github.com/bitcoin/bitcoin · v0.1.5 main.cpp", "https://github.com/bitcoin/bitcoin/blob/v0.1.5/main.cpp"))

add(id="src_checkblock", era="genesis",
 title=("CheckBlock: lo que se le pide a un bloque", "CheckBlock: what is asked of a block"),
 intro=("Antes de mirar la cadena, un nodo comprueba el bloque por sí solo. Son las reglas que no dependen de nada más: se pueden verificar aunque el bloque anterior aún no haya llegado.",
        "Before looking at the chain, a node checks the block on its own. These are the rules that depend on nothing else: they can be verified even if the previous block has not arrived yet."),
 source=("Bitcoin v0.1.5 (2009) · main.cpp, CBlock::CheckBlock() · mensajes de error abreviados", "Bitcoin v0.1.5 (2009) · main.cpp, CBlock::CheckBlock() · error messages shortened"),
 code=r'''bool CBlock::CheckBlock() const
{
    // Size limits
    if (vtx.empty() || vtx.size() > MAX_SIZE ||
        ::GetSerializeSize(*this, SER_DISK) > MAX_SIZE)
        return error("size limits failed");

    // Check timestamp
    if (nTime > GetAdjustedTime() + 2 * 60 * 60)
        return error("timestamp too far in the future");

    // First transaction must be coinbase, the rest must not be
    if (vtx.empty() || !vtx[0].IsCoinBase())
        return error("first tx is not coinbase");
    for (int i = 1; i < vtx.size(); i++)
        if (vtx[i].IsCoinBase())
            return error("more than one coinbase");

    // Check transactions
    foreach(const CTransaction& tx, vtx)
        if (!tx.CheckTransaction())
            return error("CheckTransaction failed");

    // Check proof of work matches claimed amount
    if (CBigNum().SetCompact(nBits) > bnProofOfWorkLimit)
        return error("nBits below minimum work");
    if (GetHash() > CBigNum().SetCompact(nBits).getuint256())
        return error("hash doesn't match nBits");

    // Check merkleroot
    if (hashMerkleRoot != BuildMerkleTree())
        return error("hashMerkleRoot mismatch");

    return true;
}''',
 notes=[
  ("MAX_SIZE era 0x02000000: 32 MB. En 2009 no existía el límite de 1 MB; llegó en 2010, primero solo para los bloques que el propio nodo construía.",
   "MAX_SIZE was 0x02000000: 32 MB. In 2009 the 1 MB limit did not exist; it came in 2010, at first only for the blocks the node itself built."),
  ("La hora no puede ir más de dos horas por delante del reloj ajustado del nodo (la mediana de lo que dicen sus vecinos). Por detrás hay otra regla, en AcceptBlock: debe superar la mediana de los once bloques anteriores.",
   "The time cannot be more than two hours ahead of the node's adjusted clock (the median of what its peers say). Behind, there is another rule, in AcceptBlock: it must exceed the median of the previous eleven blocks."),
  ("Exactamente una coinbase y en primer lugar. Es la única transacción sin entradas reales, y por eso es donde nacen las monedas nuevas.",
   "Exactly one coinbase, and first. It is the only transaction with no real inputs, which is why new coins are born there."),
  ("La prueba de trabajo son dos comparaciones. nBits no puede pedir menos que el mínimo de la red, y el hash de la cabecera, leído como un número de 256 bits, no puede ser mayor que el objetivo que nBits codifica.",
   "The proof of work is two comparisons. nBits cannot ask for less than the network minimum, and the header's hash, read as a 256-bit number, cannot be greater than the target nBits encodes."),
  ("Aquí no se comprueba que nBits sea la dificultad correcta para esta altura: eso necesita la cadena y se hace después, en AcceptBlock, con GetNextWorkRequired.",
   "This does not check that nBits is the right difficulty for this height: that needs the chain and is done later, in AcceptBlock, with GetNextWorkRequired."),
  ("Recalcular la raíz de Merkle une las transacciones a la cabecera. Cambiar un solo byte de cualquier transacción cambia la raíz, luego el hash, y la prueba de trabajo deja de valer.",
   "Recomputing the Merkle root ties the transactions to the header. Changing one byte of any transaction changes the root, then the hash, and the proof of work no longer holds."),
  ("Nada en esta función sabe quién mandó el bloque. Un bloque es válido o no lo es; no hay remitentes de confianza.",
   "Nothing in this function knows who sent the block. A block is valid or it is not; there are no trusted senders."),
 ],
 link=("github.com/bitcoin/bitcoin · v0.1.5 main.cpp", "https://github.com/bitcoin/bitcoin/blob/v0.1.5/main.cpp"))

add(id="src_retarget", era="difficulty",
 title=("GetNextWorkRequired, tal como lo escribió Satoshi", "GetNextWorkRequired, as Satoshi wrote it"),
 intro=("La regla que mantiene los diez minutos cabe en treinta líneas y casi no ha cambiado desde 2009. Se ejecuta en cada bloque, y casi siempre devuelve lo mismo que el bloque anterior.",
        "The rule that keeps the ten minutes fits in thirty lines and has hardly changed since 2009. It runs on every block, and nearly always returns the same as the block before."),
 source=("Bitcoin v0.1.5 (2009) · main.cpp · sin las líneas de depuración", "Bitcoin v0.1.5 (2009) · main.cpp · debug lines left out"),
 code=r'''const unsigned int nTargetTimespan = 14 * 24 * 60 * 60;
const unsigned int nTargetSpacing = 10 * 60;
const unsigned int nInterval = nTargetTimespan / nTargetSpacing;

// Genesis block
if (pindexLast == NULL)
    return bnProofOfWorkLimit.GetCompact();

// Only change once per interval
if ((pindexLast->nHeight+1) % nInterval != 0)
    return pindexLast->nBits;

// Go back by what we want to be 14 days worth of blocks
const CBlockIndex* pindexFirst = pindexLast;
for (int i = 0; pindexFirst && i < nInterval-1; i++)
    pindexFirst = pindexFirst->pprev;
assert(pindexFirst);

// Limit adjustment step
unsigned int nActualTimespan =
    pindexLast->nTime - pindexFirst->nTime;
if (nActualTimespan < nTargetTimespan/4)
    nActualTimespan = nTargetTimespan/4;
if (nActualTimespan > nTargetTimespan*4)
    nActualTimespan = nTargetTimespan*4;

// Retarget
CBigNum bnNew;
bnNew.SetCompact(pindexLast->nBits);
bnNew *= nActualTimespan;
bnNew /= nTargetTimespan;

if (bnNew > bnProofOfWorkLimit)
    bnNew = bnProofOfWorkLimit;

return bnNew.GetCompact();''',
 notes=[
  ("nInterval = 1.209.600 / 600 = 2016. El número mágico no está escrito en ninguna parte: sale de dividir dos semanas entre diez minutos.",
   "nInterval = 1,209,600 / 600 = 2016. The magic number is written nowhere: it comes out of dividing two weeks by ten minutes."),
  ("El bucle retrocede nInterval-1 bloques, no nInterval. Mide el tiempo de 2015 intervalos y lo compara con el de 2016: el reajuste se queda corto en un 0,05 %. Es un error de uno, conocido, y corregirlo exigiría una bifurcación dura.",
   "The loop goes back nInterval-1 blocks, not nInterval. It measures the time of 2015 intervals and compares it with that of 2016: the retarget falls short by 0.05%. It is an off-by-one error, well known, and fixing it would take a hard fork."),
  ("El tiempo se toma de las marcas de hora de dos bloques, que ponen los mineros. Por eso las reglas sobre la hora de un bloque importan: quien las controla puede tirar de la dificultad.",
   "The time is taken from the timestamps of two blocks, which miners set. That is why the rules about a block's time matter: whoever controls them can pull on the difficulty."),
  ("El ajuste está limitado a un factor de 4 en cada sentido. Si toda la red desapareciera de golpe, la dificultad bajaría como mucho a una cuarta parte por periodo.",
   "The adjustment is limited to a factor of 4 either way. If the whole network vanished at once, the difficulty would fall to a quarter per period at most."),
  ("Lo que se multiplica es el objetivo, no la dificultad: un número de 256 bits. Más tiempo del previsto, objetivo mayor, bloques más fáciles. CBigNum hace esa cuenta sin desbordarse.",
   "What gets multiplied is the target, not the difficulty: a 256-bit number. More time than planned, larger target, easier blocks. CBigNum does that sum without overflowing."),
  ("El objetivo nunca puede pasar de bnProofOfWorkLimit, que es ~uint256(0) >> 32: la dificultad 1. Por eso en 2009, con tan pocos mineros, se quedó clavada ahí durante un año.",
   "The target can never exceed bnProofOfWorkLimit, which is ~uint256(0) >> 32: difficulty 1. That is why in 2009, with so few miners, it stayed pinned there for a year."),
  ("GetCompact() guarda el resultado en 32 bits: un exponente y tres bytes de mantisa. Se pierde precisión, y todos los nodos la pierden igual, que es lo que importa.",
   "GetCompact() stores the result in 32 bits: an exponent and three bytes of mantissa. Precision is lost, and every node loses it the same way, which is what matters."),
 ],
 link=("github.com/bitcoin/bitcoin · v0.1.5 main.cpp", "https://github.com/bitcoin/bitcoin/blob/v0.1.5/main.cpp"))

add(id="src_reorg", era="overflow",
 title=("Reorganize: cambiar de cadena", "Reorganize: changing chains"),
 intro=("Cuando llega una rama con más trabajo que la que el nodo seguía, hay que deshacer bloques y aplicar otros. Así desaparecieron los 184.000 millones de 2010: no se borró nada, se cambió de rama.",
        "When a branch arrives with more work than the one the node was following, blocks have to be undone and others applied. That is how the 184 billion of 2010 disappeared: nothing was deleted, the node changed branch."),
 source=("Bitcoin v0.1.5 (2009) · main.cpp, Reorganize() · sin comprobaciones de error ni lectura de disco", "Bitcoin v0.1.5 (2009) · main.cpp, Reorganize() · error checks and disk reads left out"),
 code=r'''// Find the fork
CBlockIndex* pfork = pindexBest;
CBlockIndex* plonger = pindexNew;
while (pfork != plonger)
{
    if (!(pfork = pfork->pprev))
        return error("pfork->pprev is null");
    while (plonger->nHeight > pfork->nHeight)
        if (!(plonger = plonger->pprev))
            return error("plonger->pprev is null");
}

// List of what to disconnect
vector<CBlockIndex*> vDisconnect;
for (CBlockIndex* pindex = pindexBest; pindex != pfork;
     pindex = pindex->pprev)
    vDisconnect.push_back(pindex);

// List of what to connect
vector<CBlockIndex*> vConnect;
for (CBlockIndex* pindex = pindexNew; pindex != pfork;
     pindex = pindex->pprev)
    vConnect.push_back(pindex);
reverse(vConnect.begin(), vConnect.end());

// Disconnect shorter branch
vector<CTransaction> vResurrect;
foreach(CBlockIndex* pindex, vDisconnect)
{
    block.DisconnectBlock(txdb, pindex);
    // Queue memory transactions to resurrect
    foreach(const CTransaction& tx, block.vtx)
        if (!tx.IsCoinBase())
            vResurrect.push_back(tx);
}

// Connect longer branch
for (int i = 0; i < vConnect.size(); i++)
    if (!block.ConnectBlock(txdb, pindex))
        // Invalid block, delete the rest of this branch
        return error("ConnectBlock failed");''',
 notes=[
  ("El primer bucle busca el antepasado común caminando hacia atrás por los dos punteros pprev. Cada bloque solo conoce a su padre, así que no hay otra forma.",
   "The first loop finds the common ancestor by walking back along both pprev pointers. Each block only knows its parent, so there is no other way."),
  ("Desconectar un bloque es deshacer sus efectos: las monedas que gastaba vuelven a estar sin gastar y las que creaba dejan de existir. Los datos del bloque siguen en disco.",
   "Disconnecting a block means undoing its effects: the coins it spent become unspent again and the ones it created cease to exist. The block's data stays on disk."),
  ("Las transacciones de los bloques desconectados no se pierden: se guardan en vResurrect y vuelven a la memoria del nodo, para entrar en un bloque de la rama nueva si siguen siendo válidas.",
   "The transactions of disconnected blocks are not lost: they are kept in vResurrect and go back to the node's memory, to enter a block of the new branch if they are still valid."),
  ("La excepción son las coinbase. La recompensa de un bloque abandonado desaparece con él, y por eso existe la espera de 100 bloques antes de poder gastarla.",
   "The exception is coinbases. The reward of an abandoned block vanishes with it, which is why there is a wait of 100 blocks before it can be spent."),
  ("Los bloques de la rama nueva se validan aquí por primera vez del todo, en ConnectBlock: firmas, importes, doble gasto. Si uno falla, se borra esa rama entera y el nodo se queda donde estaba.",
   "The blocks of the new branch are fully validated here for the first time, in ConnectBlock: signatures, amounts, double spends. If one fails, that whole branch is deleted and the node stays where it was."),
  ("Esa última línea es la que salvó a Bitcoin en 2010 y en 2013. Un nodo con las reglas corregidas rechaza la rama del fallo aunque sea más larga; uno sin corregir la sigue hasta que la buena la supera.",
   "That last line is what saved Bitcoin in 2010 and in 2013. A node with the corrected rules rejects the faulty branch even if it is longer; an uncorrected one follows it until the good one overtakes it."),
  ("En esta versión «más larga» es literal: se comparan alturas. Meses después se cambió por trabajo acumulado, para que nadie pudiera ganar con muchos bloques fáciles.",
   "In this version “longer” is literal: heights are compared. Months later it was changed to accumulated work, so that nobody could win with many easy blocks."),
 ],
 link=("github.com/bitcoin/bitcoin · v0.1.5 main.cpp", "https://github.com/bitcoin/bitcoin/blob/v0.1.5/main.cpp"))

add(id="src_money", era="overflow",
 title=("El arreglo de agosto de 2010", "The fix of August 2010"),
 intro=("Estas son las líneas que faltaban el 15 de agosto de 2010. Antes solo se comprobaba que cada salida no fuera negativa; la suma se hacía después, sin mirar si cabía.",
        "These are the lines that were missing on August 15, 2010. Before, only each output being non-negative was checked; the sum was done later, without looking at whether it fitted."),
 source=("Bitcoin v0.3.19 (dic. 2010) · main.cpp y main.h · mensajes de error abreviados", "Bitcoin v0.3.19 (Dec 2010) · main.cpp and main.h · error messages shortened"),
 code=r'''static const int64 COIN = 100000000;
static const int64 MAX_MONEY = 21000000 * COIN;
inline bool MoneyRange(int64 nValue)
{ return (nValue >= 0 && nValue <= MAX_MONEY); }

bool CTransaction::CheckTransaction() const
{
    // Basic checks that don't depend on any context
    if (vin.empty() || vout.empty())
        return error("vin or vout empty");

    // Size limits
    if (::GetSerializeSize(*this, SER_NETWORK) > MAX_BLOCK_SIZE)
        return error("size limits failed");

    // Check for negative or overflow output values
    int64 nValueOut = 0;
    foreach(const CTxOut& txout, vout)
    {
        if (txout.nValue < 0)
            return error("txout.nValue negative");
        if (txout.nValue > MAX_MONEY)
            return error("txout.nValue too high");
        nValueOut += txout.nValue;
        if (!MoneyRange(nValueOut))
            return error("txout total out of range");
    }
    ...
}''',
 notes=[
  ("int64 es un entero con signo de 64 bits: llega hasta 9.223.372.036.854.775.807 satoshis, unos 92.000 millones de BTC. Las dos salidas del ataque valían casi eso cada una.",
   "int64 is a signed 64-bit integer: it goes up to 9,223,372,036,854,775,807 satoshis, about 92 billion BTC. The attack's two outputs were each worth nearly that."),
  ("Sumadas en ese mismo tipo, se pasaban del tope y el resultado daba la vuelta a negativo: −0,00997538 BTC. La comprobación «las entradas cubren las salidas» comparaba 0,5 BTC con ese número y pasaba.",
   "Added in that same type, they went past the top and the result wrapped to negative: −0.00997538 BTC. The check “the inputs cover the outputs” compared 0.5 BTC with that number and passed."),
  ("El arreglo son tres comprobaciones dentro del bucle, y el orden importa: cada salida se acota antes de sumarla, y la suma se acota después de cada paso. Así el acumulado nunca puede acercarse al tope del tipo.",
   "The fix is three checks inside the loop, and the order matters: each output is bounded before it is added, and the sum is bounded after each step. That way the running total can never get near the top of the type."),
  ("MAX_MONEY no es el contador de monedas emitidas. Es una cota de cordura: ningún importe ni ninguna suma puede superar los 21 millones. El total emitido lo fija la tabla de subsidios, en otro sitio.",
   "MAX_MONEY is not the count of coins issued. It is a sanity bound: no amount and no sum can exceed 21 million. The total issued is set by the subsidy schedule, elsewhere."),
  ("Es una regla más estricta que la anterior: lo que antes valía ahora puede no valer. Eso es una bifurcación blanda, y por eso bastaba con que la mayoría del hash la aplicara para dejar atrás el bloque malo.",
   "It is a stricter rule than before: what used to be valid may no longer be. That is a soft fork, which is why it was enough for most of the hash rate to apply it to leave the bad block behind."),
  ("Observa también la línea de tamaño: en diciembre de 2010 ya existe MAX_BLOCK_SIZE. El límite de 1 MB se añadió ese mismo verano.",
   "Notice the size line too: by December 2010 MAX_BLOCK_SIZE already exists. The 1 MB limit was added that same summer."),
 ],
 link=("github.com/bitcoin/bitcoin · v0.3.19 main.cpp", "https://github.com/bitcoin/bitcoin/blob/v0.3.19/main.cpp"))

add(id="src_getwork", era="pools",
 title=("getwork: el trabajo sale del nodo", "getwork: the work leaves the node"),
 intro=("Hasta finales de 2010 el minero era parte del programa. getwork lo separó: el nodo prepara la cabecera y un programa externo, en una GPU o en la otra punta del mundo, busca el nonce. Con esto fueron posibles los pools.",
        "Until late 2010 the miner was part of the program. getwork split it off: the node prepares the header and an external program, on a GPU or on the other side of the world, searches for the nonce. This made pools possible."),
 source=("Bitcoin v0.3.19 (dic. 2010) · rpc.cpp, getwork() · resumido", "Bitcoin v0.3.19 (Dec 2010) · rpc.cpp, getwork() · abridged"),
 code=r'''if (pindexPrev != pindexBest ||
    (nTransactionsUpdated != nTransactionsUpdatedLast &&
     GetTime() - nStart > 60))
{
    ...
    // Create new block
    pblock = CreateNewBlock(reservekey);
    vNewBlock.push_back(pblock);
}

// Update nTime
pblock->nTime = max(pindexPrev->GetMedianTimePast()+1,
                    GetAdjustedTime());
pblock->nNonce = 0;

// Update nExtraNonce
static unsigned int nExtraNonce = 0;
static int64 nPrevTime = 0;
IncrementExtraNonce(pblock, pindexPrev, nExtraNonce,
                    nPrevTime);

// Save
mapNewBlock[pblock->hashMerkleRoot] =
    make_pair(pblock, nExtraNonce);

// Prebuild hash buffers
char pmidstate[32];
char pdata[128];
char phash1[64];
FormatHashBuffers(pblock, pmidstate, pdata, phash1);

uint256 hashTarget =
    CBigNum().SetCompact(pblock->nBits).getuint256();''',
 notes=[
  ("El nodo solo construye un bloque nuevo si ha cambiado la punta de la cadena, o si han llegado transacciones y ha pasado un minuto. Construir un bloque cuesta; repartir trabajo sobre el mismo, casi nada.",
   "The node only builds a new block if the tip of the chain has changed, or if transactions have arrived and a minute has gone by. Building a block is costly; handing out work on the same one, almost free."),
  ("Cada llamada incrementa nExtraNonce, un contador dentro de la coinbase. Cambia la coinbase, cambia la raíz de Merkle, y así cada minero recibe una cabecera distinta: nadie repite el trabajo de otro.",
   "Each call increments nExtraNonce, a counter inside the coinbase. The coinbase changes, the Merkle root changes, and so each miner gets a different header: nobody repeats anyone else's work."),
  ("Hace falta porque el nonce de la cabecera solo tiene 32 bits: 4.300 millones de intentos. Una GPU de 2010 los agotaba en segundos.",
   "It is needed because the header's nonce is only 32 bits: 4.3 billion tries. A 2010 GPU exhausted them in seconds."),
  ("mapNewBlock guarda cada bloque repartido, indexado por su raíz de Merkle. Cuando el minero devuelve una cabecera resuelta, el nodo sabe por ese campo de qué bloque era y lo completa.",
   "mapNewBlock keeps every block handed out, indexed by its Merkle root. When the miner returns a solved header, the node knows from that field which block it belonged to and completes it."),
  ("«midstate» es SHA-256 a medio hacer. La cabecera ocupa 80 bytes y SHA-256 trabaja en bloques de 64: los primeros 64 no contienen el nonce, así que su resultado se calcula una vez y se reutiliza en cada intento.",
   "“midstate” is SHA-256 half done. The header takes 80 bytes and SHA-256 works in blocks of 64: the first 64 do not contain the nonce, so their result is computed once and reused on every try."),
  ("El minero no ve las transacciones: solo 80 bytes y un objetivo. No puede comprobar qué está minando. Esa ceguera es el precio de getwork, y lo que protocolos posteriores intentaron corregir.",
   "The miner does not see the transactions: only 80 bytes and a target. It cannot check what it is mining. That blindness is the price of getwork, and what later protocols tried to correct."),
  ("Un pool es esto mismo con un objetivo más fácil: acepta cabeceras que no llegan a bloque como prueba de que estás trabajando, y cuenta cuántas le mandas.",
   "A pool is this same thing with an easier target: it accepts headers that fall short of a block as proof that you are working, and counts how many you send."),
 ],
 link=("github.com/bitcoin/bitcoin · v0.3.19 rpc.cpp", "https://github.com/bitcoin/bitcoin/blob/v0.3.19/rpc.cpp"))

add(id="src_checkpoint", era="handover",
 title=("Puntos de control: historia escrita en el código", "Checkpoints: history written into the code"),
 intro=("Desde julio de 2010 el programa lleva dentro los hashes de algunos bloques antiguos. Es una decisión de Satoshi que todavía se discute: protege a los nodos nuevos, y a cambio alguien elige qué historia es la buena.",
        "Since July 2010 the program carries inside it the hashes of some old blocks. It is a decision of Satoshi's that is still argued about: it protects new nodes, and in exchange someone chooses which history is the right one."),
 source=("Bitcoin v0.3.19 (dic. 2010) · main.cpp, CBlock::AcceptBlock() · hashes abreviados", "Bitcoin v0.3.19 (Dec 2010) · main.cpp, CBlock::AcceptBlock() · hashes shortened"),
 code=r'''// Check that the block chain matches the known block chain
// up to a checkpoint
if (!fTestNet)
    if ((nHeight == 11111 && hash !=
            uint256("0x0000000069e244f73d78e8fd29ba2fd2...")) ||
        (nHeight == 33333 && hash !=
            uint256("0x000000002dd5588a74784eaa7ab0507a...")) ||
        (nHeight == 68555 && hash !=
            uint256("0x00000000001e1b4903550a0b96e9a940...")) ||
        (nHeight == 70567 && hash !=
            uint256("0x00000000006a49b14bcf27462068f126...")) ||
        (nHeight == 74000 && hash !=
            uint256("0x0000000000573993a3c9e41ce34471c0...")))
        return error("rejected by checkpoint lockin at %d",
                     nHeight);''',
 notes=[
  ("La regla es simple: a esas alturas solo vale un bloque, el que tiene ese hash. Cualquier cadena alternativa que pase por ahí con otro bloque se rechaza, tenga el trabajo que tenga.",
   "The rule is simple: at those heights only one block is valid, the one with that hash. Any alternative chain passing through there with another block is rejected, whatever work it has."),
  ("Protege de un ataque concreto: alguien con mucha potencia que reescribe la historia desde el principio, cuando la dificultad era 1, y se la sirve a un nodo que acaba de instalarse.",
   "It protects against one specific attack: someone with a lot of hash rate rewriting history from the start, when the difficulty was 1, and serving it to a node that has just been installed."),
  ("El último punto es el bloque 74.000, de agosto de 2010: justo antes del 74.638. Deja fijada la historia anterior al fallo del desbordamiento.",
   "The last point is block 74,000, of August 2010: just before 74,638. It pins the history before the overflow bug."),
  ("El coste es de principio. La regla de Bitcoin es «la cadena válida con más trabajo»; un punto de control añade «…que además contenga estos bloques que eligió quien publica el programa».",
   "The cost is one of principle. Bitcoin's rule is “the valid chain with the most work”; a checkpoint adds “…that also contains these blocks chosen by whoever publishes the program”."),
  ("Mientras los puntos estén muy atrás no cambian nada en la práctica: nadie tiene potencia para reescribir años de bloques. Pero la lista la decide una persona, y por eso importa quién publica y quién revisa.",
   "As long as the points are far back they change nothing in practice: nobody has the hash rate to rewrite years of blocks. But the list is decided by a person, which is why it matters who publishes and who reviews."),
  ("Satoshi dejó de escribir un mes después de esta versión. La lista siguió creciendo con otros mantenedores hasta 2014; después se dejó de ampliar y más tarde se sustituyó por otras defensas.",
   "Satoshi stopped writing a month after this release. The list kept growing under other maintainers until 2014; then it stopped being extended and was later replaced by other defences."),
  ("fTestNet: la red de pruebas no tiene puntos de control. Allí reescribir la historia no le cuesta dinero a nadie.",
   "fTestNet: the test network has no checkpoints. Rewriting history there costs nobody any money."),
 ],
 link=("github.com/bitcoin/bitcoin · v0.3.19 main.cpp", "https://github.com/bitcoin/bitcoin/blob/v0.3.19/main.cpp"))
