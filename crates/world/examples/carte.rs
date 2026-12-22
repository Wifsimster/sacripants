//! Une carte de l'île en texte : `cargo run -p world --example carte -- x0 z0 pas`.
//! Un chiffre donne les mètres vers l'intérieur des terres (9 pour neuf et plus), `~` la mer, `/` une pente raide, `#` du solide.
use world::Solid;
use world::glam::vec2;

fn main() {
    let v: Vec<f32> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let [x0, z0, step] = v[..] else { panic!("x0 z0 pas") };
    let island = world::Island::new();
    println!("colonnes de {step} m depuis x = {x0}");
    for j in 0..34 {
        let z = z0 + j as f32 * step;
        let row: String = (0..90)
            .map(|i| {
                let x = x0 + i as f32 * step;
                let solid = island.things.iter().any(|t| {
                    t.solid != Solid::None && !matches!(t.solid, Solid::Post(..)) && t.at.y < island.ground(x, z) + 3.0 && {
                        let m = world::models::models().get(&t.model);
                        vec2(t.at.x - x, t.at.z - z).length() < (m.hi.x - m.lo.x).min(m.hi.z - m.lo.z) * 0.5 * t.scale + 0.4
                    }
                });
                match island.inland(x, z) {
                    _ if solid => '#',
                    d if d < 0.0 || island.water(x, z).is_some() => '~',
                    _ if island.normal(x, z).y < 0.85 => '/',
                    _ if island.path_distance(vec2(x, z)) < 0.0 => '=',
                    d => char::from_digit(d.min(9.0) as u32, 10).unwrap(),
                }
            })
            .collect();
        println!("{z:6.0} {row}");
    }
}
