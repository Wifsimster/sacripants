//! La partie elle-même : qui est là, l'heure qu'il est, et ce que chaque pas de temps déclenche.

use std::collections::HashSet;
use std::f32::consts::{PI, TAU};
use std::hash::{BuildHasher, RandomState};
use std::sync::Arc;

use world::glam::{Quat, Vec2, Vec3, vec2, vec3};
use world::island::DEEP;
use world::noise::Dice;
use world::phys::{self, TALL};
use world::rapier::prelude::*;
use world::{Island, Scene, Walker};

use crate::angling::{Cast, shoal_spots};
use crate::casino::House;
use crate::circuit::{Course, Pilot};
use crate::eggs::Nest;
use crate::flash::{Flash, Vote};
use crate::folk::Folk;
use crate::holidays::Chest;
use crate::offers::Places;
use crate::props::Prop;
use crate::quiz::{Question, Topic};
use crate::roads::Roads;
use crate::secrets::SECRETS;
use crate::wonders::Simon;
use crate::{Pose, *};

/// L'heure du matin au début de la journée, celle du soir à la fin.
pub const MORNING: f32 = 0.06;
pub const EVENING: f32 = 0.70;
/// Durée de la remise des prix ; ensuite, chacun redevient libre, et l'hôte lance une autre journée s'il veut.
pub const CEREMONY: f32 = 48.0;
/// Une place vide reste réservée pendant ce temps, même si une neuvième personne la voudrait.
const AWAY: f32 = 90.0;
/// Sans nouvelles depuis tout ce temps, quelqu'un est à l'arrêt.
const SILENCE: f32 = 0.5;

/// Ce qu'une personne a fait de sa journée, pour les prix farfelus.
#[derive(Clone, Default, Debug)]
pub struct Tally {
    pub walked: f32,
    pub swum: f32,
    pub flown: f32,
    pub chased: u32,
    pub caught: u32,
    pub punches: u32,
    pub punched: u32,
    pub snow: u32,
    pub throws: u32,
    pub eaten: u32,
    pub petted: u32,
    pub talks: u32,
    pub flashes: u32,
    pub riddles: u32,
    pub hats: u32,
    pub hidden: f32,
    pub fish: u32,
    /// La plus grosse prise, en centimètres.
    pub biggest: f32,
    /// Coups de pelle, châteaux finis, et secondes passées à ne rien faire.
    pub holes: u32,
    pub castles: u32,
    /// Châteaux commencés, et finis par un autre.
    pub begun: u32,
    pub rested: f32,
    /// A réussi son bronzage.
    pub golden: bool,
    /// Tours de circuit.
    pub laps: u32,
}

pub struct Player {
    pub info: PlayerInfo,
    pub token: [u8; 16],
    pub at: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub stance: Stance,
    pub pace: f32,
    pub(crate) body: RigidBodyHandle,
    /// Les positions reçues avant cet instant datent d'avant une téléportation.
    pub(crate) mute: f32,
    /// Là où on vient de l'envoyer : jusqu'à cet instant, qui se dit loin de là n'en a pas encore eu vent.
    pub(crate) sent: (Vec3, f32),
    /// La dernière fois qu'il a dit où il était.
    heard: f32,
    pub(crate) stun: f32,
    pub(crate) fx_until: f32,
    /// Coups de poing et boules de neige reçus récemment.
    pub(crate) bashes: Vec<f32>,
    pub(crate) chilled: Vec<f32>,
    pub(crate) wiggle: u8,
    pub(crate) carried_since: f32,
    /// Qui vient de nous envoyer valser.
    pub(crate) flung: Option<(PlayerId, f32, bool)>,
    /// Le plus haut atteint depuis la dernière fois au sol, et le temps passé sous une poule.
    pub(crate) top: f32,
    pub(crate) glide: f32,
    pub(crate) ride_since: f32,
    /// D'où, et quand, on a sauté de la balançoire.
    pub(crate) jumped_from: Option<(Vec3, f32)>,
    pub(crate) hidden: bool,
    pub(crate) tomatoes: u8,
    pub(crate) knocks: Vec<u8>,
    pub(crate) stalls: u8,
    pub(crate) hens: u8,
    /// Personne ne le poursuit avant cet instant : il vient de se faire prendre.
    pub(crate) grace: f32,
    /// Dernière boule d'énergie, dernier coup de poing, dernière descente en luge.
    pub(crate) charged: f32,
    pub(crate) jab: f32,
    pub(crate) sledded: f32,
    /// A déjà vidé le coffre de la grotte.
    pub(crate) hoard: bool,
    /// Les vélos de la bande déjà essayés, un bit chacun.
    pub(crate) gang: u8,
    /// La ligne à l'eau, et combien de carpes sans talent ont déjà mordu.
    pub(crate) cast: Option<Cast>,
    pub(crate) carps: u32,
    /// Départ, et prochaine porte.
    pub(crate) race: Option<(f32, u8)>,
    /// Où il en est sur le circuit, et son meilleur tour du jour.
    pub(crate) course: Course,
    pub(crate) lap_best: Option<f32>,
    /// Le dernier bolide qu'il a choisi : c'est avec celui-là qu'il court.
    pub(crate) kart: Option<usize>,
    /// Pas renversé de nouveau par un villageois avant cet instant.
    pub(crate) struck: f32,
    pub(crate) on_pad: Option<u8>,
    pub(crate) sphinx: u8,
    pub(crate) question: Option<Question>,
    /// Quand Célestine, puis le vieux sage, auront une nouvelle énigme.
    pub(crate) riddled: [f32; 2],
    /// Le chapeau que l'on possède, le lot du casino que l'on a mis dessus, et celui que l'on a chipé et posé par-dessus tout.
    pub(crate) own: Option<Hat>,
    pub(crate) lot: Option<Hat>,
    pub(crate) over: Option<Hat>,
    /// Depuis quand la place est vide, si la personne est partie.
    pub(crate) left: f32,
    pub(crate) ninja: f32,
    /// Dernier coup de pelle ou de main dans le sable.
    pub(crate) spade: f32,
    /// Secondes de soleil sur la peau, et depuis quand on se repose.
    pub(crate) sun: f32,
    pub(crate) resting: f32,
    pub(crate) tally: Tally,
    /// Points gagnés par épreuve éclair, remis à zéro à chacune.
    pub(crate) flash: u32,
    /// Pas de nouveau score, ni de nouveau message, avant ces instants.
    pub(crate) scored: f32,
    pub(crate) mailed: f32,
    /// Jusqu'où l'on a déjà pris la parole à l'écrit.
    pub(crate) chatted: f32,
    /// La borne essayée, puis le cube rangé : un bit chacun.
    pub(crate) toys: u8,
    /// Le cadeau du casino ; quand un lot pourra resservir, et quand on pourra refouiller sa besace.
    pub(crate) gift: bool,
    pub(crate) trick: f32,
    pub(crate) rummage: f32,
}

