//! Every string the player sees, in Rioplatense Spanish.
//! Line breaks are manual: keep lines under about 28 characters so they fit on screen.

use crate::economy::Ending;
use crate::errand::Task;
use crate::game::Hint;
use crate::quiniela::Choice;
use crate::street::{Deal, Stranger};
use crate::tile::Place;
use crate::vehicle::{Price, Vehicle};

/// The opening pages.
pub const INTRO: [&str; 4] = [
    "Terminaste el secundario
y te viniste a la ciudad
a remarla.",
    "Tu sueño: la casa propia.
Sale US$150.
Ahorrá en dólares.",
    "Hacé changas y dormí para
pasar el día.",
    "Flechas: caminar. Z: hablar
M: mate. P: celu. S: sonido.",
];

/// The line at the bottom of the screen that says what to do next.
pub fn hint(hint: Hint) -> String {
    let fixed = match hint {
        Hint::TalkToNeighbor => "Hablá con la vecina (Z)",
        Hint::GoToWindow => "Andá a TRÁMITES",
        Hint::PayBill => "Pagá la boleta en el BANCO",
        Hint::FetchPackage => "Buscá el paquete: DEPTOS",
        Hint::BuyGroceries => "Hacé las compras: SÚPER",
        Hint::CollectFromNeighbor => "Cobrale a la vecina",
        Hint::VisitKiosk => "Pasá por el KIOSCO",
        Hint::DeliverFlyers => "Volantes: BANCO y DEPTOS",
        Hint::CollectAtKiosk => "Cobrá en el KIOSCO",
        Hint::VisitPizzeria => "Nuevo: PIZZERÍA, al este",
        Hint::DeliverPizza { target, steps_left } => {
            return format!("Pizza a {}: {steps_left} pasos", sign(target));
        }
        Hint::VisitVet => "Nuevo: VETERINARIA, al este",
        Hint::PickUpDog { owner } => return format!("Buscá un perro: {}", sign(owner)),
        Hint::CatchDog { at } => hideout(at),
        Hint::ReturnDogs => "Volvé a la VETERINARIA",
        Hint::BuyHouse => "¡Tenés US$150! INMOBILIARIA",
        Hint::VisitChanger => "Changa turbia: cerca del BANCO",
        Hint::DrinkMate => "Sin energía: tomá un mate (M)",
        Hint::Sleep => "Sin energía: andá a TU CASA",
        Hint::DoGig { place } => return format!("Changa hoy: {}", sign(place)),
    };
    fixed.to_owned()
}

/// Where to look for the runaway dog, matching `dogs::HIDEOUTS`.
fn hideout(at: (usize, usize)) -> &'static str {
    match at {
        (4, 14) => "Perro suelto: plaza oeste",
        (43, 14) => "Perro suelto: plaza este",
        (14, 22) => "Perro suelto: por el SÚPER",
        (30, 1) => "Perro suelto: al norte",
        (44, 22) => "Perro suelto: al sudeste",
        _ => "Perro suelto: por los DEPTOS",
    }
}

/// The name written over each door.
pub fn sign(place: Place) -> &'static str {
    match place {
        Place::Home => "TU CASA",
        Place::Kiosk => "KIOSCO",
        Place::PaperworkWindow => "TRÁMITES",
        Place::Bank => "BANCO",
        Place::Building => "DEPTOS",
        Place::Pizzeria => "PIZZERÍA",
        Place::Vet => "VETERINARIA",
        Place::Chalet => "CHALET",
        Place::Agency => "VEHÍCULOS",
        Place::Quiniela => "QUINIELA",
        Place::Realty => "INMOBILIARIA",
        Place::Market => "SÚPER",
        Place::Ph => "PH",
        Place::Duplex => "DÚPLEX",
        Place::Cottage => "CASITA",
    }
}

// Neighbor
pub fn neighbor_offer(task: Task) -> &'static str {
    match task {
        Task::Paperwork => "¿Me hacés un trámite en\nla Ventanilla 3?\nTe pago bien.",
        Task::Bill => "Se me vence la boleta.\n¿Me la pagás en el banco?",
        Task::Package => "Me dejaron un paquete en\nlos deptos. ¿Me lo traés?",
        Task::Groceries => "¿Me hacés las compras\nen el súper?",
    }
}
/// Shown after doing an errand that needs no fight.
pub fn task_done(task: Task) -> &'static str {
    match task {
        Task::Paperwork => DOOR_DONE,
        Task::Bill => "Boleta paga. Con recargo,\nobvio. ¡Avisale!",
        Task::Package => "Tenés el paquete. Pesa\ncomo un muerto.",
        Task::Groceries => "Compras hechas. Todo subió\nmientras hacías la fila.",
    }
}
pub const TASK_TIRED: &str = "Estás sin energía para\nesto. Mate o a dormir.";
pub const MARKET: &str = "\"Hoy no hay cambio.\nSe lo debo en caramelos.\"";
pub const NEIGHBOR_WAITING: &str = "¿Y? ¿Cómo viene eso?";
/// Shown when the neighbor pays.
pub fn neighbor_pays(pesos: u64) -> String {
    let pesos = thousands(pesos);
    format!("¡Un genio!\nAcá tenés ${pesos}.")
}
pub const NEIGHBOR_THANKS: &str = "Por ahora nada más.\nPasá en un par de días.";

