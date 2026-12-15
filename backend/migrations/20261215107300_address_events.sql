-- Eventos de disponibilidad y cambio de versión por dirección, para
-- estimar nodos únicos (las direcciones de un nodo caen/suben y cambian
-- de versión en los mismos momentos).
CREATE TABLE IF NOT EXISTS address_events (
    id BIGSERIAL PRIMARY KEY,
    address TEXT NOT NULL,
    at TIMESTAMPTZ NOT NULL DEFAULT now(),
    kind TEXT NOT NULL, -- 'down' | 'up' | 'soft'
    detail TEXT
    -- 'soft': "old -> new"; 'down': hora del último éxito (ISO); 'up': segundos que estuvo caído
);

CREATE INDEX IF NOT EXISTS idx_address_events_at ON address_events (at);
CREATE INDEX IF NOT EXISTS idx_address_events_address_at ON address_events (address, at);