impl Player {
    pub fn airborne(&self) -> bool {
        matches!(self.stance, Stance::Air | Stance::Fall | Stance::Glide)
    }
    /// On peut le frapper, l'attraper, lui voler son chapeau. Porté par quelqu'un ou entre deux anneaux, non.
    pub(crate) fn there(&self) -> bool {
        self.info.online && self.info.by.is_none() && self.info.fx != Some(Fx::Afar)
    }
    pub fn free(&self, now: f32) -> bool {
        self.info.online && now >= self.stun && self.info.by.is_none() && !matches!(self.info.fx, Some(Fx::Snowman | Fx::Afar))
    }
    /// Perd le chapeau du dessus, et retrouve le sien s'il était dessous.
    pub(crate) fn bare(&mut self) -> Option<Hat> {
        let lost = self.over.take().or_else(|| self.lot.take()).or_else(|| self.own.take());
        self.show_hat();
        lost
    }
    /// Remplace le chapeau que l'on possède, et rend l'ancien. Le lot que l'on portait retourne à la malle ; un lot à soi que
    /// l'on récupère se remet à sa place.
    pub(crate) fn possess(&mut self, hat: Option<Hat>) -> Option<Hat> {
        let lot = self.lot.take();
        let old = if hat.and_then(|h| prizes::rank(What::Hat(h))).is_some_and(|k| self.info.trunk & (1 << k) != 0) {
            self.lot = hat;
            lot
        } else {
            std::mem::replace(&mut self.own, hat).or(lot)
        };
        self.show_hat();
        old
    }
    /// Met la tenue choisie. Un lot chipé dans la journée ne revient pas parce que l'on change de coiffure.
    pub(crate) fn dress(&mut self, looks: Looks) {
        let was = std::mem::replace(&mut self.info.looks, looks.honest()).hat;
        if self.info.looks.hat != was {
            self.lot = self.info.looks.hat;
            self.show_hat();
        }
    }
    /// Met un chapeau gagné, ou l'ôte.
    pub(crate) fn top(&mut self, hat: Option<Hat>) {
        // Le même, chipé plus tôt à un copain : inutile d'en porter deux.
        self.own = self.own.filter(|h| Some(*h) != hat);
        (self.lot, self.info.looks.hat) = (hat, hat);
        self.show_hat();
    }
    /// Pose un chapeau chipé par-dessus tout le reste, ou l'enlève.
    pub(crate) fn cover(&mut self, hat: Option<Hat>) -> Option<Hat> {
        let old = std::mem::replace(&mut self.over, hat);
        self.show_hat();
        old
    }
    fn show_hat(&mut self) {
        self.info.hat = self.over.or(self.lot).or(self.own);
    }
    /// Le milieu du corps.
    pub fn chest(&self) -> Vec3 {
        self.at + Vec3::Y * 0.7
    }
}

