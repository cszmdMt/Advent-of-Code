use std::collections::HashMap;

fn main() {
    let input = include_str!("input.txt");

    for sor in input.lines() {
        println!("{}", sor);
    }

    // 1. lépés:  összes érték megszámolása:

    let mut szamok_darab: HashMap<&str, i32> = HashMap::new();

    for szam in input.lines() {
        *szamok_darab.entry(szam).or_insert(0) += 1;
    }

    for (kulcs, ertek) in &szamok_darab {
        println!("{} {}", kulcs, ertek)
    }

    // 2. lépés: legnagyobb 3 szám megkeresése
    let mut legnagyobb_3_szam : Vec<i32> = Vec::new();
    let mut legnagyobb_1 : i32 = 0;
    let mut legnagyobb_2 : i32 = 0;
    let mut legnagyobb_3 : i32 = 0;

    for (kulcs, &ertek) in &szamok_darab {
        if legnagyobb_1 < ertek {
            legnagyobb_1 = kulcs.trim().parse::<i32>().unwrap();
        }
    }
    legnagyobb_3_szam.push(legnagyobb_1);

    for (kulcs, &ertek) in &szamok_darab {
        if (legnagyobb_2 < ertek) && (legnagyobb_1 != legnagyobb_2) && (legnagyobb_2 < legnagyobb_1) {
            legnagyobb_2 = kulcs.trim().parse::<i32>().unwrap();
        }
    }
    legnagyobb_3_szam.push(legnagyobb_2);

    for (kulcs, &ertek) in &szamok_darab {
        if (legnagyobb_3 < ertek) && (legnagyobb_3 != legnagyobb_2) && (legnagyobb_3 < legnagyobb_1) {
            legnagyobb_3 = kulcs.trim().parse::<i32>().unwrap();
        }
    }
    legnagyobb_3_szam.push(legnagyobb_3);

    // 3. lépés: 3 leggyakoribb szám szorzata
    let szorzat : i32 = legnagyobb_1 * legnagyobb_2 * legnagyobb_3;

    print!("A három leggyakoribb szám szorzata: {}", szorzat);   



}
