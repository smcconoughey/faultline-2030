# Faultline 2030

Original 3D browser RTS skirmish prototype. Everything is in `index.html` (three.js loads from a CDN, photos are embedded).

## Run
Open `index.html` in a browser, or serve the folder: `python3 -m http.server` then visit http://localhost:8000

## Layout
- `index.html`: the whole game
- `art/`: portrait photos at 240x180 (also embedded in the page)
- `CREDITS.md`: photo sources

## Git
```
git init && git add . && git commit -m "Faultline 2030 prototype"
git remote add origin git@github.com:smcconoughey/faultline-2030.git && git push -u origin main
```
