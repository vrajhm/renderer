"""Original seamless raster design and numbered UV check; no third-party assets.
Uses only the Python standard library. Re-run from any directory.
"""
from pathlib import Path
import math
import struct
import zlib

OUT = Path(__file__).resolve().parents[1] / 'assets/vase'
W, H = 1536, 1024  # 1.5:1, close to belly circumference / vase height.
DIGITS = ['111101101101111', '010110010010111', '111001111100111',
          '111001111001111', '101101111001001', '111100111001111',
          '111100111101111', '111001010010010', '111101111101111',
          '111101111001111']


def png(path, rows):
    def chunk(tag, data):
        return struct.pack('>I', len(data)) + tag + data + struct.pack('>I', zlib.crc32(tag + data))
    path.write_bytes(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', W,H,8,2,0,0,0))
                     + chunk(b'IDAT', zlib.compress(b''.join(b'\0'+r for r in rows),9)) + chunk(b'IEND',b''))


def pattern():
    rows=[]
    for y in range(H):
        row=bytearray()
        v=y/H
        for x in range(W):
            u=x/W
            color=(242,235,216)
            if v < .035 or v > .965 or .105 < v < .115 or .885 < v < .895:
                color=(19,47,85)
            elif .05 < v < .09 or .91 < v < .95:
                color=(183,134,59) if math.sin(u*math.tau*48+v*90)>0 else (31,69,109)
            elif .15 < v < .85:
                # Staggered cobalt petal medallions, periodic at both image edges.
                band=int((v-.15)/.175)
                cy=.15+(band+.5)*.175
                dx=((u*12 + .5*(band%2)+.5)%1)-.5
                dy=(v-cy)/.175
                angle=math.atan2(dy,dx)
                r=math.hypot(dx,dy)
                edge=.31+.095*math.cos(6*angle)
                if r < edge:
                    color=(23,58,103) if r>.13 else (183,134,59)
                elif r < edge+.025:
                    color=(71,112,147)
            row.extend(color)
        rows.append(row)
    return rows


def grid():
    rows=[]
    for y in range(H):
        row=bytearray()
        for x in range(W):
            col=x//(W//8); band=y//(H//4)
            color=[(231,194,106),(111,180,193),(208,137,132),(162,176,124)][band]
            if x%(W//8)<5 or y%(H//4)<5: color=(20,35,49)
            # Column number and upward arrow in every cell.
            px=(x%(W//8)-52)//14; py=(y%(H//4)-80)//14
            if 0<=px<3 and 0<=py<5 and DIGITS[col+1][py*3+px]=='1': color=(20,35,49)
            ax=x%(W//8)-130; ay=y%(H//4)-85
            if (-5<=ax<=5 and 0<=ay<=65) or (0<=ay<=25 and abs(ax)<=25-ay): color=(20,35,49)
            row.extend(color)
        rows.append(row)
    return rows


if __name__=='__main__':
    OUT.mkdir(parents=True,exist_ok=True)
    png(OUT/'pattern.png',pattern())
    png(OUT/'grid.png',grid())
    print('Created original pattern and UV grid in',OUT)