// People on the street
pub const NOTHING_TO_STEAL: &str = "Te revisó los bolsillos.\nTe tuvo lástima y se fue.";
pub fn accosted(kind: Stranger, stake: u64, risk: bool) -> String {
    let stake = thousands(stake);
    let (pitch, safe, risky) = match kind {
        Stranger::CryptoSeller => (
            format!("\"¡Triplicá ${stake} ya!\""),
            "No, gracias",
            "Invertir",
        ),
        Stranger::Fixer => (format!("\"Te sello todo: ${stake}\""), "Paso", "Pagarle"),
        Stranger::Snatcher => ("\"Dame algo, amigo...\"".to_owned(), "Darle algo", "Rajar"),
    };
    let option = if risk { risky } else { safe };
    format!("{pitch}\n> {option}\nFlechas: cambiar. Z: ok")
}
pub fn street_deal(deal: Deal) -> String {
    match deal {
        Deal::Ignored => String::new(),
        Deal::TooPoor => "No te alcanza ni para\nque te estafen.".to_owned(),
        Deal::Profit(gain) => format!("¡Increíble, pagó!\nGanaste ${}.", thousands(gain)),
        Deal::Scammed(lost) => format!("Se esfumó con tus\n${}.", thousands(lost)),
        Deal::Stamped(_) => "¡Cumplió! Trámite sellado.\nCobrale a la vecina.".to_owned(),
        Deal::Escaped => "¡Rajaste a tiempo!\nNi te vio el polvo.".to_owned(),
        Deal::Robbed(lost) => format!("Chau ${}.\nLos dólares, ni los vio.", thousands(lost)),
    }
}

// Cell phone
pub const PHONE_BOUGHT: &str = "¡Celu nuevo! Ahora comprás\ndólares desde donde sea (P)";
pub const PHONE_TOO_POOR: &str = "\"Tarjeta no tenemos hoy.\nSolo efectivo, y completo.\"";
pub fn ringing(place: Place, accept: bool) -> String {
    let (no, yes) = if accept { (" ", ">") } else { (">", " ") };
    format!(
        "¡RING! Changa en {}\n{no} No puedo\n{yes} Voy hoy",
        sign(place)
    )
}
/// The cracked phone. `rate` is what it manages to show.
pub fn phone_screen(day: u32, rate: u64, gig: Option<Place>) -> String {
    let job = match gig {
        Some(place) => format!("Changa: {}", sign(place)),
        None => "Sin changas pendientes.".to_owned(),
    };
    format!(
        "Día {day}. Pantalla rota.\nDólar: ${} (creo)\n{job}",
        thousands(rate)
    )
}
pub fn app(rate: u64, dollars: u64, buy: bool) -> String {
    let (no, yes) = if buy { (" ", ">") } else { (">", " ") };
    format!(
        "App: ${}. ¿Comprás {dollars}?\n{no} No\n{yes} Sí",
        thousands(rate)
    )
}
pub fn phone_offer(price: u64, buy: bool) -> String {
    let (no, yes) = if buy { (" ", ">") } else { (">", " ") };
    format!("¿Celu nuevo? ${}\n{no} No\n{yes} Sí", thousands(price))
}

// Real estate office and endings
pub const REALTY_TOO_POOR: &str = "\"La casa sale US$150.\nVolvé con los billetes.\"";
pub const REALTY_SOLD: &str = "\"Ya te vendí una.\nNo abuses de la suerte.\"";
pub const OWN_HOME: &str = "TU casa. Tuya de verdad.\nTe tirás a dormir...";
pub fn house_offer(buy: bool) -> String {
    let (no, yes) = if buy { (" ", ">") } else { (">", " ") };
    format!("Casa: US$150. ¿Firmás?\n{no} No\n{yes} Sí")
}
/// The last screen. `day` is when the house was bought.
pub fn finale(ending: Ending, day: u32) -> String {
    let story = match ending {
        Ending::Great => "¡Y encima es linda!\nSos leyenda en el pueblo.",
        Ending::Damp => "Tiene humedad en todas\nlas paredes. Pero es tuya.",
        Ending::ForTheGrandchildren => "La van a disfrutar\ntus nietos. Con suerte.",
    };
    format!("¡CASA PROPIA!\nDía {day}.\n\n{story}\n\nZ: ver tu partida")
}

