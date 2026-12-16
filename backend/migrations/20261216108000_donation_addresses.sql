-- Direcciones de donación derivadas de la cuenta (una por índice).
-- used_at NULL = dirección aún sin usar; first_txid = primera transacción
-- que la usó.
CREATE TABLE IF NOT EXISTS donation_addresses (
    idx INT PRIMARY KEY,
    address TEXT NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    used_at TIMESTAMPTZ,
    first_txid TEXT
);