pub struct Game {
    pub island: Arc<Island>,
    pub(crate) scene: Scene,
    pub(crate) roads: Roads,
    pub(crate) dice: Dice,
    /// Les caprices des chats : à part, pour que rien d'autre n'en dépende.
    pub(crate) whim: Dice,
    /// Le secret d'où sortent les `tag`. Il ne quitte pas l'hôte.
    seal: RandomState,
    pub tick: u32,
    pub(crate) now: f32,
    pub phase: f32,
    pub stage: Stage,
    pub players: Vec<Player>,
    pub(crate) folk: Vec<Folk>,
    pub(crate) props: Vec<Prop>,
    pub(crate) shots: Vec<Flying>,
    pub(crate) next_shot: u16,
    pub(crate) next_prop: BodyId,
    pub fix: Fixtures,
    /// La combientième journée de la série, 0 avant la première, et leur durée en minutes.
    pub(crate) day: u16,
    pub(crate) minutes: u8,
    pub(crate) flash: Option<Flash>,
    /// Le défi proposé, quand on pourra en proposer un autre, et ceux qu'il reste à jouer dans la série.
    pub(crate) vote: Option<Vote>,
    pub(crate) next_vote: f32,
    pub(crate) rounds: u8,
    pub(crate) next_flash: f32,
    /// Le défi annoncé, et quand il commence.
    pub(crate) herald: Option<(FlashKind, f32)>,
    pub(crate) last_flash: Option<FlashKind>,
    /// Les défis qui n'ont pas encore eu leur tour.
    pub(crate) bag: Vec<FlashKind>,
    /// Quand quelqu'un a tourné le bouton de l'autoradio.
    pub(crate) tuned: f32,
    /// Quand la platine a envoyé sa dernière trame, et son dernier titre.
    pub(crate) aired: f32,
    pub(crate) titled: f32,
    pub(crate) house: House,
    /// Les coffres enfouis, et les trous encore frais.
    pub(crate) chests: Vec<Chest>,
    pub(crate) holes: Vec<(Vec3, f32)>,
    pub(crate) race_best: Option<(PlayerId, f32)>,
    pub(crate) lap_best: Option<(PlayerId, f32)>,
    /// Les villageois au volant, le temps d'un Grand Prix.
    pub(crate) pilots: Vec<Pilot>,
    /// Des bolides tournent : les bêtes avisées évitent la piste.
    pub(crate) hot: bool,
    pub(crate) best_fish: Option<(PlayerId, Fish)>,
    /// Avec à qui ils sont : un nom, cela se change.
    pub(crate) records: Vec<([u8; 16], Record)>,
    /// Où un banc de poissons peut s'installer, et quand le prochain déménage.
    pub(crate) shoal_spots: Vec<Vec2>,
    pub(crate) shoal_next: f32,
    /// Premier à avoir fait chaque bêtise et trouvé chaque clin d'œil.
    pub(crate) firsts: Marks,
    pub(crate) first_secrets: Marks,
    pub(crate) seen: HashSet<u64>,
    /// Ce qui doit arriver plus tard.
    pub(crate) later: Vec<(f32, Later)>,
    pub(crate) buttons: Vec<Vec3>,
    pub(crate) stage_since: f32,
    pub(crate) ufo_done: bool,
    pub(crate) eggs: Nest,
    pub(crate) simon: Option<Simon>,
    pub(crate) pads: [Vec3; 4],
    pub(crate) places: Places,
    /// Les buissons où l'on se cache.
    pub(crate) bushes: Vec<Vec3>,
    pub(crate) speech_broken: bool,
    /// Le collisionneur du portail quand il est fermé, et qui y a touché en dernier. Ceux des deux iris.
    pub(crate) gate: Option<ColliderHandle>,
    pub(crate) iris: [Option<ColliderHandle>; 2],
    pub(crate) gate_by: Option<PlayerId>,
    pub(crate) dialer: Option<PlayerId>,
    pub(crate) phone_next: f32,
    pub(crate) gnome_steps: u8,
    /// Le rocher, qui il poursuit, et jusqu'à quand.
    pub(crate) boulder: Option<(BodyId, PlayerId, f32)>,
    /// Le mouton qui s'envole, d'où, et depuis quand.
    pub(crate) ufo: Option<(BodyId, Vec3, f32)>,
    out: Vec<(To, Event)>,
    pub(crate) sent: Option<State>,
}

pub(crate) struct Flying {
    pub id: u16,
    pub shot: Shot,
    pub by: BodyId,
    pub at: Vec3,
    pub vel: Vec3,
    pub until: f32,
}

/// Des suites qui prennent un peu de temps.
#[derive(Clone, Debug)]
pub(crate) enum Later {
    DoorOpens { door: u8, by: PlayerId },
    WellSpits { item: Item, by: PlayerId },
    Rocket { at: Vec3, color: u8 },
    Sneeze { by: PlayerId },
    GiantSleeps,
    Fire { by: PlayerId, sheep: Option<BodyId> },
    HensCalm,

    DragonAsks { player: PlayerId },
    FireAgain,
    BoatBack,
    DragonLeaves,
    StatueBare,
    StatueShaved,
    ScarecrowBare,
    BlockAgain(u8),
    DigAgain(u8),
    Regrow(u16),
    BuryChest,
    Boulder { by: PlayerId },
    TomatoRain { until: f32 },
    SwordBack,
    Say { who: BodyId, text: String },
}

pub(crate) fn flat(v: Vec3) -> Vec2 {
    vec2(v.x, v.z)
}

pub(crate) fn body_groups(member: Group, with: Group) -> InteractionGroups {
    InteractionGroups::new(member, with, InteractionTestMode::And)
}

impl Game {
    pub fn new(island: Arc<Island>, seed: u32) -> Self {
        let scene = Scene::new(&island);
        let roads = Roads::new(&scene, &island);
        let buttons = buttons(&island);
        let bushes = island.things.iter().filter(|t| t.model.starts_with("bush")).map(|t| t.at).collect();
        let (pads, places, shoal_spots) = (pads(&island), Places::new(&island), shoal_spots(&island));
        let mut game = Self {
            island,
            scene,
            roads,
            dice: Dice::new(seed),
            whim: Dice::new(seed ^ 0xca7),
            seal: RandomState::new(),
            tick: 0,
            now: 0.0,
            phase: 0.25,
            stage: Stage::Lobby,
            players: vec![],
            folk: vec![],
            props: vec![],
            shots: vec![],
            next_shot: 0,
            next_prop: PROPS,
            fix: Fixtures::default(),
            day: 0,
            minutes: 15,
            flash: None,
            vote: None,
            next_vote: 0.0,
            rounds: 0,
            next_flash: 0.0,
            herald: None,
            last_flash: None,
            bag: vec![],
            chests: vec![],
            holes: vec![],
            tuned: -9.0,
            aired: 0.0,
            titled: 0.0,
            house: House::default(),
            race_best: None,
            lap_best: None,
            pilots: vec![],
            hot: false,
            best_fish: None,
            records: vec![],
            shoal_spots,
            shoal_next: 0.0,
            firsts: 0,
            first_secrets: 0,
            seen: HashSet::new(),
            later: vec![],
            buttons,
            stage_since: 0.0,
            ufo_done: false,
            eggs: Nest::default(),
            simon: None,
            pads,
            places,
            bushes,
            speech_broken: false,
            gate: None,
            iris: [None; 2],
            gate_by: None,
            dialer: None,
            phone_next: 0.0,
            gnome_steps: 0,
            boulder: None,
            ufo: None,
            out: vec![],
            sent: None,
        };
        game.settle_folk();
        game.scatter();
        game.draw_address();
        game.stock_waters();
        game.stock_window();
        game.set_gate(false);
        game
    }

