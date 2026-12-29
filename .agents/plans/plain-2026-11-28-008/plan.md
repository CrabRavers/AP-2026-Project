# Piano 2026-11-25-003 — Ottimizzare la mappa senza coordinate assiali

1. Individuare dove si perde tempo nel codice dell'utente (allocate_rect per cella, point_in_hex ogni frame, pittura fuori schermo, build debug).
2. Proporre il minimo cambiamento che mantiene le sue coordinate: culling per riga (solo celle nel rect visibile) e hit-test solo al click.
3. Verificare con un test std-only che il calcolo dell'intervallo visibile per riga coincide con la forza bruta.
4. Indicare come misurare (Instant attorno al blocco, esperimenti on/off).
