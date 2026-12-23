"""Prépare les sons enregistrés du jeu : coupe, filtre, mélange et met tout au même niveau.

    python tools/sounds/make.py <dossier des sources> [jeton,gain…]   # seulement ceux-là

Il faut numpy et ffmpeg. Les sources ne sont pas dans le dépôt :
  <sources>/impact   le contenu de « Impact Sounds » de Kenney (https://kenney.nl/assets/impact-sounds), CC0
  <sources>/foley    le contenu de « Foley Sounds » de Kenney, CC0
  <sources>/rpg      le contenu de « RPG Audio » de Kenney (https://kenney.nl/assets/rpg-audio), CC0
  <sources>/casino   le contenu de « Casino Audio » de Kenney (https://kenney.nl/assets/casino-audio), CC0
  <sources>/waves.ogg  https://commons.wikimedia.org/wiki/File:Waves.ogg, domaine public
  <sources>/chat     de vrais chats, sur https://commons.wikimedia.org/wiki/File:…
    siamois.wav   Meow of a Siamese cat - freemaster2.wav, CC0
    chatte.ogg    Maullido de gata hembra.ogg, de George Miquilena, CC0
    niaou.flac    2015-11-24.νιαούρισμα.Νιάου.noise reduced.flac, de Tsester, CC0
    prie.oga      Meow of a pleading cat.oga, de Heismark, domaine public
    sortir.ogg    GettingOutImpatient.ogg, de Heismark, domaine public
    roucoule.ogg  Gurren einer Katze.ogg, de Mattes, domaine public
    feule.wav     Cat hissing - Zabuhailo.wav, CC0
    ronron.ogg    Whiskers' purr edit.ogg, d'Adam Cuerden et X!, domaine public
"""

import subprocess
import sys
from pathlib import Path

import numpy as np

RATE = 44100
SRC = Path(sys.argv[1])
ONLY = tuple(sys.argv[2].split(",")) if len(sys.argv) > 2 else ("",)
OUT = Path(__file__).resolve().parents[2] / "crates" / "client" / "sounds"


def load(path, extra="", channels=1):
    chain = f"aresample={RATE}" + (f",{extra}" if extra else "")
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", str(path), "-af", chain, "-ac", str(channels), "-ar", str(RATE), "-f", "f32le", "-"],
        check=True, capture_output=True).stdout
    return np.frombuffer(raw, np.float32).reshape(-1, channels).astype(np.float64)


def save(name, x, quality):
    if not name.startswith(ONLY):
        return
    OUT.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", str(x.shape[1]), "-i", "-",
         "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact", "-c:a", "libvorbis", "-q:a", str(quality), str(OUT / name)],
        input=x.astype(np.float32).tobytes(), check=True)


def loudest(x, window=0.08):
    """La plus forte puissance sur un court instant : ce que l'oreille retient d'un choc."""
    n = max(1, int(window * RATE))
    total = np.cumsum(np.concatenate([np.zeros(n), (x ** 2).mean(axis=1)]))
    return float(np.sqrt((total[n:] - total[:-n]).max() / n))


def mix(layers, seconds, level, tone):
    """`layers` : (fichier, force, vitesse, retard, début). `tone` : filtres ffmpeg appliqués à chaque couche."""
    n = int(seconds * RATE)
    out = np.zeros((n, 1))
    for path, force, speed, delay, start in layers:
        x = load(path, f"asetrate={int(RATE * speed)},aresample={RATE},{tone}")
        if start is None:
            # Commence au premier vrai bruit.
            loud = np.abs(x[:, 0]) > 0.04 * np.abs(x).max()
            x = x[max(0, int(loud.argmax()) - int(0.002 * RATE)):]
        else:
            x = x[int(start * RATE):]
        x = x / max(1e-6, loudest(x)) * force
        at = int(delay * RATE)
        x = x[: n - at].copy()
        # Une source coupée net claquerait.
        end = min(len(x), int(0.008 * RATE))
        x[-end:] *= np.linspace(1, 0, end)[:, None]
        out[at:at + len(x)] += x
    ramp = np.ones(n)
    rise, fall = int(0.003 * RATE), int(seconds * 0.45 * RATE)
    ramp[:rise] = np.linspace(0, 1, rise)
    ramp[-fall:] = np.cos(np.linspace(0, np.pi / 2, fall)) ** 2
    out *= ramp[:, None]
    out *= level / loudest(out)
    return np.tanh(out / 0.9) * 0.9


