#!/usr/bin/env python3
"""Offline CSV plot, requires Python tkinter (Fedora: python3-tkinter)."""
import csv, sys, tkinter as tk
rows=[]
with open(sys.argv[1]) as f:
    for r in csv.reader(line for line in f if line.strip() and not line.startswith('#')):
        t,i,x,y,z,c=map(float,r); rows.append((t,int(i),x,y,z,c))
root=tk.Tk();root.title('Surface tracking replay — metres')
canvas=tk.Canvas(root,width=900,height=500,bg='#18202a');canvas.pack()
label=tk.Label(root);label.pack()
def draw(index):
    index=int(index); t=rows[index][0];canvas.delete('all')
    for r in range(6):
        for c in range(14):canvas.create_rectangle(40+c*50,420-r*50,90+c*50,470-r*50,outline='#526274')
    for _,i,x,y,z,conf in (r for r in rows if r[0]==t):
        px=40+x/.019*50;py=470-y/.019*50
        canvas.create_oval(px-7,py-7,px+7,py+7,fill='cyan' if z>.003 else 'orange');canvas.create_text(px,py-16,text=str(i),fill='white')
    label.config(text=f't={t:.3f}s — cyan hover / orange near surface; no inferred intent shown')
if rows:
    tk.Scale(root,from_=0,to=len(rows)-1,orient='horizontal',length=850,command=draw).pack();draw(0)
root.mainloop()