    // ------------------------------------------------------------- joueurs

    /// Le nom sous lequel les autres le verront : un homonyme reçoit un numéro.
    pub(crate) fn naming(&self, id: PlayerId, name: &str) -> String {
        let plain = tidy(name);
        let taken = |n: &str| self.players.iter().any(|p| p.info.id != id && p.info.name.to_lowercase() == n.to_lowercase());
        if !taken(&plain) {
            return plain;
        }
        let short: String = plain.chars().take(MAX_NAME - 2).collect();
        (2..).map(|k| format!("{} {k}", short.trim_end())).find(|n| !taken(n)).expect("huit joueurs au plus")
    }

    /// Entre dans la partie, ou y revient avec le même jeton.
    pub fn join(&mut self, name: &str, looks: Looks, token: [u8; 16]) -> Result<PlayerId, Refusal> {
        let looks = looks.honest();
        if let Some(id) = self.players.iter().find(|p| p.token == token).map(|p| p.info.id) {
            let name = self.naming(id, name);
            let p = self.player_mut(id).expect("trouvé à l'instant");
            p.info.online = true;
            p.info.name = name;
            p.dress(looks);
            let (at, yaw) = (p.at, p.yaw);
            self.resign(id);
            // Un jeu relancé ne sait plus rien du combat en cours, ni de sa musique.
            self.stow(id);
            self.lift_needle(id);
            self.tell(To::All, Event::Joined(id));
            self.teleport(id, at, yaw);
            return Ok(id);
        }
        // Une place libre, sinon celle de quelqu'un qui est parti depuis longtemps et n'a rien marqué.
        let id = (0..MAX_PLAYERS as u8).find(|id| self.players.iter().all(|p| p.info.id != *id)).or_else(|| {
            let gone = self.players.iter().filter(|p| !p.info.online && self.now - p.left > AWAY).min_by_key(|p| p.info.score)?.info.id;
            self.forget(gone);
            Some(gone)
        });
        let Some(id) = id else { return Err(Refusal::Full) };
        let a = id as f32 / 8.0 * TAU + 0.6;
        let at = self.on_ground(a.sin() * 7.5, a.cos() * 7.5);
        let (body, _) = self.scene.world.insert(
            RigidBodyBuilder::kinematic_position_based().translation(at + Vec3::Y * TALL / 2.0),
            ColliderBuilder::capsule_y(TALL / 2.0 - 0.3, 0.3).friction(0.2).collision_groups(body_groups(Group::GROUP_2, Group::GROUP_3)),
        );
        let name = self.naming(id, name);
        let tag = self.seal.hash_one(token);
        self.players.push(Player {
            info: PlayerInfo {
                id,
                tag,
                name,
                looks,
                online: true,
                score: 0,
                pranks: 0,
                secrets: 0,
                buttons: 0,
                purse: 0,
                bag: vec![],
                trunk: 0,
                hat: looks.hat,
                hold: None,
                ride: None,
                carry: None,
                by: None,
                seat: None,
                snow: 0,
                fx: None,
                rod: false,
                line: None,
                bait: None,
                fish: 0,
                worms: 0,
                tan: 0,
                crowns: 0,
                lap: None,
            },
            token,
            at,
            vel: Vec3::ZERO,
            yaw: a + PI,
            stance: Stance::Stand,
            pace: 0.0,
            body,
            mute: 0.0,
            sent: (Vec3::ZERO, 0.0),
            heard: 0.0,
            stun: 0.0,
            fx_until: 0.0,
            bashes: vec![],
            chilled: vec![],
            wiggle: 0,
            carried_since: 0.0,
            flung: None,
            top: at.y,
            glide: 0.0,
            ride_since: 0.0,
            jumped_from: None,
            hidden: false,
            tomatoes: 0,
            knocks: vec![],
            stalls: 0,
            hens: 0,
            grace: 0.0,
            charged: 0.0,
            jab: 0.0,
            sledded: -99.0,
            hoard: false,
            gang: 0,
            cast: None,
            carps: 0,
            race: None,
            course: Course::default(),
            lap_best: None,
            kart: None,
            struck: 0.0,
            on_pad: None,
            sphinx: 0,
            question: None,
            riddled: [0.0; 2],
            own: None,
            lot: looks.hat,
            over: None,
            left: 0.0,
            ninja: 0.0,
            spade: 0.0,
            sun: 0.0,
            resting: 0.0,
            tally: Tally::default(),
            flash: 0,
            scored: 0.0,
            mailed: 0.0,
            chatted: 0.0,
            toys: 0,
            gift: false,
            trick: 0.0,
            rummage: 0.0,
        });
        self.players.sort_by_key(|p| p.info.id);
        self.tell(To::All, Event::Joined(id));
        self.teleport(id, at, a + PI);
        Ok(id)
    }

