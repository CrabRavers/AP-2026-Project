# Risultato — plan-2026-11-25-003

## Modifiche
- Nessun codice scritto nel repo dell'utente; solo suggerimenti nel messaggio.

## Validazione
- `visible_indices` (intervallo di celle visibili per riga, senza coordinate assiali) verificato con un test std-only contro la forza bruta (vari start, counts, view, NaN, view enorme): ok.
- Il frammento di integrazione con `hex()` / `Scene` NON e' compilato (codice dell'utente non disponibile).
- Nessun commit.

## Domande e risposte
- Utente: ottimizzare senza passare alle assiali / capire dove si perde performance.
- Claude: cause probabili (allocate_rect per cella, point_in_hex ogni frame, pittura di tutto, build debug) + culling per riga + hit-test solo al click + modo di misurare.
