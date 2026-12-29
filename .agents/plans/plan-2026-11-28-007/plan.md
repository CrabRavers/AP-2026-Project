# Piano 2026-11-25-002 — Mappa egui fluida con raggio 200-500

## Diagnosi
Celle N = 3R(R+1)+1: R=20 -> 1.261, R=80 -> 19.441, R=200 -> 120.601, R=500 -> 751.501.
Costo per frame attuale = O(N): un `allocate_rect` (widget + id + interazione) e un point-in-polygon
per cella, piu' un poligono dipinto per cella, anche fuori schermo.

## Soluzione proposta (costo per frame O(celle visibili), indipendente da R)
1. Un solo widget (`allocate_rect` sull'intera mappa) e hit-test O(1): da pixel ad assiale con arrotondamento cubico.
2. Culling: iterare solo le celle dentro il rettangolo visibile della Scene.
3. Mesh unica per le celle visibili (niente poligoni singoli).
4. Level of detail: sotto una soglia di pixel/cella niente griglia; solo sfondo + celle speciali (terra, rock, navi).
5. Zoom minimo calcolato dal raggio; "fit" calcolato dal raggio, non da `ui.min_rect()`.

## Consegna
- Nuovo file `map_view.rs` (modulo autonomo, non modifica il codice dell'utente) con doc comment, test e
  verifica con `cargo fmt`, `cargo clippy -- -W clippy::pedantic`, `cargo test` in un crate di prova.
- Nessun repository dell'utente disponibile: nessun commit.
