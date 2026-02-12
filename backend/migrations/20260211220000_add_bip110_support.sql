-- Add BIP110 signaling support
ALTER TABLE bnetwork ADD COLUMN IF NOT EXISTS bip110_signal BOOLEAN DEFAULT FALSE;

-- Create index for fast querying of BIP110 nodes
CREATE INDEX IF NOT EXISTS idi_bnetwork_bip110 ON bnetwork (bip110_signal) WHERE bip110_signal = TRUE;