    pub fn leave(&mut self, id: PlayerId) {
        self.let_go(id);
        let now = self.now;
        let Some(p) = self.player_mut(id) else { return };
        if !p.info.online {
            return;
        }
        p.info.online = false;
        p.info.seat = None;
        p.left = now;
        if p.question.take().is_some_and(|q| q.topic == Topic::Wish) {
            self.wish(id, 0);
        }
        self.recall(id);
        self.fix.scenes.retain(|s| s.who != id);
        self.lift_needle(id);
        self.tell(To::All, Event::Left(id));
        // En attendant le départ, une place abandonnée se libère tout de suite. Entre deux journées, ses couronnes l'attendent.
        if self.stage == Stage::Lobby && self.day == 0 {
            self.forget(id);
        }
    }

    fn forget(&mut self, id: PlayerId) {
        self.let_go(id);
        self.walk_out(id);
        if let Some(k) = self.players.iter().position(|p| p.info.id == id) {
            let p = self.players.remove(k);
            // Qui reprendra ce numéro n'est jamais venu dans la pièce qui n'existe pas.
            self.eggs.ring.forget(id);
            self.records.retain(|r| r.0 != p.token);
            self.scene.world.remove_body(p.body);
        }
    }

    pub fn motion(&mut self, id: PlayerId, m: Motion) {
        let now = self.now;
        let show = matches!(self.stage, Stage::Ceremony(_));
        let Some(p) = self.player_mut(id) else { return };
        // Sur une liaison lente, la position d'avant le voyage arrive encore bien après lui.
        let late = now < p.sent.1 && m.at().distance(p.sent.0) > 12.0;
        if !m.sane() || now < p.mute || late {
            return;
        }
        p.sent.1 = 0.0;
        if show {
            // Pendant la remise des prix, chacun reste à sa place : seuls les gestes comptent.
            (p.vel, p.pace, p.stance) = (Vec3::ZERO, 0.0, Stance::from_u8(m.stance).unwrap_or_default());
            return;
        }
        if matches!(p.info.seat, Some(Seat::Cabin(..))) {
            // Le téléphérique sait mieux que personne où sont ses passagers : voir `live`.
            (p.pace, p.stance) = (0.0, Stance::from_u8(m.stance).unwrap_or_default());
            return;
        }
        let was = p.at;
        (p.at, p.heard) = (m.at(), now);
        // Plus vite que le canon, personne ne va.
        p.vel = m.vel().clamp_length_max(45.0);
        // Un tour, c'est un tour : on ne compte pas les pirouettes de toute la journée.
        p.yaw = m.yaw.rem_euclid(TAU);
        p.stance = Stance::from_u8(m.stance).unwrap_or_default();
        p.pace = m.pace;
        let step = p.at.distance(was).min(3.0);
        match p.stance {
            Stance::Swim => p.tally.swum += step,
            Stance::Air | Stance::Fall | Stance::Glide => p.tally.flown += step,
            // Le mouton, le vélo et le moteur font tout le travail.
            Stance::Ride | Stance::Pedal | Stance::Pillion | Stance::Drive => {}
            _ => p.tally.walked += step,
        }
    }

    pub(crate) fn teleport(&mut self, id: PlayerId, at: Vec3, yaw: f32) {
        self.recall(id);
        let now = self.now;
        if let Some(p) = self.player_mut(id) {
            (p.at, p.yaw, p.vel, p.mute, p.top) = (at, yaw, Vec3::ZERO, now + 0.35, at.y);
            p.sent = (at, now + 2.0);
            (p.info.seat, p.info.ride, p.stance) = (None, None, Stance::Stand);
        }
        self.tell(To::All, Event::Teleport { player: id, at: at.to_array(), yaw });
    }

    /// Lâche tout : objet, copain, monture.
    pub(crate) fn let_go(&mut self, id: PlayerId) {
        self.drop_held(id, Vec3::ZERO);
        self.untangle(id);
    }

    /// Lâche copain et monture, et garde ce qu'il a en main.
    pub(crate) fn untangle(&mut self, id: PlayerId) {
        let Some(p) = self.player_mut(id) else { return };
        let (carry, by) = (p.info.carry.take(), p.info.by.take());
        p.info.ride = None;
        p.info.seat = None;
        (p.info.rod, p.info.line, p.cast) = (false, None, None);
        if let Some(q) = carry.and_then(|c| self.player_mut(c)) {
            q.info.by = None;
        }
        if let Some(q) = by.and_then(|c| self.player_mut(c)) {
            q.info.carry = None;
        }
    }

    pub fn player(&self, id: PlayerId) -> Option<&Player> {
        self.players.iter().find(|p| p.info.id == id)
    }
    pub(crate) fn player_mut(&mut self, id: PlayerId) -> Option<&mut Player> {
        self.players.iter_mut().find(|p| p.info.id == id)
    }
    pub(crate) fn online(&self) -> Vec<PlayerId> {
        self.players.iter().filter(|p| p.info.online).map(|p| p.info.id).collect()
    }
    /// Où est ce corps, quel qu'il soit.
    pub fn whereabouts(&self, id: BodyId) -> Option<Vec3> {
        match id {
            ..FOLK => self.player(id as u8).map(|p| p.at),
            FOLK..PROPS => self.folk.get((id - FOLK) as usize).map(|f| f.walker.at),
            _ => self.prop(id).map(|p| p.at),
        }
    }
    /// Un point posé sur le sol.
    pub(crate) fn on_ground(&self, x: f32, z: f32) -> Vec3 {
        let y = self.island.ground(x, z);
        vec3(x, self.scene.floor(vec3(x, y + 0.5, z)).unwrap_or(y).max(y), z)
    }

    // -------------------------------------------------------------- score

