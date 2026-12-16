-- Punto de referencia (vantage) desde el que Crawly ve las conexiones
-- entrantes: permite distinguir las filas de distintos servidores Crawly
-- que comparten la tabla. El valor por defecto es 'main'.
ALTER TABLE inbound_peers ADD COLUMN IF NOT EXISTS vantage TEXT NOT NULL DEFAULT 'main';

-- La clave primaria pasa a incluir el vantage.
ALTER TABLE inbound_peers DROP CONSTRAINT IF EXISTS inbound_peers_pkey;
ALTER TABLE inbound_peers ADD PRIMARY KEY (day, vantage, ip, soft, start_height);

-- Consultas típicas: agregados por vantage y día.
CREATE INDEX IF NOT EXISTS idx_inbound_peers_vantage_day ON inbound_peers (vantage, day);