# Tools

Headless test scripts and the photo search script. Run from this folder after `npm install`. They expect Chrome at `/usr/bin/google-chrome` (edit `executablePath` for your machine).

- `node run.mjs coalition meridian 900`: bot-versus-bot match, prints state every 30 game seconds, saves screenshots
- `node ui.mjs`: simulated mouse test (select, build, train, power)
- `node shot.mjs`: screenshot of the command bar
- `python3 fetch_photos.py`: searches Wikimedia Commons for public-domain photos (rate-limited, slow)