/// The numbers of the run, shown after the ending.
pub fn summary(day: u32, jobs: u32, lost: u64, again: bool) -> String {
    let (keep, restart) = if again { (" ", ">") } else { (">", " ") };
    let lost = thousands(lost);
    format!(
        "TU PARTIDA\n\nDías: {day}\nChangas hechas: {jobs}\nTe sacaron: ${lost}\n\n\
         {keep} Seguir paseando\n{restart} Jugar de nuevo"
    )
}

// Betting shop
pub const BETS_OVER: &str = "\"Por hoy ya está.\nMañana volvés a perder.\"";
pub const BETS_TOO_POOR: &str = "\"Sin plata no hay suerte.\"";
/// The betting menu. Only the highlighted option is shown.
pub fn betting(stake: u64, choice: Choice) -> String {
    let stake = thousands(stake);
    let option = match choice {
        Choice::Head => "A la cabeza (x7)",
        Choice::Prizes => "A los premios (x2)",
        Choice::Leave => "Me voy",
    };
    format!("Quiniela. Jugada: ${stake}\n> {option}\nFlechas: cambiar. Z: ok")
}
pub fn bet_result(prize: u64) -> String {
    if prize == 0 {
        "Salió cualquier número.\nPerdiste la jugada.".to_owned()
    } else {
        format!("¡SALIÓ! Cobrás\n${}.", thousands(prize))
    }
}

// Vehicle shop
pub const AGENCY_LOCKED: &str = "\"El próximo modelo\ntodavía no llegó.\"";
pub const AGENCY_NOTHING_LEFT: &str = "\"Ya tenés auto. Ahora\nsufrí con la nafta.\"";
pub const AGENCY_TOO_POOR: &str = "\"No te alcanza, maestro.\"";
/// The agency's offer, with a mark on the highlighted answer.
pub fn offer(vehicle: Vehicle, price: Price, buy: bool) -> String {
    let (no, yes) = if buy { (" ", ">") } else { (">", " ") };
    let name = match vehicle {
        Vehicle::Bike => "Bici",
        Vehicle::Moto => "Moto",
        Vehicle::Car => "Auto",
    };
    let price = match price {
        Price::Pesos(pesos) => format!("${}", thousands(pesos)),
        Price::Dollars(dollars) => format!("US${dollars}"),
    };
    format!("{name}: {price}. ¿Llevás?\n{no} No\n{yes} Sí")
}
pub fn bought(vehicle: Vehicle) -> &'static str {
    match vehicle {
        Vehicle::Bike => "¡Bici nueva! Atala bien.",
        Vehicle::Moto => "¡Moto! Ponete el casco.",
        Vehicle::Car => "¡Auto propio! Chau\ncolectivo.",
    }
}

// Mate
pub const MATE_GOOD: &str = "Un mate. Revivís.\n+1 de energía.";
pub const MATE_LAST: &str = "+1 de energía. Se acabó\nel mate por hoy.";
pub const MATE_NONE: &str = "La yerba está lavada.\nMañana será otro día.";
pub const MATE_NOT_NEEDED: &str = "Estás a pleno. Guardás\nel mate para después.";

// Money changer
pub const CHANGER_OPENS: &str =
    "¡Nivel 3! Cerca del banco\nalguien busca gente que\n\"cambie\" en la calle.";
pub const CHANGER_BUSY: &str = "\"Con eso encima llamás\nla atención. Volvé libre.\"";
pub const CHANGER_TIRED: &str = "\"Dormido no me servís.\"";
/// The choice during a shift, with a mark on the highlighted answer.
pub fn shift(pot: u64, risk: u32, offering: bool) -> String {
    let pot = thousands(pot);
    let (offer, leave) = if offering { (">", " ") } else { (" ", ">") };
    format!("Pozo ${pot}  Riesgo {risk}%\n{offer} ¡Cambio, cambio!\n{leave} Plantarse")
}
/// Shown when the inspector arrives.
pub fn caught(fine: u64) -> String {
    let fine = thousands(fine);
    format!("¡El inspector! Perdés el\npozo y una multa de\n${fine}.")
}
/// Shown when a shift ends well.
pub fn changer_pays(pesos: u64) -> String {
    let pesos = thousands(pesos);
    format!("Te vas silbando bajito\ncon ${pesos}.")
}

