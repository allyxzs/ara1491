#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = (125, 211, 252); AMBER = (251, 191, 36); WHITE = (224, 242, 254)
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
# (day_of_year, ring_radius, colour) mirroring the 2027 demo wheel
EVENTS = [(3,145,ACCENT),(7,95,WHITE),(22,95,WHITE),(37,95,WHITE),(52,95,WHITE),
(66,95,WHITE),(79,170,AMBER),(81,95,WHITE),(96,95,WHITE),(111,95,WHITE),
(125,95,WHITE),(126,145,ACCENT),(140,95,WHITE),(155,95,WHITE),(170,95,WHITE),
(172,170,AMBER),(184,95,WHITE),(199,95,WHITE),(211,145,ACCENT),(214,95,WHITE),
(224,145,ACCENT),(229,95,WHITE),(243,95,WHITE),(258,95,WHITE),(265,170,AMBER),
(273,95,WHITE),(288,95,WHITE),(303,95,WHITE),(317,95,WHITE),(332,95,WHITE),
(347,95,WHITE),(348,145,ACCENT),(355,170,AMBER),(362,95,WHITE)]
MONTHS = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split()
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (3, 11, 20)); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(3 + int(5*y/H), 11 + int(16*y/H), 20 + int(28*y/H)))
    d.ellipse([760, -260, 1340, 320], fill=ACCENT + (48,))
    d.ellipse([-220, 460, 300, 980], fill=(56, 189, 248, 36))
    d.rounded_rectangle([48, 36, 580, 92], 28, fill=(255,255,255,18), outline=(125,211,252,90))
    d.text((72, 50), "ARA 1491 · Sky Calendar", font=font(26, True), fill=(235, 248, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x+60, 92], 28, fill=ACCENT if i == 0 else (255,255,255,20))
        d.text((x+16, 52), lab, font=font(20, True), fill=(8,47,73) if i == 0 else (220,240,250))
    d.text((52, 118), "Calendar sky wheel · 2027", font=font(30, True), fill=(240, 250, 255))
    # hero: the sky wheel
    d.rounded_rectangle([48, 180, 700, 690], 32, fill=(255,255,255,14), outline=(125,211,252,80), width=2)
    cx, cy = 374, 435
    for r in (95, 145, 190):
        d.ellipse([cx-r, cy-r, cx+r, cy+r], outline=(125,211,252,70), width=2)
    for m in range(12):
        a = m/12*2*math.pi - math.pi/2
        d.line([(cx, cy), (cx+190*math.cos(a), cy+190*math.sin(a))], fill=(125,211,252,45), width=2)
        la = a + math.pi/12
        d.text((cx+212*math.cos(la)-16, cy+212*math.sin(la)-10), MONTHS[m], font=font(17, True), fill=(186,230,253))
    hi = int(t * (len(EVENTS) - 1))
    for i, (doy, r, col) in enumerate(EVENTS):
        a = doy/365*2*math.pi - math.pi/2
        x, y = cx + r*math.cos(a), cy + r*math.sin(a)
        rad = 11 if i == hi else 7
        if i == hi:
            d.ellipse([x-20, y-20, x+20, y+20], outline=col + (160,), width=3)
        d.ellipse([x-rad, y-rad, x+rad, y+rad], fill=col)
    d.text((cx-34, cy-16), "2027", font=font(34, True), fill=(255,255,255))
    cards = [("EVENTS", "34"), ("BEST SCORE", "8.50"), ("REMINDER LEAD", "3 days")]
    for i, (lab, val) in enumerate(cards):
        y = 180 + i * 132
        d.rounded_rectangle([732, y, 1152, y+112], 28, fill=(255,255,255,16), outline=(125,211,252,70))
        d.text((762, y+18), lab, font=font(19, True), fill=ACCENT)
        d.text((762, y+48), val, font=font(38, True), fill=(255,255,255))
    d.rounded_rectangle([732, 576, 1152, 690], 28, fill=(255,255,255,16), outline=(125,211,252,70))
    d.text((762, 594), "GEMINIDS · DEC 14", font=font(19, True), fill=ACCENT)
    d.text((762, 624), "score 7.34", font=font(32, True), fill=(255,255,255))
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
if __name__ == "__main__":
    main()
