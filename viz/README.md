# OMEN Life Viz

Activate your Python env before running the visualizer:

`source ../OMEN-SML-TEST/vizvenv/bin/activate`

Generate a snapshot HTML file:

`python viz/tools/omen_viz.py --output viz/omen_viz.html`

Run the live dashboard while OMEN is active:

`python viz/tools/omen_viz.py --serve --host 127.0.0.1 --port 8765`

Open `http://127.0.0.1:8765` in a browser. The dashboard reads the code graph from the backend configured in `omen.yaml`, then probes both Postgres and the local SQLite session store for live OMEN activity and follows whichever session stream is freshest.

Controls:

- `H` toggles the HUD panels
- `F` fits the full graph into view
- `Esc` clears the current locked node focus
- `Ctrl` + drag pans the view
- `W` / `A` / `S` / `D` pan the view
- hovering near a pulse lane snaps the lane probe to it
- clicking a highlighted pulse lane locks it in place for reading
- each HUD panel has its own minimize button