// East side
pub const TOWN_OPENS: &str = "¡Nivel 2! Se abrió el\ncentro: seguí al este,\nhay changas nuevas.";
pub const PIZZA_ORDER: &str = "\"¡Volá en la bici!\nQue no llegue fría.\"";
pub const PIZZA_HURRY: &str = "\"¿Todavía acá?\nSe enfría.\"";
pub const PIZZA_TIRED: &str = "\"Así de cansado no te\ndoy la bici.\"";
pub const PIZZA_COLD: &str = "La pizza llegó a\ntemperatura ambiente.\nNo te la pagan.";
pub const VET_OFFER: &str = "\"Buscá tres perros.\nAbajo te digo dónde.\"";
pub const NOBODY_HOME: &str = "Tocás timbre. Ladran,\npero no abre nadie.";
pub const VET_WAITING: &str = "\"Me faltan perros.\nLos quiero a los tres.\"";
pub const VET_TIRED: &str = "\"Con ese cansancio te\npasean ellos a vos.\"";
pub const VET_NO_PIZZA: &str = "\"¿Con una pizza encima?\nNi loco.\"";
pub const PIZZA_NO_DOGS: &str = "\"Con perros no.\nSe comen la muzza.\"";
pub const DOG_PICKED: &str = "¡Un perro a la correa!";
pub const DOG_ESCAPED: &str = "¡Uy! Con tanto tirón\nse te escapó uno.";
pub const DOG_CAUGHT: &str = "¡Lo agarraste!\nTe mira como si nada.";
/// Shown when the vet pays.
pub fn vet_pays(pesos: u64) -> String {
    let pesos = thousands(pesos);
    format!("\"Llegaron enteros.\"\nTomá ${pesos}.")
}
pub const CHALET: &str = "Ladra un perro.\nNo atiende nadie.";
/// Shown when a customer pays for a pizza.
pub fn gig_pays(pesos: u64) -> String {
    format!("Changa cumplida.\nTe pasan ${}.", thousands(pesos))
}
pub fn customer_pays(pesos: u64) -> String {
    let pesos = thousands(pesos);
    format!("\"¡Calentita!\"\nTe pagan ${pesos}.")
}

// Other places
pub const HOME: &str = "Tu casa. Alquilada.\nTe tirás a dormir...";
/// Shown on waking up.
pub fn new_day(previous_rate: u64, rate: u64) -> String {
    let change = match rate.cmp(&previous_rate) {
        std::cmp::Ordering::Greater => "Subió",
        std::cmp::Ordering::Less => "Bajó",
        std::cmp::Ordering::Equal => "Quedó",
    };
    let rate = thousands(rate);
    format!("¡Buen día! Según tu celu\nel dólar {change}: ${rate}.")
}

/// The day counter in the status panel.
pub fn day(day: u32) -> String {
    format!("Día {day}")
}

/// The money panel.
pub fn money(pesos: u64, dollars: u64) -> String {
    format!("${}  US${}", thousands(pesos), thousands(dollars))
}

/// Writes a number the Argentine way, with dots: 1234567 is "1.234.567".
fn thousands(number: u64) -> String {
    let digits = number.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(digit);
    }
    grouped
}
pub const BANK_TOO_POOR: &str = "Banco. No te alcanza\nni para un dólar.";
pub const BANK_BOUGHT: &str = "Dólares al colchón.\nDe ahí no se mueven.";
/// The bank's question, with a mark on the highlighted answer.
pub fn bank_offer(rate: u64, dollars: u64, buy: bool) -> String {
    let rate = thousands(rate);
    let (no, yes) = if buy { (" ", ">") } else { (">", " ") };
    format!("Dólar ${rate}. ¿Comprás {dollars}?\n{no} No\n{yes} Sí")
}

// Flyers
pub const FLYERS_OFFER: &str = "Kiosco. Repartime volantes:\nen el banco y los deptos.";
pub const FLYERS_WAITING: &str = "Kiosco. Te quedan volantes:\nbanco y deptos.";
pub const FLYERS_TIRED: &str = "Kiosco. Con esa cara no\nrepartís nada. Dormí.";
pub const FLYER_AT_BANK: &str = "Dejás un volante en la\nfila. Lo usan de abanico.";
pub const FLYER_AT_BUILDING: &str = "Pasás un volante por abajo\nde la puerta.";
/// Shown when the kiosk pays.
pub fn kiosk_pays(pesos: u64) -> String {
    let pesos = thousands(pesos);
    format!("\"Bien ahí, pibe.\"\nTomá ${pesos}.")
}
pub const BUILDING: &str = "El portero eléctrico\nno anda. Como siempre.";

