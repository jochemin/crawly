-- Quita los índices idi_bnetwork_* que son copia exacta de un idx_bnetwork_* (misma definición).
-- Se crearon fuera de las migraciones, así que se comprueba en la propia BD; si el gemelo no existe
-- o difiere, no se toca (idi_bnetwork_scan_queue no tiene gemelo y se queda).
DO $$
DECLARE r record;
BEGIN
  FOR r IN
    SELECT a.indexname
    FROM pg_indexes a
    JOIN pg_indexes b
      ON b.schemaname = a.schemaname AND b.tablename = a.tablename
     AND b.indexname = 'idx_' || substr(a.indexname, 5)
     AND regexp_replace(b.indexdef, 'INDEX \S+ ON', 'INDEX ON')
       = regexp_replace(a.indexdef, 'INDEX \S+ ON', 'INDEX ON')
    WHERE a.schemaname = 'public' AND a.tablename = 'bnetwork' AND a.indexname LIKE 'idi\_%'
  LOOP
    EXECUTE format('DROP INDEX IF EXISTS public.%I', r.indexname);
  END LOOP;
END $$;
