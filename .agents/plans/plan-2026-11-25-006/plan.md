# Piano 2026-11-25-001 — Tracker WG/contractors per il Cartographer

## Obiettivo
Task di analisi (nessun codice in questo turno): costruire un tracker di (a) cosa il WG deve ancora
decidere/consegnare, (b) il lavoro dei contractors, (c) difetti dei documenti che toccano il
Cartographer, e (d) un gap-analysis tra i mockup Figma e quello che il protocollo permette di mostrare.

## Passi
1. Leggere protocol.pdf, main.pdf, org.pdf; confrontare Protocol vs Main (Main e' autorevole).
2. Estrarre le voci aperte (Protocol §13, Main §9, Org §3, §6) e assegnare uno stato.
3. Elencare i lavori dei contractors (geometria/LOS, tipi condivisi, conformance suite) e i buchi di proprieta'.
4. Cercare difetti (derive, tipi, contraddizioni, conteggi) rilevanti per il Cartographer.
5. Confrontare i due mockup con SpectatorView/CartographerToAdmiralty.
6. Scrivere wg-tracker.md e result.md.

## Vincoli
- Nessuna modifica a codice di altri autori git; nessun repository presente in questo ambiente,
  quindi nessun commit/cargo fmt in questo turno.
- Prossimo task (egui): aspettare codice/repo dell'utente, leggerlo senza modificare codice altrui.
