//! Every achievement unlocks a small permanent perk tied to what it was
//! about, and has its own icon.

use crate::data::L;
use crate::draw::Icon;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Perk {
    /// Multiplies the automatic rate in the mailroom, workshop and lab.
    Lab(f64),
    /// Adds this fraction to your hash rate.
    Hash(f64),
    /// Each tap adds this many times the usual overclock.
    Tap(f64),
    /// Multiplies how fast the overclock cools down.
    Cool(f64),
    /// Multiplies your stale-block probability.
    Stale(f64),
    /// Multiplies fees in your blocks.
    Fees(f64),
    /// Multiplies the power your machines use.
    Watts(f64),
    /// Multiplies your site's power capacity.
    Power(f64),
    /// Multiplies hardware prices.
    Hardware(f64),
    /// Multiplies clock prices.
    Clock(f64),
    /// Multiplies research prices.
    Research(f64),
    /// Extra hours your machines keep working while you are away.
    Away(f64),
}

pub struct PerkDef {
    /// Achievement id.
    pub ach: &'static str,
    pub icon: Icon,
    pub name: L,
    pub text: L,
    pub perk: Perk,
}

macro_rules! p {
    ($ach:literal, $icon:ident, $nes:literal, $nen:literal, $tes:literal, $ten:literal, $perk:expr) => {
        PerkDef { ach: $ach, icon: Icon::$icon, name: L { es: $nes, en: $nen }, text: L { es: $tes, en: $ten }, perk: $perk }
    };
}