    pub(crate) fn tell(&mut self, to: To, event: Event) {
        debug_assert!(event.sane(), "{event:?}");
        self.out.push((to, event));
    }
    pub(crate) fn say(&mut self, who: BodyId, text: impl Into<String>) {
        self.tell(To::All, Event::Say { who, text: text.into() });
    }
    pub(crate) fn scoring(&self) -> bool {
        matches!(self.stage, Stage::Day { .. })
    }
    pub(crate) fn has(&self, id: PlayerId, prank: Prank) -> bool {
        self.player(id).is_some_and(|p| p.info.pranks & prank.bit() != 0)
    }

    /// Une bêtise accomplie. Compte une fois par personne ; la première vaut plus, et sans témoin aussi.
    pub(crate) fn crime(&mut self, id: PlayerId, prank: Prank, at: Vec3) {
        if self.player(id).is_none() {
            return;
        }
        let unseen = !self.anyone_watching(id, at);
        if !unseen && let Some(owner) = prank.owner() {
            self.alarm(id, Some(owner), false);
        }
        if !self.scoring() || self.has(id, prank) {
            return;
        }
        let first = self.firsts & prank.bit() == 0;
        self.firsts |= prank.bit();
        let mut points = prank.entry().points as f32;
        points *= if unseen { 1.5 } else { 1.0 } + if first && self.online().len() > 1 { 0.5 } else { 0.0 };
        let points = (points / 10.0).round() as u32 * 10;
        let Some(p) = self.player_mut(id) else { return };
        p.info.pranks |= prank.bit();
        p.info.score += points;
        self.tell(To::All, Event::Prank { player: id, prank, points, first, unseen });
    }

    /// Un clin d'œil découvert.
    pub(crate) fn wink(&mut self, id: PlayerId, k: usize) {
        let Some(p) = self.player(id) else { return };
        if k >= SECRETS.len() || p.info.secrets & (1 << k) != 0 {
            return;
        }
        let points = if self.scoring() { if self.first_secrets & (1 << k) == 0 { 60 } else { 40 } } else { 0 };
        self.first_secrets |= 1 << k;
        let Some(p) = self.player_mut(id) else { return };
        p.info.secrets |= 1 << k;
        p.info.score += points;
        self.tell(To::All, Event::Secret { player: id, k: k as u8, points });
    }

    pub(crate) fn reward(&mut self, id: PlayerId, points: u32, why: &str) {
        if !self.scoring() || points == 0 {
            return;
        }
        if let Some(p) = self.player_mut(id) {
            p.info.score += points;
            self.tell(To::All, Event::Points { player: id, points, why: why.into() });
        }
    }

    // -------------------------------------------------------------- temps

    /// La première journée d'une série, ou la suivante si l'on sort d'une remise des prix.
    pub fn start(&mut self, minutes: u8) {
        if self.day == 0 {
            for p in &mut self.players {
                p.info.crowns = 0;
                // Ce que l'on a acheté reste à soi, mais seulement d'une journée à l'autre.
                p.own = None;
            }
        }
        self.minutes = minutes;
        self.dawn();
    }

    /// Une nouvelle journée : tout est remis en place, sauf les couronnes et les chapeaux achetés.
    fn dawn(&mut self) {
        self.day = self.day.saturating_add(1);
        self.stage = Stage::Day { minutes: self.minutes };
        self.stage_since = self.now;
        self.phase = MORNING;
        self.drop_flash();
        self.next_vote = 0.0;
        self.pilots.clear();
        (self.firsts, self.first_secrets, self.ufo_done) = (0, 0, false);
        (self.race_best, self.lap_best, self.best_fish) = (None, None, None);
        self.later.clear();
        self.fix = Fixtures::default();
        self.clear_eggs();
        self.shots.clear();
        for p in std::mem::take(&mut self.props) {
            self.scene.world.remove_body(p.body);
        }
        self.next_prop = PROPS;
        self.scatter();
        self.settle_folk();
        self.draw_address();
        self.stock_waters();
        self.house = House::default();
        self.stock_window();
        self.set_gate(false);
        self.bury_chests();
        (self.speech_broken, self.gate_by, self.dialer, self.gnome_steps) = (false, None, None, 0);
        (self.boulder, self.ufo, self.simon) = (None, None, None);
        let ids: Vec<_> = self.players.iter().map(|p| p.info.id).collect();
        for id in ids {
            // Une coupure au lever du jour n'efface pas les couronnes : la place est gardée un moment.
            if self.player(id).is_some_and(|p| !p.info.online && self.now - p.left > AWAY) {
                self.forget(id);
                continue;
            }
            let Some(p) = self.player_mut(id) else { continue };
            // Un lot chipé la veille revient avec le jour ; mis de côté pour un chapeau acheté, il attend dans la malle.
            p.lot = p.lot.or(p.info.looks.hat.filter(|_| p.own.is_none()));
            p.info = PlayerInfo {
                score: 0,
                pranks: 0,
                secrets: 0,
                buttons: 0,
                purse: 0,
                bag: vec![],
                hold: None,
                ride: None,
                carry: None,
                by: None,
                seat: None,
                snow: 0,
                fx: None,
                hat: p.lot.or(p.own),
                rod: false,
                line: None,
                bait: None,
                fish: 0,
                worms: 0,
                tan: 0,
                lap: None,
                ..p.info.clone()
            };
            (p.over, p.riddled, p.sun, p.resting) = (None, [0.0; 2], 0.0, 0.0);
            (p.question, p.cast, p.race, p.flung, p.jumped_from) = (None, None, None, None, None);
            (p.course, p.lap_best) = (Course::default(), None);
            (p.tomatoes, p.stalls, p.hens, p.sphinx, p.stun, p.flash) = (0, 0, 0, 0, 0.0, 0);
            (p.grace, p.hoard, p.gang, p.carps, p.toys, p.gift) = (0.0, false, 0, 0, 0, false);
            (p.trick, p.rummage) = (0.0, 0.0);
            p.knocks.clear();
            p.tally = Tally::default();
            let a = id as f32 / 8.0 * TAU + 0.6;
            let at = self.on_ground(a.sin() * 7.5, a.cos() * 7.5);
            self.teleport(id, at, a + PI);
            // Une question restée ouverte n'attend plus de réponse.
            self.tell(To::One(id), Event::Unask);
        }
        self.tell(
            To::All,
            Event::Notice(match self.day {
                1 => "Une journée. Un carnet. Pas de témoins. Envie d'un défi ? Au feu de camp, ou chez Basile.".into(),
                n => format!("Journée {n}. On efface tout, et on recommence. En pire."),
            }),
        );
    }

