//! Liste les modèles et leurs boîtes : `cargo run -p world --example noms`.
fn main() {
    let all = world::models::models();
    let mut names: Vec<_> = all.names().filter(|n| !n.ends_with(['~', '^'])).collect();
    names.sort();
    for n in names {
        let m = all.get(n);
        print!("{n} {:.1}x{:.1}x{:.1}@{:.1} | ", m.hi.x - m.lo.x, m.hi.y - m.lo.y, m.hi.z - m.lo.z, m.lo.y);
    }
    println!();
    let i = world::Island::new();
    for s in [
        "anneauA",
        "pupitre0",
        "anneauB",
        "pupitre1",
        "luge",
        "fortA",
        "fortB",
        "igloo",
        "etang",
        "geant",
        "fontaine",
        "mairie",
        "marche",
        "estrade",
        "balancoire",
        "toboggan",
        "tarte",
        "phare",
    ] {
        let p = i.spot(s);
        println!("{s} {:.1} {:.1} {:.1} yaw {:.2}", p.at.x, p.at.y, p.at.z, p.yaw);
    }
}
