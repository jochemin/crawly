-- Re-add BIP110 column if it was removed (for backward compatibility with SQLx)
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 
        FROM information_schema.columns 
        WHERE table_name='bnetwork' AND column_name='bip110_signal'
    ) THEN
        ALTER TABLE bnetwork ADD COLUMN bip110_signal BOOLEAN DEFAULT FALSE;
        CREATE INDEX IF NOT EXISTS idi_bnetwork_bip110 ON bnetwork (bip110_signal) WHERE bip110_signal = TRUE;
    END IF;
END $$;
