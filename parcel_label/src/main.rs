mod structures;
use structures::Cargo;

fn calculate_price(weight: i32) -> f64 {
    let cost: f64 = match weight {
        0..=999 => 45.50,
        1_000..=4_999 => 79.90,
        5_000..=19_999 => 110.90,
        _ => 250.00
    };

    return cost;
}

fn load_remaining_parcels(weight: i32) -> (i32, i32) {
    let mut room_kg: i32 = 50_500;
    let mut parcel_weight: i32 = weight;
    let mut weight_used_till_now: i32 = 0;

    println!("Beginning cargo loading...");

    while parcel_weight != 0 && room_kg.is_negative() == false {
        parcel_weight -= 1;
        weight_used_till_now += 1;
        room_kg -= 1;
    };

    return (weight_used_till_now, room_kg);
}

fn calculate_cargo_weight(parcels: &[Cargo]) -> i32 {
    let mut total_weight = 0;

    for cargo in parcels {
        total_weight += cargo.weight; 
    };

    return total_weight;
}

fn check_cargo_safety(cargo: &Cargo) -> bool {
    let prohibited = ["nuclear", "munition", "chemical", "hazardous"];
    let mut flagged = false;

    for pr in prohibited {
        if cargo.kind == pr {
            flagged = true;
            break; 
        }
    };

    return flagged;
}

fn main() {
    let parcels: Vec<Cargo> = vec![
        Cargo {
            item: String::from(".223 cartridges"),
            weight: 2500,
            kind: String::from("munition")
        },
        Cargo {
            item: String::from("sarin gas"),
            weight: 5000,
            kind: String::from("chemical")
        },
        Cargo {
            item: String::from("spices"),
            weight: 348,
            kind: String::from("natural")
        },
        Cargo {
            item: String::from("fish"),
            weight: 891,
            kind: String::from("natural")
        }
    ];

    println!("==============================Cargo Weight Processing & Loading==============================");

    let total_weight: i32 = calculate_cargo_weight(&parcels);
    let (weight_used, remaining_kg) = load_remaining_parcels(total_weight);
    let cost: f64 = calculate_price(total_weight);

    println!("==============================Cargo Screening==============================");

    let mut flagged = 0;
    let mut cleared: i32 = 0;

    for cargo in &parcels {
        if check_cargo_safety(&cargo) {
            cleared += 1;
            println!("Cargo item '{}' has been flagged as {} based", cargo.item, cargo.kind)

        } else {
            flagged += 1;
            println!("Cargo item '{}' has cleared inspection", cargo.item);

        }
    };

    println!("======================================Shipment Summary======================================");

    println!("💵 Total cost: ${cost}");
    println!("📦 Parcels Loaded (kg): {weight_used} | ⚖️ Space Remaining: {remaining_kg}");
    println!("🚩 Cargo Flagged: {flagged} | ✅ Cargo Cleared: {cleared}");
}