    pub(crate) fn skip(&mut self) {
        match self.stage {
            Stage::Lobby => {}
            Stage::Day { .. } => self.crown(),
            Stage::Ceremony(_) => self.dawn(),
        }
    }

    /// La série s'arrête : la prochaine journée sera la première.
    pub(crate) fn back_to_lobby(&mut self) {
        self.day = 0;
        self.rest();
    }

    /// Tout le monde se retrouve sur l'île, et rien ne commence sans qu'on le demande.
    fn rest(&mut self) {
        self.close_house();
        self.clear_eggs();
        self.stage = Stage::Lobby;
        self.phase = 0.25;
        self.stage_since = self.now;
        self.drop_flash();
        // Rien ne repoussera sans le temps qui passe : tout est là, comme au matin.
        self.later.retain(|l| !matches!(l.1, Later::Regrow(_) | Later::BuryChest));
        self.fix.eaten.clear();
        self.bury_chests();
        let gone: Vec<_> = self.players.iter().filter(|p| !p.info.online && self.day == 0).map(|p| p.info.id).collect();
        for id in gone {
            self.forget(id);
        }
    }

    pub fn step(&mut self) {
        self.tick += 1;
        // Recalculé plutôt qu'additionné : des journées entières à la suite finiraient par dériver.
        self.now = self.tick as f32 * STEP;
        match self.stage {
            Stage::Lobby => {}
            Stage::Day { minutes: 0 } => {
                self.phase += STEP / (24.0 * 60.0);
                if self.phase >= 1.0 {
                    // Un jour de plus, avec sa sieste, son discours et son mouton qui s'envole.
                    self.phase -= 1.0;
                    (self.ufo_done, self.speech_broken) = (false, false);
                    let (at, yaw, _) = self.post(Who::Firmin, 0.0);
                    let firmin = &mut self.folk[Who::Firmin as usize];
                    (firmin.walker, firmin.asleep) = (Walker::new(at, yaw), true);
                }
            }
            Stage::Day { minutes } => {
                self.phase += STEP * (EVENING - MORNING) / (minutes as f32 * 60.0);
                if self.phase >= EVENING {
                    self.crown();
                }
            }
            Stage::Ceremony(_) => {
                self.phase = (self.phase + STEP * 0.004).min(0.8);
                if self.now - self.stage_since > CEREMONY {
                    self.rest();
                }
            }
        }
        self.live();
        self.mow();
        self.mind_track();
        self.mind_folk();
        self.mind_props();
        self.mind_radio();
        self.mind_casino();
        self.scene.world.integration_parameters.dt = STEP;
        self.scene.world.step();
        self.after_physics();
        self.fly();
        self.wonder();
        self.run_flash();
        self.run_later();
    }