def sea():
    """Cinquante secondes de vagues, dont la fin se fond dans le début."""
    first, long, cross = 46.0, 52.0, 5.0
    x = load(SRC / "waves.ogg", "highpass=f=110,highpass=f=110,lowpass=f=9500", 2)
    x = x[int(first * RATE): int((first + long + cross) * RATE)]
    # La grosse vague ne couvre pas les autres.
    step = RATE // 4
    blocks = np.sqrt((x[: len(x) // step * step] ** 2).mean(axis=1).reshape(-1, step).mean(axis=1))
    bell = np.hanning(9) / np.hanning(9).sum()
    slow = np.convolve(np.pad(blocks, 4, mode="edge"), bell, mode="valid")
    slow = np.interp(np.arange(len(x)), (np.arange(len(slow)) + 0.5) * step, slow)
    x = x * ((np.median(slow) / slow) ** 0.45)[:, None]
    n, k = int(long * RATE), int(cross * RATE)
    f = np.linspace(0, np.pi / 2, k)[:, None]
    loop = x[k: n + k].copy()
    loop[-k:] = loop[-k:] * np.cos(f) + x[:k] * np.sin(f)
    loop *= 0.1 / np.sqrt((loop ** 2).mean())
    return np.tanh(loop / 0.8) * 0.8


def house(rpg, impact, casino):
    """Le casino et la besace : des jetons, des dés, du cuir et de la ferraille."""
    clean = "highpass=f=140,lowpass=f=9000"
    for k in range(4):
        n = k + 1
        save(f"jeton{n}.ogg", mix(
            [(casino / f"chips-collide-{n}.ogg", 1, 0.96, 0, None), (casino / f"chip-lay-{k % 3 + 1}.ogg", 0.7, 0.9, 0.05, None)], 0.28, 0.08, clean), 4)
        # La bille contre une cloison : un dé, court et clair.
        save(f"bille{n}.ogg", mix([(casino / f"die-throw-{n}.ogg", 1, 1.35, 0, None)], 0.11, 0.07, "highpass=f=500,lowpass=f=9000"), 4)
    for k in range(3):
        n = k + 1
        fall = [(casino / f"chips-handle-{(k + j) % 3 + 1}.ogg", 0.8, 1.0 + 0.05 * j, 0.17 * j, None) for j in range(4)]
        save(f"gain{n}.ogg", mix(
            [(rpg / "handleCoins.ogg", 1, 1.0 + 0.06 * k, 0, None), (rpg / "handleCoins2.ogg", 0.8, 1.1, 0.3, None), *fall], 0.95, 0.09, clean), 4)
        save(f"rouleau{n}.ogg", mix(
            [(rpg / "metalLatch.ogg", 1, 1.1 + 0.08 * k, 0, None), (impact / f"footstep_wood_{k:03}.ogg", 0.8, 0.8, 0, None)], 0.2, 0.09, "highpass=f=90,lowpass=f=6500"), 4)
    for k in range(2):
        n = k + 1
        save(f"levier{n}.ogg", mix(
            [(rpg / "metalClick.ogg", 1, 0.85, 0, None), (rpg / f"beltHandle{n}.ogg", 0.7, 0.8, 0.08, None), (rpg / "metalLatch.ogg", 1, 0.8, 0.24, None)], 0.55, 0.09, "highpass=f=90,lowpass=f=6500"), 4)
        save(f"sac{n}.ogg", mix(
            [(rpg / f"handleSmallLeather{['', '2'][k]}.ogg", 1, 1, 0, None), (rpg / f"clothBelt{['', '2'][k]}.ogg", 0.6, 1.2, 0.04, None)], 0.42, 0.07, "highpass=f=120,lowpass=f=6000"), 4)


def voice(name, start, end, level, tone, speed=1.0):
    """Un cri, du début à la fin : il s'éteint tout seul, on n'adoucit que les coupures."""
    x = load(SRC / "chat" / name, f"{tone},asetrate={int(RATE * speed)},aresample={RATE}")
    x = x[int(start / speed * RATE): int(end / speed * RATE)].copy()
    rise, fall = int(0.012 * RATE), int(0.09 * RATE)
    x[:rise] *= np.linspace(0, 1, rise)[:, None]
    x[-fall:] *= (np.cos(np.linspace(0, np.pi / 2, fall)) ** 2)[:, None]
    x *= level / loudest(x)
    return np.tanh(x / 0.9) * 0.9


def purr():
    """Un ronron de cinq secondes, inspirations et expirations ramenées au même niveau, qui tourne sans couture."""
    first, long, cross = 3.75, 5.0, 0.5
    # Les petits haut-parleurs n'ont pas de graves : on remonte le ventre du son.
    x = load(SRC / "chat" / "ronron.ogg", "highpass=f=80,highpass=f=80,equalizer=f=420:t=q:w=0.7:g=6,lowpass=f=2400,lowpass=f=2400")
    x = x[int(first * RATE): int((first + long + cross) * RATE)]
    step = RATE // 10
    blocks = np.sqrt((x[: len(x) // step * step] ** 2).mean(axis=1).reshape(-1, step).mean(axis=1)) + 1e-5
    slow = np.convolve(np.pad(blocks, 2, mode="edge"), np.ones(5) / 5, mode="valid")
    slow = np.interp(np.arange(len(x)), (np.arange(len(slow)) + 0.5) * step, slow)
    x = x * ((np.median(slow) / slow) ** 0.7)[:, None]
    n, k = int(long * RATE), int(cross * RATE)
    f = np.linspace(0, np.pi / 2, k)[:, None]
    loop = x[k: n + k].copy()
    loop[-k:] = loop[-k:] * np.cos(f) + x[:k] * np.sin(f)
    loop *= 0.12 / np.sqrt((loop ** 2).mean())
    return np.tanh(loop / 0.8) * 0.8


def cats():
    """Six miaous, deux roucoulades, un feulement, un bâillement et le ronron."""
    wide = "highpass=f=380,highpass=f=380,lowpass=f=9000"
    phone = "highpass=f=420,lowpass=f=3400"
    for n, (name, start, end, tone) in enumerate([
            ("siamois.wav", 0.12, 1.12, wide), ("chatte.ogg", 0.0, 0.96, wide), ("niaou.flac", 0.17, 0.93, wide),
            ("prie.oga", 3.55, 4.75, phone), ("sortir.ogg", 4.62, 5.52, phone), ("prie.oga", 6.6, 7.55, phone)], 1):
        save(f"miaou{n}.ogg", voice(name, start, end, 0.13, tone), 4)
    for n, (start, end) in enumerate([(19.5, 20.0), (22.38, 23.05)], 1):
        save(f"roucoule{n}.ogg", voice("roucoule.ogg", start, end, 0.1, "highpass=f=250,lowpass=f=5000"), 4)
    save("feule.ogg", voice("feule.wav", 1.28, 2.1, 0.1, "highpass=f=700,highpass=f=700,lowpass=f=12000"), 4)
    # Un bâillement n'est qu'un miaou qui n'en finit pas.
    save("baille.ogg", voice("prie.oga", 0.2, 1.4, 0.06, phone, 0.7), 4)
    save("ronron.ogg", purr(), 4)


def main():
    impact, foley, rpg = SRC / "impact", SRC / "foley", SRC / "rpg"
    foot = lambda what, k: impact / f"footstep_{what}_{k:03}.ogg"
    soft = lambda k: impact / f"impactSoft_medium_{k:03}.ogg"
    for k in range(5):
        n = k + 1
        save(f"herbe{n}.ogg", mix([(foot("grass", k), 1, 1, 0, None)], 0.3, 0.05, "highpass=f=130,lowpass=f=5200"), 4)
        save(f"pierre{n}.ogg", mix([(foot("concrete", k), 1, 0.94, 0, None)], 0.16, 0.055, "highpass=f=90,lowpass=f=4600"), 4)
        save(f"bois{n}.ogg", mix([(foot("wood", k), 1, 1, 0, None)], 0.24, 0.065, "highpass=f=70,lowpass=f=4200"), 4)
        save(f"neige{n}.ogg", mix([(foot("snow", k), 1, 0.95, 0, None)], 0.32, 0.055, "highpass=f=160,lowpass=f=6000"), 4)
        save(f"sable{n}.ogg", mix(
            [(foot("carpet", k), 1, 0.9, 0, None), (foot("grass", (k + 2) % 5), 0.5, 0.8, 0.01, None)], 0.24, 0.045,
            "highpass=f=110,lowpass=f=2800"), 4)
    for k in range(4):
        n = k + 1
        save(f"eau{n}.ogg", mix(
            [(foley / "Water" / f"sinkWater{n}.ogg", 1, 0.92, 0, 0.12 + 0.1 * k), (foot("grass", k), 0.35, 0.7, 0, None)], 0.34, 0.06,
            "highpass=f=180,lowpass=f=5000"), 4)
        save(f"chute{n}.ogg", mix(
            [(soft(k), 1, 0.72, 0, None), (foot("carpet", k), 0.5, 0.8, 0.012, None)], 0.26, 0.11, "lowpass=f=2400"), 4)
        save(f"creuse{n}.ogg", mix(
            [(soft(k), 0.7, 0.8, 0, None), (foot("snow", k), 1, 0.6, 0.02, None), (foot("grass", k), 0.8, 0.62, 0.2, None)], 0.62, 0.1,
            "highpass=f=70,lowpass=f=4200"), 4)
        save(f"tape{n}.ogg", mix(
            [(soft(k), 1, 1.05, 0, None), (foot("grass", k), 0.6, 0.85, 0.02, None)], 0.24, 0.07, "highpass=f=90,lowpass=f=2600"), 4)
    for k in range(3):
        n = k + 1
        save(f"saut{n}.ogg", mix(
            [(rpg / f"cloth{k + 2}.ogg", 1, 1.1, 0, None), (soft(k), 0.6, 1.1, 0, None)], 0.22, 0.045, "highpass=f=100,lowpass=f=3600"), 4)
        save(f"tinte{n}.ogg", mix([(impact / f"impactMining_{k:03}.ogg", 1, 1, 0, None)], 0.5, 0.1, "highpass=f=200,lowpass=f=7000"), 4)
    # Dring dring : une grosse cloche, rapetissée jusqu'à tenir sur un guidon, et le marteau qui roule deux fois.
    heavy = lambda k: impact / f"impactBell_heavy_{k:03}.ogg"
    for n, (k, speed) in enumerate([(1, 8.2), (0, 5.4)], 1):
        hits = [0.0, 0.045, 0.09, 0.135, 0.18, 0.36, 0.405, 0.45, 0.495, 0.54]
        save(f"sonnette{n}.ogg", mix(
            [(heavy(k), 1 if at in (0.18, 0.54) else 0.7, speed * (1 + 0.004 * (j % 2)), at, None) for j, at in enumerate(hits)], 0.92, 0.075,
            "highpass=f=900,lowpass=f=9500"), 5)
    for k in range(2):
        n = k + 1
        save(f"gamelle{n}.ogg", mix(
            [(impact / f"impactPlank_medium_{k:03}.ogg", 1, 0.8, 0, None), (impact / f"impactMetal_medium_{k:03}.ogg", 0.8, 0.9, 0.01, None),
             (impact / f"impactTin_medium_{k:03}.ogg", 0.6, 1, 0.12, None), (impact / f"impactMetal_light_{k:03}.ogg", 0.4, 1.1, 0.27, None),
             (impact / f"impactMetal_light_{k + 2:03}.ogg", 0.25, 1.2, 0.4, None)], 0.8, 0.14, "highpass=f=80,lowpass=f=6500"), 4)
        save(f"cliquet{n}.ogg", mix([(rpg / "metalClick.ogg", 1, 1.5 + 0.2 * k, 0, None)], 0.06, 0.08, "highpass=f=700,lowpass=f=8000"), 4)
    house(rpg, impact, SRC / "casino")
    if "mer".startswith(ONLY):
        save("mer.ogg", sea(), 3)
    cats()
    for f in sorted(OUT.glob("*.ogg")):
        print(f.name, f.stat().st_size)


main()
