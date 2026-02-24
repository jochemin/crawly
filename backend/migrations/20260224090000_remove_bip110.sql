-- Remove BIP110 signaling column and related objects
DROP INDEX IF EXISTS idi_bnetwork_bip110;
ALTER TABLE bnetwork DROP COLUMN IF EXISTS bip110_signal;