// Door
pub const DOOR_TIRED: &str = "Estás sin energía para\nhacer fila. Andá a dormir.";
pub const DOOR_NOTHING: &str = "Ventanilla 3.\nSin trámite no hay turno.";
pub const DOOR_GREETING: &str = "Ventanilla 3.\n¿Venís por el trámite?";
pub const DOOR_DONE: &str = "Tu trámite ya está\nsellado. ¡Andá!";

// Encounter
pub const PATIENCE: &str = "Paciencia";
pub const PAPERWORK: &str = "Trámite";

pub const MENU_CHAMUYO: &str = "Chamuyo";
pub const MENU_REBUSQUE: &str = "Rebusque";
pub const MENU_CONTACTO: &str = "Contacto";
pub const MENU_RESPIRAR: &str = "Respirar hondo";
pub const MENU_TERMO: &str = "Termo";

pub const CHAMUYO_HIT: &str = "Le hablás de fútbol.\n¡Se ablanda!";
pub const CHAMUYO_MISS: &str = "Le hacés un chiste.\nNi te mira.";
pub const REBUSQUE: &str = "Sacás una fotocopia\nde la mochila.";
pub const CONTACTO: &str = "\"Vengo de parte de\nCacho.\" ¡Efectivo!";
pub const NO_CONTACTS: &str = "Cacho no te atiende más.";
pub const RESPIRAR: &str = "Respirás hondo.\nRecuperás paciencia.";
/// One line per use of the thermos, from hot to almost cold.
pub const THERMOS_SIPS: [&str; 3] = [
    "Te cebás un mate.
¡Está en su punto!",
    "Otro mate.
Ya está medio tibio.",
    "Un mate lavado y frío.
Algo es algo.",
];
pub const THERMOS_COLD: &str = "El termo está helado.";

pub const CLERK_PHOTOCOPY: &str = "\"Falta una fotocopia.\"";
pub const CLERK_SYSTEM: &str = "\"Se cayó el sistema.\"";
pub const CLERK_LUNCH: &str = "\"Vuelvo en 5 minutos.\"";

pub const WON: &str = "¡PUM! Sello puesto.\nTrámite terminado.";
pub const LOST: &str = "Te quedaste sin\npaciencia. Volvé mañana.";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::HOUSE_PRICE_DOLLARS;

    #[test]
    fn every_text_names_the_real_price_of_the_house() {
        let price = format!("US${HOUSE_PRICE_DOLLARS}");
        for message in [INTRO[1], REALTY_TOO_POOR, &house_offer(false)] {
            assert!(message.contains(&price), "{message}");
        }
        assert!(hint(Hint::BuyHouse).contains(&price));
    }

    #[test]
    fn every_hideout_is_described_differently() {
        let mut clues: Vec<_> = crate::dogs::HIDEOUTS.map(hideout).to_vec();
        clues.sort_unstable();
        clues.dedup();
        assert_eq!(clues.len(), crate::dogs::HIDEOUTS.len());
    }

    #[test]
    fn every_dialog_line_fits_on_screen() {
        let place = Place::Realty; // The longest sign.
        let mut messages = vec![
            ringing(place, false),
            phone_screen(99, 9_999_999, Some(place)),
            app(999_999, 999, false),
            phone_offer(9_999_999, false),
            new_day(1500, 999_999),
            PHONE_BOUGHT.to_owned(),
            PHONE_TOO_POOR.to_owned(),
            NOTHING_TO_STEAL.to_owned(),
        ];
        for kind in [Stranger::CryptoSeller, Stranger::Fixer, Stranger::Snatcher] {
            messages.push(accosted(kind, 999_999, false));
        }
        for deal in [
            Deal::TooPoor,
            Deal::Profit(999_999),
            Deal::Scammed(999_999),
            Deal::Stamped(0),
            Deal::Escaped,
            Deal::Robbed(999_999),
        ] {
            messages.push(street_deal(deal));
        }
        // The full screen has room for more lines than a dialog.
        let screen = summary(999, 999, 999_999_999, false);
        assert!(screen.lines().count() <= 8);
        assert!(screen.lines().all(|line| line.chars().count() <= 30));
        for message in messages {
            assert!(message.lines().count() <= 3, "{message}");
            for line in message.lines() {
                assert!(line.chars().count() <= 30, "{line}");
            }
        }
    }

    #[test]
    fn thousands_are_separated_with_dots() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(950), "950");
        assert_eq!(thousands(7500), "7.500");
        assert_eq!(thousands(1234567), "1.234.567");
    }
}