    /// Ce que chaque joueur subit ou accomplit sans rien demander.
    fn live(&mut self) {
        let now = self.now;
        let ids = self.online();
        for id in ids {
            // Menu ouvert, ou liaison coupée : il est arrêté, et n'écrase plus personne.
            if let Some(p) = self.player_mut(id).filter(|p| now - p.heard > SILENCE) {
                (p.vel, p.pace) = (Vec3::ZERO, 0.0);
            }
            // Porté : on suit les mains de celui qui porte.
            let by = self.player(id).and_then(|p| p.info.by);
            if let Some(q) = by.and_then(|b| self.player(b)) {
                let at = q.at + Vec3::Y * 1.45;
                let since = self.player(id).map_or(now, |p| p.carried_since);
                if now - since > 9.0 || q.info.carry != Some(id) || !q.info.online {
                    self.release(id);
                } else if let Some(p) = self.player_mut(id) {
                    p.at = at;
                }
            }
            // En cabine : on va où elle va, même le menu ouvert.
            if let Some(Seat::Cabin(k, place)) = self.player(id).and_then(|p| p.info.seat) {
                let cabin = self.island.lift.cabin(k, now);
                if let Some(p) = self.player_mut(id) {
                    (p.at, p.yaw) = cabin.place(place);
                    p.vel = cabin.vel;
                }
            }
            let (water, snow, ground) = {
                let Some(p) = self.player(id) else { continue };
                let deep = p.at.y < DEEP;
                (
                    if deep { None } else { self.island.water(p.at.x, p.at.z).filter(|w| p.at.y < w - 0.5) },
                    !deep && self.island.snow_at(p.at.x, p.at.z) > 0.35,
                    self.island.ground(p.at.x, p.at.z),
                )
            };
            let tick = self.tick;
            let ride = self.player(id).and_then(|p| p.info.ride).and_then(|b| self.prop(b));
            let sheep = ride.is_some_and(|p| p.item == Item::Sheep);
            self.pillion(id);
            // Un parapluie porte aussi bien, mais il ne caquette pas.
            let hen = self.player(id).and_then(|p| self.prop(p.info.hold?)).is_some_and(|p| p.item.alive());
            let Some(p) = self.player_mut(id) else { continue };
            let body = p.body;
            let mut done = vec![];
            if snow && p.info.snow < 5 && !p.airborne() && p.info.seat.is_none() {
                // On fait provision en marchant ; sur place, une boule à la fois.
                if p.pace > 0.05 {
                    p.info.snow = 5;
                } else if tick % 20 == 0 {
                    p.info.snow += 1;
                }
            }
            if p.info.fx.is_some() && now > p.fx_until {
                p.info.fx = None;
            }
            // Les chutes, les vols et les plongeons.
            if p.stance == Stance::Glide {
                p.glide += STEP;
                if p.glide > 3.0 && hen {
                    done.push(Prank::HenGlide);
                }
            }
            if p.airborne() {
                p.top = p.top.max(p.at.y);
            } else {
                if water.is_some() && p.top - p.at.y > 13.0 {
                    done.push(Prank::LighthouseDive);
                }
                // L'annonce du saut arrive un peu avant la première position en l'air.
                if p.jumped_from.is_some_and(|(_, when)| now - when > 0.4)
                    && let Some((from, _)) = p.jumped_from.take()
                    && flat(from).distance(flat(p.at)) > 6.0
                {
                    done.push(Prank::SwingJump);
                }
                p.top = p.at.y;
                p.glide = 0.0;
            }
            if sheep && now - p.ride_since > 5.0 {
                done.push(Prank::RideSheep);
            }
            if water.is_some() && now - p.sledded < 6.0 {
                p.sledded = -99.0;
                done.push(Prank::SledPlunge);
            }
            let mut credit = None;
            if let Some((who, when, thrown)) = p.flung {
                if water.is_some() {
                    credit = Some((who, thrown));
                }
                if water.is_some() || now - when > 5.0 {
                    p.flung = None;
                }
            }
            p.ninja = if p.stance == Stance::Ninja { p.ninja + STEP } else { 0.0 };
            let ninja = p.ninja > 1.5;
            let sunk = p.at.y < ground - 4.0 && p.at.y > DEEP + 5.0;
            let at = p.at;
            for prank in done {
                self.crime(id, prank, at);
            }
            if ninja {
                self.wink(id, secret::ARMS_BACK);
            }
            if let Some((who, _)) = credit {
                self.crime(who, Prank::PushFriend, at);
            }
            if sunk {
                let up = self.on_ground(at.x, at.z);
                self.teleport(id, up, 0.0);
            }
            if let Some(b) = self.scene.world.bodies.get_mut(body) {
                phys::carry(b, at + Vec3::Y * TALL / 2.0);
            }
            self.laze(id);
        }
    }

    pub(crate) fn soon(&mut self, seconds: f32, what: Later) {
        self.later.push((self.now + seconds, what));
    }

    fn run_later(&mut self) {
        let now = self.now;
        let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut self.later).into_iter().partition(|l| l.0 <= now);
        self.later = wait;
        for (_, what) in due {
            self.happen(what);
        }
    }

    // ---------------------------------------------------- ce que l'on envoie

    pub fn drain(&mut self) -> Vec<(To, Event)> {
        std::mem::take(&mut self.out)
    }

    pub fn state(&self) -> State {
        State {
            stage: self.stage.clone(),
            players: self.players.iter().map(|p| p.info.clone()).collect(),
            folk: self.folk.iter().map(|f| f.info()).collect(),
            props: self.props.iter().filter(|p| p.there()).map(|p| PropInfo { id: p.id, item: p.item, fish: p.fish, hat: p.hat }).collect(),
            fixtures: self.fix.clone(),
            day: self.day,
            herald: self.herald.map(|(kind, at)| Herald { kind, at: (at / STEP).round() as u32 }),
            flash: self.flash.as_ref().map(|f| self.flash_info(f)),
            race: self.race_best,
            lap: self.lap_best,
            best_fish: self.best_fish,
            records: self.records.iter().map(|r| r.1.clone()).collect(),
        }
    }

    /// L'état, seulement s'il a changé depuis la dernière fois.
    pub fn news(&mut self) -> Option<State> {
        let now = self.state();
        debug_assert!(now.sane());
        if self.sent.as_ref() == Some(&now) {
            return None;
        }
        self.sent = Some(now.clone());
        Some(now)
    }

    /// Les positions, en paquets qui tiennent chacun dans un datagramme.
    pub fn snaps(&self) -> Vec<Snap> {
        let mut poses: Vec<Pose> = vec![];
        for p in self.players.iter().filter(|p| p.info.online) {
            poses.push(Pose::new(p.info.id as BodyId, p.at, Quat::from_rotation_y(p.yaw), p.stance, p.pace));
        }
        for (k, f) in self.folk.iter().enumerate() {
            poses.push(Pose::new(FOLK + k as BodyId, f.walker.at, Quat::from_rotation_y(f.walker.yaw), f.stance(self.now), f.pace()));
        }
        // Les objets qui bougent, puis quelques-uns des autres, à tour de rôle.
        let turn = self.tick as usize / 2;
        let count = self.props.len().max(1);
        for (k, p) in self.props.iter().enumerate().filter(|(_, p)| p.there() && p.holder.is_none()) {
            if p.awake || (k + count - turn % count) % count < 6 {
                let mut pose = Pose::new(p.id, p.at, p.turn, Stance::Stand, p.pace);
                if p.item.cat() {
                    pose.stance = p.brain.cat.mood as u8;
                }
                poses.push(pose);
            }
        }
        poses.chunks(56).map(|c| Snap { tick: self.tick, phase: self.phase, poses: c.to_vec() }).collect()
    }
}