pub static PERKS: &[PerkDef] = &[
    p!("postage", Envelope, "Tinta rápida", "Quick ink", "Selladora y mineros de laboratorio +10 %.", "Stamper and lab miners +10%.", Perk::Lab(1.10)),
    p!("mailbag", Envelope, "Cartero veterano", "Veteran postman", "Selladora y mineros de laboratorio +15 %.", "Stamper and lab miners +15%.", Perk::Lab(1.15)),
    p!("finger", Tap, "Callo en el dedo", "Callused finger", "Cada toque da un 50 % más de overclock.", "Each tap gives 50% more overclock.", Perk::Tap(1.5)),
    p!("combo", Tap, "Buen ritmo", "Good rhythm", "El overclock se enfría un 40 % más despacio.", "The overclock cools 40% more slowly.", Perk::Cool(0.6)),
    p!("links", Link, "Buen eslabón", "A good link", "Selladora y mineros de laboratorio +10 %.", "Stamper and lab miners +10%.", Perk::Lab(1.10)),
    p!("tamper", Shield, "Notario", "Notary", "Un 10 % menos de bloques huérfanos.", "10% fewer stale blocks.", Perk::Stale(0.90)),
    p!("retarget", Clock, "Metrónomo", "Metronome", "Los relojes cuestan un 10 % menos.", "Clocks cost 10% less.", Perk::Clock(0.90)),
    p!("first", Pick, "Primera paga", "First pay", "El hardware cuesta un 3 % menos.", "Hardware costs 3% less.", Perk::Hardware(0.97)),
    p!("firsttx", Coins, "Cambio exacto", "Exact change", "+3 % de comisiones en tus bloques.", "+3% fees in your blocks.", Perk::Fees(1.03)),
    p!("address", Key, "Libreta de direcciones", "Address book", "La investigación cuesta un 10 % menos.", "Research costs 10% less.", Perk::Research(0.90)),
    p!("pizza", Pizza, "Propina", "A tip", "+5 % de comisiones en tus bloques.", "+5% fees in your blocks.", Perk::Fees(1.05)),
    p!("inscription", Picture, "Espacio cotizado", "Prime block space", "+5 % de comisiones en tus bloques.", "+5% fees in your blocks.", Perk::Fees(1.05)),
    p!("rune", Rune, "Ola de comisiones", "Fee wave", "+5 % de comisiones en tus bloques.", "+5% fees in your blocks.", Perk::Fees(1.05)),
    p!("collector", Star, "Vitrina", "Display case", "+2 % de potencia.", "+2% hash rate.", Perk::Hash(0.02)),
    p!("record", Percent, "Ojo para las comisiones", "An eye for fees", "+5 % de comisiones en tus bloques.", "+5% fees in your blocks.", Perk::Fees(1.05)),
    p!("reunite", Fork, "Diplomático", "Diplomat", "Un 10 % menos de bloques huérfanos.", "10% fewer stale blocks.", Perk::Stale(0.90)),
    p!("attacker", Skull, "Sé cómo piensan", "I know how they think", "Un 15 % menos de bloques huérfanos.", "15% fewer stale blocks.", Perk::Stale(0.85)),
    p!("serial", Skull, "Oficio", "Practice", "Un 5 % menos de bloques huérfanos.", "5% fewer stale blocks.", Perk::Stale(0.95)),
    p!("pyrrhic", Coins, "Cuentas claras", "Clear accounts", "La investigación cuesta un 3 % menos.", "Research costs 3% less.", Perk::Research(0.97)),
    p!("minority", Star, "Racha", "Lucky streak", "+2 % de potencia.", "+2% hash rate.", Perk::Hash(0.02)),
    p!("latecomer", Clock, "Mejor conexión", "A better link", "Un 5 % menos de bloques huérfanos.", "5% fewer stale blocks.", Perk::Stale(0.95)),
    p!("shitcoin", Chart, "Solo Bitcoin", "Bitcoin only", "+3 % de comisiones en tus bloques.", "+3% fees in your blocks.", Perk::Fees(1.03)),
    p!("checkpoint", Shield, "Nodo propio", "Your own node", "Un 5 % menos de bloques huérfanos.", "5% fewer stale blocks.", Perk::Stale(0.95)),
    p!("sathunter", Star, "Ojo de coleccionista", "Collector's eye", "+2 % de comisiones en tus bloques.", "+2% fees in your blocks.", Perk::Fees(1.02)),
    p!("epic_sat", Star, "Primero de una era", "First of an era", "+3 % de potencia.", "+3% hash rate.", Perk::Hash(0.03)),
    p!("rare_sat", Star, "Hallazgo escaso", "Scarce find", "+2 % de comisiones en tus bloques.", "+2% fees in your blocks.", Perk::Fees(1.02)),
    p!("uncommon_collection", Star, "Colección propia", "Your own collection", "+1 % de comisiones en tus bloques.", "+1% fees in your blocks.", Perk::Fees(1.01)),
    p!("preimage", Bolt, "Pago al instante", "Instant payment", "El hardware cuesta un 1 % menos.", "Hardware costs 1% less.", Perk::Hardware(0.99)),
    p!("anchored", Link, "Padre e hijo", "Parent and child", "+2 % de comisiones en tus bloques.", "+2% fees in your blocks.", Perk::Fees(1.02)),
    p!("nominimum", Coins, "Cada satoshi cuenta", "Every satoshi counts", "La investigación cuesta un 3 % menos.", "Research costs 3% less.", Perk::Research(0.97)),
    p!("sunk", Recycle, "Hueco en el rack", "Room on the rack", "+5 % de capacidad eléctrica.", "+5% power capacity.", Perk::Power(1.05)),
    p!("scrapyard", Recycle, "Reciclaje", "Recycling", "Tus máquinas consumen un 5 % menos.", "Your machines use 5% less power.", Perk::Watts(0.95)),
    p!("historian", Book, "Memoria larga", "Long memory", "Tus máquinas trabajan 6 horas más sin ti.", "Your machines work 6 more hours without you.", Perk::Away(6.0)),
    p!("hundred", Pick, "Rodaje", "Broken in", "+2 % de potencia.", "+2% hash rate.", Perk::Hash(0.02)),
    p!("thousand", Pick, "Oficio", "Craft", "+3 % de potencia.", "+3% hash rate.", Perk::Hash(0.03)),
    p!("wallet", Wallet, "Compra al por mayor", "Buying in bulk", "El hardware cuesta un 5 % menos.", "Hardware costs 5% less.", Perk::Hardware(0.95)),
    p!("fast", Clock, "Engranajes", "Gears", "Los relojes cuestan un 15 % menos.", "Clocks cost 15% less.", Perk::Clock(0.85)),
    p!("fastest", Clock, "Sin fricción", "Frictionless", "Tus máquinas trabajan 6 horas más sin ti.", "Your machines work 6 more hours without you.", Perk::Away(6.0)),
    p!("share", Pie, "Economía de escala", "Economies of scale", "El hardware cuesta un 5 % menos.", "Hardware costs 5% less.", Perk::Hardware(0.95)),
    p!("halving", Half, "Cinturón apretado", "Tightened belt", "Tus máquinas consumen un 3 % menos.", "Your machines use 3% less power.", Perk::Watts(0.97)),
    p!("halvings", Half, "Superviviente", "Survivor", "Tus máquinas consumen un 5 % menos.", "Your machines use 5% less power.", Perk::Watts(0.95)),
    p!("stale", Shield, "Lección aprendida", "Lesson learned", "Un 15 % menos de bloques huérfanos.", "15% fewer stale blocks.", Perk::Stale(0.85)),
    p!("fees", Percent, "Buen ojo", "Sharp eye", "+5 % de comisiones en tus bloques.", "+5% fees in your blocks.", Perk::Fees(1.05)),
    p!("lockin", Flag, "Nodo al día", "Up-to-date node", "Un 10 % menos de bloques huérfanos.", "10% fewer stale blocks.", Perk::Stale(0.90)),
    p!("scholar", Flask, "Biblioteca propia", "Own library", "La investigación cuesta un 15 % menos.", "Research costs 15% less.", Perk::Research(0.85)),
    p!("student", Book, "Aplicado", "Diligent", "+2 % de potencia.", "+2% hash rate.", Perk::Hash(0.02)),
    p!("professor", Book, "Catedrático", "Professor", "+4 % de potencia.", "+4% hash rate.", Perk::Hash(0.04)),
    p!("bugfix", Bug, "Auditor", "Auditor", "Un 10 % menos de bloques huérfanos.", "10% fewer stale blocks.", Perk::Stale(0.90)),
    p!("asic", Chip, "Proveedor de confianza", "Trusted supplier", "El hardware cuesta un 5 % menos.", "Hardware costs 5% less.", Perk::Hardware(0.95)),
    p!("end", Crown, "Leyenda", "Legend", "+5 % de potencia.", "+5% hash rate.", Perk::Hash(0.05)),
    p!("teamwork", Pie, "Parte justa", "A fair part", "+3 % de comisiones en tus bloques.", "+3% fees in your blocks.", Perk::Fees(1.03)),
    p!("oncall", Gear, "Manos de técnico", "Technician's hands", "Tus máquinas aguantan 2 horas más sin ti.", "Your machines last 2 more hours without you.", Perk::Away(2.0)),
    p!("evangelist", Net, "Comunidad", "Community", "La investigación cuesta un 5 % menos.", "Research costs 5% less.", Perk::Research(0.95)),
    p!("floor", Flag, "Pionero", "Pioneer", "+2 % de potencia.", "+2% hash rate.", Perk::Hash(0.02)),
    p!("explorer", Info, "Sabes leer un bloque", "You can read a block", "+3 % de comisiones en tus bloques.", "+3% fees in your blocks.", Perk::Fees(1.03)),
    p!("hello", Book, "Primera línea", "First line", "La investigación cuesta un 2 % menos.", "Research costs 2% less.", Perk::Research(0.98)),
    p!("contributor", Book, "Lees el código", "You read the code", "+1 % de potencia.", "+1% hash rate.", Perk::Hash(0.01)),
    p!("maintainer", Book, "Nada que esconder", "Nothing hidden", "+1 % de potencia.", "+1% hash rate.", Perk::Hash(0.01)),
    p!("offline", Net, "Bien conectado", "Well connected", "Un 5 % menos de bloques huérfanos.", "5% fewer stale blocks.", Perk::Stale(0.95)),
    p!("blackout", Bolt, "Velas y linterna", "Candles and a torch", "Tu instalación admite un 3 % más de potencia.", "Your site takes 3% more power.", Perk::Power(1.03)),
    p!("torch", Key, "Código leído", "Code read", "La investigación cuesta un 3 % menos.", "Research costs 3% less.", Perk::Research(0.97)),
    p!("plural", Net, "Tus propios bloques", "Blocks of your own", "+3 % de comisiones en tus bloques.", "+3% fees in your blocks.", Perk::Fees(1.03)),
    p!("site1", Bolt, "Contrato de luz", "Power contract", "Tu instalación admite un 3 % más de potencia.", "Your site takes 3% more power.", Perk::Power(1.03)),
    p!("site3", Bolt, "Trifásica", "Three-phase", "Tus máquinas consumen un 2 % menos.", "Your machines use 2% less power.", Perk::Watts(0.98)),
    p!("site6", Bolt, "Compra al por mayor", "Buying in bulk", "El hardware cuesta un 3 % menos.", "Hardware costs 3% less.", Perk::Hardware(0.97)),
    p!("site8", Bolt, "Redundancia", "Redundancy", "Tu instalación admite un 5 % más de potencia.", "Your site takes 5% more power.", Perk::Power(1.05)),
    p!("archive", Book, "Memoria larga", "Long memory", "La investigación cuesta un 5 % menos.", "Research costs 5% less.", Perk::Research(0.95)),
];

pub fn perk_for(ach: &str) -> Option<&'static PerkDef> {
    PERKS.iter().find(|p| p.ach == ach)
}
